//! Rappel mensuel (VIG-70) côté application : décision, mémorisation et
//! réparation au lancement. Sans Tauri, pour être testé avec le faux
//! planificateur de la crate `rappel` et un dossier temporaire.

use std::path::Path;

use rappel::{Date, ErreurRappel, Planificateur, Raison, Verification};
use serde::Serialize;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::travail::{EtatRappel, FrequenceRappel, Travail, VERSION_TACHE_RAPPEL};

/// Avis affiché une fois à l'utilisateur, gardé dans l'état (getter) car il
/// peut survenir avant que le front n'écoute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum AvisRappel {
    /// La tâche avait disparu : recréée.
    Recreee,
    /// L'exe a été déplacé : la tâche vise maintenant le nouvel emplacement.
    Deplacee,
    /// L'exe tourne depuis un dossier temporaire : la tâche n'a pas été
    /// modifiée, l'utilisateur doit placer Diwall dans un dossier durable.
    EmplacementTemporaire,
    /// Vérification impossible (Planificateur en échec).
    Echec,
}

/// Ce que le front affiche du rappel.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RappelVue {
    pub actif: bool,
    pub frequence: FrequenceRappel,
    /// Faux hors Windows, sans dossier de données ou en mode portable.
    pub disponible: bool,
    /// Indisponible parce que Diwall tourne depuis une clé (3.1) : une
    /// tâche vers une clé débranchée échouerait.
    pub portable: bool,
    /// Diwall a été lancé par la tâche (`--rappel`).
    pub lance_par_rappel: bool,
    pub avis: Option<AvisRappel>,
}

/// Contexte de lancement, injecté (tests).
pub struct Lancement<'a> {
    pub exe: &'a Path,
    /// `%TEMP%`.
    pub dossier_temp: Option<&'a str>,
    pub aujourd_hui: Date,
}

impl Lancement<'_> {
    fn temporaire(&self) -> bool {
        rappel::emplacement::dans_dossier_temporaire(&self.exe.to_string_lossy(), self.dossier_temp)
    }
}

fn erreur(e: ErreurRappel) -> ErreurCommande {
    let code = match e {
        ErreurRappel::Indisponible => CodeErreur::RappelIndisponible,
        ErreurRappel::ExecutableInvalide => CodeErreur::EmplacementTemporaire,
        ErreurRappel::Planificateur(_) => CodeErreur::Planificateur,
    };
    ErreurCommande::new(code, e.to_string())
}

/// Active ou désactive le rappel à la demande de l'utilisateur.
pub fn changer(
    p: &dyn Planificateur,
    travail: &Travail,
    actif: bool,
    frequence: FrequenceRappel,
    l: &Lancement<'_>,
) -> Result<(), ErreurCommande> {
    let interne = |e: String| ErreurCommande::new(CodeErreur::Interne, e);
    if actif {
        // Une tâche vers un exe extrait d'une archive dans %TEMP% échouerait
        // dès que ce dossier serait nettoyé : on refuse et on explique.
        if l.temporaire() {
            return Err(ErreurCommande::new(
                CodeErreur::EmplacementTemporaire,
                "exe lancé depuis un dossier temporaire",
            ));
        }
        let cible = rappel::activer(p, l.exe, l.aujourd_hui, frequence.into()).map_err(|e| {
            tracing::warn!(erreur = %e, "rappel : activation impossible");
            erreur(e)
        })?;
        travail
            .definir_rappel(&EtatRappel {
                actif: true,
                cible: Some(cible),
                frequence,
                version_tache: VERSION_TACHE_RAPPEL,
                pas_avant_unix_ms: None,
            })
            .map_err(interne)?;
        tracing::info!(?frequence, "rappel activé");
    } else {
        rappel::desactiver(p).map_err(erreur)?;
        travail
            .definir_rappel(&EtatRappel::default())
            .map_err(interne)?;
        tracing::info!("rappel désactivé");
    }
    Ok(())
}

/// Au lancement : si le rappel est activé, vérifier la tâche et la réparer.
pub fn au_lancement(
    p: &dyn Planificateur,
    travail: &Travail,
    l: &Lancement<'_>,
) -> Option<AvisRappel> {
    let etat = travail.rappel();
    if !etat.actif {
        return None;
    }
    if l.temporaire() {
        tracing::warn!("rappel : exe lancé depuis un dossier temporaire, tâche inchangée");
        return Some(AvisRappel::EmplacementTemporaire);
    }
    // Tâche créée avant le lot 3.5 : recréée sous le nouveau nom (l'ancienne
    // est supprimée par le planificateur), sans avis : rien n'a changé pour
    // l'utilisateur.
    if etat.version_tache < VERSION_TACHE_RAPPEL {
        return match rappel::activer(p, l.exe, l.aujourd_hui, etat.frequence.into()) {
            Ok(cible) => {
                if let Err(e) = travail.definir_rappel(&EtatRappel {
                    cible: Some(cible),
                    version_tache: VERSION_TACHE_RAPPEL,
                    ..etat
                }) {
                    tracing::warn!(erreur = %e, "rappel : mémorisation impossible");
                }
                tracing::info!("rappel : tâche recréée sous son nouveau nom");
                None
            }
            Err(e) => {
                tracing::warn!(erreur = %e, "rappel : migration impossible");
                Some(AvisRappel::Echec)
            }
        };
    }
    match rappel::verifier(
        p,
        l.exe,
        etat.cible.as_deref(),
        l.aujourd_hui,
        etat.frequence.into(),
    ) {
        Ok((v, cible)) => {
            if etat.cible.as_deref() != Some(cible.as_str())
                && let Err(e) = travail.definir_rappel(&EtatRappel {
                    cible: Some(cible),
                    ..etat.clone()
                })
            {
                tracing::warn!(erreur = %e, "rappel : mémorisation impossible");
            }
            match v {
                Verification::AJour => None,
                Verification::Recreee(Raison::Absente) => {
                    tracing::info!("rappel : tâche absente, recréée");
                    Some(AvisRappel::Recreee)
                }
                Verification::Recreee(Raison::Deplacee) => {
                    tracing::info!("rappel : exe déplacé, tâche mise à jour");
                    Some(AvisRappel::Deplacee)
                }
            }
        }
        Err(e) => {
            tracing::warn!(erreur = %e, "rappel : vérification impossible");
            Some(AvisRappel::Echec)
        }
    }
}

/// « Tout effacer » (VIG-54) : supprime la tâche puis l'état mémorisé.
/// Hors Windows, il n'y a pas de tâche : rien à faire.
pub fn effacer(p: &dyn Planificateur, travail: Option<&Travail>) -> Result<(), ErreurCommande> {
    match rappel::desactiver(p) {
        Ok(()) | Err(ErreurRappel::Indisponible) => {}
        Err(e) => return Err(erreur(e)),
    }
    if let Some(t) = travail {
        t.effacer_rappel()
            .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e))?;
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use rappel::PlanificateurMemoire;

    const JOUR: Date = Date {
        annee: 2026,
        mois: 12,
        jour: 11,
    };

    fn lancement(exe: &str) -> Lancement<'_> {
        Lancement {
            exe: Path::new(exe),
            dossier_temp: Some(r"C:\Users\x\AppData\Local\Temp"),
            aujourd_hui: JOUR,
        }
    }

    #[test]
    fn desactive_par_defaut_rien_au_lancement() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        assert_eq!(au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")), None);
        assert!(p.actuelle().is_none());
    }

    #[test]
    fn activation_memorise_la_cible() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(
            &p,
            &t,
            true,
            FrequenceRappel::Mensuelle,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        assert!(t.rappel().actif);
        assert_eq!(t.rappel().cible.as_deref(), Some(r"C:\D\Diwall.exe"));
        assert_eq!(au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")), None);
        changer(
            &p,
            &t,
            false,
            FrequenceRappel::Mensuelle,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        assert!(p.actuelle().is_none());
        assert!(!t.rappel().actif);
    }

    #[test]
    fn exe_deplace_repare_et_signale() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(
            &p,
            &t,
            true,
            FrequenceRappel::Mensuelle,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        let ailleurs = lancement(r"E:\Cle\Diwall.exe");
        assert_eq!(au_lancement(&p, &t, &ailleurs), Some(AvisRappel::Deplacee));
        assert_eq!(t.rappel().cible.as_deref(), Some(r"E:\Cle\Diwall.exe"));
        assert_eq!(
            p.actuelle().unwrap().executable,
            Path::new(r"E:\Cle\Diwall.exe")
        );
        // Lancement suivant : à jour.
        assert_eq!(au_lancement(&p, &t, &ailleurs), None);
    }

    #[test]
    fn dossier_temporaire_refuse_puis_signale() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        let temp = lancement(r"C:\Users\x\AppData\Local\Temp\Temp1_Diwall.zip\Diwall.exe");
        let e = changer(&p, &t, true, FrequenceRappel::Mensuelle, &temp).unwrap_err();
        assert_eq!(e.code, CodeErreur::EmplacementTemporaire);
        assert!(p.actuelle().is_none());
        // Activé depuis un emplacement durable, relancé depuis %TEMP% :
        // la tâche n'est pas redirigée vers le dossier temporaire.
        changer(
            &p,
            &t,
            true,
            FrequenceRappel::Mensuelle,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        assert_eq!(
            au_lancement(&p, &t, &temp),
            Some(AvisRappel::EmplacementTemporaire)
        );
        assert_eq!(
            p.actuelle().unwrap().executable,
            Path::new(r"C:\D\Diwall.exe")
        );
    }

    #[test]
    fn panne_signalee_sans_perdre_l_activation() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        t.definir_rappel(&EtatRappel {
            actif: true,
            cible: Some(r"C:\D\Diwall.exe".into()),
            version_tache: VERSION_TACHE_RAPPEL,
            ..Default::default()
        })
        .unwrap();
        let p = PlanificateurMemoire {
            en_panne: true,
            ..Default::default()
        };
        assert_eq!(
            au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")),
            Some(AvisRappel::Echec)
        );
        assert!(t.rappel().actif);
    }

    #[test]
    fn hebdomadaire_memorise() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(
            &p,
            &t,
            true,
            FrequenceRappel::Hebdomadaire,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        assert_eq!(t.rappel().frequence, FrequenceRappel::Hebdomadaire);
        assert_eq!(
            p.actuelle().unwrap().frequence,
            rappel::Frequence::Hebdomadaire
        );
        // L'exe déplacé : la tâche recréée garde la fréquence.
        au_lancement(&p, &t, &lancement(r"E:\Diwall.exe"));
        assert_eq!(
            p.actuelle().unwrap().frequence,
            rappel::Frequence::Hebdomadaire
        );
    }

    #[test]
    fn tache_d_avant_le_lot_3_5_recreee_sans_avis() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        // rappel.json de la v0.1.3 : ni fréquence ni version.
        std::fs::write(
            tmp.path().join("rappel.json"),
            br#"{"actif":true,"cible":"C:\\D\\Diwall.exe"}"#,
        )
        .unwrap();
        let p = PlanificateurMemoire::default();
        assert_eq!(au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")), None);
        assert!(p.actuelle().is_some());
        assert_eq!(t.rappel().version_tache, VERSION_TACHE_RAPPEL);
        assert_eq!(t.rappel().frequence, FrequenceRappel::Mensuelle);
        assert_eq!(au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")), None);
    }

    #[test]
    fn tout_effacer_supprime_la_tache() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(
            &p,
            &t,
            true,
            FrequenceRappel::Mensuelle,
            &lancement(r"C:\D\Diwall.exe"),
        )
        .unwrap();
        effacer(&p, Some(&t)).unwrap();
        assert!(p.actuelle().is_none());
        assert!(!t.rappel().actif);
        // Hors Windows : rien à supprimer, pas d'erreur.
        effacer(&rappel::PlanificateurIndisponible, Some(&t)).unwrap();
    }
}
