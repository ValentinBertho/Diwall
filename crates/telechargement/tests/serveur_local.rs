//! Mise à jour de bout en bout contre un serveur HTTP local (127.0.0.1),
//! par le transport en clair réservé aux tests. Aucun accès à Internet,
//! aucune écriture hors d'un dossier temporaire, aucune vraie clé.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use ed25519_compact::{KeyPair, Seed};
use noyau::Annulation;
use reputation::{VERSION_ENVELOPPE, hex, identifiant_cle, message_signe};
use telechargement::{Erreur, Issue, Reglages, TransportClair, TransportTls, mettre_a_jour_avec};

fn cle(n: u8) -> KeyPair {
    KeyPair::from_seed(Seed::new([n; 32]))
}

fn publique(p: &KeyPair) -> [u8; 32] {
    *p.pk
}

fn base(p: &KeyPair, revision: u64) -> Vec<u8> {
    let charge = format!(
        r#"{{"versionFormat":1,"revision":{revision},"publieLe":"2026-12-{revision:02}"}}"#
    );
    let signature = p.sk.sign(message_signe(&charge), None);
    serde_json_like(&publique(p), &signature[..], &charge)
}

/// Enveloppe écrite à la main (pas de serde_json dans les dépendances de
/// test) : la charge ne contient ni `"` échappé ni `\`.
fn serde_json_like(pk: &[u8; 32], signature: &[u8], charge: &str) -> Vec<u8> {
    format!(
        r#"{{"enveloppe":{VERSION_ENVELOPPE},"cle":"{}","signature":"{}","charge":"{}"}}"#,
        identifiant_cle(pk),
        hex::encoder(signature),
        charge.replace('"', "\\\"")
    )
    .into_bytes()
}

struct Serveur {
    url: String,
    requete: mpsc::Receiver<Vec<u8>>,
}

/// Sert une seule connexion : lit la requête, attend `pause`, renvoie
/// `reponse` puis ferme.
fn serveur(reponse: Vec<u8>, pause: Duration) -> Serveur {
    let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!(
        "http://127.0.0.1:{}/reputation/v1/base.json",
        ecoute.local_addr().unwrap().port()
    );
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let Ok((mut flux, _)) = ecoute.accept() else {
            return;
        };
        let mut requete = Vec::new();
        let mut tampon = [0u8; 1024];
        while !requete.ends_with(b"\r\n\r\n") {
            match flux.read(&mut tampon) {
                Ok(0) | Err(_) => break,
                Ok(n) => requete.extend_from_slice(&tampon[..n]),
            }
        }
        let _ = tx.send(requete);
        thread::sleep(pause);
        let _ = flux.write_all(&reponse);
    });
    Serveur { url, requete: rx }
}

fn ok(corps: &[u8]) -> Vec<u8> {
    let mut r = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        corps.len()
    )
    .into_bytes();
    r.extend_from_slice(corps);
    r
}

fn reglages() -> Reglages {
    Reglages {
        delai: Duration::from_secs(5),
        pas: Duration::from_millis(20),
        ..Reglages::default()
    }
}

fn executer(
    url: &str,
    dossier: &Path,
    embarquee: &[u8],
    cles: &[[u8; 32]],
    r: &Reglages,
) -> Result<Issue, Erreur> {
    mettre_a_jour_avec(
        &TransportClair,
        url,
        r,
        &Annulation::new(),
        dossier,
        embarquee,
        cles,
    )
}

fn fichier_local(dossier: &Path) -> Option<Vec<u8>> {
    std::fs::read(dossier.join("reputation").join("base.json")).ok()
}

#[test]
fn base_plus_recente_ecrite_puis_deja_a_jour() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    let publiee = base(&p, 3);

    let s = serveur(ok(&publiee), Duration::ZERO);
    let issue = executer(&s.url, tmp.path(), &base(&p, 1), &cles, &reglages()).unwrap();
    assert_eq!(
        issue,
        Issue::MiseAJour {
            ancienne: 1,
            nouvelle: 3,
            publie_le: "2026-12-03".into()
        }
    );
    // Écrite octet pour octet, là où `reputation::charger` la cherchera.
    assert_eq!(fichier_local(tmp.path()).unwrap(), publiee);

    // Requête exacte : rien qui identifie le poste.
    let requete = String::from_utf8(s.requete.recv().unwrap()).unwrap();
    let port = s.url.split(':').nth(2).unwrap().split('/').next().unwrap();
    assert_eq!(
        requete,
        format!(
            "GET /reputation/v1/base.json HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUser-Agent: Diwall\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        )
    );

    // Deuxième passage : même révision publiée → rien n'est réécrit.
    let s = serveur(ok(&publiee), Duration::ZERO);
    let issue = executer(&s.url, tmp.path(), &base(&p, 1), &cles, &reglages()).unwrap();
    assert_eq!(issue, Issue::DejaAJour { revision: 3 });
}

#[test]
fn revision_ancienne_ignoree() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    // Copie embarquée en révision 5, base publiée en 4 (rejeu d'une base
    // plus ancienne) : rien n'est écrit.
    let s = serveur(ok(&base(&p, 4)), Duration::ZERO);
    let issue = executer(&s.url, tmp.path(), &base(&p, 5), &cles, &reglages()).unwrap();
    assert_eq!(issue, Issue::DejaAJour { revision: 5 });
    assert!(fichier_local(tmp.path()).is_none());
}

#[test]
fn signature_invalide_jamais_ecrite() {
    let p = cle(1);
    let autre = cle(2);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    // Signée par une clé hors de la liste de confiance.
    let s = serveur(ok(&base(&autre, 9)), Duration::ZERO);
    let r = executer(&s.url, tmp.path(), &base(&p, 1), &cles, &reglages());
    assert!(matches!(r, Err(Erreur::Base(_))), "{r:?}");
    assert!(fichier_local(tmp.path()).is_none());

    // Charge modifiée après signature.
    let mut alteree = base(&p, 9);
    let i = alteree.windows(4).position(|w| w == b"\"rev").unwrap();
    alteree[i + 1] = b'R';
    let s = serveur(ok(&alteree), Duration::ZERO);
    let r = executer(&s.url, tmp.path(), &base(&p, 1), &cles, &reglages());
    assert!(matches!(r, Err(Erreur::Base(_))), "{r:?}");
    assert!(fichier_local(tmp.path()).is_none());
}

#[test]
fn copie_locale_valide_conservee_si_echec() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    let locale = base(&p, 2);
    std::fs::create_dir_all(tmp.path().join("reputation")).unwrap();
    std::fs::write(tmp.path().join("reputation").join("base.json"), &locale).unwrap();

    let s = serveur(
        b"HTTP/1.1 500 Erreur\r\nContent-Length: 0\r\n\r\n".to_vec(),
        Duration::ZERO,
    );
    let r = executer(&s.url, tmp.path(), &base(&p, 1), &cles, &reglages());
    assert!(matches!(r, Err(Erreur::Http(500))), "{r:?}");
    assert_eq!(fichier_local(tmp.path()).unwrap(), locale);
}

#[test]
fn corps_trop_gros() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    let s = serveur(ok(&vec![b' '; 4096]), Duration::ZERO);
    let r = executer(
        &s.url,
        tmp.path(),
        &base(&p, 1),
        &cles,
        &Reglages {
            taille_max: 1024,
            ..reglages()
        },
    );
    assert!(matches!(r, Err(Erreur::TropGrand)), "{r:?}");
}

#[test]
fn delai_depasse() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    let s = serveur(ok(&base(&p, 3)), Duration::from_secs(3));
    let debut = std::time::Instant::now();
    let r = executer(
        &s.url,
        tmp.path(),
        &base(&p, 1),
        &cles,
        &Reglages {
            delai: Duration::from_millis(300),
            ..reglages()
        },
    );
    assert!(matches!(r, Err(Erreur::Delai)), "{r:?}");
    assert!(debut.elapsed() < Duration::from_secs(2));
    assert!(fichier_local(tmp.path()).is_none());
}

#[test]
fn annulation_pendant_l_attente() {
    let p = cle(1);
    let cles = [publique(&p)];
    let tmp = tempfile::tempdir().unwrap();
    let s = serveur(ok(&base(&p, 3)), Duration::from_secs(3));
    let annulation = Annulation::new();
    let a = annulation.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        a.annuler();
    });
    let debut = std::time::Instant::now();
    let r = mettre_a_jour_avec(
        &TransportClair,
        &s.url,
        &reglages(),
        &annulation,
        tmp.path(),
        &base(&p, 1),
        &cles,
    );
    assert!(matches!(r, Err(Erreur::Annulee)), "{r:?}");
    assert!(debut.elapsed() < Duration::from_secs(2));
}

#[test]
fn serveur_absent() {
    let p = cle(1);
    // Port libéré juste après sa réservation : connexion refusée.
    let port = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let tmp = tempfile::tempdir().unwrap();
    let r = executer(
        &format!("http://127.0.0.1:{port}/b.json"),
        tmp.path(),
        &base(&p, 1),
        &[publique(&p)],
        &reglages(),
    );
    assert!(matches!(r, Err(Erreur::Reseau(_) | Erreur::Delai)), "{r:?}");
}

#[test]
fn transports_cloisonnes() {
    let tmp = tempfile::tempdir().unwrap();
    let p = cle(1);
    let cles = [publique(&p)];
    // Le transport en clair refuse HTTPS et tout hôte hors boucle locale…
    for url in ["https://127.0.0.1/b.json", "http://192.0.2.1/b.json"] {
        let r = executer(url, tmp.path(), &base(&p, 1), &cles, &reglages());
        assert!(matches!(r, Err(Erreur::Url(_))), "{url} : {r:?}");
    }
    // … et le transport TLS refuse le clair (aucune connexion tentée).
    let r = mettre_a_jour_avec(
        &TransportTls,
        "http://127.0.0.1/b.json",
        &reglages(),
        &Annulation::new(),
        tmp.path(),
        &base(&p, 1),
        &cles,
    );
    assert!(matches!(r, Err(Erreur::Url(_))), "{r:?}");
}

#[test]
fn adresse_de_publication_https() {
    assert!(telechargement::URL_BASE.starts_with("https://"));
    assert!(telechargement::URL_BASE.ends_with("/reputation/v1/base.json"));
}

/// Vrai téléchargement depuis l'adresse de publication, avec les vraies clés
/// et la vraie copie embarquée, dans un dossier temporaire. Jamais en CI :
/// `DIWALL_TEST_RESEAU=1 cargo test -p telechargement -- --ignored`.
#[test]
#[ignore = "réseau réel"]
fn telechargement_reel() {
    if std::env::var_os("DIWALL_TEST_RESEAU").is_none() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let debut = std::time::Instant::now();
    let r = telechargement::mettre_a_jour(
        &TransportTls,
        telechargement::URL_BASE,
        &Reglages::default(),
        &Annulation::new(),
        tmp.path(),
    );
    println!("{:?} en {:?}", r, debut.elapsed());
    assert!(r.is_ok());
}
