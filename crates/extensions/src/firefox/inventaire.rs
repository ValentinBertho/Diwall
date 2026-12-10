//! Inventaire des extensions d'un profil Firefox (VIG-12, EXT-03), en
//! lecture seule : `extensions.json` et `extension-preferences.json` du
//! profil. Un fichier absent n'est pas une anomalie (profil jamais lancé,
//! ou sans extension) ; un fichier illisible ou mal formé donne un
//! avertissement et le profil reste listé.

use std::collections::BTreeSet;
use std::path::Path;

use noyau::{Avertissement, Environnement, codes};

use super::extensions_json::{self, ExtensionFirefox};
use crate::fichiers::{self, ProblemeFichier};

pub fn inventorier_profil(
    dossier: &Path,
    imposees: &BTreeSet<String>,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<ExtensionFirefox> {
    let chemin = dossier.join("extensions.json");
    let analyse = match fichiers::lire_json(&chemin) {
        Ok(v) => match extensions_json::analyser(&v, imposees) {
            Ok(a) => a,
            Err(detail) => {
                avertissements.push(Avertissement::new(
                    codes::FORMAT_INATTENDU,
                    Some(env.chemin_affiche(&chemin)),
                    detail,
                ));
                return Vec::new();
            }
        },
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin));
            return Vec::new();
        }
    };
    if analyse.entrees_invalides > 0 {
        avertissements.push(Avertissement::new(
            codes::FORMAT_INATTENDU,
            Some(env.chemin_affiche(&chemin)),
            format!(
                "{} entrée(s) sans identifiant ignorée(s)",
                analyse.entrees_invalides
            ),
        ));
    }

    let chemin_prefs = dossier.join("extension-preferences.json");
    let accordees = match fichiers::lire_json(&chemin_prefs).and_then(|v| {
        extensions_json::origines_accordees(&v).map_err(ProblemeFichier::FormatInattendu)
    }) {
        Ok(m) => Some(m),
        Err(ProblemeFichier::Absent) => Some(Default::default()),
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin_prefs));
            None
        }
    };

    let mut extensions = analyse.extensions;
    for e in &mut extensions {
        extensions_json::completer_hotes_accordes(e, accordees.as_ref());
    }
    extensions
}
