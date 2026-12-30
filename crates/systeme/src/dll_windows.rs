//! Dossiers où Windows cherche les DLL chargées pendant l'exécution.
//!
//! Par défaut, Windows regarde d'abord dans le dossier du programme : une
//! DLL posée à côté de Diwall.exe (dans Téléchargements, par exemple) serait
//! chargée, y compris quand Diwall est relancé avec les droits
//! administrateur. Les DLL chargées avant `main` sont couvertes, elles, par
//! l'option `/DEPENDENTLOADFLAG` de l'édition de liens
//! (`src-tauri/build.rs`), qui retarde aussi le chargement de celles que
//! cette option ne protège pas.

#![allow(unsafe_code)]

use windows_sys::Win32::System::LibraryLoader::{
    LOAD_LIBRARY_SEARCH_SYSTEM32, LOAD_LIBRARY_SEARCH_USER_DIRS, SetDefaultDllDirectories,
};

/// `false` si Windows refuse (fonction absente avant Windows 8).
pub fn restreindre() -> bool {
    // SAFETY : aucun pointeur ; ne change que ce processus.
    unsafe {
        SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32 | LOAD_LIBRARY_SEARCH_USER_DIRS) != 0
    }
}
