//! Suivi d'une analyse terminée : enregistrement dans l'historique et
//! comparaison avec la précédente (VIG-50, VIG-51).
//!
//! Logique sans Tauri, testée sur un dossier temporaire. Une erreur de
//! l'historique ne fait jamais échouer l'analyse : le rapport est rendu,
//! accompagné d'un suivi `Indisponible`.

use historique::approbations::{self, Approbations};
use historique::{Avis, Comparaison, Ecart, Historique};
use noyau::{CleElement, Rapport, Statut};
use serde::Serialize;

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
    /// Éléments « À vérifier » que l'utilisateur a reconnus et qui n'ont pas
    /// changé depuis (VIG-53) : ils ne comptent plus dans « À vérifier ».
    pub approuves: Vec<CleElement>,
}

impl ResultatAnalyse {
    /// Recalcule `approuves` d'après le fichier ; ses avis s'ajoutent.
    pub fn appliquer_approbations(&mut self, approbations: Option<&Approbations>) {
        let Some(a) = approbations else {
            self.approuves.clear();
            return;
        };
        match a.lister() {
            Ok((liste, avis)) => {
                self.approuves = approbations::approuves(&self.rapport, &liste);
                for x in avis {
                    if !self.avis.contains(&x) {
                        self.avis.push(x);
                    }
                }
            }
            Err(e) => {
                tracing::warn!(erreur = %e, "approbations illisibles");
                self.approuves.clear();
            }
        }
    }
}

pub fn suivre(
    historique: Option<&Historique>,
    approbations: Option<&Approbations>,
    rapport: Rapport,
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
    let mut resultat = ResultatAnalyse {
        rapport,
        suivi,
        avis,
        approuves: Vec::new(),
    };
    resultat.appliquer_approbations(approbations);
    resultat
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use historique::Reglages;
    use noyau::{ResultatModule, VERSION_FORMAT};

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
        let r = suivre(Some(&h), None, rapport(1.0, Statut::Complet));
        assert_eq!(r.suivi, Suivi::PremiereAnalyse);
        let r = suivre(Some(&h), None, rapport(2.0, Statut::Complet));
        assert!(matches!(r.suivi, Suivi::Ecart { ref ecart } if ecart.est_vide()));
        let r = suivre(Some(&h), None, rapport(3.0, Statut::Annule));
        assert_eq!(r.suivi, Suivi::NonEnregistree);
        assert_eq!(h.resume().unwrap().nombre_analyses, 2);
    }

    #[test]
    fn approbation_appliquee_puis_perdue_si_l_element_change() {
        use noyau::{Element, Genre, Verdict};
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        let a = Approbations::new(tmp.path());
        let avec = |t: f64, version: &str| {
            let mut r = rapport(t, Statut::Complet);
            let mut e = Element::nouveau(
                CleElement::nouvelle(Genre::OutilAccesDistance, &["anydesk"]),
                Genre::OutilAccesDistance,
                "AnyDesk",
            )
            .attribut_suivi("version", version);
            e.verdict = Verdict::AVerifier;
            r.modules[0].elements.push(e);
            r
        };
        let r1 = suivre(Some(&h), Some(&a), avec(1.0, "1"));
        assert!(r1.approuves.is_empty());
        let cle = r1.rapport.modules[0].elements[0].cle.clone();
        a.approuver(&r1.rapport, &cle).unwrap();
        let r2 = suivre(Some(&h), Some(&a), avec(2.0, "1"));
        assert_eq!(r2.approuves, vec![cle]);
        let r3 = suivre(Some(&h), Some(&a), avec(3.0, "2"));
        assert!(r3.approuves.is_empty());
    }

    #[test]
    fn sans_dossier_de_donnees() {
        let r = suivre(None, None, rapport(1.0, Statut::Complet));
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
        let r = suivre(Some(&h), None, rapport(1.0, Statut::Complet));
        assert!(matches!(r.suivi, Suivi::Indisponible { .. }));
    }
}
