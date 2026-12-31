//! Vérification de signature Authenticode sous Windows (VIG-20).
//!
//! - `WinVerifyTrust` sur la signature intégrée au fichier ; à défaut, sur
//!   le **catalogue** système qui le référence (la plupart des programmes de
//!   Windows sont signés par catalogue, pas dans le fichier).
//! - **Aucun réseau** : pas de contrôle de révocation (`WTD_REVOKE_NONE`,
//!   `WTD_REVOCATION_CHECK_NONE`) et récupération d'URL limitée au cache
//!   (`WTD_CACHE_ONLY_URL_RETRIEVAL`). Une signature révoquée depuis peut donc
//!   apparaître valide : limite assumée (questions ouvertes).
//! - Un fichier que OneDrive garde en ligne n'est pas ouvert : le lire le
//!   ferait télécharger. Sa signature reste inconnue.
//! - Éditeur déclaré : `CompanyName` de la ressource de version.
//!
//! Lecture seule : le fichier est ouvert en lecture par `std::fs::File`.

#![allow(unsafe_code)]

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::fs::MetadataExt;
use std::os::windows::io::AsRawHandle;
use std::path::Path;

use noyau::{EtatSignature, InfoFichier, Verificateur};
use windows_sys::Win32::Foundation::{
    CRYPT_E_FILE_ERROR, HANDLE, TRUST_E_NOSIGNATURE, TRUST_E_PROVIDER_UNKNOWN,
    TRUST_E_SUBJECT_FORM_UNKNOWN,
};
use windows_sys::Win32::Security::Cryptography::Catalog::{
    CATALOG_INFO, CryptCATAdminAcquireContext2, CryptCATAdminCalcHashFromFileHandle2,
    CryptCATAdminEnumCatalogFromHash, CryptCATAdminReleaseCatalogContext,
    CryptCATAdminReleaseContext, CryptCATCatalogInfoFromContext,
};
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_SHA256_ALGORITHM, CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW,
};
use windows_sys::Win32::Security::WinTrust::{
    WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_CATALOG_INFO, WINTRUST_DATA, WINTRUST_FILE_INFO,
    WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_CATALOG, WTD_CHOICE_FILE, WTD_DISABLE_MD2_MD4,
    WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
    WTD_UI_NONE, WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
};
use windows_sys::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, GetFileVersionInfoSizeW,
    GetFileVersionInfoW, VerQueryValueW,
};

fn large(s: &std::ffi::OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// Vérificateur réel (Windows).
pub struct VerificateurWindows;

impl Verificateur for VerificateurWindows {
    fn verifier(&self, chemin: &Path) -> InfoFichier {
        let en_ligne = std::fs::metadata(chemin).is_ok_and(|m| {
            m.file_attributes() & (FILE_ATTRIBUTE_OFFLINE | FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS)
                != 0
        });
        if en_ligne {
            return InfoFichier::inconnu();
        }
        let Ok(fichier) = std::fs::File::open(chemin) else {
            return InfoFichier::inconnu();
        };
        let chemin_w = large(chemin.as_os_str());
        let handle = fichier.as_raw_handle() as HANDLE;
        let (signature, signataire) = match verifier_integree(&chemin_w, handle) {
            Issue::NonSigne => verifier_catalogue(&chemin_w, handle),
            Issue::Valide(s) => (EtatSignature::Valide, s),
            Issue::Invalide => (EtatSignature::Invalide, None),
            Issue::Inconnue => (EtatSignature::Inconnue, None),
        };
        InfoFichier {
            signature,
            signataire,
            editeur_declare: editeur_declare(&chemin_w),
        }
    }
}

enum Issue {
    Valide(Option<String>),
    NonSigne,
    Invalide,
    Inconnue,
}

fn donnees_confiance(choix: u32) -> WINTRUST_DATA {
    WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: choix,
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE | WTD_DISABLE_MD2_MD4,
        ..Default::default()
    }
}

/// Appelle `WinVerifyTrust`, lit le signataire, puis libère l'état.
///
/// SAFETY (pour l'appelant) : `donnees` pointe vers des structures vivantes
/// pendant tout l'appel.
unsafe fn verifier(donnees: &mut WINTRUST_DATA) -> Issue {
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY : fenêtre nulle (`WTD_UI_NONE`), action et données valides.
    let code = unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (donnees as *mut WINTRUST_DATA).cast::<c_void>(),
        )
    };
    let issue = match code {
        0 => Issue::Valide(unsafe { signataire(donnees.hWVTStateData) }),
        TRUST_E_NOSIGNATURE | TRUST_E_SUBJECT_FORM_UNKNOWN | TRUST_E_PROVIDER_UNKNOWN => {
            Issue::NonSigne
        }
        CRYPT_E_FILE_ERROR => Issue::Inconnue,
        _ => Issue::Invalide,
    };
    donnees.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY : fermeture de l'état ouvert par l'appel précédent.
    unsafe {
        WinVerifyTrust(
            std::ptr::null_mut(),
            &mut action,
            (donnees as *mut WINTRUST_DATA).cast::<c_void>(),
        );
    }
    issue
}

/// Nom du premier signataire, lu dans l'état de vérification encore ouvert.
///
/// SAFETY : `etat` est l'état renvoyé par un `WinVerifyTrust` réussi et pas
/// encore fermé ; les pointeurs renvoyés par WinTrust sont vérifiés non nuls.
unsafe fn signataire(etat: HANDLE) -> Option<String> {
    unsafe {
        let prov = WTHelperProvDataFromStateData(etat);
        if prov.is_null() {
            return None;
        }
        let sgnr = WTHelperGetProvSignerFromChain(prov, 0, 0, 0);
        if sgnr.is_null() || (*sgnr).csCertChain == 0 || (*sgnr).pasCertChain.is_null() {
            return None;
        }
        let cert = (*(*sgnr).pasCertChain).pCert;
        if cert.is_null() {
            return None;
        }
        let n = CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            std::ptr::null(),
            std::ptr::null_mut(),
            0,
        );
        if n <= 1 {
            return None;
        }
        let mut tampon = vec![0u16; n as usize];
        CertGetNameStringW(
            cert,
            CERT_NAME_SIMPLE_DISPLAY_TYPE,
            0,
            std::ptr::null(),
            tampon.as_mut_ptr(),
            n,
        );
        let nom = String::from_utf16_lossy(&tampon[..(n as usize - 1)]);
        (!nom.trim().is_empty()).then_some(nom)
    }
}

fn verifier_integree(chemin_w: &[u16], handle: HANDLE) -> Issue {
    let mut fichier = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: chemin_w.as_ptr(),
        hFile: handle,
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut donnees = donnees_confiance(WTD_CHOICE_FILE);
    donnees.Anonymous.pFile = &mut fichier;
    // SAFETY : `fichier` et `chemin_w` vivent jusqu'à la fin de l'appel.
    unsafe { verifier(&mut donnees) }
}

/// Signature par catalogue : empreinte du fichier, catalogue qui la
/// contient, puis vérification du membre de ce catalogue.
fn verifier_catalogue(chemin_w: &[u16], handle: HANDLE) -> (EtatSignature, Option<String>) {
    // SHA-256 (Windows 10 et suivants), puis SHA-1 (anciens catalogues).
    for algorithme in [BCRYPT_SHA256_ALGORITHM, std::ptr::null()] {
        let mut admin: isize = 0;
        // SAFETY : sortie `admin` valide ; algorithme constant ou nul.
        let ok = unsafe {
            CryptCATAdminAcquireContext2(
                &mut admin,
                std::ptr::null(),
                algorithme,
                std::ptr::null(),
                0,
            )
        };
        if ok == 0 {
            continue;
        }
        let resultat = catalogue_avec(admin, chemin_w, handle);
        // SAFETY : contexte acquis ci-dessus.
        unsafe { CryptCATAdminReleaseContext(admin, 0) };
        if let Some(r) = resultat {
            return r;
        }
    }
    (EtatSignature::NonSigne, None)
}

fn catalogue_avec(
    admin: isize,
    chemin_w: &[u16],
    handle: HANDLE,
) -> Option<(EtatSignature, Option<String>)> {
    let mut taille: u32 = 0;
    // SAFETY : premier appel pour connaître la taille de l'empreinte.
    unsafe {
        CryptCATAdminCalcHashFromFileHandle2(admin, handle, &mut taille, std::ptr::null_mut(), 0)
    };
    if taille == 0 || taille > 256 {
        return None;
    }
    let mut empreinte = vec![0u8; taille as usize];
    // SAFETY : tampon de `taille` octets.
    let ok = unsafe {
        CryptCATAdminCalcHashFromFileHandle2(admin, handle, &mut taille, empreinte.as_mut_ptr(), 0)
    };
    if ok == 0 {
        return None;
    }
    // SAFETY : empreinte valide ; pas de catalogue précédent.
    let catalogue = unsafe {
        CryptCATAdminEnumCatalogFromHash(admin, empreinte.as_ptr(), taille, 0, std::ptr::null_mut())
    };
    if catalogue == 0 {
        return None;
    }
    let mut info = CATALOG_INFO {
        cbStruct: size_of::<CATALOG_INFO>() as u32,
        wszCatalogFile: [0; 260],
    };
    // SAFETY : contexte de catalogue valide, `info` initialisée.
    let ok = unsafe { CryptCATCatalogInfoFromContext(catalogue, &mut info, 0) };
    let resultat = if ok == 0 {
        None
    } else {
        let etiquette: Vec<u16> = empreinte
            .iter()
            .map(|o| format!("{o:02X}"))
            .collect::<String>()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let mut membre = WINTRUST_CATALOG_INFO {
            cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
            dwCatalogVersion: 0,
            pcwszCatalogFilePath: info.wszCatalogFile.as_ptr(),
            pcwszMemberTag: etiquette.as_ptr(),
            pcwszMemberFilePath: chemin_w.as_ptr(),
            hMemberFile: handle,
            pbCalculatedFileHash: empreinte.as_mut_ptr(),
            cbCalculatedFileHash: taille,
            pcCatalogContext: std::ptr::null_mut(),
            hCatAdmin: admin,
        };
        let mut donnees = donnees_confiance(WTD_CHOICE_CATALOG);
        donnees.Anonymous.pCatalog = &mut membre;
        // SAFETY : toutes les structures référencées vivent jusqu'ici.
        Some(match unsafe { verifier(&mut donnees) } {
            Issue::Valide(s) => (EtatSignature::Valide, s),
            Issue::NonSigne => (EtatSignature::NonSigne, None),
            Issue::Invalide => (EtatSignature::Invalide, None),
            Issue::Inconnue => (EtatSignature::Inconnue, None),
        })
    };
    // SAFETY : libère le contexte de catalogue obtenu ci-dessus.
    unsafe { CryptCATAdminReleaseCatalogContext(admin, catalogue, 0) };
    resultat
}

/// `CompanyName` de la ressource de version, dans la première langue
/// déclarée (puis anglais américain et français en repli).
fn editeur_declare(chemin_w: &[u16]) -> Option<String> {
    let mut poignee = 0u32;
    // SAFETY : chemin terminé par NUL.
    let taille = unsafe { GetFileVersionInfoSizeW(chemin_w.as_ptr(), &mut poignee) };
    if taille == 0 || taille > 16 * 1024 * 1024 {
        return None;
    }
    // Tampon de u32 : les blocs de version sont alignés sur 4 octets.
    let mut bloc = vec![0u32; (taille as usize).div_ceil(4)];
    // SAFETY : tampon d'au moins `taille` octets.
    let ok = unsafe { GetFileVersionInfoW(chemin_w.as_ptr(), 0, taille, bloc.as_mut_ptr().cast()) };
    if ok == 0 {
        return None;
    }
    let requete = |chemin: &str| -> Option<(*const c_void, u32)> {
        let chemin: Vec<u16> = chemin.encode_utf16().chain(std::iter::once(0)).collect();
        let mut p: *mut c_void = std::ptr::null_mut();
        let mut n = 0u32;
        // SAFETY : bloc rempli par GetFileVersionInfoW ; sorties valides.
        let ok = unsafe { VerQueryValueW(bloc.as_ptr().cast(), chemin.as_ptr(), &mut p, &mut n) };
        (ok != 0 && !p.is_null() && n > 0).then_some((p.cast_const(), n))
    };
    let mut langues: Vec<(u16, u16)> = Vec::new();
    if let Some((p, n)) = requete("\\VarFileInfo\\Translation") {
        for i in 0..(n as usize / 4).min(8) {
            // SAFETY : `n` octets lisibles à partir de `p`.
            let (l, c) = unsafe {
                let base = p.cast::<u8>().add(i * 4);
                (
                    std::ptr::read_unaligned(base.cast::<u16>()),
                    std::ptr::read_unaligned(base.add(2).cast::<u16>()),
                )
            };
            langues.push((l, c));
        }
    }
    langues.extend([
        (0x0409, 0x04B0),
        (0x0409, 0x04E4),
        (0x040C, 0x04B0),
        (0x040C, 0x04E4),
    ]);
    for (langue, page) in langues {
        let Some((p, n)) = requete(&format!(
            "\\StringFileInfo\\{langue:04x}{page:04x}\\CompanyName"
        )) else {
            continue;
        };
        // SAFETY : `n` caractères UTF-16 à partir de `p` (aligné sur 2 dans
        // un bloc aligné sur 4) ; on s'arrête au premier NUL.
        let unites = unsafe { std::slice::from_raw_parts(p.cast::<u16>(), n as usize) };
        let fin = unites.iter().position(|&u| u == 0).unwrap_or(unites.len());
        let nom = String::from_utf16_lossy(&unites[..fin]);
        if !nom.trim().is_empty() {
            return Some(nom.trim().to_owned());
        }
    }
    None
}
