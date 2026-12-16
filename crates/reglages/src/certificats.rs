//! Certificats racine : liste des certificats d'origine de Windows et
//! lecture du nom d'un certificat depuis la valeur `Blob` du registre.
//! Analyse minimale et défensive : aucune panique sur entrée arbitraire.

/// Empreintes SHA-1 des certificats racine que Windows place lui-même dans
/// le magasin `ROOT` de la machine (les autorités publiques téléchargées à
/// la demande vont dans `AuthRoot`, non lu ici). Tout autre certificat de
/// `ROOT` a été ajouté par un logiciel, un administrateur ou une stratégie.
///
/// Liste à confirmer sur de vrais postes (questions ouvertes).
pub const RACINES_WINDOWS: &[(&str, &str)] = &[
    (
        "CDD4EEAE6000AC7F40C3802C171E30148030C072",
        "Microsoft Root Certificate Authority",
    ),
    (
        "A43489159A520F0D93D032CCAF37E7FE20A8B419",
        "Microsoft Root Authority",
    ),
    (
        "3B1EFD3A66EA28B16697394703A72CA340A05BD5",
        "Microsoft Root Certificate Authority 2010",
    ),
    (
        "8F43288AD272F3103B6FB1428485EA3014C0BCFE",
        "Microsoft Root Certificate Authority 2011",
    ),
    (
        "245C97DF7514E7CF2DF8BE72AE957B9E04741E85",
        "Copyright (c) 1997 Microsoft Corp.",
    ),
    (
        "7F88CD7223F3C813818C994614A89C99FA3B5247",
        "Microsoft Authenticode(tm) Root Authority",
    ),
    (
        "18F7C1FCC3090203FD5BAA2F861A754976C8DD25",
        "NO LIABILITY ACCEPTED, (c)97 VeriSign, Inc.",
    ),
    (
        "BE36A4562FB2EE05DBB3D32323ADF445084ED656",
        "Thawte Timestamping CA",
    ),
    (
        "742C3192E607E424EB4549542BE1BBC53E6174E2",
        "Class 3 Public Primary Certification Authority",
    ),
    (
        "92B46C76E13054E104F230517E6E504D43AB10B5",
        "Symantec Enterprise Mobile Root for Microsoft",
    ),
    (
        "06F1AA330B927B753A40E68CDF22E34BCBEF3352",
        "Microsoft ECC Product Root Certificate Authority 2018",
    ),
    (
        "31F9FC8BA3805986B721EA7295C65B3A44534274",
        "Microsoft ECC TS Root Certificate Authority 2018",
    ),
    (
        "0119E81BE9A14CD8E22F40AC118C687ECBA3F4D8",
        "Microsoft Time Stamp Root Certificate Authority 2014",
    ),
    (
        "DF3C24F9BFD666761B268073FE06D1CC8D4F82A4",
        "DigiCert Global Root G2",
    ),
    (
        "A8985D3A65E5E5C4B2D7D66D40C6DD2FB19C5436",
        "DigiCert Global Root CA",
    ),
    (
        "5FB7EE0633E259DBAD0C4C9AE6D38F1A61C7DC25",
        "DigiCert High Assurance EV Root CA",
    ),
    (
        "D69B561148F01C77C54578C10926DF5B856976AD",
        "GlobalSign Root CA - R3",
    ),
    (
        "B1BC968BD4F49D622AA89A81F2150152A41D829C",
        "GlobalSign Root CA",
    ),
    (
        "D4DE20D05E66FC53FE1A50882C78DB2852CAE474",
        "Baltimore CyberTrust Root",
    ),
    ("CABD2A79A1076A31F21D253635CB039D4329A5E8", "ISRG Root X1"),
    ("DAC9024F54D8F6DF94935FB1732638CA6AD77C13", "DST Root CA X3"),
    (
        "02FAF3E291435468607857694DF5E45B68851868",
        "AddTrust External CA Root",
    ),
    (
        "2B8F1B57330DBBA2D07A6C51F70EE90DDAB9AD8E",
        "USERTrust RSA Certification Authority",
    ),
    (
        "B31EB1B740E36C8402DADC37D44DF5D4674952F9",
        "Entrust Root Certification Authority",
    ),
    (
        "8CF427FD790C3AD166068DE81E57EFBB932272D4",
        "Entrust Root Certification Authority - G2",
    ),
    (
        "4EB6D578499B1CCF5F581EAD56BE3D9B6744A5E5",
        "VeriSign Class 3 Public Primary Certification Authority - G5",
    ),
    (
        "4F65566336DB6598581D584A596C87934D5F2AB4",
        "Microsoft Identity Verification Root Certificate Authority 2020",
    ),
    (
        "F40042E2E5F7E8EF8189FED15519AECE42C3BFA2",
        "Microsoft Identity Verification Root Certificate Authority 2020",
    ),
];

/// Le certificat d'empreinte `empreinte` (hexadécimal, casse indifférente)
/// est-il un certificat d'origine de Windows ?
pub fn est_racine_windows(empreinte: &str) -> bool {
    RACINES_WINDOWS
        .iter()
        .any(|(e, _)| e.eq_ignore_ascii_case(empreinte))
}

/// Une empreinte SHA-1 bien formée (40 chiffres hexadécimaux) ? Les autres
/// sous-clés (`ProtectedRoots`…) ne sont pas des certificats.
pub fn empreinte_valide(nom: &str) -> bool {
    nom.len() == 40 && nom.bytes().all(|b| b.is_ascii_hexdigit())
}

const PROP_NOM_CONVIVIAL: u32 = 11;
const PROP_CERTIFICAT: u32 = 32;

/// Propriétés sérialisées de la valeur `Blob` : suite de
/// `(identifiant u32, réservé u32, longueur u32, données)`.
fn propriete(blob: &[u8], id: u32) -> Option<&[u8]> {
    let mut reste = blob;
    while reste.len() >= 12 {
        let lire = |i: usize| -> Option<u32> {
            Some(u32::from_le_bytes(reste.get(i..i + 4)?.try_into().ok()?))
        };
        let pid = lire(0)?;
        let longueur = usize::try_from(lire(8)?).ok()?;
        let donnees = reste.get(12..12usize.checked_add(longueur)?)?;
        if pid == id {
            return Some(donnees);
        }
        reste = &reste[12 + longueur..];
    }
    None
}

/// Lecteur DER minimal : (étiquette, contenu, reste).
fn tlv(octets: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&etiquette, reste) = octets.split_first()?;
    let (&l0, reste) = reste.split_first()?;
    let (longueur, reste) = if l0 < 0x80 {
        (usize::from(l0), reste)
    } else {
        let n = usize::from(l0 & 0x7F);
        if n == 0 || n > 4 {
            return None;
        }
        let octets_l = reste.get(..n)?;
        let l = octets_l
            .iter()
            .fold(0usize, |acc, &b| (acc << 8) | usize::from(b));
        (l, reste.get(n..)?)
    };
    let contenu = reste.get(..longueur)?;
    Some((etiquette, contenu, reste.get(longueur..)?))
}

fn chaine_der(etiquette: u8, contenu: &[u8]) -> Option<String> {
    let s = match etiquette {
        // UTF8String, PrintableString, IA5String
        0x0C | 0x13 | 0x16 => String::from_utf8_lossy(contenu).into_owned(),
        // T61String : traité comme Latin-1.
        0x14 => contenu.iter().map(|&b| char::from(b)).collect(),
        // BMPString : UTF-16 gros-boutiste.
        0x1E => {
            let unites: Vec<u16> = contenu
                .chunks_exact(2)
                .map(|p| u16::from_be_bytes([p[0], p[1]]))
                .collect();
            String::from_utf16_lossy(&unites)
        }
        _ => return None,
    };
    let s: String = s.chars().filter(|c| !c.is_control()).collect();
    let s = s.trim().to_owned();
    (!s.is_empty()).then_some(s)
}

/// Nom du sujet d'un certificat X.509 (DER) : CN, sinon O, sinon OU.
fn sujet(der: &[u8]) -> Option<String> {
    let (_, certificat, _) = tlv(der)?;
    let (_, tbs, _) = tlv(certificat)?;
    let mut champs = tbs;
    // Version facultative ([0] explicite).
    if champs.first() == Some(&0xA0) {
        champs = tlv(champs)?.2;
    }
    // Numéro de série, algorithme, émetteur, validité, puis sujet.
    for _ in 0..4 {
        champs = tlv(champs)?.2;
    }
    let (_, sujet, _) = tlv(champs)?;
    let mut trouves: [Option<String>; 3] = [None, None, None];
    let mut ensembles = sujet;
    while let Some((_, ensemble, suite)) = tlv(ensembles) {
        ensembles = suite;
        let mut attributs = ensemble;
        while let Some((_, attribut, suite)) = tlv(attributs) {
            attributs = suite;
            let Some((0x06, oid, valeur)) = tlv(attribut) else {
                continue;
            };
            let rang = match oid {
                [0x55, 0x04, 0x03] => 0,
                [0x55, 0x04, 0x0A] => 1,
                [0x55, 0x04, 0x0B] => 2,
                _ => continue,
            };
            if trouves[rang].is_none()
                && let Some((e, c, _)) = tlv(valeur)
            {
                trouves[rang] = chaine_der(e, c);
            }
        }
    }
    trouves.into_iter().flatten().next()
}

/// Nom affichable d'un certificat à partir de sa valeur `Blob` : nom
/// convivial s'il existe, sinon le sujet du certificat.
pub fn nom_certificat(blob: &[u8]) -> Option<String> {
    if let Some(nom) = propriete(blob, PROP_NOM_CONVIVIAL) {
        let unites: Vec<u16> = nom
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        let nom: String = String::from_utf16_lossy(&unites)
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        let nom = nom.trim();
        if !nom.is_empty() {
            return Some(nom.to_owned());
        }
    }
    sujet(propriete(blob, PROP_CERTIFICAT)?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn der(etiquette: u8, contenu: &[u8]) -> Vec<u8> {
        let mut v = vec![etiquette];
        if contenu.len() < 0x80 {
            v.push(contenu.len() as u8);
        } else {
            v.push(0x82);
            v.extend((contenu.len() as u16).to_be_bytes());
        }
        v.extend(contenu);
        v
    }

    fn nom_x509(attributs: &[(&[u8], &str)]) -> Vec<u8> {
        let mut ensembles = Vec::new();
        for (oid, valeur) in attributs {
            let mut a = der(0x06, oid);
            a.extend(der(0x0C, valeur.as_bytes()));
            ensembles.extend(der(0x31, &der(0x30, &a)));
        }
        der(0x30, &ensembles)
    }

    /// Certificat factice dont seul le sujet est réaliste.
    pub(crate) fn certificat(cn: &str) -> Vec<u8> {
        let nom = nom_x509(&[(&[0x55, 0x04, 0x0A], "Org"), (&[0x55, 0x04, 0x03], cn)]);
        let mut tbs = der(0xA0, &der(0x02, &[2]));
        tbs.extend(der(0x02, &[1, 2, 3]));
        tbs.extend(der(0x30, &der(0x06, &[0x2A])));
        tbs.extend(&nom);
        tbs.extend(der(0x30, &[]));
        tbs.extend(&nom);
        tbs.extend(der(0x30, &[0u8; 140])); // clé publique (longueur longue)
        der(0x30, &der(0x30, &tbs))
    }

    pub(crate) fn blob(proprietes: &[(u32, &[u8])]) -> Vec<u8> {
        let mut v = Vec::new();
        for (id, donnees) in proprietes {
            v.extend(id.to_le_bytes());
            v.extend(1u32.to_le_bytes());
            v.extend((donnees.len() as u32).to_le_bytes());
            v.extend(*donnees);
        }
        v
    }

    #[test]
    fn nom_depuis_le_sujet() {
        let b = blob(&[
            (3, &[0u8; 20]),
            (PROP_CERTIFICAT, &certificat("Superfish, Inc.")),
        ]);
        assert_eq!(nom_certificat(&b).as_deref(), Some("Superfish, Inc."));
    }

    #[test]
    fn nom_convivial_prioritaire() {
        let convivial: Vec<u8> = "Mon CA\0"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        let b = blob(&[
            (PROP_NOM_CONVIVIAL, &convivial),
            (PROP_CERTIFICAT, &certificat("X")),
        ]);
        assert_eq!(nom_certificat(&b).as_deref(), Some("Mon CA"));
    }

    #[test]
    fn blob_tronque_ou_vide() {
        assert_eq!(nom_certificat(&[]), None);
        let mut b = blob(&[(PROP_CERTIFICAT, &certificat("X"))]);
        b.truncate(b.len() - 10);
        assert_eq!(nom_certificat(&b), None);
    }

    #[test]
    fn empreintes() {
        assert!(est_racine_windows(
            "cdd4eeae6000ac7f40c3802c171e30148030c072"
        ));
        assert!(!est_racine_windows(
            "0000000000000000000000000000000000000000"
        ));
        assert!(empreinte_valide("CDD4EEAE6000AC7F40C3802C171E30148030C072"));
        assert!(!empreinte_valide("ProtectedRoots"));
        for (e, _) in RACINES_WINDOWS {
            assert!(empreinte_valide(e), "{e}");
        }
    }

    proptest::proptest! {
        #[test]
        fn jamais_de_panique(octets in proptest::collection::vec(proptest::num::u8::ANY, 0..300)) {
            let _ = nom_certificat(&octets);
            let _ = sujet(&octets);
        }
    }
}
