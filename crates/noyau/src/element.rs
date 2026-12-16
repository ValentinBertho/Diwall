//! Élément analysé : la forme normalisée que tout module renvoie (VIG-3).
//!
//! C'est aussi l'unité que l'historique (VIG-50) enregistrera et que le calcul
//! des écarts (VIG-51) comparera. D'où trois invariants :
//!
//! - la [`CleElement`] est **stable** d'un scan à l'autre et construite à partir
//!   d'identifiants techniques (dossier de profil, ID d'extension), jamais d'un
//!   nom affiché qui peut contenir le vrai nom de la personne ;
//! - les attributs sont dans une `BTreeMap` : ordre déterministe, donc
//!   sérialisation et comparaison stables ;
//! - le module déclare lui-même quels attributs sont « suivis »
//!   ([`Element::attributs_suivis`]) : le cœur n'a pas à connaître les modules.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use serde::{Deserialize, Serialize};

/// Identifiant stable d'un élément, de la forme `genre:segment/segment/…`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(transparent)]
pub struct CleElement(String);

impl CleElement {
    /// Construit une clé à partir du genre et de segments techniques.
    ///
    /// Les `/` et `%` des segments sont échappés pour que deux suites de
    /// segments différentes ne donnent jamais la même clé.
    pub fn nouvelle(genre: Genre, segments: &[&str]) -> Self {
        let mut cle = String::from(genre.prefixe());
        cle.push(':');
        for (i, segment) in segments.iter().enumerate() {
            if i > 0 {
                cle.push('/');
            }
            for c in segment.chars() {
                match c {
                    '%' => cle.push_str("%25"),
                    '/' => cle.push_str("%2F"),
                    _ => cle.push(c),
                }
            }
        }
        Self(cle)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for CleElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Nature d'un élément. Énumération fermée : l'interface traduit chaque valeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Genre {
    Navigateur,
    ProfilNavigateur,
    ExtensionChromium,
    // Distinct d'`ExtensionChromium` : identifiants, boutique et réputation
    // (VIG-13) diffèrent. Commentaire simple pour ne pas polluer bindings.ts.
    ExtensionFirefox,
    /// Système d'exploitation (édition, version, fin de support).
    VersionWindows,
    /// Emplacement d'où Windows lance des programmes (clé `Run`, dossier
    /// Démarrage, tâches planifiées) : conteneur.
    EmplacementDemarrage,
    /// Programme lancé à l'ouverture de session (clé `Run`, raccourci…).
    EntreeDemarrage,
    /// Tâche planifiée non Microsoft.
    TachePlanifiee,
    /// Logiciel permettant de prendre le contrôle du PC à distance
    /// (AnyDesk, TeamViewer…), installé, service ou exécutable portable.
    OutilAccesDistance,
    /// Réglage du système qui change sa protection ou son trafic (Windows
    /// Defender, proxy, DNS, fichier hosts, certificats racine, page
    /// d'accueil imposée).
    ReglageSysteme,
    /// Programme déclaré dans les clés `Uninstall` (Applications installées).
    ProgrammeInstalle,
    /// Service Windows dont le programme est hors du dossier de Windows.
    Service,
    /// Compte local de Windows, ou membre du groupe Administrateurs venu
    /// d'ailleurs (domaine, Microsoft Entra).
    CompteWindows,
    /// Réglages d'un profil de navigateur : page d'accueil, pages au
    /// démarrage, moteur de recherche, sites autorisés à notifier.
    ReglagesNavigateur,
    /// Raccourci (Bureau, menu Démarrer, barre des tâches) qui lance un
    /// navigateur ou en porte le nom.
    RaccourciNavigateur,
    /// Exécutable (`.exe`, `.msi`) récent du dossier Téléchargements.
    FichierTelecharge,
}

impl Genre {
    fn prefixe(self) -> &'static str {
        match self {
            Genre::Navigateur => "navigateur",
            Genre::ProfilNavigateur => "profil",
            Genre::ExtensionChromium => "ext.chromium",
            Genre::ExtensionFirefox => "ext.firefox",
            Genre::VersionWindows => "windows",
            Genre::EmplacementDemarrage => "emplacement",
            Genre::EntreeDemarrage => "demarrage",
            Genre::TachePlanifiee => "tache",
            Genre::OutilAccesDistance => "acces",
            Genre::ReglageSysteme => "reglage",
            Genre::ProgrammeInstalle => "programme",
            Genre::Service => "service",
            Genre::CompteWindows => "compte",
            Genre::ReglagesNavigateur => "navigation",
            Genre::RaccourciNavigateur => "raccourci",
            Genre::FichierTelecharge => "telecharge",
        }
    }
}

/// Valeur d'un attribut. Volontairement pauvre : tout ce qu'un écart doit
/// pouvoir comparer et que l'interface doit pouvoir afficher.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "type", content = "valeur", rename_all = "camelCase")]
pub enum Valeur {
    Texte(String),
    Booleen(bool),
    Entier(i64),
    Ensemble(BTreeSet<String>),
    /// Information attendue mais introuvable (différent d'un attribut absent
    /// de la map, qui n'a pas de sens pour ce genre).
    Inconnu,
}

impl From<&str> for Valeur {
    fn from(v: &str) -> Self {
        Valeur::Texte(v.to_owned())
    }
}
impl From<String> for Valeur {
    fn from(v: String) -> Self {
        Valeur::Texte(v)
    }
}
impl From<bool> for Valeur {
    fn from(v: bool) -> Self {
        Valeur::Booleen(v)
    }
}
impl From<BTreeSet<String>> for Valeur {
    fn from(v: BTreeSet<String>) -> Self {
        Valeur::Ensemble(v)
    }
}

/// Verdict affiché sur chaque ligne (spec §5.2).
///
/// `NonEvalue` est un écart assumé à la spec (3 valeurs) tant que le calcul du
/// verdict (VIG-13) n'existe pas : voir `docs/questions-ouvertes.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Ok,
    // Renommage explicite : specta et serde ne découpent pas « AV… » pareil.
    #[serde(rename = "aVerifier")]
    AVerifier,
    #[serde(rename = "aRetirer")]
    ARetirer,
    #[default]
    NonEvalue,
}

/// Raison d'un verdict : un code stable (traduit par l'interface) et sa source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Motif {
    pub code: String,
    pub source: Option<String>,
}

/// Élément normalisé renvoyé par un module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Element {
    pub cle: CleElement,
    pub genre: Genre,
    /// Élément englobant (extension → profil → navigateur).
    pub parent: Option<CleElement>,
    /// Nom affichable. Peut contenir une donnée personnelle (nom de profil) :
    /// ne jamais le journaliser.
    pub libelle: String,
    pub attributs: BTreeMap<String, Valeur>,
    /// Noms des attributs dont un changement est significatif (VIG-51).
    pub attributs_suivis: BTreeSet<String>,
    pub verdict: Verdict,
    pub motifs: Vec<Motif>,
}

impl Element {
    pub fn nouveau(cle: CleElement, genre: Genre, libelle: impl Into<String>) -> Self {
        Self {
            cle,
            genre,
            parent: None,
            libelle: libelle.into(),
            attributs: BTreeMap::new(),
            attributs_suivis: BTreeSet::new(),
            verdict: Verdict::NonEvalue,
            motifs: Vec::new(),
        }
    }

    pub fn avec_parent(mut self, parent: &CleElement) -> Self {
        self.parent = Some(parent.clone());
        self
    }

    /// Ajoute un attribut informatif (non suivi).
    pub fn attribut(mut self, nom: &str, valeur: impl Into<Valeur>) -> Self {
        self.attributs.insert(nom.to_owned(), valeur.into());
        self
    }

    /// Ajoute un attribut dont tout changement entre deux scans compte.
    pub fn attribut_suivi(mut self, nom: &str, valeur: impl Into<Valeur>) -> Self {
        self.attributs_suivis.insert(nom.to_owned());
        self.attribut(nom, valeur)
    }

    pub fn valeur(&self, nom: &str) -> Option<&Valeur> {
        self.attributs.get(nom)
    }

    pub fn texte(&self, nom: &str) -> Option<&str> {
        match self.attributs.get(nom) {
            Some(Valeur::Texte(t)) => Some(t),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cle_echappe_les_separateurs() {
        let a = CleElement::nouvelle(Genre::ProfilNavigateur, &["a/b", "c"]);
        let b = CleElement::nouvelle(Genre::ProfilNavigateur, &["a", "b/c"]);
        assert_ne!(a, b);
        assert_eq!(a.as_str(), "profil:a%2Fb/c");
        let c = CleElement::nouvelle(Genre::Navigateur, &["50%"]);
        assert_eq!(c.as_str(), "navigateur:50%25");
    }

    #[test]
    fn attributs_suivis_et_informatifs() {
        let cle = CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Default", "abc"]);
        let e = Element::nouveau(cle, Genre::ExtensionChromium, "Test")
            .attribut_suivi("version", "1.0")
            .attribut("chemin", "%LOCALAPPDATA%\\x");
        assert!(e.attributs_suivis.contains("version"));
        assert!(!e.attributs_suivis.contains("chemin"));
        assert_eq!(e.texte("version"), Some("1.0"));
        assert_eq!(e.verdict, Verdict::NonEvalue);
    }

    #[test]
    fn serialisation_deterministe() {
        let cle = CleElement::nouvelle(Genre::Navigateur, &["chrome"]);
        let e1 = Element::nouveau(cle.clone(), Genre::Navigateur, "Chrome")
            .attribut("b", true)
            .attribut("a", "x");
        let e2 = Element::nouveau(cle, Genre::Navigateur, "Chrome")
            .attribut("a", "x")
            .attribut("b", true);
        let j1 = serde_json::to_string(&e1).unwrap_or_default();
        let j2 = serde_json::to_string(&e2).unwrap_or_default();
        assert_eq!(j1, j2);
        assert!(!j1.is_empty());
    }

    #[test]
    fn noms_des_verdicts() {
        let j = serde_json::to_string(&[
            Verdict::Ok,
            Verdict::AVerifier,
            Verdict::ARetirer,
            Verdict::NonEvalue,
        ])
        .unwrap_or_default();
        assert_eq!(j, r#"["ok","aVerifier","aRetirer","nonEvalue"]"#);
    }
}
