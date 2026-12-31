//! Ce que l'analyse lit vraiment avec le compte qui la lance. La CI lance ce
//! test deux fois (`scripts/exe/compte_standard.ps1`) : en administrateur,
//! puis avec un compte standard créé pour l'essai. `DIWALL_ESSAI_COMPTE` dit
//! lequel. Rien n'est écrit. Même réserve que `windows_reel.rs`.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::sync::Arc;

use noyau::{Annulation, Contexte, Module, Verdict, codes};

/// Tâches créées par le script : pour SYSTEM, pour tous les comptes, et par
/// le compte standard lui-même.
const RESERVEE: &str = "tache:essaisysteme";
const VISIBLES: [&str; 2] = ["tache:essaitous", "tache:essaiutilisateur"];

#[test]
#[ignore = "lit le vrai PC"]
fn lecture_du_compte() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
    let standard = std::env::var("DIWALL_ESSAI_COMPTE").as_deref() == Ok("standard");
    assert_eq!(systeme::elevation::est_eleve(), !standard);

    let v = systeme::verificateur_systeme();
    let planificateur = systeme::source_taches().unwrap();
    let modules: Vec<Box<dyn Module>> = vec![
        Box::new(version_windows::ModuleVersionWindows::default()),
        Box::new(extensions::ModuleExtensions::default()),
        Box::new(
            demarrage::ModuleDemarrage::new(v.clone()).avec_planificateur(planificateur.clone()),
        ),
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
    let rapport = noyau::analyser(&modules, &ctx, &|_| {});
    let mut avertissements = Vec::new();
    let mut taches = Vec::new();
    for m in &rapport.modules {
        println!(
            "module {} : {:?}, {} éléments, {} ms",
            m.module,
            m.statut,
            m.elements.len(),
            m.duree_ms
        );
        for a in &m.avertissements {
            println!("  avertissement {} | {:?} | {}", a.code, a.chemin, a.detail);
            avertissements.push(a.code.as_str());
        }
        for e in &m.elements {
            let cle = e.cle.as_str();
            if cle.starts_with("tache:") {
                taches.push(cle);
            }
            if cle.starts_with("tache:")
                || cle == "emplacement:taches"
                || (m.module == "reglages" && e.verdict == Verdict::NonEvalue)
            {
                println!("  {cle} | {:?} | {:?}", e.verdict, e.attributs);
            }
        }
    }

    for t in VISIBLES {
        assert!(taches.contains(&t), "{t} absente");
    }
    let reservees = demarrage::module::avertissements::TACHES_RESERVEES;
    if standard {
        assert!(!taches.contains(&RESERVEE));
        assert!(avertissements.contains(&reservees));
        // Un compte ordinaire n'a que des refus, aucune panne : la phrase de
        // fin reste possible.
        for code in [
            codes::DOSSIER_ILLISIBLE,
            codes::REGISTRE_ILLISIBLE,
            codes::FICHIER_ILLISIBLE,
        ] {
            assert!(!avertissements.contains(&code), "{code}");
        }
    } else {
        assert!(taches.contains(&RESERVEE));
        assert!(!avertissements.contains(&reservees));
        comparer_sources(&planificateur.lister().unwrap());
    }
}

/// En administrateur, les deux sources voient tout : même liste, et pour
/// chaque tâche la même lecture.
fn comparer_sources(liste: &[demarrage::TacheEnregistree]) {
    let racine = std::path::Path::new(r"C:\Windows\System32\Tasks");
    let mut differences = BTreeMap::new();
    let mut lues = 0;
    for t in liste {
        let fichier = racine.join(t.chemin.trim_start_matches('\\'));
        let (Ok(octets), Some(xml)) = (std::fs::read(&fichier), &t.xml) else {
            differences.insert(t.chemin.clone(), "fichier ou définition absent".to_owned());
            continue;
        };
        lues += 1;
        let (a, b) = (
            demarrage::taches::lire(&octets),
            demarrage::taches::lire(xml.as_bytes()),
        );
        if a != b {
            differences.insert(t.chemin.clone(), format!("{a:?} / {b:?}"));
        }
    }
    println!("planificateur : {} tâches, {lues} comparées", liste.len());
    for (chemin, d) in &differences {
        println!("  différence {chemin} : {d}");
    }
    assert!(lues > 50, "trop peu de tâches comparées");
    assert!(differences.is_empty());
}
