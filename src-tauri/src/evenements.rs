//! Événements typés poussés vers le front.

use noyau::Statut;
use serde::{Deserialize, Serialize};

/// Avancement de l'analyse, module par module.
#[derive(Debug, Clone, Serialize, Deserialize, specta::Type, tauri_specta::Event)]
#[serde(rename_all = "camelCase")]
pub struct ProgressionAnalyse {
    pub module: String,
    /// `None` au début du module, `Some` à sa fin.
    pub statut: Option<Statut>,
}
