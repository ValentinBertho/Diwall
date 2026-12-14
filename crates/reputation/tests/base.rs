//! Tests de la base de réputation : enveloppe, sélection embarquée / locale,
//! robustesse. Toutes les signatures sont faites ici avec des clés de TEST
//! dérivées de graines fixes : ni la clé de développement ni une clé de
//! production ne sont utilisées pour signer.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use ed25519_compact::{KeyPair, Seed};
use proptest::prelude::*;
use reputation::{
    CLES_DE_CONFIANCE, ErreurBase, FamilleNavigateur, Niveau, Origine, VERSION_ENVELOPPE,
    charger_avec, codes, hex, identifiant_cle, message_signe, ouvrir,
};

/// Clé de TEST (graine fixe, publique, sans valeur).
fn cle_test(n: u8) -> KeyPair {
    KeyPair::from_seed(Seed::new([n; 32]))
}

fn publique(p: &KeyPair) -> [u8; 32] {
    *p.pk
}

fn charge(revision: u64) -> String {
    format!(
        r#"{{"versionFormat":1,"revision":{revision},"publieLe":"2026-12-11",
            "extensions":{{"chromium":{{"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa":{{"niveau":"malveillante","source":"TEST"}}}}}},
            "accesDistance":[{{"id":"outil-test","nom":"Outil TEST"}}]}}"#
    )
}

fn envelopper(p: &KeyPair, charge: &str) -> Vec<u8> {
    let sig = p.sk.sign(message_signe(charge), None);
    serde_json::to_vec(&serde_json::json!({
        "enveloppe": VERSION_ENVELOPPE,
        "cle": identifiant_cle(&p.pk),
        "signature": hex::encoder(sig.as_ref()),
        "charge": charge,
    }))
    .unwrap()
}

fn affiche(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

#[test]
fn enveloppe_valide() {
    let p = cle_test(1);
    let b = ouvrir(&envelopper(&p, &charge(5)), &[publique(&p)]).unwrap();
    assert_eq!(b.revision(), 5);
    let e = b
        .extension(
            FamilleNavigateur::Chromium,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        )
        .unwrap();
    assert_eq!(e.niveau, Niveau::Malveillante);
    assert_eq!(e.source, "TEST");
    // BOM toléré.
    let mut avec_bom = b"\xEF\xBB\xBF".to_vec();
    avec_bom.extend(envelopper(&p, &charge(5)));
    assert!(ouvrir(&avec_bom, &[publique(&p)]).is_ok());
}

#[test]
fn signature_et_cle_verifiees() {
    let p = cle_test(1);
    let autre = cle_test(2);
    let octets = envelopper(&p, &charge(5));
    // Clé non reconnue.
    assert!(matches!(
        ouvrir(&octets, &[publique(&autre)]),
        Err(ErreurBase::CleInconnue(_))
    ));
    // Charge modifiée après signature.
    let mut v: serde_json::Value = serde_json::from_slice(&octets).unwrap();
    v["charge"] = serde_json::Value::String(charge(6));
    assert_eq!(
        ouvrir(&serde_json::to_vec(&v).unwrap(), &[publique(&p)]),
        Err(ErreurBase::SignatureInvalide)
    );
    // Signature d'un autre message (sans le préfixe de domaine).
    let sig = p.sk.sign(charge(5).as_bytes(), None);
    v["charge"] = serde_json::Value::String(charge(5));
    v["signature"] = serde_json::Value::String(hex::encoder(sig.as_ref()));
    assert_eq!(
        ouvrir(&serde_json::to_vec(&v).unwrap(), &[publique(&p)]),
        Err(ErreurBase::SignatureInvalide)
    );
    // Rotation : la seconde clé de la liste convient aussi.
    assert!(ouvrir(&octets, &[publique(&autre), publique(&p)]).is_ok());
}

#[test]
fn enveloppes_refusees() {
    let p = cle_test(1);
    let cles = [publique(&p)];
    let mut v: serde_json::Value = serde_json::from_slice(&envelopper(&p, &charge(1))).unwrap();
    v["enveloppe"] = 2.into();
    assert_eq!(
        ouvrir(&serde_json::to_vec(&v).unwrap(), &cles),
        Err(ErreurBase::EnveloppeRecente(2))
    );
    for texte in [
        "",
        "{}",
        "[]",
        r#"{"enveloppe":1,"cle":"x","signature":"y"}"#,
    ] {
        assert!(matches!(
            ouvrir(texte.as_bytes(), &cles),
            Err(ErreurBase::Enveloppe(_))
        ));
    }
    // Charge signée mais d'un format plus récent.
    let recente = r#"{"versionFormat":9,"revision":1,"publieLe":"2026-12-11"}"#;
    assert_eq!(
        ouvrir(&envelopper(&p, recente), &cles),
        Err(ErreurBase::FormatRecent(9))
    );
    assert_eq!(
        ouvrir(&vec![b' '; 9 * 1024 * 1024], &cles),
        Err(ErreurBase::TropGrande)
    );
}

/// Dossier de données de test avec une éventuelle copie locale.
fn dossier(locale: Option<&[u8]>) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    if let Some(octets) = locale {
        std::fs::create_dir_all(d.path().join("reputation")).unwrap();
        std::fs::write(d.path().join("reputation").join("base.json"), octets).unwrap();
    }
    d
}

#[test]
fn selection_de_la_base() {
    let p = cle_test(1);
    let cles = [publique(&p)];
    let embarquee = envelopper(&p, &charge(10));

    // Pas de copie locale : embarquée, sans avertissement.
    let d = dossier(None);
    let c = charger_avec(&embarquee, &cles, Some(d.path()), &affiche);
    assert_eq!((c.origine, c.base.revision()), (Origine::Embarquee, 10));
    assert!(c.avertissements.is_empty());

    // Copie locale plus récente : retenue.
    let d = dossier(Some(&envelopper(&p, &charge(11))));
    let c = charger_avec(&embarquee, &cles, Some(d.path()), &affiche);
    assert_eq!((c.origine, c.base.revision()), (Origine::Locale, 11));
    assert!(c.avertissements.is_empty());

    // Copie locale plus ancienne ou égale : ignorée, sans avertissement.
    for r in [9, 10] {
        let d = dossier(Some(&envelopper(&p, &charge(r))));
        let c = charger_avec(&embarquee, &cles, Some(d.path()), &affiche);
        assert_eq!((c.origine, c.base.revision()), (Origine::Embarquee, 10));
        assert!(c.avertissements.is_empty());
    }

    // Copie locale corrompue, mal signée ou d'un format récent : embarquée
    // + avertissement, jamais d'erreur.
    let autre = cle_test(3);
    for locale in [
        b"pas du json".to_vec(),
        envelopper(&autre, &charge(99)),
        envelopper(
            &p,
            r#"{"versionFormat":2,"revision":99,"publieLe":"2026-12-11"}"#,
        ),
    ] {
        let d = dossier(Some(&locale));
        let c = charger_avec(&embarquee, &cles, Some(d.path()), &affiche);
        assert_eq!((c.origine, c.base.revision()), (Origine::Embarquee, 10));
        assert_eq!(c.avertissements.len(), 1);
        assert_eq!(c.avertissements[0].code, codes::LOCALE_INVALIDE);
        assert_eq!(c.avertissements[0].chemin.as_deref(), Some("base.json"));
    }

    // Copie locale illisible (un dossier à la place du fichier).
    let d = dossier(None);
    std::fs::create_dir_all(d.path().join("reputation").join("base.json")).unwrap();
    let c = charger_avec(&embarquee, &cles, Some(d.path()), &affiche);
    assert_eq!(c.origine, Origine::Embarquee);
    assert_eq!(c.avertissements.len(), 1);

    // Copie embarquée elle-même invalide : base vide, la copie locale valide
    // reste utilisable.
    let c = charger_avec(b"{}", &cles, None, &affiche);
    assert_eq!((c.origine, c.base.revision()), (Origine::Aucune, 0));
    assert_eq!(c.avertissements[0].code, codes::EMBARQUEE_INVALIDE);
    let d = dossier(Some(&envelopper(&p, &charge(2))));
    let c = charger_avec(b"{}", &cles, Some(d.path()), &affiche);
    assert_eq!((c.origine, c.base.revision()), (Origine::Locale, 2));
}

#[test]
fn copie_embarquee_conforme_a_sa_source() {
    // `donnees/base.json` doit être la signature exacte de
    // `donnees/charge.json` : sinon, quelqu'un a modifié la source sans
    // re-signer (voir donnees/README.md).
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("donnees");
    let base: serde_json::Value =
        serde_json::from_slice(&std::fs::read(racine.join("base.json")).unwrap()).unwrap();
    let source = std::fs::read_to_string(racine.join("charge.json")).unwrap();
    assert_eq!(base["charge"].as_str().unwrap(), source);
}

#[test]
fn copie_publiee_par_le_site_valide() {
    // `site/www/reputation/v1/base.json` est ce que télécharge la mise à
    // jour en ligne (VIG-61). Elle doit être valide pour les clés de
    // confiance de l'exe et jamais plus ancienne que la copie embarquée ;
    // tant qu'aucune révision n'a été publiée entre deux versions, elle lui
    // est identique (publier-base signer … --copie).
    let racine = Path::new(env!("CARGO_MANIFEST_DIR"));
    let publiee = std::fs::read(racine.join("../../site/www/reputation/v1/base.json")).unwrap();
    let embarquee = std::fs::read(racine.join("donnees/base.json")).unwrap();
    let p = ouvrir(&publiee, CLES_DE_CONFIANCE).unwrap();
    let e = ouvrir(&embarquee, CLES_DE_CONFIANCE).unwrap();
    assert!(p.revision() >= e.revision());
    if p.revision() == e.revision() {
        assert_eq!(publiee, embarquee);
    }
}

proptest! {
    #[test]
    fn octets_arbitraires_sans_panique(octets in proptest::collection::vec(any::<u8>(), 0..2048)) {
        let _ = ouvrir(&octets, &[publique(&cle_test(1))]);
    }

    #[test]
    fn charge_arbitraire_signee_sans_panique(texte in ".{0,512}") {
        let p = cle_test(1);
        let _ = ouvrir(&envelopper(&p, &texte), &[publique(&p)]);
    }

    #[test]
    fn json_plausible_sans_panique(
        revision in any::<i64>(),
        date in "[0-9-]{0,12}",
        id in "[a-z{}@.-]{0,40}",
        niveau in "[a-z]{0,14}",
    ) {
        let texte = format!(
            r#"{{"versionFormat":1,"revision":{revision},"publieLe":"{date}","extensions":{{"chromium":{{"{id}":{{"niveau":"{niveau}","source":"s"}}}},"firefox":{{"{id}":{{"niveau":"{niveau}","source":"s"}}}}}}}}"#
        );
        let p = cle_test(1);
        let _ = ouvrir(&envelopper(&p, &texte), &[publique(&p)]);
    }
}
