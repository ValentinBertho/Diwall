//! Erreur renvoyée au front : un code stable (traduit côté interface) et un
//! détail technique sans donnée personnelle.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CodeErreur {
    AnalyseEnCours,
    /// Aucune analyse en mémoire : relancer une analyse.
    AucuneAnalyse,
    /// L'élément n'est pas (ou plus) dans le dernier rapport, ou n'est pas
    /// une extension là où une extension est attendue.
    ElementInconnu,
    /// Exe du navigateur introuvable : l'interface affiche la marche à suivre.
    NavigateurIntrouvable,
    /// Seul un élément « À vérifier » peut être approuvé.
    NonApprouvable,
    /// Fichier enregistré par une version plus récente de Diwall : il n'est
    /// pas réécrit.
    FormatPlusRecent,
    /// Dossier de données introuvable.
    DonneesIndisponibles,
    /// Une mise à jour de la base est déjà en cours.
    MiseAJourEnCours,
    /// Serveur de la base injoignable (hors ligne, pare-feu, DNS).
    Reseau,
    /// Délai dépassé.
    Delai,
    /// Certificat du serveur refusé par Windows.
    Certificat,
    /// Fichier reçu refusé (réponse illisible, signature, format) : rien n'a
    /// été écrit.
    BaseRefusee,
    /// Opération annulée par l'utilisateur.
    Annulee,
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
