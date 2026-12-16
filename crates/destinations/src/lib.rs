//! « M'y emmener » et vérification ciblée (cahier 1.2).
//!
//! Deux fonctions pures :
//! - [`destination`] : l'écran Windows qui permet d'agir sur un élément
//!   (Paramètres, Sécurité Windows, console de gestion…). La liste est
//!   **fermée** : chaque destination correspond à une cible fixe écrite ici
//!   ([`Destination::cible`]), jamais à un chemin ou une URL venant des
//!   données analysées.
//! - [`constater`] : ce qui a changé pour un élément entre l'analyse où il
//!   a été signalé et une nouvelle lecture de son module.
//!
//! Cette crate ne lance rien et ne lit rien sur le système : `src-tauri`
//! ouvre la cible (via le shell de Windows) et relance le module. Les pages
//! d'extensions des navigateurs restent gérées par `extensions::retrait`.

use noyau::{Element, Genre, Valeur, Verdict};
use serde::{Deserialize, Serialize};

/// Écran à ouvrir. Le front en tire le libellé du bouton et les étapes
/// (`emmener.<destination>.etapeN`), affichées dans tous les cas : elles
/// servent aussi de chemin pas à pas si l'ouverture échoue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Destination {
    /// Page des extensions du navigateur (flux de retrait existant).
    PageExtensions,
    /// Paramètres du navigateur (page d'accueil, moteur, notifications) :
    /// Windows ne sait pas les ouvrir, étapes seulement.
    ParametresNavigateur,
    /// Paramètres > Applications > Démarrage.
    ApplicationsDemarrage,
    /// Planificateur de tâches.
    PlanificateurTaches,
    /// Paramètres > Applications > Applications installées.
    ApplicationsInstallees,
    /// Console Services.
    Services,
    /// Paramètres > Windows Update.
    WindowsUpdate,
    /// Sécurité Windows > Protection contre les virus et menaces >
    /// Gérer les paramètres (protection en temps réel, exclusions).
    ParametresAntivirus,
    /// Sécurité Windows > Pare-feu et protection du réseau.
    PareFeu,
    /// Paramètres > Comptes > Autres utilisateurs.
    Comptes,
    /// Paramètres > Réseau et Internet > Proxy.
    Proxy,
    /// Panneau « Connexions réseau » (serveurs DNS de chaque carte).
    ConnexionsReseau,
    /// Dossier qui contient le fichier hosts.
    DossierHosts,
    /// Gestionnaire de certificats de l'utilisateur.
    Certificats,
    /// Propriétés du raccourci (clic droit) : étapes seulement.
    ProprietesRaccourci,
    /// Dossier Téléchargements : étapes seulement.
    DossierTelechargements,
    /// Aucun écran ne s'ouvre directement : étapes seulement.
    EtapesSeulement,
}

/// Ce que `src-tauri` doit ouvrir, par le shell de Windows (qui choisit le
/// programme associé et gère l'élévation des consoles).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cible {
    /// URI d'un écran de Windows (`ms-settings:`, `windowsdefender:`).
    Uri(&'static str),
    /// Fichier ou dossier, relatif à `%windir%`.
    SousWindows(&'static str),
}

impl Destination {
    pub fn cible(self) -> Option<Cible> {
        Some(match self {
            Self::PageExtensions
            | Self::ParametresNavigateur
            | Self::ProprietesRaccourci
            | Self::DossierTelechargements
            | Self::EtapesSeulement => {
                return None;
            }
            Self::ApplicationsDemarrage => Cible::Uri("ms-settings:startupapps"),
            Self::ApplicationsInstallees => Cible::Uri("ms-settings:appsfeatures"),
            Self::WindowsUpdate => Cible::Uri("ms-settings:windowsupdate"),
            Self::Proxy => Cible::Uri("ms-settings:network-proxy"),
            Self::ParametresAntivirus => Cible::Uri("windowsdefender://threatsettings"),
            Self::PareFeu => Cible::Uri("windowsdefender://network"),
            Self::Comptes => Cible::Uri("ms-settings:otherusers"),
            Self::PlanificateurTaches => Cible::SousWindows(r"System32\taskschd.msc"),
            Self::Services => Cible::SousWindows(r"System32\services.msc"),
            Self::ConnexionsReseau => Cible::SousWindows(r"System32\ncpa.cpl"),
            Self::Certificats => Cible::SousWindows(r"System32\certmgr.msc"),
            Self::DossierHosts => Cible::SousWindows(r"System32\drivers\etc"),
        })
    }
}

/// Préfixes de clé (voir `noyau::Genre`), pour retrouver l'identifiant
/// d'un réglage sans dépendre de son libellé.
const PREFIXE_REGLAGE: &str = "reglage:";

/// Écran où agir sur l'élément, ou `None` pour un élément qui n'en a pas
/// (conteneurs : navigateur, profil, emplacement de démarrage).
pub fn destination(e: &Element) -> Option<Destination> {
    Some(match e.genre {
        Genre::Navigateur | Genre::ProfilNavigateur | Genre::EmplacementDemarrage => return None,
        Genre::ExtensionChromium | Genre::ExtensionFirefox => Destination::PageExtensions,
        Genre::EntreeDemarrage => Destination::ApplicationsDemarrage,
        Genre::TachePlanifiee => Destination::PlanificateurTaches,
        Genre::VersionWindows => Destination::WindowsUpdate,
        Genre::OutilAccesDistance => acces_distance(e),
        Genre::ReglageSysteme => reglage(e.cle.as_str().strip_prefix(PREFIXE_REGLAGE)?),
        Genre::ProgrammeInstalle => Destination::ApplicationsInstallees,
        Genre::Service => Destination::Services,
        Genre::CompteWindows => Destination::Comptes,
        Genre::ReglagesNavigateur => Destination::ParametresNavigateur,
        Genre::RaccourciNavigateur => Destination::ProprietesRaccourci,
        Genre::FichierTelecharge => Destination::DossierTelechargements,
    })
}

/// Un outil installé se désinstalle depuis les Applications ; un service
/// seul s'arrête depuis la console Services ; une copie portable se
/// supprime à la main (étapes).
fn acces_distance(e: &Element) -> Destination {
    let sources = match e.attributs.get("sources") {
        Some(Valeur::Ensemble(s)) => s.clone(),
        _ => Default::default(),
    };
    if sources.contains("programmeInstalle") {
        Destination::ApplicationsInstallees
    } else if sources.contains("service") {
        Destination::Services
    } else {
        Destination::EtapesSeulement
    }
}

fn reglage(id: &str) -> Destination {
    match id {
        "defender" | "exclusionsDefender" => Destination::ParametresAntivirus,
        "proxy" => Destination::Proxy,
        "pareFeu" => Destination::PareFeu,
        "dns" => Destination::ConnexionsReseau,
        "hosts" => Destination::DossierHosts,
        "certificatsRacine" => Destination::Certificats,
        // Pages imposées par stratégie : réglage propre à chaque navigateur.
        _ => Destination::EtapesSeulement,
    }
}

/// Résultat de la vérification ciblée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Constat {
    /// L'élément n'est plus trouvé.
    Retire,
    /// Toujours présent, mais jugé OK désormais (réglage rétabli…).
    Resolu,
    /// Toujours présent et toujours signalé, mais quelque chose a changé
    /// (extension désactivée, autre valeur…).
    Modifie,
    /// Rien n'a changé.
    ToujoursPresent,
    /// Le module n'a pas pu être relu : on ne conclut pas.
    NonVerifiable,
}

/// Compare l'élément tel qu'il a été signalé à sa nouvelle lecture.
/// `relu_complet` : le module a été relu sans échec ni annulation (sinon
/// une absence ne prouve rien).
pub fn constater(avant: &Element, apres: Option<&Element>, relu_complet: bool) -> Constat {
    match apres {
        None if relu_complet => Constat::Retire,
        None => Constat::NonVerifiable,
        Some(a) if a.verdict == Verdict::Ok && avant.verdict != Verdict::Ok => Constat::Resolu,
        Some(a) if a.verdict != avant.verdict || suivis(a) != suivis(avant) => Constat::Modifie,
        Some(_) => Constat::ToujoursPresent,
    }
}

/// Attributs suivis, dans l'ordre stable de la `BTreeMap`.
fn suivis(e: &Element) -> Vec<(&String, &Valeur)> {
    e.attributs
        .iter()
        .filter(|(n, _)| e.attributs_suivis.contains(*n))
        .collect()
}

#[cfg(test)]
mod tests;
