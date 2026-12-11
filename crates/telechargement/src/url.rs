//! Analyse stricte d'une adresse `https://hote[:port]/chemin` (ou `http://`
//! pour les tests). Volontairement limitée : pas d'utilisateur, pas de
//! fragment, pas de caractère hors ASCII imprimable, hôte en lettres,
//! chiffres, points et tirets. Une adresse qui sort de ce cadre est refusée
//! plutôt qu'interprétée.

use crate::Erreur;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Schema {
    Https,
    Http,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Url {
    pub schema: Schema,
    pub hote: String,
    pub port: u16,
    /// Commence par `/` ; peut contenir une requête (`?…`).
    pub chemin: String,
}

impl Url {
    pub fn analyser(texte: &str) -> Result<Self, Erreur> {
        let (schema, reste) = if let Some(r) = texte.strip_prefix("https://") {
            (Schema::Https, r)
        } else if let Some(r) = texte.strip_prefix("http://") {
            (Schema::Http, r)
        } else {
            return Err(Erreur::Url("schéma non pris en charge"));
        };
        let (autorite, chemin) = match reste.find('/') {
            Some(i) => reste.split_at(i),
            None => (reste, "/"),
        };
        if !chemin.bytes().all(|o| o.is_ascii_graphic()) || chemin.contains('#') {
            return Err(Erreur::Url("chemin invalide"));
        }
        let (hote, port) = match autorite.rsplit_once(':') {
            Some((h, p)) => {
                let port: u16 = p.parse().map_err(|_| Erreur::Url("port invalide"))?;
                if port == 0 {
                    return Err(Erreur::Url("port invalide"));
                }
                (h, port)
            }
            None => (
                autorite,
                match schema {
                    Schema::Https => 443,
                    Schema::Http => 80,
                },
            ),
        };
        let hote_valide = !hote.is_empty()
            && hote.len() <= 253
            && hote
                .bytes()
                .all(|o| o.is_ascii_alphanumeric() || o == b'.' || o == b'-')
            && !hote.starts_with(['.', '-'])
            && !hote.ends_with(['.', '-']);
        if !hote_valide {
            return Err(Erreur::Url("hôte invalide"));
        }
        Ok(Self {
            schema,
            hote: hote.to_ascii_lowercase(),
            port,
            chemin: chemin.to_owned(),
        })
    }

    /// Valeur de l'en-tête `Host` (port omis quand il est celui par défaut).
    pub fn hote_entete(&self) -> String {
        match (self.schema, self.port) {
            (Schema::Https, 443) | (Schema::Http, 80) => self.hote.clone(),
            _ => format!("{}:{}", self.hote, self.port),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn adresse_de_publication() {
        let u = Url::analyser(crate::URL_BASE).unwrap();
        assert_eq!(u.schema, Schema::Https);
        assert_eq!(u.port, 443);
        assert_eq!(u.chemin, "/reputation/v1/base.json");
        assert_eq!(u.hote_entete(), u.hote);
    }

    #[test]
    fn port_explicite() {
        let u = Url::analyser("http://127.0.0.1:8123/b.json").unwrap();
        assert_eq!(u.schema, Schema::Http);
        assert_eq!(u.port, 8123);
        assert_eq!(u.hote_entete(), "127.0.0.1:8123");
        assert_eq!(Url::analyser("https://exemple.org").unwrap().chemin, "/");
    }

    #[test]
    fn adresses_refusees() {
        for texte in [
            "ftp://exemple.org/x",
            "https://",
            "https://user@exemple.org/",
            "https://exemple.org:0/",
            "https://exemple.org:99999/",
            "https://exemple.org/a b",
            "https://exemple.org/a#b",
            "https://exemple.org/é",
            "https://-exemple.org/",
            "https://[::1]/",
            "https://exemple.org\r\nX: y/",
        ] {
            assert!(Url::analyser(texte).is_err(), "{texte}");
        }
    }
}
