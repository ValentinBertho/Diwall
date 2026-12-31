//! Ce que l'analyse lit vraiment avec le compte qui la lance : lancé en
//! administrateur et avec un compte standard dans la CI, pour comparer.
//! Rien n'est écrit. Même réserve que `windows_reel.rs`.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use noyau::{Annulation, Contexte, Module, Verdict};

#[test]
#[ignore = "lit le vrai PC"]
fn lecture_du_compte() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
    let v = systeme::verificateur_systeme();
    let modules: Vec<Box<dyn Module>> = vec![
        Box::new(version_windows::ModuleVersionWindows::default()),
        Box::new(extensions::ModuleExtensions::default()),
        Box::new(demarrage::ModuleDemarrage::new(v.clone())),
        Box::new(acces_distance::ModuleAccesDistance::new(
            v.clone(),
            Arc::new(acces_distance::Catalogue::embarque()),
        )),
        Box::new(logiciels::ModuleLogiciels::new(v.clone())),
        Box::new(comptes_locaux::ModuleComptes::new(systeme::source_comptes())),
        Box::new(fichiers_bureau::ModuleRaccourcis),
        Box::new(fichiers_bureau::ModuleTelechargements::new(v)),
        Box::new(reglages::ModuleReglages::default()),
    ];
    let ctx = Contexte {
        env: systeme::environnement_systeme(),
        annulation: Annulation::new(),
    };
    println!("processus élevé : {}", systeme::elevation::est_eleve());
    for m in noyau::analyser(&modules, &ctx, &|_| {}).modules {
        println!(
            "module {} : {:?}, {} éléments",
            m.module,
            m.statut,
            m.elements.len()
        );
        for a in &m.avertissements {
            println!("  avertissement {} | {:?} | {}", a.code, a.chemin, a.detail);
        }
        for e in &m.elements {
            let cle = e.cle.as_str();
            if cle.starts_with("tache:")
                || cle == "emplacement:taches"
                || (m.module == "reglages" && e.verdict == Verdict::NonEvalue)
            {
                println!("  {cle} | {:?} | {:?}", e.verdict, e.attributs);
            }
        }
    }
}
