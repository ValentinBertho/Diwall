//! Écriture puis annulation dans le vrai registre, sur les six clés de la
//! liste fermée. Réservé aux machines jetables de la CI : ignoré par défaut,
//! et refusé sans `DIWALL_TESTS_REELS=1`.
//!
//! Le premier test écrit comme l'application (HKCU et HKLM). Le second passe
//! par l'exe livré (`DIWALL_EXE`), avec les arguments de son processus
//! élevé, et contrôle le code de sortie.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use ecriture::{
    CleAutorisee, ErreurEcriture, NavigateurBlocage, Operation, Portee, ValeurRegistre, appliquer,
    arguments, code_sortie, plan, registre_ecriture_systeme,
};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};

const ID: &str = "abcdefghijklmnopabcdefghijklmnop";
const AUTRE_ID: &str = "ponmlkjihgfedcbaponmlkjihgfedcba";
const NOM: &str = "Essai d'été Diwall";

fn reserve_a_la_ci() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
}

fn racine(p: Portee) -> RegKey {
    RegKey::predef(match p {
        Portee::Utilisateur => HKEY_CURRENT_USER,
        Portee::Machine => HKEY_LOCAL_MACHINE,
    })
}

/// Contenu exact d'une clé (nom, type, octets) ; `None` si elle n'existe pas.
type Contenu = Option<Vec<(String, u32, Vec<u8>)>>;

fn contenu(p: Portee, chemin: &str) -> Contenu {
    let cle = racine(p).open_subkey(chemin).ok()?;
    let mut valeurs: Vec<_> = cle
        .enum_values()
        .map(|v| {
            let (nom, v) = v.unwrap();
            (nom, v.vtype as u32, v.bytes.to_vec())
        })
        .collect();
    valeurs.sort();
    Some(valeurs)
}

/// Écrit puis annule avec `ecrire`, et compare la clé entière à son état
/// d'origine. Rend l'opération, pour des contrôles supplémentaires.
fn aller_retour(op: &Operation, ecrire: &dyn Fn(&Operation)) {
    let chemin = op.cle.chemin();
    let avant = contenu(op.portee, chemin);
    ecrire(op);
    let pendant = contenu(op.portee, chemin).unwrap();
    let restauration = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        ecrire(&op.inverse());
    }));
    let apres = contenu(op.portee, chemin);
    restauration.unwrap();

    // Une seule valeur a changé, et c'est celle de la revue.
    let sans = |c: &[(String, u32, Vec<u8>)]| -> Vec<_> {
        c.iter().filter(|(n, ..)| *n != op.nom).cloned().collect()
    };
    assert_eq!(sans(&pendant), sans(avant.as_deref().unwrap_or_default()));
    assert!(pendant.iter().any(|(n, ..)| *n == op.nom), "{}", op.nom);
    if op.cle.est_blocage() {
        // Clé comprise : une liste de blocage vide compte comme une règle.
        assert_eq!(apres, avant, "{} après annulation", op.emplacement());
    } else {
        // Une clé `StartupApproved` créée puis vidée n'a aucun effet.
        assert_eq!(
            apres.unwrap_or_default(),
            avant.unwrap_or_default(),
            "{} après annulation",
            op.emplacement()
        );
    }
}

fn desactivation(portee: Portee, cle: CleAutorisee) -> Operation {
    let avant = registre_ecriture_systeme()
        .lire(portee, cle.chemin(), NOM)
        .unwrap();
    plan::desactiver_demarrage("e", NOM, portee, cle, NOM, avant, 133_800_000_000_000_000)
        .unwrap()
        .operations
        .remove(0)
}

fn blocage(cle: CleAutorisee) -> Operation {
    let navigateur = [
        NavigateurBlocage::Chrome,
        NavigateurBlocage::Edge,
        NavigateurBlocage::Brave,
    ]
    .into_iter()
    .find(|n| n.cle() == cle)
    .unwrap();
    let existantes = registre_ecriture_systeme()
        .valeurs_texte(Portee::Machine, cle.chemin())
        .unwrap();
    plan::bloquer_extension("e", "Essai", navigateur, ID, &existantes)
        .unwrap()
        .operations
        .remove(0)
}

/// Les six clés, chacune partie de rien puis d'une valeur déjà présente.
fn six_cles(portees: &[Portee], ecrire: &dyn Fn(&Operation)) {
    let mut faites = 0;
    for &cle in CleAutorisee::toutes() {
        for &portee in portees.iter().filter(|p| cle.portee_permise(**p)) {
            let construire = || {
                if cle.est_blocage() {
                    blocage(cle)
                } else {
                    desactivation(portee, cle)
                }
            };
            println!("{} {}", portee.prefixe(), cle.chemin());
            let op = construire();
            assert_eq!(op.avant, None, "déjà présent sur cette machine");
            aller_retour(&op, ecrire);

            // Valeur déjà là : une entrée activée par Windows, ou un blocage
            // posé par quelqu'un d'autre. Elle doit revenir à l'identique.
            let existait = contenu(portee, cle.chemin()).is_some();
            let (k, _) = racine(portee).create_subkey(cle.chemin()).unwrap();
            let nom = if cle.est_blocage() {
                k.set_value("1", &AUTRE_ID).unwrap();
                "1"
            } else {
                let activee = winreg::RegValue {
                    bytes: vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0].into(),
                    vtype: winreg::enums::RegType::REG_BINARY,
                };
                k.set_raw_value(NOM, &activee).unwrap();
                NOM
            };
            let op = construire();
            if cle.est_blocage() {
                assert_eq!(op.nom, "2");
            } else {
                assert!(matches!(op.avant, Some(ValeurRegistre::Binaire(_))));
            }
            aller_retour(&op, ecrire);
            k.delete_value(nom).unwrap();
            drop(k);
            if !existait {
                racine(portee).delete_subkey(cle.chemin()).unwrap();
            }
            faites += 1;
        }
    }
    println!("{faites} emplacements écrits puis remis à l'identique");
}

#[test]
#[ignore = "écrit dans le vrai registre"]
fn six_cles_ecrites_puis_annulees() {
    reserve_a_la_ci();
    let registre = registre_ecriture_systeme();
    six_cles(&[Portee::Utilisateur, Portee::Machine], &|op| {
        appliquer(std::slice::from_ref(op), registre.as_ref()).unwrap();
        // Rejouer la même écriture : l'état n'est plus celui de la revue.
        assert_eq!(
            appliquer(std::slice::from_ref(op), registre.as_ref()),
            Err(ErreurEcriture::Ecart)
        );
    });
}

#[test]
#[ignore = "écrit dans le vrai registre, par l'exe livré"]
fn six_cles_par_le_processus_eleve() {
    reserve_a_la_ci();
    let exe = std::env::var("DIWALL_EXE").unwrap();
    let lancer = |jetons: &[&str]| {
        std::process::Command::new(&exe)
            .args(["--action-privilegiee", arguments::ACTION])
            .args(jetons)
            .status()
            .unwrap()
            .code()
    };
    six_cles(&[Portee::Machine], &|op| {
        let jetons = arguments::encoder(op).unwrap();
        let jetons: Vec<&str> = jetons.iter().map(String::as_str).collect();
        assert_eq!(lancer(&jetons), Some(code_sortie::SUCCES));
        assert_eq!(lancer(&jetons), Some(code_sortie::ECART));
    });

    // Refus : rien n'est écrit.
    let cle = CleAutorisee::BlocageChrome;
    let avant = contenu(Portee::Machine, cle.chemin());
    for jetons in [
        // Le joker `*` bloquerait toutes les extensions.
        &["blocage-chrome", "h:31", "absente", "sz:2a"][..],
        &["run", "h:31", "absente", "sz:2a"],
        &["blocage-chrome", "h:31", "absente"],
    ] {
        assert_eq!(lancer(jetons), Some(code_sortie::ARGUMENTS_INVALIDES));
    }
    assert_eq!(contenu(Portee::Machine, cle.chemin()), avant);
}
