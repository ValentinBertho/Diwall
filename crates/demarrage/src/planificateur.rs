//! D'où viennent les tâches planifiées.
//!
//! Diwall lit d'abord les fichiers de `%SystemRoot%\System32\Tasks` : la
//! liste y est complète, mais Windows réserve ce dossier à l'administrateur.
//! Avec un compte ordinaire, il refuse jusqu'à la liste des noms ; on demande
//! alors les tâches au planificateur ([`SourceTaches`]), qui répond pour
//! celles que ce compte a le droit de voir, sans dire combien il en tait.

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

/// Taille maximale d'un fichier de tâche ou de raccourci lu.
const TAILLE_MAX: u64 = 1024 * 1024;
/// Profondeur maximale des sous-dossiers de tâches.
const PROFONDEUR: usize = 16;

/// Tâche telle que le planificateur la donne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TacheEnregistree {
    /// Chemin dans le planificateur, ex. `\Editeur\Mise à jour`.
    pub chemin: String,
    /// Définition ; `None` si le planificateur ne l'a pas donnée.
    pub xml: Option<String>,
}

/// Planificateur de Windows, en lecture seule. Injecté : l'appel COM est dans
/// la crate `systeme`.
pub trait SourceTaches: Send + Sync {
    fn lister(&self) -> Result<Vec<TacheEnregistree>, String>;
}

/// Hors de Windows, ou quand rien n'a été injecté.
pub(crate) struct PlanificateurAbsent;

impl SourceTaches for PlanificateurAbsent {
    fn lister(&self) -> Result<Vec<TacheEnregistree>, String> {
        Err("planificateur indisponible".into())
    }
}

/// Tâche lue, pas encore analysée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TacheBrute {
    /// Dossiers puis nom de la tâche.
    pub relatif: Vec<String>,
    pub xml: Vec<u8>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LectureTaches {
    pub taches: Vec<TacheBrute>,
    /// Tâches présentes dont la définition n'a pas pu être lue.
    pub illisibles: u32,
    /// Windows a refusé des tâches à ce compte.
    pub reservees: bool,
}

/// Tâches du dossier `racine`. `Err` : le dossier lui-même ne s'ouvre pas.
pub(crate) fn lire_dossier(racine: &Path) -> std::io::Result<LectureTaches> {
    std::fs::read_dir(racine)?;
    let mut lecture = LectureTaches::default();
    let mut fichiers = Vec::new();
    lister(racine, racine, 0, &mut fichiers, &mut lecture);
    fichiers.sort();
    for (relatif, fichier) in fichiers {
        match lire_borne(&fichier) {
            Ok(xml) => lecture.taches.push(TacheBrute { relatif, xml }),
            Err(e) => lecture.manquee(&e),
        }
    }
    Ok(lecture)
}

/// Complète la lecture du dossier : s'il est refusé à ce compte, les tâches
/// viennent du planificateur. Toute autre panne est rendue telle quelle.
pub(crate) fn completer(
    dossier: std::io::Result<LectureTaches>,
    planificateur: &dyn SourceTaches,
) -> Result<LectureTaches, String> {
    let refus = match dossier {
        Ok(l) => return Ok(l),
        Err(e) if e.kind() == ErrorKind::PermissionDenied => e.kind().to_string(),
        Err(e) => return Err(e.kind().to_string()),
    };
    let liste = planificateur
        .lister()
        .map_err(|e| format!("{refus} ; {e}"))?;
    let mut lecture = LectureTaches {
        reservees: true,
        ..Default::default()
    };
    for t in liste {
        let relatif: Vec<String> = t
            .chemin
            .split('\\')
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        match t.xml {
            Some(xml) if !relatif.is_empty() && xml.len() as u64 <= TAILLE_MAX => {
                lecture.taches.push(TacheBrute {
                    relatif,
                    xml: xml.into_bytes(),
                });
            }
            _ => lecture.illisibles += 1,
        }
    }
    lecture.taches.sort_by(|a, b| a.relatif.cmp(&b.relatif));
    Ok(lecture)
}

impl LectureTaches {
    fn manquee(&mut self, e: &std::io::Error) {
        if e.kind() == ErrorKind::PermissionDenied {
            self.reservees = true;
        } else {
            self.illisibles += 1;
        }
    }
}

fn lister(
    racine: &Path,
    dossier: &Path,
    profondeur: usize,
    fichiers: &mut Vec<(Vec<String>, PathBuf)>,
    lecture: &mut LectureTaches,
) {
    if profondeur > PROFONDEUR {
        return;
    }
    let entrees = match std::fs::read_dir(dossier) {
        Ok(e) => e,
        Err(e) => return lecture.manquee(&e),
    };
    for entree in entrees.filter_map(Result::ok) {
        let p = entree.path();
        let Ok(type_) = entree.file_type() else {
            continue;
        };
        if type_.is_dir() {
            lister(racine, &p, profondeur + 1, fichiers, lecture);
        } else if type_.is_file() {
            let relatif: Vec<String> = p
                .strip_prefix(racine)
                .map(|r| {
                    r.components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            if !relatif.is_empty() {
                fichiers.push((relatif, p));
            }
        }
    }
}

/// Lit au plus [`TAILLE_MAX`] octets (un fichier plus gros n'est pas une
/// tâche ni un raccourci plausibles).
pub(crate) fn lire_borne(chemin: &Path) -> std::io::Result<Vec<u8>> {
    let f = std::fs::File::open(chemin)?;
    let mut octets = Vec::new();
    f.take(TAILLE_MAX + 1).read_to_end(&mut octets)?;
    if octets.len() as u64 > TAILLE_MAX {
        return Err(std::io::Error::other("fichier trop volumineux"));
    }
    Ok(octets)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    struct Planificateur(Result<Vec<TacheEnregistree>, String>);

    impl SourceTaches for Planificateur {
        fn lister(&self) -> Result<Vec<TacheEnregistree>, String> {
            self.0.clone()
        }
    }

    fn enregistree(chemin: &str, xml: Option<&str>) -> TacheEnregistree {
        TacheEnregistree {
            chemin: chemin.into(),
            xml: xml.map(str::to_owned),
        }
    }

    fn refus() -> std::io::Result<LectureTaches> {
        Err(ErrorKind::PermissionDenied.into())
    }

    #[test]
    fn dossier_refuse_les_taches_viennent_du_planificateur() {
        let p = Planificateur(Ok(vec![
            enregistree(r"\Éditeur\Mise à jour", Some("<Task/>")),
            enregistree(r"\Agent", Some("<Task/>")),
            enregistree(r"\Muette", None),
        ]));
        let l = completer(refus(), &p).unwrap();
        let chemins: Vec<String> = l.taches.iter().map(|t| t.relatif.join("/")).collect();
        assert_eq!(chemins, ["Agent", "Éditeur/Mise à jour"]);
        assert_eq!(l.illisibles, 1);
        // Le planificateur ne dit pas ce qu'il tait : toujours signalé.
        assert!(l.reservees);
    }

    #[test]
    fn dossier_lu_le_planificateur_n_est_pas_demande() {
        let p = Planificateur(Ok(vec![enregistree(r"\Autre", Some("<Task/>"))]));
        let l = completer(Ok(LectureTaches::default()), &p).unwrap();
        assert_eq!(l, LectureTaches::default());
    }

    #[test]
    fn planificateur_muet_ou_vraie_panne_restent_des_echecs() {
        let muet = Planificateur(Err("service arrêté".into()));
        assert!(completer(refus(), &muet).unwrap_err().contains("arrêté"));
        let p = Planificateur(Ok(Vec::new()));
        assert!(completer(Err(ErrorKind::InvalidData.into()), &p).is_err());
    }
}
