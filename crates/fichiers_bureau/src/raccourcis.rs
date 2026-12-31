//! Raccourcis de navigateur détournés (cahier, lot 2.4).
//!
//! Un logiciel publicitaire ajoute une adresse à la fin de la cible du
//! raccourci « Google Chrome » (la page s'ouvre à chaque lancement, quels
//! que soient les réglages du navigateur), ou une option qui charge une
//! extension ou ouvre le navigateur au pilotage à distance. Seuls les
//! raccourcis qui lancent un navigateur, ou qui en portent le nom, sont
//! listés : les autres ne concernent pas ce contrôle.

use std::path::{Path, PathBuf};

use demarrage::ligne_commande::{developper, nom_fichier, vers_chemin};
use demarrage::lnk;
use noyau::{
    Avertissement, CleElement, Contexte, Element, Environnement, ErreurModule, Genre, Module,
    Motif, Ruche, SortieModule, Valeur, Verdict, codes,
};

pub const ID_MODULE: &str = "raccourcis";

pub mod attr {
    /// Code de l'emplacement (`code.emplacementRaccourci.*`).
    pub const EMPLACEMENT: &str = "emplacementRaccourci";
    pub const CIBLE: &str = "cible";
    pub const ARGUMENTS: &str = "arguments";
}

pub mod motifs {
    pub const ADRESSE: &str = "raccourciAdresse";
    pub const OPTION: &str = "raccourciOption";
    pub const SCRIPT: &str = "raccourciScript";
}

/// Programmes des navigateurs (et lanceurs d'applications web).
const NAVIGATEURS: &[&str] = &[
    "chrome.exe",
    "chrome_proxy.exe",
    "msedge.exe",
    "msedge_proxy.exe",
    "firefox.exe",
    "private_browsing.exe",
    "brave.exe",
    "brave_proxy.exe",
    "opera.exe",
    "vivaldi.exe",
    "iexplore.exe",
    "chromium.exe",
];

/// Noms de navigateurs dans le nom d'un raccourci.
const NOMS: &[&str] = &[
    "chrome",
    "edge",
    "firefox",
    "brave",
    "opera",
    "vivaldi",
    "internet explorer",
];

/// Cibles qui exécutent un script : un raccourci « navigateur » qui en
/// lance une est détourné.
const LANCEURS: &[&str] = &[
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "wscript.exe",
    "cscript.exe",
    "mshta.exe",
    "rundll32.exe",
];
const EXTENSIONS_SCRIPT: &[&str] = &["bat", "cmd", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta"];

/// Options qui changent ce que charge le navigateur, ou l'ouvrent au
/// pilotage par un autre programme.
const OPTIONS: &[&str] = &[
    "--load-extension",
    "--remote-debugging-port",
    "--remote-debugging-pipe",
    "--proxy-server",
    "--proxy-pac-url",
    "--host-resolver-rules",
    "--disable-web-security",
    "--disable-extensions-except",
    "-start-debugger-server",
];

/// Emplacements lus : (code, profondeur).
#[derive(Debug, Clone)]
struct Emplacement {
    code: &'static str,
    dossier: PathBuf,
    profondeur: usize,
}

fn emplacements(env: &Environnement, avert: &mut Vec<Avertissement>) -> Vec<Emplacement> {
    let mut res = Vec::new();
    let mut ajouter = |code, dossier: Option<PathBuf>, profondeur| {
        if let Some(dossier) = dossier {
            res.push(Emplacement {
                code,
                dossier,
                profondeur,
            });
        }
    };
    ajouter(
        "bureau",
        crate::dossier_utilisateur(env, "Desktop", "Desktop", avert),
        1,
    );
    ajouter("bureauCommun", bureau_commun(env, avert), 1);
    let menu = ["Microsoft", "Windows", "Start Menu", "Programs"];
    let sous = |base: &Option<PathBuf>, parties: &[&str]| {
        base.as_ref()
            .map(|b| parties.iter().fold(b.clone(), |p, s| p.join(s)))
    };
    ajouter("menuDemarrer", sous(&env.app_data, &menu), 3);
    ajouter(
        "menuDemarrerCommun",
        sous(&env.systeme.program_data, &menu),
        3,
    );
    ajouter(
        "barreDesTaches",
        sous(
            &env.app_data,
            &[
                "Microsoft",
                "Internet Explorer",
                "Quick Launch",
                "User Pinned",
                "TaskBar",
            ],
        ),
        1,
    );
    res
}

/// Bureau public : `Common Desktop` (machine), sinon `<profils>\Public\Desktop`.
fn bureau_commun(env: &Environnement, avert: &mut Vec<Avertissement>) -> Option<PathBuf> {
    let cle = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\Shell Folders";
    match env
        .registre
        .valeur_texte(Ruche::Machine, cle, "Common Desktop")
    {
        Ok(Some(v)) if !v.trim().is_empty() => {
            return Some(vers_chemin(&developper(v.trim(), env)));
        }
        Ok(_) => {}
        Err(e) => avert.push(Avertissement::new(
            e.code(Ruche::Machine),
            Some(format!(r"HKLM\{cle}")),
            e.to_string(),
        )),
    }
    env.profil_utilisateur
        .as_ref()
        .and_then(|p| p.parent())
        .map(|p| p.join("Public").join("Desktop"))
}

/// Arguments présentables : chaque adresse sans sa requête.
pub fn arguments_nettoyes(arguments: &str) -> String {
    arguments
        .split_whitespace()
        .map(|mot| {
            if mot.contains("://") {
                let guillemets = mot.starts_with('"');
                let net = crate::sans_requete(mot.trim_matches('"'));
                if guillemets {
                    format!("\"{net}\"")
                } else {
                    net
                }
            } else {
                mot.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Motifs d'un raccourci de navigateur d'après ses arguments.
pub fn motifs_arguments(arguments: &str) -> Vec<Motif> {
    let bas = arguments.to_ascii_lowercase();
    let mut res = Vec::new();
    let adresse = bas.split_whitespace().any(|m| {
        let m = m.trim_matches('"');
        m.starts_with("http://") || m.starts_with("https://") || m.starts_with("www.")
    });
    if adresse {
        res.push(Motif {
            code: motifs::ADRESSE.to_owned(),
            source: None,
        });
    }
    let options: Vec<&str> = OPTIONS
        .iter()
        .copied()
        .filter(|o| {
            bas.split_whitespace()
                .any(|m| m == *o || m.starts_with(&format!("{o}=")))
        })
        .collect();
    if !options.is_empty() {
        res.push(Motif {
            code: motifs::OPTION.to_owned(),
            source: Some(options.join(", ")),
        });
    }
    res
}

fn est_script(cible: &Path) -> bool {
    let nom = nom_fichier(cible).unwrap_or_default();
    LANCEURS.contains(&nom.as_str())
        || nom
            .rsplit_once('.')
            .is_some_and(|(_, ext)| EXTENSIONS_SCRIPT.contains(&ext))
}

fn nomme_navigateur(nom_raccourci: &str) -> bool {
    let n = nom_raccourci.to_lowercase();
    NOMS.iter().any(|x| n.contains(x))
}

#[derive(Debug, Default, Clone)]
pub struct ModuleRaccourcis;

struct Lu {
    cible: Option<PathBuf>,
    arguments: String,
}

fn lire(fichier: &Path, env: &Environnement, avert: &mut Vec<Avertissement>) -> Option<Lu> {
    let affiche = || Some(env.chemin_affiche(fichier));
    let octets = match std::fs::metadata(fichier) {
        Ok(m) if m.len() > 1024 * 1024 => {
            avert.push(Avertissement::new(
                codes::FORMAT_INATTENDU,
                affiche(),
                "raccourci trop volumineux",
            ));
            return None;
        }
        Ok(_) => match std::fs::read(fichier) {
            Ok(o) => o,
            Err(e) => {
                avert.push(Avertissement::new(
                    env.code_lecture(fichier, &e, codes::FICHIER_ILLISIBLE),
                    affiche(),
                    e.kind().to_string(),
                ));
                return None;
            }
        },
        Err(e) => {
            avert.push(Avertissement::new(
                env.code_lecture(fichier, &e, codes::FICHIER_ILLISIBLE),
                affiche(),
                e.kind().to_string(),
            ));
            return None;
        }
    };
    let Some(r) = lnk::lire(&octets) else {
        avert.push(Avertissement::new(
            codes::FORMAT_INATTENDU,
            affiche(),
            "raccourci illisible",
        ));
        return None;
    };
    let cible = r.cible.map(|c| {
        let c = developper(&c, env);
        if r.cible_relative {
            fichier
                .parent()
                .map(|d| d.join(vers_chemin(&c)))
                .unwrap_or_else(|| vers_chemin(&c))
        } else {
            vers_chemin(&c)
        }
    });
    Some(Lu {
        cible,
        arguments: r.arguments.unwrap_or_default().trim().to_owned(),
    })
}

/// Élément d'un raccourci, ou `None` s'il ne concerne pas un navigateur.
fn decrire(
    emplacement: &Emplacement,
    fichier: &Path,
    lu: &Lu,
    env: &Environnement,
) -> Option<Element> {
    let nom = fichier
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let programme = lu.cible.as_deref().and_then(nom_fichier);
    let lance_navigateur = programme
        .as_deref()
        .is_some_and(|p| NAVIGATEURS.contains(&p));
    if !lance_navigateur && !nomme_navigateur(&nom) {
        return None;
    }
    // Un segment de clé par niveau de dossier (un « / » dans un segment
    // serait échappé).
    let mut segments: Vec<String> = vec![emplacement.code.to_owned()];
    segments.extend(
        fichier
            .strip_prefix(&emplacement.dossier)
            .unwrap_or(fichier)
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase()),
    );
    let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
    let cle = CleElement::nouvelle(Genre::RaccourciNavigateur, &segments);
    let mut e = Element::nouveau(cle, Genre::RaccourciNavigateur, nom)
        .attribut(attr::EMPLACEMENT, emplacement.code)
        .attribut_suivi(
            attr::CIBLE,
            lu.cible
                .as_deref()
                .map(|c| Valeur::Texte(env.chemin_affiche(c)))
                .unwrap_or(Valeur::Inconnu),
        )
        .attribut_suivi(attr::ARGUMENTS, arguments_nettoyes(&lu.arguments));
    if lance_navigateur {
        e.motifs = motifs_arguments(&lu.arguments);
    } else if lu.cible.as_deref().is_some_and(est_script) {
        e.motifs.push(Motif {
            code: motifs::SCRIPT.to_owned(),
            source: programme,
        });
    } else if lu.cible.is_none() {
        // Raccourci vers une application du Store, ou cible illisible.
        e.verdict = Verdict::NonEvalue;
        return Some(e);
    } else {
        // Porte un nom de navigateur sans en lancer un ni lancer de
        // script (désinstalleur, outil de l'éditeur…) : hors sujet.
        return None;
    }
    e.verdict = if e.motifs.is_empty() {
        Verdict::Ok
    } else {
        Verdict::AVerifier
    };
    Some(e)
}

impl Module for ModuleRaccourcis {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let env = &ctx.env;
        let mut sortie = SortieModule::default();
        let mut avert = Vec::new();
        for emplacement in emplacements(env, &mut avert) {
            if ctx.annulation.est_annulee() {
                break;
            }
            let Some(liste) = crate::fichiers(
                &emplacement.dossier,
                emplacement.profondeur,
                2_000,
                env,
                &mut avert,
            ) else {
                continue;
            };
            for fichier in liste {
                let est_lnk = fichier
                    .extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("lnk"));
                if !est_lnk {
                    continue;
                }
                if let Some(lu) = lire(&fichier, env, &mut avert)
                    && let Some(e) = decrire(&emplacement, &fichier, &lu, env)
                {
                    sortie.elements.push(e);
                }
            }
        }
        // Un même raccourci peut figurer deux fois (bureau redirigé vers le
        // bureau public…) : clés uniques.
        sortie.elements.sort_by(|a, b| a.cle.cmp(&b.cle));
        sortie.elements.dedup_by(|a, b| a.cle == b.cle);
        tracing::info!(raccourcis = sortie.elements.len(), "raccourcis analysés");
        sortie.avertissements = avert;
        Ok(sortie)
    }
}
