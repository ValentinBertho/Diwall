//! Où se trouve l'exe : chemins Windows absolus et dossiers temporaires.
//!
//! Logique pure, sur du texte : testable sous tous les systèmes.

/// Chemin Windows absolu : `C:\…` (ou `C:/…`) ou UNC `\\serveur\partage\…`.
/// Un chemin enraciné sans lecteur (`\x`) est refusé : le Planificateur le
/// résoudrait sur un lecteur imprévisible.
pub fn est_absolu_windows(texte: &str) -> bool {
    let o = texte.as_bytes();
    (o.len() >= 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && matches!(o[2], b'\\' | b'/'))
        || (texte.starts_with(r"\\") && texte.len() > 2 && !texte.starts_with(r"\\?\"))
}

/// Forme de comparaison : séparateurs unifiés, casse ignorée (NTFS ne
/// distingue pas la casse), sans séparateur final.
pub fn normaliser(texte: &str) -> String {
    texte
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_lowercase()
}

/// Deux chemins désignent-ils le même exe ?
pub fn meme_chemin(a: &str, b: &str) -> bool {
    normaliser(a) == normaliser(b)
}

/// L'exe est-il lancé depuis un dossier temporaire ? C'est le cas quand
/// l'Explorateur ouvre un exe directement dans une archive zip : il
/// l'extrait sous `%TEMP%` (`Temp1_Diwall.zip\…`), dossier qui disparaît.
/// Une tâche qui pointerait là échouerait le mois suivant.
///
/// `dossier_temp` : valeur de `%TEMP%` (injectée pour les tests).
pub fn dans_dossier_temporaire(exe: &str, dossier_temp: Option<&str>) -> bool {
    let exe = normaliser(exe);
    let sous = |dossier: &str| {
        let d = normaliser(dossier);
        !d.is_empty() && exe.starts_with(&format!("{d}\\"))
    };
    dossier_temp.is_some_and(sous)
        || exe.contains(r"\appdata\local\temp\")
        || exe.contains(r"\windows\temp\")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn absolus() {
        assert!(est_absolu_windows(r"C:\Outils\Diwall.exe"));
        assert!(est_absolu_windows("d:/Diwall.exe"));
        assert!(est_absolu_windows(r"\\nas\outils\Diwall.exe"));
        assert!(!est_absolu_windows("Diwall.exe"));
        assert!(!est_absolu_windows(r"\Outils\Diwall.exe"));
        assert!(!est_absolu_windows(r"C:Diwall.exe"));
        assert!(!est_absolu_windows(r"\\?\C:\Diwall.exe"));
        assert!(!est_absolu_windows(""));
    }

    #[test]
    fn comparaison_sans_casse() {
        assert!(meme_chemin(
            r"C:\Outils\Diwall.exe",
            r"c:/outils/DIWALL.EXE"
        ));
        assert!(!meme_chemin(
            r"C:\Outils\Diwall.exe",
            r"D:\Outils\Diwall.exe"
        ));
    }

    #[test]
    fn temporaire() {
        let temp = Some(r"C:\Users\x\AppData\Local\Temp");
        assert!(dans_dossier_temporaire(
            r"C:\Users\x\AppData\Local\Temp\Temp1_Diwall.zip\Diwall.exe",
            temp
        ));
        assert!(dans_dossier_temporaire(
            r"E:\Tmp\Diwall.exe",
            Some(r"E:\Tmp\")
        ));
        assert!(dans_dossier_temporaire(r"C:\Windows\Temp\Diwall.exe", None));
        assert!(!dans_dossier_temporaire(
            r"C:\Users\x\Downloads\Diwall.exe",
            temp
        ));
        assert!(!dans_dossier_temporaire(
            r"E:\Tmpx\Diwall.exe",
            Some(r"E:\Tmp")
        ));
        assert!(!dans_dossier_temporaire(r"C:\Outils\Diwall.exe", Some("")));
    }
}
