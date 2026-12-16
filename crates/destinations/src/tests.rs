use super::*;
use noyau::CleElement;
use std::collections::BTreeSet;

fn el(genre: Genre, segments: &[&str]) -> Element {
    Element::nouveau(CleElement::nouvelle(genre, segments), genre, "x")
}

#[test]
fn conteneurs_sans_destination() {
    for g in [
        Genre::Navigateur,
        Genre::ProfilNavigateur,
        Genre::EmplacementDemarrage,
    ] {
        assert_eq!(destination(&el(g, &["a"])), None);
    }
}

#[test]
fn destination_par_genre() {
    assert_eq!(
        destination(&el(Genre::ExtensionChromium, &["c", "p", "id"])),
        Some(Destination::PageExtensions)
    );
    assert_eq!(
        destination(&el(Genre::ExtensionFirefox, &["f", "p", "id"])),
        Some(Destination::PageExtensions)
    );
    assert_eq!(
        destination(&el(Genre::EntreeDemarrage, &["run", "a"])),
        Some(Destination::ApplicationsDemarrage)
    );
    assert_eq!(
        destination(&el(Genre::TachePlanifiee, &["t"])),
        Some(Destination::PlanificateurTaches)
    );
    assert_eq!(
        destination(&el(Genre::VersionWindows, &["systeme"])),
        Some(Destination::WindowsUpdate)
    );
    assert_eq!(
        destination(&el(Genre::ProgrammeInstalle, &["hklm64", "x"])),
        Some(Destination::ApplicationsInstallees)
    );
    assert_eq!(
        destination(&el(Genre::Service, &["x"])),
        Some(Destination::Services)
    );
    assert_eq!(
        destination(&el(Genre::CompteWindows, &["1001"])),
        Some(Destination::Comptes)
    );
    assert_eq!(
        destination(&el(Genre::ReglagesNavigateur, &["chrome", "Default"])),
        Some(Destination::ParametresNavigateur)
    );
    assert_eq!(
        destination(&el(Genre::RaccourciNavigateur, &["bureau", "chrome.lnk"])),
        Some(Destination::ProprietesRaccourci)
    );
    assert_eq!(
        destination(&el(Genre::FichierTelecharge, &["setup.exe"])),
        Some(Destination::DossierTelechargements)
    );
}

#[test]
fn reglages_selon_leur_identifiant() {
    let cas = [
        ("defender", Destination::ParametresAntivirus),
        ("exclusionsDefender", Destination::ParametresAntivirus),
        ("proxy", Destination::Proxy),
        ("pareFeu", Destination::PareFeu),
        ("dns", Destination::ConnexionsReseau),
        ("hosts", Destination::DossierHosts),
        ("certificatsRacine", Destination::Certificats),
        ("pagesImposees", Destination::EtapesSeulement),
        ("inconnu", Destination::EtapesSeulement),
    ];
    for (id, attendu) in cas {
        assert_eq!(
            destination(&el(Genre::ReglageSysteme, &[id])),
            Some(attendu),
            "{id}"
        );
    }
}

#[test]
fn acces_distance_selon_les_sources() {
    let avec = |s: &[&str]| {
        el(Genre::OutilAccesDistance, &["anydesk"]).attribut(
            "sources",
            Valeur::Ensemble(s.iter().map(|x| (*x).to_owned()).collect::<BTreeSet<_>>()),
        )
    };
    assert_eq!(
        destination(&avec(&["service", "programmeInstalle"])),
        Some(Destination::ApplicationsInstallees)
    );
    assert_eq!(
        destination(&avec(&["service"])),
        Some(Destination::Services)
    );
    assert_eq!(
        destination(&avec(&["portable"])),
        Some(Destination::EtapesSeulement)
    );
    assert_eq!(
        destination(&el(Genre::OutilAccesDistance, &["x"])),
        Some(Destination::EtapesSeulement)
    );
}

#[test]
fn cibles_fixes_et_confinees() {
    let toutes = [
        Destination::PageExtensions,
        Destination::ApplicationsDemarrage,
        Destination::PlanificateurTaches,
        Destination::ApplicationsInstallees,
        Destination::Services,
        Destination::WindowsUpdate,
        Destination::ParametresAntivirus,
        Destination::PareFeu,
        Destination::Comptes,
        Destination::Proxy,
        Destination::ParametresNavigateur,
        Destination::ProprietesRaccourci,
        Destination::DossierTelechargements,
        Destination::ConnexionsReseau,
        Destination::DossierHosts,
        Destination::Certificats,
        Destination::EtapesSeulement,
    ];
    for d in toutes {
        match d.cible() {
            None => assert!(matches!(
                d,
                Destination::PageExtensions
                    | Destination::ParametresNavigateur
                    | Destination::ProprietesRaccourci
                    | Destination::DossierTelechargements
                    | Destination::EtapesSeulement
            )),
            Some(Cible::Uri(u)) => assert!(
                u.starts_with("ms-settings:") || u.starts_with("windowsdefender://"),
                "{u}"
            ),
            Some(Cible::SousWindows(c)) => {
                assert!(c.starts_with(r"System32\"), "{c}");
                assert!(!c.contains(".."), "{c}");
            }
        }
    }
}

fn signale() -> Element {
    let mut e = el(Genre::ExtensionChromium, &["c", "p", "id"]).attribut_suivi("etat", "active");
    e.verdict = Verdict::AVerifier;
    e
}

#[test]
fn constats() {
    let avant = signale();
    assert_eq!(constater(&avant, None, true), Constat::Retire);
    assert_eq!(constater(&avant, None, false), Constat::NonVerifiable);
    assert_eq!(
        constater(&avant, Some(&avant), true),
        Constat::ToujoursPresent
    );

    let desactivee = signale().attribut_suivi("etat", "desactivee");
    assert_eq!(constater(&avant, Some(&desactivee), true), Constat::Modifie);

    let mut ok = signale();
    ok.verdict = Verdict::Ok;
    assert_eq!(constater(&avant, Some(&ok), true), Constat::Resolu);

    let mut retirer = signale();
    retirer.verdict = Verdict::ARetirer;
    assert_eq!(constater(&avant, Some(&retirer), true), Constat::Modifie);

    // Un attribut non suivi qui change ne compte pas.
    let bruit = signale().attribut("vu", "2026-12-16");
    assert_eq!(
        constater(&avant, Some(&bruit), true),
        Constat::ToujoursPresent
    );
}
