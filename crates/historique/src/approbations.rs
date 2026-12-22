//! Éléments reconnus par l'utilisateur (VIG-53).
//!
//! « Je reconnais cet élément » sur un élément `À vérifier` l'enregistre
//! dans `approbations.json` (racine du dossier de données) avec une
//! **empreinte** de ses attributs suivis. Tant que l'empreinte est la même,
//! l'élément ne compte plus dans « À vérifier » ; s'il change (nouvelle
//! version, autre emplacement, signature…), l'approbation ne s'applique plus
//! et il réapparaît.
//!
//! Invariants :
//! - fichier écrit atomiquement par `store` ; un fichier illisible n'est
//!   jamais réécrit : il est mis de côté (`approbations.json.illisible-…`)
//!   et un [`Avis`] le signale ;
//! - un fichier d'un format plus récent n'est ni lu ni réécrit ;
//! - seul un élément `À vérifier` peut être approuvé et rester approuvé :
//!   une approbation ne masque jamais un élément `À retirer` ;
//! - une **protection** (version de Windows, antivirus, pare-feu) ne se
//!   « reconnaît » pas : elle est seulement mise en attente, et revient
//!   au bout de [`DELAI_RAPPEL_JOURS`] jours.
//!
//! Ce qu'il ne fait PAS : rien sur le système analysé, aucune dépendance à
//! Tauri. L'empreinte n'est pas cryptographique : elle détecte un
//! changement, elle ne protège pas contre une falsification du fichier
//! (qui demanderait déjà l'accès au compte de l'utilisateur).

use std::collections::BTreeMap;
use std::path::PathBuf;

use noyau::{CleElement, Element, Rapport, Valeur, Verdict};
use serde::{Deserialize, Serialize};
use store::{CheminRelatif, ErreurStore, Store};

use crate::{Avis, ErreurHistorique, maintenant_ms};

pub mod echange;

/// Fichier, à la racine du dossier de données.
pub const FICHIER: &str = "approbations.json";
/// Format du fichier.
pub const VERSION_FORMAT: u32 = 1;
const TAILLE_MAX: u64 = 4 * 1024 * 1024;

/// Durée pendant laquelle une protection en attente n'est plus signalée.
pub const DELAI_RAPPEL_JOURS: u64 = 30;
const JOUR_MS: u64 = 86_400_000;

/// Longueur maximale d'une note, en caractères.
pub const NOTE_MAX: usize = 500;
/// Longueur maximale d'un libellé conservé, en caractères.
const LIBELLE_MAX: usize = 300;

/// Une approbation enregistrée.
///
/// `libelle`, `genre` et `note` (cahier 1.3) sont facultatifs : un fichier
/// écrit par une version précédente reste lisible. Le genre est gardé sous
/// forme de texte pour qu'un genre inconnu (version plus récente) ne rende
/// pas tout le fichier illisible.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Approbation {
    pub cle: CleElement,
    pub empreinte: String,
    pub date_unix_ms: u64,
    /// Libellé de l'élément au moment de l'approbation, pour la liste.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub libelle: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    /// Note libre de l'utilisateur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// Note normalisée : espaces de bord retirés, vide = pas de note.
pub fn normaliser_note(note: Option<&str>) -> Result<Option<String>, ErreurApprobation> {
    let Some(n) = note.map(str::trim).filter(|n| !n.is_empty()) else {
        return Ok(None);
    };
    if n.chars().count() > NOTE_MAX {
        return Err(ErreurApprobation::NoteTropLongue);
    }
    Ok(Some(n.to_owned()))
}

fn tronquer(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

fn texte_genre(genre: noyau::Genre) -> Option<String> {
    match serde_json::to_value(genre) {
        Ok(serde_json::Value::String(g)) => Some(g),
        _ => None,
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fichier {
    version_format: u32,
    #[serde(default)]
    approbations: Vec<Approbation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entete {
    #[serde(default)]
    version_format: u32,
}

/// Raison d'un refus d'approuver.
#[derive(Debug, thiserror::Error)]
pub enum ErreurApprobation {
    #[error("élément inconnu de la dernière analyse")]
    Inconnu,
    #[error("seul un élément à vérifier peut être approuvé")]
    NonApprouvable,
    #[error("fichier d'approbations d'un format plus récent")]
    FormatPlusRecent,
    #[error("note trop longue")]
    NoteTropLongue,
    #[error("élément non reconnu")]
    NonApprouve,
    #[error(transparent)]
    Historique(#[from] ErreurHistorique),
}

impl From<ErreurStore> for ErreurApprobation {
    fn from(e: ErreurStore) -> Self {
        Self::Historique(e.into())
    }
}

/// Empreinte des attributs suivis : FNV-1a 64 bits du JSON canonique
/// (`BTreeMap` : ordre stable), en hexadécimal.
pub fn empreinte(element: &Element) -> String {
    let suivis: BTreeMap<&str, &Valeur> = element
        .attributs
        .iter()
        .filter(|(n, _)| element.attributs_suivis.contains(*n))
        .map(|(n, v)| (n.as_str(), v))
        .collect();
    let octets = serde_json::to_vec(&suivis).unwrap_or_default();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for o in octets {
        h ^= u64::from(o);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

/// Vrai pour ce qui protège le PC : le faire taire pour de bon laisserait
/// l'utilisateur sans protection et sans avertissement.
pub fn est_protection(cle: &CleElement) -> bool {
    matches!(
        cle.as_str(),
        "windows:systeme" | "reglage:defender" | "reglage:pareFeu"
    )
}

/// Date à laquelle une protection en attente sera de nouveau signalée ;
/// `None` pour les autres éléments.
pub fn rappel_le(a: &Approbation) -> Option<u64> {
    est_protection(&a.cle).then(|| a.date_unix_ms.saturating_add(DELAI_RAPPEL_JOURS * JOUR_MS))
}

/// Vrai si l'attente est finie. Une date dans le futur (horloge reculée,
/// fichier modifié) ne prolonge pas l'attente.
fn echue(a: &Approbation, maintenant_ms: u64) -> bool {
    rappel_le(a).is_some_and(|fin| {
        maintenant_ms >= fin || a.date_unix_ms > maintenant_ms.saturating_add(JOUR_MS)
    })
}

/// Clés des éléments du rapport couverts par une approbation encore valable
/// (même clé, même empreinte, toujours `À vérifier`, attente non échue).
/// Fonction pure.
pub fn approuves(
    rapport: &Rapport,
    approbations: &[Approbation],
    maintenant_ms: u64,
) -> Vec<CleElement> {
    let index: BTreeMap<&CleElement, &str> = approbations
        .iter()
        .filter(|a| !echue(a, maintenant_ms))
        .map(|a| (&a.cle, a.empreinte.as_str()))
        .collect();
    let mut cles: Vec<CleElement> = rapport
        .elements()
        .filter(|e| e.verdict == Verdict::AVerifier)
        .filter(|e| index.get(&e.cle).is_some_and(|emp| *emp == empreinte(e)))
        .map(|e| e.cle.clone())
        .collect();
    cles.sort();
    cles.dedup();
    cles
}

/// Accès au fichier des approbations.
#[derive(Debug, Clone)]
pub struct Approbations {
    store: Store,
}

enum Lecture {
    Ok(Vec<Approbation>),
    /// Fichier d'un format plus récent : on ne doit pas le réécrire.
    PlusRecent(Avis),
}

fn chemin() -> Result<CheminRelatif, ErreurStore> {
    CheminRelatif::new(FICHIER)
}

impl Approbations {
    /// `racine` : dossier de données de l'application.
    pub fn new(racine: impl Into<PathBuf>) -> Self {
        Self {
            store: Store::new(racine),
        }
    }

    fn mettre_de_cote(&self) -> Result<Avis, ErreurStore> {
        let horodatage = maintenant_ms();
        let mut nouveau_nom = format!("{FICHIER}.illisible-{horodatage}");
        let mut n = 1;
        while self.store.existe(&CheminRelatif::new(&nouveau_nom)?) {
            nouveau_nom = format!("{FICHIER}.illisible-{horodatage}-{n}");
            n += 1;
        }
        self.store
            .renommer(&chemin()?, &CheminRelatif::new(&nouveau_nom)?)?;
        tracing::warn!("fichier d'approbations illisible mis de côté");
        Ok(Avis::MisDeCote {
            fichier: FICHIER.to_owned(),
            nouveau_nom,
        })
    }

    fn lire(&self, avis: &mut Vec<Avis>) -> Result<Lecture, ErreurStore> {
        let octets = match self.store.lire(&chemin()?, TAILLE_MAX) {
            Ok(Some(o)) => o,
            Ok(None) => return Ok(Lecture::Ok(Vec::new())),
            Err(ErreurStore::TropVolumineux { .. }) => {
                avis.push(self.mettre_de_cote()?);
                return Ok(Lecture::Ok(Vec::new()));
            }
            Err(e) => return Err(e),
        };
        match serde_json::from_slice::<Entete>(&octets) {
            Ok(e) if e.version_format > VERSION_FORMAT => {
                return Ok(Lecture::PlusRecent(Avis::FormatPlusRecent {
                    fichier: FICHIER.to_owned(),
                    version: e.version_format,
                }));
            }
            Ok(e) if e.version_format == VERSION_FORMAT => {}
            _ => {
                avis.push(self.mettre_de_cote()?);
                return Ok(Lecture::Ok(Vec::new()));
            }
        }
        match serde_json::from_slice::<Fichier>(&octets) {
            Ok(f) => Ok(Lecture::Ok(f.approbations)),
            Err(_) => {
                avis.push(self.mettre_de_cote()?);
                Ok(Lecture::Ok(Vec::new()))
            }
        }
    }

    /// Approbations enregistrées, avec les avis rencontrés.
    pub fn lister(&self) -> Result<(Vec<Approbation>, Vec<Avis>), ErreurHistorique> {
        let mut avis = Vec::new();
        Ok(match self.lire(&mut avis)? {
            Lecture::Ok(l) => (l, avis),
            Lecture::PlusRecent(a) => (Vec::new(), vec![a]),
        })
    }

    fn ecrire(&self, approbations: Vec<Approbation>) -> Result<(), ErreurHistorique> {
        let f = Fichier {
            version_format: VERSION_FORMAT,
            approbations,
        };
        let octets = serde_json::to_vec_pretty(&f)
            .map_err(|e| ErreurHistorique::Serialisation(e.to_string()))?;
        self.store.ecrire(&chemin()?, &octets)?;
        Ok(())
    }

    fn modifier(
        &self,
        f: impl FnOnce(&mut Vec<Approbation>),
    ) -> Result<Vec<Avis>, ErreurApprobation> {
        let mut avis = Vec::new();
        let mut liste = match self.lire(&mut avis)? {
            Lecture::Ok(l) => l,
            Lecture::PlusRecent(_) => return Err(ErreurApprobation::FormatPlusRecent),
        };
        f(&mut liste);
        self.ecrire(liste)?;
        Ok(avis)
    }

    /// Comme `modifier`, mais n'écrit que si `f` renvoie `true`.
    fn modifier_si(
        &self,
        f: impl FnOnce(&mut Vec<Approbation>) -> bool,
    ) -> Result<Vec<Avis>, ErreurApprobation> {
        let mut avis = Vec::new();
        let mut liste = match self.lire(&mut avis)? {
            Lecture::Ok(l) => l,
            Lecture::PlusRecent(_) => return Err(ErreurApprobation::FormatPlusRecent),
        };
        if f(&mut liste) {
            self.ecrire(liste)?;
        }
        Ok(avis)
    }

    /// Approuve l'élément `cle` tel qu'il figure dans `rapport`.
    pub fn approuver(
        &self,
        rapport: &Rapport,
        cle: &CleElement,
    ) -> Result<Vec<Avis>, ErreurApprobation> {
        let element = rapport
            .elements()
            .find(|e| &e.cle == cle)
            .ok_or(ErreurApprobation::Inconnu)?;
        if element.verdict != Verdict::AVerifier {
            return Err(ErreurApprobation::NonApprouvable);
        }
        let mut nouvelle = Approbation {
            cle: cle.clone(),
            empreinte: empreinte(element),
            date_unix_ms: u64::try_from(maintenant_ms()).unwrap_or(u64::MAX),
            libelle: Some(tronquer(&element.libelle, LIBELLE_MAX)),
            genre: texte_genre(element.genre),
            note: None,
        };
        self.modifier(|l| {
            // Une nouvelle approbation du même élément garde sa note.
            if let Some(ancienne) = l.iter().find(|a| &a.cle == cle) {
                nouvelle.note = ancienne.note.clone();
            }
            l.retain(|a| &a.cle != cle);
            l.push(nouvelle);
            l.sort_by(|a, b| a.cle.cmp(&b.cle));
        })
    }

    /// Définit (ou efface, avec `None` ou un texte vide) la note d'un
    /// élément reconnu.
    pub fn definir_note(
        &self,
        cle: &CleElement,
        note: Option<&str>,
    ) -> Result<Vec<Avis>, ErreurApprobation> {
        let note = normaliser_note(note)?;
        let mut trouve = false;
        let avis = self.modifier_si(|l| {
            if let Some(a) = l.iter_mut().find(|a| &a.cle == cle) {
                a.note = note;
                trouve = true;
            }
            trouve
        })?;
        if trouve {
            Ok(avis)
        } else {
            Err(ErreurApprobation::NonApprouve)
        }
    }

    /// Fusionne une liste importée (cahier 1.3) et renvoie le bilan.
    pub fn importer(
        &self,
        importees: Vec<Approbation>,
    ) -> Result<(echange::Bilan, Vec<Avis>), ErreurApprobation> {
        let mut bilan = echange::Bilan::default();
        let avis = self.modifier(|l| {
            let (fusion, b) = echange::fusionner(std::mem::take(l), importees);
            *l = fusion;
            bilan = b;
        })?;
        Ok((bilan, avis))
    }

    /// Retire l'approbation de `cle` (sans effet si elle n'existe pas).
    pub fn retirer(&self, cle: &CleElement) -> Result<Vec<Avis>, ErreurApprobation> {
        self.modifier(|l| l.retain(|a| &a.cle != cle))
    }

    /// Supprime le fichier (« Tout effacer », VIG-54). Les copies mises de
    /// côté (`.illisible-…`) sont aussi supprimées.
    pub fn effacer(&self) -> Result<(), ErreurHistorique> {
        for nom in self.store.lister_racine()? {
            if nom == FICHIER || nom.starts_with(&format!("{FICHIER}.illisible-")) {
                self.store.supprimer(&CheminRelatif::new(&nom)?)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use noyau::{Genre, ResultatModule, Statut};

    fn element(nom: &str, version: &str, verdict: Verdict) -> Element {
        let mut e = Element::nouveau(
            CleElement::nouvelle(Genre::OutilAccesDistance, &[nom]),
            Genre::OutilAccesDistance,
            nom,
        )
        .attribut_suivi("version", version)
        .attribut("info", "non suivi");
        e.verdict = verdict;
        e
    }

    fn rapport(elements: Vec<Element>) -> Rapport {
        Rapport {
            version_format: noyau::VERSION_FORMAT,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "m".into(),
                statut: Statut::Complet,
                elements,
                avertissements: vec![],
                duree_ms: 0,
            }],
        }
    }

    #[test]
    fn empreinte_ne_depend_que_des_attributs_suivis() {
        let a = element("a", "1", Verdict::AVerifier);
        let mut b = a.clone();
        b.attributs.insert("info".into(), "autre".into());
        b.libelle = "autre libellé".into();
        assert_eq!(empreinte(&a), empreinte(&b));
        let c = element("a", "2", Verdict::AVerifier);
        assert_ne!(empreinte(&a), empreinte(&c));
        assert_eq!(empreinte(&a).len(), 16);
    }

    #[test]
    fn approuver_puis_changement_puis_retrait() {
        let d = tempfile::tempdir().unwrap();
        let ap = Approbations::new(d.path());
        let r1 = rapport(vec![
            element("a", "1", Verdict::AVerifier),
            element("b", "1", Verdict::AVerifier),
            element("ok", "1", Verdict::Ok),
        ]);
        let a = r1.modules[0].elements[0].cle.clone();
        assert!(ap.approuver(&r1, &a).unwrap().is_empty());
        // Deux fois : pas de doublon.
        ap.approuver(&r1, &a).unwrap();
        let (liste, avis) = ap.lister().unwrap();
        assert_eq!(liste.len(), 1);
        assert!(avis.is_empty());
        assert_eq!(approuves(&r1, &liste, 0), vec![a.clone()]);

        // Refus : élément inconnu, ou pas à vérifier.
        let ok = r1.modules[0].elements[2].cle.clone();
        assert!(matches!(
            ap.approuver(&r1, &ok),
            Err(ErreurApprobation::NonApprouvable)
        ));
        let inconnu = CleElement::nouvelle(Genre::OutilAccesDistance, &["z"]);
        assert!(matches!(
            ap.approuver(&r1, &inconnu),
            Err(ErreurApprobation::Inconnu)
        ));

        // L'élément change : il réapparaît.
        let r2 = rapport(vec![element("a", "2", Verdict::AVerifier)]);
        assert!(approuves(&r2, &liste, 0).is_empty());
        // Devenu « à retirer » : jamais masqué.
        let r3 = rapport(vec![element("a", "1", Verdict::ARetirer)]);
        assert!(approuves(&r3, &liste, 0).is_empty());

        ap.retirer(&a).unwrap();
        assert!(ap.lister().unwrap().0.is_empty());
    }

    #[test]
    fn une_protection_revient_apres_trente_jours() {
        let mut pare_feu = Element::nouveau(
            CleElement::nouvelle(Genre::ReglageSysteme, &["pareFeu"]),
            Genre::ReglageSysteme,
            "pareFeu",
        );
        pare_feu.verdict = Verdict::AVerifier;
        let r = rapport(vec![
            pare_feu.clone(),
            element("a", "1", Verdict::AVerifier),
        ]);
        let jour = |n: u64| (100 + n) * JOUR_MS;
        let l: Vec<Approbation> = r
            .elements()
            .map(|e| Approbation {
                cle: e.cle.clone(),
                empreinte: empreinte(e),
                date_unix_ms: jour(0),
                libelle: None,
                genre: None,
                note: None,
            })
            .collect();
        assert_eq!(approuves(&r, &l, jour(29)).len(), 2);
        // Le logiciel reconnu le reste ; le pare-feu coupé revient.
        assert_eq!(approuves(&r, &l, jour(30)), vec![l[1].cle.clone()]);
        // Date dans le futur : pas d'attente sans fin.
        assert_eq!(approuves(&r, &l, jour(0) - 5 * JOUR_MS).len(), 1);
        assert!(est_protection(&pare_feu.cle));
        assert_eq!(rappel_le(&l[1]), None);
        assert_eq!(rappel_le(&l[0]), Some(jour(30)));
    }

    #[test]
    fn fichier_illisible_mis_de_cote() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(FICHIER), b"{pas du json").unwrap();
        let ap = Approbations::new(d.path());
        let (liste, avis) = ap.lister().unwrap();
        assert!(liste.is_empty());
        assert!(matches!(&avis[..], [Avis::MisDeCote { .. }]));
        let noms: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            noms.iter()
                .any(|n| n.starts_with("approbations.json.illisible-"))
        );
        assert!(!d.path().join(FICHIER).exists());
    }

    #[test]
    fn format_plus_recent_jamais_reecrit() {
        let d = tempfile::tempdir().unwrap();
        let contenu = br#"{"versionFormat": 99, "approbations": []}"#;
        std::fs::write(d.path().join(FICHIER), contenu).unwrap();
        let ap = Approbations::new(d.path());
        let (_, avis) = ap.lister().unwrap();
        assert!(matches!(
            &avis[..],
            [Avis::FormatPlusRecent { version: 99, .. }]
        ));
        let r = rapport(vec![element("a", "1", Verdict::AVerifier)]);
        let cle = r.modules[0].elements[0].cle.clone();
        assert!(matches!(
            ap.approuver(&r, &cle),
            Err(ErreurApprobation::FormatPlusRecent)
        ));
        assert_eq!(std::fs::read(d.path().join(FICHIER)).unwrap(), contenu);
    }

    #[test]
    fn effacer_ne_touche_qu_aux_approbations() {
        let d = tempfile::tempdir().unwrap();
        let ap = Approbations::new(d.path());
        let r = rapport(vec![element("a", "1", Verdict::AVerifier)]);
        ap.approuver(&r, &r.modules[0].elements[0].cle).unwrap();
        std::fs::write(d.path().join("approbations.json.illisible-1"), b"x").unwrap();
        std::fs::write(d.path().join("autre.json"), b"x").unwrap();
        ap.effacer().unwrap();
        ap.effacer().unwrap();
        let noms: Vec<_> = std::fs::read_dir(d.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(noms, ["autre.json"]);
    }

    #[test]
    fn notes_libelle_et_ancien_format() {
        let d = tempfile::tempdir().unwrap();
        let ap = Approbations::new(d.path());
        let r = rapport(vec![element("a", "1", Verdict::AVerifier)]);
        let a = r.modules[0].elements[0].cle.clone();
        assert!(matches!(
            ap.definir_note(&a, Some("x")),
            Err(ErreurApprobation::NonApprouve)
        ));
        ap.approuver(&r, &a).unwrap();
        ap.definir_note(&a, Some("  installé pour la box  "))
            .unwrap();
        let (l, _) = ap.lister().unwrap();
        assert_eq!(l[0].note.as_deref(), Some("installé pour la box"));
        assert_eq!(l[0].libelle.as_deref(), Some("a"));
        assert_eq!(l[0].genre.as_deref(), Some("outilAccesDistance"));
        // Nouvelle approbation : la note est gardée.
        ap.approuver(&r, &a).unwrap();
        assert_eq!(
            ap.lister().unwrap().0[0].note.as_deref(),
            Some("installé pour la box")
        );
        // Texte vide : note effacée ; trop longue : refus.
        ap.definir_note(&a, Some("   ")).unwrap();
        assert_eq!(ap.lister().unwrap().0[0].note, None);
        let longue = "é".repeat(NOTE_MAX + 1);
        assert!(matches!(
            ap.definir_note(&a, Some(&longue)),
            Err(ErreurApprobation::NoteTropLongue)
        ));

        // Fichier d'une version précédente, sans libellé ni note.
        std::fs::write(
            d.path().join(FICHIER),
            br#"{"versionFormat":1,"approbations":[{"cle":"acces:x","empreinte":"0123456789abcdef","dateUnixMs":5}]}"#,
        )
        .unwrap();
        let (l, avis) = ap.lister().unwrap();
        assert!(avis.is_empty());
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].libelle, None);
    }

    #[test]
    fn importer_fusionne_dans_le_fichier() {
        let d = tempfile::tempdir().unwrap();
        let ap = Approbations::new(d.path());
        let r = rapport(vec![element("a", "1", Verdict::AVerifier)]);
        ap.approuver(&r, &r.modules[0].elements[0].cle).unwrap();
        let exporte = echange::exporter(&ap.lister().unwrap().0, 0).unwrap();
        let autre = tempfile::tempdir().unwrap();
        let ap2 = Approbations::new(autre.path());
        let lu = echange::lire(&exporte).unwrap();
        let (bilan, _) = ap2.importer(lu.elements).unwrap();
        assert_eq!(bilan.nouvelles, 1);
        assert_eq!(approuves(&r, &ap2.lister().unwrap().0, 0).len(), 1);
    }
}
