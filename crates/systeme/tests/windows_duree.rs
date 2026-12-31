//! Durée des modules qui vérifient des signatures, sur un vrai Windows :
//! démarrage, accès à distance, programmes et services. Affichée dans le
//! journal de la CI ; aucun seuil, les machines varient trop. Même réserve
//! que `windows_reel.rs`.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use std::sync::Arc;
use std::time::Instant;

use noyau::{Annulation, Contexte, Module, Verificateur, VerificateurCache};

#[test]
#[ignore = "lit les vrais services"]
fn duree_de_l_analyse() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
    for essai in 1..=3 {
        // Cache neuf, comme à chaque analyse de Diwall.
        let v: Arc<dyn Verificateur> =
            Arc::new(VerificateurCache::new(systeme::verificateur_systeme()));
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(demarrage::ModuleDemarrage::new(v.clone())),
            Box::new(acces_distance::ModuleAccesDistance::new(
                v.clone(),
                Arc::new(acces_distance::Catalogue::embarque()),
            )),
            Box::new(logiciels::ModuleLogiciels::new(v)),
        ];
        let debut = Instant::now();
        for m in &modules {
            let ctx = Contexte {
                env: systeme::environnement_systeme(),
                annulation: Annulation::new(),
            };
            let depart = Instant::now();
            let n = m.analyser(&ctx).unwrap().elements.len();
            println!(
                "essai {essai} | {} : {} ms, {n} éléments",
                m.id(),
                depart.elapsed().as_millis()
            );
        }
        println!("essai {essai} | total : {} ms", debut.elapsed().as_millis());
    }
}
