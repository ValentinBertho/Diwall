//! État « activée / désactivée » d'une entrée de démarrage, tel que le
//! Gestionnaire des tâches le stocke (VIG-23).
//!
//! Windows ne supprime pas l'entrée `Run` ni le raccourci quand on désactive
//! un programme au démarrage : il écrit une valeur binaire de même nom sous
//! `…\Explorer\StartupApproved\{Run, Run32, StartupFolder}`, dans la même
//! ruche que l'entrée.
//!
//! Format retenu (documenté par l'observation, pas par Microsoft ; à
//! confirmer sur un vrai poste, voir `docs/questions-ouvertes.md`) :
//! 12 octets ; premier octet **pair** (`02`, parfois `06`) = activée, **impair**
//! (`03`, parfois `07`) = désactivée ; octets 4 à 11 = FILETIME (petit-boutiste)
//! de la désactivation, à zéro quand l'entrée est activée. Une valeur absente
//! vaut « activée ».
//!
//! Ce module ne fait que décoder et encoder ; il n'écrit rien.

use noyau::Ruche;

/// Sous-clé (relative à la ruche) des entrées `Run` de la vue 64 bits.
pub const CHEMIN_RUN: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
/// Sous-clé des entrées `Run` de la vue 32 bits (`WOW6432Node`).
pub const CHEMIN_RUN32: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32";
/// Sous-clé des fichiers des dossiers Démarrage.
pub const CHEMIN_DOSSIER: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder";

/// Taille de la valeur écrite par Windows et par Diwall.
pub const TAILLE: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activation {
    Activee,
    /// `depuis` : FILETIME de la désactivation, s'il est renseigné.
    Desactivee {
        depuis: Option<u64>,
    },
}

/// Décode une valeur `StartupApproved`. `None` si elle est vide (format
/// inattendu : l'appelant la traite comme absente).
pub fn decoder(octets: &[u8]) -> Option<Activation> {
    let premier = *octets.first()?;
    if premier.is_multiple_of(2) {
        return Some(Activation::Activee);
    }
    let depuis = octets
        .get(4..12)
        .and_then(|o| <[u8; 8]>::try_from(o).ok())
        .map(u64::from_le_bytes)
        .filter(|f| *f != 0);
    Some(Activation::Desactivee { depuis })
}

/// Valeur « désactivée » datée de `filetime` (intervalles de 100 ns depuis
/// le 1er janvier 1601), comme l'écrit le Gestionnaire des tâches.
pub fn encoder_desactivee(filetime: u64) -> [u8; TAILLE] {
    let mut o = [0u8; TAILLE];
    o[0] = 0x03;
    o[4..12].copy_from_slice(&filetime.to_le_bytes());
    o
}

/// FILETIME correspondant à un instant Unix en millisecondes.
pub fn filetime_depuis_unix_ms(ms: u64) -> u64 {
    // 11 644 473 600 s séparent 1601-01-01 de 1970-01-01.
    (ms + 11_644_473_600_000).saturating_mul(10_000)
}

/// Emplacement `StartupApproved` d'une entrée, à partir des deux premiers
/// segments de sa clé d'élément (`run/hkcu`, `dossier/commun`…).
///
/// `None` pour ce que le Gestionnaire des tâches ne gère pas : `RunOnce`
/// (exécuté une seule fois), clés de stratégie (imposées par un
/// administrateur) et tâches planifiées (hors périmètre de cette version).
pub fn emplacement(source: &str, portee: &str) -> Option<(Ruche, &'static str)> {
    Some(match (source, portee) {
        ("run", "hkcu") => (Ruche::Utilisateur, CHEMIN_RUN),
        ("run", "hkcu32") => (Ruche::Utilisateur, CHEMIN_RUN32),
        ("run", "hklm") => (Ruche::Machine, CHEMIN_RUN),
        ("run", "hklm32") => (Ruche::Machine, CHEMIN_RUN32),
        ("dossier", "utilisateur") => (Ruche::Utilisateur, CHEMIN_DOSSIER),
        ("dossier", "commun") => (Ruche::Machine, CHEMIN_DOSSIER),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn formats_connus() {
        let mut activee = [0u8; 12];
        activee[0] = 2;
        assert_eq!(decoder(&activee), Some(Activation::Activee));
        activee[0] = 6;
        assert_eq!(decoder(&activee), Some(Activation::Activee));
        let d = encoder_desactivee(0x01D9_0000_1234_5678);
        assert_eq!(
            decoder(&d),
            Some(Activation::Desactivee {
                depuis: Some(0x01D9_0000_1234_5678)
            })
        );
        assert_eq!(decoder(&[7]), Some(Activation::Desactivee { depuis: None }));
        assert_eq!(decoder(&[]), None);
    }

    #[test]
    fn filetime() {
        assert_eq!(filetime_depuis_unix_ms(0), 116_444_736_000_000_000);
    }

    #[test]
    fn emplacements_geres() {
        assert_eq!(
            emplacement("run", "hklm32"),
            Some((Ruche::Machine, CHEMIN_RUN32))
        );
        assert_eq!(emplacement("runonce", "hkcu"), None);
        assert_eq!(emplacement("strategie", "hklm"), None);
        assert_eq!(
            emplacement("dossier", "commun").map(|e| e.0),
            Some(Ruche::Machine)
        );
    }

    proptest! {
        #[test]
        fn decodage_sans_panique(octets in proptest::collection::vec(any::<u8>(), 0..64)) {
            let r = decoder(&octets);
            prop_assert_eq!(r.is_none(), octets.is_empty());
        }

        #[test]
        fn aller_retour(f in any::<u64>()) {
            let attendu = Activation::Desactivee { depuis: (f != 0).then_some(f) };
            prop_assert_eq!(decoder(&encoder_desactivee(f)), Some(attendu));
        }
    }
}
