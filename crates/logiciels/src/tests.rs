#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use noyau::{
    Annulation, Contexte, Element, Environnement, EtatSignature, Genre, InfoFichier, Module,
    RegistreMemoire, Ruche, Valeur, Verdict, VerificateurMemoire,
};

use crate::programmes::date_installation;
use crate::services::{self, CLE_SERVICES};
use crate::{ModuleLogiciels, attr, motifs};

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_HKCU: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// Chemin sous la racine, `\\` étant un séparateur sur tous les systèmes.
fn sous(racine: &Path, relatif: &str) -> PathBuf {
    relatif
        .split('\\')
        .fold(racine.to_path_buf(), |p, c| p.join(c))
}

fn texte(racine: &Path, relatif: &str) -> String {
    sous(racine, relatif).to_string_lossy().into_owned()
}

/// Crée un fichier vide sous la racine et rend son chemin.
fn fichier(racine: &Path, relatif: &str) -> PathBuf {
    let p = sous(racine, relatif);
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).unwrap();
    }
    std::fs::write(&p, b"MZ").unwrap();
    p
}

fn service(r: RegistreMemoire, nom: &str, type_: u64, image: &str, start: u64) -> RegistreMemoire {
    let cle = format!("{CLE_SERVICES}\\{nom}");
    r.avec_entier(Ruche::Machine, &cle, "Type", type_)
        .avec_entier(Ruche::Machine, &cle, "Start", start)
        .avec_valeur(Ruche::Machine, &cle, "ImagePath", image)
}

fn analyser(racine: &Path, registre: RegistreMemoire, v: VerificateurMemoire) -> Vec<Element> {
    let ctx = Contexte {
        env: Environnement::sous_racine(racine, Arc::new(registre)),
        annulation: Annulation::new(),
    };
    ModuleLogiciels::new(Arc::new(v))
        .analyser(&ctx)
        .unwrap()
        .elements
}

fn trouver<'a>(elements: &'a [Element], cle: &str) -> &'a Element {
    elements
        .iter()
        .find(|e| e.cle.as_str() == cle)
        .unwrap_or_else(|| panic!("{cle} absent"))
}

fn codes(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

#[test]
fn dates_d_installation() {
    assert_eq!(date_installation("20261216").as_deref(), Some("2026-12-16"));
    assert_eq!(
        date_installation(" 20240101 ").as_deref(),
        Some("2024-01-01")
    );
    for faux in [
        "",
        "2026121",
        "202612160",
        "2026-12-1",
        "20261316",
        "18000101",
        "2026é216",
    ] {
        assert_eq!(date_installation(faux), None, "{faux}");
    }
}

#[test]
fn programmes_comme_les_applications_installees() {
    let racine = Path::new("/r");
    let r = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\{{ABC}}"),
            "DisplayName",
            "Lecteur PDF",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\{{ABC}}"),
            "Publisher",
            "Éditeur SA",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\{{ABC}}"),
            "DisplayVersion",
            "4.2",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\{{ABC}}"),
            "InstallDate",
            "20261201",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\{{ABC}}"),
            "InstallLocation",
            &format!("\"{}\"", texte(racine, r"Program Files\PDF")),
        )
        // Composant système, mise à jour, entrée sans nom : écartés.
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\Pilote"),
            "DisplayName",
            "Pilote",
        )
        .avec_entier(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\Pilote"),
            "SystemComponent",
            1,
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\KB1"),
            "DisplayName",
            "Correctif",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL}\KB1"),
            "ParentKeyName",
            "Office",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL_32}\Maj"),
            "DisplayName",
            "Mise à jour",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL_32}\Maj"),
            "ReleaseType",
            "Security Update",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{UNINSTALL_32}\Vide"),
            "Publisher",
            "X",
        )
        .avec_valeur(
            Ruche::Utilisateur,
            &format!(r"{UNINSTALL_HKCU}\Chat"),
            "DisplayName",
            "Messagerie",
        );
    let elements = analyser(racine, r, VerificateurMemoire::new());
    let programmes: Vec<_> = elements
        .iter()
        .filter(|e| e.genre == Genre::ProgrammeInstalle)
        .collect();
    assert_eq!(programmes.len(), 2, "{programmes:?}");

    let pdf = trouver(&elements, "programme:hklm64/{abc}");
    assert_eq!(pdf.libelle, "Lecteur PDF");
    assert_eq!(pdf.texte(attr::EDITEUR_PROGRAMME), Some("Éditeur SA"));
    assert_eq!(pdf.texte(attr::VERSION), Some("4.2"));
    assert_eq!(pdf.texte(attr::DATE_INSTALLATION), Some("2026-12-01"));
    assert_eq!(pdf.texte(attr::DOSSIER), Some(r"%ProgramFiles%\PDF"));
    assert_eq!(pdf.texte(attr::PORTEE), Some("machine"));
    // Nouveauté ≠ alerte : aucun signe, donc pas « À vérifier ».
    assert_eq!(pdf.verdict, Verdict::NonEvalue);
    assert!(pdf.motifs.is_empty());
    assert!(pdf.attributs_suivis.contains(attr::EDITEUR_PROGRAMME));
    assert!(!pdf.attributs_suivis.contains(attr::VERSION));

    let chat = trouver(&elements, "programme:hkcu/chat");
    assert_eq!(chat.texte(attr::PORTEE), Some("utilisateur"));
    assert_eq!(chat.valeur(attr::EDITEUR_PROGRAMME), Some(&Valeur::Inconnu));
}

#[test]
fn programme_installe_dans_un_dossier_expose() {
    let racine = Path::new("/r");
    let cle = format!(r"{UNINSTALL_HKCU}\Outil");
    let r = RegistreMemoire::new()
        .avec_valeur(Ruche::Utilisateur, &cle, "DisplayName", "Outil")
        .avec_valeur(
            Ruche::Utilisateur,
            &cle,
            "InstallLocation",
            &texte(racine, r"Downloads\outil"),
        )
        .avec_valeur(
            Ruche::Utilisateur,
            &format!(r"{UNINSTALL_HKCU}\Temp"),
            "DisplayName",
            "Temporaire",
        )
        .avec_valeur(
            Ruche::Utilisateur,
            &format!(r"{UNINSTALL_HKCU}\Temp"),
            "InstallLocation",
            &texte(racine, r"LocalAppData\Temp\x"),
        );
    let elements = analyser(racine, r, VerificateurMemoire::new());
    for cle in ["programme:hkcu/outil", "programme:hkcu/temp"] {
        let e = trouver(&elements, cle);
        assert_eq!(e.verdict, Verdict::AVerifier);
        assert_eq!(codes(e), [motifs::PROGRAMME_DOSSIER_EXPOSE]);
    }
}

#[test]
fn services_hors_du_dossier_de_windows() {
    let temp = tempfile_racine();
    let racine = temp.path();
    let agent = fichier(racine, r"Program Files\Agent\agent.exe");
    let dll = fichier(racine, r"Program Files\Hote\hote.dll");
    let r = RegistreMemoire::new();
    let r = service(
        r,
        "Agent",
        0x10,
        &format!("\"{}\" --service", agent.display()),
        2,
    )
    .avec_valeur(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Agent"),
        "DisplayName",
        "Agent de mise à jour",
    )
    .avec_valeur(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Agent"),
        "ObjectName",
        "LocalSystem",
    )
    .avec_entier(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Agent"),
        "DelayedAutostart",
        1,
    );
    // Service hébergé par svchost : la DLL est le fichier jugé.
    let r = service(
        r,
        "Hote",
        0x20,
        r"%SystemRoot%\System32\svchost.exe -k hote",
        3,
    )
    .avec_valeur(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Hote\Parameters"),
        "ServiceDll",
        &dll.display().to_string(),
    )
    .avec_valeur(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Hote"),
        "DisplayName",
        "@%SystemRoot%\\system32\\x.dll,-100",
    );
    // Écartés : composant de Windows, pilote, instance par utilisateur,
    // service sans programme.
    let r = service(r, "Spooler", 0x10, r"%SystemRoot%\System32\spoolsv.exe", 2);
    let r = service(
        r,
        "PiloteX",
        0x1,
        &texte(racine, r"Program Files\X\x.sys"),
        3,
    );
    let r = service(r, "AppSvc_1a2b3", 0xE0, &agent.display().to_string(), 3);
    let r = r.avec_entier(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\SansImage"),
        "Type",
        0x10,
    );

    let spouleur = fichier(racine, r"Windows\System32\spoolsv.exe");
    let v = VerificateurMemoire::new()
        .signe(&agent, "Éditeur SA")
        .signe(&dll, "Autre éditeur")
        .signe(&spouleur, "Microsoft Windows");
    let elements = analyser(racine, r, v);
    let noms: Vec<_> = elements
        .iter()
        .filter(|e| e.genre == Genre::Service)
        .map(|e| e.cle.as_str())
        .collect();
    assert_eq!(noms, ["service:agent", "service:hote"]);

    let a = trouver(&elements, "service:agent");
    assert_eq!(a.libelle, "Agent de mise à jour");
    assert_eq!(a.verdict, Verdict::Ok);
    assert_eq!(a.texte(attr::EDITEUR), Some("Éditeur SA"));
    assert_eq!(a.texte(attr::SIGNATURE), Some("valide"));
    assert_eq!(a.texte(attr::TYPE_DEMARRAGE), Some("automatiqueDiffere"));
    assert_eq!(a.texte(attr::COMPTE), Some("LocalSystem"));
    // Le registre en mémoire rend les noms de clé en minuscules.
    assert_eq!(a.texte(attr::NOM_SERVICE), Some("agent"));
    assert_eq!(
        a.valeur(attr::FICHIER_PRESENT),
        Some(&Valeur::Booleen(true))
    );
    assert!(a.attributs_suivis.contains(attr::TYPE_DEMARRAGE));

    let h = trouver(&elements, "service:hote");
    assert_eq!(h.libelle, "hote");
    assert_eq!(h.texte(attr::TYPE_DEMARRAGE), Some("manuel"));
    assert_eq!(h.texte(attr::CIBLE), Some(r"%ProgramFiles%\Hote\hote.dll"));
    assert_eq!(h.texte(attr::EDITEUR), Some("Autre éditeur"));
}

/// Décision D14 : le dossier de Windows ne suffit plus, il faut aussi la
/// signature de Microsoft.
#[test]
fn services_ranges_dans_windows() {
    let temp = tempfile_racine();
    let racine = temp.path();
    let action1 = fichier(racine, r"Windows\Action1\action1_agent.exe");
    let pirate = fichier(racine, r"Windows\Temp\syscache.exe");
    let dll = fichier(racine, r"Windows\System32\normale.dll");
    let cmd = fichier(racine, r"Windows\System32\cmd.exe");
    let r = RegistreMemoire::new();
    let r = service(r, "A1Agent", 0x10, &action1.display().to_string(), 2);
    let r = service(r, "SysCache", 0x10, &pirate.display().to_string(), 2);
    // Un relais signé par Microsoft ne blanchit pas ce qu'il lance.
    let r = service(
        r,
        "Relais",
        0x10,
        &format!("{} /c {}", cmd.display(), pirate.display()),
        2,
    );
    let r = service(
        r,
        "Normal",
        0x20,
        r"%SystemRoot%\System32\svchost.exe -k netsvcs",
        2,
    )
    .avec_valeur(
        Ruche::Machine,
        &format!(r"{CLE_SERVICES}\Normal\Parameters"),
        "ServiceDll",
        r"%SystemRoot%\System32\normale.dll",
    );
    let r = service(r, "Disparu", 0x10, r"%SystemRoot%\absent.exe", 2);
    let v = VerificateurMemoire::new()
        .signe(&action1, "Action1 Corporation")
        .signe(&dll, "Microsoft Windows")
        .signe(&cmd, "Microsoft Windows")
        .non_signe(&pirate, None);
    let elements = analyser(racine, r, v);
    let cles: Vec<_> = elements.iter().map(|e| e.cle.as_str()).collect();
    assert_eq!(
        cles,
        [
            "service:a1agent",
            "service:disparu",
            "service:relais",
            "service:syscache"
        ]
    );
    assert_eq!(elements[0].verdict, Verdict::Ok);
    assert_eq!(elements[1].verdict, Verdict::NonEvalue);
    for e in &elements[2..] {
        assert_eq!(e.verdict, Verdict::AVerifier, "{}", e.cle.as_str());
        assert_eq!(e.motifs[0].code, motifs::SERVICE_NON_SIGNE);
    }
}

/// Téléchargements déplacé dans OneDrive : le vrai dossier compte, l'ancien
/// aussi.
#[test]
fn programme_installe_dans_telechargements_deplace() {
    let racine = Path::new("/r");
    let mut r = RegistreMemoire::new().avec_valeur(
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders",
        "{374DE290-123F-4565-9164-39C4925E467B}",
        r"%USERPROFILE%\OneDrive\Telechargements",
    );
    for (nom, dossier) in [
        ("A", r"OneDrive\Telechargements\A"),
        ("B", r"Downloads\B"),
        ("C", r"OneDrive\C"),
    ] {
        let cle = format!(r"{UNINSTALL}\{nom}");
        r = r
            .avec_valeur(Ruche::Machine, &cle, "DisplayName", nom)
            .avec_valeur(
                Ruche::Machine,
                &cle,
                "InstallLocation",
                &texte(racine, dossier),
            );
    }
    let verdicts: Vec<_> = analyser(racine, r, VerificateurMemoire::new())
        .iter()
        .map(|e| e.verdict)
        .collect();
    assert_eq!(
        verdicts,
        [Verdict::AVerifier, Verdict::AVerifier, Verdict::NonEvalue]
    );
}

#[test]
fn verdicts_des_services() {
    let racine = Path::new("/r");
    let env = Environnement::sous_racine(racine, Arc::new(RegistreMemoire::new()));
    let s = |relatif: &str| services::ServiceLu {
        nom: "s".into(),
        libelle: "s".into(),
        commande: relatif.into(),
        programme: Some(sous(racine, relatif)),
        cible: Some(sous(racine, relatif)),
        detour: None,
        dans_windows: false,
        type_demarrage: "automatique",
        compte: None,
    };
    let info = |signature| InfoFichier {
        signature,
        signataire: None,
        editeur_declare: None,
    };
    let juger = |relatif: &str, sig| {
        let (v, m) = services::juger(&s(relatif), &info(sig), &env);
        (v, m.into_iter().map(|m| m.code).collect::<Vec<_>>())
    };
    assert_eq!(
        juger(r"Program Files\a.exe", EtatSignature::Valide),
        (Verdict::Ok, vec![])
    );
    assert_eq!(
        juger(r"Program Files\a.exe", EtatSignature::NonSigne),
        (
            Verdict::AVerifier,
            vec![motifs::SERVICE_NON_SIGNE.to_owned()]
        )
    );
    assert_eq!(
        juger(r"Program Files\a.exe", EtatSignature::Invalide),
        (
            Verdict::AVerifier,
            vec![motifs::SERVICE_SIGNATURE_INVALIDE.to_owned()]
        )
    );
    // Fichier absent ou illisible : rien à conclure.
    assert_eq!(
        juger(r"Program Files\a.exe", EtatSignature::Inconnue),
        (Verdict::NonEvalue, vec![])
    );
    // Dans le profil : la règle du démarrage suffit, pas de doublon.
    assert_eq!(
        juger(r"AppData\x\a.exe", EtatSignature::NonSigne),
        (
            Verdict::AVerifier,
            vec!["nonSigneDossierUtilisateur".to_owned()]
        )
    );
    // Dossier temporaire : signalé même signé.
    let (v, m) = juger(r"LocalAppData\Temp\a.exe", EtatSignature::Valide);
    assert_eq!(v, Verdict::AVerifier);
    assert_eq!(m, ["cheminTemporaire"]);
}

#[test]
fn programme_de_service_absent() {
    let temp = tempfile_racine();
    let racine = temp.path();
    let r = service(
        RegistreMemoire::new(),
        "Fantome",
        0x10,
        &texte(racine, r"Program Files\F\f.exe"),
        2,
    );
    // Même déclaré signé, un fichier absent n'est pas vérifié.
    let v = VerificateurMemoire::new().signe(sous(racine, r"Program Files\F\f.exe"), "X");
    let elements = analyser(racine, r, v);
    let f = trouver(&elements, "service:fantome");
    assert_eq!(f.verdict, Verdict::NonEvalue);
    assert_eq!(
        f.valeur(attr::FICHIER_PRESENT),
        Some(&Valeur::Booleen(false))
    );
    assert_eq!(f.texte(attr::SIGNATURE), Some("inconnue"));
}

#[test]
fn registre_illisible_donne_un_avertissement() {
    let r = RegistreMemoire::new()
        .avec_cle_illisible(Ruche::Machine, UNINSTALL)
        .avec_cle_illisible(Ruche::Machine, CLE_SERVICES);
    let ctx = Contexte {
        env: Environnement::sous_racine(Path::new("/r"), Arc::new(r)),
        annulation: Annulation::new(),
    };
    let sortie = ModuleLogiciels::new(Arc::new(VerificateurMemoire::new()))
        .analyser(&ctx)
        .unwrap();
    assert!(sortie.elements.is_empty());
    assert_eq!(sortie.avertissements.len(), 2);
    assert!(
        sortie
            .avertissements
            .iter()
            .all(|a| a.code == "registreIllisible")
    );
}

#[test]
fn analyse_annulee_avant_les_signatures() {
    let temp = tempfile_racine();
    let racine = temp.path();
    let agent = fichier(racine, r"Program Files\Agent\agent.exe");
    let r = service(
        RegistreMemoire::new(),
        "Agent",
        0x10,
        &agent.display().to_string(),
        2,
    );
    let annulation = Annulation::new();
    annulation.annuler();
    let ctx = Contexte {
        env: Environnement::sous_racine(racine, Arc::new(r)),
        annulation,
    };
    let sortie = ModuleLogiciels::new(Arc::new(VerificateurMemoire::new()))
        .analyser(&ctx)
        .unwrap();
    assert!(sortie.elements.is_empty());
}

fn tempfile_racine() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

mod robustesse {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn aucune_panique_sur_le_registre(
            nom in "\\PC{0,30}",
            affiche in "\\PC{0,60}",
            image in "\\PC{0,120}",
            date in "\\PC{0,12}",
            type_ in any::<u64>(),
        ) {
            let r = RegistreMemoire::new()
                .avec_valeur(Ruche::Machine, &format!(r"{UNINSTALL}\{nom}"), "DisplayName", &affiche)
                .avec_valeur(Ruche::Machine, &format!(r"{UNINSTALL}\{nom}"), "InstallDate", &date)
                .avec_valeur(Ruche::Machine, &format!(r"{UNINSTALL}\{nom}"), "InstallLocation", &image)
                .avec_entier(Ruche::Machine, &format!(r"{CLE_SERVICES}\{nom}"), "Type", type_)
                .avec_valeur(Ruche::Machine, &format!(r"{CLE_SERVICES}\{nom}"), "ImagePath", &image)
                .avec_valeur(Ruche::Machine, &format!(r"{CLE_SERVICES}\{nom}\Parameters"), "ServiceDll", &affiche);
            let _ = analyser(Path::new("/inexistant/diwall"), r, VerificateurMemoire::new());
            let _ = date_installation(&date);
        }
    }
}
