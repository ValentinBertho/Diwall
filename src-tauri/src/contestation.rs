//! « Signaler une erreur » (VIG-63) : contestation d'un verdict.
//!
//! Le front ne fournit qu'une clé d'élément ; l'élément est relu dans la
//! dernière analyse et le contenu du signalement est construit ici, à partir
//! d'une liste fermée de champs **publics** : genre de l'élément, identifiant
//! public (ID d'extension, identifiant d'outil du catalogue), codes de
//! motif, révision de la base, version de Diwall. Jamais de chemin, de nom
//! de profil, de libellé (il peut contenir un nom choisi par la personne)
//! ni de nom d'utilisateur.
//!
//! L'URL ouverte est un modèle d'issue GitHub dont le préfixe est fixe ; elle
//! est revérifiée par [`url_autorisee`] juste avant l'ouverture. Rien n'est
//! envoyé par Diwall : le navigateur ouvre un formulaire que l'utilisateur
//! relit et soumet lui-même.

use noyau::{Element, Genre, Valeur, Verdict};
use serde::Serialize;

/// Préfixe exact du formulaire. Le modèle d'issue est publié dans le dépôt
/// **public** des versions (`Diwall-releases`), le dépôt du code étant
/// privé ; sa copie de référence reste `.github/ISSUE_TEMPLATE/contestation.yml`.
pub const PREFIXE: &str =
    "https://github.com/ValentinBertho/Diwall-releases/issues/new?template=contestation.yml";

/// Champs du formulaire, dans l'ordre d'affichage ; les noms sont les `id`
/// du modèle d'issue (pré-remplissage par paramètre d'URL).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum Champ {
    Genre,
    Identifiant,
    Motifs,
    Revision,
    Version,
}

impl Champ {
    fn parametre(self) -> &'static str {
        match self {
            Self::Genre => "genre",
            Self::Identifiant => "identifiant",
            Self::Motifs => "motifs",
            Self::Revision => "revision",
            Self::Version => "version",
        }
    }
}

/// Paramètres admis dans l'URL, en plus de `template`.
const PARAMETRES: &[&str] = &[
    "title",
    "genre",
    "identifiant",
    "motifs",
    "revision",
    "version",
];

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChampContestation {
    pub champ: Champ,
    pub valeur: String,
}

/// Ce que l'utilisateur voit avant l'ouverture (« Voici ce qui sera
/// transmis ») et l'URL correspondante.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Contestation {
    pub champs: Vec<ChampContestation>,
    pub url: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refus {
    /// Verdict « OK » ou non évalué : rien à contester.
    VerdictNonConteste,
    /// Genre sans identifiant public (entrée de démarrage, tâche : leur
    /// seule identité est un chemin local).
    SansIdentifiantPublic,
}

/// Le genre a-t-il un identifiant public ?
pub fn genre_contestable(genre: Genre) -> bool {
    matches!(
        genre,
        Genre::ExtensionChromium | Genre::ExtensionFirefox | Genre::OutilAccesDistance
    )
}

/// Identifiants d'extension (Chromium : 32 lettres a–p ; Firefox :
/// `{uuid}` ou `nom@domaine`) et d'outil : caractères sûrs, longueur bornée.
fn identifiant_valide(id: &str) -> bool {
    (1..=128).contains(&id.len())
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "@._{}+-".contains(c))
}

fn code_valide(code: &str) -> bool {
    (1..=64).contains(&code.len())
        && code
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

fn genre_code(genre: Genre) -> &'static str {
    match genre {
        Genre::ExtensionChromium => "extensionChromium",
        Genre::ExtensionFirefox => "extensionFirefox",
        Genre::OutilAccesDistance => "outilAccesDistance",
        _ => "autre",
    }
}

/// Construit la contestation d'un élément de la dernière analyse.
pub fn construire(e: &Element, revision: u64, version: &str) -> Result<Contestation, Refus> {
    if !matches!(e.verdict, Verdict::AVerifier | Verdict::ARetirer) {
        return Err(Refus::VerdictNonConteste);
    }
    if !genre_contestable(e.genre) {
        return Err(Refus::SansIdentifiantPublic);
    }
    let id = match e.attributs.get("id") {
        Some(Valeur::Texte(id)) if identifiant_valide(id) => id.clone(),
        _ => return Err(Refus::SansIdentifiantPublic),
    };
    let mut codes: Vec<&str> = e
        .motifs
        .iter()
        .map(|m| m.code.as_str())
        .filter(|c| code_valide(c))
        .collect();
    codes.dedup();
    let version: String = version
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ".-+".contains(*c))
        .take(32)
        .collect();
    let champs = vec![
        (Champ::Genre, genre_code(e.genre).to_owned()),
        (Champ::Identifiant, id.clone()),
        (Champ::Motifs, codes.join(", ")),
        (Champ::Revision, revision.to_string()),
        (Champ::Version, version),
    ];
    let mut url = String::from(PREFIXE);
    url.push_str("&title=");
    url.push_str(&encoder(&format!("Contestation : {id}")));
    for (champ, valeur) in &champs {
        url.push('&');
        url.push_str(champ.parametre());
        url.push('=');
        url.push_str(&encoder(valeur));
    }
    Ok(Contestation {
        champs: champs
            .into_iter()
            .map(|(champ, valeur)| ChampContestation { champ, valeur })
            .collect(),
        url,
    })
}

/// Encodage « pourcent » de tout ce qui n'est pas non réservé (RFC 3986).
fn encoder(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for o in s.bytes() {
        if o.is_ascii_alphanumeric() || b"-._~".contains(&o) {
            r.push(char::from(o));
        } else {
            r.push_str(&format!("%{o:02X}"));
        }
    }
    r
}

/// Dernier rempart avant l'ouverture : préfixe exact, paramètres connus,
/// valeurs encodées (aucun caractère qui changerait la structure de l'URL).
pub fn url_autorisee(url: &str) -> bool {
    let Some(reste) = url.strip_prefix(PREFIXE) else {
        return false;
    };
    if reste.is_empty() {
        return true;
    }
    let Some(reste) = reste.strip_prefix('&') else {
        return false;
    };
    reste.split('&').all(|paire| {
        let Some((nom, valeur)) = paire.split_once('=') else {
            return false;
        };
        PARAMETRES.contains(&nom)
            && valeur
                .bytes()
                .all(|o| o.is_ascii_alphanumeric() || b"-._~%".contains(&o))
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use noyau::{CleElement, Motif};

    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";

    fn extension(verdict: Verdict) -> Element {
        let mut e = Element::nouveau(
            CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Profile 1", ID]),
            Genre::ExtensionChromium,
            "Extension d'Anne Martin",
        )
        .attribut("id", ID)
        .attribut(
            "chemin",
            r"C:\Users\anne.martin\AppData\Local\Google\Chrome",
        );
        e.verdict = verdict;
        e.motifs = vec![
            Motif {
                code: "reputation.malveillante".into(),
                source: Some("Anne".into()),
            },
            Motif {
                code: "permissions.etendues".into(),
                source: None,
            },
        ];
        e
    }

    #[test]
    fn champs_publics_seulement() {
        let c = construire(&extension(Verdict::ARetirer), 3, "0.2.0").unwrap();
        let valeurs: Vec<_> = c.champs.iter().map(|c| c.valeur.as_str()).collect();
        assert_eq!(
            valeurs,
            [
                "extensionChromium",
                ID,
                "reputation.malveillante, permissions.etendues",
                "3",
                "0.2.0"
            ]
        );
        // Ni libellé, ni chemin, ni nom de profil, ni source de motif.
        for interdit in ["Anne", "anne", "Martin", "Users", "Profile", "Chrome"] {
            assert!(!c.url.contains(interdit), "{interdit} dans {}", c.url);
        }
        assert!(c.url.starts_with(PREFIXE));
        assert!(url_autorisee(&c.url));
        assert!(
            c.url
                .contains("&identifiant=abcdefghijklmnopabcdefghijklmnop")
        );
        assert!(c.url.contains("&title=Contestation%20%3A%20abcd"));
    }

    #[test]
    fn verdicts_et_genres_refuses() {
        assert_eq!(
            construire(&extension(Verdict::Ok), 1, "0.1.0").unwrap_err(),
            Refus::VerdictNonConteste
        );
        assert!(construire(&extension(Verdict::AVerifier), 1, "0.1.0").is_ok());
        let mut entree = extension(Verdict::AVerifier);
        entree.genre = Genre::EntreeDemarrage;
        assert_eq!(
            construire(&entree, 1, "0.1.0").unwrap_err(),
            Refus::SansIdentifiantPublic
        );
    }

    #[test]
    fn identifiant_suspect_refuse() {
        let mut e = extension(Verdict::ARetirer);
        e.attributs
            .insert("id".into(), Valeur::Texte(r"C:\Users\anne\x".into()));
        assert_eq!(
            construire(&e, 1, "0.1.0").unwrap_err(),
            Refus::SansIdentifiantPublic
        );
        e.attributs.remove("id");
        assert!(construire(&e, 1, "0.1.0").is_err());
    }

    #[test]
    fn identifiants_firefox_et_outil() {
        let mut e = extension(Verdict::AVerifier);
        e.genre = Genre::ExtensionFirefox;
        e.attributs
            .insert("id".into(), Valeur::Texte("uBlock0@raymondhill.net".into()));
        let c = construire(&e, 1, "0.1.0").unwrap();
        assert!(c.url.contains("identifiant=uBlock0%40raymondhill.net"));
        assert!(url_autorisee(&c.url));
        e.genre = Genre::OutilAccesDistance;
        e.attributs
            .insert("id".into(), Valeur::Texte("anydesk".into()));
        assert!(construire(&e, 1, "0.1.0").is_ok());
    }

    #[test]
    fn liste_blanche_stricte() {
        assert!(url_autorisee(PREFIXE));
        assert!(url_autorisee(&format!("{PREFIXE}&genre=x&version=0.1.0")));
        assert!(!url_autorisee(
            "https://github.com/ValentinBertho/Diwall/issues/new"
        ));
        // L'ancien formulaire, dans le dépôt privé, n'est plus autorisé.
        assert!(!url_autorisee(
            "https://github.com/ValentinBertho/Diwall/issues/new?template=contestation.yml"
        ));
        assert!(!url_autorisee(
            "https://exemple.org/?template=contestation.yml"
        ));
        assert!(!url_autorisee(&format!("{PREFIXE}x")));
        assert!(!url_autorisee(&format!("{PREFIXE}&body=texte")));
        assert!(!url_autorisee(&format!("{PREFIXE}&genre=a b")));
        assert!(!url_autorisee(&format!("{PREFIXE}&genre=a#frag")));
        assert!(!url_autorisee(&format!("{PREFIXE}&genre")));
        assert!(!url_autorisee(
            "https://github.com.exemple.org/ValentinBertho/Diwall/issues/new?template=contestation.yml"
        ));
    }

    #[test]
    fn motifs_invalides_ecartes() {
        let mut e = extension(Verdict::ARetirer);
        e.motifs.push(Motif {
            code: "C:\\chemin".into(),
            source: None,
        });
        let c = construire(&e, 1, "0.1.0").unwrap();
        assert!(!c.champs[2].valeur.contains("chemin"));
    }
}
