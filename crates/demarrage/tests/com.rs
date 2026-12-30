//! Tâches dont l'action est un objet COM : retrouver ce qui est lancé, que
//! l'objet soit une DLL, un programme ou un service.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use demarrage::ModuleDemarrage;
use noyau::{
    Annulation, Contexte, Environnement, Module, RegistreMemoire, Ruche, Verdict,
    VerificateurMemoire,
};

const CLSID: &str = "{72566E27-1ABB-4EB3-B4F0-EB431CB1CB32}";
const APPID: &str = "{11111111-1ABB-4EB3-B4F0-EB431CB1CB32}";

/// Verdict de la tâche Microsoft ; `None` si elle n'est pas listée, donc
/// reconnue comme venant de Windows.
fn verdict(registre: RegistreMemoire) -> Option<Verdict> {
    let dossier = tempfile::tempdir().unwrap();
    let racine = dossier.path().join("poste");
    let systeme32 = racine.join("Windows/System32");
    let taches = systeme32.join("Tasks/Microsoft/Windows/Exemple");
    std::fs::create_dir_all(&taches).unwrap();
    std::fs::write(
        taches.join("Com"),
        format!(
            "<Task><Triggers><LogonTrigger/></Triggers><Actions><ComHandler>\
             <ClassId>{CLSID}</ClassId></ComHandler></Actions></Task>"
        ),
    )
    .unwrap();
    let mut signatures = VerificateurMemoire::new();
    for nom in ["service.dll", "service.exe", "svchost.exe"] {
        std::fs::write(systeme32.join(nom), "MZ").unwrap();
        signatures = signatures.signe(systeme32.join(nom), "Microsoft Windows");
    }
    std::fs::write(systeme32.join("autre.exe"), "MZ").unwrap();
    signatures = signatures.non_signe(systeme32.join("autre.exe"), None);
    let ctx = Contexte {
        env: Environnement::sous_racine(&racine, Arc::new(registre)),
        annulation: Annulation::new(),
    };
    ModuleDemarrage::new(Arc::new(signatures))
        .analyser(&ctx)
        .unwrap()
        .elements
        .iter()
        .find(|e| e.cle.as_str().ends_with("exemple/com"))
        .map(|e| e.verdict)
}

fn service(valeurs: &[(&str, &str, &str)]) -> RegistreMemoire {
    let mut r = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            &format!(r"Software\Classes\CLSID\{CLSID}"),
            "AppID",
            APPID,
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"Software\Classes\AppID\{APPID}"),
            "LocalService",
            "Exemple",
        );
    for (sous, nom, valeur) in valeurs {
        let cle = format!(r"SYSTEM\CurrentControlSet\Services\Exemple{sous}");
        r = r.avec_valeur(Ruche::Machine, &cle, nom, valeur);
    }
    r
}

#[test]
fn programme_ou_service_de_windows_reconnu() {
    let programme = RegistreMemoire::new().avec_valeur(
        Ruche::Machine,
        &format!(r"Software\Classes\CLSID\{CLSID}\LocalServer32"),
        "",
        r"%SystemRoot%\System32\service.exe -Embedding",
    );
    assert_eq!(verdict(programme), None);
    let svchost = ("", "ImagePath", r"%SystemRoot%\System32\svchost.exe -k x");
    let dll = (
        r"\Parameters",
        "ServiceDll",
        r"%SystemRoot%\System32\service.dll",
    );
    assert_eq!(verdict(service(&[svchost, dll])), None);
    let exe = ("", "ImagePath", r"%SystemRoot%\System32\service.exe");
    assert_eq!(verdict(service(&[exe])), None);
}

#[test]
fn cible_inconnue_ou_detournee_reste_visible() {
    assert_eq!(verdict(RegistreMemoire::new()), Some(Verdict::NonEvalue));
    // `svchost` sans DLL connue : sa signature ne prouve rien.
    let svchost = ("", "ImagePath", r"%SystemRoot%\System32\svchost.exe -k x");
    assert_eq!(verdict(service(&[svchost])), Some(Verdict::NonEvalue));
    // Le programme inscrit pour l'utilisateur l'emporte sur celui du PC.
    let detourne = service(&[("", "ImagePath", r"%SystemRoot%\System32\service.exe")]).avec_valeur(
        Ruche::Utilisateur,
        &format!(r"Software\Classes\CLSID\{CLSID}\LocalServer32"),
        "",
        r"%SystemRoot%\System32\autre.exe",
    );
    assert!(verdict(detourne).is_some_and(|v| v != Verdict::Ok));
}
