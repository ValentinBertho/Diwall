//! Analyse de `extensions.json` (base des modules complémentaires d'un
//! profil Firefox) et de `extension-preferences.json` (permissions
//! facultatives accordées). Fonctions pures : aucune E/S, aucune panique
//! sur une entrée arbitraire.
//!
//! Ce que Firefox écrit pour chaque module (`addons[]`) et qui nous sert :
//! `id`, `type`, `version`, `manifestVersion`, `defaultLocale.name`,
//! `locales[].{name, locales}`, `active`, `userDisabled`, `appDisabled`,
//! `softDisabled`, `embedderDisabled`, `blocklistState`, `location`,
//! `foreignInstall`, `signedState`, `installTelemetryInfo.source`,
//! `sourceURI`, `updateURL`, `path`, `userPermissions` et
//! `optionalPermissions` (`{permissions, origins}`), `requestedPermissions`.
//! Le XPI n'est jamais ouvert : ces champs suffisent (pas de lecteur zip).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::chromium::inventaire::est_absolu;
use crate::chromium::preferences::EtatActivation;
use crate::source::Source;

/// Emplacements des modules livrés avec Firefox (équivalents des composants
/// Chromium) : exclus de l'inventaire.
const EMPLACEMENTS_INTERNES: &[&str] = &[
    "app-builtin",
    "app-builtin-addons",
    "app-system-defaults",
    "app-system-addons",
];

/// Emplacements alimentés par un autre logiciel que Firefox (dossiers
/// partagés, registre, distribution) : source « externe ».
const EMPLACEMENTS_EXTERNES: &[&str] = &[
    "app-global",
    "app-system-share",
    "app-system-local",
    "app-system-user",
    "winreg-app-user",
    "winreg-app-global",
];

/// Adresses de téléchargement d'addons.mozilla.org.
const PREFIXES_AMO: &[&str] = &[
    "https://addons.mozilla.org/",
    "https://addons.cdn.mozilla.net/",
];

/// Valeurs de `signedState` (constantes `AddonManager.SIGNEDSTATE_*`).
pub mod signature {
    pub const INVALIDE: i64 = -2;
    pub const INCONNUE: i64 = -1;
    pub const ABSENTE: i64 = 0;
    pub const PRELIMINAIRE: i64 = 1;
    pub const SIGNEE: i64 = 2;
    pub const SYSTEME: i64 = 3;
    pub const PRIVILEGIEE: i64 = 4;

    /// Code affichable (`code.signature.<code>` côté interface).
    pub fn code(etat: Option<i64>) -> &'static str {
        match etat {
            Some(SIGNEE | PRELIMINAIRE) => "signee",
            Some(SYSTEME | PRIVILEGIEE) => "mozilla",
            Some(ABSENTE | INCONNUE) => "absente",
            Some(INVALIDE) => "invalide",
            _ => "inconnue",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionFirefox {
    pub id: String,
    /// Nom dans la langue la plus proche du français ; `None` si absent.
    pub nom: Option<String>,
    pub version: Option<String>,
    pub manifest_version: Option<i64>,
    /// `None` = information absente du fichier : permissions inconnues.
    pub permissions: Option<BTreeSet<String>>,
    pub hotes_declares: Option<BTreeSet<String>>,
    pub permissions_optionnelles: Option<BTreeSet<String>>,
    pub hotes_optionnels: Option<BTreeSet<String>>,
    /// Calculé par [`completer_hotes_accordes`].
    pub hotes_accordes: Option<BTreeSet<String>>,
    pub etat: Option<EtatActivation>,
    /// Drapeaux de désactivation présents (`userDisabled`, `appDisabled`,
    /// `softDisabled`, `embedderDisabled`, `blocklist`).
    pub raisons_desactivation: BTreeSet<String>,
    pub source: Source,
    pub signature: Option<i64>,
    /// Chemin tel qu'écrit par Firefox (XPI ou dossier).
    pub chemin: Option<String>,
    pub url_mise_a_jour: Option<String>,
    /// `defaultLocale.creator` : auteur déclaré.
    pub auteur: Option<String>,
    /// Date de première installation, `AAAA-MM-JJ`, si le navigateur la donne.
    pub date_installation: Option<String>,
}

/// Résultat de l'analyse d'un `extensions.json`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Analyse {
    pub extensions: Vec<ExtensionFirefox>,
    /// Entrées sans `id` texte ou qui ne sont pas des objets.
    pub entrees_invalides: usize,
}

fn texte(v: &Value, cle: &str) -> Option<String> {
    v.get(cle)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn booleen(v: &Value, cle: &str) -> Option<bool> {
    v.get(cle).and_then(Value::as_bool)
}

fn chaines(v: Option<&Value>) -> Option<BTreeSet<String>> {
    v?.as_array().map(|a| {
        a.iter()
            .filter_map(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect()
    })
}

/// `{permissions: [...], origins: [...]}` → (permissions, origines). Objet
/// absent ou d'un autre type : `(None, None)` ; clé absente dans un objet
/// présent : ensemble vide.
fn paire_permissions(v: Option<&Value>) -> (Option<BTreeSet<String>>, Option<BTreeSet<String>>) {
    match v {
        Some(o @ Value::Object(_)) => (
            Some(chaines(o.get("permissions")).unwrap_or_default()),
            Some(chaines(o.get("origins")).unwrap_or_default()),
        ),
        _ => (None, None),
    }
}

/// Nom localisé : `fr`, puis `fr-FR`, puis toute variante `fr-*`, puis
/// `defaultLocale.name`.
fn nom(addon: &Value) -> Option<String> {
    let locales = addon.get("locales").and_then(Value::as_array);
    let candidat = |accepte: &dyn Fn(&str) -> bool| {
        locales?.iter().find_map(|l| {
            let codes = l.get("locales")?.as_array()?;
            codes
                .iter()
                .filter_map(Value::as_str)
                .any(accepte)
                .then(|| texte(l, "name"))
                .flatten()
        })
    };
    candidat(&|c| c.eq_ignore_ascii_case("fr"))
        .or_else(|| candidat(&|c| c.eq_ignore_ascii_case("fr-FR")))
        .or_else(|| candidat(&|c| c.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("fr-"))))
        .or_else(|| addon.get("defaultLocale").and_then(|d| texte(d, "name")))
}

fn etat(addon: &Value, raisons: &BTreeSet<String>) -> Option<EtatActivation> {
    if !raisons.is_empty() {
        return Some(EtatActivation::Desactivee);
    }
    match booleen(addon, "active") {
        Some(true) => Some(EtatActivation::Activee),
        Some(false) => Some(EtatActivation::Desactivee),
        None => None,
    }
}

fn raisons(addon: &Value) -> BTreeSet<String> {
    let mut r: BTreeSet<String> = [
        "userDisabled",
        "appDisabled",
        "softDisabled",
        "embedderDisabled",
    ]
    .into_iter()
    .filter(|c| booleen(addon, c) == Some(true))
    .map(str::to_owned)
    .collect();
    // 2 = bloquée par Mozilla (liste de blocage stricte).
    if addon.get("blocklistState").and_then(Value::as_i64) == Some(2) {
        r.insert("blocklist".to_owned());
    }
    r
}

fn source(addon: &Value, id: &str, imposees: &BTreeSet<String>) -> Source {
    let telemetrie = addon
        .get("installTelemetryInfo")
        .and_then(|t| texte(t, "source"));
    let emplacement = texte(addon, "location");
    if imposees.contains(id) || telemetrie.as_deref() == Some("enterprise-policy") {
        return Source::Strategie;
    }
    if emplacement.as_deref() == Some("app-temporary")
        || telemetrie.as_deref() == Some("temporary-addon")
    {
        return Source::ModeDeveloppeur;
    }
    let signature = addon.get("signedState").and_then(Value::as_i64);
    if matches!(
        signature,
        Some(signature::ABSENTE | signature::INCONNUE | signature::INVALIDE)
    ) {
        return Source::ModeDeveloppeur;
    }
    if emplacement
        .as_deref()
        .is_some_and(|e| EMPLACEMENTS_EXTERNES.contains(&e))
        || booleen(addon, "foreignInstall") == Some(true)
        || telemetrie.as_deref() == Some("distribution")
    {
        return Source::Externe;
    }
    let depuis_amo =
        texte(addon, "sourceURI").is_some_and(|u| PREFIXES_AMO.iter().any(|p| u.starts_with(p)));
    if depuis_amo || matches!(telemetrie.as_deref(), Some("amo" | "disco")) {
        return Source::Store;
    }
    Source::Inconnue
}

/// Le module doit-il être inventorié ? Thèmes, langues, dictionnaires et
/// modules internes de Firefox sont exclus (questions ouvertes).
fn a_inventorier(addon: &Value) -> bool {
    let est_extension = match addon.get("type") {
        None | Some(Value::Null) => true,
        Some(t) => t.as_str() == Some("extension"),
    };
    let interne =
        texte(addon, "location").is_some_and(|e| EMPLACEMENTS_INTERNES.contains(&e.as_str()));
    est_extension && !interne
}

/// Analyse un `extensions.json` déjà décodé. `Err` si la structure de tête
/// n'est pas celle attendue (pas de tableau `addons`).
pub fn analyser(v: &Value, imposees: &BTreeSet<String>) -> Result<Analyse, String> {
    let addons = v
        .get("addons")
        .and_then(Value::as_array)
        .ok_or_else(|| "tableau « addons » absent".to_owned())?;
    let mut res = Analyse::default();
    for addon in addons {
        let Some(id) = addon.is_object().then(|| texte(addon, "id")).flatten() else {
            res.entrees_invalides += 1;
            continue;
        };
        if !a_inventorier(addon) {
            continue;
        }
        let (permissions, mut hotes_declares) = paire_permissions(addon.get("userPermissions"));
        // Manifest V3 : les hôtes peuvent n'apparaître que dans
        // `requestedPermissions` selon la version de Firefox.
        if let (_, Some(demandes)) = paire_permissions(addon.get("requestedPermissions")) {
            hotes_declares = Some(
                hotes_declares
                    .unwrap_or_default()
                    .into_iter()
                    .chain(demandes)
                    .collect(),
            );
        }
        let (permissions_optionnelles, hotes_optionnels) =
            paire_permissions(addon.get("optionalPermissions"));
        let raisons = raisons(addon);
        res.extensions.push(ExtensionFirefox {
            nom: nom(addon),
            version: texte(addon, "version"),
            manifest_version: addon.get("manifestVersion").and_then(Value::as_i64),
            permissions,
            hotes_declares,
            permissions_optionnelles,
            hotes_optionnels,
            hotes_accordes: None,
            etat: etat(addon, &raisons),
            raisons_desactivation: raisons,
            source: source(addon, &id, imposees),
            signature: addon.get("signedState").and_then(Value::as_i64),
            // Un chemin relatif n'a pas de sens ici (source non fiable).
            chemin: texte(addon, "path").filter(|c| est_absolu(c)),
            url_mise_a_jour: texte(addon, "updateURL"),
            auteur: addon.get("defaultLocale").and_then(|d| texte(d, "creator")),
            date_installation: addon
                .get("installDate")
                .and_then(Value::as_u64)
                .and_then(|ms| noyau::date_plausible(ms / 1000)),
            id,
        });
    }
    Ok(res)
}

/// Origines facultatives accordées, par ID, lues dans
/// `extension-preferences.json` (`{ "<id>": { "permissions": [...],
/// "origins": [...] } }`). Les entrées mal formées sont ignorées.
pub fn origines_accordees(v: &Value) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let o = v
        .as_object()
        .ok_or_else(|| "objet attendu à la racine".to_owned())?;
    Ok(o.iter()
        .filter_map(|(id, p)| Some((id.clone(), chaines(p.get("origins"))?)))
        .collect())
}

/// Hôtes effectivement accordés.
///
/// - Manifest V2 : les hôtes demandés sont accordés à l'installation, plus
///   les origines facultatives accordées ensuite.
/// - Manifest V3 : l'utilisateur peut retirer l'accès aux sites ; seules les
///   origines enregistrées dans `extension-preferences.json` comptent. Sans
///   ce fichier lisible, l'information est inconnue.
///
/// `accordees` vaut `None` si `extension-preferences.json` est illisible ;
/// un fichier absent équivaut à « rien d'accordé en plus ».
pub fn completer_hotes_accordes(
    e: &mut ExtensionFirefox,
    accordees: Option<&BTreeMap<String, BTreeSet<String>>>,
) {
    let en_plus = accordees.map(|m| m.get(&e.id).cloned().unwrap_or_default());
    e.hotes_accordes = match (e.manifest_version, en_plus) {
        (Some(3), Some(plus)) => Some(plus),
        (Some(3), None) => None,
        (_, plus) => e
            .hotes_declares
            .as_ref()
            .map(|d| d.iter().cloned().chain(plus.unwrap_or_default()).collect()),
    };
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn une(addon: Value) -> Option<ExtensionFirefox> {
        analyser(&json!({ "addons": [addon] }), &BTreeSet::new())
            .ok()?
            .extensions
            .into_iter()
            .next()
    }

    #[test]
    fn structure_inattendue() {
        assert!(analyser(&json!({}), &BTreeSet::new()).is_err());
        assert!(analyser(&json!({ "addons": {} }), &BTreeSet::new()).is_err());
        let a = analyser(&json!({ "addons": [1, {"id": 2}, {}] }), &BTreeSet::new());
        assert_eq!(a.map(|a| a.entrees_invalides), Ok(3));
    }

    #[test]
    fn exclusions() {
        assert!(une(json!({"id": "t@x", "type": "theme"})).is_none());
        assert!(une(json!({"id": "d@x", "type": "dictionary"})).is_none());
        assert!(
            une(json!({"id": "b@x", "type": "extension", "location": "app-builtin"})).is_none()
        );
        assert!(une(json!({"id": "s@x", "location": "app-system-defaults"})).is_none());
        assert!(une(json!({"id": "e@x"})).is_some());
    }

    #[test]
    fn nom_localise() {
        let e = une(json!({
            "id": "a@x",
            "defaultLocale": {"name": "Ad blocker"},
            "locales": [
                {"name": "Werbeblocker", "locales": ["de"]},
                {"name": "Bloqueur (Canada)", "locales": ["fr-CA"]},
                {"name": "Bloqueur", "locales": ["FR", "fr-FR"]}
            ]
        }));
        assert_eq!(e.and_then(|e| e.nom), Some("Bloqueur".into()));
        let e = une(json!({"id": "a@x", "defaultLocale": {"name": "Ad"},
            "locales": [{"name": "Bloqueur CA", "locales": ["fr-CA"]}]}));
        assert_eq!(e.and_then(|e| e.nom), Some("Bloqueur CA".into()));
        let e = une(json!({"id": "a@x", "defaultLocale": {"name": " "}, "locales": "x"}));
        assert_eq!(e.and_then(|e| e.nom), None);
    }

    #[test]
    fn etat_et_raisons() {
        let e = une(json!({"id": "a@x", "active": true}));
        assert_eq!(e.and_then(|e| e.etat), Some(EtatActivation::Activee));
        let e =
            une(json!({"id": "a@x", "active": false, "userDisabled": true, "blocklistState": 2}));
        let e = e.unwrap_or_else(|| panic!("extension attendue"));
        assert_eq!(e.etat, Some(EtatActivation::Desactivee));
        assert_eq!(
            e.raisons_desactivation,
            ["blocklist", "userDisabled"].map(String::from).into()
        );
        // Drapeau de désactivation même si `active` dit le contraire.
        let e = une(json!({"id": "a@x", "active": true, "appDisabled": true}));
        assert_eq!(e.and_then(|e| e.etat), Some(EtatActivation::Desactivee));
        assert_eq!(
            une(json!({"id": "a@x", "active": "oui"})).and_then(|e| e.etat),
            None
        );
    }

    #[test]
    fn sources() {
        let s = |v: Value| une(v).map(|e| e.source);
        let amo = "https://addons.mozilla.org/firefox/downloads/file/1/x.xpi";
        assert_eq!(
            s(json!({"id": "a@x", "signedState": 2, "sourceURI": amo, "location": "app-profile"})),
            Some(Source::Store)
        );
        assert_eq!(
            s(json!({"id": "a@x", "installTelemetryInfo": {"source": "amo"}})),
            Some(Source::Store)
        );
        assert_eq!(
            s(
                json!({"id": "a@x", "sourceURI": amo, "installTelemetryInfo": {"source": "enterprise-policy"}})
            ),
            Some(Source::Strategie)
        );
        assert_eq!(
            s(json!({"id": "a@x", "location": "app-temporary"})),
            Some(Source::ModeDeveloppeur)
        );
        assert_eq!(
            s(json!({"id": "a@x", "signedState": 0, "sourceURI": amo})),
            Some(Source::ModeDeveloppeur)
        );
        assert_eq!(
            s(json!({"id": "a@x", "location": "winreg-app-global", "signedState": 2})),
            Some(Source::Externe)
        );
        assert_eq!(
            s(json!({"id": "a@x", "foreignInstall": true, "signedState": 2})),
            Some(Source::Externe)
        );
        assert_eq!(
            s(json!({"id": "a@x", "sourceURI": "https://exemple.org/x.xpi", "signedState": 2})),
            Some(Source::Inconnue)
        );
        let imposees: BTreeSet<String> = ["p@x".to_owned()].into();
        let a = analyser(
            &json!({"addons": [{"id": "p@x", "sourceURI": amo}]}),
            &imposees,
        );
        assert_eq!(a.map(|a| a.extensions[0].source), Ok(Source::Strategie));
    }

    #[test]
    fn permissions_et_hotes() {
        let e = une(json!({
            "id": "a@x", "manifestVersion": 2,
            "userPermissions": {"permissions": ["tabs", 3], "origins": ["<all_urls>"]},
            "optionalPermissions": {"permissions": ["downloads"]}
        }))
        .unwrap_or_else(|| panic!("extension attendue"));
        assert_eq!(e.permissions, Some(["tabs".to_owned()].into()));
        assert_eq!(e.hotes_declares, Some(["<all_urls>".to_owned()].into()));
        assert_eq!(
            e.permissions_optionnelles,
            Some(["downloads".to_owned()].into())
        );
        assert_eq!(e.hotes_optionnels, Some(BTreeSet::new()));

        let e = une(json!({"id": "a@x", "userPermissions": "x"}));
        assert_eq!(e.and_then(|e| e.permissions), None);
    }

    #[test]
    fn hotes_accordes_mv2_mv3() {
        let mut mv2 = une(json!({"id": "a@x", "manifestVersion": 2,
            "userPermissions": {"origins": ["*://a/*"]}}))
        .unwrap_or_else(|| panic!("mv2"));
        let mut mv3 = une(json!({"id": "b@x", "manifestVersion": 3,
            "userPermissions": {"origins": []},
            "requestedPermissions": {"origins": ["*://b/*", "*://c/*"]}}))
        .unwrap_or_else(|| panic!("mv3"));
        assert_eq!(
            mv3.hotes_declares,
            Some(["*://b/*", "*://c/*"].map(String::from).into())
        );
        let prefs = origines_accordees(&json!({
            "a@x": {"permissions": [], "origins": ["*://z/*"]},
            "b@x": {"origins": ["*://b/*"]},
            "c@x": "invalide"
        }))
        .unwrap_or_default();
        completer_hotes_accordes(&mut mv2, Some(&prefs));
        completer_hotes_accordes(&mut mv3, Some(&prefs));
        assert_eq!(
            mv2.hotes_accordes,
            Some(["*://a/*", "*://z/*"].map(String::from).into())
        );
        assert_eq!(mv3.hotes_accordes, Some(["*://b/*".to_owned()].into()));
        completer_hotes_accordes(&mut mv3, None);
        assert_eq!(mv3.hotes_accordes, None);
        completer_hotes_accordes(&mut mv2, None);
        assert_eq!(mv2.hotes_accordes, Some(["*://a/*".to_owned()].into()));
        assert!(origines_accordees(&json!([])).is_err());
    }

    #[test]
    fn codes_de_signature() {
        assert_eq!(signature::code(Some(2)), "signee");
        assert_eq!(signature::code(Some(3)), "mozilla");
        assert_eq!(signature::code(Some(0)), "absente");
        assert_eq!(signature::code(Some(-2)), "invalide");
        assert_eq!(signature::code(None), "inconnue");
    }
}
