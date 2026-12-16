//! Où ranger les données (cahier 3.1) : `%LOCALAPPDATA%\Diwall` en
//! temps normal ; `data\postes\<id>\` à côté de l'exe en mode portable.
//!
//! Le mode portable s'active par la présence d'un fichier `diwall.portable`
//! à côté de l'exe (créé par l'aidant sur sa clé). Chaque PC a son
//! sous-dossier, nommé par l'identifiant de poste (16 caractères hexa
//! dérivés de `MachineGuid`, jamais du nom du PC) : la clé reconnaît le PC
//! et compare avec ses analyses précédentes. Écart assumé à `CLAUDE.md` §4
//! (noté dans le cahier).
//!
//! Logique sans Tauri : l'existence du marqueur et l'identifiant sont
//! injectés, pour tester tous les cas.

use std::path::{Path, PathBuf};

/// Fichier qui active le mode portable, à côté de l'exe.
pub const MARQUEUR_PORTABLE: &str = "diwall.portable";
/// Dossier des données portables, à côté de l'exe.
pub const DOSSIER_PORTABLE: &str = "data";

/// Dossiers retenus pour ce lancement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emplacement {
    /// Historique, préférences, approbations, journal… de **ce** PC.
    pub donnees: PathBuf,
    /// Données de WebView2 (préférences visuelles) : partagées par tous
    /// les PC en mode portable.
    pub webview: PathBuf,
    /// `Some(data\)` en mode portable.
    pub portable: Option<PathBuf>,
}

/// `exe` : chemin de l'exe courant ; `local` : `%LOCALAPPDATA%\Diwall` ;
/// `marqueur_present` : test d'existence (injecté) ; `poste_id` :
/// identifiant du poste, calculé seulement en mode portable.
pub fn resoudre(
    exe: Option<&Path>,
    local: Option<PathBuf>,
    marqueur_present: impl Fn(&Path) -> bool,
    poste_id: impl FnOnce() -> String,
) -> Option<Emplacement> {
    if let Some(dossier_exe) = exe.and_then(Path::parent)
        && marqueur_present(&dossier_exe.join(MARQUEUR_PORTABLE))
    {
        let racine = dossier_exe.join(DOSSIER_PORTABLE);
        let id = poste_id();
        // Identifiant toujours contrôlé : il devient un nom de dossier.
        if rapport_export::poste::valide(&id) {
            return Some(Emplacement {
                donnees: racine.join("postes").join(id),
                webview: racine.join("webview"),
                portable: Some(racine),
            });
        }
        tracing::warn!("mode portable : identifiant de poste invalide, données locales");
    }
    local.map(|d| Emplacement {
        webview: d.join("webview"),
        donnees: d,
        portable: None,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    const ID: &str = "7f3a9c1e5b2d4a60";

    fn local() -> Option<PathBuf> {
        Some(PathBuf::from("/local/Diwall"))
    }

    #[test]
    fn sans_marqueur_donnees_locales() {
        let e = resoudre(
            Some(Path::new("/cle/Diwall.exe")),
            local(),
            |_| false,
            || panic!("identifiant inutile hors mode portable"),
        )
        .unwrap();
        assert_eq!(e.donnees, PathBuf::from("/local/Diwall"));
        assert_eq!(e.webview, PathBuf::from("/local/Diwall/webview"));
        assert_eq!(e.portable, None);
    }

    #[test]
    fn marqueur_un_dossier_par_poste() {
        let e = resoudre(
            Some(Path::new("/cle/Diwall.exe")),
            local(),
            |p| p == Path::new("/cle/diwall.portable"),
            || ID.to_owned(),
        )
        .unwrap();
        assert_eq!(e.donnees, PathBuf::from(format!("/cle/data/postes/{ID}")));
        assert_eq!(e.webview, PathBuf::from("/cle/data/webview"));
        assert_eq!(e.portable, Some(PathBuf::from("/cle/data")));
    }

    #[test]
    fn identifiant_invalide_repli_local() {
        let e = resoudre(
            Some(Path::new("/cle/Diwall.exe")),
            local(),
            |_| true,
            || "../../x".to_owned(),
        )
        .unwrap();
        assert_eq!(e.portable, None);
        assert_eq!(e.donnees, PathBuf::from("/local/Diwall"));
    }

    #[test]
    fn rien_de_connu() {
        assert_eq!(resoudre(None, None, |_| true, || ID.to_owned()), None);
    }
}
