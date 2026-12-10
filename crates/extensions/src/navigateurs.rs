//! Détection des navigateurs et de leurs profils (VIG-10, EXT-01, EXT-02).
//!
//! Un navigateur est « détecté » si son dossier de données existe : ce sont
//! les profils qui portent les extensions. Qu'il soit encore « installé » est
//! une information à part, déduite de la clé `App Paths` du registre
//! (questions ouvertes n° 10). Un navigateur absent est ignoré sans
//! avertissement.

use std::path::{Path, PathBuf};

use noyau::{Avertissement, Environnement, Ruche, codes};

use crate::chromium::local_state;
use crate::fichiers::{self, ProblemeFichier};
use crate::firefox::profils as profils_firefox;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Famille {
    Chromium,
    Firefox,
}

impl Famille {
    pub fn nom(self) -> &'static str {
        match self {
            Famille::Chromium => "chromium",
            Famille::Firefox => "firefox",
        }
    }
}

/// Où trouver le dossier de données d'un navigateur.
#[derive(Debug, Clone, Copy)]
pub enum Base {
    /// Relatif à `%LOCALAPPDATA%`.
    LocalAppData(&'static [&'static str]),
    /// Relatif à `%APPDATA%`.
    AppData(&'static [&'static str]),
}

#[derive(Debug)]
pub struct DefinitionNavigateur {
    /// Identifiant technique stable (clés d'éléments, historique).
    pub id: &'static str,
    pub nom: &'static str,
    pub famille: Famille,
    pub base: Base,
    /// Nom de l'exe cherché sous `App Paths`.
    pub exe: &'static str,
    /// Clé des stratégies sous `SOFTWARE\Policies\` (Chromium seulement).
    pub cle_strategies: Option<&'static str>,
}

/// Navigateurs pris en charge en v1 (Opera et Vivaldi : plus tard).
pub const CATALOGUE: &[DefinitionNavigateur] = &[
    DefinitionNavigateur {
        id: "chrome",
        nom: "Google Chrome",
        famille: Famille::Chromium,
        base: Base::LocalAppData(&["Google", "Chrome", "User Data"]),
        exe: "chrome.exe",
        cle_strategies: Some(r"Google\Chrome"),
    },
    DefinitionNavigateur {
        id: "edge",
        nom: "Microsoft Edge",
        famille: Famille::Chromium,
        base: Base::LocalAppData(&["Microsoft", "Edge", "User Data"]),
        exe: "msedge.exe",
        cle_strategies: Some(r"Microsoft\Edge"),
    },
    DefinitionNavigateur {
        id: "brave",
        nom: "Brave",
        famille: Famille::Chromium,
        base: Base::LocalAppData(&["BraveSoftware", "Brave-Browser", "User Data"]),
        exe: "brave.exe",
        cle_strategies: Some(r"BraveSoftware\Brave"),
    },
    DefinitionNavigateur {
        id: "firefox",
        nom: "Mozilla Firefox",
        famille: Famille::Firefox,
        base: Base::AppData(&["Mozilla", "Firefox"]),
        exe: "firefox.exe",
        cle_strategies: None,
    },
];

impl DefinitionNavigateur {
    pub fn dossier_donnees(&self, env: &Environnement) -> Option<PathBuf> {
        let (racine, segments) = match self.base {
            Base::LocalAppData(s) => (env.local_app_data.as_ref()?, s),
            Base::AppData(s) => (env.app_data.as_ref()?, s),
        };
        Some(segments.iter().fold(racine.clone(), |p, s| p.join(s)))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profil {
    /// Nom du dossier (`Default`, `Profile 1`, `abcd.default-release`) :
    /// identifiant technique stable.
    pub id_dossier: String,
    pub dossier: PathBuf,
    /// Nom choisi par l'utilisateur ; peut être son vrai nom. Jamais
    /// journalisé.
    pub nom_affiche: String,
}

#[derive(Debug)]
pub struct NavigateurDetecte {
    pub def: &'static DefinitionNavigateur,
    pub dossier: PathBuf,
    /// `None` si le registre n'a pas pu être lu.
    pub installe: Option<bool>,
    pub profils: Vec<Profil>,
}

/// Le navigateur a-t-il une entrée `App Paths` (HKCU, HKLM 64 et 32 bits) ?
fn est_installe(
    def: &DefinitionNavigateur,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Option<bool> {
    let chemins = [
        (
            Ruche::Utilisateur,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
        ),
        (
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
        ),
        (
            Ruche::Machine,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths",
        ),
    ];
    let mut lecture_complete = true;
    for (ruche, base) in chemins {
        let cle = format!(r"{base}\{}", def.exe);
        match env.registre.valeur_texte(ruche, &cle, "") {
            Ok(Some(v)) if !v.trim().is_empty() => return Some(true),
            Ok(_) => {}
            Err(e) => {
                lecture_complete = false;
                avertissements.push(Avertissement::new(
                    codes::REGISTRE_ILLISIBLE,
                    None,
                    e.to_string(),
                ));
            }
        }
    }
    lecture_complete.then_some(false)
}

/// Dossiers que Chromium crée mais qui ne sont pas des profils d'utilisateur.
const DOSSIERS_NON_PROFILS: &[&str] = &["Guest Profile", "System Profile"];

/// Un sous-dossier de `User Data` ressemble-t-il à un profil Chromium ?
fn ressemble_a_un_profil_chromium(nom: &str, dossier: &Path) -> bool {
    !DOSSIERS_NON_PROFILS.contains(&nom)
        && (nom == "Default" || nom.starts_with("Profile "))
        && (dossier.join("Preferences").is_file() || dossier.join("Secure Preferences").is_file())
}

fn profils_chromium(
    dossier: &Path,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<Profil> {
    // Noms d'affichage depuis `Local State` ; s'il est absent ou corrompu, on
    // se rabat sur le parcours des dossiers (noms techniques).
    let chemin_ls = dossier.join("Local State");
    let noms = match fichiers::lire_json(&chemin_ls) {
        Ok(v) => local_state::noms_des_profils(&v),
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin_ls));
            Default::default()
        }
    };

    let sous = match fichiers::sous_dossiers(dossier) {
        Ok(s) => s,
        Err(p) => {
            if p != ProblemeFichier::Absent {
                avertissements.push(Avertissement::new(
                    codes::DOSSIER_ILLISIBLE,
                    Some(env.chemin_affiche(dossier)),
                    format!("{p:?}"),
                ));
            }
            return Vec::new();
        }
    };

    sous.into_iter()
        .filter(|(nom, chemin)| {
            // Un profil connu de Local State sans fichier de préférences est
            // gardé (il peut n'avoir jamais été ouvert) ; un dossier inconnu
            // doit ressembler à un profil.
            !DOSSIERS_NON_PROFILS.contains(&nom.as_str())
                && (noms.contains_key(nom) || ressemble_a_un_profil_chromium(nom, chemin))
        })
        .map(|(nom, chemin)| Profil {
            nom_affiche: noms
                .get(&nom)
                .filter(|n| !n.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| nom.clone()),
            id_dossier: nom,
            dossier: chemin,
        })
        .collect()
}

fn profils_firefox(
    dossier: &Path,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<Profil> {
    let chemin_ini = dossier.join("profiles.ini");
    let declares = match fichiers::lire_octets(&chemin_ini) {
        Ok(octets) => profils_firefox::analyser_profiles_ini(&String::from_utf8_lossy(&octets)),
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin_ini));
            Vec::new()
        }
    };

    let mut profils: Vec<Profil> = Vec::new();
    for d in declares {
        let chemin = if d.relatif {
            d.chemin
                .split(['/', '\\'])
                .filter(|s| !s.is_empty())
                .fold(dossier.to_path_buf(), |p, s| p.join(s))
        } else {
            PathBuf::from(&d.chemin)
        };
        if !chemin.is_dir() {
            avertissements.push(Avertissement::new(
                "profilIntrouvable",
                Some(env.chemin_affiche(&chemin)),
                "profil déclaré dans profiles.ini mais dossier absent",
            ));
            continue;
        }
        let id_dossier = chemin
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| d.chemin.clone());
        if profils.iter().any(|p| p.dossier == chemin) {
            continue;
        }
        profils.push(Profil {
            nom_affiche: if d.nom.trim().is_empty() {
                id_dossier.clone()
            } else {
                d.nom
            },
            id_dossier,
            dossier: chemin,
        });
    }

    // Repli : profiles.ini absent ou vide → dossiers sous `Profiles`.
    if profils.is_empty()
        && let Ok(sous) = fichiers::sous_dossiers(&dossier.join("Profiles"))
    {
        for (nom, chemin) in sous {
            profils.push(Profil {
                nom_affiche: nom.clone(),
                id_dossier: nom,
                dossier: chemin,
            });
        }
    }
    profils
}

/// Détecte les navigateurs du catalogue présents sur le poste.
pub fn detecter(
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<NavigateurDetecte> {
    CATALOGUE
        .iter()
        .filter_map(|def| {
            let dossier = def.dossier_donnees(env)?;
            if !dossier.is_dir() {
                tracing::debug!(navigateur = def.id, "absent");
                return None;
            }
            let profils = match def.famille {
                Famille::Chromium => profils_chromium(&dossier, env, avertissements),
                Famille::Firefox => profils_firefox(&dossier, env, avertissements),
            };
            let installe = est_installe(def, env, avertissements);
            tracing::info!(
                navigateur = def.id,
                profils = profils.len(),
                ?installe,
                "détecté"
            );
            Some(NavigateurDetecte {
                def,
                dossier,
                installe,
                profils,
            })
        })
        .collect()
}
