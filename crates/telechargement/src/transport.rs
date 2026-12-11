//! Transports : comment obtenir un flux d'octets vers le serveur.
//!
//! - [`TransportTls`] : le seul utilisé par l'application. TCP puis TLS
//!   (`rustls`, fournisseur `ring`, TLS 1.2 et 1.3), certificat vérifié par
//!   le magasin du système (`rustls-platform-verifier`) ; refuse `http://`.
//! - [`TransportClair`] : TCP sans chiffrement, **pour les tests**, limité à
//!   la boucle locale (127.0.0.1, ::1) ; refuse `https://` et tout autre
//!   hôte.
//!
//! Les deux posent un délai de lecture court sur la socket ([`Reglages::pas`])
//! pour que l'échange, lu par [`echanger`], vérifie régulièrement l'annulation
//! et l'échéance globale.

use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Instant;

use noyau::Annulation;

use crate::url::{Schema, Url};
use crate::{Erreur, Reglages, http};

/// Flux bidirectionnel vers le serveur.
pub trait Flux: Read + Write {}
impl<T: Read + Write> Flux for T {}

/// Point d'injection (CLAUDE.md §5) : l'application utilise
/// [`TransportTls`], les tests [`TransportClair`] sur un serveur local.
pub trait Transport: Send + Sync {
    fn connecter(
        &self,
        url: &Url,
        echeance: Instant,
        reglages: &Reglages,
    ) -> Result<Box<dyn Flux>, Erreur>;
}

fn restant(echeance: Instant) -> Result<std::time::Duration, Erreur> {
    let reste = echeance.saturating_duration_since(Instant::now());
    if reste.is_zero() {
        Err(Erreur::Delai)
    } else {
        Ok(reste)
    }
}

/// Connexion TCP bornée par l'échéance, sur la première adresse qui répond.
/// La résolution DNS elle-même n'est pas interruptible (API du système) ;
/// l'échéance est revérifiée juste après.
fn tcp(
    adresses: &[SocketAddr],
    echeance: Instant,
    reglages: &Reglages,
) -> Result<TcpStream, Erreur> {
    let mut derniere = Erreur::Reseau("aucune adresse".into());
    for adresse in adresses {
        let reste = restant(echeance)?;
        match TcpStream::connect_timeout(adresse, reste) {
            Ok(flux) => {
                let regler = |r: std::io::Result<()>| r.map_err(|e| Erreur::Reseau(e.to_string()));
                regler(flux.set_read_timeout(Some(reglages.pas.min(reste))))?;
                regler(flux.set_write_timeout(Some(reste)))?;
                regler(flux.set_nodelay(true))?;
                return Ok(flux);
            }
            Err(e) if e.kind() == ErrorKind::TimedOut => derniere = Erreur::Delai,
            Err(e) => derniere = Erreur::Reseau(e.to_string()),
        }
    }
    Err(derniere)
}

fn resoudre(url: &Url) -> Result<Vec<SocketAddr>, Erreur> {
    (url.hote.as_str(), url.port)
        .to_socket_addrs()
        .map(Iterator::collect)
        .map_err(|e| Erreur::Reseau(e.to_string()))
}

/// Transport de l'application : HTTPS avec vérification du certificat par
/// le système.
#[derive(Debug, Default, Clone, Copy)]
pub struct TransportTls;

impl Transport for TransportTls {
    fn connecter(
        &self,
        url: &Url,
        echeance: Instant,
        reglages: &Reglages,
    ) -> Result<Box<dyn Flux>, Erreur> {
        use rustls_platform_verifier::BuilderVerifierExt;

        if url.schema != Schema::Https {
            return Err(Erreur::Url("HTTPS obligatoire"));
        }
        let tls = |e: rustls::Error| Erreur::Tls(e.to_string());
        // `ring` est marqué obsolète par rustls faute d'échange de clés
        // post-quantique. Choix assumé (ADR 0003) : le fichier est public et
        // son intégrité tient à sa signature Ed25519, pas à TLS ; aws-lc-rs
        // ajouterait plusieurs centaines de Ko et CMake/NASM à la compilation.
        #[allow(deprecated)]
        let fournisseur = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ClientConfig::builder_with_provider(fournisseur)
            .with_safe_default_protocol_versions()
            .map_err(tls)?
            .with_platform_verifier()
            .map_err(tls)?
            .with_no_client_auth();
        let nom = rustls::pki_types::ServerName::try_from(url.hote.clone())
            .map_err(|_| Erreur::Url("hôte invalide"))?;
        let connexion = rustls::ClientConnection::new(Arc::new(config), nom).map_err(tls)?;

        let adresses = resoudre(url)?;
        restant(echeance)?;
        let flux = tcp(&adresses, echeance, reglages)?;
        Ok(Box::new(rustls::StreamOwned::new(connexion, flux)))
    }
}

/// Transport en clair, réservé aux tests sur la boucle locale.
#[derive(Debug, Default, Clone, Copy)]
pub struct TransportClair;

impl Transport for TransportClair {
    fn connecter(
        &self,
        url: &Url,
        echeance: Instant,
        reglages: &Reglages,
    ) -> Result<Box<dyn Flux>, Erreur> {
        if url.schema != Schema::Http {
            return Err(Erreur::Url("transport en clair : http:// seulement"));
        }
        let adresses: Vec<SocketAddr> = resoudre(url)?
            .into_iter()
            .filter(|a| a.ip().is_loopback())
            .collect();
        if adresses.is_empty() {
            return Err(Erreur::Url("transport en clair : boucle locale seulement"));
        }
        Ok(Box::new(tcp(&adresses, echeance, reglages)?))
    }
}

/// Envoie la requête et lit la réponse, dans le délai global, en vérifiant
/// l'annulation entre deux lectures.
pub fn echanger(
    transport: &dyn Transport,
    url: &Url,
    reglages: &Reglages,
    annulation: &Annulation,
) -> Result<Vec<u8>, Erreur> {
    let echeance = Instant::now() + reglages.delai;
    if annulation.est_annulee() {
        return Err(Erreur::Annulee);
    }
    let mut flux = transport.connecter(url, echeance, reglages)?;
    if annulation.est_annulee() {
        return Err(Erreur::Annulee);
    }
    // L'échange TLS a lieu à la première écriture : il lit sur la socket, dont
    // le délai de lecture est court ; on réessaie donc tant que l'échéance
    // n'est pas atteinte (rustls garde son état entre deux essais).
    let requete = http::requete(url);
    let mut envoye = 0;
    let mut vide = false;
    while !vide {
        if annulation.est_annulee() {
            return Err(Erreur::Annulee);
        }
        restant(echeance)?;
        let essai = match requete.get(envoye..) {
            Some(reste) if !reste.is_empty() => match flux.write(reste) {
                Ok(0) => return Err(Erreur::Reseau("connexion fermée".into())),
                Ok(n) => {
                    envoye += n;
                    Ok(())
                }
                Err(e) => Err(e),
            },
            _ => flux.flush().map(|()| vide = true),
        };
        match essai {
            Ok(()) => {}
            Err(e) if est_attente(&e) => {}
            Err(e) => return Err(erreur_io(&e, echeance)),
        }
    }

    let mut lire = |tampon: &mut [u8]| -> Result<usize, Erreur> {
        loop {
            if annulation.est_annulee() {
                return Err(Erreur::Annulee);
            }
            restant(echeance)?;
            match flux.read(tampon) {
                Ok(n) => return Ok(n),
                Err(e) if est_attente(&e) => {}
                // Fermeture sans `close_notify` : traitée comme une fin de
                // flux ; un corps tronqué échouera à la vérification de
                // longueur ou de signature.
                Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(0),
                Err(e) => return Err(erreur_io(&e, echeance)),
            }
        }
    };
    http::lire_reponse(&mut lire, reglages.taille_max)
}

/// Délai de lecture de la socket écoulé (ou appel interrompu) : on revérifie
/// l'annulation et l'échéance, puis on réessaie.
fn est_attente(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
    )
}

fn erreur_io(e: &std::io::Error, echeance: Instant) -> Erreur {
    if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) || restant(echeance).is_err()
    {
        return Erreur::Delai;
    }
    // Les erreurs de certificat remontent de rustls enveloppées dans une
    // erreur d'E/S.
    match e.get_ref().and_then(|i| i.downcast_ref::<rustls::Error>()) {
        Some(tls) => Erreur::Tls(tls.to_string()),
        None => Erreur::Reseau(e.to_string()),
    }
}
