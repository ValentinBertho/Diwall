//! Compilation de la base : preuves → section `extensions` de la charge.
//!
//! Les preuves (`reputation/preuves/*.jsonl`) sont la source de vérité :
//! une ligne par signalement observé (identifiant, source, URL, date). La
//! charge publiée n'en garde que le verdict. Les règles sont ici, en code
//! testé, pour qu'aucun verdict ne dépende d'une décision prise à la main au
//! moment de la publication :
//!
//! - **malveillante** : au moins une source de confiance « forte », c'est-à-
//!   dire un rapport d'analyse qui nomme l'extension. Le retrait de la
//!   boutique n'est pas exigé : il ne désinstalle rien chez l'utilisateur,
//!   et la boutique n'est pas toujours joignable par la collecte ;
//! - **risquée** : tout autre signalement ;
//! - une entrée risquée dont le signalement le plus récent a plus de
//!   [`EXPIRATION_RISQUEE_JOURS`] jours disparaît ; une entrée malveillante
//!   n'expire jamais ;
//! - `exceptions.jsonl` (contestations acceptées, VIG-63) retire une entrée,
//!   quelles que soient les preuves ;
//! - **saine** n'est jamais produit : un « tout va bien » automatique serait
//!   trompeur.
//!
//! Ce module ne fait aucun accès réseau : la collecte est faite à part
//! (`scripts/base/collecter.py`, dans GitHub Actions).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use reputation::modele::{est_date, est_id_chromium, est_id_firefox};
use reputation::{EntreeExtension, Niveau, Raison};
use serde::Deserialize;

/// Durée de vie d'une entrée « risquée » non reconfirmée.
pub const EXPIRATION_RISQUEE_JOURS: i64 = 365;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Famille {
    Chromium,
    Firefox,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confiance {
    Forte,
    Faible,
}

/// Nature d'une preuve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Signal {
    /// Cité par un rapport ou une liste de la source.
    Signalement,
    /// Page de l'extension absente de la boutique à la date indiquée.
    RetireeBoutique,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    pub id: String,
    /// Nom affiché à l'utilisateur (« Koi Security », « Mozilla »…).
    pub nom: String,
    pub confiance: Confiance,
    #[serde(default = "vrai")]
    pub actif: bool,
}

fn vrai() -> bool {
    true
}

#[derive(Debug, Clone, Deserialize)]
pub struct Preuve {
    pub famille: Famille,
    pub id: String,
    pub source: String,
    pub signal: Signal,
    pub date: String,
    /// URL de la preuve : lue par la revue humaine et par la collecte, pas
    /// par les règles.
    #[serde(default)]
    #[allow(dead_code)]
    pub url: String,
    /// Raison donnée par la source (« Adware », « Policy Violation »…).
    #[serde(default)]
    pub motif: Option<String>,
    /// Dernière fois que la collecte a revu la preuve dans sa source
    /// (rafraîchie au plus tous les 90 jours) : repousse l'expiration.
    #[serde(default)]
    pub vu: Option<String>,
    /// Date du signalement selon la source elle-même (informative) : sert
    /// de « depuis » affiché, jamais au calcul de l'expiration.
    #[serde(default, rename = "dateSource")]
    pub date_source: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Exception {
    pub famille: Famille,
    pub id: String,
}

/// Jours depuis le 1970-01-01 (algorithme de Howard Hinnant), pour
/// comparer deux dates AAAA-MM-JJ sans dépendance.
pub fn jours(date: &str) -> Option<i64> {
    if !est_date(date) {
        return None;
    }
    let a: i64 = date.get(0..4)?.parse().ok()?;
    let m: i64 = date.get(5..7)?.parse().ok()?;
    let j: i64 = date.get(8..10)?.parse().ok()?;
    let a = if m <= 2 { a - 1 } else { a };
    let ere = a.div_euclid(400);
    let ae = a - ere * 400;
    let mp = (m + 9) % 12;
    let jda = (153 * mp + 2) / 5 + j - 1;
    let jde = ae * 365 + ae / 4 - ae / 100 + jda;
    Some(ere * 146_097 + jde - 719_468)
}

fn id_valide(f: Famille, id: &str) -> bool {
    match f {
        Famille::Chromium => est_id_chromium(id),
        Famille::Firefox => est_id_firefox(id),
    }
}

/// Raisons qui ne disent pas ce que fait l'extension.
const MOTIFS_SANS_RAISON: &[&str] = &[
    "policy violation",
    "removal reason unknown",
    "in store but not whitelisted",
];

/// La source nomme l'extension sans dire pourquoi. Un signalement sans motif
/// vient d'un article ou d'un rapport, dont le texte donne la raison.
fn sans_raison(p: &Preuve) -> bool {
    p.motif
        .as_deref()
        .is_some_and(|m| MOTIFS_SANS_RAISON.contains(&m.trim().to_lowercase().as_str()))
}

/// Raisons des sources rangées dans la liste fermée de la base, de la plus à
/// la moins grave. Un motif absent d'ici n'est pas publié.
const RAISONS: &[(&str, Raison)] = &[
    ("malware", Raison::Malveillant),
    ("spyware", Raison::Espion),
    ("search hijacking", Raison::RechercheDetournee),
    ("bundling unwanted software", Raison::LogicielsAjoutes),
    ("adware", Raison::Publicitaire),
    ("potentially unwanted software", Raison::Indesirable),
    ("potentially unwanted", Raison::Indesirable),
    ("critical vulnerability", Raison::Faille),
    ("in store but suspicious", Raison::Suspecte),
];

/// Raison la plus grave donnée par ces preuves.
fn raison<'a>(preuves: impl Iterator<Item = &'a Preuve>) -> Option<Raison> {
    preuves
        .filter_map(|p| {
            let motif = p.motif.as_deref()?.trim().to_lowercase();
            RAISONS.iter().position(|(m, _)| *m == motif)
        })
        .min()
        .map(|i| RAISONS[i].1)
}

/// Résultat de la compilation : entrées par famille, et preuves écartées
/// (source inconnue, identifiant ou date mal formés) pour le compte rendu.
#[derive(Debug, Default)]
pub struct Compilation {
    pub chromium: BTreeMap<String, EntreeExtension>,
    pub firefox: BTreeMap<String, EntreeExtension>,
    pub ecartees: usize,
    pub expirees: usize,
    pub exclues: usize,
}

/// Preuve retenue, avec sa source et sa date en jours.
type Observation<'a> = (&'a Preuve, &'a Source, i64);

/// Règles de verdict (fonction pure).
pub fn compiler(
    sources: &[Source],
    preuves: &[Preuve],
    exceptions: &[Exception],
    aujourd_hui: &str,
) -> Result<Compilation, String> {
    let maintenant = jours(aujourd_hui).ok_or("date du jour mal formée")?;
    let sources: BTreeMap<&str, &Source> = sources
        .iter()
        .filter(|s| s.actif)
        .map(|s| (s.id.as_str(), s))
        .collect();
    let exclues: BTreeSet<(Famille, &str)> = exceptions
        .iter()
        .map(|e| (e.famille, e.id.as_str()))
        .collect();

    // Regroupement par extension, preuves valides seulement.
    let mut groupes: BTreeMap<(Famille, &str), Vec<Observation<'_>>> = BTreeMap::new();
    let mut c = Compilation::default();
    for p in preuves {
        let (Some(s), Some(j)) = (sources.get(p.source.as_str()), jours(&p.date)) else {
            c.ecartees += 1;
            continue;
        };
        if !id_valide(p.famille, &p.id) {
            c.ecartees += 1;
            continue;
        }
        groupes
            .entry((p.famille, &p.id))
            .or_default()
            .push((p, s, j));
    }

    for ((famille, id), liste) in groupes {
        if exclues.contains(&(famille, id)) {
            c.exclues += 1;
            continue;
        }
        let signalements: Vec<_> = liste
            .iter()
            .filter(|(p, _, _)| p.signal == Signal::Signalement)
            .collect();
        if signalements.is_empty() {
            // Un retrait de la boutique seul ne dit rien de la raison.
            continue;
        }
        let forte = signalements
            .iter()
            .any(|(_, s, _)| s.confiance == Confiance::Forte);
        let niveau = if forte {
            Niveau::Malveillante
        } else {
            Niveau::Risquee
        };
        // Dernière observation : date de la preuve, ou dernière fois qu'elle
        // a été revue dans sa source.
        let plus_recent = liste
            .iter()
            .map(|(p, _, j)| p.vu.as_deref().and_then(jours).map_or(*j, |v| v.max(*j)))
            .max()
            .unwrap_or(maintenant);
        if niveau == Niveau::Risquee && maintenant - plus_recent > EXPIRATION_RISQUEE_JOURS {
            c.expirees += 1;
            continue;
        }
        // Source affichée : le premier signalement fort, sinon le premier
        // signalement ; date : la plus ancienne observation.
        let mut tries = signalements.clone();
        tries.sort_by_key(|(p, s, j)| (s.confiance != Confiance::Forte, *j, p.source.clone()));
        let (_, source, _) = tries[0];
        // « Depuis » : la date de signalement la plus ancienne selon les
        // sources, sinon la première observation.
        let depuis = liste
            .iter()
            .map(
                |(p, _, j)| match p.date_source.as_deref().filter(|d| jours(d).is_some()) {
                    Some(d) => (jours(d).unwrap_or(*j), d.to_owned()),
                    None => (*j, p.date.clone()),
                },
            )
            .min()
            .map(|(_, d)| d);
        let entree = EntreeExtension {
            niveau,
            source: source.nom.clone(),
            depuis,
            sans_raison: niveau == Niveau::Risquee
                && signalements.iter().all(|(p, _, _)| sans_raison(p)),
            // Seulement celle de la source affichée : la phrase dit « classée
            // … par … ».
            raison: raison(
                signalements
                    .iter()
                    .filter(|(_, s, _)| s.id == source.id)
                    .map(|(p, _, _)| *p),
            ),
        };
        match famille {
            Famille::Chromium => c.chromium.insert(id.to_owned(), entree),
            Famille::Firefox => c.firefox.insert(id.to_owned(), entree),
        };
    }
    Ok(c)
}

fn lire_jsonl<T: for<'de> Deserialize<'de>>(chemin: &Path) -> Result<Vec<T>, String> {
    let texte = match std::fs::read_to_string(chemin) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{} : {e}", chemin.display())),
    };
    texte
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(n, l)| {
            serde_json::from_str(l)
                .map_err(|e| format!("{} ligne {} : {e}", chemin.display(), n + 1))
        })
        .collect()
}

/// Table de fin de support de Windows, celle que l'application embarque :
/// une seule source, pour que la base publiée ne garde pas d'anciennes dates.
const CYCLE_DE_VIE: &str = include_str!("../../../crates/version_windows/src/cycle-de-vie.json");

/// Catalogue des outils de prise en main, celui de la crate
/// `acces_distance` : la base publiée ne peut donc plus s'en écarter.
const CATALOGUE: &str = include_str!("../../../crates/acces_distance/src/catalogue.json");

/// Section `accesDistance` de la base, tirée du catalogue. Dans la base, un
/// nom de service est toujours un préfixe : le `*` final disparaît.
fn outils_distance(catalogue: &str) -> Result<Vec<reputation::OutilDistance>, String> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Outil {
        #[serde(flatten)]
        commun: reputation::OutilDistance,
        #[serde(default)]
        programmes: Vec<String>,
        #[serde(default)]
        integre_windows: bool,
    }
    #[derive(Deserialize)]
    struct Catalogue {
        outils: Vec<Outil>,
    }
    let c: Catalogue =
        serde_json::from_str(catalogue).map_err(|e| format!("catalogue.json : {e}"))?;
    Ok(c.outils
        .into_iter()
        .map(|o| {
            let mut d = o.commun;
            d.desinstallation = o.programmes;
            d.systeme = o.integre_windows;
            for s in &mut d.services {
                *s = s.trim_end_matches('*').to_owned();
            }
            d
        })
        .collect())
}

/// Dernière version publiée de Diwall (`derniere-version.json`, écrit par la
/// release) : les versions plus anciennes l'annoncent à l'utilisateur.
fn derniere_version(dossier: &Path) -> Result<String, String> {
    #[derive(Deserialize)]
    struct Fichier {
        version: String,
    }
    let chemin = dossier.join("derniere-version.json");
    let f: Fichier = std::fs::read_to_string(&chemin)
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
        .map_err(|e| format!("{} : {e}", chemin.display()))?;
    Ok(f.version)
}

/// Contenu comparé d'une révision à l'autre : tout sauf `revision` et
/// `publieLe`.
fn contenu(charge: &serde_json::Value) -> serde_json::Value {
    let mut v = charge.clone();
    if let Some(o) = v.as_object_mut() {
        o.remove("revision");
        o.remove("publieLe");
    }
    v
}

/// `compiler <dossier reputation/> <charge.json> <base signée actuelle> --date AAAA-MM-JJ [--forcer]`
///
/// Réécrit `charge.json` seulement si le contenu change (ou avec
/// `--forcer`, pour re-signer avec une nouvelle clé) ; la révision
/// devient alors `max(base actuelle, charge) + 1`. La dernière ligne du
/// compte rendu est `changement=oui` ou `changement=non` (lue par le
/// workflow de publication).
pub fn commande(
    dossier: &Path,
    charge: &Path,
    base_actuelle: &Path,
    date: &str,
    forcer: bool,
) -> Result<String, String> {
    let sources: Vec<Source> = {
        let chemin = dossier.join("sources.json");
        let t =
            std::fs::read_to_string(&chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
        serde_json::from_str(&t).map_err(|e| format!("{} : {e}", chemin.display()))?
    };
    let mut preuves: Vec<Preuve> = Vec::new();
    for nom in ["chromium.jsonl", "firefox.jsonl"] {
        preuves.extend(lire_jsonl::<Preuve>(&dossier.join("preuves").join(nom))?);
    }
    let exceptions: Vec<Exception> = lire_jsonl(&dossier.join("exceptions.jsonl"))?;
    let c = compiler(&sources, &preuves, &exceptions, date)?;

    let texte =
        std::fs::read_to_string(charge).map_err(|e| format!("{} : {e}", charge.display()))?;
    let mut v: serde_json::Value = serde_json::from_str(&texte).map_err(|e| e.to_string())?;
    let obj = v.as_object_mut().ok_or("charge : objet JSON attendu")?;
    obj.insert(
        "extensions".into(),
        serde_json::json!({ "chromium": c.chromium, "firefox": c.firefox }),
    );
    obj.insert(
        "cycleDeVie".into(),
        serde_json::from_str(CYCLE_DE_VIE).map_err(|e| format!("cycle-de-vie.json : {e}"))?,
    );
    obj.insert(
        "accesDistance".into(),
        serde_json::to_value(outils_distance(CATALOGUE)?).map_err(|e| e.to_string())?,
    );
    obj.insert("derniereVersion".into(), derniere_version(dossier)?.into());

    let actuelle: serde_json::Value = {
        let charge_signee = crate::extraire(base_actuelle)?;
        serde_json::from_str(&charge_signee).map_err(|e| e.to_string())?
    };
    let resume = format!(
        "{} extension(s) Chromium, {} Firefox ({} malveillante(s)) ; preuves écartées : {}, entrées expirées : {}, exclues par contestation : {}",
        c.chromium.len(),
        c.firefox.len(),
        c.chromium
            .values()
            .chain(c.firefox.values())
            .filter(|e| e.niveau == Niveau::Malveillante)
            .count(),
        c.ecartees,
        c.expirees,
        c.exclues
    );
    if !forcer && contenu(&v) == contenu(&actuelle) {
        return Ok(format!("{resume}\nbase inchangée\nchangement=non"));
    }
    let rev = |x: &serde_json::Value| {
        x.get("revision")
            .and_then(serde_json::Value::as_u64)
            .unwrap_or(0)
    };
    let revision = rev(&actuelle).max(rev(&v)) + 1;
    let obj = v.as_object_mut().ok_or("charge : objet JSON attendu")?;
    obj.insert("revision".into(), revision.into());
    obj.insert("publieLe".into(), date.into());
    let sortie = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    reputation::Base::depuis_json(&sortie).map_err(|e| format!("charge compilée refusée : {e}"))?;
    std::fs::write(charge, sortie).map_err(|e| format!("{} : {e}", charge.display()))?;
    Ok(format!("{resume}\nrévision {revision}\nchangement=oui"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    fn src(id: &str, confiance: Confiance) -> Source {
        Source {
            id: id.into(),
            nom: format!("Nom {id}"),
            confiance,
            actif: true,
        }
    }

    fn p(id: &str, source: &str, signal: Signal, date: &str) -> Preuve {
        Preuve {
            famille: Famille::Chromium,
            id: id.into(),
            source: source.into(),
            signal,
            date: date.into(),
            url: String::new(),
            motif: None,
            vu: None,
            date_source: None,
        }
    }

    fn sources() -> Vec<Source> {
        vec![
            src("koi", Confiance::Forte),
            src("layerx", Confiance::Forte),
            src("liste", Confiance::Faible),
            src("boutique", Confiance::Faible),
        ]
    }

    const AUJ: &str = "2026-12-15";

    #[test]
    fn dates() {
        assert_eq!(jours("1970-01-01"), Some(0));
        assert_eq!(jours("2000-03-01"), Some(11_017));
        assert_eq!(
            jours("2026-12-15").unwrap() - jours("2025-12-15").unwrap(),
            365
        );
        assert_eq!(jours("2026-13-01"), None);
    }

    #[test]
    fn une_source_forte_seule_donne_malveillante() {
        let c = compiler(
            &sources(),
            &[p(A, "koi", Signal::Signalement, "2026-12-01")],
            &[],
            AUJ,
        )
        .unwrap();
        let e = &c.chromium[A];
        assert_eq!(e.niveau, Niveau::Malveillante);
        assert_eq!(e.source, "Nom koi");
        assert_eq!(e.depuis.as_deref(), Some("2026-12-01"));
    }

    #[test]
    fn preuve_revue_dans_sa_source_n_expire_pas() {
        let mut ancienne = p(A, "liste", Signal::Signalement, "2025-06-01");
        let c = compiler(&sources(), std::slice::from_ref(&ancienne), &[], AUJ).unwrap();
        assert!(c.chromium.is_empty(), "expirée sans rafraîchissement");
        ancienne.vu = Some("2026-10-01".into());
        let c = compiler(&sources(), &[ancienne], &[], AUJ).unwrap();
        assert_eq!(c.chromium[A].niveau, Niveau::Risquee);
        // « Depuis » reste la première observation.
        assert_eq!(c.chromium[A].depuis.as_deref(), Some("2025-06-01"));
    }

    #[test]
    fn date_de_la_source_affichee_sans_changer_l_expiration() {
        let mut preuve = p(A, "liste", Signal::Signalement, "2026-12-15");
        preuve.date_source = Some("2023-04-02".into());
        let c = compiler(&sources(), &[preuve.clone()], &[], AUJ).unwrap();
        assert_eq!(c.chromium[A].depuis.as_deref(), Some("2023-04-02"));
        // Une date de source illisible est ignorée.
        preuve.date_source = Some("avril 2023".into());
        let c = compiler(&sources(), &[preuve], &[], AUJ).unwrap();
        assert_eq!(c.chromium[A].depuis.as_deref(), Some("2026-12-15"));
    }

    #[test]
    fn source_forte_affichee_avant_une_faible_plus_ancienne() {
        let pr = [
            p(A, "liste", Signal::Signalement, "2026-11-01"),
            p(A, "koi", Signal::Signalement, "2026-12-01"),
        ];
        let c = compiler(&sources(), &pr, &[], AUJ).unwrap();
        assert_eq!(c.chromium[A].niveau, Niveau::Malveillante);
        assert_eq!(c.chromium[A].source, "Nom koi");
    }

    #[test]
    fn faibles_et_retrait_restent_risquee() {
        let pr = [
            p(A, "liste", Signal::Signalement, "2026-12-01"),
            p(A, "boutique", Signal::RetireeBoutique, "2026-12-08"),
        ];
        assert_eq!(
            compiler(&sources(), &pr, &[], AUJ).unwrap().chromium[A].niveau,
            Niveau::Risquee
        );
    }

    #[test]
    fn raison_publiee_dans_une_liste_fermee() {
        let raison = |motifs: &[(&str, &str)]| {
            let pr: Vec<Preuve> = motifs
                .iter()
                .map(|(source, motif)| {
                    let mut x = p(A, source, Signal::Signalement, "2026-12-01");
                    x.motif = Some((*motif).into());
                    x
                })
                .collect();
            let c = compiler(&sources(), &pr, &[], AUJ).unwrap();
            c.chromium[A].raison
        };
        assert_eq!(raison(&[("liste", "Malware")]), Some(Raison::Malveillant));
        assert_eq!(raison(&[("liste", " spyware ")]), Some(Raison::Espion));
        assert_eq!(raison(&[("liste", "Adware")]), Some(Raison::Publicitaire));
        // La plus grave de la même source.
        assert_eq!(
            raison(&[("liste", "Adware"), ("liste", "Spyware")]),
            Some(Raison::Espion)
        );
        // Un motif vague ou inconnu n'est pas publié, même tel quel.
        assert_eq!(raison(&[("liste", "Policy Violation")]), None);
        assert_eq!(raison(&[("liste", "<b>Autre</b>")]), None);
        // La raison d'une source n'est jamais attribuée à une autre : c'est
        // « koi », plus fiable, qui est affichée.
        assert_eq!(
            raison(&[("koi", "Adware"), ("liste", "Malware")]),
            Some(Raison::Publicitaire)
        );
        // Rien de plus dans l'entrée quand il n'y a pas de raison.
        let c = compiler(
            &sources(),
            &[p(A, "liste", Signal::Signalement, "2026-12-01")],
            &[],
            AUJ,
        )
        .unwrap();
        let v = serde_json::to_value(&c.chromium[A]).unwrap();
        assert!(v.get("raison").is_none());
    }

    #[test]
    fn retrait_seul_ne_produit_rien() {
        let pr = [p(A, "boutique", Signal::RetireeBoutique, "2026-12-08")];
        assert!(
            compiler(&sources(), &pr, &[], AUJ)
                .unwrap()
                .chromium
                .is_empty()
        );
    }

    #[test]
    fn expiration_des_risquees_seulement() {
        let pr = [
            p(A, "liste", Signal::Signalement, "2025-11-01"),
            p(B, "koi", Signal::Signalement, "2024-01-01"),
            p(B, "layerx", Signal::Signalement, "2024-01-02"),
        ];
        let c = compiler(&sources(), &pr, &[], AUJ).unwrap();
        assert!(!c.chromium.contains_key(A));
        assert_eq!(c.expirees, 1);
        assert_eq!(c.chromium[B].niveau, Niveau::Malveillante);
    }

    #[test]
    fn exception_retire_l_entree() {
        let pr = [
            p(A, "koi", Signal::Signalement, "2026-12-01"),
            p(A, "layerx", Signal::Signalement, "2026-12-02"),
        ];
        let ex = [Exception {
            famille: Famille::Chromium,
            id: A.into(),
        }];
        let c = compiler(&sources(), &pr, &ex, AUJ).unwrap();
        assert!(c.chromium.is_empty());
        assert_eq!(c.exclues, 1);
    }

    #[test]
    fn preuves_invalides_ecartees() {
        let mut inactive = src("vieille", Confiance::Forte);
        inactive.actif = false;
        let mut s = sources();
        s.push(inactive);
        let pr = [
            p("pas-un-id", "koi", Signal::Signalement, "2026-12-01"),
            p(A, "inconnue", Signal::Signalement, "2026-12-01"),
            p(A, "vieille", Signal::Signalement, "2026-12-01"),
            p(A, "koi", Signal::Signalement, "hier"),
        ];
        let c = compiler(&s, &pr, &[], AUJ).unwrap();
        assert!(c.chromium.is_empty());
        assert_eq!(c.ecartees, 4);
    }

    #[test]
    fn cycle_de_vie_repris_de_l_application() {
        let d = tempfile::tempdir().unwrap();
        let rep = d.path().join("reputation");
        std::fs::create_dir_all(rep.join("preuves")).unwrap();
        for (nom, texte) in [
            ("sources.json", "[]"),
            ("exceptions.jsonl", ""),
            ("derniere-version.json", r#"{"version":"0.2.0"}"#),
            ("preuves/chromium.jsonl", ""),
            ("preuves/firefox.jsonl", ""),
        ] {
            std::fs::write(rep.join(nom), texte).unwrap();
        }
        // Charge publiée avec une ancienne date de fin de l'ESU.
        let mut ancienne: serde_json::Value = serde_json::from_str(include_str!(
            "../../../crates/reputation/donnees/charge.json"
        ))
        .unwrap();
        ancienne["extensions"] = serde_json::json!({ "chromium": {}, "firefox": {} });
        ancienne["cycleDeVie"]["revision"] = "2026-12-10".into();
        ancienne["cycleDeVie"]["esuWindows10"]["finGrandPublic"] = "2026-10-13".into();
        let charge = d.path().join("charge.json");
        let base = d.path().join("base.json");
        std::fs::write(&charge, ancienne.to_string()).unwrap();
        let signee = serde_json::json!({ "charge": ancienne.to_string() });
        std::fs::write(&base, signee.to_string()).unwrap();

        let rendu = commande(&rep, &charge, &base, "2026-12-29", false).unwrap();
        assert!(rendu.ends_with("changement=oui"), "{rendu}");
        let sortie: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&charge).unwrap()).unwrap();
        let table: serde_json::Value = serde_json::from_str(CYCLE_DE_VIE).unwrap();
        assert_eq!(sortie["cycleDeVie"], table);
        let outils = sortie["accesDistance"].as_array().unwrap();
        let tv = outils.iter().find(|o| o["id"] == "teamviewer").unwrap();
        assert!(
            tv["executables"]
                .as_array()
                .unwrap()
                .contains(&"teamviewerqs.exe".into())
        );
        assert_eq!(tv["desinstallation"][0], "TeamViewer");
        assert_eq!(tv["signataireSuffit"], true);
        assert_eq!(sortie["derniereVersion"], "0.2.0");
        let sc = outils.iter().find(|o| o["id"] == "screenconnect").unwrap();
        assert_eq!(sc["services"][0], "ScreenConnect Client");

        // Une fois publiée, la même table ne crée pas de nouvelle révision.
        let signee = serde_json::json!({ "charge": sortie.to_string() });
        std::fs::write(&base, signee.to_string()).unwrap();
        let rendu = commande(&rep, &charge, &base, "2026-12-30", false).unwrap();
        assert!(rendu.ends_with("changement=non"), "{rendu}");

        // Une version de Diwall publiée depuis en crée une ; un numéro
        // illisible arrête la publication.
        let version = rep.join("derniere-version.json");
        std::fs::write(&version, r#"{"version":"0.2.1"}"#).unwrap();
        let rendu = commande(&rep, &charge, &base, "2026-12-31", false).unwrap();
        assert!(rendu.ends_with("changement=oui"), "{rendu}");
        std::fs::write(&version, r#"{"version":"bientôt"}"#).unwrap();
        assert!(commande(&rep, &charge, &base, "2026-12-31", false).is_err());
    }

    #[test]
    fn raison_inconnue_seulement_si_aucune_source_ne_la_donne() {
        let motif = |m: &str| Preuve {
            motif: Some(m.into()),
            ..p(A, "liste", Signal::Signalement, "2026-12-01")
        };
        let rendu = |pr: &[Preuve]| {
            let c = compiler(&sources(), pr, &[], AUJ).unwrap();
            (c.chromium[A].niveau, c.chromium[A].sans_raison)
        };
        assert_eq!(rendu(&[motif("Policy Violation")]), (Niveau::Risquee, true));
        assert_eq!(rendu(&[motif("Adware")]), (Niveau::Risquee, false));
        assert_eq!(
            rendu(&[motif("Policy Violation"), motif("Spyware")]),
            (Niveau::Risquee, false)
        );
        let forte = p(A, "koi", Signal::Signalement, "2026-12-01");
        assert_eq!(
            rendu(&[motif("Policy Violation"), forte]),
            (Niveau::Malveillante, false)
        );
    }

    #[test]
    fn jamais_saine() {
        let pr = [p(A, "liste", Signal::Signalement, "2026-12-01")];
        let c = compiler(&sources(), &pr, &[], AUJ).unwrap();
        assert!(c.chromium.values().all(|e| e.niveau != Niveau::Saine));
    }
    /// Lancé par la release (`--ignored`) : entre la fusion d'un outil et
    /// la publication de la liste, l'écart est normal.
    #[test]
    #[ignore = "contrôle de release : la liste livrée suit le catalogue"]
    fn liste_livree_a_jour() {
        let livree = reputation::charger(None, &|p| p.display().to_string());
        assert_eq!(
            livree.base.acces_distance(),
            outils_distance(CATALOGUE).unwrap(),
            "publier la base avant de poser le tag"
        );
    }
}
