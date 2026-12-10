//! Accès au système Windows, en **lecture seule** (VIG-2, VIG-4).
//!
//! Rôle :
//! - construire l'[`Environnement`](noyau::Environnement) réel (dossiers
//!   connus, registre) injecté dans les modules ;
//! - fournir le mécanisme d'élévation à la demande ([`elevation`]).
//!
//! Ce que cette crate ne fait PAS : aucune écriture dans le registre ou dans
//! les fichiers de l'utilisateur. Le registre est ouvert avec `KEY_READ`
//! seulement.
//!
//! Exception à la règle du workspace : `unsafe` est permis, mais uniquement
//! dans les sous-modules `#[cfg(windows)]` qui appellent Win32. Toute la
//! logique commune (analyse des arguments, chemins) est testable sous Linux.

pub mod dossiers;
pub mod elevation;
#[cfg(windows)]
mod registre_windows;

use std::sync::Arc;

#[cfg(not(windows))]
use noyau::RegistreMemoire;
use noyau::{Environnement, Registre};

/// Registre réel sous Windows, registre vide ailleurs (développement).
pub fn registre_systeme() -> Arc<dyn Registre> {
    #[cfg(windows)]
    {
        Arc::new(registre_windows::RegistreWindows)
    }
    #[cfg(not(windows))]
    {
        Arc::new(RegistreMemoire::new())
    }
}

/// Environnement réel de la session courante.
pub fn environnement_systeme() -> Environnement {
    dossiers::environnement_depuis(|nom| std::env::var_os(nom), registre_systeme())
}
