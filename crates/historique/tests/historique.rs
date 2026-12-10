//! Tests de bout en bout de l'historique, sur un dossier temporaire.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use historique::{Comparaison, DOSSIER, Historique, Nature, Reglages, comparer};
use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut, VERSION_FORMAT};
use proptest::prelude::*;

const FIXTURE_V1: &str = "scan-0001765360800000.json";

fn copier_fixture(racine: &Path) {
    let d = racine.join(DOSSIER);
    fs::create_dir_all(&d).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(FIXTURE_V1);
    fs::copy(source, d.join(FIXTURE_V1)).unwrap();
}

/// Un fichier écrit au format 1 (figé dans les fixtures) doit rester lisible
/// par toutes les versions suivantes de l'exe (VIG-50).
#[test]
fn format_1_relu_par_cette_version() {
    let tmp = tempfile::tempdir().unwrap();
    copier_fixture(tmp.path());
    let h = Historique::new(tmp.path(), Reglages::default());
    let (r, avis) = h.derniere().unwrap();
    assert!(avis.is_empty(), "{avis:?}");
    let r = r.expect("rapport v1 relu");
    assert_eq!(r.version_format, 1);
    assert_eq!(r.elements().count(), 3);
    assert_eq!(
        VERSION_FORMAT, 1,
        "nouveau format : ajouter une fixture et une migration"
    );
}

/// L'historique ne dépend que de la racine des données : deux « exe »
/// (instances) différents partagent le même historique.
#[test]
fn historique_conserve_entre_versions_de_l_exe() {
    let tmp = tempfile::tempdir().unwrap();
    copier_fixture(tmp.path());
    let ancienne = Historique::new(tmp.path(), Reglages::default());
    assert_eq!(ancienne.resume().unwrap().nombre_analyses, 1);

    let mut nouveau = ancienne.derniere().unwrap().0.unwrap();
    nouveau.debut_unix_ms += 86_400_000.0;
    drop(ancienne);

    let nouvelle = Historique::new(tmp.path(), Reglages::default());
    let bilan = nouvelle.enregistrer_et_comparer(&nouveau).unwrap();
    let Comparaison::Ecart { ecart } = bilan.comparaison else {
        panic!("la nouvelle version doit comparer à l'ancienne analyse");
    };
    assert!(ecart.est_vide());
    assert_eq!(nouvelle.resume().unwrap().nombre_analyses, 2);
}

// --- Propriétés du calcul des écarts ---------------------------------------

fn element(id: u8, version: u8, perms: BTreeSet<String>) -> Element {
    let cle = CleElement::nouvelle(Genre::ExtensionChromium, &["c", "D", &id.to_string()]);
    Element::nouveau(cle, Genre::ExtensionChromium, format!("E{id}"))
        .attribut_suivi("version", version.to_string())
        .attribut_suivi("permissions", perms)
}

prop_compose! {
    fn un_rapport()(
        elements in proptest::collection::btree_map(
            0u8..12,
            (0u8..3, proptest::collection::btree_set("[a-d]", 0..3)),
            0..10,
        ),
        t in 0u32..1000,
    ) -> Rapport {
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: f64::from(t),
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "extensions".into(),
                statut: Statut::Complet,
                elements: elements
                    .into_iter()
                    .map(|(id, (v, p))| element(id, v, p))
                    .collect(),
                avertissements: Vec::new(),
                duree_ms: 0,
            }],
        }
    }
}

fn cles(r: &historique::Ecart, nature: Nature) -> BTreeSet<String> {
    r.changements
        .iter()
        .filter(|c| c.nature == nature)
        .map(|c| c.cle.to_string())
        .collect()
}

proptest! {
    #[test]
    fn rien_ne_change_entre_un_rapport_et_lui_meme(a in un_rapport()) {
        prop_assert!(comparer(&a, &a).est_vide());
    }

    #[test]
    fn ajouts_et_suppressions_symetriques(a in un_rapport(), b in un_rapport()) {
        let ab = comparer(&a, &b);
        let ba = comparer(&b, &a);
        prop_assert_eq!(cles(&ab, Nature::Ajout), cles(&ba, Nature::Suppression));
        prop_assert_eq!(cles(&ab, Nature::Suppression), cles(&ba, Nature::Ajout));
        prop_assert_eq!(cles(&ab, Nature::Modification), cles(&ba, Nature::Modification));
        // Ajouts/retraits d'ensembles inversés dans l'autre sens.
        for c in ab.changements.iter().filter(|c| c.nature == Nature::Modification) {
            let inverse = ba.changements.iter().find(|x| x.cle == c.cle).unwrap();
            for d in &c.attributs {
                let di = inverse.attributs.iter().find(|x| x.nom == d.nom).unwrap();
                prop_assert_eq!(&d.ajouts, &di.retraits);
                prop_assert_eq!(&d.avant, &di.apres);
            }
        }
    }

    /// Enregistrer puis relire redonne exactement le même rapport.
    #[test]
    fn aller_retour_disque(a in un_rapport()) {
        let tmp = tempfile::tempdir().unwrap();
        let h = Historique::new(tmp.path(), Reglages::default());
        h.enregistrer_et_comparer(&a).unwrap();
        let relu = h.derniere().unwrap().0.unwrap();
        prop_assert_eq!(relu, a);
    }
}
