#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;

use noyau::{Annulation, Environnement, RegistreMemoire, Valeur};

use super::*;

fn compte(nom: &str, rid: u32, actif: bool, administrateur: bool, courant: bool) -> CompteLocal {
    CompteLocal {
        nom: nom.into(),
        rid,
        actif,
        administrateur,
        courant,
    }
}

fn analyser(source: SourceMemoire) -> Result<SortieModule, ErreurModule> {
    let ctx = Contexte {
        env: Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new())),
        annulation: Annulation::new(),
    };
    ModuleComptes::new(Arc::new(source)).analyser(&ctx)
}

fn codes(c: &CompteLocal) -> (Verdict, Vec<String>) {
    let (v, m) = juger(c);
    (v, m.into_iter().map(|m| m.code).collect())
}

#[test]
fn verdicts() {
    // Poste ordinaire : le compte de la session est administrateur.
    assert_eq!(
        codes(&compte("anne", 1001, true, true, true)),
        (Verdict::Ok, vec![])
    );
    assert_eq!(
        codes(&compte("enfant", 1002, true, false, false)),
        (Verdict::Ok, vec![])
    );
    // Comptes intégrés désactivés : normal.
    assert_eq!(
        codes(&compte("Administrateur", 500, false, true, false)).0,
        Verdict::Ok
    );
    assert_eq!(
        codes(&compte("Invité", 501, false, false, false)).0,
        Verdict::Ok
    );
    // Signes.
    assert_eq!(
        codes(&compte("Administrateur", 500, true, true, false)),
        (
            Verdict::AVerifier,
            vec![motifs::ADMINISTRATEUR_INTEGRE_ACTIF.to_owned()]
        )
    );
    assert_eq!(
        codes(&compte("Invité", 501, true, false, false)),
        (Verdict::AVerifier, vec![motifs::INVITE_ACTIF.to_owned()])
    );
    assert_eq!(
        codes(&compte("support", 1003, true, true, false)),
        (
            Verdict::AVerifier,
            vec![motifs::AUTRE_ADMINISTRATEUR.to_owned()]
        )
    );
    // Administrateur désactivé : rien.
    assert_eq!(
        codes(&compte("ancien", 1004, false, true, false)).0,
        Verdict::Ok
    );
}

#[test]
fn elements_sans_nom_dans_la_cle() {
    let s = analyser(SourceMemoire(Ok(Comptes {
        locaux: vec![
            compte("Jean Dupont", 1001, true, true, true),
            compte("Administrateur", 500, false, true, false),
        ],
        externes: vec![MembreExterne {
            nom: r"ENTREPRISE\Admins du domaine".into(),
            sid: "S-1-5-21-1-2-3-512".into(),
            groupe: true,
        }],
    })))
    .unwrap();
    let cles: Vec<_> = s.elements.iter().map(|e| e.cle.as_str()).collect();
    assert_eq!(
        cles,
        ["compte:1001", "compte:500", "compte:S-1-5-21-1-2-3-512"]
    );
    assert!(cles.iter().all(|c| !c.contains("Jean")));
    let jean = &s.elements[0];
    assert_eq!(jean.libelle, "Jean Dupont");
    assert_eq!(
        jean.valeur(attr::ADMINISTRATEUR),
        Some(&Valeur::Booleen(true))
    );
    assert_eq!(
        jean.valeur(attr::SESSION_COURANTE),
        Some(&Valeur::Booleen(true))
    );
    assert!(jean.attributs_suivis.contains(attr::ADMINISTRATEUR));
    assert!(jean.attributs_suivis.contains(attr::COMPTE_ACTIF));
    assert!(!jean.attributs_suivis.contains(attr::SESSION_COURANTE));
    assert_eq!(
        s.elements[1].texte(attr::COMPTE_INTEGRE),
        Some("administrateur")
    );
    let groupe = &s.elements[2];
    assert_eq!(groupe.verdict, Verdict::NonEvalue);
    assert_eq!(groupe.texte(attr::ORIGINE), Some("groupe"));
}

#[test]
fn lecture_impossible_echec_du_module() {
    let e = analyser(SourceMemoire(Err("NetUserEnum : 5".into())))
        .err()
        .unwrap();
    assert_eq!(e.code, "comptesIllisibles");
    assert!(
        analyser(SourceMemoire::default())
            .unwrap()
            .elements
            .is_empty()
    );
}

#[test]
fn rapprochement_des_membres() {
    let c = assembler(
        vec![
            ("anne".into(), 1001, true),
            ("support".into(), 1002, true),
            ("Administrateur".into(), 500, false),
        ],
        vec![
            (r"PC-SALON\anne".into(), "S-1-5-21-1-2-3-1001".into(), false),
            (
                r"pc-salon\Administrateur".into(),
                "S-1-5-21-1-2-3-500".into(),
                false,
            ),
            (
                r"AzureAD\Anne Martin".into(),
                "S-1-12-1-9-8-7-6".into(),
                false,
            ),
            ("".into(), "S-1-5-21-9-9-9-512".into(), true),
        ],
        "PC-SALON",
        "PC-SALON",
        "Anne",
    );
    let admin = |n: &str| c.locaux.iter().find(|x| x.nom == n).unwrap().administrateur;
    assert!(admin("anne") && admin("Administrateur") && !admin("support"));
    assert!(c.locaux.iter().find(|x| x.nom == "anne").unwrap().courant);
    assert!(
        !c.locaux
            .iter()
            .find(|x| x.nom == "support")
            .unwrap()
            .courant
    );
    assert_eq!(c.externes.len(), 2);
    assert_eq!(c.externes[1].nom, "S-1-5-21-9-9-9-512");
    assert!(c.externes[1].groupe);
    // Session d'un domaine : aucun compte local n'est « courant ».
    let d = assembler(
        vec![("anne".into(), 1001, true)],
        vec![],
        "PC",
        "ENTREPRISE",
        "anne",
    );
    assert!(!d.locaux[0].courant);
}

#[test]
fn anciennete_du_dossier_personnel() {
    let d = tempfile::tempdir().unwrap();
    std::fs::create_dir(d.path().join("anne")).unwrap();
    std::fs::create_dir(d.path().join("recent")).unwrap();
    let env = Environnement::sous_racine(&d.path().join("anne"), Arc::new(RegistreMemoire::new()));
    // Dossier créé à l'instant, absent, ou nom qui sort du dossier : doute,
    // donc l'alerte reste.
    for nom in ["recent", "absent", "", "..", "../anne", r"a\b"] {
        assert!(!utilise_depuis_longtemps(&env, nom), "{nom}");
    }
    assert!(assez_ancien(Some(
        ANCIENNETE + std::time::Duration::from_secs(1)
    )));
    assert!(!assez_ancien(Some(ANCIENNETE)));
    assert!(!assez_ancien(None));
}
