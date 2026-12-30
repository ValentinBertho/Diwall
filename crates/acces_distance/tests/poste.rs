//! Tests de bout en bout du module « accès à distance » sur un poste fictif.
//!
//! Dossiers et exécutables factices dans un `TempDir`, registre en mémoire
//! (clés `Uninstall`, `Services`, `Run`, `Terminal Server`), signatures
//! simulées : rien ne touche au vrai système.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use acces_distance::{Catalogue, ModuleAccesDistance, Reglages};
use noyau::{
    Annulation, Contexte, Element, Environnement, Module, RegistreMemoire, Ruche, SortieModule,
    Valeur, Verdict, VerificateurMemoire,
};
use sha2::{Digest, Sha256};

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_HKCU: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";
const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const TS: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";

struct Poste {
    _temp: tempfile::TempDir,
    racine: PathBuf,
}

fn ecrire(chemin: &Path) {
    if let Some(d) = chemin.parent() {
        std::fs::create_dir_all(d).unwrap_or_else(|e| panic!("{e}"));
    }
    std::fs::write(chemin, b"MZ factice").unwrap_or_else(|e| panic!("{e}"));
}

impl Poste {
    fn nouveau() -> Self {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let racine = temp.path().join("poste");
        let p = Self {
            _temp: temp,
            racine,
        };
        for f in [
            "Program Files (x86)/AnyDesk/AnyDesk.exe",
            "Downloads/TeamViewerQS.exe",
            "AppData/RustDesk/rustdesk.exe",
            "Desktop/outils/notes.txt",
            // Trop profond (profondeur 3 : Downloads/a/b est le dernier niveau lu).
            "Downloads/a/b/c/AA_v3.exe",
            // Un exécutable sans rapport.
            "LocalAppData/Programs/editeur/editeur.exe",
        ] {
            ecrire(&p.racine.join(f));
        }
        #[cfg(unix)]
        {
            // Un lien vers un dossier contenant un outil : jamais suivi.
            let cible = p.racine.join("ailleurs");
            ecrire(&cible.join("UltraViewer_Desktop.exe"));
            std::os::unix::fs::symlink(&cible, p.racine.join("Desktop/lien"))
                .unwrap_or_else(|e| panic!("{e}"));
        }
        p
    }

    fn chemin(&self, relatif: &str) -> String {
        self.racine.join(relatif).to_string_lossy().into_owned()
    }

    fn registre(&self) -> RegistreMemoire {
        let anydesk = self.chemin("Program Files (x86)/AnyDesk/AnyDesk.exe");
        RegistreMemoire::new()
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL_32}\AnyDesk"),
                "DisplayName",
                "AnyDesk",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL_32}\AnyDesk"),
                "DisplayVersion",
                "ad 8.0.9",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL_32}\AnyDesk"),
                "Publisher",
                "AnyDesk Software GmbH",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL_32}\AnyDesk"),
                "InstallLocation",
                &format!("\"{}\"", self.chemin("Program Files (x86)/AnyDesk")),
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL}\7-Zip"),
                "DisplayName",
                "7-Zip 23.01 (x64)",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{UNINSTALL}\{{GUID}}"),
                "DisplayVersion",
                "1.0",
            )
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{SERVICES}\AnyDesk"),
                "ImagePath",
                &format!("\"{anydesk}\" --service"),
            )
            .avec_entier(Ruche::Machine, &format!(r"{SERVICES}\AnyDesk"), "Start", 2)
            .avec_valeur(
                Ruche::Machine,
                &format!(r"{SERVICES}\Spooler"),
                "ImagePath",
                r"%SystemRoot%\System32\spoolsv.exe",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                RUN,
                "RustDesk",
                &format!(
                    "\"{}\" --tray",
                    self.chemin("AppData/RustDesk/rustdesk.exe")
                ),
            )
            .avec_valeur(Ruche::Utilisateur, RUN, "Autre", r"C:\x\editeur.exe")
            .avec_entier(Ruche::Machine, TS, "fDenyTSConnections", 0)
    }

    fn verificateur(&self) -> VerificateurMemoire {
        VerificateurMemoire::new()
            .signe(
                self.racine.join("Program Files (x86)/AnyDesk/AnyDesk.exe"),
                "AnyDesk Software GmbH",
            )
            .non_signe(self.racine.join("Downloads/TeamViewerQS.exe"), None)
            .signe(
                self.racine.join("AppData/RustDesk/rustdesk.exe"),
                "Société Inattendue",
            )
    }

    fn analyser_avec(&self, registre: RegistreMemoire) -> SortieModule {
        let env = Environnement::sous_racine(&self.racine, Arc::new(registre));
        let ctx = Contexte {
            env,
            annulation: Annulation::new(),
        };
        ModuleAccesDistance::new(
            Arc::new(self.verificateur()),
            Arc::new(Catalogue::embarque()),
        )
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("le module ne doit pas échouer : {e}"))
    }

    fn analyser(&self) -> SortieModule {
        self.analyser_avec(self.registre())
    }
}

fn par_cle(s: &SortieModule) -> BTreeMap<String, Element> {
    s.elements
        .iter()
        .map(|e| (e.cle.as_str().to_owned(), e.clone()))
        .collect()
}

fn element<'a>(m: &'a BTreeMap<String, Element>, id: &str) -> &'a Element {
    m.values()
        .find(|e| e.texte("id") == Some(id))
        .unwrap_or_else(|| panic!("{id} absent : {:?}", m.keys()))
}

fn motifs(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

fn ensemble(e: &Element, nom: &str) -> BTreeSet<String> {
    match e.valeur(nom) {
        Some(Valeur::Ensemble(s)) => s.clone(),
        autre => panic!("{nom} : {autre:?}"),
    }
}

#[test]
fn detecte_les_outils_et_regroupe_leurs_traces() {
    let p = Poste::nouveau();
    let s = p.analyser();
    assert!(s.avertissements.is_empty(), "{:?}", s.avertissements);
    let m = par_cle(&s);
    let ids: BTreeSet<_> = m.values().filter_map(|e| e.texte("id")).collect();
    assert_eq!(
        ids,
        BTreeSet::from(["anydesk", "bureauADistance", "rustdesk", "teamviewer"]),
        "ni trop profond, ni via un lien, ni sans rapport"
    );

    // AnyDesk : installé + service automatique, signé par l'éditeur attendu.
    let a = element(&m, "anydesk");
    assert_eq!(a.verdict, Verdict::AVerifier);
    assert_eq!(
        motifs(a),
        ["accesDistanceDetecte", "accesDistanceDemarrageAuto"]
    );
    assert_eq!(
        ensemble(a, "sources"),
        BTreeSet::from(["programmeInstalle".to_owned(), "service".to_owned()])
    );
    assert_eq!(a.texte("version"), Some("ad 8.0.9"));
    assert_eq!(a.texte("editeur"), Some("AnyDesk Software GmbH"));
    assert_eq!(a.texte("signature"), Some("valide"));
    assert_eq!(a.valeur("demarrageAuto"), Some(&Valeur::Booleen(true)));
    // Le registre en mémoire rend les noms en minuscules.
    let services: Vec<String> = ensemble(a, "services")
        .iter()
        .map(|s| s.to_lowercase())
        .collect();
    assert_eq!(services, ["anydesk"]);

    // TeamViewer QuickSupport téléchargé, non signé : aggravé.
    let t = element(&m, "teamviewer");
    assert_eq!(
        motifs(t),
        [
            "accesDistanceDetecte",
            "accesDistancePortable",
            "accesDistanceNonSigne"
        ]
    );
    assert_eq!(
        ensemble(t, "sources"),
        BTreeSet::from(["portable".to_owned()])
    );
    assert!(
        ensemble(t, "emplacements")
            .iter()
            .any(|e| e.contains("TeamViewerQS.exe"))
    );

    // RustDesk dans AppData, lancé par Run, signé par un inconnu.
    let r = element(&m, "rustdesk");
    assert_eq!(
        motifs(r),
        [
            "accesDistanceDetecte",
            "accesDistanceEditeurInattendu",
            "accesDistanceDemarrageAuto"
        ]
    );

    // Bureau à distance activé : informatif.
    let b = element(&m, "bureauADistance");
    assert_eq!(b.verdict, Verdict::Ok);
    assert!(b.motifs.is_empty());
}

#[test]
fn profondeur_reglable() {
    let p = Poste::nouveau();
    let env = Environnement::sous_racine(&p.racine, Arc::new(RegistreMemoire::new()));
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let s = ModuleAccesDistance::new(Arc::new(p.verificateur()), Arc::new(Catalogue::embarque()))
        .avec_reglages(Reglages {
            profondeur: 4,
            ..Reglages::default()
        })
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    assert!(
        s.elements
            .iter()
            .any(|e| e.texte("id") == Some("ammyy-admin"))
    );
}

#[test]
fn bureau_a_distance_desactive_ou_absent() {
    let p = Poste::nouveau();
    let r = RegistreMemoire::new().avec_entier(Ruche::Machine, TS, "fDenyTSConnections", 1);
    let s = p.analyser_avec(r);
    assert!(
        s.elements
            .iter()
            .all(|e| e.texte("id") != Some("bureauADistance"))
    );
}

#[test]
fn cle_illisible_donne_un_avertissement() {
    let p = Poste::nouveau();
    let r = p
        .registre()
        .avec_cle_illisible(Ruche::Utilisateur, UNINSTALL_HKCU)
        .avec_cle_illisible(Ruche::Machine, SERVICES);
    let s = p.analyser_avec(r);
    assert_eq!(s.avertissements.len(), 2, "{:?}", s.avertissements);
    // Le reste est toujours analysé.
    assert!(s.elements.iter().any(|e| e.texte("id") == Some("anydesk")));
}

#[test]
fn poste_vide_ou_sans_dossiers() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let env = Environnement::sous_racine(temp.path(), Arc::new(RegistreMemoire::new()));
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let module = ModuleAccesDistance::new(
        Arc::new(VerificateurMemoire::new()),
        Arc::new(Catalogue::embarque()),
    );
    let s = module.analyser(&ctx).unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty() && s.avertissements.is_empty());

    let ctx = Contexte {
        env: Environnement {
            local_app_data: None,
            app_data: None,
            profil_utilisateur: None,
            systeme: Default::default(),
            registre: Arc::new(RegistreMemoire::new()),
            poste: Default::default(),
        },
        annulation: Annulation::new(),
    };
    let s = module.analyser(&ctx).unwrap_or_else(|e| panic!("{e}"));
    assert!(s.elements.is_empty() && s.avertissements.is_empty());
}

#[test]
fn annulation_respectee() {
    let p = Poste::nouveau();
    let env = Environnement::sous_racine(&p.racine, Arc::new(p.registre()));
    let annulation = Annulation::new();
    annulation.annuler();
    let ctx = Contexte { env, annulation };
    let s = ModuleAccesDistance::new(Arc::new(p.verificateur()), Arc::new(Catalogue::embarque()))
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
            let lien = entree.file_type().map(|t| t.is_symlink()).unwrap_or(false);
            if p.is_dir() && !lien {
                pile.push(p.clone());
                res.insert(p, (Vec::new(), None));
            } else {
                let date = std::fs::symlink_metadata(&p)
                    .and_then(|m| m.modified())
                    .ok();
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
    assert_eq!(p.analyser().elements, p.analyser().elements);
}

#[test]
fn regle_entrante_du_pare_feu() {
    let p = Poste::nouveau();
    let regles =
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules";
    let r = p
        .registre()
        .avec_valeur(
            Ruche::Machine,
            regles,
            "{a}",
            r"v2.33|Action=Allow|Active=TRUE|Dir=In|Protocol=6|App=%ProgramFiles%\RealVNC\vncserver.exe|Name=VNC Server|",
        )
        // Sortante ou inactive : ignorées.
        .avec_valeur(
            Ruche::Machine,
            regles,
            "{b}",
            r"v2.33|Action=Allow|Active=TRUE|Dir=Out|App=%ProgramFiles%\AnyDesk\AnyDesk.exe|Name=AnyDesk|",
        );
    let s = p.analyser_avec(r);
    let m = par_cle(&s);
    let vnc = m
        .values()
        .find(|e| {
            e.motifs
                .iter()
                .any(|x| x.code == "accesDistanceRegleEntrante")
        })
        .unwrap_or_else(|| panic!("aucun outil ouvert en entrée : {m:?}"));
    assert!(ensemble(vnc, "sources").contains("pareFeu"));
    assert_eq!(
        ensemble(vnc, "reglesEntrantes"),
        BTreeSet::from([r"%ProgramFiles%\RealVNC\vncserver.exe".to_owned()])
    );
    let a = element(&m, "anydesk");
    assert!(!motifs(a).contains(&"accesDistanceRegleEntrante"));
}

/// `support.exe` signé AnyDesk : reconnu à son signataire, sans l'accuser
/// d'être un outil modifié. Un éditeur qui vend autre chose ne suffit pas.
#[test]
fn outil_renomme_reconnu_a_son_signataire() {
    let p = Poste::nouveau();
    let support = p.racine.join("Downloads/support.exe");
    let mise_a_jour = p.racine.join("AppData/maj/maj.exe");
    let setup = p.racine.join("Downloads/TeamViewer_Setup.exe");
    let chrome = p.racine.join("Desktop/ChromeSetup.exe");
    let modifie = p.racine.join("Desktop/facture.exe");
    for f in [&support, &mise_a_jour, &setup, &chrome, &modifie] {
        ecrire(f);
    }
    let verificateur = VerificateurMemoire::new()
        .signe(&support, "philandro Software GmbH")
        .signe(&mise_a_jour, "Purslane Ltd")
        .signe(&setup, "TeamViewer Germany GmbH")
        .signe(&chrome, "Google LLC")
        .avec(
            &modifie,
            noyau::InfoFichier {
                signature: noyau::EtatSignature::Invalide,
                signataire: Some("Kopetra Ltd.".into()),
                editeur_declare: None,
            },
        );
    let registre = RegistreMemoire::new().avec_valeur(
        Ruche::Utilisateur,
        RUN,
        "Mise à jour",
        &format!("\"{}\" --tray", mise_a_jour.display()),
    );
    let ctx = Contexte {
        env: Environnement::sous_racine(&p.racine, Arc::new(registre)),
        annulation: Annulation::new(),
    };
    // Sans RustDesk dans AppData : seule la clé Run le révèle.
    std::fs::remove_file(p.racine.join("AppData/RustDesk/rustdesk.exe"))
        .unwrap_or_else(|e| panic!("{e}"));
    let s = ModuleAccesDistance::new(Arc::new(verificateur), Arc::new(Catalogue::embarque()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    let trouve = |id: &str| s.elements.iter().find(|e| e.texte("id") == Some(id));

    let a = trouve("anydesk").unwrap_or_else(|| panic!("AnyDesk renommé"));
    assert_eq!(a.verdict, Verdict::AVerifier);
    assert_eq!(
        motifs(a),
        ["accesDistanceDetecte", "accesDistanceSignataire"]
    );
    assert_eq!(
        ensemble(a, "sources"),
        BTreeSet::from(["signature".to_owned()])
    );
    let r = trouve("rustdesk").unwrap_or_else(|| panic!("RustDesk renommé"));
    assert_eq!(
        motifs(r),
        [
            "accesDistanceDetecte",
            "accesDistanceSignataire",
            "accesDistanceDemarrageAuto"
        ]
    );
    // TeamViewerQS.exe est déjà là : l'installateur ne change pas sa fiche.
    let t = trouve("teamviewer").unwrap_or_else(|| panic!("TeamViewer"));
    assert!(
        ensemble(t, "emplacements")
            .iter()
            .all(|e| !e.contains("Setup"))
    );
    assert!(trouve("chrome-remote-desktop").is_none());
    assert!(trouve("getscreen").is_none(), "signature invalide");
}

/// Le nom d'un service se choisit : le fichier et son signataire comptent
/// autant.
#[test]
fn service_reconnu_a_son_fichier_ou_a_son_signataire() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let racine = temp.path();
    let mut r = RegistreMemoire::new();
    let mut v = VerificateurMemoire::new();
    for (nom, relatif, signataire, demarrage) in [
        // Nom de fichier du catalogue.
        ("MajAudio", "Program Files/X/rutserv.exe", None, 2),
        // Signataire qui ne fait que cela.
        (
            "MajVideo",
            "Windows/aide/hote.exe",
            Some("Action1 Corporation"),
            3,
        ),
        // Même éditeur, et le programme de l'outil à côté.
        (
            "RCService",
            "Program Files (x86)/AnyViewer/RCService.exe",
            Some("AOMEI International Network Limited"),
            2,
        ),
        // Même éditeur, autre logiciel : ce n'est pas l'outil.
        (
            "Sauvegarde",
            "Program Files (x86)/Backupper/ABService.exe",
            Some("AOMEI International Network Limited"),
            2,
        ),
    ] {
        let p = racine.join(relatif);
        ecrire(&p);
        let cle = format!(r"{SERVICES}\{nom}");
        r = r
            .avec_entier(Ruche::Machine, &cle, "Type", 0x10)
            .avec_entier(Ruche::Machine, &cle, "Start", demarrage)
            .avec_valeur(
                Ruche::Machine,
                &cle,
                "ImagePath",
                &format!("\"{}\"", p.display()),
            );
        v = match signataire {
            Some(s) => v.signe(p, s),
            None => v.non_signe(p, None),
        };
    }
    let voisin = racine.join("Program Files (x86)/AnyViewer/AnyViewer.exe");
    ecrire(&voisin);
    let ctx = Contexte {
        env: Environnement::sous_racine(racine, Arc::new(r)),
        annulation: Annulation::new(),
    };
    let s = ModuleAccesDistance::new(Arc::new(v), Arc::new(Catalogue::embarque()))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    let vus: BTreeMap<_, _> = s
        .elements
        .iter()
        .map(|e| (e.texte("id").unwrap_or_default(), motifs(e)))
        .collect();
    assert_eq!(
        vus,
        BTreeMap::from([
            (
                "action1",
                vec!["accesDistanceDetecte", "accesDistanceSignataire"]
            ),
            (
                "anyviewer",
                vec!["accesDistanceDetecte", "accesDistanceDemarrageAuto"]
            ),
            (
                "remote-utilities",
                vec![
                    "accesDistanceDetecte",
                    "accesDistanceNonSigne",
                    "accesDistanceDemarrageAuto"
                ]
            ),
        ])
    );
}

/// Bureau et Téléchargements déplacés : les vrais dossiers sont lus, ceux du
/// profil aussi.
#[test]
fn dossiers_deplaces_dans_onedrive() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let racine = temp.path();
    for f in [
        "OneDrive/Bureau/AnyDesk.exe",
        "OneDrive/Recus/todesk.exe",
        "Desktop/rustdesk.exe",
    ] {
        ecrire(&racine.join(f));
    }
    let cle = r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";
    let r = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Utilisateur,
            cle,
            "Desktop",
            r"%USERPROFILE%\OneDrive\Bureau",
        )
        .avec_valeur(
            Ruche::Utilisateur,
            cle,
            "{374DE290-123F-4565-9164-39C4925E467B}",
            r"%USERPROFILE%\OneDrive\Recus",
        );
    let ctx = Contexte {
        env: Environnement::sous_racine(racine, Arc::new(r)),
        annulation: Annulation::new(),
    };
    let s = ModuleAccesDistance::new(
        Arc::new(VerificateurMemoire::new()),
        Arc::new(Catalogue::embarque()),
    )
    .analyser(&ctx)
    .unwrap_or_else(|e| panic!("{e}"));
    let ids: BTreeSet<_> = s.elements.iter().filter_map(|e| e.texte("id")).collect();
    assert_eq!(ids, BTreeSet::from(["anydesk", "rustdesk", "todesk"]));
    for e in &s.elements {
        assert!(motifs(e).contains(&"accesDistancePortable"));
    }
}
