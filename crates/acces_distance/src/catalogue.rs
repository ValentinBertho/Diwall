//! Catalogue des outils d'accès à distance connus (VIG-30).
//!
//! `catalogue.json` est la **seule** liste à modifier. `publier-base` la
//! recopie dans la section `accesDistance` de la base signée (VIG-60), que
//! l'application utilise ; la copie de la crate ne sert que si la base n'en
//! contient aucune. Le module reçoit un [`Catalogue`] injecté.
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
    /// Cet éditeur ne signe que des outils de prise en main : un fichier à sa
    /// signature en est un, quel que soit son nom. Faux par défaut, et pour
    /// les éditeurs qui vendent aussi autre chose (LogMeIn, Zoho, Nanosystems).
    #[serde(default)]
    pub signataire_suffit: bool,
    /// Noms de fichier des exécutables, en minuscules. Un `*` accepte une
    /// suite quelconque (`rustdesk-*.exe`). Les versions jusqu'à la 0.1.8
    /// ne le comprennent pas : garder aussi les noms exacts courants.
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
    /// Entrée tirée de la documentation, pas encore confirmée sur un vrai
    /// poste : recopiée telle quelle dans la base.
    #[serde(default)]
    pub a_verifier: bool,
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
        let nom = sans_marque_de_copie(&nom_fichier.to_lowercase());
        self.outils
            .iter()
            .find(|o| o.executables.iter().any(|e| correspond(&nom, e)))
    }

    /// Outil dont l'éditeur a signé un fichier, si cette signature suffit à
    /// le reconnaître.
    pub fn par_signataire(&self, signataire: &str) -> Option<&Outil> {
        let nom = signataire.trim();
        self.outils
            .iter()
            .find(|o| o.signataire_suffit && o.editeurs.iter().any(|e| e.eq_ignore_ascii_case(nom)))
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
}

/// `nom` suit-il `motif` (au plus un `*`) ? Les deux en minuscules.
fn correspond(nom: &str, motif: &str) -> bool {
    match motif.split_once('*') {
        Some((debut, fin)) => {
            nom.len() >= debut.len() + fin.len() && nom.starts_with(debut) && nom.ends_with(fin)
        }
        None => nom == motif,
    }
}

/// Nom d'origine d'un fichier téléchargé ou copié plusieurs fois :
/// `anydesk (1).exe` et `anydesk - copie.exe` → `anydesk.exe`.
fn sans_marque_de_copie(nom: &str) -> String {
    let Some((base, ext)) = nom.rsplit_once('.') else {
        return nom.to_owned();
    };
    let mut base = base.trim_end();
    loop {
        let numero = base.strip_suffix(')').and_then(|b| {
            let (avant, n) = b.rsplit_once('(')?;
            (!n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())).then(|| avant.trim_end())
        });
        let copie = [" - copie", " - copy"]
            .iter()
            .find_map(|s| base.strip_suffix(s));
        match numero.or(copie) {
            Some(b) if !b.is_empty() => base = b.trim_end(),
            _ => break,
        }
    }
    format!("{base}.{ext}")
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
                assert!(e.matches('*').count() <= 1, "{e}");
            }
            assert!(
                !o.signataire_suffit || (!o.editeurs.is_empty() && !o.integre_windows),
                "{} : signataire attendu",
                o.id
            );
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
    fn noms_de_fichier_telecharges() {
        let c = Catalogue::embarque();
        let id = |n: &str| c.par_executable(n).map(|o| o.id.as_str());
        for (nom, attendu) in [
            ("AnyDesk (1).exe", "anydesk"),
            ("AnyDesk(2).exe", "anydesk"),
            ("AnyDesk - Copie (3).exe", "anydesk"),
            ("rustdesk-1.4.4-x86_64.exe", "rustdesk"),
            ("TeamViewerQS.exe", "teamviewer"),
            ("TeamViewerQS_x64.exe", "teamviewer"),
            ("TeamViewerQS_fr (1).exe", "teamviewer"),
            ("Support-LogMeInRescue_123.exe", "logmein-rescue"),
        ] {
            assert_eq!(id(nom), Some(attendu), "{nom}");
        }
        for nom in [
            "(1).exe",
            "monanydesk.exe",
            "anydesk.txt",
            "iperius.exe",
            "",
        ] {
            assert_eq!(id(nom), None, "{nom}");
        }
        assert_eq!(
            c.par_programme("LogMeIn Rescue Technician").unwrap().id,
            "logmein-rescue"
        );
        assert_eq!(c.par_programme("LogMeIn").unwrap().id, "logmein");
    }

    #[test]
    fn signataires() {
        let c = Catalogue::embarque();
        let id = |s: &str| c.par_signataire(s).map(|o| o.id.as_str());
        assert_eq!(id("AnyDesk Software GmbH"), Some("anydesk"));
        assert_eq!(id("teamviewer germany gmbh "), Some("teamviewer"));
        // Éditeurs qui signent bien d'autres logiciels.
        for s in ["Google LLC", "Microsoft Corporation", "LogMeIn, Inc.", ""] {
            assert_eq!(id(s), None, "{s}");
        }
    }

    #[test]
    fn format_plus_recent_refuse() {
        let r = Catalogue::depuis_json(r#"{"versionFormat":2,"revision":"","outils":[]}"#);
        assert!(r.is_err());
        assert!(Catalogue::depuis_json("pas du json").is_err());
    }
}
