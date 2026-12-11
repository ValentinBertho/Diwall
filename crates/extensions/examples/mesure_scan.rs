//! Mesure de la durée du scan sur un poste **synthétique** (pas les vrais
//! profils) : 3 navigateurs Chromium × N profils × M extensions, avec
//! manifests, messages localisés et un fichier Preferences rembourré.
//!
//! `cargo run --release -p extensions --example mesure_scan -- 5 40`

use std::sync::Arc;
use std::time::Instant;

use extensions::ModuleExtensions;
use noyau::{Annulation, Contexte, Environnement, Module, RegistreMemoire};
use serde_json::json;

fn id(n: usize) -> String {
    // 32 lettres a–p dérivées de n.
    (0..32)
        .map(|i| (b'a' + ((n >> (i % 8)) as u8 + i as u8) % 16) as char)
        .collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<usize> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let (profils, extensions) = (
        args.first().copied().unwrap_or(5),
        args.get(1).copied().unwrap_or(40),
    );
    let temp = tempfile::tempdir()?;
    let racine = temp.path();
    let mut total = 0;
    for nav in [
        ["Google", "Chrome"],
        ["Microsoft", "Edge"],
        ["BraveSoftware", "Brave-Browser"],
    ] {
        let ud = racine
            .join("LocalAppData")
            .join(nav[0])
            .join(nav[1])
            .join("User Data");
        let mut cache = serde_json::Map::new();
        for p in 0..profils {
            let dossier = if p == 0 {
                "Default".to_owned()
            } else {
                format!("Profile {p}")
            };
            cache.insert(dossier.clone(), json!({"name": format!("Profil {p}")}));
            let dp = ud.join(&dossier);
            let mut settings = serde_json::Map::new();
            for e in 0..extensions {
                let i = id(p * 1000 + e);
                let v = format!("{e}.0.0_0");
                let de = dp.join("Extensions").join(&i).join(&v);
                std::fs::create_dir_all(de.join("_locales").join("en"))?;
                std::fs::write(
                    de.join("manifest.json"),
                    serde_json::to_vec(&json!({
                        "manifest_version": 3, "name": "__MSG_n__", "version": format!("{e}.0.0"),
                        "default_locale": "en", "permissions": ["storage", "tabs", "scripting"],
                        "host_permissions": ["<all_urls>"],
                        "content_scripts": [{"matches": ["https://*/*"], "js": ["a.js"]}]
                    }))?,
                )?;
                std::fs::write(
                    de.join("_locales/en/messages.json"),
                    br#"{"n":{"message":"Extension"}}"#,
                )?;
                settings.insert(i.clone(), json!({"location": 1, "from_webstore": true, "path": format!("{i}/{v}"),
                    "active_permissions": {"api": ["storage", "tabs"], "explicit_host": ["<all_urls>"]}}));
                total += 1;
            }
            // Un vrai Preferences fait couramment plusieurs centaines de Ko.
            let bourre: Vec<String> = (0..20_000).map(|k| format!("valeur-{k}")).collect();
            std::fs::write(
                dp.join("Preferences"),
                serde_json::to_vec(&json!({
                    "extensions": {"settings": settings}, "remplissage": bourre
                }))?,
            )?;
        }
        std::fs::write(
            ud.join("Local State"),
            serde_json::to_vec(&json!({"profile": {"info_cache": cache}}))?,
        )?;
    }

    let ctx = Contexte {
        env: Environnement::sous_racine(racine, Arc::new(RegistreMemoire::new())),
        annulation: Annulation::new(),
    };
    let mut durees = Vec::new();
    let mut elements = 0;
    for _ in 0..5 {
        let debut = Instant::now();
        let sortie = ModuleExtensions::default()
            .analyser(&ctx)
            .map_err(|e| e.to_string())?;
        durees.push(debut.elapsed().as_secs_f64() * 1000.0);
        elements = sortie.elements.len();
    }
    durees.sort_by(f64::total_cmp);
    println!(
        "{total} extensions, {elements} éléments : médiane {:.0} ms (min {:.0}, max {:.0})",
        durees[2], durees[0], durees[4]
    );
    Ok(())
}
