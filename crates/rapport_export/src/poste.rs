//! Identifiant stable du poste (schéma §4.2).

use sha2::{Digest, Sha256};

/// Préfixe propre à Diwall : le même `MachineGuid` donne un identifiant
/// différent de celui qu'en tirerait un autre logiciel.
const PREFIXE: &str = "diwall-poste-v1";

fn hex16(octets: &[u8]) -> String {
    octets.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// Identifiant à partir de `MachineGuid` (`HKLM\SOFTWARE\Microsoft\
/// Cryptography`), insensible à la casse et aux espaces. `None` si la
/// valeur est vide.
pub fn depuis_machine_guid(machine_guid: &str) -> Option<String> {
    let guid = machine_guid.trim().to_ascii_lowercase();
    if guid.is_empty() {
        return None;
    }
    let mut h = Sha256::new();
    h.update(PREFIXE.as_bytes());
    h.update(guid.as_bytes());
    Some(hex16(&h.finalize()))
}

/// Identifiant de secours, tiré une fois et conservé par l'appelant quand
/// `MachineGuid` est illisible : dérivé de valeurs fournies (horloge,
/// adresse mémoire, compteur), sans dépendance à un générateur aléatoire.
pub fn de_secours(graine: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(b"diwall-poste-secours-v1");
    h.update(graine);
    hex16(&h.finalize())
}

/// Un identifiant reçu (fichier de secours, rapport) a-t-il la bonne forme ?
pub fn valide(id: &str) -> bool {
    id.len() == 16 && id.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_et_normalise() {
        let a = depuis_machine_guid("8F3B2C1A-0000-4000-8000-123456789ABC");
        let b = depuis_machine_guid("  8f3b2c1a-0000-4000-8000-123456789abc\n");
        assert_eq!(a, b);
        let a = a.unwrap_or_default();
        assert!(valide(&a), "{a}");
        assert_ne!(depuis_machine_guid("autre"), Some(a));
        assert_eq!(depuis_machine_guid("   "), None);
    }

    #[test]
    fn secours_valide() {
        assert!(valide(&de_secours(b"123")));
        assert_ne!(de_secours(b"1"), de_secours(b"2"));
        assert!(!valide("ABCDEF0123456789"));
        assert!(!valide("abc"));
    }
}
