//! Planificateur réel : `schtasks.exe`, sans shell, avec une définition XML.
//!
//! Pourquoi `schtasks` plutôt que l'API COM `ITaskService` : aucune
//! dépendance ni `unsafe`, et `schtasks /Create /XML` accepte exactement la
//! définition construite par [`crate::tache`]. Les arguments sont des
//! valeurs fixes (nom de la tâche) ou un chemin de fichier que nous créons
//! nous-mêmes dans notre dossier de données : aucune saisie utilisateur.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::NOM_TACHE;
use crate::planificateur::{ErreurRappel, Planificateur};
use crate::tache::DefinitionTache;

/// Pas de fenêtre de console qui clignote.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct PlanificateurWindows {
    schtasks: PathBuf,
    /// Notre dossier de données : le XML temporaire y est écrit, puis
    /// supprimé.
    dossier: PathBuf,
}

impl PlanificateurWindows {
    /// `racine_systeme` : `%SystemRoot%` ; repli sur `C:\Windows` s'il est
    /// absent ou n'est pas un chemin absolu.
    pub fn new(racine_systeme: Option<&str>, dossier: impl Into<PathBuf>) -> Self {
        let racine = racine_systeme
            .filter(|r| crate::emplacement::est_absolu_windows(r))
            .unwrap_or(r"C:\Windows");
        Self {
            schtasks: Path::new(racine).join("System32").join("schtasks.exe"),
            dossier: dossier.into(),
        }
    }

    fn executer(&self, arguments: &[&std::ffi::OsStr]) -> Result<i32, ErreurRappel> {
        let statut = Command::new(&self.schtasks)
            .args(arguments)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| ErreurRappel::Planificateur(e.kind().to_string()))?;
        Ok(statut.code().unwrap_or(-1))
    }
}

impl Planificateur for PlanificateurWindows {
    fn existe(&self) -> Result<bool, ErreurRappel> {
        // Code 0 : trouvée ; 1 : introuvable (schtasks ne distingue pas
        // davantage sans analyser une sortie localisée).
        Ok(self.executer(&["/Query".as_ref(), "/TN".as_ref(), NOM_TACHE.as_ref()])? == 0)
    }

    fn creer(&self, definition: &DefinitionTache) -> Result<(), ErreurRappel> {
        use std::io::Write;
        std::fs::create_dir_all(&self.dossier)
            .map_err(|e| ErreurRappel::Planificateur(e.kind().to_string()))?;
        let mut fichier = tempfile::Builder::new()
            .prefix("rappel-")
            .suffix(".xml")
            .tempfile_in(&self.dossier)
            .map_err(|e| ErreurRappel::Planificateur(e.kind().to_string()))?;
        fichier
            .write_all(&definition.xml_utf16())
            .and_then(|()| fichier.flush())
            .map_err(|e| ErreurRappel::Planificateur(e.kind().to_string()))?;
        // `/F` remplace la tâche du même nom : uniquement la nôtre.
        let code = self.executer(&[
            "/Create".as_ref(),
            "/TN".as_ref(),
            NOM_TACHE.as_ref(),
            "/XML".as_ref(),
            fichier.path().as_os_str(),
            "/F".as_ref(),
        ])?;
        // Le fichier temporaire est supprimé à la sortie de portée.
        if code == 0 {
            Ok(())
        } else {
            Err(ErreurRappel::Planificateur(format!("code {code}")))
        }
    }

    fn supprimer(&self) -> Result<(), ErreurRappel> {
        if !self.existe()? {
            return Ok(());
        }
        let code = self.executer(&[
            "/Delete".as_ref(),
            "/TN".as_ref(),
            NOM_TACHE.as_ref(),
            "/F".as_ref(),
        ])?;
        if code == 0 {
            Ok(())
        } else {
            Err(ErreurRappel::Planificateur(format!("code {code}")))
        }
    }
}
