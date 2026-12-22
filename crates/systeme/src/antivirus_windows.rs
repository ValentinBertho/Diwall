//! État de l'antivirus d'après le Centre de sécurité de Windows
//! (`WscGetSecurityProviderHealth`), lisible sans droits administrateur.
//!
//! `wscapi.dll` n'existe pas sur Windows Server : elle est chargée à la
//! demande, depuis `System32` seulement, pour que Diwall démarre partout.

#![allow(unsafe_code)]

use noyau::EtatAntivirus;
use windows_sys::Win32::Foundation::FreeLibrary;
use windows_sys::Win32::System::LibraryLoader::{
    GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW,
};

/// `WSC_SECURITY_PROVIDER_ANTIVIRUS`.
const ANTIVIRUS: u32 = 4;

type EtatFournisseur = unsafe extern "system" fn(u32, *mut i32) -> i32;

pub fn etat() -> Option<EtatAntivirus> {
    let nom: Vec<u16> = "wscapi.dll".encode_utf16().chain([0]).collect();
    // SAFETY : nom UTF-16 terminé par NUL, vivant pendant l'appel.
    let dll = unsafe {
        LoadLibraryExW(
            nom.as_ptr(),
            std::ptr::null_mut(),
            LOAD_LIBRARY_SEARCH_SYSTEM32,
        )
    };
    if dll.is_null() {
        return None;
    }
    // SAFETY : `dll` est un module chargé, le nom est terminé par NUL.
    let fonction = unsafe { GetProcAddress(dll, c"WscGetSecurityProviderHealth".as_ptr().cast()) };
    let resultat = fonction.and_then(|f| {
        // SAFETY : signature documentée de WscGetSecurityProviderHealth
        // (DWORD, pointeur vers une énumération de 32 bits) -> HRESULT.
        let f: EtatFournisseur = unsafe { std::mem::transmute(f) };
        let mut sante = -1i32;
        // SAFETY : `sante` est valide en écriture pendant l'appel.
        let r = unsafe { f(ANTIVIRUS, &mut sante) };
        // S_FALSE (1) : le service ne tourne pas, la valeur n'a pas de sens.
        (r == 0).then_some(sante)
    });
    // SAFETY : `dll` vient de LoadLibraryExW et n'est plus utilisée.
    unsafe {
        FreeLibrary(dll);
    }
    match resultat? {
        0 => Some(EtatAntivirus::Actif),
        2 => Some(EtatAntivirus::Insuffisant),
        3 => Some(EtatAntivirus::EnPause),
        // 1 : non surveillé par le Centre de sécurité.
        _ => None,
    }
}
