//! Lectures sur un vrai Windows : registre, signatures, démarrage et
//! services. Rien n'est écrit, sauf deux valeurs d'essai retirées aussitôt
//! (`cles_sensibles_lues`). Réservé aux machines jetables de la CI (les
//! tests ne lisent jamais les vrais profils d'un utilisateur) : ignoré par
//! défaut, et refusé sans `DIWALL_TESTS_REELS=1`.
#![cfg(windows)]
#![allow(clippy::unwrap_used)]

use noyau::{Annulation, Contexte, Element, EtatSignature, Module, Ruche, Verdict};

fn reserve_a_la_ci() {
    assert_eq!(
        std::env::var("DIWALL_TESTS_REELS").as_deref(),
        Ok("1"),
        "réservé à la CI"
    );
}

#[test]
#[ignore = "lit le vrai registre"]
fn registre_lu() {
    reserve_a_la_ci();
    let r = systeme::registre_systeme();
    let cle = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = r
        .valeur_texte(Ruche::Machine, cle, "CurrentBuildNumber")
        .unwrap()
        .unwrap();
    assert!(build.parse::<u32>().unwrap() >= 19045, "{build}");
    assert_eq!(
        r.valeur_texte(Ruche::Machine, cle, "DiwallAbsent").unwrap(),
        None
    );
    assert_eq!(
        r.noms_valeurs(Ruche::Machine, r"SOFTWARE\DiwallAbsent")
            .unwrap(),
        None
    );
    let services = r
        .sous_cles(Ruche::Machine, r"SYSTEM\CurrentControlSet\Services")
        .unwrap()
        .unwrap();
    assert!(services.len() > 50);
}

#[test]
#[ignore = "lit de vrais fichiers de Windows"]
fn signatures_lues() {
    reserve_a_la_ci();
    let v = systeme::verificateur_systeme();
    let systeme32 = std::path::Path::new(&std::env::var("SystemRoot").unwrap()).join("System32");
    // Signés par catalogue pour la plupart.
    for nom in ["cmd.exe", "notepad.exe", "kernel32.dll"] {
        let info = v.verifier(&systeme32.join(nom));
        assert_eq!(info.signature, EtatSignature::Valide, "{nom}");
        assert!(info.signataire.unwrap().contains("Microsoft"), "{nom}");
    }
    let dossier = tempfile::tempdir().unwrap();
    // Copie modifiée d'un programme signé : plus jamais « valide ».
    let copie = dossier.path().join("modifie.exe");
    let mut octets = std::fs::read(systeme32.join("cmd.exe")).unwrap();
    let milieu = octets.len() / 2;
    octets[milieu] ^= 0xff;
    std::fs::write(&copie, octets).unwrap();
    assert_ne!(v.verifier(&copie).signature, EtatSignature::Valide);
    let absent = dossier.path().join("absent.exe");
    assert_eq!(v.verifier(&absent).signature, EtatSignature::Inconnue);
}

fn analyser(module: &dyn Module) -> Vec<Element> {
    let ctx = Contexte {
        env: systeme::environnement_systeme(),
        annulation: Annulation::new(),
    };
    module.analyser(&ctx).unwrap().elements
}

/// Un Windows neuf ne doit pas crouler sous les alertes : les commandes de
/// Microsoft qui passent par un relais (`rundll32`, `cmd`…) sont suivies
/// jusqu'à leur cible.
#[test]
#[ignore = "lit les vraies tâches et les vrais services"]
fn demarrage_et_services_de_windows_sans_bruit() {
    reserve_a_la_ci();
    let v = systeme::verificateur_systeme();
    let demarrage = analyser(&demarrage::ModuleDemarrage::new(v.clone()));
    let logiciels = analyser(&logiciels::ModuleLogiciels::new(v.clone()));
    // `Winlogon` et `AppInit_DLLs` d'un Windows neuf ne sont pas montrés.
    for e in &demarrage {
        let cle = e.cle.as_str();
        assert!(
            !cle.contains(":winlogon/") && !cle.contains(":appinit/"),
            "{e:?}"
        );
    }
    let mut bruit = Vec::new();
    let mut absentes = Vec::new();
    for e in demarrage.iter().chain(&logiciels) {
        println!(
            "{:?} | {} | {:?} | {:?} | {:?} | {:?}",
            e.verdict,
            e.cle.as_str(),
            e.motifs.iter().map(|m| &m.code).collect::<Vec<_>>(),
            e.attributs.get("commande"),
            e.attributs.get("cible"),
            e.attributs.get("fichierPresent"),
        );
        let cle = e.cle.as_str().to_lowercase();
        if cle.contains("microsoft/windows/") {
            // Tâche dont le fichier n'est pas installé : Windows en laisse
            // quelques-unes, « Non évalué » est la bonne réponse.
            let absent = e.verdict == Verdict::NonEvalue
                && e.motifs.is_empty()
                && e.attributs.get("fichierPresent") != Some(&true.into());
            if absent {
                absentes.push(cle);
            } else if matches!(e.verdict, Verdict::AVerifier | Verdict::NonEvalue) {
                bruit.push(cle);
            }
        }
    }
    // D21 : un service lancé par un programme de Windows n'est montré que s'il
    // est piégé, ou si sa DLL est celle d'un tiers. Les instances par
    // utilisateur (`cbdhsvc_1a2b3`), sans DLL propre, ne sont pas montrées.
    let env = systeme::environnement_systeme();
    let windows = env.systeme.windows.clone().unwrap();
    for s in logiciels::services::lire(&env, &mut Vec::new()) {
        let de_windows = s
            .programme
            .as_deref()
            .is_some_and(|p| demarrage::ligne_commande::est_sous(p, &windows));
        if de_windows && (s.detour.is_some() || s.faux_hote || s.cible.is_none()) {
            bruit.push(format!("détour : {} ({})", s.nom, s.commande));
        }
    }
    // Services rangés sous C:\Windows : ceux de Microsoft sont reconnus à
    // leur signature et ne sont pas listés, aucun autre n'est écarté.
    let internes: Vec<_> = logiciels::services::lire(&env, &mut Vec::new())
        .into_iter()
        .filter(|s| s.dans_windows)
        .collect();
    let mut disparus = Vec::new();
    let mut montres = 0;
    for s in &internes {
        let cle = format!("service:{}", s.nom.to_lowercase());
        let Some(e) = logiciels.iter().find(|e| e.cle.as_str() == cle) else {
            let cible = s.cible.as_deref().unwrap();
            assert!(
                logiciels::services::composant_de_windows(s, &v.verifier(cible)),
                "écarté sans la signature de Microsoft : {cle}"
            );
            continue;
        };
        montres += 1;
        println!("service sous Windows montré : {cle} {:?}", e.attributs);
        match e.verdict {
            Verdict::NonEvalue if e.attributs.get("fichierPresent") == Some(&false.into()) => {
                disparus.push(cle)
            }
            // Docker, tiers et non signé, est installé sur la machine de la
            // CI : le signaler est le comportement voulu.
            Verdict::AVerifier if cle == "service:docker" => {}
            Verdict::AVerifier | Verdict::NonEvalue => bruit.push(cle),
            _ => {}
        }
    }
    println!(
        "{} services sous Windows, {montres} montrés",
        internes.len()
    );
    assert!(internes.len() > 50, "{}", internes.len());
    assert!(!demarrage.is_empty());
    assert!(
        bruit.is_empty(),
        "composants de Windows signalés : {bruit:#?}"
    );
    assert!(absentes.len() <= 5, "cibles non trouvées : {absentes:#?}");
    assert!(disparus.len() <= 5, "services sans fichier : {disparus:#?}");
}

/// Valeur créée par `reg.exe`, clé retirée à la fin du test même s'il échoue.
struct ValeurEssai {
    cle: &'static str,
    nom: &'static str,
    cle_creee: bool,
}

fn reg(args: &[&str]) -> bool {
    std::process::Command::new("reg.exe")
        .args(args)
        .status()
        .unwrap()
        .success()
}

impl ValeurEssai {
    fn nouvelle(cle: &'static str, nom: &'static str, valeur: &str, cle_creee: bool) -> Self {
        assert!(!reg(&["query", cle, "/v", nom]), "déjà présente : {cle}");
        assert!(reg(&[
            "add", cle, "/v", nom, "/t", "REG_SZ", "/d", valeur, "/f"
        ]));
        Self {
            cle,
            nom,
            cle_creee,
        }
    }
}

impl Drop for ValeurEssai {
    fn drop(&mut self) {
        if self.cle_creee {
            reg(&["delete", self.cle, "/f"]);
        } else {
            reg(&["delete", self.cle, "/v", self.nom, "/f"]);
        }
    }
}

/// Un débogueur et un `Shell` d'utilisateur posés dans le vrai registre sont
/// trouvés, une seule fois chacun, avec les règles habituelles.
#[test]
#[ignore = "écrit deux valeurs d'essai dans le vrai registre"]
fn cles_sensibles_lues() {
    reserve_a_la_ci();
    let dossier = tempfile::tempdir().unwrap();
    let programme = dossier.path().join("essai.exe");
    std::fs::write(&programme, b"MZ").unwrap();
    let programme = programme.to_string_lossy();
    let _debogueur = ValeurEssai::nouvelle(
        r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\diwall-essai.exe",
        "Debugger",
        &programme,
        true,
    );
    let _shell = ValeurEssai::nouvelle(
        r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Winlogon",
        "Shell",
        &format!("explorer.exe,{programme}"),
        false,
    );
    let elements = analyser(&demarrage::ModuleDemarrage::new(
        systeme::verificateur_systeme(),
    ));
    let debogueurs: Vec<_> = elements
        .iter()
        .filter(|e| e.cle.as_str().ends_with("/diwall-essai.exe"))
        .collect();
    assert_eq!(debogueurs.len(), 1, "{debogueurs:#?}");
    assert_eq!(debogueurs[0].verdict, Verdict::AVerifier);
    assert_eq!(debogueurs[0].libelle, "essai.exe (diwall-essai.exe)");
    let shell = elements
        .iter()
        .find(|e| e.cle.as_str() == "demarrage:winlogon/hkcu/shell")
        .unwrap();
    assert_eq!(shell.verdict, Verdict::AVerifier, "{shell:#?}");
}
