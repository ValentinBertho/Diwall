//! Module Extensions de Diwall (VIG-10, VIG-11).
//!
//! Rôle : détecter les navigateurs (Chrome, Edge, Brave, Firefox) et tous
//! leurs profils, puis inventorier les extensions des profils Chromium, et
//! rendre le tout sous forme d'éléments normalisés ([`ModuleExtensions`]).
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
//! Ce que cette crate ne fait PAS (encore) : extensions Firefox (VIG-12),
//! verdict (VIG-13), actions (VIG-14, VIG-15).

pub mod chromium;
pub mod fichiers;
pub mod firefox;
pub mod module;
pub mod navigateurs;

pub use module::{ID_MODULE, ModuleExtensions};
