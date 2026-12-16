//! Enveloppe HTML du rapport (schéma §2) et lecture d'un rapport reçu
//! (schéma §7).
//!
//! Le corps de la page est rendu par le front (textes traduits) à partir du
//! rapport masqué ; cette crate y insère elle-même le JSON, échappé, à la
//! place d'un marqueur. La page doit rester **sans JavaScript** : un corps
//! contenant une balise `<script` est refusé.

use crate::{ErreurRapport, RapportExport, SCHEMA, SCHEMA_VERSION, json};

/// Marqueur que le front place dans la page, remplacé par le bloc de
/// données.
pub const MARQUEUR: &str = "<!--DIWALL-DONNEES-->";
/// Identifiant du bloc de données.
pub const ID_BLOC: &str = "diwall-rapport";

/// Tailles maximales (schéma §7).
pub const TAILLE_MAX_HTML: usize = 16 * 1024 * 1024;
pub const TAILLE_MAX_JSON: usize = 8 * 1024 * 1024;

/// Échappe un JSON pour l'écrire dans un `<script type="application/json">`
/// : aucune valeur ne peut refermer la balise ni ouvrir un commentaire.
pub fn echapper_pour_script(json: &str) -> String {
    let mut s = String::with_capacity(json.len() + 64);
    for c in json.chars() {
        match c {
            '<' => s.push_str("\\u003c"),
            '>' => s.push_str("\\u003e"),
            '&' => s.push_str("\\u0026"),
            '\u{2028}' => s.push_str("\\u2028"),
            '\u{2029}' => s.push_str("\\u2029"),
            _ => s.push(c),
        }
    }
    s
}

fn contient_sans_casse(texte: &str, motif: &str) -> bool {
    let motif = motif.as_bytes();
    texte
        .as_bytes()
        .windows(motif.len())
        .any(|w| w.eq_ignore_ascii_case(motif))
}

/// Insère les données du rapport dans la page rendue par le front, après
/// contrôle de la page.
pub fn assembler(page: &str, rapport: &RapportExport) -> Result<String, ErreurRapport> {
    let refus = |m: &str| Err(ErreurRapport(m.to_owned()));
    if page.len() > TAILLE_MAX_HTML {
        return refus("page trop grande");
    }
    if !page
        .trim_start()
        .get(..15)
        .is_some_and(|d| d.eq_ignore_ascii_case("<!doctype html>"))
    {
        return refus("doctype attendu");
    }
    if page.matches(MARQUEUR).count() != 1 {
        return refus("marqueur de données absent ou répété");
    }
    if contient_sans_casse(page, "<script") {
        return refus("la page ne doit contenir aucun script");
    }
    if !contient_sans_casse(page, "Content-Security-Policy") {
        return refus("politique de sécurité du contenu absente");
    }
    let donnees = echapper_pour_script(&json(rapport)?);
    if donnees.len() > TAILLE_MAX_JSON {
        return refus("rapport trop volumineux");
    }
    let bloc = format!(r#"<script type="application/json" id="{ID_BLOC}">{donnees}</script>"#);
    Ok(page.replacen(MARQUEUR, &bloc, 1))
}

/// Raison du refus d'un rapport reçu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefusLecture {
    TropGrand,
    /// Bloc de données absent : pas un rapport Diwall.
    PasUnRapport,
    /// Créé par une version plus récente de Diwall.
    VersionPlusRecente(u32),
    /// JSON invalide ou ne respectant pas le schéma.
    Invalide(String),
}

/// Lit un rapport reçu (page HTML exportée ou JSON seul). Tout le contenu
/// est traité comme non fiable : taille bornée, seul le bloc de données est
/// interprété, validation stricte des types.
pub fn lire(contenu: &str) -> Result<RapportExport, RefusLecture> {
    if contenu.len() > TAILLE_MAX_HTML {
        return Err(RefusLecture::TropGrand);
    }
    let json = if contenu.trim_start().starts_with('{') {
        contenu
    } else {
        let ouverture = format!(r#"<script type="application/json" id="{ID_BLOC}">"#);
        let debut = contenu.find(&ouverture).ok_or(RefusLecture::PasUnRapport)? + ouverture.len();
        let fin = contenu[debut..]
            .find("</script>")
            .ok_or(RefusLecture::PasUnRapport)?;
        &contenu[debut..debut + fin]
    };
    if json.len() > TAILLE_MAX_JSON {
        return Err(RefusLecture::TropGrand);
    }
    // En-tête d'abord : un schéma plus récent est refusé avec un message
    // clair, même si le reste ne se lit pas.
    #[derive(serde::Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Entete {
        schema: String,
        schema_version: u32,
    }
    let entete: Entete =
        serde_json::from_str(json).map_err(|e| RefusLecture::Invalide(e.to_string()))?;
    if entete.schema != SCHEMA {
        return Err(RefusLecture::PasUnRapport);
    }
    if entete.schema_version > SCHEMA_VERSION {
        return Err(RefusLecture::VersionPlusRecente(entete.schema_version));
    }
    serde_json::from_str(json).map_err(|e| RefusLecture::Invalide(e.to_string()))
}
