//! Aucun analyseur ne panique, quelles que soient les données lues : un
//! fichier de navigateur ou d'extension est une entrée non fiable.

use extensions::chromium::{local_state, locales, manifest, preferences, version};
use extensions::fichiers::json_depuis_octets;
use extensions::firefox::profils::analyser_profiles_ini;
use extensions::firefox::{extensions_json, strategies};
use extensions::reglages_profil;
use proptest::prelude::*;
use serde_json::Value;

/// JSON arbitraire, de profondeur bornée, avec des clés qui ressemblent aux
/// vraies pour atteindre les branches profondes.
fn json_arbitraire() -> impl Strategy<Value = Value> {
    let feuille = prop_oneof![
        Just(Value::Null),
        any::<bool>().prop_map(Value::Bool),
        any::<i64>().prop_map(Value::from),
        any::<f64>().prop_map(Value::from),
        ".{0,12}".prop_map(Value::String),
        Just(Value::String("<all_urls>".into())),
        Just(Value::String("__MSG_x__".into())),
    ];
    let cles = prop_oneof![
        Just("extensions".to_owned()),
        Just("settings".to_owned()),
        Just("profile".to_owned()),
        Just("info_cache".to_owned()),
        Just("name".to_owned()),
        Just("permissions".to_owned()),
        Just("host_permissions".to_owned()),
        Just("content_scripts".to_owned()),
        Just("matches".to_owned()),
        Just("disable_reasons".to_owned()),
        Just("active_permissions".to_owned()),
        Just("explicit_host".to_owned()),
        Just("location".to_owned()),
        Just("path".to_owned()),
        Just("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned()),
        // Firefox : extensions.json, extension-preferences.json, policies.json.
        Just("addons".to_owned()),
        Just("id".to_owned()),
        Just("type".to_owned()),
        Just("locales".to_owned()),
        Just("defaultLocale".to_owned()),
        Just("userPermissions".to_owned()),
        Just("requestedPermissions".to_owned()),
        Just("optionalPermissions".to_owned()),
        Just("origins".to_owned()),
        Just("installTelemetryInfo".to_owned()),
        Just("source".to_owned()),
        Just("signedState".to_owned()),
        Just("manifestVersion".to_owned()),
        Just("policies".to_owned()),
        Just("ExtensionSettings".to_owned()),
        Just("Extensions".to_owned()),
        Just("Locked".to_owned()),
        Just("installation_mode".to_owned()),
        "[a-z_]{1,8}",
    ];
    feuille.prop_recursive(4, 64, 6, move |interne| {
        prop_oneof![
            prop::collection::vec(interne.clone(), 0..6).prop_map(Value::Array),
            prop::collection::btree_map(cles.clone(), interne, 0..6)
                .prop_map(|m| Value::Object(m.into_iter().collect())),
        ]
    })
}

/// Tous les analyseurs Firefox sur une même valeur.
fn firefox(v: &Value) {
    let imposees = ["x@y".to_owned()].into();
    let prefs = extensions_json::origines_accordees(v).ok();
    if let Ok(mut a) = extensions_json::analyser(v, &imposees) {
        for e in &mut a.extensions {
            extensions_json::completer_hotes_accordes(e, prefs.as_ref());
        }
    }
    let _ = strategies::ids_depuis_policies_json(v);
    let _ = strategies::ids_depuis_extension_settings(v);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn octets_arbitraires(octets in prop::collection::vec(any::<u8>(), 0..512)) {
        if let Ok(v) = json_depuis_octets(&octets) {
            let _ = manifest::analyser(&v);
            let _ = local_state::noms_des_profils(&v);
            let _ = preferences::fusionner(Some(&v), Some(&v));
            firefox(&v);
        }
        let _ = analyser_profiles_ini(&String::from_utf8_lossy(&octets));
    }

    #[test]
    fn json_arbitraire_dans_tous_les_analyseurs(v in json_arbitraire()) {
        let _ = manifest::analyser(&v);
        let _ = local_state::noms_des_profils(&v);
        let _ = locales::message(&v, "x");
        let enveloppe = serde_json::json!({"extensions": {"settings": {"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa": v.clone()}}});
        for reglage in preferences::fusionner(Some(&enveloppe), Some(&v)).values() {
            let _ = preferences::analyser(reglage);
        }
        firefox(&v);
        let _ = reglages_profil::chromium(Some(&v), Some(&v));
        let _ = reglages_profil::imposes_par_extension(Some(&v), v.as_object());
        let _ = reglages_profil::imposes_firefox(&v);
        // Une entrée arbitraire dans un `addons` bien formé.
        firefox(&serde_json::json!({"addons": [v.clone(), {"id": "x@y", "userPermissions": v}]}));
    }

    #[test]
    fn textes_arbitraires(a in ".{0,40}", b in ".{0,40}") {
        let _ = version::comparer(&a, &b);
        let _ = locales::cle_message(&a);
        let _ = analyser_profiles_ini(&format!("[Profile0]\n{a}\n{b}"));
        let _ = extensions::chromium::strategies::id_depuis_valeur(&a);
        let _ = extensions::verdict::est_hote_large(&a);
        let _ = reglages_profil::adresse_nettoyee(&a);
        let prefs = reglages_profil::prefs_js(&format!("user_pref({a}, {b});\nuser_pref(\"{a}\", \"{b}\");"));
        let _ = reglages_profil::firefox(&prefs, &prefs);
    }

    /// VIG-13 : le verdict ne panique jamais et ne produit jamais « À
    /// retirer » ni « Non évalué » sans base de réputation.
    #[test]
    fn verdict_total(
        perms in proptest::option::of(proptest::collection::btree_set(".{0,20}", 0..5)),
        hotes in proptest::option::of(proptest::collection::btree_set(".{0,20}", 0..5)),
        accordes in proptest::option::of(proptest::collection::btree_set(".{0,20}", 0..5)),
        n in 0usize..5,
    ) {
        use extensions::source::Source;
        use extensions::verdict::{decider, Entree};
        let source = [Source::Store, Source::ModeDeveloppeur, Source::Strategie, Source::Externe, Source::Inconnue][n];
        let d = decider(Entree {
            source,
            depuis_store: n == 0,
            permissions: perms.as_ref(),
            hotes_declares: hotes.as_ref(),
            hotes_accordes: accordes.as_ref(),
            reputation: None,
        });
        prop_assert!(matches!(d.verdict, noyau::Verdict::Ok | noyau::Verdict::AVerifier));
        prop_assert_eq!(d.verdict == noyau::Verdict::Ok, d.motifs.is_empty());
    }
}
