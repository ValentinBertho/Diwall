//! Comptes locaux et membres du groupe Administrateurs (lot 2.2), par
//! `NetUserEnum` et `NetLocalGroupGetMembers` : sur un poste de travail, tout
//! utilisateur authentifié peut les appeler, sans élévation.
//!
//! Le groupe Administrateurs est désigné par son SID connu (`S-1-5-32-544`)
//! puis résolu en nom, car ce nom est traduit (« Administrateurs »).
//! Aucun nom de compte n'est journalisé.

use std::ptr;

use comptes_locaux::{Comptes, SourceComptes, assembler};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_MORE_DATA, HANDLE, HLOCAL, LocalFree};
use windows_sys::Win32::NetworkManagement::NetManagement::{
    FILTER_NORMAL_ACCOUNT, LOCALGROUP_MEMBERS_INFO_2, MAX_PREFERRED_LENGTH, NERR_Success,
    NetApiBufferFree, NetLocalGroupGetMembers, NetUserEnum, UF_ACCOUNTDISABLE, USER_INFO_20,
};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{
    CreateWellKnownSid, GetTokenInformation, LookupAccountSidW, PSID, SECURITY_MAX_SID_SIZE,
    SID_NAME_USE, SidTypeAlias, SidTypeGroup, SidTypeWellKnownGroup, TOKEN_QUERY, TOKEN_USER,
    TokenUser, WinBuiltinAdministratorsSid,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Source réelle des comptes.
pub struct SourceWindows;

/// Chaîne UTF-16 terminée par un zéro.
///
/// # Sécurité
/// `p` est nul ou pointe vers une chaîne terminée par un zéro, valide le
/// temps de l'appel (tampons rendus par les API ci-dessus).
#[allow(unsafe_code)]
unsafe fn chaine(p: *const u16) -> String {
    if p.is_null() {
        return String::new();
    }
    let mut n = 0usize;
    // SAFETY : chaîne terminée par un zéro (contrat de l'appelant).
    unsafe {
        while *p.add(n) != 0 {
            n += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(p, n))
    }
}

/// (nom, RID, actif) des comptes locaux.
#[allow(unsafe_code)]
fn utilisateurs() -> Result<Vec<(String, u32, bool)>, String> {
    let mut tous = Vec::new();
    let mut reprise: u32 = 0;
    loop {
        let mut tampon: *mut u8 = ptr::null_mut();
        let (mut lus, mut total) = (0u32, 0u32);
        // SAFETY : pointeurs de sortie valides ; le tampon alloué par l'API
        // est libéré par NetApiBufferFree ci-dessous.
        let r = unsafe {
            NetUserEnum(
                ptr::null(),
                20,
                FILTER_NORMAL_ACCOUNT,
                &mut tampon,
                MAX_PREFERRED_LENGTH,
                &mut lus,
                &mut total,
                &mut reprise,
            )
        };
        if !tampon.is_null() {
            if r == NERR_Success || r == ERROR_MORE_DATA {
                // SAFETY : l'API a écrit `lus` structures USER_INFO_20.
                let infos = unsafe {
                    std::slice::from_raw_parts(tampon as *const USER_INFO_20, lus as usize)
                };
                for i in infos {
                    // SAFETY : chaîne du tampon, encore alloué.
                    let nom = unsafe { chaine(i.usri20_name) };
                    tous.push((
                        nom,
                        i.usri20_user_id,
                        i.usri20_flags & UF_ACCOUNTDISABLE == 0,
                    ));
                }
            }
            // SAFETY : tampon alloué par NetUserEnum.
            unsafe { NetApiBufferFree(tampon as *const _) };
        }
        if r == NERR_Success {
            return Ok(tous);
        }
        if r != ERROR_MORE_DATA {
            return Err(format!("NetUserEnum : {r}"));
        }
    }
}

/// Nom (traduit) du groupe Administrateurs, terminé par un zéro.
#[allow(unsafe_code)]
fn nom_groupe_administrateurs() -> Result<Vec<u16>, String> {
    let mut sid = [0u8; SECURITY_MAX_SID_SIZE as usize];
    let mut taille = SECURITY_MAX_SID_SIZE;
    // SAFETY : tampon de la taille maximale d'un SID.
    let ok = unsafe {
        CreateWellKnownSid(
            WinBuiltinAdministratorsSid,
            ptr::null_mut(),
            sid.as_mut_ptr() as PSID,
            &mut taille,
        )
    };
    if ok == 0 {
        return Err("CreateWellKnownSid".into());
    }
    let mut nom = [0u16; 256];
    let mut domaine = [0u16; 256];
    let (mut n, mut d) = (nom.len() as u32, domaine.len() as u32);
    let mut usage: SID_NAME_USE = 0;
    // SAFETY : tampons et longueurs cohérents ; SID valide ci-dessus.
    let ok = unsafe {
        LookupAccountSidW(
            ptr::null(),
            sid.as_mut_ptr() as PSID,
            nom.as_mut_ptr(),
            &mut n,
            domaine.as_mut_ptr(),
            &mut d,
            &mut usage,
        )
    };
    if ok == 0 {
        return Err("LookupAccountSidW".into());
    }
    let mut v: Vec<u16> = nom.iter().copied().take_while(|c| *c != 0).collect();
    v.push(0);
    Ok(v)
}

/// SID d'un membre en texte (`S-1-5-…`).
#[allow(unsafe_code)]
fn sid_texte(sid: PSID) -> Option<String> {
    let mut texte: *mut u16 = ptr::null_mut();
    // SAFETY : SID rendu par l'API ; la chaîne allouée est libérée par
    // LocalFree.
    unsafe {
        if ConvertSidToStringSidW(sid, &mut texte) == 0 || texte.is_null() {
            return None;
        }
        let s = chaine(texte);
        LocalFree(texte as HLOCAL);
        Some(s)
    }
}

/// SID du compte du processus. Pour un processus élevé avec un autre compte,
/// c'est cet autre compte.
#[allow(unsafe_code)]
pub fn sid_courant() -> Option<String> {
    let mut jeton: HANDLE = ptr::null_mut();
    // SAFETY : pseudo-handle toujours valide ; `jeton` reçoit le handle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut jeton) } == 0 {
        return None;
    }
    // TOKEN_USER suivi de son SID ; `u64` pour l'alignement du pointeur.
    let mut tampon = [0u64; (size_of::<TOKEN_USER>() + SECURITY_MAX_SID_SIZE as usize).div_ceil(8)];
    let mut taille = 0u32;
    // SAFETY : `jeton` est valide ; la taille passée est celle du tampon.
    let ok = unsafe {
        GetTokenInformation(
            jeton,
            TokenUser,
            tampon.as_mut_ptr().cast(),
            size_of_val(&tampon) as u32,
            &mut taille,
        )
    };
    // SAFETY : ouvert ci-dessus, fermé ici seulement.
    unsafe { CloseHandle(jeton) };
    if ok == 0 {
        return None;
    }
    // SAFETY : l'appel a réussi, le tampon aligné commence par un
    // TOKEN_USER dont le SID pointe dans ce même tampon, encore vivant.
    let sid = unsafe { (*tampon.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    sid_texte(sid)
}

/// (DOMAINE\nom, SID, usage) des membres du groupe.
#[allow(unsafe_code)]
fn membres(groupe: &[u16]) -> Result<Vec<(String, String, SID_NAME_USE)>, String> {
    let mut tous = Vec::new();
    let mut reprise: usize = 0;
    loop {
        let mut tampon: *mut u8 = ptr::null_mut();
        let (mut lus, mut total) = (0u32, 0u32);
        // SAFETY : nom terminé par un zéro, pointeurs de sortie valides.
        let r = unsafe {
            NetLocalGroupGetMembers(
                ptr::null(),
                groupe.as_ptr(),
                2,
                &mut tampon,
                MAX_PREFERRED_LENGTH,
                &mut lus,
                &mut total,
                &mut reprise,
            )
        };
        if !tampon.is_null() {
            if r == NERR_Success || r == ERROR_MORE_DATA {
                // SAFETY : l'API a écrit `lus` structures.
                let infos = unsafe {
                    std::slice::from_raw_parts(
                        tampon as *const LOCALGROUP_MEMBERS_INFO_2,
                        lus as usize,
                    )
                };
                for i in infos {
                    // SAFETY : chaîne du tampon, encore alloué.
                    let nom = unsafe { chaine(i.lgrmi2_domainandname) };
                    if let Some(sid) = sid_texte(i.lgrmi2_sid) {
                        tous.push((nom, sid, i.lgrmi2_sidusage));
                    }
                }
            }
            // SAFETY : tampon alloué par NetLocalGroupGetMembers.
            unsafe { NetApiBufferFree(tampon as *const _) };
        }
        if r == NERR_Success {
            return Ok(tous);
        }
        if r != ERROR_MORE_DATA {
            return Err(format!("NetLocalGroupGetMembers : {r}"));
        }
    }
}

impl SourceComptes for SourceWindows {
    fn lire(&self) -> Result<Comptes, String> {
        let utilisateurs = utilisateurs()?;
        let groupe = nom_groupe_administrateurs()?;
        let membres = membres(&groupe)?;
        let env = |n: &str| std::env::var(n).unwrap_or_default();
        Ok(assembler(
            utilisateurs,
            membres
                .into_iter()
                .map(|(nom, sid, usage)| {
                    let groupe =
                        [SidTypeGroup, SidTypeWellKnownGroup, SidTypeAlias].contains(&usage);
                    (nom, sid, groupe)
                })
                .collect(),
            &env("COMPUTERNAME"),
            &env("USERDOMAIN"),
            &env("USERNAME"),
        ))
    }
}
