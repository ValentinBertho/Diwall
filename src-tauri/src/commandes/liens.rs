//! Liens externes (VIG-31) : le front ne passe jamais une URL, seulement un
//! identifiant de la liste blanche ; l'URL est fixée ici et ouverte par le
//! navigateur par défaut via `tauri-plugin-opener`, appelé depuis Rust (le
//! front n'a aucune permission `opener:*`). Seul accès réseau de Diwall, et
//! toujours à l'initiative de l'utilisateur.

use serde::Deserialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::erreur::{CodeErreur, ErreurCommande};

/// Liste blanche : le type lui-même.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum LienExterne {
    /// 17Cyber : diagnostic et échange avec la police ou la gendarmerie.
    Dix7Cyber,
    /// Paramètres de Windows, « Applications installées » (guide du faux
    /// support, sans élément choisi).
    ApplicationsInstallees,
}

impl LienExterne {
    pub fn url(self) -> &'static str {
        match self {
            Self::Dix7Cyber => "https://17cyber.gouv.fr/",
            Self::ApplicationsInstallees => "ms-settings:appsfeatures",
        }
    }
}

#[tauri::command]
#[specta::specta]
pub fn ouvrir_lien(lien: LienExterne, app: AppHandle) -> Result<(), ErreurCommande> {
    app.opener()
        .open_url(lien.url(), None::<&str>)
        .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liste_blanche_en_https() {
        assert!(LienExterne::Dix7Cyber.url().starts_with("https://"));
        // Écran local de Windows : aucun accès réseau.
        assert!(
            LienExterne::ApplicationsInstallees
                .url()
                .starts_with("ms-settings:")
        );
        let lien: Result<LienExterne, _> = serde_json::from_str("\"https://exemple.org\"");
        assert!(lien.is_err());
    }
}
