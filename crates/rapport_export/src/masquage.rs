//! Masquage des données personnelles (schéma §5).
//!
//! Le rapport est converti en arbre JSON ; chaque chaîne y est parcourue et
//! les valeurs identifiantes sont remplacées par des jetons (`‹utilisateur›`,
//! `‹poste›`, `‹profil 1›`…). Les clés des objets sont des codes techniques
//! et ne sont pas modifiées.

use serde_json::Value;

use crate::{ErreurRapport, RapportExport};

pub const JETON_UTILISATEUR: &str = "‹utilisateur›";
pub const JETON_POSTE: &str = "‹poste›";

/// Valeurs identifiantes à masquer, fournies par l'appelant.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Identites {
    /// Nom de session et dernier segment de `%USERPROFILE%`.
    pub utilisateur: Vec<String>,
    /// Nom du PC.
    pub poste: Vec<String>,
    /// Noms affichés des profils de navigateur (les noms génériques sont
    /// ignorés, voir [`nom_profil_generique`]).
    pub profils: Vec<String>,
    /// Noms des comptes Windows (hors comptes créés par Windows), et pour un
    /// compte externe `DOMAINE\nom`, le nom seul.
    pub comptes: Vec<String>,
}

/// Longueur en dessous de laquelle une valeur n'est remplacée que comme
/// segment de chemin entier (un nom « Al » ne doit pas défigurer
/// « Alerte »).
const LONGUEUR_MIN: usize = 3;

/// Nom de profil sans information personnelle : nom de dossier par défaut
/// ou nom attribué automatiquement par le navigateur.
pub fn nom_profil_generique(nom: &str) -> bool {
    let n = nom.trim().to_lowercase();
    if n.is_empty() || n == "default" || n.starts_with("default-") || n.ends_with(".default") {
        return true;
    }
    let generiques = [
        "person",
        "personne",
        "profile",
        "profil",
        "utilisateur",
        "user",
    ];
    match n.rsplit_once(' ') {
        Some((debut, fin)) => {
            generiques.contains(&debut)
                && !fin.is_empty()
                && fin.chars().all(|c| c.is_ascii_digit())
        }
        None => false,
    }
}

struct Remplacement {
    valeur: String,
    jeton: String,
    categorie: &'static str,
}

fn remplacements(id: &Identites) -> Vec<Remplacement> {
    let mut r = Vec::new();
    let mut ajouter = |valeur: &str, jeton: String, categorie: &'static str| {
        let valeur = valeur.trim();
        if !valeur.is_empty() && !r.iter().any(|x: &Remplacement| egal(&x.valeur, valeur)) {
            r.push(Remplacement {
                valeur: valeur.to_owned(),
                jeton,
                categorie,
            });
        }
    };
    for u in &id.utilisateur {
        ajouter(u, JETON_UTILISATEUR.to_owned(), "utilisateur");
    }
    for p in &id.poste {
        ajouter(p, JETON_POSTE.to_owned(), "poste");
    }
    let mut n = 0;
    for p in id.profils.iter().filter(|p| !nom_profil_generique(p)) {
        n += 1;
        ajouter(p, format!("‹profil {n}›"), "profils");
    }
    let mut n = 0;
    for c in &id.comptes {
        n += 1;
        ajouter(c, format!("‹compte {n}›"), "comptes");
    }
    // Les plus longues d'abord : « Jean Dupont » avant « Jean ».
    r.sort_by_key(|x| std::cmp::Reverse(x.valeur.chars().count()));
    r
}

fn egal_car(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

fn egal(a: &str, b: &str) -> bool {
    a.chars().count() == b.chars().count() && a.chars().zip(b.chars()).all(|(x, y)| egal_car(x, y))
}

/// Longueur en octets du préfixe de `texte` égal à `motif` (casse ignorée),
/// ou `None`.
fn prefixe(texte: &str, motif: &str) -> Option<usize> {
    let mut t = texte.char_indices();
    for m in motif.chars() {
        let (_, c) = t.next()?;
        if !egal_car(c, m) {
            return None;
        }
    }
    Some(t.next().map_or(texte.len(), |(i, _)| i))
}

/// Remplace toutes les occurrences de `motif` (casse ignorée).
fn remplacer_partout(texte: &str, motif: &str, jeton: &str) -> Option<String> {
    let mut sortie = String::with_capacity(texte.len());
    let mut i = 0;
    let mut trouve = false;
    while i < texte.len() {
        if let Some(n) = prefixe(&texte[i..], motif) {
            sortie.push_str(jeton);
            i += n;
            trouve = true;
        } else {
            // Avance d'un caractère entier.
            let c = texte[i..].chars().next()?;
            sortie.push(c);
            i += c.len_utf8();
        }
    }
    trouve.then_some(sortie)
}

/// Remplace `motif` seulement là où il forme un segment de chemin entier
/// (délimité par `\`, `/` ou les bords).
fn remplacer_segments(texte: &str, motif: &str, jeton: &str) -> Option<String> {
    let mut trouve = false;
    let mut sortie = String::with_capacity(texte.len());
    let mut segment = String::new();
    let mut vider = |segment: &mut String, sortie: &mut String| {
        if egal(segment, motif) {
            sortie.push_str(jeton);
            trouve = true;
        } else {
            sortie.push_str(segment);
        }
        segment.clear();
    };
    for c in texte.chars() {
        if c == '\\' || c == '/' {
            vider(&mut segment, &mut sortie);
            sortie.push(c);
        } else {
            segment.push(c);
        }
    }
    vider(&mut segment, &mut sortie);
    trouve.then_some(sortie)
}

/// Marque provisoire du remplacement `i` : des caractères à usage privé,
/// pour qu'une valeur suivante ne soit jamais cherchée dans un jeton déjà
/// posé (un profil nommé « profil » dans « ‹profil 1› »).
fn marque(i: usize) -> String {
    format!("\u{E000}{i}\u{E001}")
}

fn masquer_texte(texte: &mut String, r: &[Remplacement], vues: &mut [bool]) {
    let mut change = false;
    for (i, x) in r.iter().enumerate() {
        let m = marque(i);
        let nouveau = if x.valeur.chars().count() >= LONGUEUR_MIN {
            remplacer_partout(texte, &x.valeur, &m)
        } else {
            remplacer_segments(texte, &x.valeur, &m)
        };
        if let Some(n) = nouveau {
            *texte = n;
            vues[i] = true;
            change = true;
        }
    }
    if change {
        for (i, x) in r.iter().enumerate() {
            if vues[i] {
                *texte = texte.replace(&marque(i), &x.jeton);
            }
        }
    }
}

fn parcourir(v: &mut Value, r: &[Remplacement], vues: &mut [bool]) {
    match v {
        Value::String(s) => masquer_texte(s, r, vues),
        Value::Array(a) => a.iter_mut().for_each(|x| parcourir(x, r, vues)),
        Value::Object(o) => o.values_mut().for_each(|x| parcourir(x, r, vues)),
        Value::Null | Value::Bool(_) | Value::Number(_) => {}
    }
}

/// Masque une valeur JSON quelconque ; renvoie les catégories remplacées.
pub fn masquer_valeur(v: &mut Value, identites: &Identites) -> Vec<String> {
    let r = remplacements(identites);
    let mut vues = vec![false; r.len()];
    parcourir(v, &r, &mut vues);
    let mut categories: Vec<String> = r
        .iter()
        .zip(&vues)
        .filter(|(_, vu)| **vu)
        .map(|(x, _)| x.categorie.to_owned())
        .collect();
    categories.sort();
    categories.dedup();
    categories
}

/// Masque tout le rapport (sauf l'identifiant du poste, non réversible, et
/// les champs fixes du schéma).
pub fn masquer_rapport(
    mut rapport: RapportExport,
    identites: &Identites,
) -> Result<RapportExport, ErreurRapport> {
    rapport.poste.nom = None;
    let mut v = serde_json::to_value(&rapport).map_err(|e| ErreurRapport(e.to_string()))?;
    let categories = masquer_valeur(&mut v, identites);
    let mut masque: RapportExport =
        serde_json::from_value(v).map_err(|e| ErreurRapport(e.to_string()))?;
    // Champs du schéma, restaurés au cas où une valeur à masquer y
    // apparaîtrait par coïncidence (nom de PC « Diwall »…).
    masque.schema = rapport.schema;
    masque.schema_version = rapport.schema_version;
    masque.application = rapport.application;
    masque.langue = rapport.langue;
    masque.poste.id = rapport.poste.id;
    masque.masquage.actif = true;
    masque.masquage.categories = categories;
    Ok(masque)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id() -> Identites {
        Identites {
            utilisateur: vec!["jdupont".into()],
            poste: vec!["PC-SALON".into()],
            profils: vec![
                "Jean Dupont".into(),
                "Default".into(),
                "Personne 1".into(),
                "Jean".into(),
            ],
            comptes: Vec::new(),
        }
    }

    #[test]
    fn remplacement_insensible_a_la_casse_et_long_d_abord() {
        let mut v = serde_json::json!({
            "a": r"C:\Users\JDUPONT\AppData",
            "b": ["Profil de Jean Dupont", "jean", "pc-salon est ici"],
            "c": { "jdupont": 3 }
        });
        let cats = masquer_valeur(&mut v, &id());
        assert_eq!(v["a"], r"C:\Users\‹utilisateur›\AppData");
        assert_eq!(v["b"][0], "Profil de ‹profil 1›");
        assert_eq!(v["b"][1], "‹profil 2›");
        assert_eq!(v["b"][2], "‹poste› est ici");
        // Les clés d'objet ne sont pas touchées.
        assert!(v["c"].get("jdupont").is_some());
        assert_eq!(cats, ["poste", "profils", "utilisateur"]);
    }

    #[test]
    fn noms_courts_seulement_en_segment() {
        let i = Identites {
            utilisateur: vec!["Al".into()],
            ..Identites::default()
        };
        let mut v = serde_json::json!([r"C:\Users\al\Documents", "Alerte de sécurité"]);
        masquer_valeur(&mut v, &i);
        assert_eq!(v[0], r"C:\Users\‹utilisateur›\Documents");
        assert_eq!(v[1], "Alerte de sécurité");
    }

    #[test]
    fn profils_generiques_ignores() {
        for n in [
            "Default",
            "Person 1",
            "Personne 12",
            "Profil 3",
            "xyz.default",
            "default-release",
        ] {
            assert!(nom_profil_generique(n), "{n}");
        }
        for n in ["Jean", "Travail", "Personne", "Profil perso"] {
            assert!(!nom_profil_generique(n), "{n}");
        }
    }

    #[test]
    fn comptes_numerotes() {
        let i = Identites {
            comptes: vec!["Martin".into(), "support".into()],
            ..Identites::default()
        };
        let mut v = serde_json::json!(["Martin", "Compte support"]);
        masquer_valeur(&mut v, &i);
        assert_eq!(v, serde_json::json!(["‹compte 1›", "Compte ‹compte 2›"]));
    }

    #[test]
    fn accents_et_unicode() {
        let i = Identites {
            utilisateur: vec!["Élodie".into()],
            ..Identites::default()
        };
        let mut v = serde_json::json!("Profil d'ÉLODIE, élodie");
        masquer_valeur(&mut v, &i);
        assert_eq!(v, "Profil d'‹utilisateur›, ‹utilisateur›");
    }

    #[test]
    fn jeton_deja_pose_jamais_retouche() {
        let i = Identites {
            profils: vec!["Jean".into(), "profil".into()],
            ..Identites::default()
        };
        let mut v = serde_json::json!("Jean et profil");
        masquer_valeur(&mut v, &i);
        assert_eq!(v, "‹profil 1› et ‹profil 2›");
    }

    proptest::proptest! {
        #[test]
        fn jamais_de_panique(texte in ".{0,80}", motif in ".{0,6}") {
            let i = Identites { utilisateur: vec![motif], ..Identites::default() };
            let mut v = Value::String(texte);
            let _ = masquer_valeur(&mut v, &i);
        }
    }
}
