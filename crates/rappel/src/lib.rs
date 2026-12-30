//! Rappel mensuel optionnel (VIG-70).
//!
//! Rôle : créer, vérifier et supprimer **une** tâche planifiée Windows de
//! l'utilisateur courant (`\Diwall\Rappel mensuel`), qui relance l'exe
//! portable avec `--rappel` une fois par mois ou par semaine, ou avec
//! `--rappel-discret` quand le PC est utilisé. Sans élévation : la tâche
//! appartient au compte qui l'active et tourne avec ses droits ordinaires.
//!
//! Invariants :
//! - rien n'est créé sans action explicite de l'utilisateur (la décision et
//!   sa mémorisation sont du ressort de l'application) ;
//! - Diwall ne touche qu'à sa tâche, désignée par son nom exact ; aucune
//!   fonction ne prend un nom de tâche en paramètre ;
//! - l'exe étant portable, la tâche est **réparée** quand il a été déplacé
//!   (voir [`verifier`]).
//!
//! Ce qu'elle ne fait PAS : aucune analyse, aucun accès réseau, aucune
//! persistance (la cible mémorisée est gardée par l'application). Les tests
//! n'utilisent que [`PlanificateurMemoire`] : aucun ne crée de vraie tâche.

pub mod date;
pub mod emplacement;
pub mod planificateur;
pub mod tache;
#[cfg(windows)]
mod windows;

use std::path::Path;

pub use date::Date;
pub use planificateur::{
    ErreurRappel, Planificateur, PlanificateurIndisponible, PlanificateurMemoire,
};
pub use tache::{
    ANCIEN_NOM_TACHE, ARGUMENT_DISCRET, ARGUMENT_RAPPEL, DefinitionTache, Frequence, NOM_TACHE,
};
#[cfg(windows)]
pub use windows::PlanificateurWindows;

/// Résultat de la vérification faite au lancement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verification {
    /// La tâche existe et vise l'exe courant.
    AJour,
    /// La tâche a été recréée.
    Recreee(Raison),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raison {
    /// Supprimée hors de Diwall (Planificateur, nettoyage…).
    Absente,
    /// L'exe a été déplacé ou renommé depuis l'activation.
    Deplacee,
}

fn definition(
    exe: &Path,
    aujourd_hui: Date,
    frequence: Frequence,
) -> Result<DefinitionTache, ErreurRappel> {
    if !tache::executable_valide(exe) {
        return Err(ErreurRappel::ExecutableInvalide);
    }
    Ok(DefinitionTache {
        executable: exe.to_path_buf(),
        debut: aujourd_hui,
        frequence,
    })
}

/// Crée (ou remplace) la tâche pour `exe`. Renvoie la cible à mémoriser.
pub fn activer(
    p: &dyn Planificateur,
    exe: &Path,
    aujourd_hui: Date,
    frequence: Frequence,
) -> Result<String, ErreurRappel> {
    let d = definition(exe, aujourd_hui, frequence)?;
    p.creer(&d)?;
    Ok(exe.to_string_lossy().into_owned())
}

/// Supprime la tâche (sans effet si elle n'existe plus).
pub fn desactiver(p: &dyn Planificateur) -> Result<(), ErreurRappel> {
    p.supprimer()
}

/// Au lancement, rappel activé : la tâche doit exister et viser l'exe
/// courant. On compare à la cible **mémorisée** à l'activation plutôt que
/// de relire la définition (`schtasks /Query /XML` sort dans la page de
/// code de la console : un chemin accentué y serait illisible). Si la tâche
/// manque ou si l'exe a bougé, elle est recréée pour l'exe courant ; la
/// cible à mémoriser est alors renvoyée.
pub fn verifier(
    p: &dyn Planificateur,
    exe: &Path,
    cible_memorisee: Option<&str>,
    aujourd_hui: Date,
    frequence: Frequence,
) -> Result<(Verification, String), ErreurRappel> {
    let actuel = exe.to_string_lossy().into_owned();
    let raison = if !p.existe()? {
        Some(Raison::Absente)
    } else if !cible_memorisee.is_some_and(|c| emplacement::meme_chemin(c, &actuel)) {
        Some(Raison::Deplacee)
    } else {
        None
    };
    match raison {
        None => Ok((Verification::AJour, actuel)),
        Some(r) => {
            let cible = activer(p, exe, aujourd_hui, frequence)?;
            Ok((Verification::Recreee(r), cible))
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const JOUR: Date = Date {
        annee: 2026,
        mois: 12,
        jour: 11,
    };
    const EXE: &str = r"C:\Outils\Diwall.exe";

    #[test]
    fn activer_puis_desactiver() {
        let p = PlanificateurMemoire::default();
        let cible = activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle).unwrap();
        assert_eq!(cible, EXE);
        let t = p.actuelle().unwrap();
        assert_eq!(t.executable, Path::new(EXE));
        assert_eq!(t.jour_du_mois(), 11);
        desactiver(&p).unwrap();
        assert!(p.actuelle().is_none());
        // Idempotent.
        desactiver(&p).unwrap();
    }

    #[test]
    fn exe_invalide_rien_n_est_cree() {
        let p = PlanificateurMemoire::default();
        assert_eq!(
            activer(&p, Path::new("Diwall.exe"), JOUR, Frequence::Mensuelle),
            Err(ErreurRappel::ExecutableInvalide)
        );
        assert!(p.actuelle().is_none());
    }

    #[test]
    fn verification_a_jour() {
        let p = PlanificateurMemoire::default();
        activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle).unwrap();
        let (v, cible) = verifier(
            &p,
            Path::new(EXE),
            Some(r"c:\outils\diwall.exe"),
            JOUR,
            Frequence::Mensuelle,
        )
        .unwrap();
        assert_eq!(v, Verification::AJour);
        assert_eq!(cible, EXE);
    }

    #[test]
    fn exe_deplace_tache_reparee() {
        let p = PlanificateurMemoire::default();
        activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle).unwrap();
        let nouveau = r"D:\Portable\Diwall.exe";
        let (v, cible) = verifier(
            &p,
            Path::new(nouveau),
            Some(EXE),
            JOUR,
            Frequence::Mensuelle,
        )
        .unwrap();
        assert_eq!(v, Verification::Recreee(Raison::Deplacee));
        assert_eq!(cible, nouveau);
        assert_eq!(p.actuelle().unwrap().executable, Path::new(nouveau));
    }

    #[test]
    fn tache_supprimee_hors_diwall_recreee() {
        let p = PlanificateurMemoire::default();
        let (v, _) = verifier(&p, Path::new(EXE), Some(EXE), JOUR, Frequence::Mensuelle).unwrap();
        assert_eq!(v, Verification::Recreee(Raison::Absente));
        assert!(p.actuelle().is_some());
    }

    #[test]
    fn cible_inconnue_recreee() {
        let p = PlanificateurMemoire::default();
        activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle).unwrap();
        let (v, _) = verifier(&p, Path::new(EXE), None, JOUR, Frequence::Mensuelle).unwrap();
        assert_eq!(v, Verification::Recreee(Raison::Deplacee));
    }

    #[test]
    fn panne_remontee() {
        let p = PlanificateurMemoire {
            en_panne: true,
            ..Default::default()
        };
        assert!(matches!(
            activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle),
            Err(ErreurRappel::Planificateur(_))
        ));
        assert!(verifier(&p, Path::new(EXE), Some(EXE), JOUR, Frequence::Mensuelle).is_err());
    }

    #[test]
    fn indisponible_hors_windows() {
        let p = PlanificateurIndisponible;
        assert_eq!(
            activer(&p, Path::new(EXE), JOUR, Frequence::Mensuelle),
            Err(ErreurRappel::Indisponible)
        );
    }
}
