//! Autres clés du registre qui lancent un programme sans passer par les
//! listes de démarrage : ouverture de session (`Winlogon`), programme lancé à
//! la place d'un autre (`Image File Execution Options`) et bibliothèques
//! chargées dans les programmes (`AppInit_DLLs`).
//!
//! Lecture seule : Diwall ne propose pas de les modifier, une erreur dans
//! `Winlogon` empêcherait d'ouvrir une session. Ici, seulement les
//! emplacements et le découpage des valeurs ; le verdict suit les règles
//! communes ([`crate::regles`]).

use noyau::Ruche;

pub const WINLOGON: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon";

/// Valeur de `Winlogon` qui lance des programmes à l'ouverture de session.
pub struct ValeurWinlogon {
    pub ruche: Ruche,
    pub nom: &'static str,
    /// Clé d'élément : `winlogon/<portée>/<nom en minuscules>`.
    pub portee: &'static str,
    /// Programme attendu sous le dossier de Windows : seul et signé par
    /// Microsoft, il n'est pas montré.
    pub normal: &'static [&'static str],
}

/// `Userinit` n'est lu par Windows que pour la machine ; `Shell`, défini pour
/// l'utilisateur, l'emporte sur celui de la machine.
pub const VALEURS_WINLOGON: &[ValeurWinlogon] = &[
    ValeurWinlogon {
        ruche: Ruche::Machine,
        nom: "Shell",
        portee: "hklm",
        normal: &["explorer.exe"],
    },
    ValeurWinlogon {
        ruche: Ruche::Utilisateur,
        nom: "Shell",
        portee: "hkcu",
        normal: &["explorer.exe"],
    },
    ValeurWinlogon {
        ruche: Ruche::Machine,
        nom: "Userinit",
        portee: "hklm",
        normal: &["System32", "userinit.exe"],
    },
];

/// Vues 64 et 32 bits : portée, clé.
pub const IFEO: &[(&str, &str)] = &[
    (
        "hklm",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options",
    ),
    (
        "hklm32",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Image File Execution Options",
    ),
];

/// Vues 64 et 32 bits : portée, clé, dossier des DLL désignées par leur nom.
pub const APPINIT: &[(&str, &str, &str)] = &[
    (
        "hklm",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows",
        "System32",
    ),
    (
        "hklm32",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Windows",
        "SysWOW64",
    ),
];

/// Commandes d'une valeur `Winlogon`, séparées par des virgules hors
/// guillemets. Celle de `Userinit` se termine normalement par une virgule.
pub fn commandes_winlogon(valeur: &str) -> Vec<String> {
    decouper(valeur, |c| c == ',')
}

/// DLL de `AppInit_DLLs`, séparées par des espaces ou des virgules.
pub fn dll_appinit(valeur: &str) -> Vec<String> {
    decouper(valeur, |c| c == ',' || c.is_whitespace())
        .into_iter()
        .map(|d| d.trim_matches('"').trim().to_owned())
        .filter(|d| !d.is_empty())
        .collect()
}

fn decouper(valeur: &str, separateur: impl Fn(char) -> bool) -> Vec<String> {
    let mut guillemets = false;
    valeur
        .split(|c: char| {
            if c == '"' {
                guillemets = !guillemets;
            }
            !guillemets && separateur(c)
        })
        .map(|c| c.trim().to_owned())
        .filter(|c| !c.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn decoupage() {
        assert_eq!(
            commandes_winlogon(r"C:\Windows\system32\userinit.exe,"),
            [r"C:\Windows\system32\userinit.exe"]
        );
        assert_eq!(
            commandes_winlogon(r#"explorer.exe, "C:\a, b\x.exe" -s"#),
            ["explorer.exe", r#""C:\a, b\x.exe" -s"#]
        );
        assert_eq!(
            dll_appinit(r#" a.dll,C:\X\b.dll "C:\a b\c.dll" "#),
            ["a.dll", r"C:\X\b.dll", r"C:\a b\c.dll"]
        );
        assert!(dll_appinit("  ").is_empty() && commandes_winlogon(",").is_empty());
    }

    proptest! {
        #[test]
        fn decoupage_sans_panique(v in ".{0,80}") {
            prop_assert!(commandes_winlogon(&v).iter().all(|c| !c.is_empty()));
            prop_assert!(dll_appinit(&v).iter().all(|c| !c.is_empty()));
        }
    }
}
