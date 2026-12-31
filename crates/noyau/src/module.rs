//! Interface commune des modules d'analyse (VIG-3).
//!
//! Un module est une analyse **en lecture seule** d'une partie du poste
//! (extensions, démarrage…). Il reçoit un [`Contexte`] et renvoie une
//! [`SortieModule`] : des éléments normalisés et des avertissements.
//!
//! Règle de robustesse : un fichier illisible ou un format inattendu produit
//! un [`Avertissement`], jamais une erreur. `Err` est réservé au cas où le
//! module ne peut rien dire du tout ; l'orchestrateur rattrape aussi les
//! paniques, mais un module n'est pas censé paniquer.

use serde::{Deserialize, Serialize};

use crate::element::Element;
use crate::environnement::{Annulation, Environnement};

/// Codes d'avertissement communs. Un module peut en définir d'autres : ce
/// sont des chaînes stables que l'interface traduit (`avertissement.<code>`).
pub mod codes {
    /// Motif informatif : le fichier signalé est Diwall lui-même.
    pub const DIWALL: &str = "diwallLuiMeme";
    pub const FICHIER_ILLISIBLE: &str = "fichierIllisible";
    pub const FORMAT_INATTENDU: &str = "formatInattendu";
    pub const REGISTRE_ILLISIBLE: &str = "registreIllisible";
    pub const DOSSIER_ILLISIBLE: &str = "dossierIllisible";
    /// Lecture réservée à l'administrateur : normal avec un compte
    /// ordinaire, contrairement aux codes « illisible ».
    pub const ACCES_REFUSE: &str = "accesRefuse";
}

/// Problème non bloquant rencontré pendant l'analyse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Avertissement {
    pub code: String,
    /// Chemin déjà passé par [`Environnement::chemin_affiche`].
    pub chemin: Option<String>,
    /// Détail technique (pour le journal et le support), sans donnée
    /// personnelle.
    pub detail: String,
}

impl Avertissement {
    pub fn new(code: &str, chemin: Option<String>, detail: impl Into<String>) -> Self {
        Self {
            code: code.to_owned(),
            chemin,
            detail: detail.into(),
        }
    }
}

/// Ce que reçoit un module.
#[derive(Debug, Clone)]
pub struct Contexte {
    pub env: Environnement,
    pub annulation: Annulation,
}

/// Résultat d'un module qui a pu travailler (même partiellement).
#[derive(Debug, Default)]
pub struct SortieModule {
    pub elements: Vec<Element>,
    pub avertissements: Vec<Avertissement>,
}

/// Échec complet d'un module.
#[derive(Debug, thiserror::Error)]
#[error("{code} : {detail}")]
pub struct ErreurModule {
    pub code: String,
    pub detail: String,
}

/// Un module d'analyse.
pub trait Module: Send + Sync {
    /// Identifiant stable (`extensions`, `demarrage`…), aussi utilisé comme clé
    /// de traduction et dans l'historique.
    fn id(&self) -> &'static str;

    /// Analyse en lecture seule. Doit vérifier `ctx.annulation` entre deux
    /// unités de travail.
    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule>;
}
