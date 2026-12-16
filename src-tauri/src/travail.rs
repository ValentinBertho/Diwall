//! Petites données de l'utilisateur dans notre dossier (`%LOCALAPPDATA%\Diwall`) :
//! préférences, retraits d'extension demandés (VIG-14) et état du rappel
//! mensuel (VIG-70).
//!
//! Écriture atomique via la crate `store`. Un fichier illisible n'est jamais
//! réécrit par-dessus : il est mis de côté (`<nom>.illisible-<horodatage>`)
//! et on repart des valeurs par défaut, avec un avertissement au journal.
//! Aucune donnée hors de notre dossier, aucun secret.

use extensions::retrait::RetraitDemande;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use store::{CheminRelatif, Store};

const FICHIER_PREFERENCES: &str = "preferences.json";
const FICHIER_RETRAITS: &str = "retraits.json";
const FICHIER_RAPPEL: &str = "rappel.json";
const TAILLE_MAX: u64 = 1024 * 1024;

/// Préférences de comportement (persistées côté Rust : ce ne sont pas des
/// préférences purement visuelles, CLAUDE.md §9).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase", default)]
pub struct Preferences {
    /// Lancer l'analyse dès l'ouverture quand une analyse précédente existe
    /// (spec §6.2). Activé par défaut.
    pub analyse_au_lancement: bool,
    /// Télécharger la base de réputation à chaque lancement (VIG-61).
    /// **Désactivé par défaut** : Diwall ne contacte aucun serveur tant que
    /// l'utilisateur ne l'a pas choisi (ADR 0003).
    pub verifier_base_au_lancement: bool,
    /// Nombre d'analyses conservées (cahier 1.4), borné de 5 à 100 par
    /// `historique`. 24 par défaut (spec HIS-03).
    pub conservation: u32,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            analyse_au_lancement: true,
            verifier_base_au_lancement: false,
            conservation: 24,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FichierRetraits {
    version: u32,
    demandes: Vec<RetraitDemande>,
}

/// Rappel mensuel (VIG-70). Fichier distinct des préférences : il n'est
/// modifié que par les commandes du rappel, jamais par `definir_preferences`
/// (qui réécrit les préférences telles que le front les connaît).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EtatRappel {
    /// L'utilisateur a activé le rappel (désactivé par défaut).
    pub actif: bool,
    /// Exe visé par la tâche lors de sa dernière création : sert à
    /// détecter un exe portable déplacé.
    pub cible: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Travail {
    store: Store,
}

impl Travail {
    pub fn new(racine: impl Into<std::path::PathBuf>) -> Self {
        Self {
            store: Store::new(racine),
        }
    }

    fn lire<T: DeserializeOwned + Default>(&self, nom: &str) -> T {
        let Ok(chemin) = CheminRelatif::new(nom) else {
            return T::default();
        };
        match self.store.lire(&chemin, TAILLE_MAX) {
            Ok(None) => T::default(),
            Ok(Some(octets)) => match serde_json::from_slice(&octets) {
                Ok(v) => v,
                Err(e) => {
                    tracing::warn!(fichier = nom, erreur = %e, "fichier illisible, mis de côté");
                    self.mettre_de_cote(&chemin, nom);
                    T::default()
                }
            },
            Err(e) => {
                tracing::warn!(fichier = nom, erreur = %e, "lecture impossible");
                T::default()
            }
        }
    }

    fn mettre_de_cote(&self, chemin: &CheminRelatif, nom: &str) {
        let horodatage = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(cote) = CheminRelatif::new(format!("{nom}.illisible-{horodatage}"))
            && let Err(e) = self.store.renommer(chemin, &cote)
        {
            tracing::warn!(fichier = nom, erreur = %e, "mise de côté impossible");
        }
    }

    fn ecrire<T: Serialize>(&self, nom: &str, valeur: &T) -> Result<(), String> {
        let chemin = CheminRelatif::new(nom).map_err(|e| e.to_string())?;
        let octets = serde_json::to_vec_pretty(valeur).map_err(|e| e.to_string())?;
        self.store
            .ecrire(&chemin, &octets)
            .map_err(|e| e.to_string())
    }

    pub fn preferences(&self) -> Preferences {
        self.lire(FICHIER_PREFERENCES)
    }

    pub fn definir_preferences(&self, p: &Preferences) -> Result<(), String> {
        self.ecrire(FICHIER_PREFERENCES, p)
    }

    pub fn rappel(&self) -> EtatRappel {
        self.lire(FICHIER_RAPPEL)
    }

    pub fn definir_rappel(&self, r: &EtatRappel) -> Result<(), String> {
        self.ecrire(FICHIER_RAPPEL, r)
    }

    /// « Tout effacer » : oublie l'état du rappel (la tâche elle-même est
    /// supprimée par l'appelant).
    pub fn effacer_rappel(&self) -> Result<(), String> {
        let chemin = CheminRelatif::new(FICHIER_RAPPEL).map_err(|e| e.to_string())?;
        if self.store.existe(&chemin) {
            self.store.supprimer(&chemin).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    pub fn retraits(&self) -> Vec<RetraitDemande> {
        self.lire::<FichierRetraits>(FICHIER_RETRAITS).demandes
    }

    pub fn definir_retraits(&self, demandes: Vec<RetraitDemande>) -> Result<(), String> {
        self.ecrire(
            FICHIER_RETRAITS,
            &FichierRetraits {
                version: 1,
                demandes,
            },
        )
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn demande(cle: &str) -> RetraitDemande {
        RetraitDemande {
            cle: cle.into(),
            libelle: "Ext".into(),
            lieu: "Chrome · Anne".into(),
            demande_unix_ms: 1.0,
        }
    }

    #[test]
    fn preferences_par_defaut_puis_persistees() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        assert!(t.preferences().analyse_au_lancement);
        assert!(!t.preferences().verifier_base_au_lancement);
        t.definir_preferences(&Preferences {
            analyse_au_lancement: false,
            verifier_base_au_lancement: true,
            conservation: 50,
        })
        .unwrap();
        let relues = Travail::new(tmp.path()).preferences();
        assert!(!relues.analyse_au_lancement);
        assert!(relues.verifier_base_au_lancement);
        assert_eq!(relues.conservation, 50);
    }

    #[test]
    fn preferences_anciennes_completees() {
        // Fichier écrit avant VIG-61 : le champ manquant prend sa valeur par
        // défaut (désactivé), sans mise de côté.
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(
            tmp.path().join(FICHIER_PREFERENCES),
            br#"{"analyseAuLancement":false}"#,
        )
        .unwrap();
        let p = Travail::new(tmp.path()).preferences();
        assert!(!p.analyse_au_lancement);
        assert!(!p.verifier_base_au_lancement);
    }

    #[test]
    fn rappel_desactive_par_defaut_puis_efface() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        assert_eq!(t.rappel(), EtatRappel::default());
        let r = EtatRappel {
            actif: true,
            cible: Some(r"C:\Outils\Diwall.exe".into()),
        };
        t.definir_rappel(&r).unwrap();
        assert_eq!(Travail::new(tmp.path()).rappel(), r);
        t.effacer_rappel().unwrap();
        assert_eq!(t.rappel(), EtatRappel::default());
        t.effacer_rappel().unwrap();
    }

    #[test]
    fn retraits_persistes() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        assert!(t.retraits().is_empty());
        t.definir_retraits(vec![demande("a")]).unwrap();
        assert_eq!(t.retraits(), vec![demande("a")]);
    }

    #[test]
    fn fichier_illisible_mis_de_cote() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(tmp.path().join(FICHIER_RETRAITS), b"{pas du json").unwrap();
        let t = Travail::new(tmp.path());
        assert!(t.retraits().is_empty());
        let noms: Vec<String> = std::fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            noms.iter()
                .any(|n| n.starts_with("retraits.json.illisible-"))
        );
        assert!(!noms.iter().any(|n| n == FICHIER_RETRAITS));
    }
}
