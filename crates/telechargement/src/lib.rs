//! Mise à jour en ligne de la base de réputation (VIG-61, ADR 0003).
//!
//! Rôle : télécharger **une** fois, à la demande de l'utilisateur, le fichier
//! signé publié à [`URL_BASE`], le vérifier avec exactement le même code que
//! la copie locale (`reputation::ouvrir`) et, s'il est plus récent que la
//! base en service, l'écrire de façon atomique sous
//! `<données>\reputation\base.json`, où `reputation::charger` le trouvera à
//! l'analyse suivante.
//!
//! Invariants :
//! - **une seule requête `GET`**, sans cookie, sans paramètre, sans en-tête
//!   conditionnel : `Host`, `User-Agent: Diwall` (sans version), `Accept`,
//!   `Connection: close`. Aucune donnée du PC n'est envoyée ;
//! - HTTPS uniquement pour le vrai téléchargement (`rustls`, certificat
//!   vérifié par le magasin du système) ; le transport en clair n'existe
//!   que pour les tests et refuse toute adresse autre que la boucle locale ;
//! - plafond de taille ([`Reglages::taille_max`]), délai global
//!   ([`Reglages::delai`]), annulation vérifiée entre deux lectures ;
//! - un fichier refusé (signature, format, révision non supérieure) n'est
//!   jamais écrit ; une écriture interrompue laisse la copie précédente
//!   intacte (écriture atomique de la crate `store`) ;
//! - aucune panique sur une réponse arbitraire (testé par proptest).
//!
//! Ce que la crate ne fait PAS :
//! - aucune redirection suivie, aucun proxy, aucun cache HTTP ;
//! - aucune mise à jour de l'exe lui-même ;
//! - aucun déclenchement de son propre chef : c'est `src-tauri` qui
//!   l'appelle, seulement si l'utilisateur l'a demandé (bouton, ou case
//!   « Vérifier à chaque lancement », décochée par défaut).

pub mod http;
pub mod mise_a_jour;
pub mod transport;
pub mod url;

use std::time::Duration;

pub use mise_a_jour::{Issue, mettre_a_jour, mettre_a_jour_avec};
pub use transport::{Transport, TransportClair, TransportTls};
pub use url::Url;

/// Adresse de publication de la base (ADR 0003). Compilée dans l'exe, sans
/// réglage : un domaine propre au projet devra la remplacer avant la v1
/// publique (questions ouvertes).
pub const URL_BASE: &str =
    "https://site-production-33e8e394.up.railway.app/reputation/v1/base.json";

/// Constantes ajustables par les tests (CLAUDE.md §10).
#[derive(Debug, Clone)]
pub struct Reglages {
    /// Taille maximale du corps (même borne que la lecture locale).
    pub taille_max: usize,
    /// Délai global : connexion, échange TLS, envoi et réception.
    pub delai: Duration,
    /// Intervalle de vérification de l'annulation pendant une lecture.
    pub pas: Duration,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            taille_max: reputation::enveloppe::TAILLE_MAX,
            delai: Duration::from_secs(15),
            pas: Duration::from_millis(200),
        }
    }
}

/// Pourquoi une mise à jour n'a pas abouti. Le texte est technique (journal,
/// détail d'erreur) et ne contient aucune donnée personnelle.
#[derive(Debug, thiserror::Error)]
pub enum Erreur {
    #[error("mise à jour annulée")]
    Annulee,
    #[error("délai dépassé")]
    Delai,
    #[error("adresse invalide : {0}")]
    Url(&'static str),
    #[error("connexion impossible : {0}")]
    Reseau(String),
    #[error("échange TLS impossible : {0}")]
    Tls(String),
    #[error("réponse HTTP {0}")]
    Http(u16),
    #[error("réponse illisible : {0}")]
    Reponse(&'static str),
    #[error("fichier trop grand")]
    TropGrand,
    #[error("base refusée : {0}")]
    Base(reputation::ErreurBase),
    #[error("écriture impossible : {0}")]
    Ecriture(String),
}

impl Erreur {
    /// Code stable pour l'interface (`miseAJourBase.erreur.<code>`).
    pub fn code(&self) -> &'static str {
        match self {
            Erreur::Annulee => "annulee",
            Erreur::Delai => "delai",
            Erreur::Url(_) | Erreur::Reseau(_) => "reseau",
            Erreur::Tls(_) => "tls",
            Erreur::Http(_) | Erreur::Reponse(_) | Erreur::TropGrand => "reponse",
            Erreur::Base(_) => "base",
            Erreur::Ecriture(_) => "ecriture",
        }
    }
}
