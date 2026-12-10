//! État géré par Tauri : analyse en cours et dernier rapport.
//!
//! Le dernier rapport est gardé en mémoire pour qu'un écran recréé retrouve
//! le résultat (`etat()`), sans rien écrire sur disque dans ce jalon.

use std::sync::Mutex;

use noyau::{Annulation, Rapport};

#[derive(Default)]
pub struct Etat {
    /// `Some` pendant une analyse : permet de l'annuler et d'en refuser une
    /// seconde.
    pub analyse_en_cours: Mutex<Option<Annulation>>,
    pub dernier_rapport: Mutex<Option<Rapport>>,
}
