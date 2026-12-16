//! Historique des analyses (VIG-50) et calcul des écarts (VIG-51).
//!
//! Rôle : enregistrer chaque [`Rapport`] dans le dossier de données de
//! Diwall (`%LOCALAPPDATA%\Diwall\historique\`), un fichier JSON par
//! analyse, puis le comparer à l'analyse précédente ([`ecart::comparer`]).
//! Voir `docs/adr/0002-historique.md` pour le choix du format.
//!
//! Invariants :
//! - le dossier est **injecté** (racine des données), indépendant de
//!   l'emplacement de l'exe : une nouvelle version de l'exe retrouve
//!   l'historique ;
//! - chaque fichier porte `versionFormat` ; un fichier d'un format plus
//!   récent que l'application n'est ni lu, ni réécrit, ni purgé ;
//! - un fichier illisible n'est jamais effacé : il est renommé
//!   `<nom>.illisible-<horodatage>` et un [`Avis`] le signale ;
//! - au-delà de [`Reglages::conservation`] analyses (24 par défaut, HIS-03,
//!   réglable de 5 à 100, cahier 1.4), les plus anciennes sont supprimées
//!   après l'enregistrement de la nouvelle ; une analyse **épinglée**
//!   ([`epingles`]) n'est jamais purgée et ne compte pas dans ce nombre.
//!
//! Ce qu'elle ne fait PAS : aucune analyse, aucun accès hors du dossier de
//! données (crate `store`), aucune dépendance à Tauri.

pub mod approbations;
pub mod ecart;
pub mod epingles;
pub mod evolution;

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use noyau::{Rapport, VERSION_FORMAT};
use serde::{Deserialize, Serialize};
use store::{CheminRelatif, ErreurStore, Store};

pub use ecart::{
    Changement, DiffAttribut, Ecart, ModuleNonCompare, Nature, RaisonNonCompare, comparer, gravite,
};

/// Sous-dossier de la racine des données.
pub const DOSSIER: &str = "historique";
const PREFIXE: &str = "scan-";
const EXTENSION: &str = ".json";

/// Réglages ajustables par les tests.
#[derive(Debug, Clone)]
pub struct Reglages {
    /// Nombre d'analyses conservées (au moins 1 ; 24 par défaut, HIS-03).
    pub conservation: usize,
    /// Taille maximale d'un fichier d'analyse relu.
    pub taille_max: u64,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            conservation: 24,
            taille_max: 32 * 1024 * 1024,
        }
    }
}

/// Bornes de la conservation réglable (cahier 1.4).
pub const CONSERVATION_MIN: usize = 5;
pub const CONSERVATION_MAX: usize = 100;

/// Une analyse conservée, telle qu'on la liste (sans la relire).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct AnalyseConservee {
    /// Début de l'analyse ; sert d'identifiant.
    pub date_unix_ms: f64,
    /// Libellé si l'analyse est épinglée comme référence.
    pub epingle: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ErreurHistorique {
    #[error(transparent)]
    Store(#[from] ErreurStore),
    #[error("sérialisation du rapport : {0}")]
    Serialisation(String),
}

/// Signalement à l'utilisateur, jamais bloquant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Avis {
    /// Fichier illisible, renommé pour ne pas le perdre.
    #[serde(rename_all = "camelCase")]
    MisDeCote {
        fichier: String,
        nouveau_nom: String,
    },
    /// Analyse enregistrée par une version plus récente de Diwall : ignorée,
    /// conservée telle quelle.
    #[serde(rename_all = "camelCase")]
    FormatPlusRecent { fichier: String, version: u32 },
}

/// Ce qu'on sait de l'historique sans relire les analyses.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Resume {
    pub nombre_analyses: u32,
    pub derniere_unix_ms: Option<f64>,
}

/// Résultat de la comparaison d'une nouvelle analyse à l'historique.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Comparaison {
    /// Aucune analyse précédente lisible : celle-ci sert de référence.
    PremiereAnalyse,
    Ecart {
        ecart: Ecart,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Bilan {
    pub comparaison: Comparaison,
    pub avis: Vec<Avis>,
}

/// En-tête lu avant le rapport complet, pour refuser un format inconnu
/// sans tenter de l'interpréter.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entete {
    version_format: u32,
}

enum Lecture {
    Ok(Box<Rapport>),
    Ignore(Avis),
    /// Fichier disparu entre la liste et la lecture.
    Absent,
}

#[derive(Debug, Clone)]
pub struct Historique {
    store: Store,
    reglages: Reglages,
}

fn dossier() -> Result<CheminRelatif, ErreurStore> {
    CheminRelatif::new(DOSSIER)
}

/// Horodatage (ms) encodé dans un nom `scan-<ms>.json`.
fn horodatage(nom: &str) -> Option<u64> {
    let ms = nom.strip_prefix(PREFIXE)?.strip_suffix(EXTENSION)?;
    if ms.is_empty() || !ms.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    ms.parse().ok()
}

fn maintenant_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

impl Historique {
    /// `racine` : dossier de données de l'application (`%LOCALAPPDATA%\Diwall`).
    pub fn new(racine: impl Into<PathBuf>, reglages: Reglages) -> Self {
        Self {
            store: Store::new(racine),
            reglages,
        }
    }

    /// Même historique, avec une autre conservation (bornée).
    pub fn avec_conservation(mut self, n: usize) -> Self {
        self.reglages.conservation = n.clamp(CONSERVATION_MIN, CONSERVATION_MAX);
        self
    }

    /// Analyses conservées, de la plus récente à la plus ancienne, avec
    /// leur épingle éventuelle. Ne relit pas les analyses.
    pub fn analyses(&self) -> Result<(Vec<AnalyseConservee>, Vec<Avis>), ErreurHistorique> {
        let (epingles, avis) = self.epingles()?;
        let liste = self
            .noms()?
            .iter()
            .filter_map(|n| horodatage(n))
            .map(|t| AnalyseConservee {
                date_unix_ms: t as f64,
                epingle: epingles
                    .iter()
                    .find(|e| e.date_unix_ms == t)
                    .map(|e| e.libelle.clone()),
            })
            .collect();
        Ok((liste, avis))
    }

    /// Relit l'analyse commencée à `date_unix_ms` (identifiant donné par
    /// [`Historique::analyses`]). `None` si elle n'existe plus ou n'est pas
    /// lisible (l'avis le dit).
    pub fn lire_analyse(
        &self,
        date_unix_ms: u64,
    ) -> Result<(Option<Rapport>, Vec<Avis>), ErreurHistorique> {
        let Some(nom) = self
            .noms()?
            .into_iter()
            .find(|n| horodatage(n) == Some(date_unix_ms))
        else {
            return Ok((None, Vec::new()));
        };
        Ok(match self.lire(&nom)? {
            Lecture::Ok(r) => (Some(*r), Vec::new()),
            Lecture::Ignore(a) => (None, vec![a]),
            Lecture::Absent => (None, Vec::new()),
        })
    }

    /// Noms des fichiers d'analyse, du plus récent au plus ancien.
    fn noms(&self) -> Result<Vec<String>, ErreurHistorique> {
        let mut noms: Vec<(u64, String)> = self
            .store
            .lister(&dossier()?)?
            .into_iter()
            .filter_map(|n| horodatage(&n).map(|t| (t, n)))
            .collect();
        noms.sort_by(|a, b| b.cmp(a));
        Ok(noms.into_iter().map(|(_, n)| n).collect())
    }

    pub fn resume(&self) -> Result<Resume, ErreurHistorique> {
        let noms = self.noms()?;
        Ok(Resume {
            nombre_analyses: u32::try_from(noms.len()).unwrap_or(u32::MAX),
            derniere_unix_ms: noms.first().and_then(|n| horodatage(n)).map(|t| t as f64),
        })
    }

    /// Met un fichier de côté (jamais d'effacement d'un fichier illisible).
    fn mettre_de_cote(&self, nom: &str) -> Result<Avis, ErreurHistorique> {
        let d = dossier()?;
        let horodatage = maintenant_ms();
        let mut nouveau_nom = format!("{nom}.illisible-{horodatage}");
        let mut n = 1;
        while self.store.existe(&d.joindre(&nouveau_nom)?) {
            nouveau_nom = format!("{nom}.illisible-{horodatage}-{n}");
            n += 1;
        }
        self.store
            .renommer(&d.joindre(nom)?, &d.joindre(&nouveau_nom)?)?;
        tracing::warn!(fichier = nom, "analyse illisible mise de côté");
        Ok(Avis::MisDeCote {
            fichier: nom.to_owned(),
            nouveau_nom,
        })
    }

    fn lire(&self, nom: &str) -> Result<Lecture, ErreurHistorique> {
        let chemin = dossier()?.joindre(nom)?;
        let octets = match self.store.lire(&chemin, self.reglages.taille_max) {
            Ok(Some(o)) => o,
            // Disparu entre la liste et la lecture : rien à signaler.
            Ok(None) => return Ok(Lecture::Absent),
            Err(ErreurStore::TropVolumineux { .. }) => {
                return Ok(Lecture::Ignore(self.mettre_de_cote(nom)?));
            }
            Err(e) => return Err(e.into()),
        };
        match serde_json::from_slice::<Entete>(&octets) {
            Ok(e) if e.version_format > VERSION_FORMAT => {
                tracing::warn!(
                    fichier = nom,
                    version = e.version_format,
                    "analyse d'un format plus récent ignorée"
                );
                return Ok(Lecture::Ignore(Avis::FormatPlusRecent {
                    fichier: nom.to_owned(),
                    version: e.version_format,
                }));
            }
            Ok(e) if e.version_format == VERSION_FORMAT => {}
            // Format inconnu (0, absent) ou JSON invalide.
            _ => return Ok(Lecture::Ignore(self.mettre_de_cote(nom)?)),
        }
        match serde_json::from_slice::<Rapport>(&octets) {
            Ok(r) => Ok(Lecture::Ok(Box::new(r))),
            Err(_) => Ok(Lecture::Ignore(self.mettre_de_cote(nom)?)),
        }
    }

    /// Supprime toutes les analyses enregistrées (« Tout effacer », VIG-54),
    /// copies mises de côté et formats plus récents compris : l'utilisateur
    /// l'a demandé explicitement. Ne touche à rien hors de `historique/`.
    pub fn effacer(&self) -> Result<(), ErreurHistorique> {
        let d = dossier()?;
        for nom in self.store.lister(&d)? {
            if nom.starts_with(PREFIXE) || nom.starts_with(epingles::FICHIER) {
                self.store.supprimer(&d.joindre(&nom)?)?;
            }
        }
        Ok(())
    }

    /// Dernière analyse lisible, avec les avis rencontrés en chemin.
    pub fn derniere(&self) -> Result<(Option<Rapport>, Vec<Avis>), ErreurHistorique> {
        let mut avis = Vec::new();
        for nom in self.noms()? {
            match self.lire(&nom)? {
                Lecture::Ok(r) => return Ok((Some(*r), avis)),
                Lecture::Ignore(a) => avis.push(a),
                Lecture::Absent => {}
            }
        }
        Ok((None, avis))
    }

    /// Enregistre `rapport`, le compare à l'analyse précédente lisible, puis
    /// purge au-delà de la conservation.
    pub fn enregistrer_et_comparer(&self, rapport: &Rapport) -> Result<Bilan, ErreurHistorique> {
        let (precedent, avis) = self.derniere()?;
        self.conclure(precedent, avis, rapport)
    }

    /// Comme [`Self::enregistrer_et_comparer`], après avoir ajouté au
    /// rapport les signes tirés de l'analyse précédente
    /// ([`evolution::appliquer`]) : ils sont enregistrés avec lui.
    pub fn evoluer_enregistrer_et_comparer(
        &self,
        rapport: &mut Rapport,
    ) -> Result<Bilan, ErreurHistorique> {
        let (precedent, avis) = self.derniere()?;
        if let Some(p) = &precedent {
            evolution::appliquer(p, rapport);
        }
        self.conclure(precedent, avis, rapport)
    }

    fn conclure(
        &self,
        precedent: Option<Rapport>,
        mut avis: Vec<Avis>,
        rapport: &Rapport,
    ) -> Result<Bilan, ErreurHistorique> {
        self.enregistrer(rapport)?;
        avis.extend(self.purger()?);
        let comparaison = match precedent {
            Some(p) => Comparaison::Ecart {
                ecart: comparer(&p, rapport),
            },
            None => Comparaison::PremiereAnalyse,
        };
        Ok(Bilan { comparaison, avis })
    }

    fn enregistrer(&self, rapport: &Rapport) -> Result<String, ErreurHistorique> {
        let octets = serde_json::to_vec(rapport)
            .map_err(|e| ErreurHistorique::Serialisation(e.to_string()))?;
        let d = dossier()?;
        let existants = self.noms()?;
        // Horodatage du début du scan ; décalé d'1 ms en cas de collision.
        let mut t = if rapport.debut_unix_ms.is_finite() && rapport.debut_unix_ms > 0.0 {
            rapport.debut_unix_ms as u64
        } else {
            u64::try_from(maintenant_ms()).unwrap_or(0)
        };
        let nom = loop {
            let nom = format!("{PREFIXE}{t:016}{EXTENSION}");
            if !existants.contains(&nom) {
                break nom;
            }
            t = t.saturating_add(1);
        };
        self.store.ecrire(&d.joindre(&nom)?, &octets)?;
        tracing::info!(octets = octets.len(), "analyse enregistrée");
        Ok(nom)
    }

    /// Supprime les analyses les plus anciennes au-delà de la conservation.
    /// Un fichier d'un format plus récent n'est jamais supprimé ; un fichier
    /// illisible est mis de côté, pas supprimé.
    fn purger(&self) -> Result<Vec<Avis>, ErreurHistorique> {
        let garder = self.reglages.conservation.max(1);
        let d = dossier()?;
        let lues = self.lire_epingles()?;
        let mut avis = lues.avis;
        // Épingles illisibles : purge suspendue plutôt que risquer de
        // supprimer une référence.
        let Some(epingles) = lues.epingles else {
            tracing::warn!("épingles indisponibles : purge suspendue");
            return Ok(avis);
        };
        let epinglee = |nom: &str| {
            horodatage(nom).is_some_and(|t| epingles.iter().any(|e| e.date_unix_ms == t))
        };
        let mut supprimes = 0usize;
        let candidats: Vec<String> = self.noms()?.into_iter().filter(|n| !epinglee(n)).collect();
        for nom in candidats.into_iter().skip(garder) {
            match self.lire(&nom)? {
                Lecture::Ok(_) => {
                    self.store.supprimer(&d.joindre(&nom)?)?;
                    supprimes += 1;
                }
                Lecture::Ignore(a) => avis.push(a),
                Lecture::Absent => {}
            }
        }
        if supprimes > 0 {
            tracing::info!(supprimes, "anciennes analyses purgées");
        }
        Ok(avis)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use noyau::{CleElement, Element, Genre, ResultatModule, Statut};
    use std::fs;

    fn rapport(t: f64, version: &str) -> Rapport {
        let cle = CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Default", "a"]);
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: t,
            duree_ms: 3,
            modules: vec![ResultatModule {
                module: "extensions".into(),
                statut: Statut::Complet,
                elements: vec![
                    Element::nouveau(cle, Genre::ExtensionChromium, "A")
                        .attribut_suivi("version", version),
                ],
                avertissements: Vec::new(),
                duree_ms: 1,
            }],
        }
    }

    fn fichiers(racine: &std::path::Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(racine.join(DOSSIER))
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        v.sort();
        v
    }

    #[test]
    fn effacer_supprime_toutes_les_analyses_et_rien_d_autre() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        h.enregistrer_et_comparer(&rapport(1000.0, "1")).unwrap();
        h.enregistrer_et_comparer(&rapport(2000.0, "1")).unwrap();
        fs::write(
            tmp.path().join(DOSSIER).join("scan-3.json.illisible-4"),
            b"x",
        )
        .unwrap();
        fs::write(tmp.path().join(DOSSIER).join("note.txt"), b"x").unwrap();
        fs::write(tmp.path().join("ailleurs.json"), b"x").unwrap();
        h.effacer().unwrap();
        assert_eq!(fichiers(tmp.path()), ["note.txt"]);
        assert!(tmp.path().join("ailleurs.json").exists());
        assert_eq!(h.resume().unwrap().nombre_analyses, 0);
        // Sans dossier : rien à faire, pas d'erreur.
        Historique::new(tmp.path().join("absent"), Reglages::default())
            .effacer()
            .unwrap();
    }

    #[test]
    fn premiere_analyse_puis_ecart() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        assert_eq!(
            h.resume().unwrap(),
            Resume {
                nombre_analyses: 0,
                derniere_unix_ms: None
            }
        );

        let b = h.enregistrer_et_comparer(&rapport(1000.0, "1")).unwrap();
        assert_eq!(b.comparaison, Comparaison::PremiereAnalyse);
        assert!(b.avis.is_empty());

        let b = h.enregistrer_et_comparer(&rapport(2000.0, "2")).unwrap();
        let Comparaison::Ecart { ecart } = b.comparaison else {
            panic!("écart attendu");
        };
        assert_eq!(ecart.changements.len(), 1);
        assert_eq!(ecart.changements[0].nature, Nature::Modification);
        assert_eq!(ecart.precedent_unix_ms, 1000.0);

        let r = h.resume().unwrap();
        assert_eq!(r.nombre_analyses, 2);
        assert_eq!(r.derniere_unix_ms, Some(2000.0));
        assert_eq!(h.derniere().unwrap().0.unwrap().debut_unix_ms, 2000.0);
    }

    #[test]
    fn collision_d_horodatage() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        h.enregistrer_et_comparer(&rapport(5.0, "1")).unwrap();
        h.enregistrer_et_comparer(&rapport(5.0, "1")).unwrap();
        assert_eq!(
            fichiers(tmp.path()),
            vec!["scan-0000000000000005.json", "scan-0000000000000006.json"]
        );
    }

    #[test]
    fn purge_au_dela_de_la_conservation() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(
            tmp.path(),
            Reglages {
                conservation: 3,
                ..Reglages::default()
            },
        );
        for t in 1..=5 {
            h.enregistrer_et_comparer(&rapport(f64::from(t), "1"))
                .unwrap();
        }
        assert_eq!(
            fichiers(tmp.path()),
            vec![
                "scan-0000000000000003.json",
                "scan-0000000000000004.json",
                "scan-0000000000000005.json"
            ]
        );
    }

    #[test]
    fn conservation_par_defaut_24() {
        assert!(Reglages::default().conservation >= 24);
    }

    #[test]
    fn fichier_illisible_mis_de_cote_jamais_efface() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        h.enregistrer_et_comparer(&rapport(1.0, "1")).unwrap();
        let d = tmp.path().join(DOSSIER);
        fs::write(d.join("scan-0000000000000002.json"), b"{ pas du json").unwrap();

        let b = h.enregistrer_et_comparer(&rapport(3.0, "2")).unwrap();
        // L'écart se fait avec la dernière analyse lisible.
        let Comparaison::Ecart { ecart } = b.comparaison else {
            panic!("écart attendu");
        };
        assert_eq!(ecart.precedent_unix_ms, 1.0);
        assert!(
            matches!(&b.avis[..], [Avis::MisDeCote { fichier, .. }] if fichier == "scan-0000000000000002.json")
        );

        let noms = fichiers(tmp.path());
        assert_eq!(noms.len(), 3);
        let mis_de_cote = noms
            .iter()
            .find(|n| n.starts_with("scan-0000000000000002.json.illisible-"))
            .unwrap();
        assert_eq!(fs::read(d.join(mis_de_cote)).unwrap(), b"{ pas du json");
    }

    #[test]
    fn format_plus_recent_ni_lu_ni_purge() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(
            tmp.path(),
            Reglages {
                conservation: 1,
                ..Reglages::default()
            },
        );
        let d = tmp.path().join(DOSSIER);
        fs::create_dir_all(&d).unwrap();
        let futur = br#"{"versionFormat": 99, "nouveauChamp": true}"#;
        fs::write(d.join("scan-0000000000000001.json"), futur).unwrap();

        let b = h.enregistrer_et_comparer(&rapport(2.0, "1")).unwrap();
        assert_eq!(b.comparaison, Comparaison::PremiereAnalyse);
        assert!(b.avis.contains(&Avis::FormatPlusRecent {
            fichier: "scan-0000000000000001.json".into(),
            version: 99
        }));
        // Ni supprimé par la purge (conservation 1), ni réécrit.
        assert_eq!(
            fs::read(d.join("scan-0000000000000001.json")).unwrap(),
            futur
        );
    }

    #[test]
    fn fichiers_etrangers_ignores() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        let d = tmp.path().join(DOSSIER);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("notes.txt"), b"x").unwrap();
        fs::write(d.join("scan-abc.json"), b"x").unwrap();
        assert_eq!(h.resume().unwrap().nombre_analyses, 0);
        h.enregistrer_et_comparer(&rapport(1.0, "1")).unwrap();
        assert!(fichiers(tmp.path()).contains(&"notes.txt".to_owned()));
    }
}
