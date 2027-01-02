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

use crate::module::{Avertissement, codes};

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
    /// Windows refuse la lecture à ce compte.
    #[error("accès refusé à la clé de registre : {0}")]
    Refuse(String),
}

impl ErreurRegistre {
    /// Code d'avertissement. Un refus n'est ordinaire que dans HKLM, que
    /// l'administrateur peut fermer : un compte lit toujours sa propre
    /// ruche, un refus y est une anomalie.
    pub fn code(&self, ruche: Ruche) -> &'static str {
        match (self, ruche) {
            (Self::Refuse(_), Ruche::Machine) => codes::ACCES_REFUSE,
            _ => codes::REGISTRE_ILLISIBLE,
        }
    }
}

/// Sous-clés d'une même clé qui n'ont pas pu être lues : un seul
/// avertissement, avec leur nombre.
#[derive(Debug, Default)]
pub struct SousClesIllisibles {
    total: usize,
    code: Option<&'static str>,
}

impl SousClesIllisibles {
    pub fn noter(&mut self, ruche: Ruche, e: &ErreurRegistre) {
        self.total += 1;
        // Un seul vrai échec l'emporte sur les refus.
        if self.code != Some(codes::REGISTRE_ILLISIBLE) {
            self.code = Some(e.code(ruche));
        }
    }

    pub fn avertissement(&self, chemin: String) -> Option<Avertissement> {
        let detail = format!("{} sous-clé(s) illisible(s)", self.total);
        self.code
            .map(|code| Avertissement::new(code, Some(chemin), detail))
    }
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

    /// Une valeur binaire (`REG_BINARY`). `Ok(None)` si la clé ou la valeur
    /// n'existe pas, ou si la valeur n'est pas binaire. Sert à lire l'état
    /// « désactivé » des entrées de démarrage (`StartupApproved`, VIG-23).
    ///
    /// Méthode par défaut (`Ok(None)`), comme [`Registre::valeur_entier`].
    fn valeur_binaire(
        &self,
        _ruche: Ruche,
        _chemin: &str,
        _nom: &str,
    ) -> Result<Option<Vec<u8>>, ErreurRegistre> {
        Ok(None)
    }

    /// Noms des sous-clés directes d'une clé, triés (ex. les programmes de
    /// `…\Uninstall`, les services de `SYSTEM\CurrentControlSet\Services`).
    /// `Ok(None)` si la clé n'existe pas.
    ///
    /// Méthode par défaut (`Ok(None)`) pour qu'un registre qui ne sait pas
    /// énumérer reste valable ; les deux implémentations de Diwall la
    /// fournissent.
    fn sous_cles(
        &self,
        _ruche: Ruche,
        _chemin: &str,
    ) -> Result<Option<Vec<String>>, ErreurRegistre> {
        Ok(None)
    }

    /// Noms de toutes les valeurs d'une clé, quel que soit leur type, triés
    /// (ex. les exclusions de Windows Defender, des `REG_DWORD` dont seul le
    /// nom compte). `Ok(None)` si la clé n'existe pas.
    ///
    /// Méthode par défaut (`Ok(None)`), comme [`Registre::sous_cles`].
    fn noms_valeurs(
        &self,
        _ruche: Ruche,
        _chemin: &str,
    ) -> Result<Option<Vec<String>>, ErreurRegistre> {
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
    /// Valeurs binaires, même indexation que `entiers`.
    binaires: BTreeMap<(Ruche, String, String), Vec<u8>>,
    illisibles: Vec<(Ruche, String)>,
    refusees: Vec<(Ruche, String)>,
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

    /// Ajoute une valeur binaire (`REG_BINARY`).
    pub fn avec_binaire(mut self, ruche: Ruche, chemin: &str, nom: &str, octets: &[u8]) -> Self {
        let chemin = chemin.to_ascii_lowercase();
        self.cles.entry((ruche, chemin.clone())).or_default();
        self.binaires
            .insert((ruche, chemin, nom.to_ascii_lowercase()), octets.to_vec());
        self
    }

    /// Simule une clé présente mais illisible (panne de lecture).
    pub fn avec_cle_illisible(mut self, ruche: Ruche, chemin: &str) -> Self {
        self.illisibles.push((ruche, chemin.to_ascii_lowercase()));
        self
    }

    /// Simule une clé que Windows refuse à ce compte.
    pub fn avec_cle_refusee(mut self, ruche: Ruche, chemin: &str) -> Self {
        self.refusees.push((ruche, chemin.to_ascii_lowercase()));
        self
    }

    fn verifier_acces(&self, cle: &(Ruche, String), chemin: &str) -> Result<(), ErreurRegistre> {
        if self.refusees.contains(cle) {
            return Err(ErreurRegistre::Refuse(chemin.to_owned()));
        }
        if self.illisibles.contains(cle) {
            return Err(ErreurRegistre::Illisible(chemin.to_owned()));
        }
        Ok(())
    }
}

impl Registre for RegistreMemoire {
    fn valeurs_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<(String, String)>>, ErreurRegistre> {
        let cle = (ruche, chemin.to_ascii_lowercase());
        self.verifier_acces(&cle, chemin)?;
        Ok(self.cles.get(&cle).cloned())
    }

    fn valeur_entier(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<u64>, ErreurRegistre> {
        let chemin_min = chemin.to_ascii_lowercase();
        self.verifier_acces(&(ruche, chemin_min.clone()), chemin)?;
        Ok(self
            .entiers
            .get(&(ruche, chemin_min, nom.to_ascii_lowercase()))
            .copied())
    }

    fn valeur_binaire(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<Vec<u8>>, ErreurRegistre> {
        let chemin_min = chemin.to_ascii_lowercase();
        self.verifier_acces(&(ruche, chemin_min.clone()), chemin)?;
        Ok(self
            .binaires
            .get(&(ruche, chemin_min, nom.to_ascii_lowercase()))
            .cloned())
    }

    /// Sous-clés déduites des clés déclarées (en minuscules, comme elles
    /// sont rangées). Une clé n'existe que si elle-même ou une descendante a
    /// été déclarée.
    fn sous_cles(&self, ruche: Ruche, chemin: &str) -> Result<Option<Vec<String>>, ErreurRegistre> {
        let base = chemin.to_ascii_lowercase();
        self.verifier_acces(&(ruche, base.clone()), chemin)?;
        let prefixe = format!("{base}\\");
        let mut existe = false;
        let mut noms = std::collections::BTreeSet::new();
        for (r, c) in self.cles.keys() {
            if *r != ruche {
                continue;
            }
            if *c == base {
                existe = true;
            } else if let Some(reste) = c.strip_prefix(&prefixe) {
                existe = true;
                if let Some(nom) = reste.split('\\').next().filter(|n| !n.is_empty()) {
                    noms.insert(nom.to_owned());
                }
            }
        }
        Ok(existe.then(|| noms.into_iter().collect()))
    }

    fn noms_valeurs(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<String>>, ErreurRegistre> {
        let base = chemin.to_ascii_lowercase();
        self.verifier_acces(&(ruche, base.clone()), chemin)?;
        let Some(textes) = self.cles.get(&(ruche, base.clone())) else {
            return Ok(None);
        };
        // Les noms des entiers et binaires sont rangés en minuscules.
        let mut noms: std::collections::BTreeSet<String> =
            textes.iter().map(|(n, _)| n.clone()).collect();
        for (r, c, n) in self.entiers.keys().chain(self.binaires.keys()) {
            if *r == ruche && *c == base {
                noms.insert(n.clone());
            }
        }
        Ok(Some(noms.into_iter().collect()))
    }
}

/// Dossiers de la machine (communs à toutes les sessions). Regroupés pour
/// qu'ajouter un dossier ne casse pas chaque construction d'[`Environnement`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DossiersSysteme {
    /// `%SystemRoot%` (`C:\Windows`)
    pub windows: Option<PathBuf>,
    /// `%ProgramData%`
    pub program_data: Option<PathBuf>,
    /// `%ProgramFiles%`
    pub program_files: Option<PathBuf>,
    /// `%ProgramFiles(x86)%`
    pub program_files_x86: Option<PathBuf>,
    /// `%TEMP%` de la session (en général `%LOCALAPPDATA%\Temp`).
    pub temp: Option<PathBuf>,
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
    /// Dossiers de la machine (`%SystemRoot%`, `%ProgramData%`…).
    pub systeme: DossiersSysteme,
    pub registre: Arc<dyn Registre>,
    /// Ce que Windows sait de lui-même et de Diwall.
    pub poste: InfosPoste,
}

/// État de la protection antivirus, tel que l'annonce le Centre de sécurité
/// de Windows (tous antivirus confondus, pas seulement Defender).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatAntivirus {
    /// Un antivirus actif et à jour.
    Actif,
    /// Aucun antivirus actif, ou antivirus périmé.
    Insuffisant,
    /// Protection mise en pause.
    EnPause,
}

/// Informations sur le poste et sur Diwall, regroupées pour qu'en ajouter
/// une ne casse pas chaque construction d'[`Environnement`].
#[derive(Debug, Clone, Default)]
pub struct InfosPoste {
    /// Exécutable de Diwall en cours, pour qu'il ne se signale pas lui-même.
    pub diwall: Option<PathBuf>,
    /// `None` : information indisponible.
    pub antivirus: Option<EtatAntivirus>,
}

/// Vrai si les deux fichiers ont exactement le même contenu. Les tailles
/// sont comparées d'abord : la lecture n'a lieu que pour une vraie copie.
fn meme_contenu(a: &Path, b: &Path) -> std::io::Result<bool> {
    use std::io::Read;
    if std::fs::metadata(a)?.len() != std::fs::metadata(b)?.len() {
        return Ok(false);
    }
    let mut fa = std::io::BufReader::new(std::fs::File::open(a)?);
    let mut fb = std::io::BufReader::new(std::fs::File::open(b)?);
    let (mut ta, mut tb) = (vec![0u8; 64 * 1024], vec![0u8; 64 * 1024]);
    loop {
        let n = fa.read(&mut ta)?;
        if n == 0 {
            return Ok(fb.read(&mut tb)? == 0);
        }
        // Fichier raccourci entre-temps : `read_exact` échoue.
        fb.read_exact(&mut tb[..n])?;
        if ta[..n] != tb[..n] {
            return Ok(false);
        }
    }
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
            systeme: DossiersSysteme {
                windows: Some(racine.join("Windows")),
                program_data: Some(racine.join("ProgramData")),
                program_files: Some(racine.join("Program Files")),
                program_files_x86: Some(racine.join("Program Files (x86)")),
                temp: Some(racine.join("LocalAppData").join("Temp")),
            },
            registre,
            poste: InfosPoste::default(),
        }
    }

    /// Vrai si `chemin` est l'exécutable de Diwall en cours, ou sa copie
    /// exacte. Le nom du fichier ne compte jamais : un programme malveillant
    /// peut s'appeler `diwall.exe`.
    pub fn est_diwall(&self, chemin: &Path) -> bool {
        self.poste
            .diwall
            .as_deref()
            .is_some_and(|d| meme_contenu(d, chemin).unwrap_or(false))
    }

    /// Valeur d'une variable d'environnement Windows connue (insensible à la
    /// casse), pour développer `%VAR%` dans une ligne de commande. Seules les
    /// variables dont l'environnement connaît la valeur sont résolues.
    pub fn variable(&self, nom: &str) -> Option<PathBuf> {
        let s = &self.systeme;
        let communs = |d: &Option<PathBuf>| d.as_ref().map(|d| d.join("Common Files"));
        let v = match nom.to_ascii_lowercase().as_str() {
            "localappdata" => &self.local_app_data,
            "appdata" => &self.app_data,
            "userprofile" => &self.profil_utilisateur,
            "systemroot" | "windir" => &s.windows,
            "programdata" | "allusersprofile" => &s.program_data,
            "programfiles" | "programw6432" => &s.program_files,
            "programfiles(x86)" => &s.program_files_x86,
            "temp" | "tmp" => &s.temp,
            "comspec" => {
                return s
                    .windows
                    .as_ref()
                    .map(|w| w.join("System32").join("cmd.exe"));
            }
            "systemdrive" => {
                return s
                    .windows
                    .as_ref()
                    .and_then(|w| w.ancestors().last())
                    .map(Path::to_path_buf);
            }
            "commonprogramfiles" | "commonprogramw6432" => return communs(&s.program_files),
            "commonprogramfiles(x86)" => return communs(&s.program_files_x86),
            _ => return None,
        };
        v.clone()
    }

    /// Code d'avertissement d'un fichier ou d'un dossier non lu : `autre`,
    /// ou [`codes::ACCES_REFUSE`] si Windows le refuse à ce compte. Dans le
    /// profil de l'utilisateur, un refus est une anomalie et reste `autre`.
    pub fn code_lecture(
        &self,
        chemin: &Path,
        e: &std::io::Error,
        autre: &'static str,
    ) -> &'static str {
        let personnel = [
            &self.profil_utilisateur,
            &self.app_data,
            &self.local_app_data,
            &self.systeme.temp,
        ]
        .into_iter()
        .flatten()
        .any(|d| chemin.starts_with(d));
        if e.kind() == std::io::ErrorKind::PermissionDenied && !personnel {
            codes::ACCES_REFUSE
        } else {
            autre
        }
    }

    /// Chemin présentable à l'utilisateur et sûr à journaliser : le début est
    /// remplacé par `%LOCALAPPDATA%`, `%APPDATA%` ou `%USERPROFILE%`, pour ne
    /// jamais exposer le nom de session Windows.
    pub fn chemin_affiche(&self, chemin: &Path) -> String {
        // Le dossier connu le plus profond l'emporte : %TEMP% est sous
        // %LOCALAPPDATA%, lui-même sous %USERPROFILE%.
        let candidats = [
            (&self.systeme.temp, "%TEMP%"),
            (&self.local_app_data, "%LOCALAPPDATA%"),
            (&self.app_data, "%APPDATA%"),
            (&self.profil_utilisateur, "%USERPROFILE%"),
            (&self.systeme.windows, "%SystemRoot%"),
            (&self.systeme.program_data, "%ProgramData%"),
            (&self.systeme.program_files_x86, "%ProgramFiles(x86)%"),
            (&self.systeme.program_files, "%ProgramFiles%"),
        ];
        let meilleur = candidats
            .into_iter()
            .filter_map(|(base, variable)| {
                let base = base.as_ref()?;
                let reste = chemin.strip_prefix(base).ok()?;
                Some((base.components().count(), variable, reste))
            })
            .max_by_key(|(profondeur, _, _)| *profondeur);
        match meilleur {
            Some((_, variable, reste)) => {
                let mut s = String::from(variable);
                for composant in reste.components() {
                    s.push('\\');
                    s.push_str(&composant.as_os_str().to_string_lossy());
                }
                s
            }
            None => chemin.to_string_lossy().into_owned(),
        }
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
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn sous_cles_du_registre_memoire() {
        let r = RegistreMemoire::new()
            .avec_valeur(
                Ruche::Machine,
                r"SOFTWARE\U\AnyDesk",
                "DisplayName",
                "AnyDesk",
            )
            .avec_valeur(Ruche::Machine, r"SOFTWARE\U\B\Profond", "x", "y")
            .avec_entier(Ruche::Machine, r"SOFTWARE\U\C", "Start", 2)
            .avec_cle_illisible(Ruche::Machine, r"SOFTWARE\Ferme");
        assert_eq!(
            r.sous_cles(Ruche::Machine, r"software\u").ok().flatten(),
            Some(vec!["anydesk".into(), "b".into(), "c".into()])
        );
        assert_eq!(
            r.sous_cles(Ruche::Machine, r"SOFTWARE\U\AnyDesk")
                .ok()
                .flatten(),
            Some(vec![])
        );
        assert_eq!(
            r.sous_cles(Ruche::Utilisateur, r"SOFTWARE\U")
                .ok()
                .flatten(),
            None
        );
        assert_eq!(
            r.sous_cles(Ruche::Machine, r"SOFTWARE\Rien").ok().flatten(),
            None
        );
        assert!(r.sous_cles(Ruche::Machine, r"SOFTWARE\Ferme").is_err());
    }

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
        let p = racine.join("LocalAppData").join("Temp").join("a.exe");
        assert_eq!(env.chemin_affiche(&p), "%TEMP%\\a.exe");
        let p = racine.join("Windows").join("System32");
        assert_eq!(env.chemin_affiche(&p), "%SystemRoot%\\System32");
    }

    #[test]
    fn diwall_se_reconnait_au_contenu_jamais_au_nom() {
        let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let ecrire = |nom: &str, contenu: &[u8]| {
            let p = d.path().join(nom);
            std::fs::write(&p, contenu).unwrap_or_else(|e| panic!("{e}"));
            p
        };
        let exe = ecrire("outil.exe", b"MZ diwall");
        let copie = ecrire("outil (1).exe", b"MZ diwall");
        let imitation = ecrire("diwall.exe", b"MZ pirate");
        let mut env = Environnement::sous_racine(d.path(), Arc::new(RegistreMemoire::new()));
        assert!(!env.est_diwall(&exe), "exécutable inconnu");
        env.poste.diwall = Some(exe.clone());
        assert!(env.est_diwall(&exe));
        assert!(env.est_diwall(&copie));
        assert!(!env.est_diwall(&imitation));
        assert!(!env.est_diwall(&d.path().join("absent.exe")));
    }

    #[test]
    fn variables_connues() {
        let racine = Path::new("/r");
        let env = Environnement::sous_racine(racine, Arc::new(RegistreMemoire::new()));
        assert_eq!(env.variable("WINDIR"), Some(racine.join("Windows")));
        assert_eq!(env.variable("SystemRoot"), env.variable("windir"));
        assert_eq!(env.variable("tmp"), env.variable("TEMP"));
        assert!(env.variable("PATH").is_none());
        let cmd = env.variable("ComSpec");
        assert!(cmd.is_some_and(|c| c.ends_with("Windows/System32/cmd.exe")));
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

    #[test]
    fn refus_distinct_d_une_panne() {
        let r = RegistreMemoire::new()
            .avec_cle_refusee(Ruche::Machine, "Fermee")
            .avec_cle_illisible(Ruche::Machine, "Cassee")
            .avec_cle_refusee(Ruche::Utilisateur, "Mienne");
        let code = |ruche, c: &str| r.valeurs_texte(ruche, c).unwrap_err().code(ruche);
        assert_eq!(code(Ruche::Machine, "fermee"), codes::ACCES_REFUSE);
        assert_eq!(code(Ruche::Machine, "cassee"), codes::REGISTRE_ILLISIBLE);
        // Un compte lit toujours sa propre ruche.
        assert_eq!(
            code(Ruche::Utilisateur, "mienne"),
            codes::REGISTRE_ILLISIBLE
        );
    }

    #[test]
    fn une_vraie_panne_l_emporte_sur_les_refus() {
        let mut s = SousClesIllisibles::default();
        assert!(s.avertissement("X".into()).is_none());
        s.noter(Ruche::Machine, &ErreurRegistre::Refuse("a".into()));
        assert_eq!(
            s.avertissement("X".into()).unwrap().code,
            codes::ACCES_REFUSE
        );
        s.noter(Ruche::Machine, &ErreurRegistre::Illisible("b".into()));
        s.noter(Ruche::Machine, &ErreurRegistre::Refuse("c".into()));
        let a = s.avertissement("X".into()).unwrap();
        assert_eq!(a.code, codes::REGISTRE_ILLISIBLE);
        assert!(a.detail.starts_with('3'));
    }

    #[test]
    fn fichier_refuse_hors_du_profil_seulement() {
        let env =
            Environnement::sous_racine(Path::new("/r/anne"), Arc::new(RegistreMemoire::new()));
        let refus = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let panne = std::io::Error::from(std::io::ErrorKind::InvalidData);
        let code = |c: &str, e| env.code_lecture(Path::new(c), e, codes::DOSSIER_ILLISIBLE);
        assert_eq!(code("/r/autre", &refus), codes::ACCES_REFUSE);
        assert_eq!(code("/r/autre", &panne), codes::DOSSIER_ILLISIBLE);
        assert_eq!(code("/r/anne/Desktop", &refus), codes::DOSSIER_ILLISIBLE);
    }
}
