//! État géré par Tauri : analyse en cours, dernier résultat, historique,
//! approbations et mise à jour de la base en cours.
//!
//! Le dernier résultat est gardé en mémoire pour qu'un écran recréé le
//! retrouve (`etat()`) ; l'historique sur disque (VIG-50) sert à comparer
//! deux analyses, y compris d'un lancement de l'exe à l'autre.

use std::path::PathBuf;
use std::sync::Mutex;

use historique::Historique;
use historique::approbations::Approbations;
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
    /// `%LOCALAPPDATA%\Diwall` : on y cherche la copie locale de la base de
    /// réputation (`reputation\base.json`).
    pub dossier_donnees: Option<PathBuf>,
    /// Préférences et retraits demandés ; `None` sans dossier de données.
    pub travail: Option<Travail>,
    /// Éléments reconnus par l'utilisateur (VIG-53) ; `None` comme
    /// l'historique si le dossier de données est introuvable.
    pub approbations: Option<Approbations>,
    /// `Some` pendant une mise à jour de la base (VIG-61) : permet de
    /// l'annuler et d'en refuser une seconde.
    pub mise_a_jour_base: Mutex<Option<Annulation>>,
}

impl Etat {
    pub fn new(
        historique: Option<Historique>,
        travail: Option<Travail>,
        dossier_donnees: Option<PathBuf>,
        approbations: Option<Approbations>,
    ) -> Self {
        Self {
            dossier_donnees,
            analyse_en_cours: Mutex::new(None),
            dernier_resultat: Mutex::new(None),
            historique,
            travail,
            approbations,
            mise_a_jour_base: Mutex::new(None),
        }
    }
}
