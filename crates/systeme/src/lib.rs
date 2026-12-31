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

#[cfg(windows)]
mod antivirus_windows;
#[cfg(windows)]
mod comptes_windows;
#[cfg(windows)]
mod dll_windows;
pub mod dossiers;
pub mod elevation;
#[cfg(windows)]
mod registre_windows;
#[cfg(windows)]
mod signature_windows;
#[cfg(windows)]
mod taches_windows;
#[cfg(windows)]
mod webview_windows;

#[cfg(windows)]
pub use webview_windows::environnement as environnement_webview;

use std::sync::Arc;

use noyau::{Environnement, Registre, Verificateur};
#[cfg(not(windows))]
use noyau::{RegistreMemoire, VerificateurMemoire};

/// Vérificateur de signature réel sous Windows (`WinVerifyTrust`, sans
/// réseau) ; ailleurs, toutes les signatures sont « inconnues ».
pub fn verificateur_systeme() -> Arc<dyn Verificateur> {
    #[cfg(windows)]
    {
        Arc::new(signature_windows::VerificateurWindows)
    }
    #[cfg(not(windows))]
    {
        Arc::new(VerificateurMemoire::new())
    }
}

/// Source réelle des comptes sous Windows ; ailleurs, aucun compte.
pub fn source_comptes() -> Arc<dyn comptes_locaux::SourceComptes> {
    #[cfg(windows)]
    {
        Arc::new(comptes_windows::SourceWindows)
    }
    #[cfg(not(windows))]
    {
        Arc::new(comptes_locaux::SourceMemoire::default())
    }
}

/// Planificateur de tâches de Windows, en lecture seule ; `None` ailleurs.
/// Sert quand le dossier des tâches est réservé à l'administrateur.
pub fn source_taches() -> Option<Arc<dyn demarrage::SourceTaches>> {
    #[cfg(windows)]
    {
        Some(Arc::new(taches_windows::Planificateur))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// SID du compte qui a lancé Diwall ; `None` ailleurs que sous Windows ou si
/// Windows ne répond pas. Identifie une personne : jamais journalisé.
pub fn sid_compte() -> Option<String> {
    #[cfg(windows)]
    {
        comptes_windows::sid_courant()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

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
    let mut env = dossiers::environnement_depuis(|nom| std::env::var_os(nom), registre_systeme());
    env.poste = noyau::InfosPoste {
        diwall: std::env::current_exe().ok(),
        antivirus: etat_antivirus(),
    };
    env
}

/// État annoncé par le Centre de sécurité de Windows ; `None` ailleurs, ou
/// s'il ne répond pas.
fn etat_antivirus() -> Option<noyau::EtatAntivirus> {
    #[cfg(windows)]
    {
        antivirus_windows::etat()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Limite aux dossiers de Windows la recherche des DLL chargées à partir de
/// maintenant : une DLL posée à côté de l'exe est ignorée. À appeler en
/// premier dans `main`. Sans effet hors de Windows.
pub fn proteger_chargement_dll() -> bool {
    #[cfg(windows)]
    {
        dll_windows::restreindre()
    }
    #[cfg(not(windows))]
    {
        true
    }
}

/// Affiche une boîte de message native d'erreur. Sert quand l'interface ne
/// peut pas démarrer (WebView2 absent) : c'est alors le seul moyen de
/// prévenir l'utilisateur. Hors Windows, écrit sur la sortie d'erreur.
pub fn message_erreur(titre: &str, texte: &str) {
    #[cfg(windows)]
    {
        boite_message::afficher(titre, texte);
    }
    #[cfg(not(windows))]
    {
        eprintln!("{titre} : {texte}");
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod boite_message {
    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

    fn large(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    pub fn afficher(titre: &str, texte: &str) {
        let titre = large(titre);
        let texte = large(texte);
        // SAFETY : chaînes UTF-16 terminées par NUL, vivantes pendant l'appel ;
        // fenêtre parente nulle autorisée.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                texte.as_ptr(),
                titre.as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}
