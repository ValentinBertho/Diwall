//! Écritures **réversibles** sur le système (VIG-23, VIG-15).
//!
//! Seule crate de Diwall qui écrit ailleurs que dans son dossier de données.
//! Elle n'écrit que dans le registre, et seulement dans une **liste fermée**
//! de clés ([`operation::CleAutorisee`]) :
//! - `…\Explorer\StartupApproved\{Run, Run32, StartupFolder}` (HKCU/HKLM) :
//!   désactiver une entrée de démarrage comme le Gestionnaire des tâches,
//!   sans supprimer l'entrée ;
//! - `SOFTWARE\Policies\{Google\Chrome, Microsoft\Edge, BraveSoftware\Brave}\
//!   ExtensionInstallBlocklist` (HKLM) : bloquer une extension, en ajoutant
//!   une valeur au premier numéro libre sans toucher aux autres.
//!
//! Déroulé imposé (CLAUDE.md §1 et §8) :
//! 1. un [`plan::Plan`] est calculé à partir de l'état lu (fonction pure) ;
//! 2. il est montré tel quel à l'utilisateur ([`plan::Plan::revue`]) qui
//!    confirme ;
//! 3. la sauvegarde (le plan, avec l'état exact « avant ») est écrite dans
//!    `sauvegardes\` ([`journal`]) ;
//! 4. juste avant d'écrire, l'état est relu : s'il diffère de la revue,
//!    [`ErreurEcriture::Ecart`] et rien n'est écrit ([`registre::appliquer`]) ;
//! 5. l'annulation applique le plan inverse, avec le même contrôle.
//!
//! HKCU est écrit par le processus normal ; HKLM uniquement par le processus
//! élevé, qui reçoit l'opération sous forme de jetons revalidés
//! ([`arguments`]).
//!
//! Une liste de blocage qui n'a plus aucune valeur après une annulation est
//! retirée : vide, elle suffit pour que le navigateur affiche « Géré par
//! votre organisation ».
//!
//! Ce que la crate ne fait PAS : supprimer une clé qui contient quelque
//! chose, écrire une valeur hors de la liste fermée, écrire dans les profils de navigateur
//! (`Preferences`, `Secure Preferences`) ou les fichiers de l'utilisateur.
//! Aucun `unsafe` : l'écriture Windows passe par l'API sûre de `winreg`.

pub mod arguments;
pub mod journal;
pub mod operation;
pub mod plan;
pub mod registre;
#[cfg(windows)]
mod windows;

use std::sync::Arc;

pub use operation::{CleAutorisee, Operation, Portee, ValeurRegistre};
pub use plan::{GenreAction, LigneRevue, NavigateurBlocage, Plan};
pub use registre::{RegistreEcriture, RegistreEcritureMemoire, appliquer};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurEcriture {
    /// L'état actuel n'est plus celui que l'utilisateur a vu : rien n'a été
    /// écrit.
    #[error("l'état a changé depuis la revue")]
    Ecart,
    /// Opération hors de la liste fermée ou valeur non permise.
    #[error("opération refusée")]
    OperationRefusee,
    /// L'effet demandé est déjà en place (entrée déjà désactivée, extension
    /// déjà bloquée).
    #[error("déjà fait")]
    DejaFait,
    #[error("valeur d'un type inattendu")]
    TypeInattendu,
    #[error("action inconnue")]
    ActionInconnue,
    #[error("registre : {0}")]
    Registre(String),
    #[error("sauvegarde : {0}")]
    Sauvegarde(String),
    /// Échec au milieu d'une application dont le retour arrière n'a pas
    /// abouti.
    #[error("état incertain après un échec d'écriture")]
    EtatIncertain,
}

/// Codes de sortie du processus élevé pour `ecrire-registre` (en plus de
/// ceux de `systeme::elevation::code_sortie`).
pub mod code_sortie {
    pub const SUCCES: i32 = 0;
    pub const ARGUMENTS_INVALIDES: i32 = 64;
    pub const NON_ELEVE: i32 = 65;
    pub const ECART: i32 = 66;
    pub const ECHEC: i32 = 67;
}

/// Registre réel sous Windows ; ailleurs, un registre en mémoire vide (le
/// développement sous Linux n'écrit jamais nulle part).
pub fn registre_ecriture_systeme() -> Arc<dyn RegistreEcriture> {
    #[cfg(windows)]
    {
        Arc::new(windows::RegistreEcritureWindows)
    }
    #[cfg(not(windows))]
    {
        Arc::new(RegistreEcritureMemoire::new())
    }
}

/// Point d'entrée du processus élevé : décode, revalide, contrôle l'écart et
/// écrit une seule opération HKLM. `est_eleve` est injecté (vrai jeton
/// Windows dans l'application, faux en test).
pub fn executer_eleve(jetons: &[String], est_eleve: bool, registre: &dyn RegistreEcriture) -> i32 {
    let Ok(op) = arguments::decoder(jetons) else {
        return code_sortie::ARGUMENTS_INVALIDES;
    };
    if !est_eleve {
        return code_sortie::NON_ELEVE;
    }
    match appliquer(std::slice::from_ref(&op), registre) {
        Ok(()) => {
            tracing::info!(cle = op.cle.nom_court(), "écriture élevée faite");
            code_sortie::SUCCES
        }
        Err(ErreurEcriture::Ecart) => code_sortie::ECART,
        Err(e) => {
            tracing::warn!(cle = op.cle.nom_court(), erreur = %e, "écriture élevée échouée");
            code_sortie::ECHEC
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processus_eleve_bout_en_bout() {
        let reg = RegistreEcritureMemoire::new();
        let op = Operation {
            portee: Portee::Machine,
            cle: CleAutorisee::BlocageChrome,
            nom: "1".into(),
            avant: None,
            apres: Some(ValeurRegistre::Texte(
                "abcdefghijklmnopabcdefghijklmnop".into(),
            )),
        };
        let jetons = arguments::encoder(&op).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(executer_eleve(&jetons, false, &reg), code_sortie::NON_ELEVE);
        assert!(reg.journal().is_empty());
        assert_eq!(executer_eleve(&jetons, true, &reg), code_sortie::SUCCES);
        // Rejouer la même opération : l'état n'est plus « absente ».
        assert_eq!(executer_eleve(&jetons, true, &reg), code_sortie::ECART);
        assert_eq!(
            executer_eleve(&["x".into()], true, &reg),
            code_sortie::ARGUMENTS_INVALIDES
        );
        let inverse = arguments::encoder(&op.inverse()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(executer_eleve(&inverse, true, &reg), code_sortie::SUCCES);
        assert!(reg.valeurs_de(Portee::Machine, op.cle.chemin()).is_empty());
    }
}
