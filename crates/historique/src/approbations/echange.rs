//! Export et import de la liste des éléments reconnus (cahier 1.3).
//!
//! Le fichier échangé est un JSON autonome, distinct du fichier de travail
//! `approbations.json` : un en-tête (`schema`, `schemaVersion`) permet de
//! refuser tout autre fichier, et chaque entrée est validée avant la
//! fusion. Une entrée invalide est ignorée et comptée, elle ne fait pas
//! échouer l'import.
//!
//! Sûreté : importer une approbation ne peut que masquer un élément
//! « À vérifier » dont l'empreinte est identique (règle de
//! [`super::approuves`]) ; un élément « À retirer » n'est jamais masqué.
//! L'import passe par une revue côté interface avant d'être appliqué.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{Approbation, LIBELLE_MAX, NOTE_MAX};

pub const SCHEMA: &str = "diwall.elementsReconnus";
pub const SCHEMA_VERSION: u32 = 1;
/// Taille maximale d'un fichier importé.
pub const TAILLE_MAX: usize = 4 * 1024 * 1024;
const ENTREES_MAX: usize = 10_000;
const CLE_MAX: usize = 1024;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fichier {
    schema: String,
    schema_version: u32,
    exporte_le_unix_ms: u64,
    elements: Vec<Approbation>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Entete {
    schema: String,
    schema_version: u32,
}

/// Fichier d'export, lisible et stable (trié par clé).
pub fn exporter(liste: &[Approbation], maintenant_ms: u64) -> Result<Vec<u8>, String> {
    let mut elements = liste.to_vec();
    elements.sort_by(|a, b| a.cle.cmp(&b.cle));
    serde_json::to_vec_pretty(&Fichier {
        schema: SCHEMA.to_owned(),
        schema_version: SCHEMA_VERSION,
        exporte_le_unix_ms: maintenant_ms,
        elements,
    })
    .map_err(|e| e.to_string())
}

/// Pourquoi un fichier est refusé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refus {
    TropGrand,
    PasUneListe,
    VersionPlusRecente(u32),
    Invalide,
}

/// Entrées valides d'un fichier importé, et nombre d'entrées ignorées.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lecture {
    pub elements: Vec<Approbation>,
    pub ignorees: u32,
}

pub fn lire(octets: &[u8]) -> Result<Lecture, Refus> {
    if octets.len() > TAILLE_MAX {
        return Err(Refus::TropGrand);
    }
    let entete: Entete = serde_json::from_slice(octets).map_err(|_| Refus::PasUneListe)?;
    if entete.schema != SCHEMA {
        return Err(Refus::PasUneListe);
    }
    if entete.schema_version > SCHEMA_VERSION {
        return Err(Refus::VersionPlusRecente(entete.schema_version));
    }
    // Entrées lues une à une : une entrée malformée n'invalide pas les autres.
    #[derive(Deserialize)]
    struct Brut {
        elements: Vec<serde_json::Value>,
    }
    let brut: Brut = serde_json::from_slice(octets).map_err(|_| Refus::Invalide)?;
    if brut.elements.len() > ENTREES_MAX {
        return Err(Refus::TropGrand);
    }
    let mut elements = Vec::new();
    let mut ignorees = 0u32;
    for v in brut.elements {
        match serde_json::from_value::<Approbation>(v) {
            Ok(a) if valide(&a) => elements.push(a),
            _ => ignorees += 1,
        }
    }
    Ok(Lecture { elements, ignorees })
}

fn valide(a: &Approbation) -> bool {
    let cle = a.cle.as_str();
    !cle.is_empty()
        && cle.len() <= CLE_MAX
        && cle.contains(':')
        && !cle.chars().any(char::is_control)
        && a.empreinte.len() == 16
        && a.empreinte
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        && a.note
            .as_ref()
            .is_none_or(|n| n.chars().count() <= NOTE_MAX)
        && a.libelle
            .as_ref()
            .is_none_or(|l| l.chars().count() <= LIBELLE_MAX)
        && a.genre.as_ref().is_none_or(|g| g.len() <= 64)
}

/// Bilan d'une fusion.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Bilan {
    pub nouvelles: u32,
    pub mises_a_jour: u32,
    pub identiques: u32,
}

/// Fusionne : une clé nouvelle est ajoutée ; une clé connue prend
/// l'empreinte, la date et le libellé importés, et garde sa note locale si
/// l'import n'en a pas. Résultat trié par clé, sans doublon.
pub fn fusionner(
    actuelles: Vec<Approbation>,
    importees: Vec<Approbation>,
) -> (Vec<Approbation>, Bilan) {
    let mut index: BTreeMap<_, _> = actuelles.into_iter().map(|a| (a.cle.clone(), a)).collect();
    let mut bilan = Bilan::default();
    for mut imp in importees {
        match index.get(&imp.cle) {
            None => bilan.nouvelles += 1,
            Some(loc) => {
                if imp.note.is_none() {
                    imp.note = loc.note.clone();
                }
                if imp.libelle.is_none() {
                    imp.libelle = loc.libelle.clone();
                }
                if imp.genre.is_none() {
                    imp.genre = loc.genre.clone();
                }
                if loc.empreinte == imp.empreinte && loc.note == imp.note {
                    bilan.identiques += 1;
                    continue;
                }
                bilan.mises_a_jour += 1;
            }
        }
        index.insert(imp.cle.clone(), imp);
    }
    (index.into_values().collect(), bilan)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn ap(cle: &str, emp: &str, note: Option<&str>) -> Approbation {
        Approbation {
            cle: serde_json::from_value(serde_json::Value::String(cle.into())).unwrap(),
            empreinte: emp.into(),
            date_unix_ms: 1,
            libelle: Some(cle.into()),
            genre: Some("tachePlanifiee".into()),
            note: note.map(Into::into),
        }
    }

    const E1: &str = "0123456789abcdef";
    const E2: &str = "fedcba9876543210";

    #[test]
    fn aller_retour() {
        let liste = vec![ap("tache:b", E1, None), ap("tache:a", E2, Some("box"))];
        let octets = exporter(&liste, 42).unwrap();
        let lu = lire(&octets).unwrap();
        assert_eq!(lu.ignorees, 0);
        assert_eq!(lu.elements.len(), 2);
        assert_eq!(lu.elements[0].cle.as_str(), "tache:a", "trié par clé");
        assert_eq!(lu.elements[0].note.as_deref(), Some("box"));
    }

    #[test]
    fn refus_et_entrees_invalides() {
        assert_eq!(lire(b"{}"), Err(Refus::PasUneListe));
        assert_eq!(lire(b"pas du json"), Err(Refus::PasUneListe));
        assert_eq!(
            lire(br#"{"schema":"diwall.rapport","schemaVersion":1}"#),
            Err(Refus::PasUneListe)
        );
        assert_eq!(
            lire(br#"{"schema":"diwall.elementsReconnus","schemaVersion":9,"elements":[]}"#),
            Err(Refus::VersionPlusRecente(9))
        );
        let longue = "x".repeat(NOTE_MAX + 1);
        let json = serde_json::json!({
            "schema": SCHEMA, "schemaVersion": 1, "exporteLeUnixMs": 0,
            "elements": [
                {"cle": "tache:ok", "empreinte": E1, "dateUnixMs": 1},
                {"cle": "tache:x", "empreinte": "PAS-HEXA-0000000", "dateUnixMs": 1},
                {"cle": "sans-deux-points", "empreinte": E1, "dateUnixMs": 1},
                {"cle": "tache:y", "empreinte": E1, "dateUnixMs": 1, "note": longue},
                {"autre": true}
            ]
        });
        let lu = lire(&serde_json::to_vec(&json).unwrap()).unwrap();
        assert_eq!(lu.elements.len(), 1);
        assert_eq!(lu.ignorees, 4);
    }

    #[test]
    fn fusion() {
        let actuelles = vec![ap("tache:a", E1, Some("locale")), ap("tache:b", E1, None)];
        let importees = vec![
            ap("tache:a", E2, None),      // empreinte changée, note locale gardée
            ap("tache:b", E1, None),      // identique
            ap("tache:c", E1, Some("n")), // nouvelle
        ];
        let (l, b) = fusionner(actuelles, importees);
        assert_eq!(
            b,
            Bilan {
                nouvelles: 1,
                mises_a_jour: 1,
                identiques: 1
            }
        );
        assert_eq!(l.len(), 3);
        assert_eq!(l[0].empreinte, E2);
        assert_eq!(l[0].note.as_deref(), Some("locale"));
        let cles: Vec<&str> = l.iter().map(|a| a.cle.as_str()).collect();
        assert_eq!(cles, ["tache:a", "tache:b", "tache:c"]);
    }

    proptest::proptest! {
        #[test]
        fn lire_ne_panique_jamais(octets in proptest::collection::vec(proptest::prelude::any::<u8>(), 0..512)) {
            let _ = lire(&octets);
        }
    }
}
