//! Résolution des noms localisés `__MSG_cle__` (VIG-11).
//!
//! Chromium cherche `_locales/<langue>/messages.json`. On essaie, dans
//! l'ordre : `fr`, `fr_FR`, la `default_locale` du manifest, `en`, `en_US`.
//! Les clés de messages sont insensibles à la casse.

use std::path::Path;

use serde_json::Value;

use crate::fichiers::{self, ProblemeFichier};

/// Langues essayées avant et après la `default_locale`.
const AVANT: &[&str] = &["fr", "fr_FR"];
const APRES: &[&str] = &["en", "en_US"];

/// Clé de message si `texte` est de la forme `__MSG_cle__`.
pub fn cle_message(texte: &str) -> Option<&str> {
    texte
        .strip_prefix("__MSG_")
        .and_then(|r| r.strip_suffix("__"))
        .filter(|c| !c.is_empty())
}

/// Cherche `cle` dans un `messages.json` déjà décodé.
pub fn message(messages: &Value, cle: &str) -> Option<String> {
    messages.as_object()?.iter().find_map(|(k, v)| {
        if k.eq_ignore_ascii_case(cle) {
            v.get("message")
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|m| !m.is_empty())
                .map(str::to_owned)
        } else {
            None
        }
    })
}

/// Issue de la résolution d'un nom.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NomResolu {
    pub nom: Option<String>,
    /// Fichiers `messages.json` présents mais illisibles ou corrompus.
    pub problemes: Vec<(std::path::PathBuf, ProblemeFichier)>,
}

/// Résout `nom_brut` pour l'extension située dans `dossier_extension`.
/// Un nom qui n'est pas `__MSG_…__` est rendu tel quel.
pub fn resoudre(
    nom_brut: &str,
    dossier_extension: &Path,
    default_locale: Option<&str>,
) -> NomResolu {
    let Some(cle) = cle_message(nom_brut) else {
        return NomResolu {
            nom: Some(nom_brut.to_owned()),
            problemes: Vec::new(),
        };
    };
    let mut langues: Vec<&str> = AVANT.to_vec();
    langues.extend(default_locale);
    langues.extend(APRES);

    let mut problemes = Vec::new();
    let mut deja = Vec::new();
    for langue in langues {
        // La langue vient du manifest : on refuse tout ce qui pourrait sortir
        // du dossier `_locales`.
        if deja.contains(&langue)
            || langue.is_empty()
            || !langue
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            continue;
        }
        deja.push(langue);
        let chemin = dossier_extension
            .join("_locales")
            .join(langue)
            .join("messages.json");
        match fichiers::lire_json(&chemin) {
            Ok(messages) => {
                if let Some(nom) = message(&messages, cle) {
                    return NomResolu {
                        nom: Some(nom),
                        problemes,
                    };
                }
            }
            Err(ProblemeFichier::Absent) => {}
            Err(p) => problemes.push((chemin, p)),
        }
    }
    NomResolu {
        nom: None,
        problemes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn cles() {
        assert_eq!(cle_message("__MSG_appName__"), Some("appName"));
        assert_eq!(cle_message("__MSG___"), None);
        assert_eq!(cle_message("Nom normal"), None);
    }

    #[test]
    fn message_insensible_a_la_casse() {
        let m = json!({"APPNAME": {"message": "Bloqueur"}, "vide": {"message": " "}});
        assert_eq!(message(&m, "appName").as_deref(), Some("Bloqueur"));
        assert_eq!(message(&m, "vide"), None);
        assert_eq!(message(&json!([]), "x"), None);
    }

    #[test]
    fn nom_non_localise_rendu_tel_quel() {
        let r = resoudre("Mon extension", Path::new("/inexistant"), None);
        assert_eq!(r.nom.as_deref(), Some("Mon extension"));
    }

    #[test]
    fn langue_hostile_ignoree() {
        let r = resoudre("__MSG_x__", Path::new("/inexistant"), Some("../../etc"));
        assert_eq!(r.nom, None);
        assert!(r.problemes.is_empty());
    }
}
