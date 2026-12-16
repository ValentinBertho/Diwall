//! Analyses épinglées comme référence (cahier 1.4), par exemple « après
//! réinstallation ».
//!
//! Fichier `historique/epingles.json`, à côté des analyses. Une analyse
//! épinglée n'est jamais purgée et ne compte pas dans la conservation. Si
//! le fichier est illisible ou d'un format plus récent, la purge est
//! **suspendue** : mieux vaut garder trop d'analyses que perdre une
//! référence.
//!
//! Ce qu'il ne fait PAS : changer la comparaison par défaut (toujours
//! l'analyse précédente) ; l'épingle sert à retrouver et garder une
//! référence, choisie ensuite dans l'écran Changements.

use serde::{Deserialize, Serialize};

use crate::{Avis, ErreurHistorique, Historique, Lecture, dossier, horodatage};

/// Fichier des épingles, dans le dossier de l'historique.
pub const FICHIER: &str = "epingles.json";
const VERSION_FORMAT: u32 = 1;
const TAILLE_MAX: u64 = 256 * 1024;
/// Nombre maximal d'épingles.
pub const EPINGLES_MAX: usize = 10;
/// Longueur maximale d'un libellé, en caractères.
pub const LIBELLE_MAX: usize = 60;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Epingle {
    pub date_unix_ms: u64,
    pub libelle: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fichier {
    version_format: u32,
    #[serde(default)]
    epingles: Vec<Epingle>,
}

#[derive(Debug, thiserror::Error)]
pub enum ErreurEpingle {
    #[error("analyse introuvable")]
    AnalyseInconnue,
    #[error("libellé vide ou trop long")]
    LibelleInvalide,
    #[error("trop d'analyses épinglées")]
    TropDEpingles,
    #[error("fichier d'épingles illisible ou d'un format plus récent")]
    FichierIndisponible,
    #[error(transparent)]
    Historique(#[from] ErreurHistorique),
}

impl From<store::ErreurStore> for ErreurEpingle {
    fn from(e: store::ErreurStore) -> Self {
        Self::Historique(e.into())
    }
}

/// Libellé normalisé : espaces de bord retirés, ni vide, ni trop long, sans
/// caractère de contrôle.
pub fn normaliser_libelle(libelle: &str) -> Result<String, ErreurEpingle> {
    let l = libelle.trim();
    if l.is_empty() || l.chars().count() > LIBELLE_MAX || l.chars().any(char::is_control) {
        return Err(ErreurEpingle::LibelleInvalide);
    }
    Ok(l.to_owned())
}

/// Lecture du fichier : `None` si on ne peut pas s'y fier (illisible, mis
/// de côté, ou format plus récent).
pub(crate) struct Lues {
    pub(crate) epingles: Option<Vec<Epingle>>,
    pub(crate) avis: Vec<Avis>,
}

impl Historique {
    fn chemin_epingles() -> Result<store::CheminRelatif, store::ErreurStore> {
        dossier()?.joindre(FICHIER)
    }

    pub(crate) fn lire_epingles(&self) -> Result<Lues, ErreurHistorique> {
        let octets = match self.store.lire(&Self::chemin_epingles()?, TAILLE_MAX) {
            Ok(Some(o)) => o,
            Ok(None) => {
                return Ok(Lues {
                    epingles: Some(Vec::new()),
                    avis: Vec::new(),
                });
            }
            Err(store::ErreurStore::TropVolumineux { .. }) => {
                return Ok(Lues {
                    epingles: None,
                    avis: vec![self.mettre_de_cote(FICHIER)?],
                });
            }
            Err(e) => return Err(e.into()),
        };
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Entete {
            version_format: u32,
        }
        match serde_json::from_slice::<Entete>(&octets) {
            Ok(e) if e.version_format > VERSION_FORMAT => {
                return Ok(Lues {
                    epingles: None,
                    avis: vec![Avis::FormatPlusRecent {
                        fichier: FICHIER.to_owned(),
                        version: e.version_format,
                    }],
                });
            }
            Ok(e) if e.version_format == VERSION_FORMAT => {}
            _ => {
                return Ok(Lues {
                    epingles: None,
                    avis: vec![self.mettre_de_cote(FICHIER)?],
                });
            }
        }
        match serde_json::from_slice::<Fichier>(&octets) {
            Ok(f) => Ok(Lues {
                epingles: Some(f.epingles),
                avis: Vec::new(),
            }),
            Err(_) => Ok(Lues {
                epingles: None,
                avis: vec![self.mettre_de_cote(FICHIER)?],
            }),
        }
    }

    /// Épingles enregistrées (vide si le fichier est indisponible), avec
    /// les avis rencontrés.
    pub fn epingles(&self) -> Result<(Vec<Epingle>, Vec<Avis>), ErreurHistorique> {
        let l = self.lire_epingles()?;
        Ok((l.epingles.unwrap_or_default(), l.avis))
    }

    fn modifier_epingles(
        &self,
        f: impl FnOnce(&mut Vec<Epingle>) -> Result<(), ErreurEpingle>,
    ) -> Result<(), ErreurEpingle> {
        let mut liste = self
            .lire_epingles()?
            .epingles
            .ok_or(ErreurEpingle::FichierIndisponible)?;
        f(&mut liste)?;
        // Épingles d'analyses disparues (effacées à la main) : retirées.
        let existantes: Vec<u64> = self.noms()?.iter().filter_map(|n| horodatage(n)).collect();
        liste.retain(|e| existantes.contains(&e.date_unix_ms));
        liste.sort_by_key(|e| std::cmp::Reverse(e.date_unix_ms));
        let octets = serde_json::to_vec_pretty(&Fichier {
            version_format: VERSION_FORMAT,
            epingles: liste,
        })
        .map_err(|e| ErreurHistorique::Serialisation(e.to_string()))?;
        self.store.ecrire(&Self::chemin_epingles()?, &octets)?;
        Ok(())
    }

    /// Épingle (ou renomme) l'analyse commencée à `date_unix_ms`.
    pub fn epingler(&self, date_unix_ms: u64, libelle: &str) -> Result<(), ErreurEpingle> {
        let libelle = normaliser_libelle(libelle)?;
        let nom = self
            .noms()?
            .into_iter()
            .find(|n| horodatage(n) == Some(date_unix_ms))
            .ok_or(ErreurEpingle::AnalyseInconnue)?;
        // On n'épingle qu'une analyse lisible.
        if !matches!(self.lire(&nom)?, Lecture::Ok(_)) {
            return Err(ErreurEpingle::AnalyseInconnue);
        }
        self.modifier_epingles(|l| {
            if let Some(e) = l.iter_mut().find(|e| e.date_unix_ms == date_unix_ms) {
                e.libelle = libelle;
                return Ok(());
            }
            if l.len() >= EPINGLES_MAX {
                return Err(ErreurEpingle::TropDEpingles);
            }
            l.push(Epingle {
                date_unix_ms,
                libelle,
            });
            Ok(())
        })?;
        tracing::info!("analyse épinglée");
        Ok(())
    }

    /// Retire l'épingle (sans effet si elle n'existe pas). L'analyse
    /// redevient soumise à la conservation à la prochaine analyse.
    pub fn desepingler(&self, date_unix_ms: u64) -> Result<(), ErreurEpingle> {
        self.modifier_epingles(|l| {
            l.retain(|e| e.date_unix_ms != date_unix_ms);
            Ok(())
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::{Reglages, VERSION_FORMAT as FORMAT_RAPPORT};
    use noyau::{Rapport, ResultatModule, Statut};

    fn rapport(t: f64) -> Rapport {
        Rapport {
            version_format: FORMAT_RAPPORT,
            debut_unix_ms: t,
            duree_ms: 1,
            modules: vec![ResultatModule {
                module: "m".into(),
                statut: Statut::Complet,
                elements: vec![],
                avertissements: vec![],
                duree_ms: 0,
            }],
        }
    }

    fn historique(d: &std::path::Path) -> Historique {
        Historique::new(
            d,
            Reglages {
                conservation: 1,
                ..Reglages::default()
            },
        )
    }

    #[test]
    fn epingler_lister_et_purge() {
        let d = tempfile::tempdir().unwrap();
        // Conservation 1 : bornée à 5 par avec_conservation, mais pas ici.
        let h = historique(d.path());
        h.enregistrer_et_comparer(&rapport(1000.0)).unwrap();
        h.epingler(1000, "  après réinstallation ").unwrap();
        for t in [2000.0, 3000.0, 4000.0] {
            h.enregistrer_et_comparer(&rapport(t)).unwrap();
        }
        let (liste, avis) = h.analyses().unwrap();
        assert!(avis.is_empty());
        let dates: Vec<f64> = liste.iter().map(|a| a.date_unix_ms).collect();
        // La plus récente (conservation 1) et l'épinglée, jamais purgée.
        assert_eq!(dates, vec![4000.0, 1000.0]);
        assert_eq!(liste[1].epingle.as_deref(), Some("après réinstallation"));
        assert!(h.lire_analyse(1000).unwrap().0.is_some());
        assert!(h.lire_analyse(2000).unwrap().0.is_none());

        // Renommer, puis retirer : l'analyse redevient purgeable.
        h.epingler(1000, "référence").unwrap();
        assert_eq!(h.epingles().unwrap().0[0].libelle, "référence");
        h.desepingler(1000).unwrap();
        h.enregistrer_et_comparer(&rapport(5000.0)).unwrap();
        let dates: Vec<f64> = h
            .analyses()
            .unwrap()
            .0
            .iter()
            .map(|a| a.date_unix_ms)
            .collect();
        assert_eq!(dates, vec![5000.0]);
    }

    #[test]
    fn refus() {
        let d = tempfile::tempdir().unwrap();
        let h = historique(d.path());
        h.enregistrer_et_comparer(&rapport(1000.0)).unwrap();
        assert!(matches!(
            h.epingler(9, "x"),
            Err(ErreurEpingle::AnalyseInconnue)
        ));
        assert!(matches!(
            h.epingler(1000, "   "),
            Err(ErreurEpingle::LibelleInvalide)
        ));
        let long = "x".repeat(LIBELLE_MAX + 1);
        assert!(matches!(
            h.epingler(1000, &long),
            Err(ErreurEpingle::LibelleInvalide)
        ));
        assert!(matches!(
            h.epingler(1000, "a\nb"),
            Err(ErreurEpingle::LibelleInvalide)
        ));
    }

    #[test]
    fn fichier_illisible_suspend_la_purge() {
        let d = tempfile::tempdir().unwrap();
        let h = historique(d.path());
        h.enregistrer_et_comparer(&rapport(1000.0)).unwrap();
        h.epingler(1000, "réf").unwrap();
        std::fs::write(d.path().join(crate::DOSSIER).join(FICHIER), b"{abime").unwrap();
        let b = h.enregistrer_et_comparer(&rapport(2000.0)).unwrap();
        assert!(b.avis.iter().any(|a| matches!(a, Avis::MisDeCote { .. })));
        // Purge suspendue : la référence est toujours là, l'avis l'a dit.
        let dates: Vec<f64> = h
            .analyses()
            .unwrap()
            .0
            .iter()
            .map(|a| a.date_unix_ms)
            .collect();
        assert_eq!(dates, vec![2000.0, 1000.0]);
    }

    #[test]
    fn conservation_bornee() {
        let d = tempfile::tempdir().unwrap();
        let h = Historique::new(d.path(), Reglages::default()).avec_conservation(1);
        assert_eq!(h.reglages.conservation, crate::CONSERVATION_MIN);
        let h = h.avec_conservation(10_000);
        assert_eq!(h.reglages.conservation, crate::CONSERVATION_MAX);
    }
}
