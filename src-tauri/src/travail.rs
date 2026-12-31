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
const FICHIER_LIBELLE: &str = "poste-libelle.json";
const FICHIER_PARC: &str = "parc.json";
/// Longueur maximale du nom donné au poste (3.1).
pub const LIBELLE_MAX: usize = 60;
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
    /// Langue de l'interface. Absente : celle de Windows, résolue par le
    /// front (français si Windows est en français, anglais sinon).
    pub langue: Option<Langue>,
    /// Agrandissement de toute l'interface.
    pub taille_texte: TailleTexte,
}

/// Quatre paliers, jusqu'aux 200 % que demandent les règles
/// d'accessibilité.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum TailleTexte {
    #[default]
    Normale,
    Grande,
    TresGrande,
    Maximale,
}

impl TailleTexte {
    /// Facteur appliqué à la page.
    pub fn facteur(self) -> f64 {
        match self {
            Self::Normale => 1.0,
            Self::Grande => 1.25,
            Self::TresGrande => 1.5,
            Self::Maximale => 2.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Langue {
    Fr,
    En,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            analyse_au_lancement: true,
            verifier_base_au_lancement: false,
            conservation: 24,
            langue: None,
            taille_texte: TailleTexte::Normale,
        }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FichierRetraits {
    version: u32,
    demandes: Vec<RetraitDemande>,
}

/// Fréquence du rappel (cahier 3.5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum FrequenceRappel {
    #[default]
    Mensuelle,
    Hebdomadaire,
    /// Une par semaine au plus, quand le PC est utilisé ; fenêtre seulement
    /// s'il y a du nouveau.
    Discrete,
}

impl From<FrequenceRappel> for rappel::Frequence {
    fn from(f: FrequenceRappel) -> Self {
        match f {
            FrequenceRappel::Mensuelle => Self::Mensuelle,
            FrequenceRappel::Hebdomadaire => Self::Hebdomadaire,
            FrequenceRappel::Discrete => Self::Discrete,
        }
    }
}

/// Version de la tâche créée : 2 depuis le lot 3.5 (nouveau nom). Une
/// tâche de version antérieure est recréée sous le nouveau nom au
/// lancement suivant.
pub const VERSION_TACHE_RAPPEL: u32 = 2;

/// Rappel (VIG-70, cahier 3.5). Fichier distinct des préférences : il n'est
/// modifié que par les commandes du rappel, jamais par `definir_preferences`
/// (qui réécrit les préférences telles que le front les connaît).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EtatRappel {
    /// L'utilisateur a activé le rappel (désactivé par défaut).
    pub actif: bool,
    /// Exe visé par la tâche lors de sa dernière création : sert à
    /// détecter un exe portable déplacé.
    pub cible: Option<String>,
    /// Mensuelle par défaut (seule fréquence avant le lot 3.5).
    pub frequence: FrequenceRappel,
    /// [`VERSION_TACHE_RAPPEL`] de la tâche créée ; 0 si créée avant le
    /// lot 3.5.
    pub version_tache: u32,
    /// Pas d'analyse discrète avant cette date : après un échec ou une
    /// extinction, on ne recommence pas à chaque déverrouillage.
    pub pas_avant_unix_ms: Option<f64>,
}

/// Nom donné au poste par l'aidant (cahier 3.1), repris dans les rapports
/// (`poste.libelle`) et la vue parc.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LibellePoste {
    pub libelle: Option<String>,
}

/// Normalise un nom de poste saisi : espaces retirés, vide → `None`.
/// Refusé s'il dépasse [`LIBELLE_MAX`] caractères ou contient un caractère
/// de contrôle.
pub fn normaliser_libelle(saisie: Option<&str>) -> Result<Option<String>, String> {
    let Some(t) = saisie.map(str::trim).filter(|t| !t.is_empty()) else {
        return Ok(None);
    };
    if t.chars().count() > LIBELLE_MAX || t.chars().any(char::is_control) {
        return Err("nom de poste invalide".into());
    }
    Ok(Some(t.to_owned()))
}

/// Mode parc (cahier 3.3, 3.4) : dossier de rapports partagé et choix du
/// poste. Fichier distinct des préférences pour la même raison que le
/// rappel : modifié seulement par ses commandes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReglagesParc {
    /// Dossier de rapports choisi avec la boîte de dialogue de Windows.
    pub dossier: Option<String>,
    /// Déposer le rapport dans ce dossier après chaque analyse.
    pub deposer: bool,
    /// Masquer les noms (utilisateur, profils, comptes) du rapport déposé ;
    /// activé par défaut comme à l'export.
    pub masquer: bool,
    /// Empreinte SHA-256 du référentiel commun confirmé sur ce poste (3.4).
    pub referentiel_confirme: Option<String>,
}

impl Default for ReglagesParc {
    fn default() -> Self {
        Self {
            dossier: None,
            deposer: false,
            masquer: true,
            referentiel_confirme: None,
        }
    }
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

    pub fn libelle_poste(&self) -> Option<String> {
        self.lire::<LibellePoste>(FICHIER_LIBELLE).libelle
    }

    pub fn definir_libelle_poste(&self, libelle: Option<String>) -> Result<(), String> {
        self.ecrire(FICHIER_LIBELLE, &LibellePoste { libelle })
    }

    pub fn parc(&self) -> ReglagesParc {
        self.lire(FICHIER_PARC)
    }

    pub fn definir_parc(&self, r: &ReglagesParc) -> Result<(), String> {
        self.ecrire(FICHIER_PARC, r)
    }

    /// « Tout effacer » : préférences, retraits demandés, nom du poste et
    /// réglages du parc, avec leurs copies mises de côté parce qu'illisibles
    /// (les rapports déjà déposés restent dans le dossier partagé).
    pub fn effacer(&self) -> Result<(), String> {
        const FICHIERS: [&str; 4] = [
            FICHIER_PREFERENCES,
            FICHIER_RETRAITS,
            FICHIER_LIBELLE,
            FICHIER_PARC,
        ];
        let presents = self.store.lister_racine().map_err(|e| e.to_string())?;
        for nom in presents {
            let vise = FICHIERS.iter().any(|f| {
                nom.strip_prefix(f)
                    .is_some_and(|suite| suite.is_empty() || suite.starts_with(".illisible-"))
            });
            if vise {
                let chemin = CheminRelatif::new(&nom).map_err(|e| e.to_string())?;
                self.store.supprimer(&chemin).map_err(|e| e.to_string())?;
            }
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
            langue: Some(Langue::En),
            taille_texte: TailleTexte::Maximale,
        })
        .unwrap();
        let relues = Travail::new(tmp.path()).preferences();
        assert!(!relues.analyse_au_lancement);
        assert!(relues.verifier_base_au_lancement);
        assert_eq!(relues.conservation, 50);
        assert_eq!(relues.langue, Some(Langue::En));
        assert_eq!(relues.taille_texte, TailleTexte::Maximale);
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
            ..Default::default()
        };
        t.definir_rappel(&r).unwrap();
        assert_eq!(Travail::new(tmp.path()).rappel(), r);
        t.effacer_rappel().unwrap();
        assert_eq!(t.rappel(), EtatRappel::default());
        t.effacer_rappel().unwrap();
    }

    #[test]
    fn libelle_normalise() {
        assert_eq!(normaliser_libelle(None), Ok(None));
        assert_eq!(normaliser_libelle(Some("  ")), Ok(None));
        assert_eq!(
            normaliser_libelle(Some(" PC de Mamie ")),
            Ok(Some("PC de Mamie".into()))
        );
        assert!(normaliser_libelle(Some("a\nb")).is_err());
        assert!(normaliser_libelle(Some(&"x".repeat(61))).is_err());
        assert!(normaliser_libelle(Some(&"é".repeat(60))).is_ok());
    }

    #[test]
    fn poste_et_parc_persistes_puis_effaces() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        assert_eq!(t.libelle_poste(), None);
        assert!(t.parc().masquer);
        t.definir_libelle_poste(Some("Accueil".into())).unwrap();
        let parc = ReglagesParc {
            dossier: Some(r"\\serveur\rapports".into()),
            deposer: true,
            ..Default::default()
        };
        t.definir_parc(&parc).unwrap();
        let relu = Travail::new(tmp.path());
        assert_eq!(relu.libelle_poste().as_deref(), Some("Accueil"));
        assert_eq!(relu.parc(), parc);
        relu.effacer().unwrap();
        assert_eq!(t.libelle_poste(), None);
        assert_eq!(t.parc(), ReglagesParc::default());
    }

    #[test]
    fn tout_effacer_oublie_preferences_et_retraits() {
        let tmp = tempfile::tempdir().unwrap();
        let t = Travail::new(tmp.path());
        t.definir_preferences(&Preferences {
            langue: Some(Langue::En),
            ..Default::default()
        })
        .unwrap();
        t.definir_retraits(vec![demande("ext:a")]).unwrap();
        let ecart = format!("{FICHIER_RETRAITS}.illisible-123");
        std::fs::write(tmp.path().join(ecart), b"{").unwrap();
        // Ni les sauvegardes des actions ni un fichier inconnu.
        std::fs::create_dir(tmp.path().join("sauvegardes")).unwrap();
        std::fs::write(tmp.path().join("sauvegardes/action-1.json"), b"{}").unwrap();
        std::fs::write(tmp.path().join("autre.json"), b"{}").unwrap();
        t.effacer().unwrap();
        let mut restes: Vec<String> = std::fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        restes.sort();
        assert_eq!(restes, ["autre.json", "sauvegardes"]);
        assert_eq!(t.preferences().langue, None);
        assert!(t.retraits().is_empty());
        t.effacer().unwrap();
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
