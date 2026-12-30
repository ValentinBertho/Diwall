//! Rappel créé puis supprimé dans le vrai Planificateur de tâches. Réservé
//! aux machines jetables de la CI : ignoré par défaut, et refusé sans
//! `DIWALL_TESTS_REELS=1`.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use rappel::{Date, DefinitionTache, Frequence, Planificateur, PlanificateurWindows};

#[test]
#[ignore = "écrit dans le vrai Planificateur de tâches"]
fn tache_creee_puis_supprimee() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
    let dossier = tempfile::tempdir().unwrap();
    let racine = std::env::var("SystemRoot").ok();
    let p = PlanificateurWindows::new(racine.as_deref(), dossier.path(), systeme::sid_compte());
    assert!(!p.existe().unwrap(), "un rappel existe déjà sur ce poste");
    for frequence in [
        Frequence::Mensuelle,
        Frequence::Hebdomadaire,
        Frequence::Discrete,
    ] {
        let definition = DefinitionTache {
            executable: r"C:\Outils d'été\Diwall.exe".into(),
            debut: Date::aujourd_hui(),
            frequence,
        };
        let cree = p.creer(&definition);
        let existe = p.existe();
        let supprime = p.supprimer();
        cree.unwrap();
        assert!(existe.unwrap());
        supprime.unwrap();
        assert!(!p.existe().unwrap());
    }
}
