//! Module Extensions de Diwall (VIG-10, VIG-11, VIG-12).
//!
//! Rôle : détecter les navigateurs (Chrome, Edge, Brave, Firefox) et tous
//! leurs profils, puis inventorier les extensions de chaque profil (Chromium
//! et Firefox), et rendre le tout sous forme d'éléments normalisés
//! ([`ModuleExtensions`]).
//!
//! Invariants :
//! - **lecture seule** : aucun fichier n'est ouvert en écriture (tout passe
//!   par [`fichiers`]), en particulier jamais `Preferences` ni
//!   `Secure Preferences` ; le registre n'est accédé qu'à travers
//!   `noyau::Registre`, qui n'expose que de la lecture ;
//! - **aucun réseau** ;
//! - un fichier illisible ou un format inattendu donne un avertissement,
//!   jamais une panique ni un arrêt du module ;
//! - les dossiers connus et le registre sont injectés : les tests tournent
//!   sur des fixtures, sans jamais lire les vrais profils.
//!
//! Les réglages de chaque profil (page d'accueil, moteur, démarrage,
//! notifications ; cahier, lot 2.3) sont lus dans les mêmes fichiers et
//! rendus par un élément `ReglagesNavigateur` sous le profil
//! ([`reglages_profil`]).
//!
//! Le verdict (VIG-13, [`verdict`]) ne regarde que la source et les
//! permissions : la base de réputation (VIG-60) n'existe pas encore.
//!
//! Ce que cette crate ne fait PAS (encore) : actions (VIG-14, VIG-15). Elle n'ouvre jamais les archives XPI de Firefox.

pub mod chromium;
pub mod fichiers;
pub mod firefox;
pub mod module;
pub mod navigateurs;
pub mod reglages_profil;
pub mod retrait;
pub mod source;
pub mod verdict;

pub use module::{ID_MODULE, ModuleExtensions, SourceReputation};
pub use navigateurs::Famille;
