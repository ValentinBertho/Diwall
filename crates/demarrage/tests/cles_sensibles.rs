//! `Winlogon`, débogueurs IFEO et `AppInit_DLLs` sur un poste fictif :
//! fichiers factices dans un `TempDir`, registre et signatures en mémoire.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use demarrage::ModuleDemarrage;
use noyau::{
    Annulation, Contexte, Element, Environnement, Module, RegistreMemoire, Ruche, SortieModule,
    Valeur, Verdict, VerificateurMemoire,
};

const WINLOGON: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon";
const IFEO: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
const IFEO_32: &str =
    r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Image File Execution Options";
const WINDOWS: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Windows";
const WINDOWS_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows NT\CurrentVersion\Windows";

fn verificateur(r: &Path) -> VerificateurMemoire {
    let mut v = VerificateurMemoire::new();
    for (f, signataire) in [
        ("Windows/explorer.exe", Some("Microsoft Windows")),
        ("Windows/System32/userinit.exe", Some("Microsoft Windows")),
        ("Windows/System32/cmd.exe", Some("Microsoft Windows")),
        ("Windows/System32/crochet.dll", None),
        ("Windows/SysWOW64/crochet.dll", Some("Éditeur SAS")),
        ("Program Files/Outil/remplace.exe", Some("Éditeur SAS")),
        ("AppData/x/espion.exe", None),
        ("AppData/x/espion.dll", None),
    ] {
        let chemin = r.join(f);
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        std::fs::write(&chemin, b"MZ").unwrap();
        v = match signataire {
            Some(s) => v.signe(chemin, s),
            None => v.non_signe(chemin, None),
        };
    }
    v
}

fn analyser(registre: RegistreMemoire) -> (SortieModule, BTreeMap<String, Element>) {
    let temp = tempfile::tempdir().unwrap();
    let v = verificateur(temp.path());
    let ctx = Contexte {
        env: Environnement::sous_racine(temp.path(), Arc::new(registre)),
        annulation: Annulation::new(),
    };
    let s = ModuleDemarrage::new(Arc::new(v)).analyser(&ctx).unwrap();
    let m = s
        .elements
        .iter()
        .map(|e| (e.cle.as_str().to_owned(), e.clone()))
        .collect();
    (s, m)
}

fn motifs(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

/// Valeurs d'un Windows neuf : rien à montrer.
#[test]
fn valeurs_normales_de_windows_ignorees() {
    let hklm = Ruche::Machine;
    let (s, _) = analyser(
        RegistreMemoire::new()
            .avec_valeur(hklm, WINLOGON, "Shell", "explorer.exe")
            .avec_valeur(
                hklm,
                WINLOGON,
                "Userinit",
                r"%SystemRoot%\System32\userinit.exe,",
            )
            .avec_valeur(hklm, WINDOWS, "AppInit_DLLs", "")
            .avec_entier(hklm, WINDOWS, "LoadAppInit_DLLs", 0)
            .avec_entier(
                hklm,
                &format!(r"{IFEO}\chrome.exe"),
                "MitigationOptions",
                256,
            ),
    );
    assert_eq!(s.elements, []);
    assert_eq!(s.avertissements, []);
}

#[test]
fn programme_ajoute_a_l_ouverture_de_session() {
    let (_, m) = analyser(
        RegistreMemoire::new()
            .avec_valeur(
                Ruche::Machine,
                WINLOGON,
                "Shell",
                r"explorer.exe, %APPDATA%\x\espion.exe",
            )
            .avec_valeur(
                Ruche::Machine,
                WINLOGON,
                "Userinit",
                r#"%SystemRoot%\System32\userinit.exe,"%ProgramFiles%\Outil\remplace.exe","#,
            )
            .avec_valeur(
                Ruche::Utilisateur,
                WINLOGON,
                "Shell",
                r"%APPDATA%\x\espion.exe",
            ),
    );
    let shell = &m["demarrage:winlogon/hklm/shell"];
    assert_eq!(shell.verdict, Verdict::AVerifier);
    assert_eq!(motifs(shell), ["nonSigneDossierUtilisateur"]);
    assert_eq!(shell.texte("cible"), Some(r"%APPDATA%\x\espion.exe"));
    assert_eq!(
        shell.texte("commande"),
        Some(r"explorer.exe, %APPDATA%\x\espion.exe")
    );
    assert_eq!(
        shell.parent.as_ref().unwrap().as_str(),
        "emplacement:winlogon/hklm"
    );
    // Ajout signé : montré, sans alerte, comme les autres programmes lancés.
    let userinit = &m["demarrage:winlogon/hklm/userinit"];
    assert_eq!((userinit.verdict, motifs(userinit)), (Verdict::Ok, vec![]));
    let utilisateur = &m["demarrage:winlogon/hkcu/shell"];
    assert_eq!(utilisateur.verdict, Verdict::AVerifier);
}

#[test]
fn programme_lance_a_la_place_d_un_autre() {
    let hklm = Ruche::Machine;
    let espion = r"%APPDATA%\x\espion.exe";
    let (_, m) = analyser(
        RegistreMemoire::new()
            .avec_valeur(hklm, &format!(r"{IFEO}\outil.exe"), "Debugger", espion)
            // Même clé vue en 32 bits : une seule entrée.
            .avec_valeur(hklm, &format!(r"{IFEO_32}\outil.exe"), "Debugger", espion)
            .avec_valeur(
                hklm,
                &format!(r"{IFEO}\taskmgr.exe"),
                "Debugger",
                r#""%ProgramFiles%\Outil\remplace.exe""#,
            )
            .avec_valeur(
                hklm,
                &format!(r"{IFEO_32}\regedit.exe"),
                "Debugger",
                "cmd.exe",
            ),
    );
    let outil = &m["demarrage:ifeo/hklm/outil.exe"];
    assert_eq!(outil.verdict, Verdict::AVerifier);
    assert_eq!(motifs(outil), ["nonSigneDossierUtilisateur"]);
    assert_eq!(outil.texte("commande"), Some(espion));
    // Nommée d'après ce qui est lancé, pas d'après le programme remplacé.
    assert_eq!(outil.libelle, "espion.exe (outil.exe)");
    assert!(!m.contains_key("demarrage:ifeo/hklm32/outil.exe"));
    assert_eq!(m["demarrage:ifeo/hklm/taskmgr.exe"].verdict, Verdict::Ok);
    // Une console à la place d'un programme : signée, mais pas « OK ».
    let console = &m["demarrage:ifeo/hklm32/regedit.exe"];
    assert_eq!(console.verdict, Verdict::NonEvalue);
    assert_eq!(motifs(console), ["lancementOpaque"]);
}

/// Décision D20 : à la place d'un outil d'accessibilité, tout programme est
/// à vérifier, même signé : il s'ouvre sur l'écran de connexion.
#[test]
fn outil_d_accessibilite_remplace() {
    let hklm = Ruche::Machine;
    let (_, m) = analyser(
        RegistreMemoire::new()
            .avec_valeur(
                hklm,
                &format!(r"{IFEO}\sethc.exe"),
                "Debugger",
                r"%SystemRoot%\System32\cmd.exe",
            )
            .avec_valeur(
                hklm,
                &format!(r"{IFEO}\utilman.exe"),
                "Debugger",
                r#""%ProgramFiles%\Outil\remplace.exe""#,
            )
            .avec_valeur(
                hklm,
                &format!(r"{IFEO}\osk.exe"),
                "Debugger",
                r"%APPDATA%\x\espion.exe",
            ),
    );
    let console = &m["demarrage:ifeo/hklm/sethc.exe"];
    assert_eq!(console.verdict, Verdict::AVerifier);
    // Le motif précis remplace « programme non identifié ».
    assert_eq!(motifs(console), ["accessibiliteRemplacee"]);
    assert_eq!(console.motifs[0].source.as_deref(), Some("sethc.exe"));
    let signe = &m["demarrage:ifeo/hklm/utilman.exe"];
    assert_eq!(signe.verdict, Verdict::AVerifier);
    assert_eq!(motifs(signe), ["accessibiliteRemplacee"]);
    // Les autres motifs restent.
    assert_eq!(
        motifs(&m["demarrage:ifeo/hklm/osk.exe"]),
        ["accessibiliteRemplacee", "nonSigneDossierUtilisateur"]
    );
}

#[test]
fn bibliotheques_chargees_dans_les_programmes() {
    let hklm = Ruche::Machine;
    let (_, m) = analyser(
        RegistreMemoire::new()
            .avec_valeur(
                hklm,
                WINDOWS,
                "AppInit_DLLs",
                r"crochet.dll,%APPDATA%\x\espion.dll",
            )
            .avec_entier(hklm, WINDOWS, "LoadAppInit_DLLs", 1)
            // Nom seul en 32 bits : cherché dans SysWOW64.
            .avec_valeur(hklm, WINDOWS_32, "AppInit_DLLs", "crochet.dll"),
    );
    let dll = &m["demarrage:appinit/hklm/appinit_dlls"];
    assert_eq!(dll.verdict, Verdict::AVerifier);
    assert_eq!(motifs(dll), ["nonSigneDossierUtilisateur"]);
    assert_eq!(dll.texte("cible"), Some(r"%APPDATA%\x\espion.dll"));
    assert_eq!(dll.valeur("chargee"), Some(&Valeur::Booleen(true)));
    let dll32 = &m["demarrage:appinit/hklm32/appinit_dlls"];
    assert_eq!(
        dll32.texte("cible"),
        Some(r"%SystemRoot%\SysWOW64\crochet.dll")
    );
    assert_eq!(dll32.verdict, Verdict::Ok);
    assert_eq!(dll32.valeur("chargee"), Some(&Valeur::Booleen(false)));
}

#[test]
fn cles_illisibles_sans_erreur() {
    let (s, _) = analyser(
        RegistreMemoire::new()
            .avec_cle_refusee(Ruche::Machine, WINLOGON)
            .avec_cle_illisible(Ruche::Machine, IFEO)
            .avec_cle_illisible(Ruche::Machine, WINDOWS),
    );
    assert!(s.elements.is_empty());
    for cle in [WINLOGON, IFEO, WINDOWS] {
        let chemin = format!(r"HKLM\{cle}");
        assert!(
            s.avertissements
                .iter()
                .any(|a| a.chemin.as_deref() == Some(chemin.as_str())),
            "{cle}"
        );
    }
}
