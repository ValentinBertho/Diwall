//! Élévation administrateur à la demande (VIG-4).
//!
//! Principe : l'exe tourne toujours **sans** droits administrateur
//! (`asInvoker`). Quand une action en a besoin, l'interface affiche d'abord
//! une explication, puis appelle [`executer_eleve`] qui relance **le même
//! exe** avec le verbe `runas` (invite UAC de Windows) et un seul argument
//! d'action, pris dans une liste fermée ([`ActionPrivilegiee`]). Le processus
//! élevé n'ouvre aucune fenêtre : il exécute l'action, rend un code de sortie
//! et se termine.
//!
//! Sécurité : le processus élevé ne reçoit **aucune donnée libre** (ni
//! chemin, ni texte) du processus non élevé ; tout argument inattendu est
//! refusé ([`lire_arguments`]).
//!
//! Actions :
//! - [`ActionPrivilegiee::Diagnostic`], en lecture seule : vérifie que le
//!   processus est bien élevé ;
//! - [`ActionPrivilegiee::EcrireRegistre`] (VIG-23, VIG-15) : une seule
//!   opération HKLM, transmise en quatre jetons de caractères sûrs
//!   (`[a-z0-9:-]`, longueur bornée). Cette crate ne vérifie que leur
//!   **forme** ; leur sens (clé de la liste fermée, valeurs permises) est
//!   revalidé par la crate `ecriture` dans le processus élevé.

/// Argument qui fait entrer l'exe en mode « action privilégiée ».
pub const ARGUMENT_ACTION: &str = "--action-privilegiee";

/// Codes de sortie du processus élevé.
pub mod code_sortie {
    pub const SUCCES: i32 = 0;
    pub const ARGUMENTS_INVALIDES: i32 = 64;
    pub const NON_ELEVE: i32 = 65;
}

/// Actions qui peuvent être exécutées avec élévation. Liste fermée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionPrivilegiee {
    /// Vérifie que l'élévation fonctionne. Ne modifie rien.
    Diagnostic,
    /// Écrit une valeur HKLM de la liste fermée de la crate `ecriture`.
    EcrireRegistre { jetons: [String; 4] },
}

/// Longueur maximale d'un jeton d'écriture.
pub const JETON_MAX: usize = 1100;

/// Forme d'un jeton : non vide, borné, `[a-z0-9:-]` uniquement (aucun
/// espace ni guillemet : pas d'échappement sur la ligne de commande).
pub fn jeton_sur(j: &str) -> bool {
    !j.is_empty()
        && j.len() <= JETON_MAX
        && j.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b':' || b == b'-')
}

impl ActionPrivilegiee {
    pub fn nom(&self) -> &'static str {
        match self {
            ActionPrivilegiee::Diagnostic => "diagnostic",
            ActionPrivilegiee::EcrireRegistre { .. } => "ecrire-registre",
        }
    }

    /// Action sans paramètre désignée par son nom.
    pub fn depuis_nom(nom: &str) -> Option<Self> {
        match nom {
            "diagnostic" => Some(ActionPrivilegiee::Diagnostic),
            _ => None,
        }
    }

    /// Arguments passés au processus élevé (après `--action-privilegiee`).
    pub fn arguments(&self) -> Vec<&str> {
        let mut a = vec![self.nom()];
        if let ActionPrivilegiee::EcrireRegistre { jetons } = self {
            a.extend(jetons.iter().map(String::as_str));
        }
        a
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErreurElevation {
    #[error("arguments d'action privilégiée invalides")]
    ArgumentsInvalides,
    #[error("élévation non prise en charge sur ce système")]
    NonPriseEnCharge,
    #[error("échec du lancement élevé (code Windows {0})")]
    Lancement(u32),
    #[error("échec de l'attente du processus élevé")]
    Attente,
}

/// Issue d'une demande d'élévation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueElevation {
    /// L'utilisateur a accepté ; code de sortie du processus élevé.
    Terminee { code: i32 },
    /// L'utilisateur a refusé l'invite UAC.
    Refusee,
}

/// Analyse les arguments de la ligne de commande (sans le nom de l'exe).
///
/// - `None` : lancement normal (interface) ;
/// - `Some(Ok(action))` : mode action privilégiée ;
/// - `Some(Err(_))` : l'argument d'action est présent mais la ligne est
///   invalide ; le processus doit s'arrêter sans rien faire.
pub fn lire_arguments<I, S>(args: I) -> Option<Result<ActionPrivilegiee, ErreurElevation>>
where
    I: IntoIterator<Item = S>,
    S: AsRef<std::ffi::OsStr>,
{
    let args: Vec<_> = args.into_iter().collect();
    let present = args.iter().any(|a| a.as_ref() == ARGUMENT_ACTION);
    if !present {
        return None;
    }
    // Formes exactes attendues : `--action-privilegiee <nom>` ou
    // `--action-privilegiee ecrire-registre <4 jetons>`, rien d'autre.
    let textes: Option<Vec<&str>> = args.iter().map(|a| a.as_ref().to_str()).collect();
    let action = match textes.as_deref() {
        Some([drapeau, nom]) if *drapeau == ARGUMENT_ACTION => {
            ActionPrivilegiee::depuis_nom(nom).ok_or(ErreurElevation::ArgumentsInvalides)
        }
        Some([drapeau, "ecrire-registre", a, b, c, d]) if *drapeau == ARGUMENT_ACTION => {
            let jetons = [*a, *b, *c, *d];
            if jetons.iter().all(|j| jeton_sur(j)) {
                Ok(ActionPrivilegiee::EcrireRegistre {
                    jetons: jetons.map(str::to_owned),
                })
            } else {
                Err(ErreurElevation::ArgumentsInvalides)
            }
        }
        _ => Err(ErreurElevation::ArgumentsInvalides),
    };
    Some(action)
}

/// Exécute une action dans le processus élevé et renvoie le code de sortie.
/// `EcrireRegistre` est traité par l'application (crate `ecriture`) : ici,
/// il est refusé.
pub fn executer_action_privilegiee(action: &ActionPrivilegiee) -> i32 {
    match action {
        ActionPrivilegiee::Diagnostic => {
            if est_eleve() {
                code_sortie::SUCCES
            } else {
                code_sortie::NON_ELEVE
            }
        }
        ActionPrivilegiee::EcrireRegistre { .. } => code_sortie::ARGUMENTS_INVALIDES,
    }
}

/// Le processus courant a-t-il un jeton élevé ?
pub fn est_eleve() -> bool {
    #[cfg(windows)]
    {
        win32::est_eleve()
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// Relance l'exe courant avec élévation pour exécuter `action`, et attend sa
/// fin. Bloquant : à appeler hors du thread de l'interface.
pub fn executer_eleve(action: &ActionPrivilegiee) -> Result<IssueElevation, ErreurElevation> {
    tracing::info!(action = action.nom(), "demande d'élévation");
    if let ActionPrivilegiee::EcrireRegistre { jetons } = action
        && !jetons.iter().all(|j| jeton_sur(j))
    {
        return Err(ErreurElevation::ArgumentsInvalides);
    }
    #[cfg(windows)]
    {
        let issue = win32::lancer_eleve(action);
        tracing::info!(action = action.nom(), issue = ?issue, "fin de l'élévation");
        issue
    }
    #[cfg(not(windows))]
    {
        let _ = action;
        Err(ErreurElevation::NonPriseEnCharge)
    }
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod win32 {
    //! Appels Win32. Chaque bloc `unsafe` documente son invariant.

    use std::os::windows::ffi::OsStrExt;

    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, GetLastError, HANDLE};
    use windows_sys::Win32::Security::{
        GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation,
    };
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetExitCodeProcess, INFINITE, OpenProcessToken, WaitForSingleObject,
    };
    use windows_sys::Win32::UI::Shell::{
        SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    use super::{ARGUMENT_ACTION, ActionPrivilegiee, ErreurElevation, IssueElevation};

    fn large(s: &std::ffi::OsStr) -> Vec<u16> {
        s.encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn est_eleve() -> bool {
        let mut jeton: HANDLE = std::ptr::null_mut();
        // SAFETY : GetCurrentProcess renvoie un pseudo-handle toujours valide ;
        // `jeton` est un pointeur valide vers un HANDLE.
        if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut jeton) } == 0 {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut taille = 0u32;
        // SAFETY : `jeton` est valide (appel précédent réussi) ; le tampon a
        // exactement la taille de TOKEN_ELEVATION, passée en paramètre.
        let ok = unsafe {
            GetTokenInformation(
                jeton,
                TokenElevation,
                (&mut elevation as *mut TOKEN_ELEVATION).cast(),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut taille,
            )
        };
        // SAFETY : `jeton` a été ouvert ci-dessus et n'est fermé qu'ici.
        unsafe { CloseHandle(jeton) };
        ok != 0 && elevation.TokenIsElevated != 0
    }

    pub fn lancer_eleve(action: &ActionPrivilegiee) -> Result<IssueElevation, ErreurElevation> {
        let exe = std::env::current_exe().map_err(|_| ErreurElevation::Lancement(0))?;
        let fichier = large(exe.as_os_str());
        let verbe = large(std::ffi::OsStr::new("runas"));
        // Les arguments ne contiennent ni espace ni guillemet (jetons vérifiés
        // par `executer_eleve`) : pas d'échappement nécessaire, et
        // `lire_arguments` revérifie la forme côté processus élevé.
        let parametres = large(std::ffi::OsStr::new(&format!(
            "{ARGUMENT_ACTION} {}",
            action.arguments().join(" ")
        )));

        // SAFETY : SHELLEXECUTEINFOW est une structure C dont l'état « tout à
        // zéro » est valide (pointeurs nuls, champs facultatifs absents).
        let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
        info.lpVerb = verbe.as_ptr();
        info.lpFile = fichier.as_ptr();
        info.lpParameters = parametres.as_ptr();
        info.nShow = SW_HIDE;

        // SAFETY : `info` est initialisée ; les chaînes pointées vivent
        // jusqu'à la fin de la fonction et sont terminées par un NUL.
        if unsafe { ShellExecuteExW(&mut info) } == 0 {
            // SAFETY : lecture de l'erreur du thread courant.
            let code = unsafe { GetLastError() };
            return if code == ERROR_CANCELLED {
                Ok(IssueElevation::Refusee)
            } else {
                Err(ErreurElevation::Lancement(code))
            };
        }
        let processus = info.hProcess;
        if processus.is_null() {
            return Err(ErreurElevation::Attente);
        }
        // SAFETY : `processus` est un handle valide fourni par ShellExecuteExW
        // (SEE_MASK_NOCLOSEPROCESS) ; il est fermé une seule fois ci-dessous.
        let (ok, code) = unsafe {
            WaitForSingleObject(processus, INFINITE);
            let mut code = 0u32;
            let ok = GetExitCodeProcess(processus, &mut code);
            CloseHandle(processus);
            (ok, code)
        };
        if ok == 0 {
            Err(ErreurElevation::Attente)
        } else {
            Ok(IssueElevation::Terminee { code: code as i32 })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lancement_normal_sans_argument() {
        assert_eq!(lire_arguments(Vec::<String>::new()), None);
        assert_eq!(lire_arguments(["--autre"]), None);
    }

    #[test]
    fn action_valide() {
        assert_eq!(
            lire_arguments([ARGUMENT_ACTION, "diagnostic"]),
            Some(Ok(ActionPrivilegiee::Diagnostic))
        );
    }

    #[test]
    fn toute_autre_forme_est_refusee() {
        let invalide = Some(Err(ErreurElevation::ArgumentsInvalides));
        assert_eq!(lire_arguments([ARGUMENT_ACTION]), invalide);
        assert_eq!(lire_arguments([ARGUMENT_ACTION, "inconnue"]), invalide);
        assert_eq!(lire_arguments([ARGUMENT_ACTION, "Diagnostic"]), invalide);
        assert_eq!(
            lire_arguments([ARGUMENT_ACTION, "diagnostic", "C:\\x"]),
            invalide
        );
        assert_eq!(
            lire_arguments(["x", ARGUMENT_ACTION, "diagnostic"]),
            invalide
        );
    }

    #[test]
    fn noms_aller_retour() {
        let a = ActionPrivilegiee::Diagnostic;
        assert_eq!(ActionPrivilegiee::depuis_nom(a.nom()), Some(a));
    }

    #[test]
    fn ecriture_registre_forme_stricte() {
        let ok = lire_arguments([
            ARGUMENT_ACTION,
            "ecrire-registre",
            "blocage-chrome",
            "h:31",
            "absente",
            "sz:61",
        ]);
        let attendu = ActionPrivilegiee::EcrireRegistre {
            jetons: ["blocage-chrome", "h:31", "absente", "sz:61"].map(str::to_owned),
        };
        assert_eq!(ok, Some(Ok(attendu.clone())));
        assert_eq!(
            attendu.arguments(),
            vec![
                "ecrire-registre",
                "blocage-chrome",
                "h:31",
                "absente",
                "sz:61"
            ]
        );
        let invalide = Some(Err(ErreurElevation::ArgumentsInvalides));
        // Trois jetons, cinq jetons, caractères interdits, jeton vide.
        assert_eq!(
            lire_arguments([ARGUMENT_ACTION, "ecrire-registre", "a", "b", "c"]),
            invalide
        );
        assert_eq!(
            lire_arguments([ARGUMENT_ACTION, "ecrire-registre", "a", "b", "c", "d", "e"]),
            invalide
        );
        for mauvais in ["C:\\x", "a b", "\"x\"", "", "A", &"a".repeat(JETON_MAX + 1)] {
            assert_eq!(
                lire_arguments([ARGUMENT_ACTION, "ecrire-registre", "a", mauvais, "c", "d"]),
                invalide,
                "{mauvais:?}"
            );
        }
        assert_eq!(
            lire_arguments([ARGUMENT_ACTION, "ecrire-registre"]),
            invalide
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn hors_windows_pas_d_elevation() {
        assert!(!est_eleve());
        assert_eq!(
            executer_eleve(&ActionPrivilegiee::Diagnostic),
            Err(ErreurElevation::NonPriseEnCharge)
        );
        assert_eq!(
            executer_action_privilegiee(&ActionPrivilegiee::Diagnostic),
            code_sortie::NON_ELEVE
        );
    }
}
