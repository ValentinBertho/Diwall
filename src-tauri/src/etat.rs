//! État géré par Tauri : analyse en cours, dernier résultat, historique et
//! approbations.
//!
//! Le dernier résultat est gardé en mémoire pour qu'un écran recréé le
//! retrouve (`etat()`) ; l'historique sur disque (VIG-50) sert à comparer
//! deux analyses, y compris d'un lancement de l'exe à l'autre.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use historique::Historique;
use historique::approbations::Approbations;
use noyau::Annulation;

use crate::rappel::{AvisRappel, RappelVue};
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
    /// Rappel mensuel (VIG-70) : planificateur réel sous Windows, factice
    /// ailleurs ou sans dossier de données.
    pub planificateur: Arc<dyn ::rappel::Planificateur>,
    pub rappel_disponible: bool,
    /// Lancé par la tâche de rappel (`--rappel`).
    pub lance_par_rappel: bool,
    /// Avis de la vérification faite au lancement (getter : il peut
    /// précéder l'écoute du front).
    pub avis_rappel: Mutex<Option<AvisRappel>>,
}

/// Ce qui concerne le rappel, réuni pour `Etat::new`.
pub struct ContexteRappel {
    pub planificateur: Arc<dyn ::rappel::Planificateur>,
    pub disponible: bool,
    pub lance_par_rappel: bool,
}

impl Etat {
    pub fn new(
        historique: Option<Historique>,
        travail: Option<Travail>,
        dossier_donnees: Option<PathBuf>,
        approbations: Option<Approbations>,
        rappel: ContexteRappel,
    ) -> Self {
        Self {
            planificateur: rappel.planificateur,
            rappel_disponible: rappel.disponible,
            lance_par_rappel: rappel.lance_par_rappel,
            avis_rappel: Mutex::new(None),
            dossier_donnees,
            analyse_en_cours: Mutex::new(None),
            dernier_resultat: Mutex::new(None),
            historique,
            travail,
            approbations,
        }
    }
}

impl Etat {
    pub fn rappel_vue(&self) -> RappelVue {
        RappelVue {
            actif: self.travail.as_ref().is_some_and(|t| t.rappel().actif),
            disponible: self.rappel_disponible,
            lance_par_rappel: self.lance_par_rappel,
            avis: self.avis_rappel.lock().ok().and_then(|a| *a),
        }
    }
}
