use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use demarrage::lnk::pour_tests::raccourci;
use noyau::signature::{EtatSignature, InfoFichier, VerificateurMemoire};
use noyau::{
    Annulation, Contexte, Element, Environnement, Module, RegistreMemoire, Ruche, SortieModule,
    Valeur, Verdict,
};

use super::*;

const CHROME: &str = r"C:\Program Files\Google\Chrome\Application\chrome.exe";

fn ecrire(chemin: &Path, octets: &[u8]) {
    if let Some(d) = chemin.parent() {
        std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{d:?} : {e}"));
    }
    std::fs::write(chemin, octets).unwrap_or_else(|e| panic!("{chemin:?} : {e}"));
}

fn ctx(racine: &Path, reg: RegistreMemoire) -> Contexte {
    Contexte {
        env: Environnement::sous_racine(racine, Arc::new(reg)),
        annulation: Annulation::new(),
    }
}

fn texte(e: &Element, nom: &str) -> String {
    match e.attributs.get(nom) {
        Some(Valeur::Texte(t)) => t.clone(),
        autre => panic!("{nom} : {autre:?}"),
    }
}

fn par_cle<'a>(s: &'a SortieModule, cle: &str) -> &'a Element {
    s.elements
        .iter()
        .find(|e| e.cle.as_str() == cle)
        .unwrap_or_else(|| {
            panic!(
                "{cle} absent : {:?}",
                s.elements
                    .iter()
                    .map(|e| e.cle.as_str())
                    .collect::<Vec<_>>()
            )
        })
}

fn codes(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

#[test]
fn dates_iso() {
    assert_eq!(date_iso(0), "1970-01-01");
    assert_eq!(date_iso(951_782_400), "2000-02-29");
    assert_eq!(date_iso(1_797_379_200), "2026-12-16");
}

#[test]
fn adresses_et_arguments_nettoyes() {
    assert_eq!(
        raccourcis::arguments_nettoyes(
            r#"--profile-directory=Default "https://pub.exemple/?uid=1" www.x.fr"#
        ),
        r#"--profile-directory=Default "https://pub.exemple/" www.x.fr"#
    );
    let m = raccourcis::motifs_arguments("--load-extension=C:\\x --remote-debugging-port=9222");
    assert_eq!(codes_de(&m), [raccourcis::motifs::OPTION]);
    assert_eq!(
        m[0].source.as_deref(),
        Some("--load-extension, --remote-debugging-port")
    );
    assert_eq!(
        codes_de(&raccourcis::motifs_arguments("https://pub.exemple")),
        [raccourcis::motifs::ADRESSE]
    );
    assert!(
        raccourcis::motifs_arguments("--profile-directory=\"Profile 1\" --app-id=abc").is_empty()
    );
}

fn codes_de(m: &[noyau::Motif]) -> Vec<&str> {
    m.iter().map(|m| m.code.as_str()).collect()
}

#[test]
fn raccourcis_detournes() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let r = d.path();
    let bureau = r.join("Desktop");
    ecrire(
        &bureau.join("Google Chrome.lnk"),
        &raccourci(CHROME, Some("https://pub.exemple/?id=42"), None),
    );
    ecrire(
        &bureau.join("Notes.lnk"),
        &raccourci(r"C:\Windows\notepad.exe", None, None),
    );
    ecrire(
        &bureau.join("Firefox.lnk"),
        &raccourci(r"C:\Users\x\AppData\Roaming\lance.vbs", None, None),
    );
    ecrire(&bureau.join("pas un lnk.txt"), b"x");
    ecrire(&bureau.join("Edge cassé.lnk"), b"pas un raccourci");
    let menu = r.join(r"AppData/Microsoft/Windows/Start Menu/Programs/Google");
    ecrire(
        &menu.join("Chrome.lnk"),
        &raccourci(CHROME, Some("--profile-directory=Default"), None),
    );
    let barre = r.join("AppData/Microsoft/Internet Explorer/Quick Launch/User Pinned/TaskBar");
    ecrire(
        &barre.join("Microsoft Edge.lnk"),
        &raccourci(
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            Some("--load-extension=C:\\x"),
            None,
        ),
    );

    let s = ModuleRaccourcis
        .analyser(&ctx(r, RegistreMemoire::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(s.elements.len(), 4, "{:?}", s.elements);

    let chrome = par_cle(&s, "raccourci:bureau/google chrome.lnk");
    assert_eq!(chrome.verdict, Verdict::AVerifier);
    assert_eq!(codes(chrome), [raccourcis::motifs::ADRESSE]);
    assert_eq!(
        texte(chrome, raccourcis::attr::ARGUMENTS),
        "https://pub.exemple/"
    );
    assert!(
        chrome
            .attributs_suivis
            .contains(raccourcis::attr::ARGUMENTS)
    );

    let ff = par_cle(&s, "raccourci:bureau/firefox.lnk");
    assert_eq!(codes(ff), [raccourcis::motifs::SCRIPT]);

    let normal = par_cle(&s, "raccourci:menuDemarrer/google/chrome.lnk");
    assert_eq!(normal.verdict, Verdict::Ok);
    assert_eq!(texte(normal, raccourcis::attr::EMPLACEMENT), "menuDemarrer");

    let edge = par_cle(&s, "raccourci:barreDesTaches/microsoft edge.lnk");
    assert_eq!(codes(edge), [raccourcis::motifs::OPTION]);

    // Le raccourci illisible avertit sans bloquer.
    assert!(
        s.avertissements
            .iter()
            .any(|a| a.code == noyau::codes::FORMAT_INATTENDU)
    );
}

#[test]
fn bureau_deplace_par_user_shell_folders() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let r = d.path();
    let reg = RegistreMemoire::new().avec_valeur(
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders",
        "Desktop",
        r"%USERPROFILE%\OneDrive\Bureau",
    );
    ecrire(
        &r.join("OneDrive/Bureau/Chrome.lnk"),
        &raccourci(CHROME, None, None),
    );
    ecrire(
        &r.join("Desktop/Ancien Chrome.lnk"),
        &raccourci(CHROME, None, None),
    );
    let s = ModuleRaccourcis
        .analyser(&ctx(r, reg))
        .unwrap_or_else(|e| panic!("{e}"));
    let cles: Vec<_> = s.elements.iter().map(|e| e.cle.as_str()).collect();
    assert_eq!(cles, ["raccourci:bureau/chrome.lnk"]);
}

fn verificateur(r: &Path) -> Arc<VerificateurMemoire> {
    let dl = r.join("Downloads");
    Arc::new(
        VerificateurMemoire::new()
            .avec(
                dl.join("AnyDesk.exe"),
                InfoFichier {
                    signature: EtatSignature::NonSigne,
                    signataire: None,
                    editeur_declare: Some("AnyDesk Software GmbH".into()),
                },
            )
            .avec(
                dl.join("Installateur.MSI"),
                InfoFichier {
                    signature: EtatSignature::Valide,
                    signataire: Some("Éditeur SA".into()),
                    editeur_declare: None,
                },
            ),
    )
}

#[test]
fn telechargements_recents() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let r = d.path();
    let dl = r.join("Downloads");
    for nom in [
        "AnyDesk.exe",
        "Installateur.MSI",
        "inconnu.exe",
        "photo.jpg",
        "vieux.exe",
    ] {
        ecrire(&dl.join(nom), b"MZ");
    }
    ecrire(&dl.join("sous/cache.exe"), b"MZ");
    let maintenant = SystemTime::now() + Duration::from_secs(60);
    let vieux = std::fs::File::options()
        .write(true)
        .open(dl.join("vieux.exe"))
        .unwrap_or_else(|e| panic!("{e}"));
    vieux
        .set_modified(maintenant - Duration::from_secs(40 * 86_400))
        .unwrap_or_else(|e| panic!("{e}"));

    let module =
        ModuleTelechargements::new(verificateur(r)).avec_reglages(telechargements::Reglages {
            maintenant: Some(maintenant),
            ..Default::default()
        });
    let s = module
        .analyser(&ctx(r, RegistreMemoire::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    let mut cles: Vec<_> = s.elements.iter().map(|e| e.cle.as_str()).collect();
    cles.sort();
    assert_eq!(
        cles,
        [
            "telecharge:anydesk.exe",
            "telecharge:inconnu.exe",
            "telecharge:installateur.msi"
        ]
    );
    let any = par_cle(&s, "telecharge:anydesk.exe");
    assert_eq!(any.verdict, Verdict::AVerifier);
    assert_eq!(codes(any), [telechargements::motifs::NON_SIGNE]);
    assert_eq!(
        any.motifs[0].source.as_deref(),
        Some("AnyDesk Software GmbH")
    );
    assert_eq!(
        texte(any, telechargements::attr::CHEMIN),
        r"%USERPROFILE%\Downloads\AnyDesk.exe"
    );
    assert!(
        any.attributs_suivis
            .contains(telechargements::attr::SIGNATURE)
    );
    assert_eq!(
        par_cle(&s, "telecharge:installateur.msi").verdict,
        Verdict::Ok
    );
    assert_eq!(
        par_cle(&s, "telecharge:inconnu.exe").verdict,
        Verdict::NonEvalue
    );
}

#[test]
fn sans_dossier_telechargements() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let s = ModuleTelechargements::new(Arc::new(VerificateurMemoire::new()))
        .analyser(&ctx(d.path(), RegistreMemoire::new()))
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty());
    assert!(s.avertissements.is_empty());
    let _: PathBuf = d.path().join("rien");
}

mod robustesse {
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn jamais_de_panique(a in ".{0,60}") {
            let _ = super::raccourcis::arguments_nettoyes(&a);
            let _ = super::raccourcis::motifs_arguments(&a);
            let _ = super::sans_requete(&a);
        }

        #[test]
        fn dates_toujours_formees(s in any::<u64>()) {
            let d = super::date_iso(s % 10_000_000_000);
            prop_assert_eq!(d.len(), 10);
        }
    }
}

#[test]
fn diwall_ne_se_signale_pas_lui_meme() {
    let d = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let r = d.path();
    // Le vrai, puis un faux qui en prend le nom.
    ecrire(
        &r.join("Downloads/diwall-0.1.6-windows-x64.exe"),
        b"MZ diwall",
    );
    ecrire(&r.join("Downloads/diwall.exe"), b"MZ autre!");
    let mut c = ctx(r, RegistreMemoire::new());
    c.env.poste.diwall = Some(r.join("Downloads/diwall-0.1.6-windows-x64.exe"));
    let v = noyau::VerificateurMemoire::new()
        .non_signe(r.join("Downloads/diwall-0.1.6-windows-x64.exe"), None)
        .non_signe(r.join("Downloads/diwall.exe"), Some("Diwall"));
    let s = ModuleTelechargements::new(std::sync::Arc::new(v))
        .analyser(&c)
        .unwrap_or_else(|e| panic!("{e}"));
    let vrai = par_cle(&s, "telecharge:diwall-0.1.6-windows-x64.exe");
    assert_eq!(vrai.verdict, Verdict::Ok);
    assert_eq!(codes(vrai), [noyau::codes::DIWALL]);
    let faux = par_cle(&s, "telecharge:diwall.exe");
    assert_eq!(faux.verdict, Verdict::AVerifier);
}
