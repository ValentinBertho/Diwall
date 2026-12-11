//! Erreur renvoyée au front : un code stable (traduit côté interface) et un
//! détail technique sans donnée personnelle.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CodeErreur {
    AnalyseEnCours,
    /// Aucune analyse en mémoire : relancer une analyse.
    AucuneAnalyse,
    /// L'élément n'est pas (ou plus) une extension du dernier rapport.
    ElementInconnu,
    /// Exe du navigateur introuvable : l'interface affiche la marche à suivre.
    NavigateurIntrouvable,
    Interne,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ErreurCommande {
    pub code: CodeErreur,
    pub detail: String,
}

impl ErreurCommande {
    pub fn new(code: CodeErreur, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}
