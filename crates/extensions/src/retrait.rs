//! Retrait guidé d'une extension (VIG-14) : logique pure.
//!
//! Diwall ne retire jamais une extension lui-même (on n'écrit pas dans les
//! préférences du navigateur, EXT-08). Il ouvre le bon navigateur sur le bon
//! profil en lui demandant la page des extensions (Chrome l'ignore), puis vérifie au scan suivant si
//! l'extension a disparu.
//!
//! Ce module :
//! - retrouve la cible (navigateur, profil, identifiant) à partir de la seule
//!   clé de l'élément et du dernier rapport : aucun chemin, aucun argument
//!   libre ne vient de l'interface ;
//! - construit les arguments du navigateur à partir de valeurs **validées** ;
//! - lit le chemin de l'exe du navigateur dans `App Paths` (lecture seule) ;
//! - compare les retraits demandés au nouveau rapport.
//!
//! Ce qu'il ne fait PAS : lancer le processus (c'est la couche Tauri, sans
//! shell, sur action explicite de l'utilisateur).

use std::path::{Path, PathBuf};

use noyau::{CleElement, Element, Environnement, Genre, Rapport, Ruche, Statut};
use serde::{Deserialize, Serialize};

use crate::chromium::strategies::est_id_extension;
use crate::module::{ID_MODULE, attr};
use crate::navigateurs::{CATALOGUE, DefinitionNavigateur, Famille};

/// Pourquoi la page des extensions ne peut pas être ouverte.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurRetrait {
    #[error("élément inconnu dans le dernier rapport")]
    ElementInconnu,
    #[error("cet élément n'est pas une extension")]
    PasUneExtension,
    #[error("navigateur ou profil de l'extension introuvable dans le rapport")]
    ContexteIncomplet,
    #[error("valeur refusée : {0}")]
    ValeurRefusee(&'static str),
}

/// Ce qu'il faut ouvrir, avec des valeurs déjà validées.
#[derive(Debug, Clone)]
pub enum CibleRetrait {
    Chromium {
        navigateur: &'static DefinitionNavigateur,
        /// Nom du dossier du profil (`Default`, `Profile 1`).
        dossier_profil: String,
        id: String,
        /// Nom affiché du profil, pour les instructions.
        profil_affiche: String,
    },
    Firefox {
        navigateur: &'static DefinitionNavigateur,
        profil_affiche: String,
    },
}

impl PartialEq for CibleRetrait {
    fn eq(&self, autre: &Self) -> bool {
        self.navigateur().id == autre.navigateur().id && self.arguments() == autre.arguments()
    }
}

impl CibleRetrait {
    pub fn navigateur(&self) -> &'static DefinitionNavigateur {
        match self {
            CibleRetrait::Chromium { navigateur, .. }
            | CibleRetrait::Firefox { navigateur, .. } => navigateur,
        }
    }

    /// Arguments passés à l'exe du navigateur (un argument par élément, sans
    /// shell : aucune interprétation de guillemets ni de métacaractères).
    ///
    /// Firefox : seulement `about:addons`. `-P <profil>` alors que Firefox
    /// est déjà ouvert sur un autre profil affiche une erreur « Firefox est
    /// déjà ouvert » ; on ouvre donc la page dans l'instance courante et les
    /// instructions indiquent le profil concerné.
    pub fn arguments(&self) -> Vec<String> {
        match self {
            CibleRetrait::Chromium {
                navigateur,
                dossier_profil,
                id,
                ..
            } => vec![
                format!("--profile-directory={dossier_profil}"),
                format!("{}://extensions/?id={id}", schema_page(navigateur)),
            ],
            CibleRetrait::Firefox { .. } => vec!["about:addons".to_owned()],
        }
    }
}

/// Schéma des pages internes : chaque navigateur Chromium a le sien
/// (`chrome://` est aussi accepté par Edge et Brave, mais leur propre schéma
/// évite une redirection).
fn schema_page(def: &DefinitionNavigateur) -> &'static str {
    match def.id {
        "edge" | "edge-beta" | "edge-dev" | "edge-canary" => "edge",
        "brave" | "brave-beta" | "brave-nightly" => "brave",
        "vivaldi" => "vivaldi",
        "opera" | "opera-gx" => "opera",
        _ => "chrome",
    }
}

/// Dossier de profil Chromium acceptable comme argument : non vide, court,
/// sans séparateur, sans `..`, sans guillemet ni caractère de contrôle, et
/// ne commençant pas par `-` (ne peut pas être pris pour une option).
pub fn dossier_profil_valide(nom: &str) -> bool {
    !nom.is_empty()
        && nom.len() <= 64
        && !nom.starts_with('-')
        && !nom.contains("..")
        && !nom
            .chars()
            .any(|c| matches!(c, '\\' | '/' | ':' | '"' | '%') || c.is_control())
}

fn element<'a>(rapport: &'a Rapport, cle: &str) -> Option<&'a Element> {
    rapport
        .modules
        .iter()
        .filter(|m| m.module == ID_MODULE)
        .flat_map(|m| m.elements.iter())
        .find(|e| e.cle.as_str() == cle)
}

fn element_par_cle<'a>(rapport: &'a Rapport, cle: &CleElement) -> Option<&'a Element> {
    element(rapport, cle.as_str())
}

/// Retrouve la cible d'un retrait à partir de la clé d'un élément du rapport.
pub fn cible(rapport: &Rapport, cle: &str) -> Result<CibleRetrait, ErreurRetrait> {
    let ext = element(rapport, cle).ok_or(ErreurRetrait::ElementInconnu)?;
    if !matches!(
        ext.genre,
        Genre::ExtensionChromium | Genre::ExtensionFirefox
    ) {
        return Err(ErreurRetrait::PasUneExtension);
    }
    let profil = ext
        .parent
        .as_ref()
        .and_then(|p| element_par_cle(rapport, p))
        .filter(|p| p.genre == Genre::ProfilNavigateur)
        .ok_or(ErreurRetrait::ContexteIncomplet)?;
    let nav_cle = profil
        .parent
        .as_ref()
        .ok_or(ErreurRetrait::ContexteIncomplet)?;
    let navigateur = CATALOGUE
        .iter()
        .find(|d| CleElement::nouvelle(Genre::Navigateur, &[d.id]) == *nav_cle)
        .ok_or(ErreurRetrait::ContexteIncomplet)?;
    let profil_affiche = profil.libelle.clone();
    match (navigateur.famille, ext.genre) {
        (Famille::Chromium, Genre::ExtensionChromium) => {
            let id = ext
                .texte(attr::ID)
                .ok_or(ErreurRetrait::ContexteIncomplet)?;
            if !est_id_extension(id) {
                return Err(ErreurRetrait::ValeurRefusee("identifiant d'extension"));
            }
            let dossier = profil
                .texte(attr::DOSSIER_PROFIL)
                .ok_or(ErreurRetrait::ContexteIncomplet)?;
            if !dossier_profil_valide(dossier) {
                return Err(ErreurRetrait::ValeurRefusee("dossier de profil"));
            }
            Ok(CibleRetrait::Chromium {
                navigateur,
                dossier_profil: dossier.to_owned(),
                id: id.to_owned(),
                profil_affiche,
            })
        }
        (Famille::Firefox, Genre::ExtensionFirefox) => Ok(CibleRetrait::Firefox {
            navigateur,
            profil_affiche,
        }),
        _ => Err(ErreurRetrait::ContexteIncomplet),
    }
}

/// Chemin de l'exe du navigateur d'après `App Paths` (HKCU, puis HKLM 64 et
/// 32 bits). Valeur par défaut de la clé, guillemets retirés. Refusé si le
/// chemin n'est pas absolu ou ne se termine pas par le nom d'exe attendu
/// (une valeur inattendue ne lance rien).
pub fn chemin_exe(def: &DefinitionNavigateur, env: &Environnement) -> Option<PathBuf> {
    let bases = [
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
    let exe = def.exe?;
    bases.iter().find_map(|(ruche, base)| {
        let valeur = env
            .registre
            .valeur_texte(*ruche, &format!(r"{base}\{exe}"), "")
            .ok()
            .flatten()?;
        exe_acceptable(&valeur, exe)
    })
}

/// Valeur `App Paths` acceptable comme exe à lancer.
pub fn exe_acceptable(valeur: &str, exe: &str) -> Option<PathBuf> {
    let v = valeur.trim().trim_matches('"').trim();
    let absolu = {
        let o = v.as_bytes();
        o.len() >= 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && matches!(o[2], b'\\' | b'/')
    } || Path::new(v).is_absolute();
    let nom_ok = v
        .rsplit(['\\', '/'])
        .next()
        .is_some_and(|n| n.eq_ignore_ascii_case(exe));
    (absolu && nom_ok && !v.contains('"')).then(|| PathBuf::from(v))
}

/// Retrait demandé par l'utilisateur, gardé jusqu'à vérification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RetraitDemande {
    pub cle: String,
    /// Nom de l'extension au moment de la demande (elle peut avoir disparu
    /// du rapport suivant).
    pub libelle: String,
    /// Navigateur et profil, pour l'affichage.
    pub lieu: String,
    pub demande_unix_ms: f64,
}

/// Résultat de la vérification des retraits demandés après une analyse.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct VerificationRetraits {
    /// Extensions qui ont bien disparu.
    pub retirees: Vec<RetraitDemande>,
    /// Extensions toujours présentes : rappel.
    pub toujours_presentes: Vec<RetraitDemande>,
    /// Module en échec, partiel ou annulé : on ne conclut pas.
    pub non_verifiees: Vec<RetraitDemande>,
}

impl VerificationRetraits {
    /// Demandes à garder pour la prochaine vérification.
    pub fn a_garder(&self) -> Vec<RetraitDemande> {
        self.toujours_presentes
            .iter()
            .chain(&self.non_verifiees)
            .cloned()
            .collect()
    }
}

/// Compare les retraits demandés au nouveau rapport. Une disparition n'est
/// conclue que si le module Extensions est **complet** : une lecture
/// partielle ne doit pas annoncer « retirée » à tort.
pub fn verifier(demandes: &[RetraitDemande], rapport: &Rapport) -> VerificationRetraits {
    let module = rapport.modules.iter().find(|m| m.module == ID_MODULE);
    let complet = module.is_some_and(|m| m.statut == Statut::Complet);
    let mut v = VerificationRetraits::default();
    for d in demandes {
        let present = element(rapport, &d.cle).is_some();
        if present {
            v.toujours_presentes.push(d.clone());
        } else if complet {
            v.retirees.push(d.clone());
        } else {
            v.non_verifiees.push(d.clone());
        }
    }
    v
}

/// Ajoute une demande (une seule par clé, la plus récente gagne) et borne la
/// liste pour qu'un fichier anormal ne grossisse pas indéfiniment.
pub fn ajouter(mut demandes: Vec<RetraitDemande>, d: RetraitDemande) -> Vec<RetraitDemande> {
    const MAX: usize = 200;
    demandes.retain(|x| x.cle != d.cle);
    demandes.push(d);
    if demandes.len() > MAX {
        let surplus = demandes.len() - MAX;
        demandes.drain(..surplus);
    }
    demandes
}

/// Libellé « Navigateur · profil » d'une cible.
pub fn lieu(c: &CibleRetrait) -> String {
    let profil = match c {
        CibleRetrait::Chromium { profil_affiche, .. }
        | CibleRetrait::Firefox { profil_affiche, .. } => profil_affiche,
    };
    format!("{} · {profil}", c.navigateur().nom)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use noyau::{RegistreMemoire, ResultatModule, VERSION_FORMAT};
    use std::sync::Arc;

    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";

    fn rapport(statut: Statut, avec_ext: bool, dossier: &str) -> Rapport {
        let nav = Element::nouveau(
            CleElement::nouvelle(Genre::Navigateur, &["edge"]),
            Genre::Navigateur,
            "Microsoft Edge",
        );
        let prof = Element::nouveau(
            CleElement::nouvelle(Genre::ProfilNavigateur, &["edge", dossier]),
            Genre::ProfilNavigateur,
            "Travail",
        )
        .avec_parent(&nav.cle)
        .attribut(attr::DOSSIER_PROFIL, dossier);
        let ext = Element::nouveau(
            CleElement::nouvelle(Genre::ExtensionChromium, &["edge", dossier, ID]),
            Genre::ExtensionChromium,
            "Coupons",
        )
        .avec_parent(&prof.cle)
        .attribut(attr::ID, ID);
        let ff = Element::nouveau(
            CleElement::nouvelle(Genre::Navigateur, &["firefox"]),
            Genre::Navigateur,
            "Mozilla Firefox",
        );
        let fp = Element::nouveau(
            CleElement::nouvelle(Genre::ProfilNavigateur, &["firefox", "x.default"]),
            Genre::ProfilNavigateur,
            "default",
        )
        .avec_parent(&ff.cle);
        let fe = Element::nouveau(
            CleElement::nouvelle(Genre::ExtensionFirefox, &["firefox", "x.default", "u@b"]),
            Genre::ExtensionFirefox,
            "uBlock",
        )
        .avec_parent(&fp.cle);
        let mut elements = vec![nav, prof, ff, fp.clone(), fe];
        if avec_ext {
            elements.push(ext);
        }
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: ID_MODULE.into(),
                statut,
                elements,
                avertissements: Vec::new(),
                duree_ms: 0,
            }],
        }
    }

    fn cle_ext(dossier: &str) -> String {
        CleElement::nouvelle(Genre::ExtensionChromium, &["edge", dossier, ID])
            .as_str()
            .to_owned()
    }

    #[test]
    fn cible_chromium_et_arguments() {
        let r = rapport(Statut::Complet, true, "Profile 1");
        let c = cible(&r, &cle_ext("Profile 1")).unwrap();
        assert_eq!(
            c.arguments(),
            vec![
                "--profile-directory=Profile 1".to_owned(),
                format!("edge://extensions/?id={ID}")
            ]
        );
        assert_eq!(lieu(&c), "Microsoft Edge · Travail");
    }

    #[test]
    fn cible_firefox_sans_profil_en_argument() {
        let r = rapport(Statut::Complet, true, "Default");
        let cle = CleElement::nouvelle(Genre::ExtensionFirefox, &["firefox", "x.default", "u@b"]);
        let c = cible(&r, cle.as_str()).unwrap();
        assert_eq!(c.arguments(), vec!["about:addons".to_owned()]);
    }

    #[test]
    fn refus() {
        let r = rapport(Statut::Complet, true, "Default");
        assert_eq!(cible(&r, "inconnue"), Err(ErreurRetrait::ElementInconnu));
        let nav = CleElement::nouvelle(Genre::Navigateur, &["edge"]);
        assert_eq!(cible(&r, nav.as_str()), Err(ErreurRetrait::PasUneExtension));
        // Dossier de profil piégé (option ou séparateur) : refusé.
        for piege in ["--load-extension=x", "..", "a\\b", "a\"b"] {
            let r = rapport(Statut::Complet, true, piege);
            assert!(
                matches!(
                    cible(&r, &cle_ext(piege)),
                    Err(ErreurRetrait::ValeurRefusee(_))
                ),
                "{piege}"
            );
        }
    }

    #[test]
    fn validation_du_dossier_de_profil() {
        assert!(dossier_profil_valide("Default") && dossier_profil_valide("Profile 12"));
        for mauvais in ["", "-x", "a/b", "a\\b", "..", "C:x", "a\nb", "%TEMP%"] {
            assert!(!dossier_profil_valide(mauvais), "{mauvais:?}");
        }
    }

    #[test]
    fn exe_depuis_app_paths() {
        let def = CATALOGUE.iter().find(|d| d.id == "chrome").unwrap();
        let reg = RegistreMemoire::new().avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\chrome.exe",
            "",
            r#""C:\Program Files\Google\Chrome\Application\chrome.exe""#,
        );
        let env = Environnement::sous_racine(Path::new("/r"), Arc::new(reg));
        assert_eq!(
            chemin_exe(def, &env),
            Some(PathBuf::from(
                r"C:\Program Files\Google\Chrome\Application\chrome.exe"
            ))
        );
        assert_eq!(exe_acceptable(r"C:\x\autre.exe", "chrome.exe"), None);
        assert_eq!(exe_acceptable("chrome.exe", "chrome.exe"), None);
        let vide = Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()));
        assert_eq!(chemin_exe(def, &vide), None);
    }

    fn demande(cle: &str) -> RetraitDemande {
        RetraitDemande {
            cle: cle.into(),
            libelle: "Coupons".into(),
            lieu: "Edge · Travail".into(),
            demande_unix_ms: 1.0,
        }
    }

    #[test]
    fn verification_au_scan_suivant() {
        let d = vec![demande(&cle_ext("Default"))];
        let v = verifier(&d, &rapport(Statut::Complet, false, "Default"));
        assert_eq!(v.retirees.len(), 1);
        assert!(v.a_garder().is_empty());
        let v = verifier(&d, &rapport(Statut::Complet, true, "Default"));
        assert_eq!(v.toujours_presentes.len(), 1);
        assert_eq!(v.a_garder().len(), 1);
        // Lecture partielle : on ne conclut pas.
        let v = verifier(&d, &rapport(Statut::Partiel, false, "Default"));
        assert_eq!(v.non_verifiees.len(), 1);
        assert_eq!(v.a_garder().len(), 1);
    }

    #[test]
    fn ajout_sans_doublon_et_borne() {
        let mut l = Vec::new();
        for i in 0..250 {
            l = ajouter(l, demande(&format!("k{}", i % 220)));
        }
        assert_eq!(l.len(), 200);
        let l = ajouter(vec![demande("a"), demande("b")], demande("a"));
        assert_eq!(
            l.iter().map(|d| d.cle.as_str()).collect::<Vec<_>>(),
            ["b", "a"]
        );
    }
}
