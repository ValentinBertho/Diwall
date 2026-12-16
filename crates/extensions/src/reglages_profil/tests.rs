use serde_json::json;

use super::*;

#[test]
fn adresses_nettoyees() {
    assert_eq!(
        adresse_nettoyee(" https://moi:secret@recherche.exemple/accueil?uid=42#x "),
        "https://recherche.exemple/accueil"
    );
    assert_eq!(adresse_nettoyee("about:blank"), "about:blank");
}

#[test]
fn chromium_par_defaut() {
    let r = chromium(Some(&json!({})), None);
    assert_eq!(r.page_accueil.as_deref(), Some(ouverture::NOUVEL_ONGLET));
    assert_eq!(r.ouverture, Some(ouverture::NOUVEL_ONGLET));
    assert_eq!(r.moteur.as_deref(), Some(PAR_DEFAUT));
    assert_eq!(r.notifications, Some(BTreeSet::new()));
    assert!(r.pages_demarrage.is_empty());
    // Aucun fichier lu : rien n'est connu.
    assert_eq!(chromium(None, None), ReglagesProfil::default());
}

#[test]
fn chromium_reglages_modifies_secure_prioritaire() {
    let p = json!({
        "homepage": "https://ancien.exemple/",
        "homepage_is_newtabpage": true,
        "profile": {"content_settings": {"exceptions": {"notifications": {
            "https://alertes.exemple:443,*": {"setting": 1},
            "https://bloque.exemple:443,*": {"setting": 2},
            "http://vieux.exemple:80,*": {"setting": 1},
            "*,*": {"setting": 1}
        }}}}
    });
    let s = json!({
        "homepage": "https://pirate.exemple/?id=99",
        "homepage_is_newtabpage": false,
        "session": {"restore_on_startup": 4, "startup_urls": ["https://pirate.exemple/start?u=1", ""]},
        "default_search_provider_data": {"template_url_data": {
            "short_name": "Recherche Plus", "url": "https://rp.exemple/s?q={searchTerms}"
        }}
    });
    let r = chromium(Some(&p), Some(&s));
    assert_eq!(r.page_accueil.as_deref(), Some("https://pirate.exemple/"));
    assert_eq!(r.ouverture, Some(ouverture::PAGES));
    assert_eq!(
        r.pages_demarrage,
        ["https://pirate.exemple/start".to_owned()].into()
    );
    assert_eq!(r.moteur.as_deref(), Some("Recherche Plus (rp.exemple)"));
    assert_eq!(
        r.notifications,
        Some(
            ["http://vieux.exemple", "https://alertes.exemple"]
                .map(String::from)
                .into()
        )
    );
    // Moteur à modèle d'adresse : le nom seul.
    let g = json!({"default_search_provider_data": {"template_url_data": {
        "short_name": "Google", "url": "{google:baseURL}search?q={searchTerms}"
    }}, "session": {"restore_on_startup": 1}});
    let r = chromium(Some(&g), None);
    assert_eq!(r.moteur.as_deref(), Some("Google"));
    assert_eq!(r.ouverture, Some(ouverture::REPRENDRE));
}

#[test]
fn extension_qui_impose() {
    let m = json!({"chrome_settings_overrides": {"search_provider": {}, "homepage": "x"},
                   "chrome_url_overrides": {"newtab": "n.html"}});
    assert_eq!(
        imposes_par_extension(Some(&m), None),
        [
            reglage::PAGE_ACCUEIL,
            reglage::MOTEUR,
            reglage::NOUVEL_ONGLET
        ]
        .into()
    );
    let r = json!({"preferences": {"session.startup_urls": [], "autre": 1},
                   "regular_only_preferences": {"default_search_provider.enabled": true}});
    assert_eq!(
        imposes_par_extension(None, r.as_object()),
        [reglage::PAGES_DEMARRAGE, reglage::MOTEUR].into()
    );
    assert!(imposes_par_extension(Some(&json!({"name": "x"})), None).is_empty());
}

#[test]
fn lecture_de_prefs_js() {
    let p = prefs_js(
        r#"// Mozilla User Preferences
user_pref("browser.startup.homepage", "https://a.exemple/?x=1|about:home|https://b.exemple/");
user_pref("browser.startup.page", 3);
user_pref("browser.urlbar.placeholderName", "DuckDuckGo");
user_pref("bizarre", nimporte);
user_pref("echap", "dit \"bonjour\" \\o/");
user_pref("vrai", true);
pas une pref
"#,
    );
    assert_eq!(
        p.get("echap"),
        Some(&ValeurPref::Texte(r#"dit "bonjour" \o/"#.into()))
    );
    assert_eq!(p.get("vrai"), Some(&ValeurPref::Booleen(true)));
    assert!(!p.contains_key("bizarre"));
    let r = firefox(&p, &BTreeMap::new());
    assert_eq!(
        r.page_accueil.as_deref(),
        Some("https://a.exemple/ | https://b.exemple/")
    );
    assert_eq!(r.ouverture, Some(ouverture::REPRENDRE));
    assert_eq!(r.moteur.as_deref(), Some("DuckDuckGo"));
    assert_eq!(r.notifications, None);
    let vide = firefox(&BTreeMap::new(), &BTreeMap::new());
    assert_eq!(vide.page_accueil.as_deref(), Some(ouverture::NOUVEL_ONGLET));
    assert_eq!(vide.ouverture, Some(ouverture::ACCUEIL));
    assert_eq!(vide.moteur.as_deref(), Some(PAR_DEFAUT));
}

#[test]
fn user_js_vers_le_web_seulement() {
    let durci = prefs_js(
        "user_pref(\"browser.startup.homepage\", \"about:blank\");\nuser_pref(\"browser.startup.page\", 0);",
    );
    assert!(firefox(&BTreeMap::new(), &durci).user_js.is_empty());
    let pirate = prefs_js(
        "user_pref(\"browser.startup.homepage\", \"https://pirate.exemple\");\nuser_pref(\"browser.search.defaultenginename\", \"Pirate\");",
    );
    assert_eq!(
        firefox(&BTreeMap::new(), &pirate).user_js,
        [reglage::PAGE_ACCUEIL, reglage::MOTEUR].into()
    );
}

#[test]
fn extension_settings_firefox() {
    let v = json!({
        "version": 2,
        "prefs": {
            "homepage_override": {"precedenceList": [
                {"id": "page@pirate", "value": "https://p", "enabled": true},
                {"id": "ancienne@x", "enabled": false}
            ]},
            "privacy.x": {"precedenceList": [{"id": "vie@privee", "enabled": true}]}
        },
        "url_overrides": {"newTabURL": {"precedenceList": [{"id": "onglet@x"}]}},
        "default_search": {"Pirate": {"precedenceList": [{"id": "page@pirate", "enabled": true}]}}
    });
    let r = imposes_firefox(&v);
    assert_eq!(r.len(), 3);
    assert_eq!(r[reglage::PAGE_ACCUEIL], ["page@pirate".to_owned()].into());
    assert_eq!(r[reglage::NOUVEL_ONGLET], ["onglet@x".to_owned()].into());
    assert_eq!(r[reglage::MOTEUR], ["page@pirate".to_owned()].into());
    assert!(imposes_firefox(&json!([])).is_empty());
}
