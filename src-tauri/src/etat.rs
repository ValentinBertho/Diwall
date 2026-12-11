//! État géré par Tauri : analyse en cours, dernier résultat et historique.
//!
//! Le dernier résultat est gardé en mémoire pour qu'un écran recréé le
//! retrouve (`etat()`) ; l'historique sur disque (VIG-50) sert à comparer
//! deux analyses, y compris d'un lancement de l'exe à l'autre.

use std::sync::Mutex;

use historique::Historique;
use noyau::Annulation;

use crate::suivi::ResultatAnalyse;
use crate::travail::Travail;

pub struct Etat {
    /// `Some` pendant une analyse : permet de l'annuler et d'en refuser une
    /// seconde.
    pub analyse_en_cours: Mutex<Option<Annulation>>,
    pub dernier_resultat: Mutex<Option<ResultatAnalyse>>,
    /// `None` si le dossier de données est introuvable : l'analyse reste
    /// possible, sans historique.
    pub historique: Option<Historique>,
    /// Préférences et retraits demandés ; `None` sans dossier de données.
    pub travail: Option<Travail>,
}

impl Etat {
    pub fn new(historique: Option<Historique>, travail: Option<Travail>) -> Self {
        Self {
            analyse_en_cours: Mutex::new(None),
            dernier_resultat: Mutex::new(None),
            historique,
            travail,
        }
    }
}
