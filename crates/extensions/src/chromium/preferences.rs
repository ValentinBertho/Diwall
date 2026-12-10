//! `Preferences` et `Secure Preferences` d'un profil Chromium : état et
//! origine des extensions (VIG-11).
//!
//! **Lecture seule absolue** : ces fichiers sont protégés par une empreinte
//! (MAC) ; les modifier ferait réinitialiser les réglages par le navigateur.
//! Ce module ne fait que décoder du JSON déjà lu.
//!
//! Selon la version et la plateforme, Chromium range `extensions.settings`
//! dans l'un ou l'autre fichier, parfois en partie dans chacun. On fusionne
//! champ par champ, `Secure Preferences` l'emportant.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

/// Valeurs de `location` (énumération `ManifestLocation` de Chromium).
pub mod emplacement {
    pub const INTERNE: i64 = 1;
    pub const PREF_EXTERNE: i64 = 2;
    pub const REGISTRE_EXTERNE: i64 = 3;
    pub const NON_EMPAQUETEE: i64 = 4;
    pub const COMPOSANT: i64 = 5;
    pub const PREF_EXTERNE_TELECHARGEMENT: i64 = 6;
    pub const STRATEGIE_TELECHARGEMENT: i64 = 7;
    pub const LIGNE_DE_COMMANDE: i64 = 8;
    pub const STRATEGIE: i64 = 9;
    pub const COMPOSANT_EXTERNE: i64 = 10;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatActivation {
    Activee,
    Desactivee,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reglage {
    pub location: Option<i64>,
    /// Chemin de l'extension : relatif au dossier `Extensions` du profil
    /// (installée) ou absolu (mode développeur).
    pub chemin: Option<String>,
    pub etat: EtatActivation,
    /// Codes numériques de `disable_reasons` (bits si entier, liste sinon).
    pub raisons_desactivation: BTreeSet<i64>,
    pub depuis_store: Option<bool>,
    /// Hôtes effectivement accordés (`active_permissions`, à défaut
    /// `granted_permissions`). `None` si l'information est absente.
    pub hotes_accordes: Option<BTreeSet<String>>,
    pub permissions_accordees: Option<BTreeSet<String>>,
    /// L'utilisateur a choisi de restreindre l'accès aux sites.
    pub acces_sites_restreint: Option<bool>,
    /// Manifest recopié dans les préférences par certaines versions.
    pub manifest: Option<Value>,
}

fn settings(prefs: &Value) -> Option<&Map<String, Value>> {
    prefs
        .pointer("/extensions/settings")
        .and_then(Value::as_object)
}

/// Fusionne les `extensions.settings` des deux fichiers (objets JSON bruts).
pub fn fusionner(
    preferences: Option<&Value>,
    securisees: Option<&Value>,
) -> BTreeMap<String, Map<String, Value>> {
    let mut res: BTreeMap<String, Map<String, Value>> = BTreeMap::new();
    for source in [preferences, securisees].into_iter().flatten() {
        let Some(s) = settings(source) else { continue };
        for (id, reglage) in s {
            if let Value::Object(champs) = reglage {
                let cible = res.entry(id.clone()).or_default();
                for (k, v) in champs {
                    cible.insert(k.clone(), v.clone());
                }
            }
        }
    }
    res
}

fn chaines(v: Option<&Value>) -> BTreeSet<String> {
    match v {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| match x {
                Value::String(s) => Some(s.clone()),
                // ex. {"fileSystem": [...]}
                Value::Object(o) => o.keys().next().cloned(),
                _ => None,
            })
            .collect(),
        _ => BTreeSet::new(),
    }
}

fn raisons(v: Option<&Value>) -> BTreeSet<i64> {
    match v {
        Some(Value::Number(n)) => {
            let bits = n.as_i64().unwrap_or(0);
            (0..63)
                .map(|i| 1i64 << i)
                .filter(|b| bits & b != 0)
                .collect()
        }
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_i64)
            .filter(|r| *r != 0)
            .collect(),
        _ => BTreeSet::new(),
    }
}

/// Décode le réglage fusionné d'une extension.
pub fn analyser(champs: &Map<String, Value>) -> Reglage {
    let raisons_desactivation = raisons(champs.get("disable_reasons"));
    // Chromium récent : une extension active n'a ni `state` ni
    // `disable_reasons`. Ancien format : `state` 0 = désactivée.
    let etat = if !raisons_desactivation.is_empty()
        || champs.get("state").and_then(Value::as_i64) == Some(0)
    {
        EtatActivation::Desactivee
    } else {
        EtatActivation::Activee
    };

    let accordees = champs
        .get("active_permissions")
        .or_else(|| champs.get("granted_permissions"))
        .filter(|v| v.is_object());
    let (hotes_accordes, permissions_accordees) = match accordees {
        Some(p) => {
            let mut hotes = chaines(p.get("explicit_host"));
            hotes.extend(chaines(p.get("scriptable_host")));
            let mut api = chaines(p.get("api"));
            api.extend(chaines(p.get("manifest_permissions")));
            (Some(hotes), Some(api))
        }
        None => (None, None),
    };

    Reglage {
        location: champs.get("location").and_then(Value::as_i64),
        chemin: champs
            .get("path")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned),
        etat,
        raisons_desactivation,
        depuis_store: champs.get("from_webstore").and_then(Value::as_bool),
        hotes_accordes,
        permissions_accordees,
        acces_sites_restreint: champs
            .get("withholding_permissions")
            .and_then(Value::as_bool),
        manifest: champs.get("manifest").filter(|m| m.is_object()).cloned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn un(v: Value) -> Reglage {
        analyser(v.as_object().unwrap_or(&Map::new()))
    }

    #[test]
    fn etat_active_par_defaut() {
        assert_eq!(un(json!({"location": 1})).etat, EtatActivation::Activee);
        assert_eq!(un(json!({"state": 1})).etat, EtatActivation::Activee);
    }

    #[test]
    fn desactivee_ancien_et_nouveau_format() {
        assert_eq!(un(json!({"state": 0})).etat, EtatActivation::Desactivee);
        let r = un(json!({"disable_reasons": 5}));
        assert_eq!(r.etat, EtatActivation::Desactivee);
        assert_eq!(r.raisons_desactivation, [1, 4].into());
        let r = un(json!({"disable_reasons": [1, 0]}));
        assert_eq!(r.raisons_desactivation, [1].into());
        assert_eq!(
            un(json!({"disable_reasons": 0})).etat,
            EtatActivation::Activee
        );
        assert_eq!(
            un(json!({"disable_reasons": []})).etat,
            EtatActivation::Activee
        );
    }

    #[test]
    fn permissions_accordees() {
        let r = un(json!({
            "granted_permissions": {"api": ["tabs"], "explicit_host": ["https://a/*"]},
            "active_permissions": {"api": ["storage", {"socket": []}], "explicit_host": ["<all_urls>"], "scriptable_host": ["*://b/*"]}
        }));
        assert_eq!(
            r.hotes_accordes,
            Some(["*://b/*", "<all_urls>"].map(String::from).into())
        );
        assert_eq!(
            r.permissions_accordees,
            Some(["socket", "storage"].map(String::from).into())
        );
        assert_eq!(un(json!({})).hotes_accordes, None);
    }

    #[test]
    fn fusion_secure_prioritaire() {
        let p = json!({"extensions": {"settings": {
            "a": {"location": 1, "path": "a/1.0_0", "state": 1},
            "b": {"location": 4}
        }}});
        let s = json!({"extensions": {"settings": {
            "a": {"state": 0},
            "c": {"location": 7},
            "d": "pas un objet"
        }}});
        let f = fusionner(Some(&p), Some(&s));
        assert_eq!(f.keys().collect::<Vec<_>>(), ["a", "b", "c"]);
        let a = analyser(&f["a"]);
        assert_eq!(a.etat, EtatActivation::Desactivee);
        assert_eq!(a.chemin.as_deref(), Some("a/1.0_0"));
        assert!(fusionner(None, Some(&json!([]))).is_empty());
    }
}
