//! Suivi d'une analyse terminée : enregistrement dans l'historique et
//! comparaison avec la précédente (VIG-50, VIG-51).
//!
//! Logique sans Tauri, testée sur un dossier temporaire. Une erreur de
//! l'historique ne fait jamais échouer l'analyse : le rapport est rendu,
//! accompagné d'un suivi `Indisponible`.

use extensions::retrait::{self, VerificationRetraits};
use historique::{Avis, Comparaison, Ecart, Historique};
use noyau::{Rapport, Statut};
use serde::Serialize;

use crate::reputation::InfoBase;
use crate::travail::Travail;

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Suivi {
    /// Aucune analyse précédente : celle-ci sert de référence.
    PremiereAnalyse,
    Ecart {
        ecart: Ecart,
    },
    /// Analyse annulée : ni enregistrée, ni comparée (elle ferait croire à
    /// des disparitions au scan suivant).
    NonEnregistree,
    /// Dossier de données introuvable ou erreur d'écriture.
    Indisponible {
        detail: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResultatAnalyse {
    pub rapport: Rapport,
    pub suivi: Suivi,
    pub avis: Vec<Avis>,
    /// Base de réputation utilisée (révision, date, origine).
    pub reputation: InfoBase,
    /// Retraits d'extension demandés (VIG-14), vérifiés sur ce rapport.
    pub retraits: VerificationRetraits,
}

/// Vérifie les retraits demandés sur ce rapport et ne garde que ceux qui
/// restent à confirmer (extension toujours là, ou lecture incomplète).
pub fn verifier_retraits(travail: Option<&Travail>, rapport: &Rapport) -> VerificationRetraits {
    let Some(t) = travail else {
        return VerificationRetraits::default();
    };
    let demandes = t.retraits();
    if demandes.is_empty() {
        return VerificationRetraits::default();
    }
    let v = retrait::verifier(&demandes, rapport);
    if !v.retirees.is_empty()
        && let Err(e) = t.definir_retraits(v.a_garder())
    {
        tracing::warn!(erreur = %e, "retraits non enregistrés");
    }
    v
}

pub fn suivre(
    historique: Option<&Historique>,
    rapport: Rapport,
    reputation: InfoBase,
) -> ResultatAnalyse {
    let annulee = rapport.modules.iter().any(|m| m.statut == Statut::Annule);
    let (suivi, avis) = match historique {
        _ if annulee => (Suivi::NonEnregistree, Vec::new()),
        None => (
            Suivi::Indisponible {
                detail: "dossier de données introuvable".into(),
            },
            Vec::new(),
        ),
        Some(h) => match h.enregistrer_et_comparer(&rapport) {
            Ok(b) => (
                match b.comparaison {
                    Comparaison::PremiereAnalyse => Suivi::PremiereAnalyse,
                    Comparaison::Ecart { ecart } => Suivi::Ecart { ecart },
                },
                b.avis,
            ),
            Err(e) => {
                tracing::warn!(erreur = %e, "historique indisponible");
                (
                    Suivi::Indisponible {
                        detail: e.to_string(),
                    },
                    Vec::new(),
                )
            }
        },
    };
    ResultatAnalyse {
        rapport,
        suivi,
        avis,
        reputation,
        retraits: VerificationRetraits::default(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use historique::Reglages;
    use noyau::{ResultatModule, VERSION_FORMAT};

    fn info() -> InfoBase {
        InfoBase {
            revision: 1,
            publie_le: "2026-12-11".into(),
            origine: "embarquee".into(),
            avertissements: Vec::new(),
        }
    }

    fn rapport(t: f64, statut: Statut) -> Rapport {
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: t,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "extensions".into(),
                statut,
                elements: Vec::new(),
                avertissements: Vec::new(),
                duree_ms: 0,
            }],
        }
    }

    #[test]
    fn premiere_puis_ecart_puis_annulee() {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        let r = suivre(Some(&h), rapport(1.0, Statut::Complet), info());
        assert_eq!(r.suivi, Suivi::PremiereAnalyse);
        let r = suivre(Some(&h), rapport(2.0, Statut::Complet), info());
        assert!(matches!(r.suivi, Suivi::Ecart { ref ecart } if ecart.est_vide()));
        let r = suivre(Some(&h), rapport(3.0, Statut::Annule), info());
        assert_eq!(r.suivi, Suivi::NonEnregistree);
        assert_eq!(h.resume().unwrap().nombre_analyses, 2);
    }

    #[test]
    fn sans_dossier_de_donnees() {
        let r = suivre(None, rapport(1.0, Statut::Complet), info());
        assert!(matches!(r.suivi, Suivi::Indisponible { .. }));
        assert_eq!(r.rapport.debut_unix_ms, 1.0);
    }

    #[test]
    fn erreur_d_ecriture_n_empeche_pas_le_resultat() {
        let tmp = tempfile::tempdir().unwrap();
        // La « racine » est un fichier : impossible d'y créer un dossier.
        let fichier = tmp.path().join("pas-un-dossier");
        std::fs::write(&fichier, b"x").unwrap();
        let h = Historique::new(&fichier, Reglages::default());
        let r = suivre(Some(&h), rapport(1.0, Statut::Complet), info());
        assert!(matches!(r.suivi, Suivi::Indisponible { .. }));
    }
}
