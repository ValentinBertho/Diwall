//! Dates civiles au jour près, sans dépendance (`chrono` serait disproportionné
//! pour comparer des dates de fin de support).
//!
//! Un [`Jour`] est un nombre de jours depuis le 1970-01-01. Conversion
//! civile d'après l'algorithme public de Howard Hinnant (`days_from_civil`).

use std::fmt;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Jour(i64);

impl Jour {
    /// Date civile → jour. `None` si la date n'existe pas (30 février…).
    pub fn depuis_civil(annee: i64, mois: u32, jour: u32) -> Option<Self> {
        if !(1..=12).contains(&mois) || jour == 0 || jour > jours_dans_le_mois(annee, mois) {
            return None;
        }
        let y = if mois <= 2 { annee - 1 } else { annee };
        let era = y.div_euclid(400);
        let yoe = y.rem_euclid(400);
        let m = i64::from(mois);
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + i64::from(jour) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Some(Self(era * 146_097 + doe - 719_468))
    }

    /// Jour → (année, mois, jour).
    pub fn civil(self) -> (i64, u32, u32) {
        let z = self.0 + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = yoe + era * 400 + i64::from(m <= 2);
        // m ∈ [1, 12] et d ∈ [1, 31] par construction.
        (y, m as u32, d as u32)
    }

    /// Lit `AAAA-MM-JJ` strictement.
    pub fn depuis_iso(texte: &str) -> Option<Self> {
        let o = texte.as_bytes();
        if o.len() != 10 || o[4] != b'-' || o[7] != b'-' {
            return None;
        }
        let nombre = |a: usize, b: usize| -> Option<u32> {
            let t = texte.get(a..b)?;
            if !t.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            t.parse().ok()
        };
        Self::depuis_civil(i64::from(nombre(0, 4)?), nombre(5, 7)?, nombre(8, 10)?)
    }

    /// Date du jour (UTC) d'après l'horloge du système.
    ///
    /// UTC et non l'heure locale : l'écart est d'au plus un jour, sans effet
    /// sur des alertes à J-90 et J-30, et évite de lire le fuseau horaire.
    pub fn aujourdhui_utc() -> Self {
        let secondes = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self((secondes / 86_400) as i64)
    }

    /// Nombre de jours de `self` à `autre` (positif si `autre` est après).
    pub fn jours_jusqua(self, autre: Jour) -> i64 {
        autre.0 - self.0
    }
}

impl fmt::Display for Jour {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (a, m, j) = self.civil();
        write!(f, "{a:04}-{m:02}-{j:02}")
    }
}

fn bissextile(a: i64) -> bool {
    (a % 4 == 0 && a % 100 != 0) || a % 400 == 0
}

fn jours_dans_le_mois(a: i64, m: u32) -> u32 {
    match m {
        2 if bissextile(a) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn epoque_et_dates_connues() {
        assert_eq!(Jour::depuis_civil(1970, 1, 1), Some(Jour(0)));
        assert_eq!(Jour::depuis_civil(2000, 3, 1), Some(Jour(11_017)));
        let j = Jour::depuis_iso("2025-10-14");
        assert_eq!(j.map(|j| j.to_string()).as_deref(), Some("2025-10-14"));
    }

    #[test]
    fn iso_strict() {
        for faux in [
            "",
            "2025-10-1",
            "2025/10/14",
            "2025-13-01",
            "2025-02-29",
            "20a5-01-01",
            "2025-1-014",
            "+025-01-01",
        ] {
            assert_eq!(Jour::depuis_iso(faux), None, "{faux}");
        }
        assert!(Jour::depuis_iso("2024-02-29").is_some());
    }

    #[test]
    fn ecart_en_jours() {
        let a = Jour::depuis_iso("2026-07-12");
        let b = Jour::depuis_iso("2026-10-10");
        assert_eq!(a.zip(b).map(|(a, b)| a.jours_jusqua(b)), Some(90));
    }

    proptest! {
        #[test]
        fn aller_retour(n in -1_000_000i64..1_000_000) {
            let (a, m, j) = Jour(n).civil();
            prop_assert_eq!(Jour::depuis_civil(a, m, j), Some(Jour(n)));
        }

        #[test]
        fn texte_arbitraire_sans_panique(s in ".{0,16}") {
            let _ = Jour::depuis_iso(&s);
        }
    }
}
