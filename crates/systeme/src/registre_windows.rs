//! Lecture du vrai registre Windows (`KEY_READ` uniquement).

use noyau::{ErreurRegistre, Registre, Ruche};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RegType};

pub struct RegistreWindows;

impl Registre for RegistreWindows {
    fn valeurs_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<(String, String)>>, ErreurRegistre> {
        let racine = RegKey::predef(match ruche {
            Ruche::Utilisateur => HKEY_CURRENT_USER,
            Ruche::Machine => HKEY_LOCAL_MACHINE,
        });
        let cle = match racine.open_subkey_with_flags(chemin, KEY_READ) {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(ErreurRegistre::Illisible(format!("{chemin} : {e}"))),
        };
        let mut valeurs = Vec::new();
        for entree in cle.enum_values() {
            let Ok((nom, brute)) = entree else { continue };
            if matches!(brute.vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) {
                // Chaîne UTF-16 terminée par un NUL éventuel.
                let unites: Vec<u16> = brute
                    .bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect();
                let texte = String::from_utf16_lossy(&unites);
                valeurs.push((nom, texte.trim_end_matches('\0').to_owned()));
            }
        }
        valeurs.sort();
        Ok(Some(valeurs))
    }
}
