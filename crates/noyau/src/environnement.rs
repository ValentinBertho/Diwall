//! Environnement injecté dans les modules : dossiers connus et registre.
//!
//! Aucun module ne lit `std::env` ni le vrai registre : tout passe par
//! [`Environnement`]. Les tests pointent ces dossiers vers des fixtures et
//! fournissent un [`RegistreMemoire`] ; l'application branche les vraies
//! valeurs (crate `systeme`).
//!
//! Ce module ne fait AUCUNE écriture : le trait [`Registre`] n'expose que de
//! la lecture.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Ruche du registre Windows lue par les modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Ruche {
    /// `HKEY_CURRENT_USER`
    Utilisateur,
    /// `HKEY_LOCAL_MACHINE`
    Machine,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ErreurRegistre {
    #[error("clé de registre illisible : {0}")]
    Illisible(String),
}

/// Accès en **lecture seule** au registre.
///
/// Les chemins sont relatifs à la ruche, séparés par `\`
/// (ex. `SOFTWARE\Policies\Google\Chrome\ExtensionInstallForcelist`). Pour la
/// vue 32 bits, l'appelant passe explicitement `SOFTWARE\WOW6432Node\…`.
pub trait Registre: Send + Sync {
    /// Valeurs texte d'une clé (`REG_SZ`, `REG_EXPAND_SZ` non développée,
    /// `REG_MULTI_SZ` avec ses lignes jointes par `\n`), triées par nom.
    /// `Ok(None)` si la clé n'existe pas.
    fn valeurs_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<(String, String)>>, ErreurRegistre>;

    /// Une valeur texte ; nom vide = valeur par défaut de la clé.
    fn valeur_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<String>, ErreurRegistre> {
        Ok(self
            .valeurs_texte(ruche, chemin)?
            .and_then(|v| v.into_iter().find(|(n, _)| n.eq_ignore_ascii_case(nom)))
            .map(|(_, val)| val))
    }

    /// Une valeur entière (`REG_DWORD` ou `REG_QWORD`). `Ok(None)` si la clé
    /// ou la valeur n'existe pas, ou si la valeur n'est pas un entier.
    ///
    /// Méthode par défaut (`Ok(None)`) pour qu'un registre qui ne connaît que
    /// le texte reste valable ; les deux implémentations de Diwall la
    /// fournissent.
    fn valeur_entier(
        &self,
        _ruche: Ruche,
        _chemin: &str,
        _nom: &str,
    ) -> Result<Option<u64>, ErreurRegistre> {
        Ok(None)
    }
}

/// Registre en mémoire pour les tests (et registre vide hors Windows).
#[derive(Debug, Default, Clone)]
pub struct RegistreMemoire {
    /// Clé : (ruche, chemin en minuscules) → valeurs.
    cles: BTreeMap<(Ruche, String), Vec<(String, String)>>,
    /// Valeurs entières : (ruche, chemin en minuscules, nom en minuscules).
    entiers: BTreeMap<(Ruche, String, String), u64>,
    illisibles: Vec<(Ruche, String)>,
}

impl RegistreMemoire {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn avec_valeur(mut self, ruche: Ruche, chemin: &str, nom: &str, valeur: &str) -> Self {
        let valeurs = self
            .cles
            .entry((ruche, chemin.to_ascii_lowercase()))
            .or_default();
        valeurs.retain(|(n, _)| !n.eq_ignore_ascii_case(nom));
        valeurs.push((nom.to_owned(), valeur.to_owned()));
        valeurs.sort();
        self
    }

    /// Ajoute une valeur entière (`REG_DWORD`/`REG_QWORD`). La clé existe
    /// alors aussi pour [`Registre::valeurs_texte`] (éventuellement sans
    /// valeur texte), comme dans le vrai registre.
    pub fn avec_entier(mut self, ruche: Ruche, chemin: &str, nom: &str, valeur: u64) -> Self {
        let chemin = chemin.to_ascii_lowercase();
        self.cles.entry((ruche, chemin.clone())).or_default();
        self.entiers
            .insert((ruche, chemin, nom.to_ascii_lowercase()), valeur);
        self
    }

    /// Simule une clé présente mais illisible (droits insuffisants).
    pub fn avec_cle_illisible(mut self, ruche: Ruche, chemin: &str) -> Self {
        self.illisibles.push((ruche, chemin.to_ascii_lowercase()));
        self
    }
}

impl Registre for RegistreMemoire {
    fn valeurs_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<(String, String)>>, ErreurRegistre> {
        let cle = (ruche, chemin.to_ascii_lowercase());
        if self.illisibles.contains(&cle) {
            return Err(ErreurRegistre::Illisible(chemin.to_owned()));
        }
        Ok(self.cles.get(&cle).cloned())
    }

    fn valeur_entier(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<u64>, ErreurRegistre> {
        let chemin_min = chemin.to_ascii_lowercase();
        if self.illisibles.contains(&(ruche, chemin_min.clone())) {
            return Err(ErreurRegistre::Illisible(chemin.to_owned()));
        }
        Ok(self
            .entiers
            .get(&(ruche, chemin_min, nom.to_ascii_lowercase()))
            .copied())
    }
}

/// Dossiers connus de l'utilisateur et accès au registre.
#[derive(Clone)]
pub struct Environnement {
    /// `%LOCALAPPDATA%`
    pub local_app_data: Option<PathBuf>,
    /// `%APPDATA%` (profil itinérant)
    pub app_data: Option<PathBuf>,
    /// `%USERPROFILE%`
    pub profil_utilisateur: Option<PathBuf>,
    pub registre: Arc<dyn Registre>,
}

impl std::fmt::Debug for Environnement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Les chemins contiennent le nom de session : on ne les affiche pas.
        f.debug_struct("Environnement")
            .field("local_app_data", &self.local_app_data.is_some())
            .field("app_data", &self.app_data.is_some())
            .field("profil_utilisateur", &self.profil_utilisateur.is_some())
            .finish_non_exhaustive()
    }
}

impl Environnement {
    /// Environnement de test : `<racine>/LocalAppData`, `<racine>/AppData`,
    /// `<racine>` comme profil utilisateur.
    pub fn sous_racine(racine: &Path, registre: Arc<dyn Registre>) -> Self {
        Self {
            local_app_data: Some(racine.join("LocalAppData")),
            app_data: Some(racine.join("AppData")),
            profil_utilisateur: Some(racine.to_path_buf()),
            registre,
        }
    }

    /// Chemin présentable à l'utilisateur et sûr à journaliser : le début est
    /// remplacé par `%LOCALAPPDATA%`, `%APPDATA%` ou `%USERPROFILE%`, pour ne
    /// jamais exposer le nom de session Windows.
    pub fn chemin_affiche(&self, chemin: &Path) -> String {
        let candidats = [
            (&self.local_app_data, "%LOCALAPPDATA%"),
            (&self.app_data, "%APPDATA%"),
            (&self.profil_utilisateur, "%USERPROFILE%"),
        ];
        for (base, variable) in candidats {
            if let Some(base) = base
                && let Ok(reste) = chemin.strip_prefix(base)
            {
                let mut s = String::from(variable);
                for composant in reste.components() {
                    s.push('\\');
                    s.push_str(&composant.as_os_str().to_string_lossy());
                }
                return s;
            }
        }
        chemin.to_string_lossy().into_owned()
    }
}

/// Drapeau d'annulation partagé entre l'interface et les modules.
///
/// Volontairement minimal (pas de `tokio-util`) : les modules sont synchrones
/// et vérifient le drapeau entre deux unités de travail (profil, extension).
#[derive(Debug, Clone, Default)]
pub struct Annulation(Arc<AtomicBool>);

impl Annulation {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn annuler(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
    pub fn est_annulee(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemin_affiche_masque_le_nom_de_session() {
        let racine = Path::new("/home/anne");
        let env = Environnement::sous_racine(racine, Arc::new(RegistreMemoire::new()));
        let p = racine.join("LocalAppData").join("Google").join("Chrome");
        assert_eq!(env.chemin_affiche(&p), "%LOCALAPPDATA%\\Google\\Chrome");
        let p = racine.join("Desktop").join("x.crx");
        assert_eq!(env.chemin_affiche(&p), "%USERPROFILE%\\Desktop\\x.crx");
        assert_eq!(env.chemin_affiche(Path::new("/opt/x")), "/opt/x");
        assert!(!format!("{env:?}").contains("anne"));
    }

    #[test]
    fn registre_memoire_insensible_a_la_casse() {
        let r = RegistreMemoire::new()
            .avec_valeur(Ruche::Machine, r"SOFTWARE\Policies\X", "1", "abc;url")
            .avec_cle_illisible(Ruche::Utilisateur, r"SOFTWARE\Y");
        let v = r.valeurs_texte(Ruche::Machine, r"software\policies\x");
        assert_eq!(v, Ok(Some(vec![("1".into(), "abc;url".into())])));
        assert_eq!(r.valeurs_texte(Ruche::Utilisateur, r"SOFTWARE\Z"), Ok(None));
        assert!(r.valeurs_texte(Ruche::Utilisateur, r"SOFTWARE\Y").is_err());
        assert_eq!(
            r.valeur_texte(Ruche::Machine, r"SOFTWARE\Policies\X", "1"),
            Ok(Some("abc;url".into()))
        );
    }

    #[test]
    fn registre_memoire_entiers() {
        let r = RegistreMemoire::new()
            .avec_entier(Ruche::Machine, r"SOFTWARE\X", "UBR", 4317)
            .avec_cle_illisible(Ruche::Machine, r"SOFTWARE\Y");
        assert_eq!(
            r.valeur_entier(Ruche::Machine, r"software\x", "ubr"),
            Ok(Some(4317))
        );
        assert_eq!(
            r.valeur_entier(Ruche::Machine, r"SOFTWARE\X", "Autre"),
            Ok(None)
        );
        assert_eq!(
            r.valeurs_texte(Ruche::Machine, r"SOFTWARE\X"),
            Ok(Some(vec![]))
        );
        assert!(
            r.valeur_entier(Ruche::Machine, r"SOFTWARE\Y", "UBR")
                .is_err()
        );
    }

    #[test]
    fn annulation_partagee() {
        let a = Annulation::new();
        let b = a.clone();
        assert!(!b.est_annulee());
        a.annuler();
        assert!(b.est_annulee());
    }
}
