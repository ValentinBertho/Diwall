//! `profiles.ini` de Firefox : liste des profils déclarés.
//!
//! Format INI simple, analysé à la main (pas de dépendance) : sections
//! `[ProfileN]` avec `Name`, `IsRelative`, `Path`. Les autres sections
//! (`[General]`, `[Install…]`) sont ignorées.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfilDeclare {
    pub nom: String,
    /// Chemin tel qu'écrit (séparateurs `/` si relatif).
    pub chemin: String,
    pub relatif: bool,
}

#[derive(Default)]
struct Section {
    nom: String,
    chemin: Option<String>,
    relatif: bool,
}

fn clore(section: Option<Section>, profils: &mut Vec<ProfilDeclare>) {
    if let Some(Section {
        nom,
        chemin: Some(chemin),
        relatif,
    }) = section
        && !chemin.trim().is_empty()
    {
        profils.push(ProfilDeclare {
            nom,
            chemin,
            relatif,
        });
    }
}

pub fn analyser_profiles_ini(texte: &str) -> Vec<ProfilDeclare> {
    let mut profils = Vec::new();
    let mut courante: Option<Section> = None;

    for ligne in texte.lines() {
        let ligne = ligne.trim().trim_start_matches('\u{feff}');
        if ligne.is_empty() || ligne.starts_with(';') || ligne.starts_with('#') {
            continue;
        }
        if let Some(nom) = ligne.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            clore(courante.take(), &mut profils);
            if nom.to_ascii_lowercase().starts_with("profile") {
                // Firefox considère les chemins relatifs par défaut.
                courante = Some(Section {
                    relatif: true,
                    ..Section::default()
                });
            }
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else {
            continue;
        };
        if let Some(s) = courante.as_mut() {
            match cle.trim().to_ascii_lowercase().as_str() {
                "name" => s.nom = valeur.trim().to_owned(),
                "path" => s.chemin = Some(valeur.trim().to_owned()),
                "isrelative" => s.relatif = valeur.trim() != "0",
                _ => {}
            }
        }
    }
    clore(courante.take(), &mut profils);
    profils
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_profils() {
        let ini = "\u{feff}[Install308046B0AF4A39CB]\nDefault=Profiles/x.default-release\n\n\
                   [Profile1]\nName=default\nIsRelative=1\nPath=Profiles/abcd.default\nDefault=1\n\n\
                   [Profile0]\nName=Travail\r\nIsRelative=0\r\nPath=D:\\Firefox\\travail\r\n\n\
                   [Profile2]\nName=Sans chemin\n\n[General]\nStartWithLastProfile=1\n";
        let p = analyser_profiles_ini(ini);
        assert_eq!(
            p,
            vec![
                ProfilDeclare {
                    nom: "default".into(),
                    chemin: "Profiles/abcd.default".into(),
                    relatif: true
                },
                ProfilDeclare {
                    nom: "Travail".into(),
                    chemin: "D:\\Firefox\\travail".into(),
                    relatif: false
                },
            ]
        );
    }

    #[test]
    fn texte_quelconque() {
        assert!(analyser_profiles_ini("").is_empty());
        assert!(analyser_profiles_ini("Path=x\n[Profile0\nPath=").is_empty());
    }
}
