//! Lecture du vrai registre Windows (`KEY_READ` uniquement).

use noyau::{ErreurRegistre, Registre, Ruche};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RegType};

pub struct RegistreWindows;

/// Ouvre une clé en lecture seule ; `Ok(None)` si elle n'existe pas.
fn ouvrir(ruche: Ruche, chemin: &str) -> Result<Option<RegKey>, ErreurRegistre> {
    let racine = RegKey::predef(match ruche {
        Ruche::Utilisateur => HKEY_CURRENT_USER,
        Ruche::Machine => HKEY_LOCAL_MACHINE,
    });
    match racine.open_subkey_with_flags(chemin, KEY_READ) {
        Ok(c) => Ok(Some(c)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Err(ErreurRegistre::Refuse(chemin.to_owned()))
        }
        Err(e) => Err(ErreurRegistre::Illisible(format!("{chemin} : {e}"))),
    }
}

impl Registre for RegistreWindows {
    fn sous_cles(&self, ruche: Ruche, chemin: &str) -> Result<Option<Vec<String>>, ErreurRegistre> {
        let Some(cle) = ouvrir(ruche, chemin)? else {
            return Ok(None);
        };
        // Une sous-clé dont le nom ne se lit pas est ignorée (rare, et rien
        // ne s'y rattache) plutôt que de faire échouer toute l'énumération.
        let mut noms: Vec<String> = cle.enum_keys().filter_map(Result::ok).collect();
        noms.sort();
        Ok(Some(noms))
    }

    fn noms_valeurs(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<String>>, ErreurRegistre> {
        let Some(cle) = ouvrir(ruche, chemin)? else {
            return Ok(None);
        };
        let mut noms: Vec<String> = cle
            .enum_values()
            .filter_map(Result::ok)
            .map(|(nom, _)| nom)
            .collect();
        noms.sort();
        Ok(Some(noms))
    }

    fn valeur_entier(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<u64>, ErreurRegistre> {
        let Some(cle) = ouvrir(ruche, chemin)? else {
            return Ok(None);
        };
        let Ok(brute) = cle.get_raw_value(nom) else {
            return Ok(None);
        };
        Ok(match brute.vtype {
            RegType::REG_DWORD => <[u8; 4]>::try_from(&brute.bytes[..])
                .ok()
                .map(|o| u64::from(u32::from_le_bytes(o))),
            RegType::REG_QWORD => <[u8; 8]>::try_from(&brute.bytes[..])
                .ok()
                .map(u64::from_le_bytes),
            _ => None,
        })
    }

    fn valeur_binaire(
        &self,
        ruche: Ruche,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<Vec<u8>>, ErreurRegistre> {
        let Some(cle) = ouvrir(ruche, chemin)? else {
            return Ok(None);
        };
        let Ok(brute) = cle.get_raw_value(nom) else {
            return Ok(None);
        };
        Ok(matches!(brute.vtype, RegType::REG_BINARY).then(|| brute.bytes.to_vec()))
    }

    fn valeurs_texte(
        &self,
        ruche: Ruche,
        chemin: &str,
    ) -> Result<Option<Vec<(String, String)>>, ErreurRegistre> {
        let Some(cle) = ouvrir(ruche, chemin)? else {
            return Ok(None);
        };
        let mut valeurs = Vec::new();
        for entree in cle.enum_values() {
            let Ok((nom, brute)) = entree else { continue };
            let multi = matches!(brute.vtype, RegType::REG_MULTI_SZ);
            if multi || matches!(brute.vtype, RegType::REG_SZ | RegType::REG_EXPAND_SZ) {
                // Chaîne UTF-16 terminée par un NUL éventuel.
                let unites: Vec<u16> = brute
                    .bytes
                    .chunks_exact(2)
                    .map(|p| u16::from_le_bytes([p[0], p[1]]))
                    .collect();
                let texte = String::from_utf16_lossy(&unites);
                let texte = texte.trim_end_matches('\0');
                // REG_MULTI_SZ : lignes séparées par NUL, rendues avec `\n`
                // (ex. stratégie `ExtensionSettings` de Firefox, en JSON).
                let texte = if multi {
                    texte.replace('\0', "\n")
                } else {
                    texte.to_owned()
                };
                valeurs.push((nom, texte));
            }
        }
        valeurs.sort();
        Ok(Some(valeurs))
    }
}
