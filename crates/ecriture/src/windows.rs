//! Écriture du vrai registre Windows (API sûre de `winreg`).
//!
//! Les clés sont ouvertes avec les seuls droits nécessaires
//! (`KEY_QUERY_VALUE | KEY_SET_VALUE`), en vue 64 bits (l'exe est 64 bits :
//! les chemins `StartupApproved\Run32` désignent explicitement la vue 32
//! bits côté Explorer).

use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_QUERY_VALUE, KEY_SET_VALUE, RegType,
};
use winreg::{RegKey, RegValue};

use crate::ErreurEcriture;
use crate::operation::{Portee, ValeurRegistre};
use crate::registre::RegistreEcriture;

pub struct RegistreEcritureWindows;

fn racine(p: Portee) -> RegKey {
    RegKey::predef(match p {
        Portee::Utilisateur => HKEY_CURRENT_USER,
        Portee::Machine => HKEY_LOCAL_MACHINE,
    })
}

fn err(e: std::io::Error) -> ErreurEcriture {
    // Pas de chemin dans le message : il peut contenir un nom de programme.
    ErreurEcriture::Registre(e.kind().to_string())
}

fn utf16(t: &str) -> Vec<u8> {
    t.encode_utf16()
        .chain(std::iter::once(0))
        .flat_map(u16::to_le_bytes)
        .collect()
}

impl RegistreEcriture for RegistreEcritureWindows {
    fn lire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<ValeurRegistre>, ErreurEcriture> {
        let cle = match racine(portee).open_subkey_with_flags(chemin, KEY_QUERY_VALUE) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(err(e)),
        };
        let brute = match cle.get_raw_value(nom) {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(err(e)),
        };
        match brute.vtype {
            RegType::REG_BINARY => Ok(Some(ValeurRegistre::Binaire(brute.bytes.to_vec()))),
            RegType::REG_SZ => {
                let unites: Vec<u16> = brute
                    .bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect();
                let texte = String::from_utf16_lossy(&unites);
                Ok(Some(ValeurRegistre::Texte(
                    texte.trim_end_matches('\0').to_owned(),
                )))
            }
            _ => Err(ErreurEcriture::TypeInattendu),
        }
    }

    fn valeurs_texte(
        &self,
        portee: Portee,
        chemin: &str,
    ) -> Result<Vec<(String, String)>, ErreurEcriture> {
        let cle = match racine(portee).open_subkey_with_flags(chemin, KEY_QUERY_VALUE) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(err(e)),
        };
        Ok(cle
            .enum_values()
            .filter_map(Result::ok)
            .filter(|(_, v)| v.vtype == RegType::REG_SZ)
            .map(|(n, v)| {
                let unites: Vec<u16> = v
                    .bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect();
                (
                    n,
                    String::from_utf16_lossy(&unites)
                        .trim_end_matches('\0')
                        .to_owned(),
                )
            })
            .collect())
    }

    fn ecrire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
        valeur: &ValeurRegistre,
    ) -> Result<(), ErreurEcriture> {
        let (cle, _) = racine(portee)
            .create_subkey_with_flags(chemin, KEY_QUERY_VALUE | KEY_SET_VALUE)
            .map_err(err)?;
        let brute = match valeur {
            ValeurRegistre::Binaire(o) => RegValue {
                bytes: o.as_slice().into(),
                vtype: RegType::REG_BINARY,
            },
            ValeurRegistre::Texte(t) => RegValue {
                bytes: utf16(t).into(),
                vtype: RegType::REG_SZ,
            },
        };
        cle.set_raw_value(nom, &brute).map_err(err)
    }

    fn supprimer(&self, portee: Portee, chemin: &str, nom: &str) -> Result<(), ErreurEcriture> {
        let cle = match racine(portee).open_subkey_with_flags(chemin, KEY_SET_VALUE) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(err(e)),
        };
        match cle.delete_value(nom) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(err(e)),
        }
    }

    fn retirer_cle_vide(&self, portee: Portee, chemin: &str) -> Result<(), ErreurEcriture> {
        let absente = |e: &std::io::Error| e.kind() == std::io::ErrorKind::NotFound;
        let infos = match racine(portee)
            .open_subkey_with_flags(chemin, KEY_QUERY_VALUE)
            .and_then(|c| c.query_info())
        {
            Ok(i) => i,
            Err(e) if absente(&e) => return Ok(()),
            Err(e) => return Err(err(e)),
        };
        if infos.values > 0 || infos.sub_keys > 0 {
            return Ok(());
        }
        match racine(portee).delete_subkey(chemin) {
            Err(e) if !absente(&e) => Err(err(e)),
            _ => Ok(()),
        }
    }
}
