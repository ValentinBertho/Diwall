//! Hexadécimal minimal (clés et signatures dans l'enveloppe) : quelques
//! lignes plutôt qu'une dépendance.

/// Encode en hexadécimal minuscule.
pub fn encoder(octets: &[u8]) -> String {
    const CHIFFRES: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(octets.len() * 2);
    for o in octets {
        s.push(char::from(CHIFFRES[usize::from(o >> 4)]));
        s.push(char::from(CHIFFRES[usize::from(o & 0x0f)]));
    }
    s
}

fn valeur(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

/// Décode exactement `N` octets ; `None` si la longueur ou un caractère ne
/// convient pas.
pub fn decoder<const N: usize>(texte: &str) -> Option<[u8; N]> {
    let t = texte.as_bytes();
    if t.len() != N * 2 {
        return None;
    }
    let mut sortie = [0u8; N];
    for (i, paire) in t.chunks_exact(2).enumerate() {
        let (Some(h), Some(b)) = (paire.first().copied(), paire.get(1).copied()) else {
            return None;
        };
        *sortie.get_mut(i)? = (valeur(h)? << 4) | valeur(b)?;
    }
    Some(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aller_retour() {
        let o = [0u8, 1, 0xab, 0xff, 0x10];
        assert_eq!(encoder(&o), "0001abff10");
        assert_eq!(decoder::<5>("0001ABff10"), Some(o));
    }

    #[test]
    fn refus() {
        assert_eq!(decoder::<2>("abc"), None);
        assert_eq!(decoder::<2>("abcdef"), None);
        assert_eq!(decoder::<2>("zz00"), None);
        assert_eq!(decoder::<1>("é"), None);
    }
}
