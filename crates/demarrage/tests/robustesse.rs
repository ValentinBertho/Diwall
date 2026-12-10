//! Les parseurs ne paniquent sur aucune entrée (règle de robustesse).

use std::path::Path;
use std::sync::Arc;

use demarrage::{ligne_commande, lnk, taches, xml};
use noyau::{Environnement, RegistreMemoire};
use proptest::prelude::*;

fn env() -> Environnement {
    Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2_000))]

    #[test]
    fn raccourcis_arbitraires(octets in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = lnk::lire(&octets);
    }

    #[test]
    fn raccourcis_alteres(pos in 0usize..2048, octet in any::<u8>(), coupe in 0usize..2048) {
        // Un vrai raccourci, abîmé à un endroit et tronqué.
        let mut o = lnk::pour_tests::raccourci("C:\\a\\b.exe", Some("--x"), Some("%APPDATA%\\b.exe"));
        let n = o.len();
        if let Some(b) = o.get_mut(pos % n) {
            *b = octet;
        }
        o.truncate(coupe.min(o.len()));
        let _ = lnk::lire(&o);
    }

    #[test]
    fn xml_arbitraire(texte in ".{0,400}") {
        let _ = xml::analyser(&texte);
    }

    #[test]
    fn xml_balises(texte in "[<>/a-c!?\\[\\]\"'&;# -]{0,200}") {
        let _ = xml::analyser(&texte);
    }

    #[test]
    fn taches_arbitraires(octets in proptest::collection::vec(any::<u8>(), 0..1024)) {
        let _ = xml::decoder(&octets);
        let _ = taches::lire(&octets);
    }

    #[test]
    fn lignes_de_commande(ligne in ".{0,200}") {
        let e = env();
        let d = ligne_commande::developper(&ligne, &e);
        let c = ligne_commande::decouper(&d, &|_| false);
        let _ = ligne_commande::arguments(&c.arguments);
        let _ = ligne_commande::resoudre_programme(&c.programme, &e, &|_| true);
        let _ = ligne_commande::vers_chemin(&ligne);
    }

    #[test]
    fn lignes_avec_variables(ligne in "[%A-Za-z\" \\\\:./()]{0,80}") {
        let e = env();
        let d = ligne_commande::developper(&ligne, &e);
        let _ = ligne_commande::decouper(&d, &|p| p.components().count() % 2 == 0);
    }
}
