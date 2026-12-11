//! Catalogue des outils d'accès à distance connus (VIG-30).
//!
//! Provisoirement embarqué dans la crate (`catalogue.json`) ; il est conçu
//! pour être remplacé par la section `accesDistance` de la base de réputation
//! signée (VIG-60) sans toucher à la détection : le module reçoit un
//! [`Catalogue`] injecté.
//!
//! Le catalogue ne contient que des attributs vérifiables (noms de fichier,
//! nom affiché dans « Programmes et fonctionnalités », nom de service,
//! signataire attendu) : un attribut incertain est laissé vide plutôt que
//! deviné.

use serde::Deserialize;

const EMBARQUE: &str = include_str!("catalogue.json");

/// Version du format du catalogue comprise par cette crate.
pub const VERSION_FORMAT: u32 = 1;

/// Un outil d'accès à distance.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Outil {
    /// Identifiant stable (clé de l'élément).
    pub id: String,
    pub nom: String,
    /// Signataires attendus du certificat de signature de code. Vide :
    /// inconnu, aucune vérification d'éditeur.
    #[serde(default)]
    pub editeurs: Vec<String>,
    /// Noms de fichier des exécutables, en minuscules.
    #[serde(default)]
    pub executables: Vec<String>,
    /// Début du nom affiché (`DisplayName`) dans la liste des programmes
    /// installés.
    #[serde(default)]
    pub programmes: Vec<String>,
    /// Noms de service ; un `*` final accepte tout suffixe
    /// (`ScreenConnect Client (abcd…)`).
    #[serde(default)]
    pub services: Vec<String>,
    /// Composant fourni avec Windows (Assistance rapide) : signalé à titre
    /// d'information, jamais « À vérifier ».
    #[serde(default)]
    pub integre_windows: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Catalogue {
    pub version_format: u32,
    /// Date de révision, affichée dans les notes techniques.
    pub revision: String,
    pub outils: Vec<Outil>,
}

impl Catalogue {
    /// Lit un catalogue JSON. Format plus récent que la crate : refusé (on
    /// ne devine pas le sens de champs inconnus).
    pub fn depuis_json(texte: &str) -> Result<Self, String> {
        let c: Catalogue = serde_json::from_str(texte).map_err(|e| e.to_string())?;
        if c.version_format > VERSION_FORMAT {
            return Err(format!("format {} non pris en charge", c.version_format));
        }
        Ok(c)
    }

    /// Catalogue embarqué dans l'exe. Validé par un test : l'échec de
    /// lecture n'arrive pas en pratique, et donnerait un catalogue vide
    /// (module sans détection) plutôt qu'une panique.
    pub fn embarque() -> Self {
        Self::depuis_json(EMBARQUE).unwrap_or(Self {
            version_format: VERSION_FORMAT,
            revision: String::new(),
            outils: Vec::new(),
        })
    }

    /// Outil dont un exécutable porte ce nom de fichier.
    pub fn par_executable(&self, nom_fichier: &str) -> Option<&Outil> {
        let nom = nom_fichier.to_lowercase();
        self.outils
            .iter()
            .find(|o| o.executables.iter().any(|e| e.eq_ignore_ascii_case(&nom)))
    }

    /// Outil dont le nom affiché d'un programme installé commence par l'un
    /// des motifs, suivi d'une fin de mot (« TeamViewer 15 » oui,
    /// « TeamViewerMeeting » non).
    pub fn par_programme(&self, nom_affiche: &str) -> Option<&Outil> {
        let nom = nom_affiche.trim().to_lowercase();
        self.outils.iter().find(|o| {
            o.programmes
                .iter()
                .any(|m| commence_par_mot(&nom, &m.to_lowercase()))
        })
    }

    /// Outil qui installe un service de ce nom.
    pub fn par_service(&self, nom_service: &str) -> Option<&Outil> {
        let nom = nom_service.to_lowercase();
        self.outils.iter().find(|o| {
            o.services.iter().any(|s| {
                let s = s.to_lowercase();
                match s.strip_suffix('*') {
                    Some(prefixe) => nom.starts_with(prefixe),
                    None => nom == s,
                }
            })
        })
    }

    /// Tous les noms d'exécutables connus (minuscules).
    pub fn executables(&self) -> impl Iterator<Item = (&Outil, &str)> {
        self.outils
            .iter()
            .flat_map(|o| o.executables.iter().map(move |e| (o, e.as_str())))
    }
}

fn commence_par_mot(texte: &str, motif: &str) -> bool {
    !motif.is_empty()
        && texte.starts_with(motif)
        && texte[motif.len()..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_embarque_valide_et_coherent() {
        let c = Catalogue::depuis_json(EMBARQUE).unwrap();
        assert!(c.outils.len() >= 15);
        let mut ids = std::collections::BTreeSet::new();
        for o in &c.outils {
            assert!(ids.insert(o.id.clone()), "identifiant en double : {}", o.id);
            assert!(
                !o.executables.is_empty() || !o.programmes.is_empty() || !o.services.is_empty(),
                "{} : aucun moyen de détection",
                o.id
            );
            for e in &o.executables {
                assert_eq!(e, &e.to_lowercase(), "{} : exécutable en minuscules", o.id);
                assert!(e.ends_with(".exe"));
            }
        }
    }

    #[test]
    fn correspondances() {
        let c = Catalogue::embarque();
        assert_eq!(c.par_executable("AnyDesk.EXE").unwrap().id, "anydesk");
        assert_eq!(c.par_programme("TeamViewer 15").unwrap().id, "teamviewer");
        assert!(c.par_programme("TeamViewerMeeting").is_none());
        assert_eq!(c.par_programme("VNC Server 7.1").unwrap().id, "realvnc");
        assert_eq!(
            c.par_service("ScreenConnect Client (1a2b3c)").unwrap().id,
            "screenconnect"
        );
        assert_eq!(c.par_service("anydesk").unwrap().id, "anydesk");
        assert!(c.par_service("AnyDeskX").is_none());
        assert!(c.par_executable("notepad.exe").is_none());
    }

    #[test]
    fn format_plus_recent_refuse() {
        let r = Catalogue::depuis_json(r#"{"versionFormat":2,"revision":"","outils":[]}"#);
        assert!(r.is_err());
        assert!(Catalogue::depuis_json("pas du json").is_err());
    }
}
