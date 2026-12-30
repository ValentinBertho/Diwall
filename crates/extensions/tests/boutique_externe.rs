//! Une extension de la boutique ajoutée par un autre logiciel n'est pas dite
//! « pas installée depuis la boutique officielle ».
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use noyau::{Annulation, Contexte, Environnement, Module, RegistreMemoire};

#[test]
fn extension_de_la_boutique_posee_par_un_logiciel() {
    let dossier = tempfile::tempdir().unwrap();
    let racine = dossier.path().join("poste");
    let profil = racine.join("LocalAppData/Google/Chrome/User Data/Default");
    let id = "abcdefghijklmnopabcdefghijklmnop";
    let version = profil.join("Extensions").join(id).join("1.0_0");
    std::fs::create_dir_all(&version).unwrap();
    std::fs::write(
        version.join("manifest.json"),
        r#"{"manifest_version":3,"name":"Lecteur PDF","version":"1.0",
            "permissions":["storage"],"host_permissions":["<all_urls>"],
            "update_url":"https://clients2.google.com/service/update2/crx"}"#,
    )
    .unwrap();
    // 6 : posée par le registre de Windows, avec l'adresse de la boutique.
    let preferences = format!(
        r#"{{"extensions":{{"settings":{{"{id}":
            {{"location":6,"path":"{id}/1.0_0","from_webstore":true}}}}}}}}"#
    );
    std::fs::write(profil.join("Preferences"), preferences).unwrap();
    let env = Environnement::sous_racine(&racine, Arc::new(RegistreMemoire::new()));
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let sortie = extensions::ModuleExtensions::default()
        .analyser(&ctx)
        .unwrap();
    let e = sortie
        .elements
        .iter()
        .find(|e| e.cle.as_str().contains(id))
        .unwrap();
    let motifs: Vec<_> = e.motifs.iter().map(|m| m.code.as_str()).collect();
    assert!(
        !motifs.contains(&"extHorsStoreTousSites"),
        "verdict {:?}, motifs {motifs:?}",
        e.verdict
    );
    assert!(motifs.contains(&"extPoseeParLogiciel"), "{motifs:?}");
}
