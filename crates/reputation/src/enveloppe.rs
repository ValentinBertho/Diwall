//! Enveloppe signée de la base.
//!
//! Format (un seul fichier, pour qu'une mise à jour soit atomique) :
//!
//! ```json
//! {
//!   "enveloppe": 1,
//!   "cle": "<identifiant de la clé : 8 premiers octets de la clé publique, hexadécimal>",
//!   "signature": "<signature Ed25519, 64 octets en hexadécimal>",
//!   "charge": "<le JSON de la base, sous forme de chaîne>"
//! }
//! ```
//!
//! La signature porte sur `MESSAGE_PREFIXE` suivi des octets UTF-8 exacts
//! de `charge` : le préfixe interdit de réutiliser une signature faite pour
//! un autre usage avec la même clé. La charge est une chaîne (et non un
//! objet) pour signer des octets exacts sans canonicalisation JSON ; elle
//! reste lisible et comparable d'une révision à l'autre, sans base64.
//!
//! L'identifiant de clé permet la rotation : l'exe embarque une liste de
//! clés de confiance ([`CLES_DE_CONFIANCE`]).

use ed25519_compact::{PublicKey, Signature};
use serde::Deserialize;

use crate::hex;
use crate::modele::Base;

/// Version de l'enveloppe comprise par ce code.
pub const VERSION_ENVELOPPE: u32 = 1;

/// Préfixe de domaine du message signé.
pub const MESSAGE_PREFIXE: &[u8] = b"diwall-reputation-v1\n";

/// Taille maximale acceptée pour un fichier de base (protection contre un
/// fichier aberrant ; la base réelle fait quelques dizaines de Ko).
pub const TAILLE_MAX: usize = 8 * 1024 * 1024;

/// Clés publiques de confiance (32 octets chacune).
///
/// **Clé de développement** : la clé ci-dessous a servi à signer la copie
/// embarquée pendant le développement ; sa clé privée n'a jamais été
/// enregistrée dans le dépôt et a été détruite. Avant la première
/// publication, le mainteneur génère la clé de production avec
/// `publier-base generer-cle`, remplace cette liste par sa clé publique et
/// re-signe `donnees/base.json` (voir `docs/questions-ouvertes.md`).
pub const CLES_DE_CONFIANCE: &[[u8; 32]] = &[CLE_DEVELOPPEMENT];

/// Clé publique de développement (voir [`CLES_DE_CONFIANCE`]).
const CLE_DEVELOPPEMENT: [u8; 32] = [
    0x5c, 0xf4, 0x09, 0x82, 0x5e, 0x9f, 0x8c, 0xbc, 0x5a, 0xd4, 0x74, 0x26, 0xcf, 0x8e, 0xf4, 0x62,
    0xdd, 0xda, 0x45, 0x50, 0xb7, 0xb3, 0x43, 0x90, 0xd8, 0x69, 0x24, 0x6c, 0x43, 0x2a, 0xe8, 0x1e,
];

/// Pourquoi une base est refusée. Le détail est technique (journal,
/// avertissement) ; il ne contient jamais de donnée personnelle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErreurBase {
    TropGrande,
    /// Enveloppe illisible ou incomplète.
    Enveloppe(String),
    /// Version d'enveloppe plus récente que ce code.
    EnveloppeRecente(u32),
    /// Aucune clé de confiance ne porte cet identifiant.
    CleInconnue(String),
    SignatureInvalide,
    /// Format de base plus récent que ce code.
    FormatRecent(u32),
    /// Charge signée mais incohérente (date, identifiant d'extension…).
    Contenu(String),
}

impl std::fmt::Display for ErreurBase {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ErreurBase::TropGrande => write!(f, "fichier trop grand"),
            ErreurBase::Enveloppe(d) => write!(f, "enveloppe illisible : {d}"),
            ErreurBase::EnveloppeRecente(v) => write!(f, "enveloppe {v} non prise en charge"),
            ErreurBase::CleInconnue(c) => write!(f, "clé {c} inconnue"),
            ErreurBase::SignatureInvalide => write!(f, "signature invalide"),
            ErreurBase::FormatRecent(v) => write!(f, "format {v} non pris en charge"),
            ErreurBase::Contenu(d) => write!(f, "contenu incohérent : {d}"),
        }
    }
}

impl std::error::Error for ErreurBase {}

#[derive(Deserialize)]
struct Enveloppe {
    enveloppe: u32,
    cle: String,
    signature: String,
    charge: String,
}

/// Identifiant d'une clé publique : ses 8 premiers octets en hexadécimal.
pub fn identifiant_cle(cle: &[u8; 32]) -> String {
    hex::encoder(cle.get(..8).unwrap_or_default())
}

/// Message effectivement signé pour une charge.
pub fn message_signe(charge: &str) -> Vec<u8> {
    let mut m = Vec::with_capacity(MESSAGE_PREFIXE.len() + charge.len());
    m.extend_from_slice(MESSAGE_PREFIXE);
    m.extend_from_slice(charge.as_bytes());
    m
}

/// Ouvre une enveloppe : vérifie la signature avec l'une des `cles`, puis
/// lit et valide la base. Ne panique sur aucune entrée.
pub fn ouvrir(octets: &[u8], cles: &[[u8; 32]]) -> Result<Base, ErreurBase> {
    if octets.len() > TAILLE_MAX {
        return Err(ErreurBase::TropGrande);
    }
    let octets = octets.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(octets);
    let env: Enveloppe =
        serde_json::from_slice(octets).map_err(|e| ErreurBase::Enveloppe(e.to_string()))?;
    if env.enveloppe != VERSION_ENVELOPPE {
        return Err(ErreurBase::EnveloppeRecente(env.enveloppe));
    }
    let id = env.cle.to_ascii_lowercase();
    let cle = cles
        .iter()
        .find(|c| identifiant_cle(c) == id)
        .ok_or_else(|| ErreurBase::CleInconnue(id.clone()))?;
    let signature = hex::decoder::<64>(&env.signature)
        .ok_or_else(|| ErreurBase::Enveloppe("signature mal formée".into()))?;
    PublicKey::new(*cle)
        .verify(message_signe(&env.charge), &Signature::new(signature))
        .map_err(|_| ErreurBase::SignatureInvalide)?;
    Base::depuis_json(&env.charge)
}
