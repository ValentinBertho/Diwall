//! Dossiers connus de l'utilisateur, lus depuis les variables d'environnement.
//!
//! `getenv` est injecté pour tester tous les cas partout.

use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::Arc;

use noyau::{Environnement, Registre};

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
        registre,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::RegistreMemoire;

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
        let e = env(&[("LOCALAPPDATA", "/u/local"), ("USERPROFILE", "/u")]);
        assert_eq!(e.local_app_data, Some(PathBuf::from("/u/local")));
        assert_eq!(e.profil_utilisateur, Some(PathBuf::from("/u")));
    }

    #[test]
    fn racine_de_developpement() {
        let e = env(&[
            (VARIABLE_RACINE_DEV, "/fixtures"),
            ("LOCALAPPDATA", "/u/local"),
        ]);
        if cfg!(debug_assertions) {
            assert_eq!(
                e.local_app_data,
                Some(PathBuf::from("/fixtures/LocalAppData"))
            );
        } else {
            assert_eq!(e.local_app_data, Some(PathBuf::from("/u/local")));
        }
    }
}
