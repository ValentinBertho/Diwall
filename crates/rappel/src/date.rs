//! Date civile minimale (sans dépendance) pour le début du déclencheur.

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    pub annee: i64,
    pub mois: u32,
    pub jour: u32,
}

impl Date {
    /// Date du jour en UTC. Le décalage horaire ne change au pire que le
    /// jour du mois du rappel, sans conséquence.
    pub fn aujourd_hui() -> Self {
        let secondes = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self::depuis_jours(i64::try_from(secondes / 86_400).unwrap_or(0))
    }

    /// Jours depuis le 1970-01-01 → date grégorienne (algorithme de
    /// H. Hinnant, `civil_from_days`).
    pub fn depuis_jours(jours: i64) -> Self {
        let z = jours + 719_468;
        let ere = z.div_euclid(146_097);
        let jde = z.rem_euclid(146_097);
        let ade = (jde - jde / 1460 + jde / 36_524 - jde / 146_096) / 365;
        let jda = jde - (365 * ade + ade / 4 - ade / 100);
        let mp = (5 * jda + 2) / 153;
        let jour = jda - (153 * mp + 2) / 5 + 1;
        let mois = if mp < 10 { mp + 3 } else { mp - 9 };
        let annee = ade + ere * 400 + i64::from(mois <= 2);
        Self {
            annee,
            mois: u32::try_from(mois).unwrap_or(1),
            jour: u32::try_from(jour).unwrap_or(1),
        }
    }

    /// `AAAA-MM-JJ`.
    pub fn iso(&self) -> String {
        format!("{:04}-{:02}-{:02}", self.annee, self.mois, self.jour)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions_connues() {
        assert_eq!(Date::depuis_jours(0).iso(), "1970-01-01");
        assert_eq!(Date::depuis_jours(11_016).iso(), "2000-02-29");
        assert_eq!(Date::depuis_jours(20_433).iso(), "2025-12-11");
        assert_eq!(Date::depuis_jours(-1).iso(), "1969-12-31");
    }
}
