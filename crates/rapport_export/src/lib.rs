//! Rapport partageable (cahier des évolutions, 1.1 ; schéma :
//! `docs/schema-rapport.md`).
//!
//! Rôle : assembler, à partir d'une analyse déjà faite, la structure
//! versionnée du rapport ([`RapportExport`]), y retirer les données
//! personnelles ([`masquage`]) et l'insérer dans une page HTML sans
//! JavaScript ([`html`]).
//!
//! Invariants :
//! - le masquage s'applique à **toute** la structure, avant qu'elle ne sorte
//!   de cette crate : le front ne reçoit que la version masquée ;
//! - l'analyse est le `Rapport` de l'historique, tel quel : une analyse de la
//!   v0.1 s'exporte sans conversion ;
//! - aucune E/S ici : le chemin d'enregistrement, l'identité du poste et les
//!   noms à masquer sont fournis par l'appelant (testable partout).
//!
//! Ce que cette crate ne fait PAS : elle ne rend pas les textes traduits (le
//! front s'en charge à partir des codes), elle n'écrit aucun fichier et
//! n'authentifie pas le rapport (il n'est pas signé, voir le schéma §7).

pub mod date;
pub mod html;
pub mod masquage;
pub mod poste;

use historique::Ecart;
use historique::approbations::Approbation;
use noyau::{CleElement, Genre, Rapport, Statut, Verdict};
use serde::{Deserialize, Serialize};

pub use masquage::Identites;

/// Valeur constante du champ `schema`.
pub const SCHEMA: &str = "diwall.rapport";
/// Version du schéma (voir `docs/schema-rapport.md` §6).
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct RapportExport {
    pub schema: String,
    pub schema_version: u32,
    pub genere_le_unix_ms: f64,
    pub application: Application,
    /// Langue des textes du HTML (`fr`, `en`).
    pub langue: String,
    pub masquage: Masquage,
    pub poste: Poste,
    pub base: BaseRapport,
    pub resume: ResumeRapport,
    pub analyse: Rapport,
    pub comparaison: Option<Comparaison>,
    pub acceptes: Vec<Accepte>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Application {
    pub nom: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Masquage {
    pub actif: bool,
    /// Catégories effectivement remplacées : `utilisateur`, `poste`,
    /// `profils`.
    pub categories: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Poste {
    /// 16 caractères hexadécimaux, stable, non réversible.
    pub id: String,
    /// Nom du PC ; `None` si masqué.
    pub nom: Option<String>,
    /// Nom donné par l'aidant (mode portable, lot 3).
    pub libelle: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct BaseRapport {
    pub revision: u64,
    pub publie_le: String,
    pub origine: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ResumeRapport {
    pub a_verifier: u32,
    pub a_retirer: u32,
    pub non_evalue: u32,
    pub changements: u32,
    pub modules_en_echec: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Comparaison {
    pub reference_unix_ms: f64,
    /// Analyse épinglée comme référence (1.4) ; `None` sinon.
    pub epinglee: Option<Epinglee>,
    pub ecart: Ecart,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Epinglee {
    pub libelle: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Accepte {
    pub cle: CleElement,
    pub empreinte: String,
    pub date_unix_ms: f64,
    /// Note libre (1.3) ; `None` tant qu'aucune n'est saisie.
    pub note: Option<String>,
}

/// Ce que l'appelant fournit pour construire un rapport.
pub struct Entree<'a> {
    pub analyse: &'a Rapport,
    pub ecart: Option<&'a Ecart>,
    /// Clés « À vérifier » reconnues par l'utilisateur et toujours valables.
    pub approuves: &'a [CleElement],
    /// Approbations enregistrées (seules celles de `approuves` sont
    /// reprises).
    pub approbations: &'a [Approbation],
    pub base: BaseRapport,
    pub application: Application,
    pub langue: String,
    pub poste_id: String,
    pub genere_le_unix_ms: f64,
    /// `Some` : masquer ces identités ; `None` : rapport en clair.
    pub masquer: Option<&'a Identites>,
    /// Nom du PC, repris seulement sans masquage.
    pub nom_poste: Option<String>,
    /// Reprendre les notes des éléments reconnus (cahier 1.3). Masquées
    /// comme le reste si `masquer`.
    pub inclure_notes: bool,
    /// Libellé de l'épingle si l'analyse de référence est épinglée (1.4).
    pub epingle_reference: Option<String>,
    /// Nom donné au poste par l'aidant (3.1), repris même masqué : il a
    /// été choisi pour être partagé.
    pub libelle: Option<String>,
}

/// Éléments qui en regroupent d'autres : ils donnent le « où », ils ne
/// comptent pas dans le résumé (comme dans l'interface).
fn est_conteneur(g: Genre) -> bool {
    matches!(
        g,
        Genre::Navigateur | Genre::ProfilNavigateur | Genre::EmplacementDemarrage
    )
}

fn compter(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

pub fn resumer(
    analyse: &Rapport,
    ecart: Option<&Ecart>,
    approuves: &[CleElement],
) -> ResumeRapport {
    let elements = || {
        analyse
            .modules
            .iter()
            .flat_map(|m| m.elements.iter())
            .filter(|e| !est_conteneur(e.genre))
    };
    let a_verifier = elements()
        .filter(|e| e.verdict == Verdict::AVerifier && !approuves.contains(&e.cle))
        .count();
    ResumeRapport {
        a_verifier: compter(a_verifier),
        a_retirer: compter(
            elements()
                .filter(|e| e.verdict == Verdict::ARetirer)
                .count(),
        ),
        non_evalue: compter(
            elements()
                .filter(|e| e.verdict == Verdict::NonEvalue)
                .count(),
        ),
        changements: compter(ecart.map_or(0, |e| e.changements.len())),
        modules_en_echec: compter(
            analyse
                .modules
                .iter()
                .filter(|m| matches!(m.statut, Statut::Echec { .. }))
                .count(),
        ),
    }
}

/// Erreur de construction : ne doit pas arriver (la structure est
/// sérialisable par construction), gardée pour ne jamais paniquer.
#[derive(Debug, PartialEq, Eq)]
pub struct ErreurRapport(pub String);

impl std::fmt::Display for ErreurRapport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

/// Construit le rapport, masqué si demandé.
pub fn construire(e: Entree<'_>) -> Result<RapportExport, ErreurRapport> {
    let acceptes = e
        .approbations
        .iter()
        .filter(|a| e.approuves.contains(&a.cle))
        .map(|a| Accepte {
            cle: a.cle.clone(),
            empreinte: a.empreinte.clone(),
            // Millisecondes : exactes en f64 jusqu'en l'an 287 396.
            date_unix_ms: a.date_unix_ms as f64,
            note: if e.inclure_notes {
                a.note.clone()
            } else {
                None
            },
        })
        .collect();
    let rapport = RapportExport {
        schema: SCHEMA.to_owned(),
        schema_version: SCHEMA_VERSION,
        genere_le_unix_ms: e.genere_le_unix_ms,
        application: e.application,
        langue: e.langue,
        masquage: Masquage {
            actif: e.masquer.is_some(),
            categories: Vec::new(),
        },
        poste: Poste {
            id: e.poste_id,
            nom: if e.masquer.is_some() {
                None
            } else {
                e.nom_poste
            },
            libelle: e.libelle,
        },
        base: e.base,
        resume: resumer(e.analyse, e.ecart, e.approuves),
        analyse: e.analyse.clone(),
        comparaison: e.ecart.map(|ecart| Comparaison {
            reference_unix_ms: ecart.precedent_unix_ms,
            epinglee: e
                .epingle_reference
                .clone()
                .map(|libelle| Epinglee { libelle }),
            ecart: ecart.clone(),
        }),
        acceptes,
    };
    match e.masquer {
        None => Ok(rapport),
        Some(identites) => masquage::masquer_rapport(rapport, identites),
    }
}

/// JSON du rapport (compact), tel qu'il est embarqué dans le HTML.
pub fn json(rapport: &RapportExport) -> Result<String, ErreurRapport> {
    serde_json::to_string(rapport).map_err(|e| ErreurRapport(e.to_string()))
}

/// Nom de fichier proposé : `diwall-<poste>-<AAAA-MM-JJ>.html`, où
/// `<poste>` est le libellé du poste, sinon le nom du PC s'il figure dans le
/// rapport, sinon les huit premiers caractères de l'identifiant. Seuls les caractères sûrs pour un
/// nom de fichier Windows sont gardés.
pub fn nom_fichier(rapport: &RapportExport) -> String {
    let poste = rapport
        .poste
        .libelle
        .as_deref()
        .or(rapport.poste.nom.as_deref())
        .map(str::to_owned)
        .unwrap_or_else(|| rapport.poste.id.chars().take(8).collect());
    let poste: String = poste
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .take(40)
        .collect();
    let poste = poste.trim_matches('-');
    let poste = if poste.is_empty() { "poste" } else { poste };
    let jour = date::jour_utc(rapport.analyse.debut_unix_ms);
    format!("diwall-{poste}-{jour}.html")
}

#[cfg(test)]
mod tests;
