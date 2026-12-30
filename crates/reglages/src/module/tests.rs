use std::sync::Arc;

use noyau::{Annulation, Contexte, Environnement, Module, RegistreMemoire, Ruche, Valeur, Verdict};

use super::*;
use crate::certificats::tests::{blob, certificat};

fn analyser(reg: RegistreMemoire, hosts: Option<&[u8]>) -> (tempfile::TempDir, SortieModule) {
    analyser_avec(reg, hosts, Some(EtatAntivirus::Actif))
}

fn analyser_avec(
    reg: RegistreMemoire,
    hosts: Option<&[u8]>,
    antivirus: Option<EtatAntivirus>,
) -> (tempfile::TempDir, SortieModule) {
    let dossier = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    if let Some(contenu) = hosts {
        let etc = dossier.path().join("Windows/System32/drivers/etc");
        std::fs::create_dir_all(&etc).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(etc.join("hosts"), contenu).unwrap_or_else(|e| panic!("{e}"));
    }
    let mut env = Environnement::sous_racine(dossier.path(), Arc::new(reg));
    env.poste.antivirus = antivirus;
    let ctx = Contexte {
        env,
        annulation: Annulation::new(),
    };
    let sortie = ModuleReglages::default()
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"));
    (dossier, sortie)
}

fn trouver<'a>(s: &'a SortieModule, id: &str) -> &'a Element {
    s.elements
        .iter()
        .find(|e| e.cle.as_str() == format!("reglage:{id}"))
        .unwrap_or_else(|| panic!("élément {id} absent"))
}

fn ens(e: &Element, nom: &str) -> Vec<String> {
    match e.attributs.get(nom) {
        Some(Valeur::Ensemble(v)) => v.iter().cloned().collect(),
        autre => panic!("{nom} : {autre:?}"),
    }
}

fn codes_motifs(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

#[test]
fn poste_d_origine_tout_conforme() {
    let (_d, s) = analyser(RegistreMemoire::new(), Some(b"# vide\r\n"));
    assert_eq!(s.elements.len(), 9);
    for e in &s.elements {
        assert_eq!(e.verdict, Verdict::Ok, "{}", e.cle.as_str());
        assert_eq!(
            e.attributs.get(attr::CONSTAT),
            Some(&Valeur::from(CONFORME))
        );
    }
    assert!(s.avertissements.is_empty());
}

#[test]
fn pare_feu_desactive_et_regles_ajoutees() {
    let politique = r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
    let reg = RegistreMemoire::new()
        .avec_entier(
            Ruche::Machine,
            &format!(r"{politique}\PublicProfile"),
            "EnableFirewall",
            0,
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{politique}\FirewallRules"),
            "a",
            "v2.33|Action=Allow|Active=TRUE|Dir=In|Protocol=6|LPort=5900|Name=VNC|",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{politique}\FirewallRules"),
            "b",
            "v2.33|Action=Allow|Active=TRUE|Dir=In|App=%SystemRoot%\\system32\\svchost.exe|Name=@FirewallAPI.dll,-1|",
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::PARE_FEU);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(codes_motifs(e), [code::PARE_FEU_DESACTIVE]);
    assert_eq!(ens(e, attr::PROFILS_DESACTIVES), ["public"]);
    assert_eq!(ens(e, attr::REGLES_ENTRANTES), ["port 5900 TCP"]);
    assert!(e.attributs_suivis.contains(attr::REGLES_ENTRANTES));
}

#[test]
fn regle_entrante_seule_sans_alerte() {
    let reg = RegistreMemoire::new().avec_valeur(
        Ruche::Machine,
        r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules",
        "a",
        "v2.33|Action=Allow|Active=TRUE|Dir=In|LPort=8080|Name=Serveur|",
    );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::PARE_FEU);
    // Nouveauté ≠ alerte (D6) : la règle est suivie, pas signalée.
    assert_eq!(e.verdict, Verdict::Ok);
    assert_eq!(ens(e, attr::REGLES_ENTRANTES), ["port 8080"]);
}

#[test]
fn etat_reel_de_l_antivirus() {
    let cas = [
        (Some(EtatAntivirus::Actif), Verdict::Ok, vec![]),
        (
            Some(EtatAntivirus::Insuffisant),
            Verdict::AVerifier,
            vec![code::ANTIVIRUS_INACTIF],
        ),
        (
            Some(EtatAntivirus::EnPause),
            Verdict::AVerifier,
            vec![code::ANTIVIRUS_EN_PAUSE],
        ),
        // État inconnu : ne jamais dire « OK ».
        (None, Verdict::NonEvalue, vec![]),
    ];
    for (etat, verdict, motifs) in cas {
        let (_d, s) = analyser_avec(RegistreMemoire::new(), None, etat);
        let e = trouver(&s, id::DEFENDER);
        assert_eq!(e.verdict, verdict, "{etat:?}");
        assert_eq!(codes_motifs(e), motifs, "{etat:?}");
    }
}

#[test]
fn defender_coupe_par_strategie() {
    let reg = RegistreMemoire::new()
        .avec_entier(Ruche::Machine, STRATEGIES_DEFENDER, "DisableAntiSpyware", 1)
        .avec_entier(
            Ruche::Machine,
            &format!(r"{STRATEGIES_DEFENDER}\Real-Time Protection"),
            "DisableRealtimeMonitoring",
            1,
        )
        .avec_entier(
            Ruche::Machine,
            &format!(r"{STRATEGIES_DEFENDER}\Real-Time Protection"),
            "DisableBehaviorMonitoring",
            0,
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::DEFENDER);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(ens(e, attr::DESACTIVATIONS), ["antiSpyware", "tempsReel"]);
    assert_eq!(codes_motifs(e), [code::DEFENDER_DESACTIVE]);
}

#[test]
fn exclusions_et_exclusions_larges() {
    let reg = RegistreMemoire::new()
        .avec_entier(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths",
            r"C:\",
            0,
        )
        .avec_entier(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths",
            r"D:\Projets\build",
            0,
        )
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Microsoft\Windows Defender\Exclusions\Extensions",
            "exe",
            "0",
        )
        .avec_entier(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Processes",
            "outil.exe",
            0,
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::EXCLUSIONS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(ens(e, attr::CHEMINS_EXCLUS).len(), 2);
    assert_eq!(ens(e, attr::EXTENSIONS_EXCLUES), ["exe"]);
    assert_eq!(ens(e, attr::PROCESSUS_EXCLUS), ["outil.exe"]);
    assert_eq!(
        codes_motifs(e),
        [code::EXCLUSIONS_DEFENDER, code::EXCLUSION_LARGE]
    );
    assert_eq!(e.motifs[1].source.as_deref(), Some(r"c:\, exe"));
}

#[test]
fn exclusions_illisibles_sans_droits() {
    let reg = RegistreMemoire::new().avec_cle_illisible(
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows Defender\Exclusions\Paths",
    );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::EXCLUSIONS);
    assert_eq!(e.verdict, Verdict::NonEvalue);
    assert_eq!(
        e.attributs.get(attr::CHEMINS_EXCLUS),
        Some(&Valeur::Inconnu)
    );
    assert_eq!(e.attributs.get(attr::CONSTAT), Some(&Valeur::from(NON_LU)));
    assert_eq!(s.avertissements.len(), 1);
    assert_eq!(s.avertissements[0].code, codes::REGISTRE_ILLISIBLE);
}

#[test]
fn proxy_actif_sans_identifiants() {
    let reg = RegistreMemoire::new()
        .avec_entier(Ruche::Utilisateur, CLE_INTERNET, "ProxyEnable", 1)
        .avec_valeur(
            Ruche::Utilisateur,
            CLE_INTERNET,
            "ProxyServer",
            "jean:secret@127.0.0.1:8080",
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::PROXY);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(
        e.attributs.get(attr::SERVEUR_PROXY),
        Some(&Valeur::from("127.0.0.1:8080"))
    );
    assert_eq!(e.motifs[0].source.as_deref(), Some("127.0.0.1:8080"));
    let tout = format!("{e:?}");
    assert!(!tout.contains("secret"));
}

#[test]
fn proxy_memorise_mais_inactif_conforme() {
    let reg = RegistreMemoire::new()
        .avec_entier(Ruche::Utilisateur, CLE_INTERNET, "ProxyEnable", 0)
        .avec_valeur(
            Ruche::Utilisateur,
            CLE_INTERNET,
            "ProxyServer",
            "proxy.ecole:3128",
        );
    let (_d, s) = analyser(reg, None);
    assert_eq!(trouver(&s, id::PROXY).verdict, Verdict::Ok);
}

#[test]
fn script_de_configuration_proxy() {
    let reg = RegistreMemoire::new().avec_valeur(
        Ruche::Utilisateur,
        CLE_INTERNET,
        "AutoConfigURL",
        "http://203.0.113.9/proxy.pac",
    );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::PROXY);
    assert_eq!(codes_motifs(e), [code::SCRIPT_PROXY]);
}

#[test]
fn dns_inconnu_signale_dns_connu_accepte() {
    let interfaces = r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces";
    let reg = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{interfaces}\{{A}}"),
            "NameServer",
            "1.1.1.1,1.0.0.1",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{interfaces}\{{B}}"),
            "DhcpNameServer",
            "85.255.112.36",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{interfaces}\{{C}}"),
            "NameServer",
            "",
        );
    let (_d, s) = analyser(reg.clone(), None);
    let e = trouver(&s, id::DNS);
    assert_eq!(e.verdict, Verdict::Ok);
    assert_eq!(e.attributs.get(attr::CONSTAT), Some(&Valeur::from(MODIFIE)));

    let reg = reg.avec_valeur(
        Ruche::Machine,
        &format!(r"{interfaces}\{{C}}"),
        "NameServer",
        "85.255.112.36 192.168.1.1",
    );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::DNS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(e.motifs.len(), 1);
    assert_eq!(ens(e, attr::SERVEURS_DNS_INCONNUS), ["85.255.112.36"]);
    assert_eq!(ens(e, attr::SERVEURS_DNS).len(), 4);
}

#[test]
fn hosts_redirection_et_blocage() {
    let (_d, s) = analyser(
        RegistreMemoire::new(),
        Some(b"0.0.0.0 pub.exemple\n203.0.113.5 www.banque.fr\n0.0.0.0 www.eset.com\n"),
    );
    let e = trouver(&s, id::HOSTS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(
        codes_motifs(e),
        [code::HOSTS_REDIRECTION, code::HOSTS_SECURITE]
    );
    assert_eq!(
        e.attributs.get(attr::ENTREES_BLOCAGE),
        Some(&Valeur::Entier(2))
    );

    let (_d, s) = analyser(RegistreMemoire::new(), Some(b"0.0.0.0 pub.exemple\n"));
    let e = trouver(&s, id::HOSTS);
    assert_eq!(e.verdict, Verdict::Ok);
    assert_eq!(e.attributs.get(attr::CONSTAT), Some(&Valeur::from(MODIFIE)));
}

#[test]
fn certificat_racine_ajoute() {
    let root = r"SOFTWARE\Microsoft\SystemCertificates\ROOT\Certificates";
    let ajoute = "0123456789ABCDEF0123456789ABCDEF01234567";
    let reg = RegistreMemoire::new()
        .avec_binaire(
            Ruche::Machine,
            &format!(r"{root}\{ajoute}"),
            "Blob",
            &blob(&[(32, &certificat("eDellRoot"))]),
        )
        .avec_binaire(
            Ruche::Machine,
            &format!(r"{root}\CDD4EEAE6000AC7F40C3802C171E30148030C072"),
            "Blob",
            &[1, 2, 3],
        )
        .avec_valeur(Ruche::Machine, &format!(r"{root}\ProtectedRoots"), "x", "y");
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::CERTIFICATS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(ens(e, attr::CERTIFICATS), ["eDellRoot (01234567)"]);
}

#[test]
fn pages_imposees_par_strategie() {
    let reg = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Google\Chrome",
            "HomepageLocation",
            "http://recherche-douteuse.exemple",
        )
        .avec_valeur(
            Ruche::Utilisateur,
            r"SOFTWARE\Policies\Microsoft\Edge\RestoreOnStartupURLs",
            "1",
            "http://a.exemple",
        )
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Mozilla\Firefox\SearchEngines",
            "Default",
            "Moteur X",
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::NAVIGATEURS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(
        ens(e, attr::PAGE_ACCUEIL),
        ["Chrome : http://recherche-douteuse.exemple"]
    );
    assert_eq!(ens(e, attr::PAGES_DEMARRAGE), ["Edge : http://a.exemple"]);
    assert_eq!(ens(e, attr::MOTEUR_RECHERCHE), ["Firefox : Moteur X"]);
}

#[test]
fn annulation_arrete_l_analyse() {
    let dossier = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let annulation = Annulation::new();
    annulation.annuler();
    let ctx = Contexte {
        env: Environnement::sous_racine(dossier.path(), Arc::new(RegistreMemoire::new())),
        annulation,
    };
    assert!(
        ModuleReglages::default()
            .analyser(&ctx)
            .unwrap_or_else(|e| panic!("{e}"))
            .elements
            .is_empty()
    );
}

#[test]
fn exclusions_larges_reconnues() {
    assert!(exclusion_large(r"C:\"));
    assert!(exclusion_large(r"%TEMP%\x"));
    assert!(exclusion_large(r"C:\Users\x\Downloads"));
    assert!(!exclusion_large(r"D:\Projets\build"));
    assert!(extension_large(".PS1"));
    assert!(!extension_large("iso"));
}

#[test]
fn motifs_regroupes_et_tronques() {
    let mut e = element("x");
    let cas: Vec<String> = (1..=5).map(|i| format!("c{i}")).collect();
    motif_groupe(&mut e, "code", &cas);
    motif_groupe(&mut e, "vide", &Vec::new());
    assert_eq!(e.motifs.len(), 1);
    assert_eq!(e.motifs[0].source.as_deref(), Some("c1, c2, c3 (+2)"));
}

#[test]
fn blocage_pose_par_diwall_non_signale() {
    const CLE: &str = r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallBlocklist";
    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";
    let verdict = |reg: RegistreMemoire, blocages: &[(&str, &str)]| {
        let dossier = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let ctx = Contexte {
            env: Environnement::sous_racine(dossier.path(), Arc::new(reg)),
            annulation: Annulation::new(),
        };
        let sortie = ModuleReglages::default()
            .avec_blocages(blocages.iter().map(|(c, i)| ((*c).into(), (*i).into())))
            .analyser(&ctx)
            .unwrap_or_else(|e| panic!("{e}"));
        sortie
            .elements
            .iter()
            .find(|e| e.cle.as_str() == "reglage:strategiesNavigateurs")
            .unwrap_or_else(|| panic!("réglage absent"))
            .verdict
    };
    let seul = || RegistreMemoire::new().avec_valeur(Ruche::Machine, CLE, "1", ID);
    assert_ne!(verdict(seul(), &[(CLE, ID)]), Verdict::AVerifier);
    // Posé par un autre, ou accompagné d'une autre règle : signalé.
    assert_eq!(verdict(seul(), &[]), Verdict::AVerifier);
    let autre = seul().avec_valeur(Ruche::Machine, CLE, "2", "*");
    assert_eq!(verdict(autre, &[(CLE, ID)]), Verdict::AVerifier);
}

#[test]
fn strategies_de_navigateur_sur_pc_personnel() {
    let reg = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallForcelist",
            "1",
            "abc;https://x",
        )
        .avec_entier(
            Ruche::Utilisateur,
            r"SOFTWARE\Policies\Microsoft\Edge",
            "BrowserSignin",
            0,
        );
    let (_d, s) = analyser(reg.clone(), None);
    let e = trouver(&s, id::STRATEGIES_NAVIGATEURS);
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(e.motifs[0].code, code::STRATEGIES_NAVIGATEURS);
    // Les noms seulement, jamais les valeurs (adresses, identifiants). Le
    // registre en mémoire rend les noms en minuscules.
    assert_eq!(
        ens(e, attr::STRATEGIES),
        ["Chrome : extensioninstallforcelist", "Edge : browsersignin"]
    );
    assert!(e.attributs_suivis.contains(attr::STRATEGIES));

    // Même stratégies, PC inscrit à une gestion des appareils : normal.
    let gere = reg.avec_valeur(
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Enrollments\0A1B",
        "ProviderID",
        "MS DM Server",
    );
    let (_d, s) = analyser(gere, None);
    let e = trouver(&s, id::STRATEGIES_NAVIGATEURS);
    assert_eq!(e.verdict, Verdict::Ok);
    assert_eq!(ens(e, attr::GESTION_POSTE), ["mdm"]);
}

#[test]
fn strategies_absentes_ou_poste_de_domaine() {
    let (_d, s) = analyser(RegistreMemoire::new(), None);
    let e = trouver(&s, id::STRATEGIES_NAVIGATEURS);
    assert_eq!(e.verdict, Verdict::Ok);
    assert!(ens(e, attr::STRATEGIES).is_empty());
    let reg = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Mozilla\Firefox",
            "DisableTelemetry",
            "1",
        )
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy\State\Machine",
            "Distinguished-Name",
            "CN=PC,OU=Postes,DC=entreprise,DC=local",
        );
    let (_d, s) = analyser(reg, None);
    let e = trouver(&s, id::STRATEGIES_NAVIGATEURS);
    assert_eq!(e.verdict, Verdict::Ok);
    assert_eq!(ens(e, attr::GESTION_POSTE), ["domaine"]);
}

#[test]
fn certificat_d_un_antivirus_installe_sans_alerte() {
    let racines = r"SOFTWARE\Microsoft\SystemCertificates\ROOT\Certificates";
    let empreinte = "1111111111111111111111111111111111111111";
    let reg = |nom: &str| {
        RegistreMemoire::new().avec_binaire(
            Ruche::Machine,
            &format!(r"{racines}\{empreinte}"),
            "Blob",
            &blob(&[(32, &certificat(nom))]),
        )
    };
    let installe = |r: RegistreMemoire, nom: &str| {
        r.avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\x",
            "DisplayName",
            nom,
        )
    };
    let nom = "Avast Web/Mail Shield Root";
    let cas = [
        (
            installe(reg(nom), "Avast Antivirus Gratuit"),
            Verdict::Ok,
            code::CERTIFICAT_ANTIVIRUS,
        ),
        // Le nom seul ne prouve rien.
        (reg(nom), Verdict::AVerifier, code::CERTIFICAT_AJOUTE),
        (
            installe(reg("Superfish"), "Avast Antivirus"),
            Verdict::AVerifier,
            code::CERTIFICAT_AJOUTE,
        ),
    ];
    for (r, verdict, motif) in cas {
        let (_d, s) = analyser(r, None);
        let e = trouver(&s, id::CERTIFICATS);
        assert_eq!((e.verdict, codes_motifs(e)), (verdict, vec![motif]));
    }
}
