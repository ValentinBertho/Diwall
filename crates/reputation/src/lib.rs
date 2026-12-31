//! Base de réputation de Diwall (VIG-60) : ce que l'outil sait des
//! extensions signalées, des outils d'accès à distance et du cycle de vie
//! de Windows, dans un fichier JSON **signé** (Ed25519).
//!
//! Rôle :
//! - définir le format de la base ([`modele`]) et de son enveloppe signée
//!   ([`enveloppe`]) ;
//! - vérifier une base avec les clés publiques de confiance embarquées ;
//! - choisir la base à utiliser ([`charger`]) : la copie embarquée dans
//!   l'exe, ou une copie locale plus récente déposée sous
//!   `%LOCALAPPDATA%\Diwall\reputation\` (par la mise à jour en ligne,
//!   VIG-61, ADR 0003, crate `telechargement`) ;
//! - offrir une API de consultation ([`Base`]).
//!
//! Invariants :
//! - une base n'est utilisée que si sa signature est valide pour une clé de
//!   confiance, son format est connu et son contenu est cohérent ;
//! - une base locale absente, illisible, mal signée, d'un format plus récent
//!   ou plus ancienne que la copie embarquée n'est jamais utilisée : on
//!   garde la copie embarquée, avec un avertissement si la copie locale
//!   existait mais était inutilisable ; jamais de panique ;
//! - parmi les bases valides, la plus grande `revision` l'emporte (les
//!   révisions ne reculent jamais).
//!
//! Ce que la crate ne fait PAS :
//! - aucun accès réseau : le téléchargement est le rôle de la crate
//!   `telechargement`, qui réutilise [`ouvrir`] pour vérifier ce qu'elle reçoit ;
//! - aucune écriture : elle ne lit que la copie locale, si elle existe ;
//! - aucune signature : seule la vérification est compilée dans l'exe ; la
//!   signature est le rôle de l'outil interne `publier-base` (VIG-62), qui
//!   n'est pas livré avec l'application ;
//! - aucun verdict : les modules d'analyse décident à partir de ce qu'elle
//!   leur répond.

pub mod chargement;
pub mod enveloppe;
pub mod hex;
pub mod modele;

pub use chargement::{BaseChargee, Origine, charger, charger_avec, codes, copie_embarquee};
pub use enveloppe::{
    CLES_DE_CONFIANCE, ErreurBase, MESSAGE_PREFIXE, VERSION_ENVELOPPE, identifiant_cle,
    message_signe, ouvrir,
};
pub use modele::{
    Base, EntreeExtension, FamilleNavigateur, Niveau, OutilDistance, Raison, VERSION_FORMAT,
    Version,
};

/// Nom du sous-dossier de la copie locale, sous le dossier de données.
pub const DOSSIER_LOCAL: &str = "reputation";
/// Nom du fichier de la base (copie embarquée et copie locale).
pub const NOM_FICHIER: &str = "base.json";
