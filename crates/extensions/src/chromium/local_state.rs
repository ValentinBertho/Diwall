//! `User Data\Local State` : noms d'affichage des profils.

use std::collections::BTreeMap;

use serde_json::Value;

/// Dossier de profil → nom d'affichage, d'après `profile.info_cache`.
/// Un format inattendu donne simplement une table vide.
pub fn noms_des_profils(local_state: &Value) -> BTreeMap<String, String> {
    local_state
        .pointer("/profile/info_cache")
        .and_then(Value::as_object)
        .map(|cache| {
            cache
                .iter()
                .map(|(dossier, info)| {
                    let nom = info
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or_default()
                        .to_owned();
                    (dossier.clone(), nom)
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn lit_info_cache() {
        let v = json!({"profile": {"info_cache": {
            "Default": {"name": "Personne 1"},
            "Profile 2": {"name": 42},
            "Profile 3": {}
        }}});
        let n = noms_des_profils(&v);
        assert_eq!(n.get("Default").map(String::as_str), Some("Personne 1"));
        assert_eq!(n.get("Profile 2").map(String::as_str), Some(""));
        assert_eq!(n.len(), 3);
    }

    #[test]
    fn format_inattendu() {
        assert!(noms_des_profils(&json!([])).is_empty());
        assert!(noms_des_profils(&json!({"profile": {"info_cache": "x"}})).is_empty());
    }
}
