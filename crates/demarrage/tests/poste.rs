//! Tests de bout en bout du module « démarrage » sur un poste fictif.
//!
//! Le poste est construit dans un `TempDir` (dossiers, exécutables factices,
//! raccourcis générés, fichiers de tâches en UTF-16), le registre est en
//! mémoire et la vérification de signature est simulée : rien ne touche au
//! vrai système.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use demarrage::ModuleDemarrage;
use demarrage::lnk::pour_tests::raccourci;
use noyau::{
    Annulation, Contexte, Element, Environnement, Genre, Module, RegistreMemoire, Ruche,
    SortieModule, Valeur, Verdict, VerificateurMemoire,
};
use sha2::{Digest, Sha256};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_ONCE: &str = r"Software\Microsoft\Windows\CurrentVersion\RunOnce";
const RUN_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const STRATEGIE: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run";

struct Poste {
    _temp: tempfile::TempDir,
    racine: PathBuf,
}

fn ecrire(chemin: &Path, contenu: &[u8]) {
    if let Some(d) = chemin.parent() {
        std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(chemin, contenu).unwrap_or_else(|e| panic!("{e}"));
}

fn utf16(s: &str) -> Vec<u8> {
    let mut o = vec![0xFF, 0xFE];
    o.extend(s.encode_utf16().flat_map(|u| u.to_le_bytes()));
    o
}

fn tache_exec(commande: &str, declencheur: &str, autres: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Auteur</Author></RegistrationInfo>
  <Triggers><{declencheur}/></Triggers>
  {autres}
  <Actions Context="Author"><Exec><Command>{commande}</Command></Exec></Actions>
</Task>"#
    )
}

fn tache_com(clsid: &str) -> String {
    format!(
        r#"<Task><Triggers><LogonTrigger/></Triggers>
  <Actions><ComHandler><ClassId>{clsid}</ClassId></ComHandler></Actions></Task>"#
    )
}

const CLSID_MS: &str = "{11111111-0000-0000-0000-000000000001}";
const CLSID_DETOURNE: &str = "{22222222-0000-0000-0000-000000000002}";

impl Poste {
    fn nouveau() -> Self {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let racine = temp.path().join("poste");
        let p = Self {
            _temp: temp,
            racine,
        };
        let r = &p.racine;
        for f in [
            "Windows/System32/rundll32.exe",
            "Windows/System32/svchost.exe",
            "Windows/System32/defrag.exe",
            "Windows/System32/msdll.dll",
            "Windows/System32/WindowsPowerShell/v1.0/powershell.exe",
            "Program Files/Editeur/app.exe",
            "AppData/Outil/agent.exe",
            "AppData/Outil/charge.dll",
            "AppData/Microsoft/svchost.exe",
            "AppData/Scripts/lance.ps1",
            "LocalAppData/Temp/maj/maj.exe",
        ] {
            ecrire(&r.join(f), b"MZ");
        }
        // Dossier Démarrage de l'utilisateur.
        let demarrage = r.join("AppData/Microsoft/Windows/Start Menu/Programs/Startup");
        ecrire(
            &demarrage.join("Agent.lnk"),
            &raccourci(
                "C:\\Users\\x\\agent.exe",
                Some("--fond"),
                Some("%APPDATA%\\Outil\\agent.exe"),
            ),
        );
        let app = r.join("Program Files/Editeur/app.exe");
        ecrire(
            &demarrage.join("Editeur.lnk"),
            &raccourci(&app.to_string_lossy(), None, None),
        );
        ecrire(&demarrage.join("casse.lnk"), b"pas un raccourci");
        ecrire(&demarrage.join("note.vbs"), b"' script");
        ecrire(&demarrage.join("desktop.ini"), b"[.ShellClassInfo]");
        // Dossier Démarrage commun : présent mais vide.
        std::fs::create_dir_all(
            r.join("ProgramData/Microsoft/Windows/Start Menu/Programs/StartUp"),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        // Tâches planifiées.
        let taches = r.join("Windows/System32/Tasks");
        ecrire(
            &taches.join("Outil Maj"),
            &utf16(&tache_exec(
                "%APPDATA%\\Outil\\agent.exe",
                "LogonTrigger",
                "",
            )),
        );
        ecrire(
            &taches.join("Microsoft/Windows/Defrag/ScheduledDefrag"),
            &utf16(&tache_exec(
                "%windir%\\System32\\defrag.exe",
                "CalendarTrigger",
                "",
            )),
        );
        ecrire(
            &taches.join("Microsoft/Windows/Faux/Hote"),
            &utf16(&tache_exec(
                "%APPDATA%\\Microsoft\\svchost.exe",
                "BootTrigger",
                "",
            )),
        );
        ecrire(
            &taches.join("Microsoft/Windows/Com/Tache"),
            &utf16(&tache_com(CLSID_MS)),
        );
        ecrire(
            &taches.join("Editeur/Com"),
            tache_com(CLSID_DETOURNE).as_bytes(),
        );
        ecrire(&taches.join("Corrompue"), &utf16("<Task><Actions>"));
        ecrire(
            &taches.join("Desactivee"),
            tache_exec(
                &app.to_string_lossy(),
                "CalendarTrigger",
                "<Settings><Enabled>false</Enabled><Hidden>true</Hidden></Settings>",
            )
            .as_bytes(),
        );
        p
    }

    fn registre(&self) -> RegistreMemoire {
        let app = self.racine.join("Program Files/Editeur/app.exe");
        let maj = self.racine.join("LocalAppData/Temp/maj/maj.exe");
        RegistreMemoire::new()
            .avec_valeur(Ruche::Utilisateur, RUN, "Agent", "%APPDATA%\\Outil\\agent.exe --fond")
            .avec_valeur(Ruche::Utilisateur, RUN, "Editeur", &format!("\"{}\" /min", app.display()))
            .avec_valeur(Ruche::Utilisateur, RUN_ONCE, "Maj", &maj.to_string_lossy())
            .avec_valeur(Ruche::Machine, RUN.to_uppercase().as_str(), "Hote", "%APPDATA%\\Microsoft\\svchost.exe")
            .avec_valeur(Ruche::Machine, RUN, "Absent", "C:\\Inexistant\\x.exe")
            .avec_valeur(
                Ruche::Machine,
                RUN_32,
                "Script",
                "%SystemRoot%\\System32\\WindowsPowerShell\\v1.0\\powershell.exe -WindowStyle Hidden -File \"%APPDATA%\\Scripts\\lance.ps1\"",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                STRATEGIE,
                "Dll",
                "rundll32.exe %APPDATA%\\Outil\\charge.dll,Demarrer",
            )
            .avec_cle_illisible(Ruche::Machine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce")
            .avec_valeur(
                Ruche::Machine,
                &format!(r"Software\Classes\CLSID\{CLSID_MS}\InprocServer32"),
                "",
                "%SystemRoot%\\System32\\msdll.dll",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                &format!(r"Software\Classes\CLSID\{CLSID_DETOURNE}\InprocServer32"),
                "",
                "%APPDATA%\\Outil\\charge.dll",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"Software\Classes\CLSID\{CLSID_DETOURNE}\InprocServer32"),
                "",
                "%SystemRoot%\\System32\\msdll.dll",
            )
    }

    fn verificateur(&self) -> VerificateurMemoire {
        let r = &self.racine;
        VerificateurMemoire::new()
            .signe(r.join("Program Files/Editeur/app.exe"), "Éditeur SAS")
            .signe(r.join("Windows/System32/defrag.exe"), "Microsoft Windows")
            .signe(r.join("Windows/System32/msdll.dll"), "Microsoft Windows")
            .signe(r.join("Windows/System32/rundll32.exe"), "Microsoft Windows")
            .signe(r.join("LocalAppData/Temp/maj/maj.exe"), "Éditeur SAS")
            .non_signe(r.join("AppData/Outil/agent.exe"), Some("Agent SARL"))
            .non_signe(r.join("AppData/Outil/charge.dll"), None)
            .non_signe(
                r.join("AppData/Microsoft/svchost.exe"),
                Some("Microsoft Corporation"),
            )
    }

    fn analyser(&self) -> SortieModule {
        let env = Environnement::sous_racine(&self.racine, Arc::new(self.registre()));
        let ctx = Contexte {
            env,
            annulation: Annulation::new(),
        };
        ModuleDemarrage::new(Arc::new(self.verificateur()))
            .analyser(&ctx)
            .unwrap_or_else(|e| panic!("le module ne doit pas échouer : {e}"))
    }
}

fn par_cle(s: &SortieModule) -> BTreeMap<String, Element> {
    s.elements
        .iter()
        .map(|e| (e.cle.as_str().to_owned(), e.clone()))
        .collect()
}

fn element<'a>(m: &'a BTreeMap<String, Element>, cle: &str) -> &'a Element {
    m.get(cle).unwrap_or_else(|| {
        panic!(
            "élément absent : {cle} ; présents : {:?}",
            m.keys().collect::<Vec<_>>()
        )
    })
}

fn motifs(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

// ---------------------------------------------------------------- VIG-23 --

#[test]
fn vig23_etat_startup_approved_lu() {
    use demarrage::activation::{CHEMIN_DOSSIER, CHEMIN_RUN, encoder_desactivee};
    let p = Poste::nouveau();
    let mut activee = [0u8; 12];
    activee[0] = 2;
    let registre = p
        .registre()
        .avec_binaire(
            Ruche::Utilisateur,
            CHEMIN_RUN,
            "agent",
            &encoder_desactivee(42),
        )
        .avec_binaire(Ruche::Utilisateur, CHEMIN_RUN, "Editeur", &activee)
        // Même nom côté HKLM : ne doit pas déteindre sur HKCU.
        .avec_binaire(
            Ruche::Machine,
            CHEMIN_DOSSIER,
            "Agent",
            &encoder_desactivee(1),
        );
    let env = Environnement::sous_racine(&p.racine, Arc::new(registre));
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let s = ModuleDemarrage::new(Arc::new(p.verificateur()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    let m = par_cle(&s);
    let agent = element(&m, "demarrage:run/hkcu/agent");
    assert_eq!(agent.texte("etat"), Some("desactivee"));
    assert!(agent.attributs_suivis.contains("etat"));
    // Le verdict ne change pas (décision documentée dans le module).
    assert_eq!(agent.verdict, Verdict::AVerifier);
    assert_eq!(
        element(&m, "demarrage:run/hkcu/editeur").texte("etat"),
        Some("activee")
    );
    // Valeur absente : pas d'attribut (activée par défaut).
    assert_eq!(element(&m, "demarrage:run/hklm/hote").texte("etat"), None);
}

// ---------------------------------------------------------------- VIG-20 --

#[test]
fn vig20_cles_run_et_runonce_64_et_32_bits() {
    let p = Poste::nouveau();
    let s = p.analyser();
    let m = par_cle(&s);

    for c in [
        "emplacement:run/hkcu",
        "emplacement:runonce/hkcu",
        "emplacement:run/hklm",
        "emplacement:run/hklm32",
        "emplacement:strategie/hkcu",
    ] {
        assert_eq!(element(&m, c).genre, Genre::EmplacementDemarrage);
    }
    // Emplacements absents ou vides : pas de conteneur.
    assert!(!m.contains_key("emplacement:run/hkcu32"));
    assert!(!m.contains_key("emplacement:dossier/commun"));

    let agent = element(&m, "demarrage:run/hkcu/agent");
    assert_eq!(
        agent.parent.as_ref().map(|c| c.as_str()),
        Some("emplacement:run/hkcu")
    );
    assert_eq!(agent.libelle, "Agent");
    assert_eq!(agent.texte("cible"), Some("%APPDATA%\\Outil\\agent.exe"));
    assert_eq!(agent.texte("arguments"), Some("--fond"));
    assert_eq!(agent.texte("signature"), Some("nonSigne"));
    assert_eq!(agent.valeur("editeur"), Some(&Valeur::Inconnu));
    assert_eq!(agent.texte("editeurDeclare"), Some("Agent SARL"));
    for suivi in ["commande", "cible", "signature", "editeur"] {
        assert!(agent.attributs_suivis.contains(suivi), "{suivi}");
    }

    let editeur = element(&m, "demarrage:run/hkcu/editeur");
    assert_eq!(editeur.texte("editeur"), Some("Éditeur SAS"));
    assert_eq!(editeur.texte("signature"), Some("valide"));
    assert_eq!(
        editeur.texte("cible"),
        Some("%ProgramFiles%\\Editeur\\app.exe")
    );
    assert_eq!(editeur.verdict, Verdict::Ok);

    let absent = element(&m, "demarrage:run/hklm/absent");
    assert_eq!(
        absent.valeur("fichierPresent"),
        Some(&Valeur::Booleen(false))
    );
    assert_eq!(absent.texte("signature"), Some("inconnue"));
    assert_eq!(absent.verdict, Verdict::NonEvalue);

    // rundll32 : la DLL chargée est la cible, rundll32 le programme.
    let dll = element(&m, "demarrage:strategie/hkcu/dll");
    assert_eq!(dll.texte("cible"), Some("%APPDATA%\\Outil\\charge.dll"));
    assert_eq!(
        dll.texte("programme"),
        Some("%SystemRoot%\\System32\\rundll32.exe")
    );

    // Clé illisible : avertissement, pas d'erreur.
    assert!(
        s.avertissements
            .iter()
            .any(|a| a.code == "registreIllisible"
                && a.chemin.as_deref()
                    == Some(r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce"))
    );
}

#[test]
fn vig20_dossier_demarrage_et_raccourcis() {
    let p = Poste::nouveau();
    let s = p.analyser();
    let m = par_cle(&s);

    let dossier = element(&m, "emplacement:dossier/utilisateur");
    assert_eq!(
        dossier.libelle,
        "%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup"
    );
    // Raccourci : la cible « à variables » l'emporte, arguments repris.
    let agent = element(&m, "demarrage:dossier/utilisateur/agent.lnk");
    assert_eq!(agent.texte("cible"), Some("%APPDATA%\\Outil\\agent.exe"));
    assert_eq!(agent.texte("arguments"), Some("--fond"));
    let editeur = element(&m, "demarrage:dossier/utilisateur/editeur.lnk");
    assert_eq!(editeur.texte("editeur"), Some("Éditeur SAS"));
    assert_eq!(editeur.verdict, Verdict::Ok);
    // Raccourci illisible : élément conservé, avertissement émis.
    let casse = element(&m, "demarrage:dossier/utilisateur/casse.lnk");
    assert_eq!(casse.valeur("cible"), Some(&Valeur::Inconnu));
    assert!(s.avertissements.iter().any(|a| {
        a.code == "formatInattendu"
            && a.chemin
                .as_deref()
                .is_some_and(|c| c.ends_with("casse.lnk"))
    }));
    // Fichier déposé tel quel ; desktop.ini ignoré.
    assert!(m.contains_key("demarrage:dossier/utilisateur/note.vbs"));
    assert!(!m.contains_key("demarrage:dossier/utilisateur/desktop.ini"));
}

// ---------------------------------------------------------------- VIG-21 --

#[test]
fn vig21_taches_non_microsoft_avec_declencheur_et_action() {
    let p = Poste::nouveau();
    let s = p.analyser();
    let m = par_cle(&s);

    let conteneur = element(&m, "emplacement:taches");
    assert_eq!(conteneur.libelle, "%SystemRoot%\\System32\\Tasks");
    // Tâches Microsoft signées Microsoft (Exec et ComHandler) exclues.
    assert_eq!(
        conteneur.valeur("tachesMicrosoftExclues"),
        Some(&Valeur::Entier(2))
    );
    assert!(!m.contains_key("tache:microsoft/windows/defrag/scheduleddefrag"));
    assert!(!m.contains_key("tache:microsoft/windows/com/tache"));

    let maj = element(&m, "tache:outil maj");
    assert_eq!(maj.genre, Genre::TachePlanifiee);
    assert_eq!(maj.libelle, "Outil Maj");
    assert_eq!(
        maj.valeur("declencheurs"),
        Some(&Valeur::Ensemble(["ouvertureSession".to_owned()].into()))
    );
    assert_eq!(maj.texte("cible"), Some("%APPDATA%\\Outil\\agent.exe"));
    assert_eq!(maj.texte("auteur"), Some("Auteur"));
    assert_eq!(maj.texte("etat"), Some("activee"));
    assert!(maj.attributs_suivis.contains("declencheurs"));

    // Sous \Microsoft\ mais pas signée Microsoft : affichée.
    let faux = element(&m, "tache:microsoft/windows/faux/hote");
    assert_eq!(
        faux.texte("cheminTache"),
        Some("\\Microsoft\\Windows\\Faux\\Hote")
    );

    // ComHandler : la DLL de HKCU l'emporte sur celle de HKLM (détournement).
    let com = element(&m, "tache:editeur/com");
    assert_eq!(com.texte("cible"), Some("%APPDATA%\\Outil\\charge.dll"));

    // Désactivée, masquée, UTF-8 sans BOM.
    let des = element(&m, "tache:desactivee");
    assert_eq!(des.texte("etat"), Some("desactivee"));
    assert_eq!(des.valeur("masquee"), Some(&Valeur::Booleen(true)));
    assert_eq!(des.verdict, Verdict::Ok);

    // XML corrompu : avertissement, pas d'élément.
    assert!(!m.contains_key("tache:corrompue"));
    assert!(s.avertissements.iter().any(|a| {
        a.code == "formatInattendu"
            && a.chemin
                .as_deref()
                .is_some_and(|c| c.ends_with("Corrompue"))
    }));
}

// ---------------------------------------------------------------- VIG-22 --

#[test]
fn vig22_regles_de_suspicion() {
    let p = Poste::nouveau();
    let m = par_cle(&p.analyser());
    let cas: &[(&str, &[&str])] = &[
        ("demarrage:run/hkcu/agent", &["nonSigneDossierUtilisateur"]),
        ("demarrage:run/hkcu/editeur", &[]),
        ("demarrage:runonce/hkcu/maj", &["cheminTemporaire"]),
        (
            "demarrage:run/hklm/hote",
            &["nonSigneDossierUtilisateur", "imitationWindows"],
        ),
        ("demarrage:run/hklm32/script", &["scriptInterprete"]),
        (
            "demarrage:strategie/hkcu/dll",
            &["nonSigneDossierUtilisateur"],
        ),
        (
            "demarrage:dossier/utilisateur/note.vbs",
            &["scriptInterprete"],
        ),
        ("tache:outil maj", &["nonSigneDossierUtilisateur"]),
        (
            "tache:microsoft/windows/faux/hote",
            &["nonSigneDossierUtilisateur", "imitationWindows"],
        ),
        ("tache:editeur/com", &["nonSigneDossierUtilisateur"]),
    ];
    for (cle, attendus) in cas {
        let e = element(&m, cle);
        assert_eq!(motifs(e), *attendus, "{cle}");
        let verdict = if attendus.is_empty() {
            e.verdict
        } else {
            Verdict::AVerifier
        };
        assert_eq!(e.verdict, verdict, "{cle}");
        assert_ne!(e.verdict, Verdict::ARetirer, "{cle}");
    }
    let script = element(&m, "demarrage:run/hklm32/script");
    assert_eq!(script.motifs[0].source.as_deref(), Some("powershell.exe"));
    assert_eq!(script.texte("cible"), Some("%APPDATA%\\Scripts\\lance.ps1"));
    let hote = element(&m, "demarrage:run/hklm/hote");
    assert_eq!(hote.motifs[1].source.as_deref(), Some("svchost.exe"));
}

// ------------------------------------------------------------- Robustesse --

#[test]
fn poste_vide_ni_element_ni_erreur() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let env = Environnement::sous_racine(temp.path(), Arc::new(RegistreMemoire::new()));
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let s = ModuleDemarrage::new(Arc::new(VerificateurMemoire::new()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty() && s.avertissements.is_empty());

    let env = Environnement {
        local_app_data: None,
        app_data: None,
        profil_utilisateur: None,
        systeme: Default::default(),
        registre: Arc::new(RegistreMemoire::new()),
        poste: Default::default(),
    };
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let s = ModuleDemarrage::new(Arc::new(VerificateurMemoire::new()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty() && s.avertissements.is_empty());
}

#[test]
fn annulation_respectee() {
    let p = Poste::nouveau();
    let env = Environnement::sous_racine(&p.racine, Arc::new(p.registre()));
    let annulation = Annulation::new();
    annulation.annuler();
    let ctx = Contexte { env, annulation };
    let s = ModuleDemarrage::new(Arc::new(p.verificateur()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty());
}

/// Empreinte de l'arborescence : contenu et date de modification de chaque
/// fichier, liste des dossiers.
fn empreinte(dossier: &Path) -> BTreeMap<PathBuf, (Vec<u8>, Option<std::time::SystemTime>)> {
    let mut res = BTreeMap::new();
    let mut pile = vec![dossier.to_path_buf()];
    while let Some(d) = pile.pop() {
        let Ok(lecture) = std::fs::read_dir(&d) else {
            continue;
        };
        for entree in lecture.flatten() {
            let p = entree.path();
            if p.is_dir() {
                pile.push(p.clone());
                res.insert(p, (Vec::new(), None));
            } else {
                let date = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                let h = Sha256::digest(std::fs::read(&p).unwrap_or_default()).to_vec();
                res.insert(p, (h, date));
            }
        }
    }
    res
}

#[test]
fn lecture_seule_aucun_fichier_modifie_ni_cree() {
    let p = Poste::nouveau();
    let avant = empreinte(&p.racine);
    let _ = p.analyser();
    let _ = p.analyser();
    assert_eq!(avant, empreinte(&p.racine));
}

#[test]
fn deux_analyses_donnent_le_meme_resultat() {
    let p = Poste::nouveau();
    let a = p.analyser();
    let b = p.analyser();
    assert_eq!(a.elements, b.elements);
}

#[test]
fn tache_de_rappel_de_diwall_jamais_signalee() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let r = temp.path();
    let exe = r.join("Downloads/outil.exe");
    ecrire(&exe, b"MZ diwall");
    let pirate = r.join("Downloads/diwall.exe");
    ecrire(&pirate, b"MZ pirate");
    let taches = r.join("Windows/System32/Tasks/Diwall");
    for (nom, cible) in [("Rappel", &exe), ("Copie", &pirate)] {
        let xml = tache_exec(&cible.to_string_lossy(), "CalendarTrigger", "");
        ecrire(&taches.join(nom), &utf16(&xml));
    }
    let mut env = Environnement::sous_racine(r, Arc::new(RegistreMemoire::new()));
    env.poste.diwall = Some(exe.clone());
    let v = VerificateurMemoire::new()
        .non_signe(exe, None)
        .non_signe(pirate, None);
    let s = ModuleDemarrage::new(Arc::new(v))
        .analyser(&Contexte {
            env,
            annulation: Annulation::new(),
        })
        .unwrap_or_else(|e| panic!("{e}"));
    let verdict = |nom: &str| {
        s.elements
            .iter()
            .find(|e| e.libelle == nom)
            .map(|e| (e.verdict, e.motifs[0].code.clone()))
    };
    assert_eq!(
        verdict("Rappel"),
        Some((Verdict::Ok, "diwallLuiMeme".to_owned()))
    );
    assert_eq!(verdict("Copie").map(|v| v.0), Some(Verdict::AVerifier));
}
