//! Inventaire des extensions d'un profil Chromium (VIG-11, EXT-03, EXT-04).
//!
//! Sources croisées, toutes en lecture seule :
//! - `Preferences` + `Secure Preferences` : état, origine, permissions
//!   accordées, chemin ;
//! - dossier `Extensions\<id>\<version>\manifest.json` : nom, version,
//!   permissions et hôtes déclarés ;
//! - stratégies du registre : extensions imposées.
//!
//! Les extensions internes du navigateur (`location` composant) sont exclues.
//! Tout fichier manquant ou corrompu donne un avertissement et une extension
//! listée avec des valeurs « inconnu », jamais un arrêt.

use std::collections::BTreeSet;
use std::path::{Component, Path, PathBuf};

use noyau::{Avertissement, Environnement, codes};
use serde_json::Value;

use super::preferences::{self, EtatActivation, Reglage, emplacement};
use super::strategies::est_id_extension;
use super::{locales, manifest, version};
use crate::fichiers::{self, ProblemeFichier};

/// Code d'avertissement propre au module.
pub const MANIFEST_INTROUVABLE: &str = "manifestIntrouvable";

pub use crate::source::Source;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionInventoriee {
    pub id: String,
    /// Nom résolu (`__MSG_…__` traduit) ; `None` si introuvable.
    pub nom: Option<String>,
    pub version: Option<String>,
    pub manifest_version: Option<i64>,
    /// `None` = manifest illisible : les permissions sont inconnues.
    pub permissions: Option<BTreeSet<String>>,
    pub hotes_declares: Option<BTreeSet<String>>,
    pub permissions_optionnelles: Option<BTreeSet<String>>,
    pub hotes_optionnels: Option<BTreeSet<String>>,
    pub hotes_accordes: Option<BTreeSet<String>>,
    /// `None` si l'extension n'apparaît pas dans les préférences.
    pub etat: Option<EtatActivation>,
    pub raisons_desactivation: BTreeSet<i64>,
    pub source: Source,
    /// Servie par la boutique, quel que soit le logiciel qui l'a ajoutée.
    pub depuis_store: bool,
    pub chemin: Option<PathBuf>,
    pub url_mise_a_jour: Option<String>,
    pub acces_sites_restreint: Option<bool>,
    /// Réglages du navigateur que l'extension impose (codes de
    /// `reglages_profil::reglage`), vide si elle est désactivée.
    pub impose: BTreeSet<&'static str>,
    /// Auteur déclaré par le manifest.
    pub auteur: Option<String>,
    /// Date de première installation, `AAAA-MM-JJ`, si le navigateur la donne.
    pub date_installation: Option<String>,
}

/// Mises à jour servies par les boutiques officielles.
const URLS_STORES: &[&str] = &[
    "https://clients2.google.com/service/update2/crx",
    "https://edge.microsoft.com/extensionwebstorebase/v1/crx",
    "https://extension-updates.opera.com/api/omaha/update/",
];

fn est_url_store(url: Option<&str>) -> bool {
    url.is_some_and(|u| URLS_STORES.contains(&u))
}

fn source(reglage: Option<&Reglage>, url_maj: Option<&str>, imposee: bool) -> Source {
    if imposee {
        return Source::Strategie;
    }
    let Some(r) = reglage else {
        return Source::Inconnue;
    };
    match r.location {
        Some(emplacement::INTERNE) => {
            if r.depuis_store != Some(false) || est_url_store(url_maj) {
                Source::Store
            } else {
                Source::Inconnue
            }
        }
        Some(
            emplacement::PREF_EXTERNE
            | emplacement::REGISTRE_EXTERNE
            | emplacement::PREF_EXTERNE_TELECHARGEMENT,
        ) => Source::Externe,
        Some(emplacement::NON_EMPAQUETEE | emplacement::LIGNE_DE_COMMANDE) => {
            Source::ModeDeveloppeur
        }
        Some(emplacement::STRATEGIE_TELECHARGEMENT | emplacement::STRATEGIE) => Source::Strategie,
        _ => Source::Inconnue,
    }
}

/// Chemin relatif sûr (aucun `..`, aucune racine) : il vient d'un fichier
/// de préférences, donc d'une source non fiable.
fn relatif_sur(chemin: &str) -> Option<PathBuf> {
    let p: PathBuf = chemin
        .split(['/', '\\'])
        .filter(|s| !s.is_empty())
        .collect();
    p.components()
        .all(|c| matches!(c, Component::Normal(_)))
        .then_some(p)
        .filter(|p| p.components().next().is_some())
}

/// Est-ce un chemin absolu Windows (`C:\…`, `\\serveur\…`) ou du système
/// courant ?
pub(crate) fn est_absolu(chemin: &str) -> bool {
    let b = chemin.as_bytes();
    Path::new(chemin).is_absolute()
        || chemin.starts_with(r"\\")
        || (b.len() >= 3
            && b[0].is_ascii_alphabetic()
            && b[1] == b':'
            && (b[2] == b'\\' || b[2] == b'/'))
}

/// Dossier de version le plus récent sous `Extensions\<id>`.
fn derniere_version(dossier_id: &Path) -> Option<PathBuf> {
    fichiers::sous_dossiers(dossier_id)
        .ok()?
        .into_iter()
        .max_by(|(a, _), (b, _)| version::comparer(a, b))
        .map(|(_, p)| p)
}

fn lire_preferences(
    dossier_profil: &Path,
    nom: &str,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Option<Value> {
    let chemin = dossier_profil.join(nom);
    match fichiers::lire_json(&chemin) {
        Ok(v) => Some(v),
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin));
            None
        }
    }
}

/// `Preferences` et `Secure Preferences` d'un profil (un fichier
/// illisible donne un avertissement et `None`).
pub fn lire_les_preferences(
    dossier_profil: &Path,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> (Option<Value>, Option<Value>) {
    (
        lire_preferences(dossier_profil, "Preferences", env, avertissements),
        lire_preferences(dossier_profil, "Secure Preferences", env, avertissements),
    )
}

/// Inventorie les extensions d'un profil.
pub fn inventorier_profil(
    dossier_profil: &Path,
    ids_strategie: &BTreeSet<String>,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<ExtensionInventoriee> {
    let (prefs, securisees) = lire_les_preferences(dossier_profil, env, avertissements);
    inventorier_avec(
        dossier_profil,
        prefs.as_ref(),
        securisees.as_ref(),
        ids_strategie,
        env,
        avertissements,
    )
}

/// Comme [`inventorier_profil`], avec les préférences déjà lues (le module
/// s'en sert aussi pour les réglages du profil).
pub fn inventorier_avec(
    dossier_profil: &Path,
    prefs: Option<&Value>,
    securisees: Option<&Value>,
    ids_strategie: &BTreeSet<String>,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> Vec<ExtensionInventoriee> {
    let reglages = preferences::fusionner(prefs, securisees);

    let dossier_extensions = dossier_profil.join("Extensions");
    let sur_disque: BTreeSet<String> = match fichiers::sous_dossiers(&dossier_extensions) {
        Ok(s) => s
            .into_iter()
            .map(|(nom, _)| nom)
            .filter(|n| est_id_extension(n))
            .collect(),
        Err(ProblemeFichier::Absent) => BTreeSet::new(),
        Err(p) => {
            avertissements.push(Avertissement::new(
                codes::DOSSIER_ILLISIBLE,
                Some(env.chemin_affiche(&dossier_extensions)),
                format!("{p:?}"),
            ));
            BTreeSet::new()
        }
    };

    let ids: BTreeSet<&String> = reglages
        .keys()
        .filter(|id| est_id_extension(id))
        .chain(sur_disque.iter())
        .collect();

    let mut res = Vec::new();
    for id in ids {
        let reglage = reglages.get(id).map(preferences::analyser);
        if matches!(
            reglage.as_ref().and_then(|r| r.location),
            Some(emplacement::COMPOSANT | emplacement::COMPOSANT_EXTERNE)
        ) {
            continue;
        }

        // Emplacement de l'extension sur disque.
        let chemin = match reglage.as_ref().and_then(|r| r.chemin.as_deref()) {
            Some(c) if est_absolu(c) => Some(PathBuf::from(c)),
            Some(c) => match relatif_sur(c) {
                Some(rel) => Some(dossier_extensions.join(rel)),
                None => {
                    avertissements.push(Avertissement::new(
                        codes::FORMAT_INATTENDU,
                        None,
                        format!("chemin d'extension refusé pour {id}"),
                    ));
                    None
                }
            },
            None => derniere_version(&dossier_extensions.join(id)),
        };

        // Entrée résiduelle des préférences (ni emplacement, ni chemin, ni
        // fichiers) : ce n'est pas une extension installée.
        if let Some(r) = &reglage
            && r.location.is_none()
            && chemin.is_none()
            && r.manifest.is_none()
            && !sur_disque.contains(id)
        {
            continue;
        }

        // Manifest : sur disque, à défaut recopié dans les préférences.
        // Un manifest présent mais corrompu est déjà signalé : on n'ajoute
        // « introuvable » que s'il manque vraiment.
        let mut deja_signale = false;
        let manifest_json = match &chemin {
            Some(dossier) => {
                let fichier = dossier.join("manifest.json");
                match fichiers::lire_json(&fichier) {
                    Ok(v) => Some(v),
                    Err(ProblemeFichier::Absent) => None,
                    Err(p) => {
                        avertissements.extend(p.avertissement(env, &fichier));
                        deja_signale = true;
                        None
                    }
                }
            }
            None => None,
        }
        .or_else(|| reglage.as_ref().and_then(|r| r.manifest.clone()));

        let m = manifest_json.as_ref().map(manifest::analyser);
        if manifest_json.is_none() && !deja_signale {
            avertissements.push(Avertissement::new(
                MANIFEST_INTROUVABLE,
                chemin.as_deref().map(|c| env.chemin_affiche(c)),
                format!("manifest absent ou illisible pour {id}"),
            ));
        }

        let nom = m.as_ref().and_then(|m| m.nom.as_deref()).and_then(|brut| {
            let dossier = chemin.as_deref().unwrap_or(Path::new(""));
            let r = locales::resoudre(
                brut,
                dossier,
                m.as_ref().and_then(|m| m.default_locale.as_deref()),
            );
            for (fichier, p) in &r.problemes {
                avertissements.extend(p.avertissement(env, fichier));
            }
            r.nom
        });

        let url_mise_a_jour = m.as_ref().and_then(|m| m.url_mise_a_jour.clone());
        let etat = reglage.as_ref().map(|r| r.etat);
        let impose = if etat == Some(EtatActivation::Desactivee) {
            BTreeSet::new()
        } else {
            crate::reglages_profil::imposes_par_extension(manifest_json.as_ref(), reglages.get(id))
        };
        res.push(ExtensionInventoriee {
            id: id.clone(),
            nom,
            version: m.as_ref().and_then(|m| m.version.clone()),
            manifest_version: m.as_ref().and_then(|m| m.manifest_version),
            permissions: m.as_ref().map(|m| m.permissions.clone()),
            hotes_declares: m.as_ref().map(|m| m.hotes.clone()),
            permissions_optionnelles: m.as_ref().map(|m| m.permissions_optionnelles.clone()),
            hotes_optionnels: m.as_ref().map(|m| m.hotes_optionnels.clone()),
            hotes_accordes: reglage.as_ref().and_then(|r| r.hotes_accordes.clone()),
            etat,
            raisons_desactivation: reglage
                .as_ref()
                .map(|r| r.raisons_desactivation.clone())
                .unwrap_or_default(),
            source: source(
                reglage.as_ref(),
                url_mise_a_jour.as_deref(),
                ids_strategie.contains(id),
            ),
            depuis_store: reglage
                .as_ref()
                .is_some_and(|r| r.depuis_store == Some(true))
                || est_url_store(url_mise_a_jour.as_deref()),
            chemin,
            url_mise_a_jour,
            acces_sites_restreint: reglage.as_ref().and_then(|r| r.acces_sites_restreint),
            impose,
            auteur: m.as_ref().and_then(|m| m.auteur.clone()),
            date_installation: reglages
                .get(id)
                .and_then(|r| r.get("first_install_time"))
                .and_then(serde_json::Value::as_str)
                .and_then(noyau::date_iso_chromium),
        });
    }
    res
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chemins_relatifs_surs() {
        assert_eq!(
            relatif_sur("abc/1.0_0"),
            Some(PathBuf::from("abc").join("1.0_0"))
        );
        assert_eq!(
            relatif_sur(r"abc\1.0_0"),
            Some(PathBuf::from("abc").join("1.0_0"))
        );
        assert_eq!(relatif_sur("../../Windows"), None);
        assert_eq!(relatif_sur(""), None);
    }

    #[test]
    fn chemins_absolus() {
        assert!(est_absolu(r"C:\dev\ext"));
        assert!(est_absolu("D:/ext"));
        assert!(est_absolu(r"\\serveur\partage"));
        assert!(!est_absolu("abc/1.0"));
    }

    #[test]
    fn sources() {
        let r = |location: i64, depuis_store: Option<bool>| Reglage {
            location: Some(location),
            chemin: None,
            etat: EtatActivation::Activee,
            raisons_desactivation: BTreeSet::new(),
            depuis_store,
            hotes_accordes: None,
            permissions_accordees: None,
            acces_sites_restreint: None,
            manifest: None,
        };
        assert_eq!(source(Some(&r(1, Some(true))), None, false), Source::Store);
        assert_eq!(source(Some(&r(1, None)), None, false), Source::Store);
        assert_eq!(
            source(Some(&r(1, Some(false))), None, false),
            Source::Inconnue
        );
        assert_eq!(
            source(Some(&r(1, Some(false))), Some(URLS_STORES[1]), false),
            Source::Store
        );
        assert_eq!(
            source(Some(&r(4, None)), None, false),
            Source::ModeDeveloppeur
        );
        assert_eq!(source(Some(&r(7, None)), None, false), Source::Strategie);
        assert_eq!(source(Some(&r(3, None)), None, false), Source::Externe);
        assert_eq!(
            source(Some(&r(1, Some(true))), None, true),
            Source::Strategie
        );
        assert_eq!(source(None, None, false), Source::Inconnue);
    }
}
