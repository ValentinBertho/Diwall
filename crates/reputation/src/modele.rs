//! Contenu de la base (la « charge » signée).
//!
//! ```json
//! {
//!   "versionFormat": 1,
//!   "revision": 1,
//!   "publieLe": "2026-12-11",
//!   "extensions": {
//!     "chromium": { "<id>": { "niveau": "malveillante", "source": "…", "depuis": "2026-11-02" } },
//!     "firefox":  { "<id>": { "niveau": "risquee", "source": "…" } }
//!   },
//!   "accesDistance": [ { "id": "anydesk", "nom": "AnyDesk", … } ],
//!   "cycleDeVie": { … table du module Version de Windows … }
//! }
//! ```
//!
//! Les champs inconnus sont ignorés (une révision peut ajouter des
//! informations sans changer de format) ; un `versionFormat` plus récent est
//! refusé. La validation est stricte sur ce que les modules utilisent : un
//! identifiant d'extension mal formé ou une date invalide rendent la base
//! entière inutilisable, car ils trahissent une erreur de publication.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::enveloppe::ErreurBase;

/// Version du format de la charge comprise par ce code.
pub const VERSION_FORMAT: u32 = 1;

/// Niveau de réputation d'une extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Niveau {
    /// Signalée comme malveillante : « À retirer ».
    Malveillante,
    /// Comportement douteux (publicité injectée, collecte excessive…) :
    /// « À vérifier ».
    Risquee,
    /// Connue et saine : n'influence pas le verdict.
    Saine,
}

/// Raison donnée par la source, dans une liste fermée : le texte affiché est
/// celui de l'interface, jamais celui de la source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Raison {
    Malveillant,
    Espion,
    RechercheDetournee,
    LogicielsAjoutes,
    Publicitaire,
    Indesirable,
    Faille,
    Suspecte,
}

impl Raison {
    /// Code stable, celui de la base : contrat avec l'interface.
    pub fn code(self) -> &'static str {
        match self {
            Raison::Malveillant => "malveillant",
            Raison::Espion => "espion",
            Raison::RechercheDetournee => "rechercheDetournee",
            Raison::LogicielsAjoutes => "logicielsAjoutes",
            Raison::Publicitaire => "publicitaire",
            Raison::Indesirable => "indesirable",
            Raison::Faille => "faille",
            Raison::Suspecte => "suspecte",
        }
    }
}

/// Une raison ajoutée plus tard à la liste ne doit pas rendre la base
/// illisible pour cette version : elle compte comme absente.
fn raison_connue<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Raison>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).ok())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntreeExtension {
    pub niveau: Niveau,
    /// Origine du signalement (éditeur de sécurité, annonce de la boutique…),
    /// affichée à l'utilisateur.
    pub source: String,
    /// Date du signalement (AAAA-MM-JJ), informative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depuis: Option<String>,
    /// La source signale l'extension sans dire ce qu'elle fait (« Policy
    /// Violation », raison inconnue) : l'interface ne lui reproche alors
    /// aucun comportement précis. Ignoré jusqu'à la version 0.1.8.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sans_raison: bool,
    /// Raison donnée par `source`. Ignorée jusqu'à la version 0.3.0.
    #[serde(
        default,
        deserialize_with = "raison_connue",
        skip_serializing_if = "Option::is_none"
    )]
    pub raison: Option<Raison>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Extensions {
    #[serde(default)]
    pub chromium: BTreeMap<String, EntreeExtension>,
    #[serde(default)]
    pub firefox: BTreeMap<String, EntreeExtension>,
}

/// Outil d'accès à distance connu (catalogue pour le module E4).
///
/// Tous les motifs se comparent sans tenir compte de la casse. Un champ
/// vide veut dire « critère non connu », jamais « tout accepter ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OutilDistance {
    /// Identifiant stable (`anydesk`), utilisé dans les clés d'éléments.
    pub id: String,
    /// Nom affiché.
    pub nom: String,
    /// Composant de Windows (Assistance rapide…) : à signaler s'il est
    /// lancé, pas s'il est seulement présent.
    #[serde(default)]
    pub systeme: bool,
    /// Éditeurs attendus dans la signature Authenticode (sous-chaîne du
    /// nom du signataire).
    #[serde(default)]
    pub editeurs: Vec<String>,
    /// Un fichier signé par l'un de ces éditeurs est cet outil, quel que
    /// soit son nom. Ignoré par les versions 0.1.x.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub signataire_suffit: bool,
    /// Noms de fichiers exécutables (`anydesk.exe`), y compris portables.
    #[serde(default)]
    pub executables: Vec<String>,
    /// Préfixes de `DisplayName` dans les clés de désinstallation.
    #[serde(default)]
    pub desinstallation: Vec<String>,
    /// Préfixes de noms de services Windows (ScreenConnect ajoute à son nom
    /// un identifiant d'instance).
    #[serde(default)]
    pub services: Vec<String>,
    /// Certaines informations de l'entrée restent à confirmer sur de vrais
    /// postes : à utiliser comme indice, pas comme preuve.
    #[serde(default)]
    pub a_verifier: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fichier {
    version_format: u32,
    revision: u64,
    publie_le: String,
    #[serde(default)]
    extensions: Extensions,
    #[serde(default)]
    acces_distance: Vec<OutilDistance>,
    #[serde(default)]
    cycle_de_vie: Option<serde_json::Value>,
    #[serde(default)]
    derniere_version: Option<String>,
}

/// Famille de navigateur, pour la consultation des extensions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilleNavigateur {
    Chromium,
    Firefox,
}

/// Base validée.
#[derive(Debug, Clone, PartialEq)]
pub struct Base {
    revision: u64,
    publie_le: String,
    extensions: Extensions,
    acces_distance: Vec<OutilDistance>,
    cycle_de_vie: Option<serde_json::Value>,
    derniere_version: Option<Version>,
}

/// Version de Diwall : `X.Y.Z`, comparée nombre par nombre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    /// `None` si le texte n'est pas exactement `X.Y.Z`.
    pub fn lire(texte: &str) -> Option<Self> {
        let mut n = texte.split('.').map(|p| {
            (!p.is_empty() && p.bytes().all(|c| c.is_ascii_digit()))
                .then(|| p.parse().ok())
                .flatten()
        });
        let v = Self(n.next()??, n.next()??, n.next()??);
        n.next().is_none().then_some(v)
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// Date AAAA-MM-JJ plausible (contrôle de forme, pas de calendrier : le
/// module Version de Windows valide ses propres dates).
pub fn est_date(texte: &str) -> bool {
    let o = texte.as_bytes();
    o.len() == 10
        && o.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            _ => c.is_ascii_digit(),
        })
        && matches!(
            texte.get(5..7).and_then(|m| m.parse::<u8>().ok()),
            Some(1..=12)
        )
        && matches!(
            texte.get(8..10).and_then(|j| j.parse::<u8>().ok()),
            Some(1..=31)
        )
}

/// Identifiant d'extension Chromium : 32 lettres de `a` à `p`.
pub fn est_id_chromium(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|c| (b'a'..=b'p').contains(&c))
}

/// Identifiant d'extension Firefox : non vide, sans espace ni caractère de
/// contrôle, 255 caractères au plus (`{uuid}` ou `nom@domaine`).
pub fn est_id_firefox(id: &str) -> bool {
    !id.is_empty()
        && id.chars().count() <= 255
        && !id.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn erreur(d: impl Into<String>) -> ErreurBase {
    ErreurBase::Contenu(d.into())
}

impl Base {
    /// Lit et valide une charge (JSON de la base, hors enveloppe).
    pub fn depuis_json(texte: &str) -> Result<Self, ErreurBase> {
        let f: Fichier = serde_json::from_str(texte).map_err(|e| erreur(e.to_string()))?;
        if f.version_format > VERSION_FORMAT {
            return Err(ErreurBase::FormatRecent(f.version_format));
        }
        if f.version_format != VERSION_FORMAT {
            return Err(erreur(format!("format {} inconnu", f.version_format)));
        }
        if !est_date(&f.publie_le) {
            return Err(erreur(format!(
                "date de publication invalide : {}",
                f.publie_le
            )));
        }
        let entrees = |famille: &str,
                       m: &BTreeMap<String, EntreeExtension>,
                       valide: fn(&str) -> bool|
         -> Result<(), ErreurBase> {
            for (id, e) in m {
                if !valide(id) {
                    return Err(erreur(format!("identifiant {famille} invalide : {id}")));
                }
                if e.source.trim().is_empty() {
                    return Err(erreur(format!("source vide pour {id}")));
                }
                if let Some(d) = &e.depuis
                    && !est_date(d)
                {
                    return Err(erreur(format!("date invalide pour {id} : {d}")));
                }
            }
            Ok(())
        };
        entrees("chromium", &f.extensions.chromium, est_id_chromium)?;
        entrees("firefox", &f.extensions.firefox, est_id_firefox)?;
        let mut ids = std::collections::BTreeSet::new();
        for o in &f.acces_distance {
            let id_valide = !o.id.is_empty()
                && o.id
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-');
            if !id_valide {
                return Err(erreur(format!("identifiant d'outil invalide : {}", o.id)));
            }
            if !ids.insert(o.id.as_str()) {
                return Err(erreur(format!("outil {} en double", o.id)));
            }
            if o.nom.trim().is_empty() {
                return Err(erreur(format!("outil {} sans nom", o.id)));
            }
        }
        if let Some(c) = &f.cycle_de_vie
            && !c.is_object()
        {
            return Err(erreur("cycleDeVie n'est pas un objet"));
        }
        let derniere_version = match &f.derniere_version {
            Some(v) => Some(
                Version::lire(v)
                    .ok_or_else(|| erreur(format!("dernière version invalide : {v}")))?,
            ),
            None => None,
        };
        // Identifiants Chromium normalisés : la comparaison se fait en
        // minuscules, comme les dossiers d'extensions.
        Ok(Self {
            revision: f.revision,
            publie_le: f.publie_le,
            extensions: f.extensions,
            acces_distance: f.acces_distance,
            cycle_de_vie: f.cycle_de_vie,
            derniere_version,
        })
    }

    /// Base vide de dernier recours (révision 0), si même la copie
    /// embarquée est inutilisable : les verdicts se replient alors sur les
    /// règles de permissions seules.
    pub fn vide() -> Self {
        Self {
            revision: 0,
            publie_le: String::new(),
            extensions: Extensions::default(),
            acces_distance: Vec::new(),
            cycle_de_vie: None,
            derniere_version: None,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Date de publication (AAAA-MM-JJ) ; vide pour [`Base::vide`].
    pub fn publie_le(&self) -> &str {
        &self.publie_le
    }

    /// Réputation d'une extension, si la base la connaît. Chromium :
    /// identifiant comparé en minuscules ; Firefox : comparaison exacte.
    pub fn extension(&self, famille: FamilleNavigateur, id: &str) -> Option<&EntreeExtension> {
        match famille {
            FamilleNavigateur::Chromium => self
                .extensions
                .chromium
                .get(&id.trim().to_ascii_lowercase()),
            FamilleNavigateur::Firefox => self.extensions.firefox.get(id.trim()),
        }
    }

    /// Nombre d'extensions connues (toutes familles).
    pub fn nombre_extensions(&self) -> usize {
        self.extensions.chromium.len() + self.extensions.firefox.len()
    }

    /// Catalogue des outils d'accès à distance (module E4).
    pub fn acces_distance(&self) -> &[OutilDistance] {
        &self.acces_distance
    }

    /// Table de cycle de vie de Windows, au format du module Version de
    /// Windows (`crates/version_windows/src/cycle-de-vie.json`), que ce
    /// module valide lui-même.
    pub fn cycle_de_vie(&self) -> Option<&serde_json::Value> {
        self.cycle_de_vie.as_ref()
    }

    /// Dernière version de Diwall publiée quand la base a été signée.
    /// Absente des bases antérieures à la révision 7.
    pub fn derniere_version(&self) -> Option<Version> {
        self.derniere_version
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn charge(extensions: &str) -> String {
        format!(
            r#"{{"versionFormat":1,"revision":3,"publieLe":"2026-12-11","extensions":{extensions}}}"#
        )
    }

    #[test]
    fn dates() {
        assert!(est_date("2026-12-11"));
        for d in [
            "2026-13-01",
            "2026-00-10",
            "26-12-11",
            "2026/12/11",
            "2026-12-32",
            "",
        ] {
            assert!(!est_date(d), "{d}");
        }
    }

    #[test]
    fn versions() {
        let v = |t: &str| Version::lire(t);
        assert!(v("0.10.0") > v("0.9.12"));
        assert_eq!(v("1.2.3").map(|x| x.to_string()).as_deref(), Some("1.2.3"));
        for t in [
            "",
            "1.2",
            "1.2.3.4",
            "v1.2.3",
            "1.2.+3",
            "1..3",
            "1.2.99999999999",
        ] {
            assert_eq!(v(t), None, "{t}");
        }
        let base = |d: &str| {
            Base::depuis_json(&format!(
                r#"{{"versionFormat":1,"revision":3,"publieLe":"2026-12-11"{d}}}"#
            ))
        };
        assert_eq!(base("").unwrap().derniere_version(), None);
        assert_eq!(
            base(r#","derniereVersion":"0.2.0""#)
                .unwrap()
                .derniere_version(),
            v("0.2.0")
        );
        assert!(base(r#","derniereVersion":"bientôt""#).is_err());
    }

    #[test]
    fn identifiants() {
        assert!(est_id_chromium("abcdefghijklmnopabcdefghijklmnop"));
        assert!(!est_id_chromium("abcdefghijklmnopabcdefghijklmnoz"));
        assert!(!est_id_chromium("abc"));
        assert!(est_id_firefox("{c2c003ee-bd69-42a2-b0e9-6f34222cb046}"));
        assert!(est_id_firefox("uBlock0@raymondhill.net"));
        assert!(!est_id_firefox("a b"));
        assert!(!est_id_firefox(""));
    }

    #[test]
    fn consultation() {
        let b = Base::depuis_json(&charge(
            r#"{"chromium":{"abcdefghijklmnopabcdefghijklmnop":{"niveau":"malveillante","source":"TEST","depuis":"2026-01-02"}},
               "firefox":{"x@test":{"niveau":"risquee","source":"TEST"}}}"#,
        ))
        .unwrap();
        assert_eq!(b.revision(), 3);
        assert_eq!(
            b.extension(
                FamilleNavigateur::Chromium,
                "ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP"
            )
            .map(|e| e.niveau),
            Some(Niveau::Malveillante)
        );
        assert_eq!(
            b.extension(FamilleNavigateur::Firefox, "x@test")
                .map(|e| e.niveau),
            Some(Niveau::Risquee)
        );
        assert!(b.extension(FamilleNavigateur::Firefox, "X@TEST").is_none());
        assert_eq!(b.nombre_extensions(), 2);
    }

    #[test]
    fn refus() {
        let cas = [
            charge(r#"{"chromium":{"zzz":{"niveau":"saine","source":"x"}}}"#),
            charge(r#"{"chromium":{"abcdefghijklmnopabcdefghijklmnop":{"niveau":"saine","source":" "}}}"#),
            charge(r#"{"chromium":{"abcdefghijklmnopabcdefghijklmnop":{"niveau":"inconnu","source":"x"}}}"#),
            charge(r#"{"firefox":{"a@b":{"niveau":"saine","source":"x","depuis":"hier"}}}"#),
            r#"{"versionFormat":1,"revision":1,"publieLe":"demain"}"#.to_owned(),
            r#"{"versionFormat":0,"revision":1,"publieLe":"2026-01-01"}"#.to_owned(),
            r#"{"versionFormat":1,"revision":-1,"publieLe":"2026-01-01"}"#.to_owned(),
            r#"{"versionFormat":1,"revision":1,"publieLe":"2026-01-01","cycleDeVie":[]}"#.to_owned(),
            r#"{"versionFormat":1,"revision":1,"publieLe":"2026-01-01","accesDistance":[{"id":"A b","nom":"x"}]}"#.to_owned(),
            r#"{"versionFormat":1,"revision":1,"publieLe":"2026-01-01","accesDistance":[{"id":"a","nom":"x"},{"id":"a","nom":"y"}]}"#.to_owned(),
        ];
        for c in cas {
            assert!(
                matches!(Base::depuis_json(&c), Err(ErreurBase::Contenu(_))),
                "{c}"
            );
        }
        assert_eq!(
            Base::depuis_json(r#"{"versionFormat":2,"revision":1,"publieLe":"2026-01-01"}"#),
            Err(ErreurBase::FormatRecent(2))
        );
    }

    #[test]
    fn raison_dans_une_liste_fermee() {
        let raison = |champ: &str| {
            let b = Base::depuis_json(&charge(&format!(
                r#"{{"chromium":{{"abcdefghijklmnopabcdefghijklmnop":{{"niveau":"risquee","source":"x"{champ}}}}}}}"#
            )))
            .unwrap();
            b.extension(
                FamilleNavigateur::Chromium,
                "abcdefghijklmnopabcdefghijklmnop",
            )
            .unwrap()
            .raison
        };
        assert_eq!(raison(""), None);
        assert_eq!(raison(r#","raison":"espion""#), Some(Raison::Espion));
        // Raison d'une version future : la base reste lisible.
        assert_eq!(raison(r#","raison":"future""#), None);
        assert_eq!(raison(r#","raison":{"x":1}"#), None);
        // Le code est bien celui écrit dans la base.
        for r in [
            Raison::Malveillant,
            Raison::Espion,
            Raison::RechercheDetournee,
            Raison::LogicielsAjoutes,
            Raison::Publicitaire,
            Raison::Indesirable,
            Raison::Faille,
            Raison::Suspecte,
        ] {
            assert_eq!(serde_json::to_value(r).unwrap(), r.code());
        }
    }

    #[test]
    fn champs_inconnus_ignores() {
        let b = Base::depuis_json(
            r#"{"versionFormat":1,"revision":1,"publieLe":"2026-01-01","nouveau":{"x":1},
                "accesDistance":[{"id":"outil","nom":"Outil","futur":true}]}"#,
        )
        .unwrap();
        assert_eq!(b.acces_distance().len(), 1);
        assert!(b.cycle_de_vie().is_none());
    }
}
