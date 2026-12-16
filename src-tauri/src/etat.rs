//! État géré par Tauri : analyse en cours, dernier résultat, historique,
//! approbations et mise à jour de la base en cours.
//!
//! Le dernier résultat est gardé en mémoire pour qu'un écran recréé le
//! retrouve (`etat()`) ; l'historique sur disque (VIG-50) sert à comparer
//! deux analyses, y compris d'un lancement de l'exe à l'autre.

use std::path::PathBuf;
use std::sync::atomic::AtomicU32;
use std::sync::{Arc, Mutex};

use ecriture::RegistreEcriture;
use ecriture::journal::Journal;

use historique::Historique;
use historique::approbations::Approbations;
use noyau::Annulation;

use crate::actions::PlanEnAttente;
use crate::rappel::{AvisRappel, RappelVue};
use crate::suivi::ResultatAnalyse;
use crate::travail::Travail;

/// Identité du poste, résolue au lancement.
#[derive(Debug, Clone, Default)]
pub struct Poste {
    /// 16 caractères hexa (schéma du rapport §4.2).
    pub id: String,
    /// `Some(data\)` en mode portable (3.1).
    pub portable: Option<PathBuf>,
    /// `%LOCALAPPDATA%\Diwall`, où vit l'identifiant de secours.
    pub dossier_local: Option<PathBuf>,
}

pub struct Etat {
    pub poste: Poste,
    /// Dernier dépôt dans le dossier du parc (3.3), cette session.
    pub dernier_depot: Mutex<Option<crate::parc::DepotVue>>,
    /// Fichier déposé sur la fenêtre (glisser-déposer, 3.2), en attente
    /// d'ouverture : le chemin ne passe jamais par le front.
    pub fichier_depose: Mutex<Option<PathBuf>>,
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
    /// Actions faites sur le système et leurs sauvegardes (VIG-23, VIG-15),
    /// sous `sauvegardes\` ; `None` sans dossier de données : aucune
    /// écriture n'est alors proposée (pas d'écriture sans sauvegarde).
    pub journal: Option<Journal>,
    /// Registre réel (Windows) ou vide (ailleurs) ; injecté pour les tests.
    pub registre_ecriture: Arc<dyn RegistreEcriture>,
    /// Plan montré à l'utilisateur, en attente de sa confirmation. Un seul
    /// à la fois : une nouvelle revue remplace la précédente.
    pub plan_en_attente: Mutex<Option<PlanEnAttente>>,
    /// Rapport préparé (déjà masqué) en attente d'enregistrement : ce qui
    /// est écrit est exactement ce qui a servi à rendre l'aperçu.
    pub rapport_prepare: Mutex<Option<(u32, rapport_export::RapportExport)>>,
    /// Import d'éléments reconnus en attente de confirmation (cahier 1.3).
    pub import_prepare: Mutex<Option<(u32, Vec<historique::approbations::Approbation>)>>,
    pub prochain_jeton: AtomicU32,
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
            poste: Poste::default(),
            dernier_depot: Mutex::new(None),
            fichier_depose: Mutex::new(None),
            planificateur: rappel.planificateur,
            rappel_disponible: rappel.disponible,
            lance_par_rappel: rappel.lance_par_rappel,
            avis_rappel: Mutex::new(None),
            journal: dossier_donnees.clone().map(Journal::new),
            registre_ecriture: ecriture::registre_ecriture_systeme(),
            plan_en_attente: Mutex::new(None),
            rapport_prepare: Mutex::new(None),
            import_prepare: Mutex::new(None),
            prochain_jeton: AtomicU32::new(1),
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

impl Etat {
    pub fn rappel_vue(&self) -> RappelVue {
        let r = self
            .travail
            .as_ref()
            .map(|t| t.rappel())
            .unwrap_or_default();
        RappelVue {
            actif: r.actif,
            frequence: r.frequence,
            disponible: self.rappel_disponible,
            portable: self.poste.portable.is_some(),
            lance_par_rappel: self.lance_par_rappel,
            avis: self.avis_rappel.lock().ok().and_then(|a| *a),
        }
    }
}
