//! Référentiel commun (cahier 3.4) : fichier JSON du dossier de rapports
//! qui liste les éléments acceptés pour tous les postes et les outils
//! d'accès à distance autorisés.
//!
//! Sécurité (écart noté dans le cahier) : toute personne pouvant écrire
//! dans le dossier partagé pourrait « autoriser » un outil sur tout le
//! parc. D'où :
//! - le référentiel ne s'applique sur un poste qu'après confirmation
//!   locale de son **empreinte** (SHA-256 du fichier) : une modification
//!   le désactive jusqu'à nouvelle confirmation ;
//! - il ne fait taire que des éléments « À vérifier », **jamais** un
//!   élément « À retirer » ;
//! - un élément accepté doit avoir exactement les attributs suivis vus à
//!   l'acceptation (même empreinte que les approbations, VIG-53) ; un
//!   outil d'accès à distance est autorisé par son identifiant du
//!   catalogue (son chemin diffère d'un poste à l'autre). Un outil absent
//!   du référentiel reste « À vérifier ».

use std::collections::BTreeSet;

use historique::approbations::{Approbation, empreinte};
use noyau::{CleElement, Genre, Rapport, Verdict};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Nom du fichier dans le dossier de rapports.
pub const FICHIER: &str = "diwall-referentiel.json";
/// Valeur constante du champ `schema`.
pub const SCHEMA: &str = "diwall.referentiel";
pub const SCHEMA_VERSION: u32 = 1;
/// Taille maximale du fichier.
pub const TAILLE_MAX: u64 = 1024 * 1024;
/// Entrées au plus, par liste.
pub const ENTREES_MAX: usize = 5000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Referentiel {
    pub schema: String,
    pub schema_version: u32,
    pub cree_le_unix_ms: f64,
    /// Version de Diwall qui l'a écrit.
    pub application: String,
    pub acceptes: Vec<AccepteCommun>,
    /// Identifiants du catalogue des outils d'accès à distance
    /// (`anydesk`, `teamviewer`…).
    pub acces_distance_autorises: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct AccepteCommun {
    pub cle: CleElement,
    pub empreinte: String,
    /// Libellé, pour la revue avant confirmation.
    pub libelle: Option<String>,
}

/// Référentiel lu, avec l'empreinte du fichier.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ReferentielLu {
    pub referentiel: Referentiel,
    /// SHA-256 du fichier, en hexadécimal.
    pub empreinte: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusReferentiel {
    TropGrand,
    VersionPlusRecente(u32),
    Invalide(String),
}

impl std::fmt::Display for RefusReferentiel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TropGrand => f.write_str("référentiel trop volumineux"),
            Self::VersionPlusRecente(v) => write!(f, "référentiel de version {v}"),
            Self::Invalide(e) => write!(f, "référentiel invalide : {e}"),
        }
    }
}

/// SHA-256 hexadécimal.
pub fn empreinte_fichier(octets: &[u8]) -> String {
    Sha256::digest(octets)
        .iter()
        .map(|o| format!("{o:02x}"))
        .collect()
}

/// Identifiant d'outil acceptable : court, minuscules, chiffres, `-_.`.
fn id_outil_valide(id: &str) -> bool {
    (1..=64).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "-_.".contains(c))
}

/// Lit un référentiel (entrée non fiable : taille, schéma, entrées).
pub fn lire(octets: &[u8]) -> Result<ReferentielLu, RefusReferentiel> {
    if u64::try_from(octets.len()).unwrap_or(u64::MAX) > TAILLE_MAX {
        return Err(RefusReferentiel::TropGrand);
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Entete {
        schema: String,
        schema_version: u32,
    }
    let entete: Entete =
        serde_json::from_slice(octets).map_err(|e| RefusReferentiel::Invalide(e.to_string()))?;
    if entete.schema != SCHEMA {
        return Err(RefusReferentiel::Invalide("schéma inconnu".into()));
    }
    if entete.schema_version > SCHEMA_VERSION {
        return Err(RefusReferentiel::VersionPlusRecente(entete.schema_version));
    }
    let referentiel: Referentiel =
        serde_json::from_slice(octets).map_err(|e| RefusReferentiel::Invalide(e.to_string()))?;
    if referentiel.acceptes.len() > ENTREES_MAX
        || referentiel.acces_distance_autorises.len() > ENTREES_MAX
    {
        return Err(RefusReferentiel::TropGrand);
    }
    if let Some(id) = referentiel
        .acces_distance_autorises
        .iter()
        .find(|i| !id_outil_valide(i))
    {
        return Err(RefusReferentiel::Invalide(format!(
            "identifiant d'outil invalide ({} caractères)",
            id.len()
        )));
    }
    Ok(ReferentielLu {
        referentiel,
        empreinte: empreinte_fichier(octets),
    })
}

/// Identifiant d'outil d'un élément d'accès à distance.
fn id_outil(e: &noyau::Element) -> Option<&str> {
    (e.genre == Genre::OutilAccesDistance)
        .then(|| e.texte("id"))
        .flatten()
}

/// Éléments « À vérifier » que le référentiel fait taire sur ce rapport.
pub fn approuves(rapport: &Rapport, r: &Referentiel) -> Vec<CleElement> {
    let acceptes: std::collections::BTreeMap<&CleElement, &str> = r
        .acceptes
        .iter()
        .map(|a| (&a.cle, a.empreinte.as_str()))
        .collect();
    let outils: BTreeSet<&str> = r
        .acces_distance_autorises
        .iter()
        .map(String::as_str)
        .collect();
    let mut cles: Vec<CleElement> = rapport
        .elements()
        .filter(|e| e.verdict == Verdict::AVerifier)
        .filter(|e| {
            acceptes.get(&e.cle).is_some_and(|emp| *emp == empreinte(e))
                || id_outil(e).is_some_and(|id| outils.contains(id))
        })
        .map(|e| e.cle.clone())
        .collect();
    cles.sort();
    cles.dedup();
    cles
}

/// Construit un référentiel à partir des éléments reconnus de ce poste :
/// les outils d'accès à distance deviennent des outils autorisés (par
/// identifiant), le reste des éléments acceptés (par empreinte). Les notes
/// ne sont **pas** reprises : elles restent sur le poste.
pub fn construire(
    approbations: &[Approbation],
    rapport: Option<&Rapport>,
    maintenant_unix_ms: f64,
    application: &str,
) -> Referentiel {
    let outils_du_rapport: std::collections::BTreeMap<&CleElement, &str> = rapport
        .map(|r| {
            r.elements()
                .filter_map(|e| id_outil(e).map(|id| (&e.cle, id)))
                .collect()
        })
        .unwrap_or_default();
    let mut outils = BTreeSet::new();
    let mut acceptes = Vec::new();
    // Une protection en attente (pare-feu coupé…) ne devient pas acceptée
    // sur tout le parc.
    for a in approbations
        .iter()
        .filter(|a| !historique::approbations::est_protection(&a.cle))
    {
        let id = outils_du_rapport.get(&a.cle).copied().or_else(|| {
            // Sans le rapport : la clé d'un outil est `acces:<id>`.
            let prefixe = CleElement::nouvelle(Genre::OutilAccesDistance, &[""]);
            a.cle
                .as_str()
                .strip_prefix(prefixe.as_str())
                .filter(|id| id_outil_valide(id))
        });
        match id {
            Some(id) => {
                outils.insert(id.to_owned());
            }
            None => acceptes.push(AccepteCommun {
                cle: a.cle.clone(),
                empreinte: a.empreinte.clone(),
                libelle: a.libelle.clone(),
            }),
        }
    }
    Referentiel {
        schema: SCHEMA.to_owned(),
        schema_version: SCHEMA_VERSION,
        cree_le_unix_ms: maintenant_unix_ms,
        application: application.to_owned(),
        acceptes,
        acces_distance_autorises: outils.into_iter().collect(),
    }
}

/// Texte JSON du référentiel (indenté : il peut être relu par un humain).
pub fn json(r: &Referentiel) -> Result<String, crate::ErreurParc> {
    serde_json::to_string_pretty(r).map_err(|e| crate::ErreurParc::Rapport(e.to_string()))
}
