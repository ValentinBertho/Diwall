//! Aucun analyseur ne panique, quelles que soient les données lues : un
//! fichier de navigateur ou d'extension est une entrée non fiable.

use extensions::chromium::{local_state, locales, manifest, preferences, version};
use extensions::fichiers::json_depuis_octets;
use extensions::firefox::profils::analyser_profiles_ini;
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

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn octets_arbitraires(octets in prop::collection::vec(any::<u8>(), 0..512)) {
        if let Ok(v) = json_depuis_octets(&octets) {
            let _ = manifest::analyser(&v);
            let _ = local_state::noms_des_profils(&v);
            let _ = preferences::fusionner(Some(&v), Some(&v));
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
    }

    #[test]
    fn textes_arbitraires(a in ".{0,40}", b in ".{0,40}") {
        let _ = version::comparer(&a, &b);
        let _ = locales::cle_message(&a);
        let _ = analyser_profiles_ini(&format!("[Profile0]\n{a}\n{b}"));
        let _ = extensions::chromium::strategies::id_depuis_valeur(&a);
    }
}
