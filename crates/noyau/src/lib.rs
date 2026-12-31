//! Cœur des analyses de Diwall (VIG-3).
//!
//! Rôle : définir la forme normalisée d'un élément analysé ([`Element`]),
//! l'interface commune des modules ([`Module`]), l'environnement injecté
//! ([`Environnement`]) et l'orchestrateur ([`analyser`]) qui exécute les
//! modules en isolant leurs échecs.
//!
//! Ce que cette crate ne fait PAS : aucune E/S système (ni fichier, ni
//! registre, ni réseau). Elle ne dépend ni de Tauri ni de Windows, et se teste
//! partout avec `cargo test`.

mod date;
pub mod element;
pub mod environnement;
pub mod module;
pub mod orchestrateur;
pub mod signature;

pub use date::{date_iso, date_iso_chromium, date_plausible};
pub use element::{CleElement, Element, Genre, Motif, Valeur, Verdict};
pub use environnement::{
    Annulation, DossiersSysteme, Environnement, ErreurRegistre, EtatAntivirus, InfosPoste,
    Registre, RegistreMemoire, Ruche, SousClesIllisibles,
};
pub use module::{Avertissement, Contexte, ErreurModule, Module, SortieModule, codes};
pub use orchestrateur::{Progression, Rapport, ResultatModule, Statut, VERSION_FORMAT, analyser};
pub use signature::{
    EtatSignature, InfoFichier, Verificateur, VerificateurCache, VerificateurMemoire,
};
