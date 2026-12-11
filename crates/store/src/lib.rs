//! E/S fichiers confinées au dossier de données de Diwall
//! (`%LOCALAPPDATA%\Diwall`).
//!
//! Rôle : c'est le **seul** endroit où Diwall écrit des données à lui sur
//! disque (le journal et les données WebView2 sont gérés par Tauri). Toute
//! écriture passe par un [`CheminRelatif`] confiné sous la racine injectée
//! ([`Store::new`]).
//!
//! Invariants :
//! - un chemin relatif ne peut pas sortir de la racine (`..`, racine,
//!   préfixe de lecteur et chemin vide refusés) ;
//! - l'écriture est atomique (fichier temporaire dans le même dossier,
//!   `sync_all`, renommage, puis `sync_all` du dossier hors Windows) : une
//!   coupure laisse l'ancienne version ou la nouvelle, jamais un mélange ;
//! - fichiers en 0600 et dossiers en 0700 sous Unix ;
//! - sous Windows, renommage et suppression sont réessayés quand un
//!   antivirus ou l'indexeur tient le fichier ouvert.
//!
//! Ce qu'elle ne fait PAS : aucune interprétation du contenu, aucun accès en
//! dehors de la racine, aucune variable globale (la racine est injectée, les
//! tests passent un `TempDir`).

use std::fs;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::thread;
use std::time::Duration;

/// Erreur d'E/S. Le détail ne contient que le chemin **relatif** (jamais le
/// chemin complet, qui contient le nom de la session Windows).
#[derive(Debug, thiserror::Error)]
pub enum ErreurStore {
    #[error("chemin refusé : {0}")]
    CheminRefuse(String),
    #[error("fichier trop volumineux : {chemin} ({taille} octets)")]
    TropVolumineux { chemin: String, taille: u64 },
    #[error("E/S sur {chemin} : {source}")]
    Io {
        chemin: String,
        #[source]
        source: io::Error,
    },
}

/// Chemin relatif à la racine du store, garanti confiné.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CheminRelatif(PathBuf);

impl CheminRelatif {
    /// Valide un chemin relatif : seulement des composants « normaux ».
    pub fn new(chemin: impl AsRef<Path>) -> Result<Self, ErreurStore> {
        let chemin = chemin.as_ref();
        let refus = || ErreurStore::CheminRefuse(chemin.to_string_lossy().into_owned());
        // `\` et `:` refusés dans le texte brut, avant tout découpage : sous
        // Windows `\` serait un séparateur et « a\b » passerait inaperçu.
        if chemin.to_string_lossy().contains(['\\', ':']) {
            return Err(refus());
        }
        let mut propre = PathBuf::new();
        for c in chemin.components() {
            match c {
                // Un composant contenant un séparateur de l'autre OS
                // (« a\b » sous Unix) ou un « : » (flux NTFS, lecteur) est
                // refusé par prudence.
                Component::Normal(s) if !s.to_string_lossy().contains(['\\', '/', ':']) => {
                    propre.push(s)
                }
                Component::CurDir => {}
                _ => return Err(refus()),
            }
        }
        if propre.as_os_str().is_empty() {
            return Err(refus());
        }
        Ok(Self(propre))
    }

    /// Chemin enfant (`dossier/nom`) ; `nom` doit être un seul composant.
    pub fn joindre(&self, nom: &str) -> Result<Self, ErreurStore> {
        let enfant = Self::new(nom)?;
        if enfant.0.components().count() != 1 {
            return Err(ErreurStore::CheminRefuse(nom.to_owned()));
        }
        Ok(Self(self.0.join(enfant.0)))
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }

    fn affiche(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

/// Réglages ajustables par les tests.
#[derive(Debug, Clone)]
pub struct Reglages {
    /// Nombre d'essais de renommage/suppression sous Windows.
    pub essais: u32,
    pub pause: Duration,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            essais: 10,
            pause: Duration::from_millis(100),
        }
    }
}

/// Accès confiné à un dossier racine.
#[derive(Debug, Clone)]
pub struct Store {
    racine: PathBuf,
    reglages: Reglages,
}

fn err_io(c: &CheminRelatif) -> impl FnOnce(io::Error) -> ErreurStore + '_ {
    move |source| ErreurStore::Io {
        chemin: c.affiche(),
        source,
    }
}

impl Store {
    pub fn new(racine: impl Into<PathBuf>) -> Self {
        Self {
            racine: racine.into(),
            reglages: Reglages::default(),
        }
    }

    pub fn avec_reglages(mut self, reglages: Reglages) -> Self {
        self.reglages = reglages;
        self
    }

    fn absolu(&self, c: &CheminRelatif) -> PathBuf {
        self.racine.join(&c.0)
    }

    /// Crée la racine puis chaque dossier du chemin, en 0700 sous Unix.
    fn creer_dossiers(&self, dossier: &Path, pour: &CheminRelatif) -> Result<(), ErreurStore> {
        if let Some(parent) = self.racine.parent() {
            fs::create_dir_all(parent).map_err(err_io(pour))?;
        }
        creer_dossier_prive(&self.racine).map_err(err_io(pour))?;
        let mut courant = self.racine.clone();
        for c in dossier.components() {
            courant.push(c);
            creer_dossier_prive(&courant).map_err(err_io(pour))?;
        }
        Ok(())
    }

    /// Lit un fichier entier. `Ok(None)` si absent ; refus au-delà de
    /// `taille_max` octets (un fichier anormal ne doit pas saturer la mémoire).
    pub fn lire(
        &self,
        chemin: &CheminRelatif,
        taille_max: u64,
    ) -> Result<Option<Vec<u8>>, ErreurStore> {
        let fichier = match fs::File::open(self.absolu(chemin)) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(err_io(chemin)(e)),
        };
        let trop = |taille| ErreurStore::TropVolumineux {
            chemin: chemin.affiche(),
            taille,
        };
        let taille = fichier.metadata().map_err(err_io(chemin))?.len();
        if taille > taille_max {
            return Err(trop(taille));
        }
        let mut octets = Vec::with_capacity(usize::try_from(taille).unwrap_or(0));
        fichier
            .take(taille_max.saturating_add(1))
            .read_to_end(&mut octets)
            .map_err(err_io(chemin))?;
        let lus = u64::try_from(octets.len()).unwrap_or(u64::MAX);
        if lus > taille_max {
            return Err(trop(lus));
        }
        Ok(Some(octets))
    }

    /// Écrit un fichier de façon atomique (crée les dossiers au besoin).
    pub fn ecrire(&self, chemin: &CheminRelatif, octets: &[u8]) -> Result<(), ErreurStore> {
        let parent_rel = chemin.0.parent().unwrap_or(Path::new(""));
        self.creer_dossiers(parent_rel, chemin)?;
        let dossier = self.racine.join(parent_rel);
        let cible = self.absolu(chemin);

        let mut tmp = tempfile::Builder::new()
            .prefix(".tmp-")
            .tempfile_in(&dossier)
            .map_err(err_io(chemin))?;
        // `tempfile` crée déjà en 0600 sous Unix ; on le garantit quand même.
        restreindre_fichier(tmp.path()).map_err(err_io(chemin))?;
        tmp.write_all(octets).map_err(err_io(chemin))?;
        tmp.as_file().sync_all().map_err(err_io(chemin))?;

        let mut essai = 0;
        loop {
            match tmp.persist(&cible) {
                Ok(_) => break,
                Err(e) => {
                    essai += 1;
                    if !est_verrou_transitoire(&e.error) || essai >= self.reglages.essais {
                        return Err(err_io(chemin)(e.error));
                    }
                    tmp = e.file;
                    thread::sleep(self.reglages.pause);
                }
            }
        }
        synchroniser_dossier(&dossier).map_err(err_io(chemin))
    }

    /// Noms des fichiers (pas des dossiers) d'un dossier, triés. Dossier
    /// absent : liste vide.
    pub fn lister(&self, dossier: &CheminRelatif) -> Result<Vec<String>, ErreurStore> {
        self.lister_dans(&self.absolu(dossier), dossier)
    }

    /// Noms des fichiers directement à la racine du dossier de données.
    pub fn lister_racine(&self) -> Result<Vec<String>, ErreurStore> {
        self.lister_dans(&self.racine, &CheminRelatif(PathBuf::from(".")))
    }

    fn lister_dans(
        &self,
        absolu: &Path,
        dossier: &CheminRelatif,
    ) -> Result<Vec<String>, ErreurStore> {
        let lecture = match fs::read_dir(absolu) {
            Ok(l) => l,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(err_io(dossier)(e)),
        };
        let mut noms = Vec::new();
        for entree in lecture {
            let entree = entree.map_err(err_io(dossier))?;
            let est_fichier = entree.file_type().map(|t| t.is_file()).unwrap_or(false);
            if let (true, Ok(nom)) = (est_fichier, entree.file_name().into_string()) {
                noms.push(nom);
            }
        }
        noms.sort();
        Ok(noms)
    }

    /// Le chemin existe-t-il (fichier ou dossier) ?
    pub fn existe(&self, chemin: &CheminRelatif) -> bool {
        self.absolu(chemin).exists()
    }

    /// Renomme un fichier sans jamais écraser la destination.
    pub fn renommer(&self, de: &CheminRelatif, vers: &CheminRelatif) -> Result<(), ErreurStore> {
        let cible = self.absolu(vers);
        if cible.exists() {
            return Err(err_io(vers)(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "destination déjà présente",
            )));
        }
        let source = self.absolu(de);
        self.reessayer(de, || fs::rename(&source, &cible))
    }

    /// Supprime un fichier ; absent = succès.
    pub fn supprimer(&self, chemin: &CheminRelatif) -> Result<(), ErreurStore> {
        let cible = self.absolu(chemin);
        self.reessayer(chemin, || match fs::remove_file(&cible) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            autre => autre,
        })
    }

    fn reessayer(
        &self,
        chemin: &CheminRelatif,
        mut op: impl FnMut() -> io::Result<()>,
    ) -> Result<(), ErreurStore> {
        let mut essai = 0;
        loop {
            match op() {
                Ok(()) => return Ok(()),
                Err(e) => {
                    essai += 1;
                    if !est_verrou_transitoire(&e) || essai >= self.reglages.essais {
                        return Err(err_io(chemin)(e));
                    }
                    thread::sleep(self.reglages.pause);
                }
            }
        }
    }
}

/// Erreurs Windows typiques d'un antivirus ou de l'indexeur qui tient le
/// fichier : ERROR_ACCESS_DENIED (5), ERROR_SHARING_VIOLATION (32),
/// ERROR_LOCK_VIOLATION (33). Ailleurs : jamais transitoire.
fn est_verrou_transitoire(e: &io::Error) -> bool {
    cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33))
}

#[cfg(unix)]
fn creer_dossier_prive(d: &Path) -> io::Result<()> {
    use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
    match fs::DirBuilder::new().mode(0o700).create(d) {
        // `mode` est filtré par l'umask : on fixe explicitement.
        Ok(()) => fs::set_permissions(d, fs::Permissions::from_mode(0o700)),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && d.is_dir() => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(not(unix))]
fn creer_dossier_prive(d: &Path) -> io::Result<()> {
    // Sous Windows, %LOCALAPPDATA% n'est accessible qu'à l'utilisateur (ACL
    // héritées).
    match fs::create_dir(d) {
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && d.is_dir() => Ok(()),
        autre => autre,
    }
}

#[cfg(unix)]
fn restreindre_fichier(f: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(f, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restreindre_fichier(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(unix)]
fn synchroniser_dossier(d: &Path) -> io::Result<()> {
    fs::File::open(d)?.sync_all()
}

#[cfg(not(unix))]
fn synchroniser_dossier(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn rel(s: &str) -> CheminRelatif {
        CheminRelatif::new(s).unwrap()
    }

    #[test]
    fn chemins_refuses() {
        for mauvais in ["", ".", "..", "../x", "a/../b", "/abs", "a\\b", "c:x"] {
            assert!(CheminRelatif::new(mauvais).is_err(), "{mauvais}");
        }
        assert!(rel("historique").joindre("..").is_err());
        assert!(rel("historique").joindre("a/b").is_err());
        assert!(rel("historique").joindre("").is_err());
        assert_eq!(rel("./a/b").as_path(), Path::new("a").join("b").as_path());
    }

    #[test]
    fn ecrire_lire_lister_renommer_supprimer() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("Diwall"));
        let h = rel("historique");
        let f = h.joindre("a.json").unwrap();
        assert_eq!(store.lire(&f, 100).unwrap(), None);
        assert!(store.lister(&h).unwrap().is_empty());

        store.ecrire(&f, b"un").unwrap();
        store.ecrire(&f, b"deux").unwrap();
        assert_eq!(store.lire(&f, 100).unwrap().as_deref(), Some(&b"deux"[..]));
        // Aucun fichier temporaire laissé derrière.
        assert_eq!(store.lister(&h).unwrap(), vec!["a.json"]);

        assert!(matches!(
            store.lire(&f, 3),
            Err(ErreurStore::TropVolumineux { .. })
        ));

        let g = h.joindre("b.json").unwrap();
        store.ecrire(&g, b"autre").unwrap();
        assert!(store.renommer(&f, &g).is_err(), "jamais d'écrasement");
        let c = h.joindre("c.json").unwrap();
        store.renommer(&f, &c).unwrap();
        store.supprimer(&g).unwrap();
        store.supprimer(&g).unwrap();
        assert_eq!(store.lister(&h).unwrap(), vec!["c.json"]);
    }

    #[test]
    fn erreur_sans_chemin_absolu() {
        let tmp = tempfile::tempdir().unwrap();
        let store = Store::new(tmp.path().join("Diwall"));
        let h = rel("historique");
        let a = h.joindre("a").unwrap();
        let b = h.joindre("b").unwrap();
        store.ecrire(&a, b"1").unwrap();
        store.ecrire(&b, b"2").unwrap();
        let texte = store.renommer(&a, &b).unwrap_err().to_string();
        assert!(!texte.contains(&*tmp.path().to_string_lossy()), "{texte}");
    }

    #[cfg(unix)]
    #[test]
    fn permissions_privees() {
        use std::os::unix::fs::PermissionsExt;
        let tmp = tempfile::tempdir().unwrap();
        let racine = tmp.path().join("Diwall");
        let store = Store::new(&racine);
        store.ecrire(&rel("h/x"), b"1").unwrap();
        let mode = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&racine), 0o700);
        assert_eq!(mode(&racine.join("h")), 0o700);
        assert_eq!(mode(&racine.join("h").join("x")), 0o600);
    }
}
