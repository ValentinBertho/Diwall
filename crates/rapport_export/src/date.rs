//! Date du jour (UTC) d'un horodatage, sans dépendance.

/// `AAAA-MM-JJ` (UTC) d'un horodatage en millisecondes. Valeur négative,
/// infinie ou non numérique : `1970-01-01`.
pub fn jour_utc(unix_ms: f64) -> String {
    let jours = if unix_ms.is_finite() && unix_ms > 0.0 {
        // Borné à l'an 9999 environ : jamais de dépassement.
        (unix_ms / 86_400_000.0).floor().min(2_932_896.0) as i64
    } else {
        0
    };
    let (a, m, j) = civil(jours);
    format!("{a:04}-{m:02}-{j:02}")
}

/// Jours depuis le 1er janvier 1970 → (année, mois, jour), calendrier
/// grégorien (algorithme de H. Hinnant).
fn civil(jours: i64) -> (i64, u32, u32) {
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let jde = z.rem_euclid(146_097);
    let ade = (jde - jde / 1460 + jde / 36_524 - jde / 146_096) / 365;
    let jda = jde - (365 * ade + ade / 4 - ade / 100);
    let mp = (5 * jda + 2) / 153;
    let j = (jda - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let a = ade + ere * 400 + i64::from(m <= 2);
    (a, m, j)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_connues() {
        assert_eq!(jour_utc(0.0), "1970-01-01");
        assert_eq!(jour_utc(951_782_400_000.0), "2000-02-29");
        assert_eq!(jour_utc(1_797_416_520_000.0), "2026-12-16");
        assert_eq!(jour_utc(-5.0), "1970-01-01");
        assert_eq!(jour_utc(f64::NAN), "1970-01-01");
        assert_eq!(jour_utc(f64::MAX).len(), 10);
    }
}
