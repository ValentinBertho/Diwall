//! Programmes installés : clés `Uninstall` de la machine (vues 64 et 32 bits)
//! et de l'utilisateur.
//!
//! Sont écartées, comme le fait Paramètres > Applications installées : les
//! entrées sans nom affiché, les composants système (`SystemComponent = 1`)
//! et les mises à jour rattachées à un autre programme (`ParentKeyName`,
//! `ReleaseType`).

use std::path::PathBuf;

use demarrage::ligne_commande::{est_sous, vers_chemin};
use noyau::{
    Avertissement, CleElement, Element, Environnement, Genre, Motif, Ruche, Verdict, codes,
};

use crate::{attr, motifs, portee};

/// Clés lues, avec le segment de clé d'élément et la portée.
const CLES: &[(Ruche, &str, &str, &str)] = &[
    (
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        "hklm64",
        portee::MACHINE,
    ),
    (
        Ruche::Machine,
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
        "hklm32",
        portee::MACHINE,
    ),
    (
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
        "hkcu",
        portee::UTILISATEUR,
    ),
];

/// Types de publication des mises à jour, masquées par Windows.
const TYPES_MISE_A_JOUR: &[&str] = &["update", "hotfix", "security update", "service pack"];

/// Date `AAAAMMJJ` (`InstallDate`) en `AAAA-MM-JJ`, si elle est plausible.
pub fn date_installation(brute: &str) -> Option<String> {
    let t = brute.trim();
    if t.len() != 8 || !t.bytes().all(|o| o.is_ascii_digit()) {
        return None;
    }
    let (a, m, j) = (&t[..4], &t[4..6], &t[6..]);
    let (an, mois, jour) = (
        a.parse::<u32>().ok()?,
        m.parse::<u32>().ok()?,
        j.parse::<u32>().ok()?,
    );
    ((1990..=2100).contains(&an) && (1..=12).contains(&mois) && (1..=31).contains(&jour))
        .then(|| format!("{a}-{m}-{j}"))
}

/// Dossiers où un programme normal ne s'installe pas : le dossier temporaire
/// et Téléchargements.
fn dossiers_exposes(env: &Environnement) -> Vec<PathBuf> {
    // Registre illisible : déjà signalé par le module Téléchargements.
    let mut d = fichiers_bureau::emplacements_telechargements(env, &mut Vec::new());
    d.extend(env.systeme.temp.clone());
    d
}

/// Inventaire des programmes installés.
pub fn inventorier(env: &Environnement, avertissements: &mut Vec<Avertissement>) -> Vec<Element> {
    let mut elements = Vec::new();
    let exposes = dossiers_exposes(env);
    for &(ruche, base, segment, portee) in CLES {
        let ruche_affichee = match ruche {
            Ruche::Machine => "HKLM",
            Ruche::Utilisateur => "HKCU",
        };
        let sous = match env.registre.sous_cles(ruche, base) {
            Ok(Some(s)) => s,
            Ok(None) => continue,
            Err(e) => {
                avertissements.push(Avertissement::new(
                    codes::REGISTRE_ILLISIBLE,
                    Some(format!("{ruche_affichee}\\{base}")),
                    e.to_string(),
                ));
                continue;
            }
        };
        let mut illisibles = 0usize;
        for nom in sous {
            let chemin = format!("{base}\\{nom}");
            let valeurs = match env.registre.valeurs_texte(ruche, &chemin) {
                Ok(Some(v)) => v,
                Ok(None) => continue,
                Err(_) => {
                    illisibles += 1;
                    continue;
                }
            };
            let lire = |cle: &str| {
                valeurs
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(cle))
                    .map(|(_, v)| v.trim().to_owned())
                    .filter(|v| !v.is_empty())
            };
            let Some(affiche) = lire("DisplayName") else {
                continue;
            };
            let composant = env
                .registre
                .valeur_entier(ruche, &chemin, "SystemComponent")
                .ok()
                .flatten()
                == Some(1);
            let mise_a_jour = lire("ParentKeyName").is_some()
                || lire("ReleaseType")
                    .is_some_and(|t| TYPES_MISE_A_JOUR.contains(&t.to_ascii_lowercase().as_str()));
            if composant || mise_a_jour {
                continue;
            }
            // Le registre ignore la casse des noms de clé : la clé d'élément
            // aussi, pour rester stable.
            let cle =
                CleElement::nouvelle(Genre::ProgrammeInstalle, &[segment, &nom.to_lowercase()]);
            let mut e = Element::nouveau(cle, Genre::ProgrammeInstalle, affiche)
                // L'éditeur déclaré peut changer lors d'un rachat ; un
                // changement compte. La version change à chaque mise à jour :
                // informative, sinon Changements se remplirait à chaque fois.
                .attribut_suivi(
                    attr::EDITEUR_PROGRAMME,
                    lire("Publisher")
                        .map(noyau::Valeur::Texte)
                        .unwrap_or(noyau::Valeur::Inconnu),
                )
                .attribut(attr::PORTEE, portee);
            if let Some(v) = lire("DisplayVersion") {
                e = e.attribut(attr::VERSION, v);
            }
            if let Some(d) = lire("InstallDate").as_deref().and_then(date_installation) {
                e = e.attribut(attr::DATE_INSTALLATION, d);
            }
            let dossier = lire("InstallLocation")
                .map(|l| vers_chemin(l.trim_matches('"')))
                .filter(|p| p.is_absolute() || p.has_root());
            if let Some(d) = &dossier {
                e = e.attribut(attr::DOSSIER, env.chemin_affiche(d));
            }
            if dossier
                .as_deref()
                .is_some_and(|d| exposes.iter().any(|x| est_sous(d, x)))
            {
                e.motifs.push(Motif {
                    code: motifs::PROGRAMME_DOSSIER_EXPOSE.to_owned(),
                    source: None,
                });
                e.verdict = Verdict::AVerifier;
            }
            elements.push(e);
        }
        if illisibles > 0 {
            avertissements.push(Avertissement::new(
                codes::REGISTRE_ILLISIBLE,
                Some(format!("{ruche_affichee}\\{base}")),
                format!("{illisibles} sous-clé(s) illisible(s)"),
            ));
        }
    }
    elements
}
