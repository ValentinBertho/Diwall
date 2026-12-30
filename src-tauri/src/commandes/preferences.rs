//! Préférences de comportement, persistées dans notre dossier de données.

use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::travail::Preferences;

#[tauri::command]
#[specta::specta]
pub fn definir_preferences(
    preferences: Preferences,
    fenetre: tauri::WebviewWindow,
    etat: State<'_, Etat>,
) -> Result<(), ErreurCommande> {
    let travail = etat.travail.as_ref().ok_or_else(|| {
        ErreurCommande::new(CodeErreur::Interne, "dossier de données introuvable")
    })?;
    travail
        .definir_preferences(&preferences)
        .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e))?;
    fenetre
        .set_zoom(preferences.taille_texte.facteur())
        .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))
}
