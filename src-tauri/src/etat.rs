//! État géré par Tauri : analyse en cours, dernier résultat, historique et
//! approbations.
//!
//! Le dernier résultat est gardé en mémoire pour qu'un écran recréé le
//! retrouve (`etat()`) ; l'historique sur disque (VIG-50) sert à comparer
//! deux analyses, y compris d'un lancement de l'exe à l'autre.

use std::sync::Mutex;

use historique::Historique;
use historique::approbations::Approbations;
use noyau::Annulation;

use crate::suivi::ResultatAnalyse;

pub struct Etat {
    /// `Some` pendant une analyse : permet de l'annuler et d'en refuser une
    /// seconde.
    pub analyse_en_cours: Mutex<Option<Annulation>>,
    pub dernier_resultat: Mutex<Option<ResultatAnalyse>>,
    /// `None` si le dossier de données est introuvable : l'analyse reste
    /// possible, sans historique.
    pub historique: Option<Historique>,
    /// Éléments reconnus par l'utilisateur (VIG-53) ; `None` comme
    /// l'historique si le dossier de données est introuvable.
    pub approbations: Option<Approbations>,
}

impl Etat {
    pub fn new(historique: Option<Historique>, approbations: Option<Approbations>) -> Self {
        Self {
            analyse_en_cours: Mutex::new(None),
            dernier_resultat: Mutex::new(None),
            historique,
            approbations,
        }
    }
}
