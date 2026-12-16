//! `manifest.json` d'une extension Chromium (EXT-03, EXT-04).
//!
//! On distingue :
//! - les **permissions d'API** (`tabs`, `cookies`…) ;
//! - les **hôtes déclarés** : motifs d'URL dans `permissions` (MV2),
//!   `host_permissions` (MV3) et `content_scripts[].matches` ;
//! - les permissions et hôtes **optionnels**, demandés plus tard à l'usage.
//!
//! Un champ absent ou d'un type inattendu est ignoré : le manifest d'une
//! extension est une donnée non fiable.

use std::collections::BTreeSet;

use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Manifest {
    /// Nom tel qu'écrit, éventuellement `__MSG_cle__`.
    pub nom: Option<String>,
    pub version: Option<String>,
    pub manifest_version: Option<i64>,
    pub default_locale: Option<String>,
    pub permissions: BTreeSet<String>,
    pub hotes: BTreeSet<String>,
    pub permissions_optionnelles: BTreeSet<String>,
    pub hotes_optionnels: BTreeSet<String>,
    pub url_mise_a_jour: Option<String>,
    /// Champ `author` quand c'est un texte (un objet ne porte qu'une
    /// adresse électronique, qu'on ne garde pas).
    pub auteur: Option<String>,
}

/// Motif d'URL (hôte) plutôt que nom de permission d'API ?
pub fn est_motif_hote(p: &str) -> bool {
    p == "<all_urls>" || p.contains("://")
}

fn texte(v: &Value, cle: &str) -> Option<String> {
    v.get(cle)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Répartit une liste de permissions entre API et hôtes. Une entrée objet
/// (ex. `{"fileSystem": ["write"]}`) compte par ses clés.
fn repartir(liste: Option<&Value>, api: &mut BTreeSet<String>, hotes: &mut BTreeSet<String>) {
    let Some(Value::Array(liste)) = liste else {
        return;
    };
    for p in liste {
        match p {
            Value::String(s) if est_motif_hote(s) => {
                hotes.insert(s.clone());
            }
            Value::String(s) if !s.trim().is_empty() => {
                api.insert(s.clone());
            }
            Value::Object(o) => api.extend(o.keys().cloned()),
            _ => {}
        }
    }
}

pub fn analyser(v: &Value) -> Manifest {
    let mut m = Manifest {
        nom: texte(v, "name"),
        version: texte(v, "version"),
        manifest_version: v.get("manifest_version").and_then(Value::as_i64),
        default_locale: texte(v, "default_locale"),
        url_mise_a_jour: texte(v, "update_url"),
        auteur: texte(v, "author"),
        ..Manifest::default()
    };
    repartir(v.get("permissions"), &mut m.permissions, &mut m.hotes);
    // MV3 : les hôtes sont séparés ; on les classe quand même par forme pour
    // ne pas perdre une permission d'API mal placée.
    repartir(v.get("host_permissions"), &mut m.permissions, &mut m.hotes);
    repartir(
        v.get("optional_permissions"),
        &mut m.permissions_optionnelles,
        &mut m.hotes_optionnels,
    );
    repartir(
        v.get("optional_host_permissions"),
        &mut m.permissions_optionnelles,
        &mut m.hotes_optionnels,
    );
    if let Some(Value::Array(scripts)) = v.get("content_scripts") {
        for s in scripts {
            if let Some(Value::Array(matches)) = s.get("matches") {
                m.hotes
                    .extend(matches.iter().filter_map(Value::as_str).map(str::to_owned));
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn auteur_texte_seulement() {
        assert_eq!(
            analyser(&json!({"author": " Éditeur SA "}))
                .auteur
                .as_deref(),
            Some("Éditeur SA")
        );
        // Objet : seulement une adresse électronique, non conservée.
        assert_eq!(
            analyser(&json!({"author": {"email": "a@b.fr"}})).auteur,
            None
        );
    }

    #[test]
    fn mv3() {
        let m = analyser(&json!({
            "manifest_version": 3,
            "name": "__MSG_appName__",
            "version": "1.2.3",
            "default_locale": "en",
            "permissions": ["storage", "tabs", "storage"],
            "host_permissions": ["https://*.example.com/*"],
            "optional_permissions": ["downloads"],
            "optional_host_permissions": ["<all_urls>"],
            "content_scripts": [{"matches": ["*://*.banque.fr/*"], "js": ["a.js"]}],
            "update_url": "https://clients2.google.com/service/update2/crx"
        }));
        assert_eq!(m.manifest_version, Some(3));
        assert_eq!(m.nom.as_deref(), Some("__MSG_appName__"));
        assert_eq!(m.permissions, ["storage", "tabs"].map(String::from).into());
        assert_eq!(
            m.hotes,
            ["*://*.banque.fr/*", "https://*.example.com/*"]
                .map(String::from)
                .into()
        );
        assert_eq!(
            m.permissions_optionnelles,
            ["downloads"].map(String::from).into()
        );
        assert_eq!(m.hotes_optionnels, ["<all_urls>"].map(String::from).into());
    }

    #[test]
    fn mv2_hotes_dans_permissions() {
        let m = analyser(&json!({
            "manifest_version": 2,
            "name": "Vieux",
            "version": "0.9",
            "permissions": ["<all_urls>", "webRequest", {"fileSystem": ["write"]}, 3, ""]
        }));
        assert_eq!(m.hotes, ["<all_urls>"].map(String::from).into());
        assert_eq!(
            m.permissions,
            ["fileSystem", "webRequest"].map(String::from).into()
        );
    }

    #[test]
    fn types_inattendus() {
        let m = analyser(
            &json!({"name": 5, "version": [], "permissions": "tabs", "content_scripts": {}}),
        );
        assert_eq!(m, Manifest::default());
        assert_eq!(analyser(&json!(null)), Manifest::default());
    }
}
