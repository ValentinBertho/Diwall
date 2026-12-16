use historique::approbations::Approbation;
use historique::{Changement, Ecart, Nature};
use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut, Valeur, Verdict};

use super::*;
use crate::html::{MARQUEUR, RefusLecture, assembler, lire};

/// Analyse enregistrée par la v0.1 (fixture de la crate historique).
const SCAN_V01: &str = include_str!("../../historique/tests/fixtures/scan-0001765360800000.json");

fn cle(genre: Genre, s: &str) -> CleElement {
    CleElement::nouvelle(genre, &[s])
}

fn analyse() -> Rapport {
    let profil = Element::nouveau(
        cle(Genre::ProfilNavigateur, "Profile 1"),
        Genre::ProfilNavigateur,
        "Jean Dupont",
    )
    .attribut(
        "dossier",
        r"C:\Users\jdupont\AppData\Local\Google\Chrome\User Data\Profile 1",
    );
    let mut ext = Element::nouveau(
        cle(Genre::ExtensionChromium, "abc"),
        Genre::ExtensionChromium,
        "Coupons",
    )
    .avec_parent(&profil.cle);
    ext.verdict = Verdict::AVerifier;
    let mut connue = Element::nouveau(
        cle(Genre::OutilAccesDistance, "anydesk"),
        Genre::OutilAccesDistance,
        "AnyDesk",
    )
    .attribut("chemin", r"C:\Users\jdupont\Downloads\AnyDesk.exe");
    connue.verdict = Verdict::AVerifier;
    let mut signalee = Element::nouveau(
        cle(Genre::ExtensionChromium, "zzz"),
        Genre::ExtensionChromium,
        "Mauvaise",
    );
    signalee.verdict = Verdict::ARetirer;
    let mut nv = Element::nouveau(
        cle(Genre::ReglageSysteme, "hosts"),
        Genre::ReglageSysteme,
        "hosts",
    );
    nv.verdict = Verdict::NonEvalue;
    Rapport {
        version_format: 1,
        debut_unix_ms: 1_797_416_500_000.0,
        duree_ms: 2140,
        modules: vec![
            ResultatModule {
                module: "extensions".into(),
                statut: Statut::Complet,
                elements: vec![profil, ext, signalee],
                avertissements: vec![],
                duree_ms: 10,
            },
            ResultatModule {
                module: "accesDistance".into(),
                statut: Statut::Complet,
                elements: vec![connue, nv],
                avertissements: vec![],
                duree_ms: 5,
            },
            ResultatModule {
                module: "demarrage".into(),
                statut: Statut::Echec {
                    code: "x".into(),
                    detail: "PC-SALON injoignable".into(),
                },
                elements: vec![],
                avertissements: vec![],
                duree_ms: 1,
            },
        ],
    }
}

fn ecart() -> Ecart {
    Ecart {
        precedent_unix_ms: 1_796_811_700_000.0,
        actuel_unix_ms: 1_797_416_500_000.0,
        changements: vec![Changement {
            module: "extensions".into(),
            cle: cle(Genre::ExtensionChromium, "abc"),
            genre: Genre::ExtensionChromium,
            parent: None,
            libelle: "Coupons".into(),
            nature: Nature::Ajout,
            verdict: Verdict::AVerifier,
            verdict_precedent: None,
            attributs: vec![],
            incertain: false,
        }],
        modules_non_compares: vec![],
    }
}

fn identites() -> Identites {
    Identites {
        utilisateur: vec!["jdupont".into()],
        poste: vec!["PC-SALON".into()],
        profils: vec!["Jean Dupont".into()],
        comptes: Vec::new(),
    }
}

fn entree<'a>(
    a: &'a Rapport,
    e: Option<&'a Ecart>,
    approuves: &'a [CleElement],
    approbations: &'a [Approbation],
    masquer: Option<&'a Identites>,
) -> Entree<'a> {
    Entree {
        analyse: a,
        ecart: e,
        approuves,
        approbations,
        base: BaseRapport {
            revision: 3,
            publie_le: "2026-12-08".into(),
            origine: "embarquee".into(),
        },
        application: Application {
            nom: "Diwall".into(),
            version: "0.1.3".into(),
        },
        langue: "fr".into(),
        poste_id: "7f3a9c1e5b2d4a60".into(),
        genere_le_unix_ms: 1_797_416_520_000.0,
        masquer,
        nom_poste: Some("PC-SALON".into()),
        inclure_notes: true,
        epingle_reference: Some("après réinstallation".into()),
        libelle: None,
    }
}

fn approbations() -> (Vec<CleElement>, Vec<Approbation>) {
    let anydesk = cle(Genre::OutilAccesDistance, "anydesk");
    let perimee = Approbation {
        cle: cle(Genre::ExtensionChromium, "ancienne"),
        empreinte: "e2".into(),
        date_unix_ms: 1,
        libelle: None,
        genre: None,
        note: None,
    };
    let valable = Approbation {
        cle: anydesk.clone(),
        empreinte: "e1".into(),
        date_unix_ms: 1_797_000_000_000,
        libelle: Some("AnyDesk".into()),
        genre: Some("outilAccesDistance".into()),
        note: Some("installé par jdupont pour l'assistance".into()),
    };
    (vec![anydesk], vec![valable, perimee])
}

#[test]
fn resume_compte_sans_conteneurs_ni_approuves() {
    let a = analyse();
    let e = ecart();
    let (approuves, _) = approbations();
    let r = resumer(&a, Some(&e), &approuves);
    assert_eq!(
        r,
        ResumeRapport {
            a_verifier: 1, // Coupons ; AnyDesk est reconnu
            a_retirer: 1,
            non_evalue: 1,
            changements: 1,
            modules_en_echec: 1,
        }
    );
}

#[test]
fn rapport_en_clair() {
    let (a, e) = (analyse(), ecart());
    let (approuves, apps) = approbations();
    let r =
        construire(entree(&a, Some(&e), &approuves, &apps, None)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.schema, SCHEMA);
    assert!(!r.masquage.actif);
    assert_eq!(r.poste.nom.as_deref(), Some("PC-SALON"));
    assert_eq!(r.acceptes.len(), 1, "seules les approbations valables");
    assert_eq!(
        r.comparaison.as_ref().map(|c| c.reference_unix_ms),
        Some(1_796_811_700_000.0)
    );
    assert_eq!(nom_fichier(&r), "diwall-PC-SALON-2026-12-16.html");
}

#[test]
fn rapport_masque_sans_donnee_personnelle() {
    let (a, e) = (analyse(), ecart());
    let (approuves, apps) = approbations();
    let id = identites();
    let r = construire(entree(&a, Some(&e), &approuves, &apps, Some(&id)))
        .unwrap_or_else(|e| panic!("{e}"));
    let texte = json(&r).unwrap_or_else(|e| panic!("{e}"));
    for interdit in ["jdupont", "JDUPONT", "PC-SALON", "pc-salon", "Jean Dupont"] {
        assert!(!texte.contains(interdit), "{interdit} présent");
    }
    assert!(texte.contains("‹utilisateur›"));
    assert!(texte.contains("‹profil 1›"));
    assert_eq!(r.poste.nom, None);
    assert_eq!(r.poste.id, "7f3a9c1e5b2d4a60");
    assert_eq!(r.masquage.categories, ["poste", "profils", "utilisateur"]);
    assert_eq!(nom_fichier(&r), "diwall-7f3a9c1e-2026-12-16.html");
}

const PAGE: &str = "<!DOCTYPE html><html><head><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'\"></head><body><p>x</p><!--DIWALL-DONNEES--></body></html>";

#[test]
fn assemblage_puis_lecture() {
    let (a, e) = (analyse(), ecart());
    let mut r = construire(entree(&a, Some(&e), &[], &[], None)).unwrap_or_else(|e| panic!("{e}"));
    // Une valeur hostile ne doit pas pouvoir refermer la balise.
    r.analyse.modules[0].elements[1].libelle = "</script><script>alert(1)</script> & <!--".into();
    let page = assembler(PAGE, &r).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(page.matches("</script>").count(), 1);
    assert!(!page.contains(MARQUEUR));
    assert!(!page.contains("<script>alert"));
    let relu = lire(&page).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(relu, r);
    // Enveloppe JSON seule.
    let seul = json(&r).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lire(&seul), Ok(r));
}

#[test]
fn pages_refusees() {
    let r = construire(entree(&analyse(), None, &[], &[], None)).unwrap_or_else(|e| panic!("{e}"));
    let cas = [
        PAGE.replace("<!DOCTYPE html>", ""),
        PAGE.replace(MARQUEUR, ""),
        PAGE.replace("<p>x</p>", MARQUEUR),
        PAGE.replace("<p>x</p>", "<SCRIPT src=x></SCRIPT>"),
        PAGE.replace("Content-Security-Policy", "x"),
    ];
    for page in cas {
        assert!(assembler(&page, &r).is_err(), "{page}");
    }
}

#[test]
fn lecture_refuse_l_inattendu() {
    assert_eq!(lire("<html>rien</html>"), Err(RefusLecture::PasUnRapport));
    assert_eq!(
        lire(r#"{"schema":"autre","schemaVersion":1}"#),
        Err(RefusLecture::PasUnRapport)
    );
    assert_eq!(
        lire(r#"{"schema":"diwall.rapport","schemaVersion":99}"#),
        Err(RefusLecture::VersionPlusRecente(99))
    );
    assert!(matches!(
        lire(r#"{"schema":"diwall.rapport","schemaVersion":1}"#),
        Err(RefusLecture::Invalide(_))
    ));
    assert_eq!(
        lire(&" ".repeat(html::TAILLE_MAX_HTML + 1)),
        Err(RefusLecture::TropGrand)
    );
}

#[test]
fn analyse_de_la_v01_exportable() {
    let a: Rapport = serde_json::from_str(SCAN_V01).unwrap_or_else(|e| panic!("{e}"));
    let r = construire(entree(&a, None, &[], &[], Some(&identites())))
        .unwrap_or_else(|e| panic!("{e}"));
    let page = assembler(PAGE, &r).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(
        lire(&page).map(|x| x.analyse.modules.len()),
        Ok(a.modules.len())
    );
}

#[test]
fn valeurs_inconnues_conservees() {
    let mut a = analyse();
    a.modules[0].elements[1] = a.modules[0].elements[1]
        .clone()
        .attribut("x", Valeur::Inconnu);
    let r = construire(entree(&a, None, &[], &[], None)).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(lire(&json(&r).unwrap_or_default()), Ok(r));
}

proptest::proptest! {
    #[test]
    fn lecture_sans_panique(s in ".{0,300}") {
        let _ = lire(&s);
        let _ = lire(&format!(r#"<script type="application/json" id="diwall-rapport">{s}</script>"#));
    }
}

#[test]
fn notes_incluses_masquees_ou_exclues() {
    let a = analyse();
    let (approuves, liste) = approbations();
    let ids = identites();
    let r = construire(entree(&a, None, &approuves, &liste, Some(&ids)))
        .unwrap_or_else(|e| panic!("{e}"));
    let note = r.acceptes[0].note.clone().unwrap_or_default();
    assert!(note.contains("‹utilisateur›"), "{note}");
    assert!(!note.contains("jdupont"));

    let mut sans = entree(&a, None, &approuves, &liste, None);
    sans.inclure_notes = false;
    let r = construire(sans).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.acceptes[0].note, None);
}

#[test]
fn libelle_conserve_meme_masque() {
    // Le libellé est choisi pour être partagé (3.1) : il reste présent quand
    // le nom du PC est masqué, et sert au nom du fichier.
    let a = analyse();
    let ids = identites();
    let mut avec = entree(&a, None, &[], &[], Some(&ids));
    avec.libelle = Some("Comptabilité".into());
    let r = construire(avec).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(r.poste.nom, None);
    assert_eq!(r.poste.libelle.as_deref(), Some("Comptabilité"));
}
