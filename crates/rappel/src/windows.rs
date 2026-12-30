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

use crate::planificateur::{ErreurRappel, Planificateur};
use crate::tache::{DefinitionTache, Frequence, sid_valide};
use crate::{ANCIEN_NOM_TACHE, NOM_TACHE};

/// Pas de fenêtre de console qui clignote.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct PlanificateurWindows {
    schtasks: PathBuf,
    /// Notre dossier de données : le XML temporaire y est écrit, puis
    /// supprimé.
    dossier: PathBuf,
    /// SID du compte courant, demandé par la fréquence discrète.
    compte: Option<String>,
}

impl PlanificateurWindows {
    /// `racine_systeme` : `%SystemRoot%` ; repli sur `C:\Windows` s'il est
    /// absent ou n'est pas un chemin absolu.
    pub fn new(
        racine_systeme: Option<&str>,
        dossier: impl Into<PathBuf>,
        compte: Option<String>,
    ) -> Self {
        let racine = racine_systeme
            .filter(|r| crate::emplacement::est_absolu_windows(r))
            .unwrap_or(r"C:\Windows");
        Self {
            schtasks: Path::new(racine).join("System32").join("schtasks.exe"),
            dossier: dossier.into(),
            compte: compte.filter(|c| sid_valide(c)),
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

    /// Écrit la définition dans un fichier temporaire et le **referme** :
    /// `schtasks` refuse un fichier encore ouvert en écriture (« utilisé par
    /// un autre processus »). Supprimé quand la valeur rendue disparaît.
    fn ecrire_definition(
        &self,
        definition: &DefinitionTache,
    ) -> Result<tempfile::TempPath, ErreurRappel> {
        use std::io::Write;
        if definition.frequence == Frequence::Discrete && self.compte.is_none() {
            return Err(ErreurRappel::Planificateur("compte inconnu".into()));
        }
        let compte = self.compte.as_deref().unwrap_or_default();
        let echec = |e: std::io::Error| ErreurRappel::Planificateur(e.kind().to_string());
        std::fs::create_dir_all(&self.dossier).map_err(echec)?;
        let mut fichier = tempfile::Builder::new()
            .prefix("rappel-")
            .suffix(".xml")
            .tempfile_in(&self.dossier)
            .map_err(echec)?;
        fichier
            .write_all(&definition.xml_utf16(compte))
            .and_then(|()| fichier.flush())
            .map_err(echec)?;
        Ok(fichier.into_temp_path())
    }

    fn existe_nommee(&self, nom: &str) -> Result<bool, ErreurRappel> {
        // Code 0 : trouvée ; 1 : introuvable (schtasks ne distingue pas
        // davantage sans analyser une sortie localisée).
        Ok(self.executer(&["/Query".as_ref(), "/TN".as_ref(), nom.as_ref()])? == 0)
    }

    fn supprimer_nommee(&self, nom: &str) -> Result<(), ErreurRappel> {
        if !self.existe_nommee(nom)? {
            return Ok(());
        }
        let code = self.executer(&[
            "/Delete".as_ref(),
            "/TN".as_ref(),
            nom.as_ref(),
            "/F".as_ref(),
        ])?;
        if code == 0 {
            Ok(())
        } else {
            Err(ErreurRappel::Planificateur(format!("code {code}")))
        }
    }
}

impl Planificateur for PlanificateurWindows {
    fn existe(&self) -> Result<bool, ErreurRappel> {
        self.existe_nommee(NOM_TACHE)
    }

    fn creer(&self, definition: &DefinitionTache) -> Result<(), ErreurRappel> {
        let fichier = self.ecrire_definition(definition)?;
        // `/F` remplace la tâche du même nom : uniquement la nôtre.
        let code = self.executer(&[
            "/Create".as_ref(),
            "/TN".as_ref(),
            NOM_TACHE.as_ref(),
            "/XML".as_ref(),
            fichier.as_os_str(),
            "/F".as_ref(),
        ])?;
        // Le fichier temporaire est supprimé à la sortie de portée.
        if code == 0 {
            // Rappel créé avant le lot 3.5 sous l'ancien nom : retiré, pour
            // ne jamais en laisser deux. Un échec ici n'annule pas la
            // création : `supprimer` réessaie les deux noms.
            let _ = self.supprimer_nommee(ANCIEN_NOM_TACHE);
            Ok(())
        } else {
            Err(ErreurRappel::Planificateur(format!("code {code}")))
        }
    }

    fn supprimer(&self) -> Result<(), ErreurRappel> {
        self.supprimer_nommee(NOM_TACHE)?;
        self.supprimer_nommee(ANCIEN_NOM_TACHE)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::io::Read;
    use std::os::windows::fs::OpenOptionsExt;

    use super::*;
    use crate::Date;

    /// Lecture partagée en lecture seule, comme `schtasks` : refusée si nous
    /// gardons le fichier ouvert en écriture. Aucune tâche n'est créée.
    #[test]
    fn definition_lisible_par_un_autre_programme() {
        const FILE_SHARE_READ: u32 = 1;
        let tmp = tempfile::tempdir().unwrap();
        let p = PlanificateurWindows::new(None, tmp.path().join("données"), None);
        let d = DefinitionTache {
            executable: r"C:\Outils\Diwall.exe".into(),
            debut: Date {
                annee: 2026,
                mois: 12,
                jour: 29,
            },
            frequence: Frequence::Hebdomadaire,
        };
        let chemin = p.ecrire_definition(&d).unwrap();
        let mut lu = Vec::new();
        std::fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&chemin)
            .unwrap()
            .read_to_end(&mut lu)
            .unwrap();
        assert_eq!(lu, d.xml_utf16(""));
        let garde = chemin.to_path_buf();
        drop(chemin);
        assert!(!garde.exists());
    }
}
