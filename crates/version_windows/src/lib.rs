//! Module « Version de Windows » (VIG-40, repli de VIG-41).
//!
//! Rôle : lire l'édition, la version (`DisplayVersion`) et le build du
//! système dans `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion`, puis
//! donner la date de fin de support d'après une table embarquée et l'état
//! correspondant (alertes à J-90, J-30 et à l'échéance).
//!
//! Invariants :
//! - lecture seule (trait [`noyau::Registre`]), aucun appel réseau ;
//! - la date du jour est injectée ([`Horloge`]) : la logique est pure et
//!   testée à date fixe ;
//! - le produit (Windows 10 / 11) est déduit du **build**, jamais de
//!   `ProductName`, qui affiche « Windows 10 » sur Windows 11.
//!
//! Ce que ce module ne fait PAS : il ne détecte pas l'inscription aux mises à
//! jour étendues (ESU) de Windows 10, faute de méthode fiable (voir
//! `docs/etudes/vig-41-esu-windows10.md`) ; il guide l'utilisateur à la place.

pub mod cycle_de_vie;
pub mod date;
pub mod module;
pub mod support;

pub use date::Jour;
pub use module::{Horloge, ID_MODULE, ModuleVersionWindows, attr, code};
