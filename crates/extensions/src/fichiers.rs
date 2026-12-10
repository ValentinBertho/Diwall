//! Lecture tolérante des fichiers des navigateurs, en lecture seule.
//!
//! Toute la crate passe par ici pour lire le disque : `std::fs::read` et
//! `read_dir` uniquement, jamais d'ouverture en écriture. Un problème devient
//! un [`ProblemeFichier`], que l'appelant transforme en avertissement.

use std::path::{Path, PathBuf};

use noyau::{Avertissement, Environnement, codes};
use serde_json::Value;

/// Taille maximale lue pour un fichier JSON de navigateur. Un `Preferences`
/// fait couramment quelques Mo ; au-delà de 64 Mo on considère le fichier
/// anormal plutôt que de risquer d'épuiser la mémoire.
pub const TAILLE_MAX: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProblemeFichier {
    /// Fichier absent (pas une anomalie en soi : l'appelant décide).
    Absent,
    Illisible(String),
    FormatInattendu(String),
}

impl ProblemeFichier {
    /// Avertissement correspondant, `None` pour un fichier simplement absent.
    pub fn avertissement(&self, env: &Environnement, chemin: &Path) -> Option<Avertissement> {
        let (code, detail) = match self {
            ProblemeFichier::Absent => return None,
            ProblemeFichier::Illisible(d) => (codes::FICHIER_ILLISIBLE, d),
            ProblemeFichier::FormatInattendu(d) => (codes::FORMAT_INATTENDU, d),
        };
        Some(Avertissement::new(
            code,
            Some(env.chemin_affiche(chemin)),
            detail.clone(),
        ))
    }
}

/// Lit un fichier entier (limité à [`TAILLE_MAX`]).
pub fn lire_octets(chemin: &Path) -> Result<Vec<u8>, ProblemeFichier> {
    let meta = match std::fs::metadata(chemin) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ProblemeFichier::Absent),
        Err(e) => return Err(ProblemeFichier::Illisible(e.kind().to_string())),
    };
    if !meta.is_file() {
        return Err(ProblemeFichier::Illisible("n'est pas un fichier".into()));
    }
    if meta.len() > TAILLE_MAX {
        return Err(ProblemeFichier::FormatInattendu(format!(
            "fichier trop volumineux ({} octets)",
            meta.len()
        )));
    }
    std::fs::read(chemin).map_err(|e| ProblemeFichier::Illisible(e.kind().to_string()))
}

/// Décode du JSON en tolérant un BOM UTF-8 en tête (fréquent dans les
/// `messages.json` et certains manifests).
pub fn json_depuis_octets(octets: &[u8]) -> Result<Value, ProblemeFichier> {
    let sans_bom = octets.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(octets);
    serde_json::from_slice(sans_bom).map_err(|e| {
        // Pas de contenu du fichier dans le message : seulement la position.
        ProblemeFichier::FormatInattendu(format!(
            "JSON invalide (ligne {}, colonne {})",
            e.line(),
            e.column()
        ))
    })
}

pub fn lire_json(chemin: &Path) -> Result<Value, ProblemeFichier> {
    json_depuis_octets(&lire_octets(chemin)?)
}

/// Sous-dossiers directs d'un dossier, triés par nom. `Err` si le dossier
/// existe mais ne peut pas être parcouru.
pub fn sous_dossiers(dossier: &Path) -> Result<Vec<(String, PathBuf)>, ProblemeFichier> {
    let lecture = match std::fs::read_dir(dossier) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ProblemeFichier::Absent),
        Err(e) => return Err(ProblemeFichier::Illisible(e.kind().to_string())),
    };
    let mut res: Vec<(String, PathBuf)> = lecture
        .filter_map(Result::ok)
        .filter(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false))
        .filter_map(|e| {
            let nom = e.file_name().to_str()?.to_owned();
            Some((nom, e.path()))
        })
        .collect();
    res.sort();
    Ok(res)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bom_tolere() {
        let v = json_depuis_octets(b"\xEF\xBB\xBF{\"a\":1}");
        assert_eq!(v.ok().and_then(|v| v["a"].as_i64()), Some(1));
    }

    #[test]
    fn json_invalide_sans_contenu_dans_le_message() {
        let e = json_depuis_octets(b"{\"secret\": ");
        assert!(matches!(&e, Err(ProblemeFichier::FormatInattendu(m)) if !m.contains("secret")));
    }

    #[test]
    fn absent_et_dossier() {
        let t = tempfile::tempdir().ok();
        let Some(t) = t else { return };
        assert_eq!(
            lire_octets(&t.path().join("x")),
            Err(ProblemeFichier::Absent)
        );
        assert!(matches!(
            lire_octets(t.path()),
            Err(ProblemeFichier::Illisible(_))
        ));
        assert_eq!(
            sous_dossiers(&t.path().join("x")),
            Err(ProblemeFichier::Absent)
        );
    }
}
