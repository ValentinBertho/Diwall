//! Date civile (UTC) d'un instant, sans dépendance. Commune aux modules qui
//! affichent la date d'un fichier ou d'une installation.

/// Date civile `AAAA-MM-JJ` (UTC) d'un nombre de secondes depuis 1970.
pub fn date_iso(secondes: u64) -> String {
    // Algorithme « days from civil » inversé (H. Hinnant).
    let jours = i64::try_from(secondes / 86_400).unwrap_or(0);
    let z = jours + 719_468;
    let ere = z.div_euclid(146_097);
    let jde = z.rem_euclid(146_097);
    let ade = (jde - jde / 1460 + jde / 36_524 - jde / 146_096) / 365;
    let jda = jde - (365 * ade + ade / 4 - ade / 100);
    let mp = (5 * jda + 2) / 153;
    let jour = jda - (153 * mp + 2) / 5 + 1;
    let mois = if mp < 10 { mp + 3 } else { mp - 9 };
    let annee = ade + ere * 400 + i64::from(mois <= 2);
    format!("{annee:04}-{mois:02}-{jour:02}")
}

/// Date `AAAA-MM-JJ` d'un horodatage Chromium : microsecondes écoulées depuis
/// le 1er janvier 1601. `None` si elle est antérieure à 2008 (premier Chrome)
/// ou absurde.
pub fn date_iso_chromium(microsecondes: &str) -> Option<String> {
    const ENTRE_1601_ET_1970: u64 = 11_644_473_600;
    let s = microsecondes.trim().parse::<u64>().ok()? / 1_000_000;
    date_plausible(s.checked_sub(ENTRE_1601_ET_1970)?)
}

/// Date `AAAA-MM-JJ` d'un instant Unix en secondes, entre 2004 et 2100.
pub fn date_plausible(secondes: u64) -> Option<String> {
    (1_072_915_200..4_102_444_800)
        .contains(&secondes)
        .then(|| date_iso(secondes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn horodatage_chromium() {
        assert_eq!(
            date_iso_chromium("13426300800000000").as_deref(),
            Some("2026-06-19")
        );
        for v in ["", "0", "abc", "-1", "99999999999999999999", "1"] {
            assert_eq!(date_iso_chromium(v), None, "{v}");
        }
    }
}
