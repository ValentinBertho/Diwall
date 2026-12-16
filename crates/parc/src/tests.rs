#![allow(clippy::unwrap_used)]

use historique::approbations::{Approbation, empreinte};
use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut, Verdict};
use rapport_export::{Application, BaseRapport, Entree};

use super::referentiel::{self, RefusReferentiel};
use super::*;

const ID_A: &str = "0123456789abcdef";
const ID_B: &str = "fedcba9876543210";

fn element(genre: Genre, id: &str, verdict: Verdict) -> Element {
    let mut e = Element::nouveau(CleElement::nouvelle(genre, &[id]), genre, id)
        .attribut("id", id)
        .attribut_suivi("chemin", format!(r"C:\Outils\{id}.exe"));
    e.verdict = verdict;
    e
}

fn analyse(elements: Vec<Element>) -> Rapport {
    Rapport {
        version_format: 1,
        debut_unix_ms: 0.0,
        duree_ms: 1,
        modules: vec![ResultatModule {
            module: "accesDistance".into(),
            statut: Statut::Complet,
            elements,
            avertissements: vec![],
            duree_ms: 1,
        }],
    }
}

fn rapport(id: &str, nom: Option<&str>, date: f64) -> RapportExport {
    let a = analyse(vec![element(
        Genre::OutilAccesDistance,
        "anydesk",
        Verdict::AVerifier,
    )]);
    rapport_export::construire(Entree {
        analyse: &a,
        ecart: None,
        approuves: &[],
        approbations: &[],
        base: BaseRapport {
            revision: 1,
            publie_le: "2026-12-01".into(),
            origine: "embarquee".into(),
        },
        application: Application {
            nom: "Diwall".into(),
            version: "0.1.4".into(),
        },
        langue: "fr".into(),
        poste_id: id.into(),
        genere_le_unix_ms: date,
        masquer: None,
        nom_poste: nom.map(str::to_owned),
        inclure_notes: false,
        epingle_reference: None,
        libelle: None,
    })
    .unwrap()
}

#[test]
fn depot_nom_fixe_et_remplace() {
    let tmp = tempfile::tempdir().unwrap();
    let nom = deposer(tmp.path(), &rapport(ID_A, Some("PC-1"), 1.0)).unwrap();
    assert_eq!(nom, format!("diwall-poste-{ID_A}.json"));
    deposer(tmp.path(), &rapport(ID_A, Some("PC-1"), 2.0)).unwrap();
    let fichiers: Vec<_> = std::fs::read_dir(tmp.path()).unwrap().collect();
    assert_eq!(fichiers.len(), 1);
    let liste = lister(tmp.path()).unwrap();
    assert_eq!(liste.postes.len(), 1);
    assert_eq!(liste.postes[0].derniere_unix_ms, 2.0);
    assert_eq!(liste.postes[0].resume.a_verifier, 1);
}

#[test]
fn depot_dossier_absent_refuse() {
    let tmp = tempfile::tempdir().unwrap();
    let absent = tmp.path().join("absent");
    assert!(matches!(
        deposer(&absent, &rapport(ID_A, None, 1.0)),
        Err(ErreurParc::Dossier(_))
    ));
    assert!(!absent.exists());
}

#[test]
fn liste_plus_recent_par_poste_et_illisibles() {
    let tmp = tempfile::tempdir().unwrap();
    let ecrire = |nom: &str, r: &RapportExport| {
        std::fs::write(tmp.path().join(nom), rapport_export::json(r).unwrap()).unwrap();
    };
    ecrire("diwall-a-ancien.json", &rapport(ID_A, Some("PC-1"), 1.0));
    ecrire("diwall-a-recent.json", &rapport(ID_A, Some("PC-1"), 5.0));
    ecrire("diwall-b.json", &rapport(ID_B, None, 3.0));
    std::fs::write(tmp.path().join("diwall-casse.json"), b"{pas json").unwrap();
    std::fs::write(tmp.path().join("notes.txt"), b"ignore").unwrap();
    std::fs::write(
        tmp.path().join("diwall-futur.json"),
        br#"{"schema":"diwall.rapport","schemaVersion":99}"#,
    )
    .unwrap();
    std::fs::create_dir(tmp.path().join("diwall-dossier.json")).unwrap();
    let liste = lister(tmp.path()).unwrap();
    assert_eq!(liste.postes.len(), 2);
    let a = liste.postes.iter().find(|p| p.id == ID_A).unwrap();
    assert_eq!(a.fichier, "diwall-a-recent.json");
    assert!(!a.conflit);
    assert_eq!(liste.illisibles, vec!["diwall-casse.json".to_owned()]);
    assert_eq!(liste.plus_recents, 1);
    assert_eq!(liste.ignores, 0);
}

#[test]
fn postes_clones_signales() {
    let tmp = tempfile::tempdir().unwrap();
    for (nom, pc) in [("diwall-1.json", "PC-1"), ("diwall-2.json", "PC-2")] {
        std::fs::write(
            tmp.path().join(nom),
            rapport_export::json(&rapport(ID_A, Some(pc), 1.0)).unwrap(),
        )
        .unwrap();
    }
    let liste = lister(tmp.path()).unwrap();
    assert_eq!(liste.postes.len(), 1);
    assert!(liste.postes[0].conflit);
}

#[test]
fn lecture_confinee() {
    let tmp = tempfile::tempdir().unwrap();
    for nom in [
        "../diwall-x.json",
        "sous/diwall-x.json",
        "autre.json",
        referentiel::FICHIER,
    ] {
        assert!(lire_rapport(tmp.path(), nom).is_err(), "{nom}");
    }
}

#[test]
fn page_html_exportee_acceptee() {
    let tmp = tempfile::tempdir().unwrap();
    let page = format!(
        "<!doctype html><html><head><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'\"></head><body>{}</body></html>",
        rapport_export::html::MARQUEUR
    );
    let html = rapport_export::html::assembler(&page, &rapport(ID_B, None, 1.0)).unwrap();
    std::fs::write(tmp.path().join("diwall-b-2026-12-16.html"), html).unwrap();
    let liste = lister(tmp.path()).unwrap();
    assert_eq!(liste.postes.len(), 1);
    assert_eq!(liste.postes[0].id, ID_B);
}

fn approbation(e: &Element) -> Approbation {
    Approbation {
        cle: e.cle.clone(),
        empreinte: empreinte(e),
        date_unix_ms: 1,
        libelle: Some(e.libelle.clone()),
        genre: None,
        note: Some("note privée".into()),
    }
}

#[test]
fn referentiel_construit_puis_applique() {
    let outil = element(Genre::OutilAccesDistance, "anydesk", Verdict::AVerifier);
    let ext = element(Genre::ExtensionChromium, "abc", Verdict::AVerifier);
    let local = analyse(vec![outil.clone(), ext.clone()]);
    let r = referentiel::construire(
        &[approbation(&outil), approbation(&ext)],
        Some(&local),
        10.0,
        "0.1.4",
    );
    assert_eq!(r.acces_distance_autorises, vec!["anydesk".to_owned()]);
    assert_eq!(r.acceptes.len(), 1);
    let json = referentiel::json(&r).unwrap();
    assert!(!json.contains("note privée"));

    let lu = referentiel::lire(json.as_bytes()).unwrap();
    assert_eq!(lu.referentiel, r);
    assert_eq!(lu.empreinte.len(), 64);

    // Sur un autre poste : l'outil, installé ailleurs, est autorisé ;
    // l'extension modifiée ne l'est plus ; un « À retirer » jamais.
    let mut ext_modifiee = ext.clone();
    ext_modifiee.attributs_suivis.insert("version".into());
    ext_modifiee = ext_modifiee.attribut_suivi("version", "2");
    let mut outil_ailleurs = outil
        .clone()
        .attribut_suivi("chemin", r"D:\autre\AnyDesk.exe");
    outil_ailleurs.verdict = Verdict::AVerifier;
    let mut retirer = element(Genre::OutilAccesDistance, "anydesk", Verdict::ARetirer);
    retirer.cle = CleElement::nouvelle(Genre::OutilAccesDistance, &["anydesk", "copie"]);
    let autre_outil = element(Genre::OutilAccesDistance, "teamviewer", Verdict::AVerifier);
    let poste = analyse(vec![
        outil_ailleurs.clone(),
        ext_modifiee,
        retirer,
        autre_outil,
    ]);
    assert_eq!(
        referentiel::approuves(&poste, &lu.referentiel),
        vec![outil_ailleurs.cle.clone()]
    );
    // L'extension intacte est acceptée.
    let intact = analyse(vec![ext.clone()]);
    assert_eq!(
        referentiel::approuves(&intact, &lu.referentiel),
        vec![ext.cle]
    );
}

#[test]
fn referentiel_modifie_change_d_empreinte() {
    let r = referentiel::construire(&[], None, 1.0, "0.1.4");
    let a = referentiel::lire(referentiel::json(&r).unwrap().as_bytes()).unwrap();
    let mut r2 = r.clone();
    r2.acces_distance_autorises.push("anydesk".into());
    let b = referentiel::lire(referentiel::json(&r2).unwrap().as_bytes()).unwrap();
    assert_ne!(a.empreinte, b.empreinte);
}

#[test]
fn referentiel_hostile_refuse() {
    assert_eq!(
        referentiel::lire(br#"{"schema":"diwall.referentiel","schemaVersion":7}"#),
        Err(RefusReferentiel::VersionPlusRecente(7))
    );
    assert!(referentiel::lire(br#"{"schema":"autre","schemaVersion":1}"#).is_err());
    let mauvais = br#"{"schema":"diwall.referentiel","schemaVersion":1,"creeLeUnixMs":1,"application":"x","acceptes":[],"accesDistanceAutorises":["../x"]}"#;
    assert!(matches!(
        referentiel::lire(mauvais),
        Err(RefusReferentiel::Invalide(_))
    ));
    let gros = vec![b' '; 2 * 1024 * 1024];
    assert_eq!(referentiel::lire(&gros), Err(RefusReferentiel::TropGrand));
}

#[test]
fn referentiel_sans_rapport_reconnait_les_cles_d_outils() {
    let outil = element(Genre::OutilAccesDistance, "rustdesk", Verdict::AVerifier);
    let r = referentiel::construire(&[approbation(&outil)], None, 1.0, "0.1.4");
    assert_eq!(r.acces_distance_autorises, vec!["rustdesk".to_owned()]);
    assert!(r.acceptes.is_empty());
}

#[test]
fn referentiel_ecrit_puis_relu_dans_le_dossier() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(lire_referentiel(tmp.path()), Ok(None));
    let r = referentiel::construire(&[], None, 1.0, "0.1.4");
    let emp = ecrire_referentiel(tmp.path(), &r).unwrap();
    let lu = lire_referentiel(tmp.path()).unwrap().unwrap();
    assert_eq!(lu.empreinte, emp);
    // Le référentiel n'est pas compté comme un rapport illisible.
    assert!(lister(tmp.path()).unwrap().illisibles.is_empty());
}

#[test]
fn fichier_choisi_controle() {
    let tmp = tempfile::tempdir().unwrap();
    let json = tmp.path().join("r.json");
    std::fs::write(
        &json,
        rapport_export::json(&rapport(ID_A, None, 1.0)).unwrap(),
    )
    .unwrap();
    assert_eq!(lire_chemin(&json).unwrap().poste.id, ID_A);
    let exe = tmp.path().join("r.exe");
    std::fs::write(&exe, b"MZ").unwrap();
    assert!(lire_chemin(&exe).is_err());
    assert!(lire_chemin(&tmp.path().join("absent.json")).is_err());
}
