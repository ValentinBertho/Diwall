//! Postes simulés par des registres en mémoire : aucun accès au vrai registre.

use std::path::Path;
use std::sync::Arc;

use noyau::{
    Annulation, Contexte, Element, Environnement, Module, RegistreMemoire, Ruche, SortieModule,
    Valeur, Verdict,
};
use version_windows::module::CLE_VERSION;
use version_windows::{Jour, ModuleVersionWindows, attr, code};

fn j(t: &str) -> Jour {
    Jour::depuis_iso(t).unwrap_or_else(|| panic!("{t}"))
}

/// Poste avec les valeurs texte données et un UBR éventuel.
fn poste(valeurs: &[(&str, &str)], ubr: Option<u64>) -> RegistreMemoire {
    let mut r = RegistreMemoire::new();
    for (nom, v) in valeurs {
        r = r.avec_valeur(Ruche::Machine, CLE_VERSION, nom, v);
    }
    if let Some(u) = ubr {
        r = r.avec_entier(Ruche::Machine, CLE_VERSION, "UBR", u);
    }
    r
}

fn analyser(registre: RegistreMemoire, aujourdhui: &str) -> SortieModule {
    let ctx = Contexte {
        env: Environnement::sous_racine(Path::new("/inexistant"), Arc::new(registre)),
        annulation: Annulation::new(),
    };
    ModuleVersionWindows::avec_date(j(aujourdhui))
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"))
}

fn seul(s: &SortieModule) -> &Element {
    assert_eq!(s.elements.len(), 1, "{:?}", s.avertissements);
    &s.elements[0]
}

fn codes_motifs(e: &Element) -> Vec<&str> {
    e.motifs.iter().map(|m| m.code.as_str()).collect()
}

fn codes_avert(s: &SortieModule) -> Vec<&str> {
    s.avertissements.iter().map(|a| a.code.as_str()).collect()
}

fn windows10_22h2_famille() -> RegistreMemoire {
    poste(
        &[
            ("ProductName", "Windows 10 Home"),
            ("EditionID", "Core"),
            ("DisplayVersion", "22H2"),
            ("ReleaseId", "2009"),
            ("CurrentBuild", "19045"),
            ("CurrentBuildNumber", "19045"),
            ("InstallationType", "Client"),
        ],
        Some(6456),
    )
}

#[test]
fn windows10_22h2_famille_hors_support() {
    // Pendant l'année ESU grand public : motif de guide ESU.
    let s = analyser(windows10_22h2_famille(), "2026-03-01");
    let e = seul(&s);
    assert!(s.avertissements.is_empty());
    assert_eq!(e.libelle, "Windows 10 22H2");
    assert_eq!(e.texte(attr::PRODUIT), Some("windows10"));
    assert_eq!(e.texte(attr::FAMILLE_EDITIONS), Some("grandPublic"));
    assert_eq!(e.texte(attr::BUILD), Some("19045.6456"));
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2025-10-14"));
    assert_eq!(e.texte(attr::ETAT_SUPPORT), Some("expire"));
    assert_eq!(e.texte(attr::FIN_ESU), Some("2027-10-12"));
    assert_eq!(e.verdict, Verdict::AVerifier);
    assert_eq!(codes_motifs(e), [code::ESU_A_VERIFIER]);

    // Après la fin de l'ESU grand public : plus de guide ESU.
    let s = analyser(windows10_22h2_famille(), "2027-10-13");
    let e = seul(&s);
    assert_eq!(codes_motifs(e), [code::SUPPORT_EXPIRE]);
    assert!(e.attributs_suivis.contains(attr::ETAT_SUPPORT));
    assert!(!e.attributs_suivis.contains(attr::BUILD));
}

#[test]
fn windows11_23h2_pro_alertes() {
    // ProductName indique « Windows 10 » sur Windows 11 : ignoré.
    let r = || {
        poste(
            &[
                ("ProductName", "Windows 10 Pro"),
                ("EditionID", "Professional"),
                ("DisplayVersion", "23H2"),
                ("CurrentBuild", "22631"),
                ("InstallationType", "Client"),
            ],
            Some(4317),
        )
    };
    let cas = [
        ("2025-01-01", "supporte", Verdict::Ok, None),
        (
            "2025-08-13",
            "finProche90",
            Verdict::AVerifier,
            Some(code::FIN_SUPPORT_J90),
        ),
        (
            "2025-10-12",
            "finProche30",
            Verdict::AVerifier,
            Some(code::FIN_SUPPORT_J30),
        ),
        (
            "2025-11-11",
            "finProche30",
            Verdict::AVerifier,
            Some(code::FIN_SUPPORT_J30),
        ),
        (
            "2025-11-12",
            "expire",
            Verdict::AVerifier,
            Some(code::SUPPORT_EXPIRE),
        ),
    ];
    for (jour, etat, verdict, motif) in cas {
        let s = analyser(r(), jour);
        let e = seul(&s);
        assert_eq!(e.libelle, "Windows 11 23H2", "{jour}");
        assert_eq!(e.texte(attr::PRODUIT), Some("windows11"));
        assert_eq!(e.texte(attr::ETAT_SUPPORT), Some(etat), "{jour}");
        assert_eq!(e.verdict, verdict, "{jour}");
        assert_eq!(
            codes_motifs(e),
            motif.into_iter().collect::<Vec<_>>(),
            "{jour}"
        );
        assert!(e.valeur(attr::FIN_ESU).is_none());
    }
    let s = analyser(r(), "2025-08-13");
    assert_eq!(
        seul(&s).valeur(attr::JOURS_AVANT_FIN),
        Some(&Valeur::Entier(90))
    );
}

#[test]
fn windows11_entreprise_calendrier_long() {
    let r = poste(
        &[
            ("EditionID", "Enterprise"),
            ("DisplayVersion", "23H2"),
            ("CurrentBuild", "22631"),
            ("InstallationType", "Client"),
        ],
        None,
    );
    let s = analyser(r, "2026-01-15");
    let e = seul(&s);
    assert_eq!(e.texte(attr::FAMILLE_EDITIONS), Some("entreprise"));
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2026-11-10"));
    assert_eq!(e.texte(attr::BUILD), Some("22631"));
    assert_eq!(e.verdict, Verdict::Ok);
}

#[test]
fn ltsc_2021_et_iot() {
    let r = |edition| {
        poste(
            &[
                ("EditionID", edition),
                ("DisplayVersion", "21H2"),
                ("CurrentBuild", "19044"),
                ("InstallationType", "Client"),
            ],
            Some(5000),
        )
    };
    let s = analyser(r("EnterpriseS"), "2026-12-10");
    let e = seul(&s);
    assert_eq!(e.libelle, "Windows 10 LTSC 2021");
    assert_eq!(e.texte(attr::FAMILLE_EDITIONS), Some("ltsc"));
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2027-01-12"));
    assert_eq!(e.texte(attr::ETAT_SUPPORT), Some("finProche90"));
    assert!(e.valeur(attr::FIN_ESU).is_none());

    let s = analyser(r("IoTEnterpriseS"), "2026-12-10");
    let e = seul(&s);
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2032-01-13"));
    assert_eq!(e.verdict, Verdict::Ok);
}

#[test]
fn serveur_hors_perimetre() {
    let r = poste(
        &[
            ("ProductName", "Windows Server 2022 Standard"),
            ("EditionID", "ServerStandard"),
            ("DisplayVersion", "21H2"),
            ("CurrentBuild", "20348"),
            ("InstallationType", "Server"),
        ],
        None,
    );
    let s = analyser(r, "2026-12-10");
    let e = seul(&s);
    assert_eq!(codes_avert(&s), [code::SYSTEME_HORS_PERIMETRE]);
    assert_eq!(e.libelle, "Windows Server 2022 Standard");
    assert_eq!(e.texte(attr::ETAT_SUPPORT), Some("horsPerimetre"));
    assert_eq!(e.verdict, Verdict::NonEvalue);
    assert!(e.motifs.is_empty());
}

#[test]
fn windows10_ancien_borne_au_plus_tard() {
    // Windows 10 1809 hors LTSC : absent de la table, borne de la 22H2.
    let r = poste(
        &[
            ("EditionID", "Professional"),
            ("ReleaseId", "1809"),
            ("CurrentBuild", "17763"),
        ],
        None,
    );
    let s = analyser(r, "2026-12-10");
    let e = seul(&s);
    assert!(s.avertissements.is_empty());
    assert_eq!(e.texte(attr::VERSION), Some("1809"));
    assert_eq!(
        e.valeur(attr::FIN_SUPPORT_APPROXIMATIVE),
        Some(&Valeur::Booleen(true))
    );
    assert_eq!(e.texte(attr::ETAT_SUPPORT), Some("expire"));
    assert_eq!(codes_motifs(e), [code::SUPPORT_EXPIRE]);
}

#[test]
fn windows_8_1_expire_sans_date() {
    let r = poste(
        &[
            ("ProductName", "Windows 8.1 Pro"),
            ("EditionID", "Professional"),
            ("CurrentBuild", "9600"),
        ],
        None,
    );
    let s = analyser(r, "2026-12-10");
    let e = seul(&s);
    assert_eq!(e.libelle, "Windows 8.1 Pro");
    assert_eq!(e.texte(attr::PRODUIT), Some("ancien"));
    assert_eq!(e.valeur(attr::FIN_SUPPORT), Some(&Valeur::Inconnu));
    assert_eq!(e.verdict, Verdict::AVerifier);
}

#[test]
fn version_plus_recente_que_la_table() {
    let r = poste(
        &[
            ("EditionID", "Professional"),
            ("DisplayVersion", "27H2"),
            ("CurrentBuild", "28000"),
        ],
        None,
    );
    let s = analyser(r, "2026-12-10");
    let e = seul(&s);
    assert_eq!(codes_avert(&s), [code::VERSION_HORS_TABLE]);
    assert_eq!(e.libelle, "Windows 11 27H2");
    assert_eq!(e.texte(attr::ETAT_SUPPORT), Some("inconnu"));
    assert_eq!(e.verdict, Verdict::NonEvalue);
}

#[test]
fn valeurs_manquantes_ou_corrompues() {
    // DisplayVersion absent : nom tiré de la table. Édition absente : calendrier
    // grand public (prudent).
    let r = poste(&[("CurrentBuildNumber", "22621")], None);
    let s = analyser(r, "2024-01-01");
    let e = seul(&s);
    assert_eq!(e.texte(attr::VERSION), Some("22H2"));
    assert_eq!(e.texte(attr::FAMILLE_EDITIONS), Some("inconnue"));
    assert_eq!(e.valeur(attr::EDITION), Some(&Valeur::Inconnu));
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2024-10-08"));

    // Build illisible : élément quand même, avertissement, pas de verdict.
    let r = poste(&[("EditionID", "Core"), ("CurrentBuild", "19O45")], None);
    let s = analyser(r, "2026-12-10");
    let e = seul(&s);
    assert_eq!(codes_avert(&s), [noyau::codes::FORMAT_INATTENDU]);
    assert_eq!(e.valeur(attr::BUILD), Some(&Valeur::Inconnu));
    assert_eq!(e.verdict, Verdict::NonEvalue);

    // Build absent.
    let r = poste(&[("EditionID", "Core"), ("CurrentBuild", "  ")], None);
    let s = analyser(r, "2026-12-10");
    assert_eq!(codes_avert(&s), [noyau::codes::FORMAT_INATTENDU]);
}

#[test]
fn cle_absente_ou_illisible() {
    let s = analyser(RegistreMemoire::new(), "2026-12-10");
    assert!(s.elements.is_empty());
    assert_eq!(codes_avert(&s), [code::VERSION_INTROUVABLE]);

    let r = RegistreMemoire::new().avec_cle_illisible(Ruche::Machine, CLE_VERSION);
    let s = analyser(r, "2026-12-10");
    assert!(s.elements.is_empty());
    assert_eq!(codes_avert(&s), [noyau::codes::REGISTRE_ILLISIBLE]);
    assert_eq!(
        s.avertissements[0].chemin.as_deref(),
        Some(r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion")
    );
}

#[test]
fn cle_stable() {
    let a = analyser(windows10_22h2_famille(), "2026-01-01");
    let b = analyser(windows10_22h2_famille(), "2026-12-10");
    assert_eq!(seul(&a).cle, seul(&b).cle);
    assert_eq!(seul(&a).cle.as_str(), "windows:systeme");
}

// ------------------------------------------------- table de la base (VIG-60)

fn analyser_avec_table(registre: RegistreMemoire, aujourdhui: &str, table: &str) -> SortieModule {
    let ctx = Contexte {
        env: Environnement::sous_racine(Path::new("/inexistant"), Arc::new(registre)),
        annulation: Annulation::new(),
    };
    ModuleVersionWindows::avec_date(j(aujourdhui))
        .avec_table(table.to_owned())
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn table_de_la_base_prioritaire() {
    // Même table que l'embarquée, avec une fin de support repoussée pour
    // 22H2 et une révision distincte : c'est elle qui est utilisée.
    let mut table: serde_json::Value =
        serde_json::from_str(include_str!("../src/cycle-de-vie.json")).unwrap_or_default();
    table["revision"] = "base-test".into();
    for v in table["versions"].as_array_mut().into_iter().flatten() {
        if v["build"] == 19045 {
            v["finGrandPublic"] = "2030-01-01".into();
        }
    }
    let s = analyser_avec_table(windows10_22h2_famille(), "2026-03-01", &table.to_string());
    let e = seul(&s);
    assert!(s.avertissements.is_empty());
    assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2030-01-01"));
    assert_eq!(e.texte(attr::REVISION_TABLE), Some("base-test"));
}

#[test]
fn table_de_la_base_plus_ancienne_ignoree() {
    // Une base ancienne ne doit pas ramener la fin de l'ESU à 2026.
    let table = include_str!("../src/cycle-de-vie.json")
        .replace("2026-12-22", "2026-12-10")
        .replace(
            "\"finGrandPublic\": \"2027-10-12\",\n    \"finE",
            "\"finGrandPublic\": \"2026-10-13\",\n    \"finE",
        );
    let s = analyser_avec_table(windows10_22h2_famille(), "2026-12-22", &table);
    assert_eq!(seul(&s).texte(attr::FIN_ESU), Some("2027-10-12"));
    assert_eq!(codes_motifs(seul(&s)), [code::ESU_A_VERIFIER]);
}

#[test]
fn table_de_la_base_refusee_repli_embarque() {
    for table in [
        "{}",
        "pas du json",
        r#"{"format":99,"revision":"x","versions":[]}"#,
    ] {
        let s = analyser_avec_table(windows10_22h2_famille(), "2026-03-01", table);
        let e = seul(&s);
        assert_eq!(codes_avert(&s), vec![code::TABLE_BASE_REFUSEE]);
        assert_eq!(e.texte(attr::FIN_SUPPORT), Some("2025-10-14"));
    }
}

#[test]
fn table_embarquee_jamais_en_retard_sur_la_base_embarquee() {
    // La base embarquée est signée hors du dépôt : elle peut avoir une
    // révision de retard, jamais d'avance. À révision égale, même contenu
    // (voir crates/reputation/donnees/README.md).
    let base = reputation::charger(None, &|p| p.display().to_string());
    let embarquee: serde_json::Value =
        serde_json::from_str(include_str!("../src/cycle-de-vie.json")).unwrap_or_default();
    let table = base.base.cycle_de_vie().cloned().unwrap_or_default();
    let revision = |t: &serde_json::Value| t["revision"].as_str().unwrap_or("").to_owned();
    assert!(revision(&embarquee) >= revision(&table));
    if revision(&embarquee) == revision(&table) {
        assert_eq!(table, embarquee);
    }
}
