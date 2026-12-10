//! État du support à une date donnée (WIN-03) : fonction pure, la date du jour
//! est toujours passée en paramètre.
//!
//! La date de fin publiée par Microsoft est le dernier jour où des mises à
//! jour sont publiées : le poste est encore couvert ce jour-là. D'où :
//!
//! | jours avant la fin | état |
//! |---|---|
//! | plus de 90 | [`EtatSupport::Supporte`] |
//! | 31 à 90 | [`EtatSupport::FinProche90`] (alerte J-90) |
//! | 0 à 30 | [`EtatSupport::FinProche30`] (alerte J-30, jour de l'échéance compris) |
//! | moins de 0 | [`EtatSupport::Expire`] (alerte d'échéance) |

use crate::date::Jour;

pub const SEUIL_J90: i64 = 90;
pub const SEUIL_J30: i64 = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatSupport {
    Supporte,
    FinProche90,
    FinProche30,
    Expire,
}

impl EtatSupport {
    pub fn code(self) -> &'static str {
        match self {
            EtatSupport::Supporte => "supporte",
            EtatSupport::FinProche90 => "finProche90",
            EtatSupport::FinProche30 => "finProche30",
            EtatSupport::Expire => "expire",
        }
    }
}

/// Jours restants (négatifs une fois la fin passée) et état correspondant.
pub fn etat_support(fin: Jour, aujourdhui: Jour) -> (i64, EtatSupport) {
    let restants = aujourdhui.jours_jusqua(fin);
    let etat = if restants < 0 {
        EtatSupport::Expire
    } else if restants <= SEUIL_J30 {
        EtatSupport::FinProche30
    } else if restants <= SEUIL_J90 {
        EtatSupport::FinProche90
    } else {
        EtatSupport::Supporte
    };
    (restants, etat)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> Jour {
        Jour::depuis_iso(t).unwrap_or_else(|| panic!("{t}"))
    }

    #[test]
    fn seuils() {
        let fin = j("2026-10-13");
        let cas = [
            ("2026-01-01", EtatSupport::Supporte),
            ("2026-07-14", EtatSupport::Supporte),    // J-91
            ("2026-07-15", EtatSupport::FinProche90), // J-90
            ("2026-09-12", EtatSupport::FinProche90), // J-31
            ("2026-09-13", EtatSupport::FinProche30), // J-30
            ("2026-10-13", EtatSupport::FinProche30), // jour J
            ("2026-10-14", EtatSupport::Expire),      // J+1
            ("2030-01-01", EtatSupport::Expire),
        ];
        for (jour, attendu) in cas {
            assert_eq!(etat_support(fin, j(jour)).1, attendu, "{jour}");
        }
        assert_eq!(etat_support(fin, j("2026-07-15")).0, 90);
        assert_eq!(etat_support(fin, j("2026-10-14")).0, -1);
    }
}
