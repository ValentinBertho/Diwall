//! Accès au Planificateur de tâches derrière un trait, pour que la logique
//! (activer, désactiver, réparer) se teste sans jamais créer de vraie tâche.

use std::sync::Mutex;

use crate::tache::DefinitionTache;

#[derive(Debug, thiserror::Error, Clone, PartialEq, Eq)]
pub enum ErreurRappel {
    /// Chemin de l'exe inutilisable par une tâche (relatif, guillemet…).
    #[error("emplacement de l'exe inutilisable pour une tâche planifiée")]
    ExecutableInvalide,
    /// Le Planificateur a refusé ou n'a pas répondu (code de sortie, sans
    /// la sortie elle-même qui peut contenir des chemins).
    #[error("le Planificateur de tâches a échoué ({0})")]
    Planificateur(String),
    /// Hors Windows.
    #[error("rappel indisponible sur ce système")]
    Indisponible,
}

/// Opérations sur **notre** tâche, et elle seule (nom fixe
/// [`crate::NOM_TACHE`]) : aucune méthode ne prend de nom de tâche.
pub trait Planificateur: Send + Sync {
    /// La tâche existe-t-elle ?
    fn existe(&self) -> Result<bool, ErreurRappel>;
    /// Crée la tâche, ou la remplace si elle existe déjà.
    fn creer(&self, definition: &DefinitionTache) -> Result<(), ErreurRappel>;
    /// Supprime la tâche ; sans effet si elle n'existe pas.
    fn supprimer(&self) -> Result<(), ErreurRappel>;
}

/// Faux planificateur en mémoire (tests, maquette).
#[derive(Debug, Default)]
pub struct PlanificateurMemoire {
    pub tache: Mutex<Option<DefinitionTache>>,
    /// Si vrai, toute opération échoue (panne simulée).
    pub en_panne: bool,
}

impl PlanificateurMemoire {
    pub fn actuelle(&self) -> Option<DefinitionTache> {
        self.tache.lock().ok().and_then(|t| t.clone())
    }

    fn verifier(&self) -> Result<(), ErreurRappel> {
        if self.en_panne {
            Err(ErreurRappel::Planificateur("panne simulée".into()))
        } else {
            Ok(())
        }
    }
}

impl Planificateur for PlanificateurMemoire {
    fn existe(&self) -> Result<bool, ErreurRappel> {
        self.verifier()?;
        Ok(self.actuelle().is_some())
    }

    fn creer(&self, definition: &DefinitionTache) -> Result<(), ErreurRappel> {
        self.verifier()?;
        if let Ok(mut t) = self.tache.lock() {
            *t = Some(definition.clone());
        }
        Ok(())
    }

    fn supprimer(&self) -> Result<(), ErreurRappel> {
        self.verifier()?;
        if let Ok(mut t) = self.tache.lock() {
            *t = None;
        }
        Ok(())
    }
}

/// Planificateur des systèmes sans Planificateur de tâches.
#[derive(Debug, Default)]
pub struct PlanificateurIndisponible;

impl Planificateur for PlanificateurIndisponible {
    fn existe(&self) -> Result<bool, ErreurRappel> {
        Err(ErreurRappel::Indisponible)
    }
    fn creer(&self, _: &DefinitionTache) -> Result<(), ErreurRappel> {
        Err(ErreurRappel::Indisponible)
    }
    fn supprimer(&self) -> Result<(), ErreurRappel> {
        Err(ErreurRappel::Indisponible)
    }
}
