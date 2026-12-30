//! Calcul des écarts entre deux rapports (VIG-51). Fonctions pures.
//!
//! Règles :
//! - on compare module par module ; un module en `Echec`, `Annule` ou absent
//!   d'un des deux rapports n'est **pas** comparé (sinon un module en panne
//!   ferait croire que tout a disparu, ou que tout est nouveau) : il est
//!   listé dans [`Ecart::modules_non_compares`] ;
//! - un module `Partiel` dans le rapport actuel (au moins un fichier
//!   illisible) est comparé, mais ses disparitions sont marquées
//!   [`Changement::incertain`] : l'élément a pu simplement ne pas être lu ;
//! - seuls les attributs **suivis** (union des deux scans) font une
//!   modification ; les attributs informatifs sont ignorés ;
//! - un élément inchangé dont le verdict s'aggrave est « nouvellement
//!   signalé » (la base de réputation a évolué entre les deux scans).

use std::collections::{BTreeMap, BTreeSet};

use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut, Valeur, Verdict};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Nature {
    Ajout,
    Suppression,
    Modification,
    /// Aucun attribut suivi n'a changé, mais le verdict s'est aggravé.
    NouvellementSignale,
}

/// Différence sur un attribut suivi. Pour un ensemble, `ajouts` et `retraits`
/// détaillent ce qui a été gagné ou perdu (ex. permissions gagnées, EXT-07).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct DiffAttribut {
    pub nom: String,
    pub avant: Option<Valeur>,
    pub apres: Option<Valeur>,
    pub ajouts: Vec<String>,
    pub retraits: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Changement {
    pub module: String,
    pub cle: CleElement,
    pub genre: Genre,
    pub parent: Option<CleElement>,
    /// Libellé le plus récent connu.
    pub libelle: String,
    pub nature: Nature,
    /// Verdict actuel (ou dernier connu pour une suppression).
    pub verdict: Verdict,
    /// Verdict au scan précédent (absent pour un ajout).
    pub verdict_precedent: Option<Verdict>,
    pub attributs: Vec<DiffAttribut>,
    /// Disparition peut-être due à une lecture incomplète.
    pub incertain: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum RaisonNonCompare {
    /// Le module n'a pas abouti lors de l'analyse actuelle.
    EchecActuel,
    /// Le module n'avait pas abouti lors de l'analyse précédente.
    EchecPrecedent,
    /// Module absent de l'analyse précédente (nouveau module).
    NouveauModule,
    /// Module absent de l'analyse actuelle.
    ModuleRetire,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ModuleNonCompare {
    pub module: String,
    pub raison: RaisonNonCompare,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Ecart {
    pub precedent_unix_ms: f64,
    pub actuel_unix_ms: f64,
    /// Ordre déterministe : module, puis clé.
    pub changements: Vec<Changement>,
    pub modules_non_compares: Vec<ModuleNonCompare>,
}

impl Ecart {
    pub fn est_vide(&self) -> bool {
        self.changements.is_empty()
    }
}

/// Rang de gravité d'un verdict (plus grand = plus grave).
pub fn gravite(v: Verdict) -> u8 {
    match v {
        Verdict::Ok | Verdict::NonEvalue => 0,
        Verdict::AVerifier => 1,
        Verdict::ARetirer => 2,
    }
}

fn abouti(s: &Statut) -> bool {
    matches!(s, Statut::Complet | Statut::Partiel)
}

/// Compare deux rapports.
pub fn comparer(precedent: &Rapport, actuel: &Rapport) -> Ecart {
    let mut changements = Vec::new();
    let mut non_compares = Vec::new();

    let prec: BTreeMap<&str, &ResultatModule> = precedent
        .modules
        .iter()
        .map(|m| (m.module.as_str(), m))
        .collect();
    let act: BTreeMap<&str, &ResultatModule> = actuel
        .modules
        .iter()
        .map(|m| (m.module.as_str(), m))
        .collect();

    let ids: BTreeSet<&str> = prec.keys().chain(act.keys()).copied().collect();
    for id in ids {
        let raison = match (prec.get(id), act.get(id)) {
            (None, _) => Some(RaisonNonCompare::NouveauModule),
            (_, None) => Some(RaisonNonCompare::ModuleRetire),
            (Some(_), Some(a)) if !abouti(&a.statut) => Some(RaisonNonCompare::EchecActuel),
            (Some(p), Some(_)) if !abouti(&p.statut) => Some(RaisonNonCompare::EchecPrecedent),
            _ => None,
        };
        match (raison, prec.get(id), act.get(id)) {
            (None, Some(p), Some(a)) => comparer_module(p, a, &mut changements),
            (Some(raison), _, _) => non_compares.push(ModuleNonCompare {
                module: id.to_owned(),
                raison,
            }),
            _ => {}
        }
    }

    Ecart {
        precedent_unix_ms: precedent.debut_unix_ms,
        actuel_unix_ms: actuel.debut_unix_ms,
        changements,
        modules_non_compares: non_compares,
    }
}

fn comparer_module(p: &ResultatModule, a: &ResultatModule, sortie: &mut Vec<Changement>) {
    let avant: BTreeMap<&CleElement, &Element> = p.elements.iter().map(|e| (&e.cle, e)).collect();
    let apres: BTreeMap<&CleElement, &Element> = a.elements.iter().map(|e| (&e.cle, e)).collect();
    let partiel = a.statut == Statut::Partiel;
    let cles: BTreeSet<&CleElement> = avant.keys().chain(apres.keys()).copied().collect();

    for cle in cles {
        let changement = match (avant.get(cle), apres.get(cle)) {
            (None, Some(n)) => Some(nouveau_changement(&a.module, n, Nature::Ajout, None)),
            // Les téléchargements ne sont relevés que pendant 30 jours :
            // une absence ne dit pas que le fichier a été supprimé.
            (Some(v), None) if v.genre == Genre::FichierTelecharge => None,
            (Some(v), None) => {
                let mut c = nouveau_changement(&a.module, v, Nature::Suppression, Some(v.verdict));
                c.incertain = partiel;
                Some(c)
            }
            (Some(v), Some(n)) => {
                let diffs = diff_attributs(v, n);
                if !diffs.is_empty() {
                    let mut c =
                        nouveau_changement(&a.module, n, Nature::Modification, Some(v.verdict));
                    c.attributs = diffs;
                    Some(c)
                } else if gravite(n.verdict) > gravite(v.verdict) {
                    Some(nouveau_changement(
                        &a.module,
                        n,
                        Nature::NouvellementSignale,
                        Some(v.verdict),
                    ))
                } else {
                    None
                }
            }
            (None, None) => None,
        };
        sortie.extend(changement);
    }
}

fn nouveau_changement(
    module: &str,
    e: &Element,
    nature: Nature,
    verdict_precedent: Option<Verdict>,
) -> Changement {
    Changement {
        module: module.to_owned(),
        cle: e.cle.clone(),
        genre: e.genre,
        parent: e.parent.clone(),
        libelle: e.libelle.clone(),
        nature,
        verdict: e.verdict,
        verdict_precedent,
        attributs: Vec::new(),
        incertain: false,
    }
}

/// Attributs suivis d'un côté au moins. Un attribut absent d'un côté où il
/// n'était pas suivi vient d'une mise à jour de Diwall (attribut ajouté ou
/// retiré), pas d'un changement du poste : il est ignoré, sinon chaque
/// élément apparaîtrait « modifié » à la première analyse qui suit.
fn diff_attributs(avant: &Element, apres: &Element) -> Vec<DiffAttribut> {
    let nouveau_dans_diwall = |e: &Element, nom: &String| {
        !e.attributs_suivis.contains(nom) && !e.attributs.contains_key(nom)
    };
    let suivis: BTreeSet<&String> = avant
        .attributs_suivis
        .iter()
        .chain(apres.attributs_suivis.iter())
        .filter(|nom| !nouveau_dans_diwall(avant, nom) && !nouveau_dans_diwall(apres, nom))
        .collect();
    suivis
        .into_iter()
        .filter_map(|nom| {
            let v = avant.attributs.get(nom);
            let n = apres.attributs.get(nom);
            if v == n {
                return None;
            }
            let (ajouts, retraits) = match (v, n) {
                (Some(Valeur::Ensemble(a)), Some(Valeur::Ensemble(b))) => (
                    b.difference(a).cloned().collect(),
                    a.difference(b).cloned().collect(),
                ),
                _ => (Vec::new(), Vec::new()),
            };
            Some(DiffAttribut {
                nom: nom.clone(),
                avant: v.cloned(),
                apres: n.cloned(),
                ajouts,
                retraits,
            })
        })
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use noyau::VERSION_FORMAT;

    fn ext(id: &str, version: &str, perms: &[&str]) -> Element {
        let cle = CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Default", id]);
        Element::nouveau(cle, Genre::ExtensionChromium, format!("Ext {id}"))
            .attribut_suivi("version", version)
            .attribut_suivi(
                "permissions",
                perms
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect::<BTreeSet<_>>(),
            )
            .attribut("chemin", format!("x/{version}"))
    }

    fn module(statut: Statut, elements: Vec<Element>) -> ResultatModule {
        ResultatModule {
            module: "extensions".into(),
            statut,
            elements,
            avertissements: Vec::new(),
            duree_ms: 1,
        }
    }

    fn rapport(t: f64, modules: Vec<ResultatModule>) -> Rapport {
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: t,
            duree_ms: 1,
            modules,
        }
    }

    #[test]
    fn telechargement_trop_ancien_jamais_dit_supprime() {
        let fichier = Element::nouveau(
            CleElement::nouvelle(Genre::FichierTelecharge, &["setup.exe"]),
            Genre::FichierTelecharge,
            "setup.exe",
        );
        let a = rapport(1.0, vec![module(Statut::Complet, vec![fichier])]);
        let b = rapport(2.0, vec![module(Statut::Complet, vec![])]);
        assert!(comparer(&a, &b).changements.is_empty());
        assert_eq!(comparer(&b, &a).changements.len(), 1);
    }

    #[test]
    fn ajouts_suppressions_modifications() {
        let a = rapport(
            1.0,
            vec![module(
                Statut::Complet,
                vec![
                    ext("a", "1", &["tabs"]),
                    ext("b", "1", &[]),
                    ext("c", "1", &[]),
                ],
            )],
        );
        let b = rapport(
            2.0,
            vec![module(
                Statut::Complet,
                vec![
                    ext("a", "2", &["cookies", "tabs"]),
                    ext("c", "1", &[]),
                    ext("d", "1", &[]),
                ],
            )],
        );
        let e = comparer(&a, &b);
        let natures: Vec<(String, Nature)> = e
            .changements
            .iter()
            .map(|c| (c.libelle.clone(), c.nature))
            .collect();
        assert_eq!(
            natures,
            vec![
                ("Ext a".into(), Nature::Modification),
                ("Ext b".into(), Nature::Suppression),
                ("Ext d".into(), Nature::Ajout),
            ]
        );
        let modif = &e.changements[0];
        assert_eq!(modif.attributs.len(), 2, "chemin (informatif) ignoré");
        let perms = modif
            .attributs
            .iter()
            .find(|d| d.nom == "permissions")
            .unwrap();
        assert_eq!(perms.ajouts, vec!["cookies".to_owned()]);
        assert!(perms.retraits.is_empty());
        assert!(e.modules_non_compares.is_empty());
        assert_eq!(e.precedent_unix_ms, 1.0);
    }

    #[test]
    fn verdict_aggrave_sans_changement() {
        let mut signale = ext("a", "1", &[]);
        signale.verdict = Verdict::ARetirer;
        let mut ameliore = ext("b", "1", &[]);
        ameliore.verdict = Verdict::Ok;
        let mut b_avant = ext("b", "1", &[]);
        b_avant.verdict = Verdict::AVerifier;
        let a = rapport(
            1.0,
            vec![module(Statut::Complet, vec![ext("a", "1", &[]), b_avant])],
        );
        let b = rapport(2.0, vec![module(Statut::Complet, vec![signale, ameliore])]);
        let e = comparer(&a, &b);
        assert_eq!(e.changements.len(), 1);
        assert_eq!(e.changements[0].nature, Nature::NouvellementSignale);
        assert_eq!(e.changements[0].verdict_precedent, Some(Verdict::NonEvalue));
    }

    #[test]
    fn module_en_echec_ne_fait_pas_tout_disparaitre() {
        let a = rapport(
            1.0,
            vec![module(
                Statut::Complet,
                vec![ext("a", "1", &[]), ext("b", "1", &[])],
            )],
        );
        for statut in [
            Statut::Echec {
                code: "x".into(),
                detail: String::new(),
            },
            Statut::Annule,
        ] {
            let b = rapport(2.0, vec![module(statut.clone(), vec![])]);
            let e = comparer(&a, &b);
            assert!(e.est_vide(), "{statut:?}");
            assert_eq!(
                e.modules_non_compares,
                vec![ModuleNonCompare {
                    module: "extensions".into(),
                    raison: RaisonNonCompare::EchecActuel
                }]
            );
            // Et dans l'autre sens : pas d'avalanche d'ajouts.
            let e = comparer(&b, &a);
            assert!(e.est_vide());
            assert_eq!(
                e.modules_non_compares[0].raison,
                RaisonNonCompare::EchecPrecedent
            );
        }
    }

    #[test]
    fn module_partiel_disparitions_incertaines() {
        let a = rapport(
            1.0,
            vec![module(
                Statut::Complet,
                vec![ext("a", "1", &[]), ext("b", "1", &[])],
            )],
        );
        let b = rapport(
            2.0,
            vec![module(
                Statut::Partiel,
                vec![ext("a", "1", &[]), ext("c", "1", &[])],
            )],
        );
        let e = comparer(&a, &b);
        assert_eq!(e.changements.len(), 2);
        let b_supprime = &e.changements[0];
        assert_eq!(b_supprime.nature, Nature::Suppression);
        assert!(b_supprime.incertain);
        assert!(!e.changements[1].incertain, "un ajout reste certain");
    }

    #[test]
    fn modules_ajoutes_ou_retires() {
        let a = rapport(1.0, vec![module(Statut::Complet, vec![ext("a", "1", &[])])]);
        let mut autre = module(Statut::Complet, vec![]);
        autre.module = "demarrage".into();
        let b = rapport(2.0, vec![autre]);
        let e = comparer(&a, &b);
        assert!(e.est_vide());
        let raisons: Vec<_> = e.modules_non_compares.iter().map(|m| m.raison).collect();
        assert_eq!(
            raisons,
            vec![
                RaisonNonCompare::NouveauModule,
                RaisonNonCompare::ModuleRetire
            ]
        );
    }

    #[test]
    fn attribut_devenu_suivi() {
        let cle = CleElement::nouvelle(Genre::Navigateur, &["chrome"]);
        let v = Element::nouveau(cle.clone(), Genre::Navigateur, "Chrome").attribut("x", "1");
        let n = Element::nouveau(cle, Genre::Navigateur, "Chrome").attribut_suivi("x", "2");
        assert_eq!(diff_attributs(&v, &n).len(), 1);
    }

    #[test]
    fn attribut_ajoute_par_une_mise_a_jour_ignore() {
        let cle = CleElement::nouvelle(Genre::ExtensionChromium, &["c", "p", "a"]);
        let v = Element::nouveau(cle.clone(), Genre::ExtensionChromium, "A")
            .attribut_suivi("version", "1");
        let n = Element::nouveau(cle, Genre::ExtensionChromium, "A")
            .attribut_suivi("version", "1")
            .attribut_suivi("auteur", "Éditeur");
        assert!(diff_attributs(&v, &n).is_empty());
        // Et dans l'autre sens : attribut retiré.
        assert!(diff_attributs(&n, &v).is_empty());
    }
}
