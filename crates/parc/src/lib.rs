//! Mode parc (cahier 3.3, 3.4) : un dossier de rapports partagé (local,
//! réseau, OneDrive ou SharePoint synchronisé) choisi par l'utilisateur.
//!
//! Rôle :
//! - [`deposer`] écrit le rapport JSON d'un poste dans le dossier, sous un
//!   nom fixe par poste (`diwall-poste-<id>.json`) : chaque dépôt remplace
//!   le précédent, le dossier ne grossit pas d'une analyse à l'autre ;
//! - [`lister`] lit les rapports du dossier et garde, par poste, le plus
//!   récent ;
//! - [`referentiel`] lit et construit le référentiel commun.
//!
//! Invariants : tout fichier du dossier est une **entrée non fiable**
//! (taille bornée, validation stricte par `rapport_export::html::lire`) ;
//! un fichier illisible est compté, jamais bloquant ; seuls des fichiers
//! `diwall-*` du dossier lui-même sont lus (pas de sous-dossier).
//!
//! Ce qu'elle ne fait PAS : aucun accès réseau (le dossier est un chemin
//! du système de fichiers), aucune suppression dans le dossier partagé,
//! aucune dépendance à Tauri.

pub mod referentiel;
#[cfg(test)]
mod tests;

use std::path::Path;

use rapport_export::{RapportExport, ResumeRapport};
use serde::Serialize;
use store::{CheminRelatif, Store};

/// Fichiers lus au plus par [`lister`] (au-delà : comptés comme ignorés).
pub const FICHIERS_MAX: usize = 500;
/// Taille maximale d'un rapport (celle du HTML, schéma §7).
pub const TAILLE_MAX: u64 = 16 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ErreurParc {
    /// Dossier introuvable ou illisible.
    #[error("dossier de rapports illisible : {0}")]
    Dossier(String),
    /// Écriture refusée (droits, disque plein, synchronisation…).
    #[error("dépôt impossible : {0}")]
    Ecriture(String),
    /// Rapport ou référentiel non sérialisable (ne doit pas arriver).
    #[error("rapport invalide : {0}")]
    Rapport(String),
}

/// Nom du fichier déposé par un poste : fixe, pour que chaque dépôt
/// remplace le précédent. L'identifiant est validé (16 hexa) avant.
pub fn nom_depot(poste_id: &str) -> Option<String> {
    rapport_export::poste::valide(poste_id).then(|| format!("diwall-poste-{poste_id}.json"))
}

/// Dépose le rapport (JSON seul, schéma §2) dans `dossier`, de façon
/// atomique. Renvoie le nom du fichier écrit.
pub fn deposer(dossier: &Path, rapport: &RapportExport) -> Result<String, ErreurParc> {
    let nom = nom_depot(&rapport.poste.id)
        .ok_or_else(|| ErreurParc::Rapport("identifiant de poste invalide".into()))?;
    let json = rapport_export::json(rapport).map_err(|e| ErreurParc::Rapport(e.to_string()))?;
    let chemin = CheminRelatif::new(&nom).map_err(|e| ErreurParc::Ecriture(e.to_string()))?;
    if !dossier.is_dir() {
        return Err(ErreurParc::Dossier("introuvable".into()));
    }
    Store::new(dossier)
        .ecrire(&chemin, json.as_bytes())
        .map_err(|e| ErreurParc::Ecriture(e.to_string()))?;
    Ok(nom)
}

/// Un poste du parc : son rapport le plus récent.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct PosteParc {
    pub id: String,
    /// Nom du PC (absent si le rapport est masqué).
    pub nom: Option<String>,
    /// Nom donné par l'aidant (3.1).
    pub libelle: Option<String>,
    /// Date de génération du rapport le plus récent.
    pub derniere_unix_ms: f64,
    pub resume: ResumeRapport,
    /// Fichier du rapport le plus récent (nom seul, dans le dossier).
    pub fichier: String,
    pub version_application: String,
    /// Plusieurs rapports de cet identifiant portent des noms de PC
    /// différents : PC clonés sans `sysprep` (schéma §4.2). Signalé, pas
    /// fusionné en silence.
    pub conflit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ListeParc {
    pub postes: Vec<PosteParc>,
    /// Fichiers `diwall-*` qui ne sont pas des rapports valides.
    pub illisibles: Vec<String>,
    /// Rapports créés par une version plus récente de Diwall.
    pub plus_recents: u32,
    /// Fichiers au-delà de [`FICHIERS_MAX`], non lus.
    pub ignores: u32,
}

/// Le fichier peut-il être un rapport ? `diwall-*.json` ou `.html`, hors
/// référentiel commun.
pub fn est_candidat(nom: &str) -> bool {
    let n = nom.to_ascii_lowercase();
    n.starts_with("diwall-")
        && n != referentiel::FICHIER
        && (n.ends_with(".json") || n.ends_with(".html") || n.ends_with(".htm"))
}

/// Lit un rapport du dossier, désigné par son nom seul (confiné).
pub fn lire_rapport(
    dossier: &Path,
    fichier: &str,
) -> Result<RapportExport, rapport_export::html::RefusLecture> {
    use rapport_export::html::RefusLecture;
    if !est_candidat(fichier) {
        return Err(RefusLecture::PasUnRapport);
    }
    let chemin = CheminRelatif::new(fichier).map_err(|_| RefusLecture::PasUnRapport)?;
    if chemin.as_path().components().count() != 1 {
        return Err(RefusLecture::PasUnRapport);
    }
    let octets = match Store::new(dossier).lire(&chemin, TAILLE_MAX) {
        Ok(Some(o)) => o,
        Ok(None) => return Err(RefusLecture::Invalide("fichier absent".into())),
        Err(store::ErreurStore::TropVolumineux { .. }) => return Err(RefusLecture::TropGrand),
        Err(e) => return Err(RefusLecture::Invalide(e.to_string())),
    };
    let texte = String::from_utf8(octets).map_err(|_| RefusLecture::PasUnRapport)?;
    rapport_export::html::lire(&texte)
}

/// Lit un rapport choisi ou déposé par l'utilisateur (3.2), n'importe où :
/// extension `.html`, `.htm` ou `.json`, taille bornée, validation stricte.
pub fn lire_chemin(chemin: &Path) -> Result<RapportExport, rapport_export::html::RefusLecture> {
    use rapport_export::html::RefusLecture;
    use std::io::Read;
    let extension_ok = chemin
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| {
            ["html", "htm", "json"]
                .iter()
                .any(|x| e.eq_ignore_ascii_case(x))
        });
    if !extension_ok {
        return Err(RefusLecture::PasUnRapport);
    }
    let fichier =
        std::fs::File::open(chemin).map_err(|e| RefusLecture::Invalide(e.kind().to_string()))?;
    let mut octets = Vec::new();
    fichier
        .take(TAILLE_MAX + 1)
        .read_to_end(&mut octets)
        .map_err(|e| RefusLecture::Invalide(e.kind().to_string()))?;
    if u64::try_from(octets.len()).unwrap_or(u64::MAX) > TAILLE_MAX {
        return Err(RefusLecture::TropGrand);
    }
    let texte = String::from_utf8(octets).map_err(|_| RefusLecture::PasUnRapport)?;
    rapport_export::html::lire(&texte)
}

/// Lit le référentiel commun du dossier : `Ok(None)` s'il n'existe pas.
pub fn lire_referentiel(
    dossier: &Path,
) -> Result<Option<referentiel::ReferentielLu>, referentiel::RefusReferentiel> {
    use referentiel::RefusReferentiel;
    let chemin = CheminRelatif::new(referentiel::FICHIER)
        .map_err(|e| RefusReferentiel::Invalide(e.to_string()))?;
    match Store::new(dossier).lire(&chemin, referentiel::TAILLE_MAX) {
        Ok(None) => Ok(None),
        Ok(Some(o)) => referentiel::lire(&o).map(Some),
        Err(store::ErreurStore::TropVolumineux { .. }) => Err(RefusReferentiel::TropGrand),
        Err(e) => Err(RefusReferentiel::Invalide(e.to_string())),
    }
}

/// Écrit le référentiel commun dans le dossier (remplace l'existant) et
/// renvoie son empreinte.
pub fn ecrire_referentiel(
    dossier: &Path,
    r: &referentiel::Referentiel,
) -> Result<String, ErreurParc> {
    if !dossier.is_dir() {
        return Err(ErreurParc::Dossier("introuvable".into()));
    }
    let json = referentiel::json(r)?;
    let chemin = CheminRelatif::new(referentiel::FICHIER)
        .map_err(|e| ErreurParc::Ecriture(e.to_string()))?;
    Store::new(dossier)
        .ecrire(&chemin, json.as_bytes())
        .map_err(|e| ErreurParc::Ecriture(e.to_string()))?;
    Ok(referentiel::empreinte_fichier(json.as_bytes()))
}

/// Liste les postes du dossier : par identifiant, le rapport le plus
/// récent. Triés par libellé, nom puis identifiant.
pub fn lister(dossier: &Path) -> Result<ListeParc, ErreurParc> {
    if !dossier.is_dir() {
        return Err(ErreurParc::Dossier("introuvable".into()));
    }
    let noms = Store::new(dossier)
        .lister_racine()
        .map_err(|e| ErreurParc::Dossier(e.to_string()))?;
    let candidats: Vec<String> = noms.into_iter().filter(|n| est_candidat(n)).collect();
    let mut liste = ListeParc {
        ignores: u32::try_from(candidats.len().saturating_sub(FICHIERS_MAX)).unwrap_or(u32::MAX),
        ..ListeParc::default()
    };
    // id → (poste retenu, noms de PC vus)
    let mut par_id: std::collections::BTreeMap<String, (PosteParc, Vec<String>)> =
        std::collections::BTreeMap::new();
    for fichier in candidats.into_iter().take(FICHIERS_MAX) {
        let rapport = match lire_rapport(dossier, &fichier) {
            Ok(r) => r,
            Err(rapport_export::html::RefusLecture::VersionPlusRecente(_)) => {
                liste.plus_recents += 1;
                continue;
            }
            Err(_) => {
                liste.illisibles.push(fichier);
                continue;
            }
        };
        if !rapport_export::poste::valide(&rapport.poste.id) {
            liste.illisibles.push(fichier);
            continue;
        }
        let poste = PosteParc {
            id: rapport.poste.id.clone(),
            nom: rapport.poste.nom.clone(),
            libelle: rapport.poste.libelle.clone(),
            derniere_unix_ms: rapport.genere_le_unix_ms,
            resume: rapport.resume.clone(),
            fichier,
            version_application: rapport.application.version.clone(),
            conflit: false,
        };
        match par_id.get_mut(&poste.id) {
            None => {
                let noms = poste.nom.iter().cloned().collect();
                par_id.insert(poste.id.clone(), (poste, noms));
            }
            Some((retenu, noms)) => {
                if let Some(n) = &poste.nom
                    && !noms.iter().any(|x| x.eq_ignore_ascii_case(n))
                {
                    noms.push(n.clone());
                }
                if poste.derniere_unix_ms > retenu.derniere_unix_ms {
                    *retenu = poste;
                }
            }
        }
    }
    liste.postes = par_id
        .into_values()
        .map(|(mut p, noms)| {
            p.conflit = noms.len() > 1;
            p
        })
        .collect();
    liste.postes.sort_by_key(|p| {
        (
            p.libelle
                .clone()
                .or(p.nom.clone())
                .map(|s| s.to_lowercase()),
            p.id.clone(),
        )
    });
    Ok(liste)
}
