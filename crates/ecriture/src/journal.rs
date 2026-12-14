//! Journal des actions et sauvegardes (`%LOCALAPPDATA%\Diwall\sauvegardes\`).
//!
//! Une action = un fichier `action-<id>.json` qui contient le plan
//! **complet**, donc l'état exact de chaque valeur avant modification : c'est
//! la sauvegarde. Il est écrit (atomiquement, crate `store`) **avant** toute
//! écriture dans le registre, avec l'état `Preparee`, puis passe à
//! `Appliquee` ou `Annulee`. Un fichier illisible n'est jamais réécrit : il
//! est ignoré à la lecture, avec un avertissement au journal.

use serde::{Deserialize, Serialize};
use store::{CheminRelatif, Store};

use crate::ErreurEcriture;
use crate::plan::Plan;

/// Dossier, relatif à la racine des données.
pub const DOSSIER: &str = "sauvegardes";
pub const VERSION_FORMAT: u32 = 1;
const TAILLE_MAX: u64 = 256 * 1024;
/// Au-delà, les plus anciennes actions annulées ne sont plus listées.
const ACTIONS_MAX: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum EtatAction {
    /// Sauvegarde écrite, écriture du registre pas (encore) confirmée :
    /// interruption ou échec dont le retour arrière n'a pas abouti.
    Preparee,
    Appliquee,
    Annulee,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Action {
    pub version_format: u32,
    pub id: String,
    pub date_unix_ms: f64,
    pub etat: EtatAction,
    /// Date de l'annulation, le cas échéant.
    pub annulee_unix_ms: Option<f64>,
    pub plan: Plan,
}

/// Identifiant : horodatage en ms sur 13 chiffres, tiret, 4 chiffres hexa.
pub fn id_valide(id: &str) -> bool {
    let Some((ms, n)) = id.split_once('-') else {
        return false;
    };
    ms.len() == 13
        && ms.bytes().all(|b| b.is_ascii_digit())
        && n.len() == 4
        && n.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[derive(Debug, Clone)]
pub struct Journal {
    store: Store,
}

impl Journal {
    /// `racine` : dossier de données de Diwall.
    pub fn new(racine: impl Into<std::path::PathBuf>) -> Self {
        Self {
            store: Store::new(racine),
        }
    }

    fn chemin(id: &str) -> Result<CheminRelatif, ErreurEcriture> {
        if !id_valide(id) {
            return Err(ErreurEcriture::ActionInconnue);
        }
        CheminRelatif::new(DOSSIER)
            .and_then(|d| d.joindre(&format!("action-{id}.json")))
            .map_err(|e| ErreurEcriture::Sauvegarde(e.to_string()))
    }

    /// Crée la sauvegarde d'un plan, à l'état `Preparee`.
    pub fn preparer(&self, plan: Plan, maintenant_ms: u64) -> Result<Action, ErreurEcriture> {
        let base = format!("{maintenant_ms:013}");
        let id = (0u16..=u16::MAX)
            .map(|n| format!("{base}-{n:04x}"))
            .find(|id| Self::chemin(id).is_ok_and(|c| !self.store.existe(&c)))
            .ok_or_else(|| ErreurEcriture::Sauvegarde("identifiant".into()))?;
        let action = Action {
            version_format: VERSION_FORMAT,
            id,
            date_unix_ms: maintenant_ms as f64,
            etat: EtatAction::Preparee,
            annulee_unix_ms: None,
            plan,
        };
        self.enregistrer(&action)?;
        Ok(action)
    }

    pub fn enregistrer(&self, action: &Action) -> Result<(), ErreurEcriture> {
        let octets = serde_json::to_vec_pretty(action)
            .map_err(|e| ErreurEcriture::Sauvegarde(e.to_string()))?;
        self.store
            .ecrire(&Self::chemin(&action.id)?, &octets)
            .map_err(|e| ErreurEcriture::Sauvegarde(e.to_string()))
    }

    /// Supprime la sauvegarde d'une action qui n'a rien modifié (écart,
    /// refus de l'élévation).
    pub fn oublier(&self, id: &str) -> Result<(), ErreurEcriture> {
        self.store
            .supprimer(&Self::chemin(id)?)
            .map_err(|e| ErreurEcriture::Sauvegarde(e.to_string()))
    }

    pub fn lire(&self, id: &str) -> Result<Action, ErreurEcriture> {
        let octets = self
            .store
            .lire(&Self::chemin(id)?, TAILLE_MAX)
            .map_err(|e| ErreurEcriture::Sauvegarde(e.to_string()))?
            .ok_or(ErreurEcriture::ActionInconnue)?;
        let action: Action = serde_json::from_slice(&octets)
            .map_err(|_| ErreurEcriture::Sauvegarde("sauvegarde illisible".into()))?;
        if action.version_format > VERSION_FORMAT || action.id != id {
            return Err(ErreurEcriture::Sauvegarde("format inattendu".into()));
        }
        Ok(action)
    }

    /// Actions connues, de la plus récente à la plus ancienne. Les fichiers
    /// illisibles sont ignorés (jamais réécrits ni supprimés).
    pub fn lister(&self) -> Vec<Action> {
        let Ok(dossier) = CheminRelatif::new(DOSSIER) else {
            return Vec::new();
        };
        let noms = match self.store.lister(&dossier) {
            Ok(n) => n,
            Err(e) => {
                tracing::warn!(erreur = %e, "dossier des sauvegardes illisible");
                return Vec::new();
            }
        };
        let mut actions: Vec<Action> = noms
            .iter()
            .filter_map(|n| n.strip_prefix("action-")?.strip_suffix(".json"))
            .filter_map(|id| match self.lire(id) {
                Ok(a) => Some(a),
                Err(e) => {
                    tracing::warn!(erreur = %e, "sauvegarde ignorée");
                    None
                }
            })
            .collect();
        actions.sort_by(|a, b| b.id.cmp(&a.id));
        actions.truncate(ACTIONS_MAX);
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::{CleAutorisee, Portee};
    use crate::plan;

    fn plan_test() -> Plan {
        plan::desactiver_demarrage(
            "demarrage:run/hkcu/outil",
            "Outil",
            Portee::Utilisateur,
            CleAutorisee::DemarrageRun,
            "Outil",
            None,
            1,
        )
        .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn ids() {
        assert!(id_valide("1700000000000-00af"));
        for id in [
            "",
            "1700000000000",
            "170000000000-0000",
            "1700000000000-00AF",
            "../x-0000",
        ] {
            assert!(!id_valide(id), "{id}");
        }
    }

    #[test]
    fn sauvegarde_aller_retour_et_liste() {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let j = Journal::new(temp.path());
        assert!(j.lister().is_empty());
        let a = j
            .preparer(plan_test(), 1_700_000_000_000)
            .unwrap_or_else(|e| panic!("{e}"));
        let b = j
            .preparer(plan_test(), 1_700_000_000_000)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_ne!(a.id, b.id);
        let mut a2 = j.lire(&a.id).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(a2, a);
        a2.etat = EtatAction::Appliquee;
        j.enregistrer(&a2).unwrap_or_else(|e| panic!("{e}"));
        let liste = j.lister();
        assert_eq!(liste.len(), 2);
        assert_eq!(liste[0].id, b.id);
        assert_eq!(liste[1].etat, EtatAction::Appliquee);
        j.oublier(&b.id).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(j.lister().len(), 1);
    }

    #[test]
    fn fichier_illisible_ignore_jamais_reecrit() {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let dossier = temp.path().join(DOSSIER);
        std::fs::create_dir_all(&dossier).unwrap_or_else(|e| panic!("{e}"));
        let f = dossier.join("action-1700000000000-0000.json");
        std::fs::write(&f, b"{pas du json").unwrap_or_else(|e| panic!("{e}"));
        let j = Journal::new(temp.path());
        assert!(j.lister().is_empty());
        assert_eq!(
            std::fs::read(&f).unwrap_or_default(),
            b"{pas du json".to_vec()
        );
        assert_eq!(j.lire("../../x"), Err(ErreurEcriture::ActionInconnue));
    }
}
