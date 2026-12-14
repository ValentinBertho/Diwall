//! Rappel mensuel (VIG-70) côté application : décision, mémorisation et
//! réparation au lancement. Sans Tauri, pour être testé avec le faux
//! planificateur de la crate `rappel` et un dossier temporaire.

use std::path::Path;

use rappel::{Date, ErreurRappel, Planificateur, Raison, Verification};
use serde::Serialize;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::travail::{EtatRappel, Travail};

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
    /// Faux hors Windows ou sans dossier de données.
    pub disponible: bool,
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
        let cible = rappel::activer(p, l.exe, l.aujourd_hui).map_err(erreur)?;
        travail
            .definir_rappel(&EtatRappel {
                actif: true,
                cible: Some(cible),
            })
            .map_err(interne)?;
        tracing::info!("rappel mensuel activé");
    } else {
        rappel::desactiver(p).map_err(erreur)?;
        travail
            .definir_rappel(&EtatRappel::default())
            .map_err(interne)?;
        tracing::info!("rappel mensuel désactivé");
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
    match rappel::verifier(p, l.exe, etat.cible.as_deref(), l.aujourd_hui) {
        Ok((v, cible)) => {
            if etat.cible.as_deref() != Some(cible.as_str())
                && let Err(e) = travail.definir_rappel(&EtatRappel {
                    actif: true,
                    cible: Some(cible),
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
        changer(&p, &t, true, &lancement(r"C:\D\Diwall.exe")).unwrap();
        assert!(t.rappel().actif);
        assert_eq!(t.rappel().cible.as_deref(), Some(r"C:\D\Diwall.exe"));
        assert_eq!(au_lancement(&p, &t, &lancement(r"C:\D\Diwall.exe")), None);
        changer(&p, &t, false, &lancement(r"C:\D\Diwall.exe")).unwrap();
        assert!(p.actuelle().is_none());
        assert!(!t.rappel().actif);
    }

    #[test]
    fn exe_deplace_repare_et_signale() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(&p, &t, true, &lancement(r"C:\D\Diwall.exe")).unwrap();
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
        let e = changer(&p, &t, true, &temp).unwrap_err();
        assert_eq!(e.code, CodeErreur::EmplacementTemporaire);
        assert!(p.actuelle().is_none());
        // Activé depuis un emplacement durable, relancé depuis %TEMP% :
        // la tâche n'est pas redirigée vers le dossier temporaire.
        changer(&p, &t, true, &lancement(r"C:\D\Diwall.exe")).unwrap();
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
    fn tout_effacer_supprime_la_tache() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        let p = PlanificateurMemoire::default();
        changer(&p, &t, true, &lancement(r"C:\D\Diwall.exe")).unwrap();
        effacer(&p, Some(&t)).unwrap();
        assert!(p.actuelle().is_none());
        assert!(!t.rappel().actif);
        // Hors Windows : rien à supprimer, pas d'erreur.
        effacer(&rappel::PlanificateurIndisponible, Some(&t)).unwrap();
    }
}
