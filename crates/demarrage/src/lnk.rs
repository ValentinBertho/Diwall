//! Lecture minimale des raccourcis Windows (`.lnk`, format « Shell Link »,
//! [MS-SHLLINK]) : cible, arguments, dossier de travail.
//!
//! Pourquoi un parseur maison : la seule alternative sans dépendance est
//! l'interface COM `IShellLink`, qui exige Windows et ne se teste pas sur
//! fixtures. Le format utile tient en quelques structures à longueurs
//! préfixées ; tout dépassement de borne donne `None`, jamais de panique
//! (vérifié par proptest).
//!
//! Limite connue : un raccourci qui ne désigne sa cible que par une liste
//! d'identifiants du Shell (`LinkTargetIDList` seule, ex. raccourci vers une
//! application du Store) n'a pas de cible lisible ici.

/// Ce qu'un raccourci lance.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Raccourci {
    /// Cible, éventuellement avec des `%VAR%` à développer, ou relative au
    /// dossier du raccourci (voir [`Raccourci::cible_relative`]).
    pub cible: Option<String>,
    /// `true` si la cible vient du champ « chemin relatif » seul.
    pub cible_relative: bool,
    pub arguments: Option<String>,
    pub dossier_travail: Option<String>,
}

const TAILLE_ENTETE: usize = 0x4C;
const CLSID_SHELL_LINK: [u8; 16] = [
    0x01, 0x14, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xC0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46,
];

mod drapeau {
    pub const LISTE_ID: u32 = 0x1;
    pub const LINK_INFO: u32 = 0x2;
    pub const NOM: u32 = 0x4;
    pub const CHEMIN_RELATIF: u32 = 0x8;
    pub const DOSSIER_TRAVAIL: u32 = 0x10;
    pub const ARGUMENTS: u32 = 0x20;
    pub const ICONE: u32 = 0x40;
    pub const UNICODE: u32 = 0x80;
    pub const CHAINE_A_DEVELOPPER: u32 = 0x200;
}

const SIGNATURE_BLOC_VARIABLES: u32 = 0xA000_0001;

fn u16_a(o: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        o.get(i..i.checked_add(2)?)?.try_into().ok()?,
    ))
}

fn u32_a(o: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        o.get(i..i.checked_add(4)?)?.try_into().ok()?,
    ))
}

/// Chaîne terminée par NUL. Les chaînes « ANSI » sont lues en Latin-1 : sans
/// connaître la page de code du poste, c'est la lecture la moins fausse.
fn ansi_a(o: &[u8], i: usize) -> Option<String> {
    let reste = o.get(i..)?;
    let fin = reste.iter().position(|&b| b == 0)?;
    Some(reste[..fin].iter().map(|&b| char::from(b)).collect())
}

fn utf16_a(o: &[u8], i: usize, max_unites: usize) -> Option<String> {
    let reste = o.get(i..)?;
    let unites: Vec<u16> = reste
        .chunks_exact(2)
        .take(max_unites)
        .map(|p| u16::from_le_bytes([p[0], p[1]]))
        .take_while(|&u| u != 0)
        .collect();
    Some(String::from_utf16_lossy(&unites))
}

fn non_vide(s: Option<String>) -> Option<String> {
    s.filter(|s| !s.trim().is_empty())
}

/// Lit un raccourci. `None` si ce n'est pas un raccourci valide.
pub fn lire(o: &[u8]) -> Option<Raccourci> {
    if u32_a(o, 0)? as usize != TAILLE_ENTETE || o.get(4..20)? != CLSID_SHELL_LINK {
        return None;
    }
    let drapeaux = u32_a(o, 0x14)?;
    let mut i = TAILLE_ENTETE;
    if drapeaux & drapeau::LISTE_ID != 0 {
        i = i.checked_add(2 + usize::from(u16_a(o, i)?))?;
    }

    // LinkInfo : chemin local de base (+ suffixe).
    let mut cible_link_info = None;
    if drapeaux & drapeau::LINK_INFO != 0 {
        let taille = u32_a(o, i)? as usize;
        let info = o.get(i..i.checked_add(taille)?)?;
        cible_link_info = lire_link_info(info);
        i = i.checked_add(taille)?;
    }

    // StringData, dans l'ordre du format.
    let unicode = drapeaux & drapeau::UNICODE != 0;
    let mut lire_chaine = |present: bool| -> Option<Option<String>> {
        if !present {
            return Some(None);
        }
        let n = usize::from(u16_a(o, i)?);
        let debut = i + 2;
        let octets = if unicode { n.checked_mul(2)? } else { n };
        let brut = o.get(debut..debut.checked_add(octets)?)?;
        i = debut + octets;
        Some(Some(if unicode {
            let unites: Vec<u16> = brut
                .chunks_exact(2)
                .map(|p| u16::from_le_bytes([p[0], p[1]]))
                .collect();
            String::from_utf16_lossy(&unites)
        } else {
            brut.iter().map(|&b| char::from(b)).collect()
        }))
    };
    let _nom = lire_chaine(drapeaux & drapeau::NOM != 0)?;
    let relatif = lire_chaine(drapeaux & drapeau::CHEMIN_RELATIF != 0)?;
    let dossier_travail = lire_chaine(drapeaux & drapeau::DOSSIER_TRAVAIL != 0)?;
    let arguments = lire_chaine(drapeaux & drapeau::ARGUMENTS != 0)?;
    let _icone = lire_chaine(drapeaux & drapeau::ICONE != 0)?;

    // ExtraData : bloc des variables d'environnement (cible avec `%VAR%`).
    let mut cible_variables = None;
    if drapeaux & drapeau::CHAINE_A_DEVELOPPER != 0 {
        let mut j = i;
        while let Some(taille) = u32_a(o, j) {
            let taille = taille as usize;
            if taille < 8 {
                break;
            }
            if u32_a(o, j + 4) == Some(SIGNATURE_BLOC_VARIABLES) && taille >= 0x314 {
                cible_variables = non_vide(utf16_a(o, j + 8 + 260, 260))
                    .or_else(|| non_vide(ansi_a(o.get(..j + 8 + 260)?, j + 8)));
                break;
            }
            j = j.checked_add(taille)?;
        }
    }

    let relatif = non_vide(relatif);
    let (cible, cible_relative) = match (cible_variables, cible_link_info, relatif) {
        (Some(c), _, _) | (None, Some(c), _) => (Some(c), false),
        (None, None, Some(r)) => (Some(r), true),
        (None, None, None) => (None, false),
    };
    Some(Raccourci {
        cible,
        cible_relative,
        arguments: non_vide(arguments),
        dossier_travail: non_vide(dossier_travail),
    })
}

fn lire_link_info(info: &[u8]) -> Option<String> {
    let taille_entete = u32_a(info, 4)? as usize;
    let drapeaux = u32_a(info, 8)?;
    if drapeaux & 0x1 == 0 {
        return None; // pas de chemin local (cible réseau seule)
    }
    if taille_entete >= 0x24 {
        let base = utf16_a(info, u32_a(info, 0x1C)? as usize, 32_768);
        let suffixe = u32_a(info, 0x20)
            .and_then(|o| utf16_a(info, o as usize, 32_768))
            .unwrap_or_default();
        if let Some(b) = non_vide(base) {
            return Some(b + &suffixe);
        }
    }
    let base = ansi_a(info, u32_a(info, 0x10)? as usize)?;
    let suffixe = u32_a(info, 0x18)
        .and_then(|o| ansi_a(info, o as usize))
        .unwrap_or_default();
    non_vide(Some(base + &suffixe))
}

/// Construction de raccourcis pour les tests (fixtures générées, pas de
/// binaire opaque dans le dépôt).
#[doc(hidden)]
pub mod pour_tests {
    use super::*;

    fn chaine(o: &mut Vec<u8>, s: &str) {
        let unites: Vec<u16> = s.encode_utf16().collect();
        o.extend_from_slice(&(unites.len() as u16).to_le_bytes());
        for u in unites {
            o.extend_from_slice(&u.to_le_bytes());
        }
    }

    /// Raccourci Unicode avec cible locale (LinkInfo), arguments et, en
    /// option, une cible à variables (`%APPDATA%\…`).
    pub fn raccourci(
        cible: &str,
        arguments: Option<&str>,
        cible_variables: Option<&str>,
    ) -> Vec<u8> {
        let mut drapeaux = drapeau::LINK_INFO | drapeau::UNICODE | drapeau::LISTE_ID;
        if arguments.is_some() {
            drapeaux |= drapeau::ARGUMENTS;
        }
        if cible_variables.is_some() {
            drapeaux |= drapeau::CHAINE_A_DEVELOPPER;
        }
        let mut o = Vec::new();
        o.extend_from_slice(&(TAILLE_ENTETE as u32).to_le_bytes());
        o.extend_from_slice(&CLSID_SHELL_LINK);
        o.extend_from_slice(&drapeaux.to_le_bytes());
        o.resize(TAILLE_ENTETE, 0);
        // Liste d'identifiants factice (ignorée).
        o.extend_from_slice(&4u16.to_le_bytes());
        o.extend_from_slice(&[2, 0, 0, 0]);
        // LinkInfo : en-tête 0x24, chemin ANSI vide + chemin Unicode.
        let base_unicode: Vec<u8> = cible
            .encode_utf16()
            .chain([0])
            .flat_map(|u| u.to_le_bytes())
            .collect();
        let entete = 0x24usize;
        let off_ansi = entete; // "\0"
        let off_suffixe = off_ansi + 1; // "\0"
        let off_unicode = off_suffixe + 1;
        let off_suffixe_u = off_unicode + base_unicode.len();
        let taille = off_suffixe_u + 2;
        let mut info = Vec::new();
        for v in [
            taille as u32,
            entete as u32,
            1,
            0,
            off_ansi as u32,
            0,
            off_suffixe as u32,
            off_unicode as u32,
            off_suffixe_u as u32,
        ] {
            info.extend_from_slice(&v.to_le_bytes());
        }
        info.extend_from_slice(&[0, 0]);
        info.extend_from_slice(&base_unicode);
        info.extend_from_slice(&[0, 0]);
        o.extend_from_slice(&info);
        if let Some(a) = arguments {
            chaine(&mut o, a);
        }
        if let Some(v) = cible_variables {
            let mut bloc = vec![0u8; 0x314];
            bloc[..4].copy_from_slice(&0x314u32.to_le_bytes());
            bloc[4..8].copy_from_slice(&SIGNATURE_BLOC_VARIABLES.to_le_bytes());
            for (k, b) in v.bytes().take(259).enumerate() {
                bloc[8 + k] = b;
            }
            for (k, u) in v.encode_utf16().take(259).enumerate() {
                bloc[8 + 260 + 2 * k..8 + 260 + 2 * k + 2].copy_from_slice(&u.to_le_bytes());
            }
            o.extend_from_slice(&bloc);
        }
        o.extend_from_slice(&0u32.to_le_bytes()); // bloc terminal
        o
    }
}

#[cfg(test)]
mod tests {
    use super::pour_tests::raccourci;
    use super::*;

    #[test]
    fn cible_et_arguments() {
        let r = lire(&raccourci("C:\\Outils\\agent.exe", Some("--fond"), None));
        assert_eq!(
            r,
            Some(Raccourci {
                cible: Some("C:\\Outils\\agent.exe".into()),
                cible_relative: false,
                arguments: Some("--fond".into()),
                dossier_travail: None,
            })
        );
    }

    #[test]
    fn la_cible_a_variables_l_emporte() {
        let r = lire(&raccourci(
            "C:\\Users\\x\\a.exe",
            None,
            Some("%APPDATA%\\a.exe"),
        ));
        assert_eq!(r.and_then(|r| r.cible), Some("%APPDATA%\\a.exe".into()));
    }

    #[test]
    fn fichiers_invalides() {
        assert_eq!(lire(b""), None);
        assert_eq!(lire(b"[InternetShortcut]\r\nURL=https://x"), None);
        let mut tronque = raccourci("C:\\a.exe", Some("x"), None);
        tronque.truncate(tronque.len() - 8);
        assert_eq!(lire(&tronque), None);
        let mut faux_clsid = raccourci("C:\\a.exe", None, None);
        faux_clsid[5] ^= 0xFF;
        assert_eq!(lire(&faux_clsid), None);
    }
}
