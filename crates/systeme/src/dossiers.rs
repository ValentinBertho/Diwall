//! Dossiers connus de l'utilisateur, lus depuis les variables d'environnement.
//!
//! `getenv` est injecté pour tester tous les cas partout.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use noyau::{DossiersSysteme, Environnement, InfosPoste, Registre};

/// Variable de développement : fait pointer tous les dossiers connus vers une
/// racine de fixtures (`<racine>/LocalAppData`, `<racine>/AppData`). Lue
/// seulement dans les builds de debug, jamais dans l'exe livré.
pub const VARIABLE_RACINE_DEV: &str = "DIWALL_RACINE_DEV";

fn chemin_absolu(v: Option<OsString>) -> Option<PathBuf> {
    v.filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}

pub fn environnement_depuis(
    getenv: impl Fn(&str) -> Option<OsString>,
    registre: Arc<dyn Registre>,
) -> Environnement {
    if cfg!(debug_assertions)
        && let Some(racine) = chemin_absolu(getenv(VARIABLE_RACINE_DEV))
    {
        return Environnement::sous_racine(&racine, registre);
    }
    Environnement {
        local_app_data: chemin_absolu(getenv("LOCALAPPDATA")),
        app_data: chemin_absolu(getenv("APPDATA")),
        profil_utilisateur: chemin_absolu(getenv("USERPROFILE")),
        systeme: DossiersSysteme {
            windows: chemin_absolu(getenv("SystemRoot"))
                .or_else(|| chemin_absolu(getenv("windir"))),
            program_data: chemin_absolu(getenv("ProgramData")),
            program_files: chemin_absolu(getenv("ProgramW6432"))
                .or_else(|| chemin_absolu(getenv("ProgramFiles"))),
            program_files_x86: chemin_absolu(getenv("ProgramFiles(x86)")),
            temp: chemin_absolu(getenv("TEMP")).or_else(|| chemin_absolu(getenv("TMP"))),
        },
        registre,
        poste: InfosPoste::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::RegistreMemoire;

    /// Racine absolue sur l'OS courant (`/u/local` n'est pas absolu sous Windows).
    fn abs(suffixe: &str) -> String {
        if cfg!(windows) {
            format!("C:{}", suffixe.replace('/', "\\"))
        } else {
            suffixe.to_owned()
        }
    }

    fn env(vars: &[(&str, &str)]) -> Environnement {
        let vars: Vec<(String, String)> = vars
            .iter()
            .map(|(a, b)| ((*a).to_owned(), (*b).to_owned()))
            .collect();
        environnement_depuis(
            |n| {
                vars.iter()
                    .find(|(k, _)| k == n)
                    .map(|(_, v)| OsString::from(v))
            },
            Arc::new(RegistreMemoire::new()),
        )
    }

    #[test]
    fn variables_absentes_vides_ou_relatives_ignorees() {
        let e = env(&[("LOCALAPPDATA", ""), ("APPDATA", "relatif\\x")]);
        assert!(e.local_app_data.is_none());
        assert!(e.app_data.is_none());
        assert!(e.profil_utilisateur.is_none());
    }

    #[test]
    fn variables_presentes() {
        let (local, profil) = (abs("/u/local"), abs("/u"));
        let e = env(&[("LOCALAPPDATA", &local), ("USERPROFILE", &profil)]);
        assert_eq!(e.local_app_data, Some(PathBuf::from(&local)));
        assert_eq!(e.profil_utilisateur, Some(PathBuf::from(&profil)));
    }

    #[test]
    fn dossiers_de_la_machine() {
        let (win, pf64, pf, tmp) = (abs("/w"), abs("/pf64"), abs("/pf"), abs("/t"));
        let e = env(&[
            ("windir", &win),
            ("ProgramW6432", &pf64),
            ("ProgramFiles", &pf),
            ("TMP", &tmp),
        ]);
        assert_eq!(e.systeme.windows, Some(PathBuf::from(&win)));
        // Processus 32 bits : ProgramFiles pointe vers (x86), ProgramW6432 non.
        assert_eq!(e.systeme.program_files, Some(PathBuf::from(&pf64)));
        assert_eq!(e.systeme.temp, Some(PathBuf::from(&tmp)));
        assert!(e.systeme.program_data.is_none());
    }

    #[test]
    fn racine_de_developpement() {
        let (racine, local) = (abs("/fixtures"), abs("/u/local"));
        let e = env(&[(VARIABLE_RACINE_DEV, &racine), ("LOCALAPPDATA", &local)]);
        if cfg!(debug_assertions) {
            assert_eq!(
                e.local_app_data,
                Some(PathBuf::from(&racine).join("LocalAppData"))
            );
        } else {
            assert_eq!(e.local_app_data, Some(PathBuf::from(&local)));
        }
    }
}
