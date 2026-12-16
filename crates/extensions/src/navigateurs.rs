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
    /// Application du Microsoft Store : premier dossier de
    /// `%LOCALAPPDATA%\Packages` dont le nom commence par `prefixe` (le
    /// suffixe est un hachage de l'éditeur), puis `suite`.
    PaquetStore {
        prefixe: &'static str,
        suite: &'static [&'static str],
    },
}

#[derive(Debug)]
pub struct DefinitionNavigateur {
    /// Identifiant technique stable (clés d'éléments, historique).
    pub id: &'static str,
    pub nom: &'static str,
    pub famille: Famille,
    pub base: Base,
    /// Nom de l'exe cherché sous `App Paths`. `None` quand la clé
    /// n'identifie pas ce navigateur à coup sûr (les versions Beta, Dev et
    /// Canary partagent `chrome.exe` ou `msedge.exe` avec la version
    /// stable) : « installé » est alors inconnu et Diwall ne lance pas le
    /// navigateur pour un retrait, il donne seulement les étapes.
    pub exe: Option<&'static str>,
    /// Clé des stratégies sous `SOFTWARE\Policies\` (Chromium seulement).
    pub cle_strategies: Option<&'static str>,
    /// Le dossier de données est lui-même le profil (Opera), sans
    /// sous-dossier `Default` ni `Profile N`.
    pub profil_a_la_racine: bool,
}

/// Définition d'un navigateur Chromium courant.
const fn chromium(
    id: &'static str,
    nom: &'static str,
    base: Base,
    exe: Option<&'static str>,
    cle_strategies: Option<&'static str>,
) -> DefinitionNavigateur {
    DefinitionNavigateur {
        id,
        nom,
        famille: Famille::Chromium,
        base,
        exe,
        cle_strategies,
        profil_a_la_racine: false,
    }
}

/// Navigateurs pris en charge. Les quatre premiers ont toutes les
/// fonctions (ouverture de la page des extensions, blocage pour les trois
/// Chromium) ; les suivants sont analysés de la même façon, mais le
/// retrait se fait en suivant les étapes affichées.
pub const CATALOGUE: &[DefinitionNavigateur] = &[
    chromium(
        "chrome",
        "Google Chrome",
        Base::LocalAppData(&["Google", "Chrome", "User Data"]),
        Some("chrome.exe"),
        Some(r"Google\Chrome"),
    ),
    chromium(
        "edge",
        "Microsoft Edge",
        Base::LocalAppData(&["Microsoft", "Edge", "User Data"]),
        Some("msedge.exe"),
        Some(r"Microsoft\Edge"),
    ),
    chromium(
        "brave",
        "Brave",
        Base::LocalAppData(&["BraveSoftware", "Brave-Browser", "User Data"]),
        Some("brave.exe"),
        Some(r"BraveSoftware\Brave"),
    ),
    DefinitionNavigateur {
        id: "firefox",
        nom: "Mozilla Firefox",
        famille: Famille::Firefox,
        base: Base::AppData(&["Mozilla", "Firefox"]),
        exe: Some("firefox.exe"),
        cle_strategies: None,
        profil_a_la_racine: false,
    },
    // Versions de test : mêmes stratégies que la version stable.
    chromium(
        "chrome-beta",
        "Google Chrome Beta",
        Base::LocalAppData(&["Google", "Chrome Beta", "User Data"]),
        None,
        Some(r"Google\Chrome"),
    ),
    chromium(
        "chrome-dev",
        "Google Chrome Dev",
        Base::LocalAppData(&["Google", "Chrome Dev", "User Data"]),
        None,
        Some(r"Google\Chrome"),
    ),
    chromium(
        "chrome-canary",
        "Google Chrome Canary",
        Base::LocalAppData(&["Google", "Chrome SxS", "User Data"]),
        None,
        Some(r"Google\Chrome"),
    ),
    chromium(
        "edge-beta",
        "Microsoft Edge Beta",
        Base::LocalAppData(&["Microsoft", "Edge Beta", "User Data"]),
        None,
        Some(r"Microsoft\Edge"),
    ),
    chromium(
        "edge-dev",
        "Microsoft Edge Dev",
        Base::LocalAppData(&["Microsoft", "Edge Dev", "User Data"]),
        None,
        Some(r"Microsoft\Edge"),
    ),
    chromium(
        "edge-canary",
        "Microsoft Edge Canary",
        Base::LocalAppData(&["Microsoft", "Edge SxS", "User Data"]),
        None,
        Some(r"Microsoft\Edge"),
    ),
    chromium(
        "brave-beta",
        "Brave Beta",
        Base::LocalAppData(&["BraveSoftware", "Brave-Browser-Beta", "User Data"]),
        None,
        Some(r"BraveSoftware\Brave"),
    ),
    chromium(
        "brave-nightly",
        "Brave Nightly",
        Base::LocalAppData(&["BraveSoftware", "Brave-Browser-Nightly", "User Data"]),
        None,
        Some(r"BraveSoftware\Brave"),
    ),
    chromium(
        "vivaldi",
        "Vivaldi",
        Base::LocalAppData(&["Vivaldi", "User Data"]),
        None,
        None,
    ),
    DefinitionNavigateur {
        id: "opera",
        nom: "Opera",
        famille: Famille::Chromium,
        base: Base::AppData(&["Opera Software", "Opera Stable"]),
        exe: None,
        cle_strategies: None,
        profil_a_la_racine: true,
    },
    DefinitionNavigateur {
        id: "opera-gx",
        nom: "Opera GX",
        famille: Famille::Chromium,
        base: Base::AppData(&["Opera Software", "Opera GX Stable"]),
        exe: None,
        cle_strategies: None,
        profil_a_la_racine: true,
    },
    DefinitionNavigateur {
        id: "firefox-store",
        nom: "Mozilla Firefox (Microsoft Store)",
        famille: Famille::Firefox,
        base: Base::PaquetStore {
            prefixe: "Mozilla.Firefox_",
            suite: &["LocalCache", "Roaming", "Mozilla", "Firefox"],
        },
        exe: None,
        cle_strategies: None,
        profil_a_la_racine: false,
    },
];

/// Identifiant du profil quand le dossier de données est le profil.
pub const PROFIL_RACINE: &str = "Default";

impl DefinitionNavigateur {
    pub fn dossier_donnees(&self, env: &Environnement) -> Option<PathBuf> {
        let (racine, segments) = match self.base {
            Base::LocalAppData(s) => (env.local_app_data.clone()?, s),
            Base::AppData(s) => (env.app_data.clone()?, s),
            Base::PaquetStore { prefixe, suite } => {
                let paquets = env.local_app_data.as_ref()?.join("Packages");
                // Plusieurs dossiers ne devraient pas coexister ; on prend
                // le premier par ordre alphabétique pour rester déterministe.
                let mut noms: Vec<_> = fichiers::sous_dossiers(&paquets)
                    .ok()?
                    .into_iter()
                    .filter(|(nom, _)| nom.starts_with(prefixe))
                    .collect();
                noms.sort();
                (noms.into_iter().next()?.1, suite)
            }
        };
        Some(segments.iter().fold(racine, |p, s| p.join(s)))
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
    let exe = def.exe?;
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
        let cle = format!(r"{base}\{exe}");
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
    def: &DefinitionNavigateur,
    dossier: &Path,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<Profil> {
    // Opera : le dossier de données est le profil. Les versions récentes
    // peuvent aussi créer des sous-profils ; on prend alors ceux-ci.
    if def.profil_a_la_racine {
        let sous = profils_user_data(dossier, env, avertissements);
        if !sous.is_empty() {
            return sous;
        }
        let a_des_preferences =
            dossier.join("Preferences").is_file() || dossier.join("Secure Preferences").is_file();
        return if a_des_preferences {
            vec![Profil {
                id_dossier: PROFIL_RACINE.to_owned(),
                dossier: dossier.to_path_buf(),
                nom_affiche: def.nom.to_owned(),
            }]
        } else {
            Vec::new()
        };
    }
    profils_user_data(dossier, env, avertissements)
}

/// Profils d'un dossier `User Data` (Chrome, Edge, Brave…).
fn profils_user_data(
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
                Famille::Chromium => profils_chromium(def, &dossier, env, avertissements),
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::Arc;

    use noyau::RegistreMemoire;

    use super::*;

    fn ecrire(chemin: &Path, contenu: &str) {
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        std::fs::write(chemin, contenu).unwrap();
    }

    fn detecter_sous(racine: &Path) -> (Vec<NavigateurDetecte>, Vec<Avertissement>) {
        let env = Environnement::sous_racine(racine, Arc::new(RegistreMemoire::default()));
        let mut avertissements = Vec::new();
        (detecter(&env, &mut avertissements), avertissements)
    }

    #[test]
    fn identifiants_uniques() {
        let mut ids: Vec<_> = CATALOGUE.iter().map(|d| d.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), CATALOGUE.len());
    }

    #[test]
    fn versions_de_test_vivaldi_opera_et_firefox_du_store() {
        let t = tempfile::tempdir().unwrap();
        let r = t.path();
        let local = r.join("LocalAppData");
        ecrire(
            &local.join(r"Google/Chrome SxS/User Data/Default/Preferences"),
            "{}",
        );
        ecrire(
            &local.join(r"Microsoft/Edge Beta/User Data/Profile 1/Preferences"),
            "{}",
        );
        ecrire(&local.join(r"Vivaldi/User Data/Default/Preferences"), "{}");
        ecrire(
            &r.join(r"AppData/Opera Software/Opera Stable/Preferences"),
            "{}",
        );
        // Opera GX récent : sous-profil `Default`.
        ecrire(
            &r.join(r"AppData/Opera Software/Opera GX Stable/Default/Preferences"),
            "{}",
        );
        let ff = local
            .join(r"Packages/Mozilla.Firefox_n80bbvh6b1yt2/LocalCache/Roaming/Mozilla/Firefox");
        ecrire(
            &ff.join("profiles.ini"),
            "[Profile0]\nName=default\nIsRelative=1\nPath=Profiles/abcd.default\n",
        );
        std::fs::create_dir_all(ff.join("Profiles/abcd.default")).unwrap();
        // Un autre paquet du Store n'est pas pris pour Firefox.
        std::fs::create_dir_all(local.join("Packages/Mozilla.Thunderbird_x")).unwrap();

        let (navs, avertissements) = detecter_sous(r);
        assert!(avertissements.is_empty(), "{avertissements:?}");
        let resume: Vec<(&str, Vec<&str>, Option<bool>)> = navs
            .iter()
            .map(|n| {
                (
                    n.def.id,
                    n.profils.iter().map(|p| p.id_dossier.as_str()).collect(),
                    n.installe,
                )
            })
            .collect();
        assert_eq!(
            resume,
            vec![
                ("chrome-canary", vec!["Default"], None),
                ("edge-beta", vec!["Profile 1"], None),
                ("vivaldi", vec!["Default"], None),
                ("opera", vec![PROFIL_RACINE], None),
                ("opera-gx", vec!["Default"], None),
                ("firefox-store", vec!["abcd.default"], None),
            ]
        );
        let opera = navs.iter().find(|n| n.def.id == "opera").unwrap();
        assert_eq!(
            opera.profils[0].dossier,
            r.join(r"AppData/Opera Software/Opera Stable")
        );
        assert_eq!(opera.profils[0].nom_affiche, "Opera");
    }

    #[test]
    fn opera_sans_preferences_n_a_pas_de_profil() {
        let t = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(t.path().join(r"AppData/Opera Software/Opera Stable/Cache"))
            .unwrap();
        let (navs, _) = detecter_sous(t.path());
        assert_eq!(navs.len(), 1);
        assert!(navs[0].profils.is_empty());
    }
}
