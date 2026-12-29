//! Mode parc côté application (cahier 3.3, 3.4, 3.6) : dépôt du rapport
//! après chaque analyse, référentiel commun confirmé, état présenté au
//! front. Sans Tauri, testé sur des dossiers temporaires.
//!
//! Le dossier de rapports est choisi par l'utilisateur (boîte de dialogue
//! de Windows) ; Diwall n'y écrit que le rapport de ce poste et, sur
//! demande explicite, le référentiel commun. Rien n'y est supprimé.

use std::path::Path;

use parc::referentiel::{Referentiel, ReferentielLu, RefusReferentiel};
use serde::Serialize;

use crate::commandes::rapport::{SourcesRapport, construire};
use crate::suivi::{ResultatAnalyse, Suivi};
use crate::travail::{Langue, ReglagesParc, Travail};

/// Résultat du dernier dépôt (gardé en mémoire, affiché par la vue parc).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DepotVue {
    pub date_unix_ms: f64,
    pub reussi: bool,
    /// Nom du fichier écrit (sans le dossier).
    pub fichier: Option<String>,
}

/// État du référentiel commun pour ce poste.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ReferentielVue {
    /// Aucun dossier de rapports choisi.
    SansDossier,
    /// Pas de référentiel dans le dossier.
    Absent,
    /// Fichier présent mais refusé (illisible, trop grand, version plus
    /// récente).
    Illisible {
        #[serde(rename = "plusRecent")]
        plus_recent: bool,
    },
    /// Présent, pas (ou plus) confirmé sur ce poste : il ne s'applique pas.
    /// `modifie` : un autre référentiel avait été confirmé.
    #[serde(rename = "aConfirmer")]
    AConfirmer { lu: ReferentielLu, modifie: bool },
    /// Confirmé sur ce poste : il s'applique.
    Confirme { lu: ReferentielLu },
}

/// Ce que le front sait du mode parc, sans lire le dossier (cheap, pour
/// `etat()`).
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ParcVue {
    pub dossier: Option<String>,
    pub deposer: bool,
    pub masquer: bool,
    /// Un référentiel a été confirmé sur ce poste.
    pub referentiel_confirme: bool,
    pub dernier_depot: Option<DepotVue>,
}

pub fn vue(r: &ReglagesParc, dernier_depot: Option<DepotVue>) -> ParcVue {
    ParcVue {
        dossier: r.dossier.clone(),
        deposer: r.deposer,
        masquer: r.masquer,
        referentiel_confirme: r.referentiel_confirme.is_some(),
        dernier_depot,
    }
}

/// État du référentiel du dossier choisi (lit le fichier).
pub fn etat_referentiel(r: &ReglagesParc) -> ReferentielVue {
    let Some(dossier) = r.dossier.as_deref() else {
        return ReferentielVue::SansDossier;
    };
    match parc::lire_referentiel(Path::new(dossier)) {
        Ok(None) => ReferentielVue::Absent,
        Ok(Some(lu)) => match &r.referentiel_confirme {
            Some(e) if *e == lu.empreinte => ReferentielVue::Confirme { lu },
            confirme => ReferentielVue::AConfirmer {
                lu,
                modifie: confirme.is_some(),
            },
        },
        Err(e) => {
            tracing::warn!(erreur = %e, "référentiel commun refusé");
            ReferentielVue::Illisible {
                plus_recent: matches!(e, RefusReferentiel::VersionPlusRecente(_)),
            }
        }
    }
}

/// Référentiel à appliquer : seulement s'il est confirmé tel quel.
pub fn referentiel_actif(travail: Option<&Travail>) -> Option<Referentiel> {
    let r = travail?.parc();
    r.referentiel_confirme.as_ref()?;
    match etat_referentiel(&r) {
        ReferentielVue::Confirme { lu } => Some(lu.referentiel),
        _ => None,
    }
}

/// Après une analyse : dépose le rapport si l'utilisateur l'a demandé.
/// Une analyse annulée n'est pas déposée (incomplète). Ne fait jamais
/// échouer l'analyse.
pub fn deposer_apres_analyse(
    travail: Option<&Travail>,
    sources: &SourcesRapport,
    resultat: &ResultatAnalyse,
    maintenant_unix_ms: f64,
) -> Option<DepotVue> {
    let travail = travail?;
    let r = travail.parc();
    let dossier = r.dossier.as_deref().filter(|_| r.deposer)?;
    if resultat.suivi == Suivi::NonEnregistree {
        return None;
    }
    let langue = match travail.preferences().langue {
        Some(Langue::En) => "en",
        Some(Langue::Fr) | None => "fr",
    };
    let depot = construire(sources, resultat, r.masquer, false, langue)
        .map_err(|e| e.detail)
        .and_then(|rapport| parc::deposer(Path::new(dossier), &rapport).map_err(|e| e.to_string()));
    Some(match depot {
        Ok(fichier) => {
            // Ni chemin ni nom de fichier au journal (nom de partage, de
            // session…).
            tracing::info!("rapport déposé dans le dossier du parc");
            DepotVue {
                date_unix_ms: maintenant_unix_ms,
                reussi: true,
                fichier: Some(fichier),
            }
        }
        Err(e) => {
            tracing::warn!(erreur = %e, "dépôt du rapport impossible");
            DepotVue {
                date_unix_ms: maintenant_unix_ms,
                reussi: false,
                fichier: None,
            }
        }
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use extensions::retrait::VerificationRetraits;
    use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut, Verdict};

    use crate::reputation::InfoBase;

    fn outil(id: &str) -> Element {
        let mut e = Element::nouveau(
            CleElement::nouvelle(Genre::OutilAccesDistance, &[id]),
            Genre::OutilAccesDistance,
            id,
        )
        .attribut("id", id);
        e.verdict = Verdict::AVerifier;
        e
    }

    fn resultat(suivi: Suivi) -> ResultatAnalyse {
        ResultatAnalyse {
            rapport: Rapport {
                version_format: 1,
                debut_unix_ms: 0.0,
                duree_ms: 1,
                modules: vec![ResultatModule {
                    module: "accesDistance".into(),
                    statut: Statut::Complet,
                    elements: vec![outil("anydesk"), outil("teamviewer")],
                    avertissements: vec![],
                    duree_ms: 1,
                }],
            },
            suivi,
            avis: vec![],
            reputation: InfoBase {
                revision: 1,
                publie_le: "2026-12-01".into(),
                origine: "embarquee".into(),
                avertissements: vec![],
            },
            retraits: VerificationRetraits::default(),
            approuves: vec![],
            approuves_referentiel: vec![],
        }
    }

    fn sources() -> SourcesRapport {
        SourcesRapport {
            approbations: None,
            historique: None,
            poste_id: "0123456789abcdef".into(),
            libelle: Some("Accueil".into()),
            version: "0.1.4".into(),
        }
    }

    #[test]
    fn depot_seulement_si_demande() {
        let donnees = tempfile::tempdir().unwrap();
        let partage = tempfile::tempdir().unwrap();
        let t = Travail::new(donnees.path());
        let r = resultat(Suivi::PremiereAnalyse);
        assert_eq!(deposer_apres_analyse(Some(&t), &sources(), &r, 1.0), None);
        t.definir_parc(&ReglagesParc {
            dossier: Some(partage.path().to_string_lossy().into_owned()),
            deposer: true,
            ..Default::default()
        })
        .unwrap();
        let d = deposer_apres_analyse(Some(&t), &sources(), &r, 1.0).unwrap();
        assert!(d.reussi);
        let liste = parc::lister(partage.path()).unwrap();
        assert_eq!(liste.postes[0].libelle.as_deref(), Some("Accueil"));
        assert_eq!(liste.postes[0].resume.a_verifier, 2);
        // Analyse annulée : rien.
        assert_eq!(
            deposer_apres_analyse(Some(&t), &sources(), &resultat(Suivi::NonEnregistree), 2.0),
            None
        );
    }

    #[test]
    fn depot_en_echec_signale_sans_planter() {
        let donnees = tempfile::tempdir().unwrap();
        let t = Travail::new(donnees.path());
        t.definir_parc(&ReglagesParc {
            dossier: Some(donnees.path().join("absent").to_string_lossy().into_owned()),
            deposer: true,
            ..Default::default()
        })
        .unwrap();
        let d = deposer_apres_analyse(Some(&t), &sources(), &resultat(Suivi::PremiereAnalyse), 1.0)
            .unwrap();
        assert!(!d.reussi);
    }

    #[test]
    fn referentiel_applique_seulement_confirme() {
        let donnees = tempfile::tempdir().unwrap();
        let partage = tempfile::tempdir().unwrap();
        let t = Travail::new(donnees.path());
        let mut reglages = ReglagesParc {
            dossier: Some(partage.path().to_string_lossy().into_owned()),
            ..Default::default()
        };
        t.definir_parc(&reglages).unwrap();
        assert_eq!(etat_referentiel(&reglages), ReferentielVue::Absent);

        let mut r = parc::referentiel::construire(&[], None, 1.0, "0.1.4");
        r.acces_distance_autorises.push("anydesk".into());
        let emp = parc::ecrire_referentiel(partage.path(), &r).unwrap();
        assert!(matches!(
            etat_referentiel(&reglages),
            ReferentielVue::AConfirmer { modifie: false, .. }
        ));
        assert_eq!(referentiel_actif(Some(&t)), None);

        reglages.referentiel_confirme = Some(emp);
        t.definir_parc(&reglages).unwrap();
        let actif = referentiel_actif(Some(&t)).unwrap();
        let mut res = resultat(Suivi::PremiereAnalyse);
        res.appliquer_referentiel(Some(&actif));
        assert_eq!(
            res.approuves_referentiel,
            vec![CleElement::nouvelle(
                Genre::OutilAccesDistance,
                &["anydesk"]
            )]
        );

        // Quelqu'un modifie le fichier : il ne s'applique plus.
        r.acces_distance_autorises.push("teamviewer".into());
        parc::ecrire_referentiel(partage.path(), &r).unwrap();
        assert!(matches!(
            etat_referentiel(&reglages),
            ReferentielVue::AConfirmer { modifie: true, .. }
        ));
        assert_eq!(referentiel_actif(Some(&t)), None);
    }

    #[test]
    fn referentiel_illisible() {
        let partage = tempfile::tempdir().unwrap();
        std::fs::write(
            partage.path().join(parc::referentiel::FICHIER),
            br#"{"schema":"diwall.referentiel","schemaVersion":9}"#,
        )
        .unwrap();
        let reglages = ReglagesParc {
            dossier: Some(partage.path().to_string_lossy().into_owned()),
            ..Default::default()
        };
        assert_eq!(
            etat_referentiel(&reglages),
            ReferentielVue::Illisible { plus_recent: true }
        );
    }
}
