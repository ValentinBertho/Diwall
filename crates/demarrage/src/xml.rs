//! Lecteur XML minimal pour les définitions de tâches planifiées.
//!
//! Pourquoi pas une crate : les fichiers de `System32\Tasks` n'utilisent
//! qu'un sous-ensemble simple (éléments, texte, entités, commentaires,
//! déclaration). Les attributs sont lus mais ignorés, les espaces de noms
//! réduits au nom local. Quelques dizaines de lignes, aucune dépendance, et
//! un comportement borné : profondeur ≤ [`PROFONDEUR_MAX`], jamais de
//! panique (vérifié par proptest).

/// Profondeur maximale acceptée (une tâche réelle dépasse rarement 6).
pub const PROFONDEUR_MAX: usize = 64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Noeud {
    /// Nom local (préfixe d'espace de noms retiré).
    pub nom: String,
    pub enfants: Vec<Noeud>,
    /// Texte direct (concaténé, entités décodées).
    pub texte: String,
}

impl Noeud {
    /// Premier enfant de ce nom (insensible à la casse).
    pub fn enfant(&self, nom: &str) -> Option<&Noeud> {
        self.enfants
            .iter()
            .find(|e| e.nom.eq_ignore_ascii_case(nom))
    }

    /// Suit un chemin d'enfants (`["RegistrationInfo", "Author"]`).
    pub fn chemin(&self, noms: &[&str]) -> Option<&Noeud> {
        noms.iter().try_fold(self, |n, nom| n.enfant(nom))
    }

    /// Texte rogné d'un descendant, s'il est non vide.
    pub fn texte_de(&self, noms: &[&str]) -> Option<String> {
        self.chemin(noms)
            .map(|n| n.texte.trim().to_owned())
            .filter(|t| !t.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErreurXml {
    #[error("encodage non reconnu")]
    Encodage,
    #[error("XML mal formé : {0}")]
    MalForme(&'static str),
}

/// Décode le contenu d'un fichier : UTF-16 (avec ou sans BOM, comme les
/// fichiers de tâches) ou UTF-8.
pub fn decoder(octets: &[u8]) -> Result<String, ErreurXml> {
    let utf16 = |o: &[u8], gros_boutiste: bool| {
        let unites: Vec<u16> = o
            .chunks_exact(2)
            .map(|p| {
                if gros_boutiste {
                    u16::from_be_bytes([p[0], p[1]])
                } else {
                    u16::from_le_bytes([p[0], p[1]])
                }
            })
            .collect();
        String::from_utf16(&unites).map_err(|_| ErreurXml::Encodage)
    };
    match octets {
        [0xFF, 0xFE, reste @ ..] => utf16(reste, false),
        [0xFE, 0xFF, reste @ ..] => utf16(reste, true),
        [0xEF, 0xBB, 0xBF, reste @ ..] => {
            String::from_utf8(reste.to_vec()).map_err(|_| ErreurXml::Encodage)
        }
        [b, 0, ..] if *b != 0 => utf16(octets, false),
        _ => String::from_utf8(octets.to_vec()).map_err(|_| ErreurXml::Encodage),
    }
}

fn decoder_entites(brut: &str) -> String {
    let mut sortie = String::with_capacity(brut.len());
    let mut reste = brut;
    while let Some(i) = reste.find('&') {
        sortie.push_str(&reste[..i]);
        let apres = &reste[i + 1..];
        let remplace = apres.find(';').filter(|&f| f <= 10).and_then(|f| {
            let nom = &apres[..f];
            let c = match nom {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => {
                    let code = if let Some(h) = nom.strip_prefix("#x").or(nom.strip_prefix("#X")) {
                        u32::from_str_radix(h, 16).ok()
                    } else {
                        nom.strip_prefix('#').and_then(|d| d.parse().ok())
                    };
                    code.and_then(char::from_u32)
                }
            };
            c.map(|c| (c, f))
        });
        match remplace {
            Some((c, f)) => {
                sortie.push(c);
                reste = &apres[f + 1..];
            }
            None => {
                sortie.push('&');
                reste = apres;
            }
        }
    }
    sortie.push_str(reste);
    sortie
}

fn nom_local(nom: &str) -> String {
    nom.rsplit(':').next().unwrap_or(nom).to_owned()
}

/// Analyse un document et renvoie son élément racine.
pub fn analyser(texte: &str) -> Result<Noeud, ErreurXml> {
    // Pile des éléments ouverts ; la racine finale est le premier fermé à
    // profondeur nulle.
    let mut pile: Vec<Noeud> = Vec::new();
    let mut racine: Option<Noeud> = None;
    let mut reste = texte;
    while !reste.is_empty() {
        let Some(i) = reste.find('<') else {
            if let Some(n) = pile.last_mut() {
                n.texte.push_str(&decoder_entites(reste));
            }
            break;
        };
        if i > 0
            && let Some(n) = pile.last_mut()
        {
            n.texte.push_str(&decoder_entites(&reste[..i]));
        }
        reste = &reste[i..];
        if let Some(r) = reste.strip_prefix("<!--") {
            let f = r.find("-->").ok_or(ErreurXml::MalForme("commentaire"))?;
            reste = &r[f + 3..];
        } else if let Some(r) = reste.strip_prefix("<![CDATA[") {
            let f = r.find("]]>").ok_or(ErreurXml::MalForme("CDATA"))?;
            if let Some(n) = pile.last_mut() {
                n.texte.push_str(&r[..f]);
            }
            reste = &r[f + 3..];
        } else if let Some(r) = reste.strip_prefix("<?") {
            let f = r.find("?>").ok_or(ErreurXml::MalForme("déclaration"))?;
            reste = &r[f + 2..];
        } else if let Some(r) = reste.strip_prefix("<!") {
            let f = r.find('>').ok_or(ErreurXml::MalForme("DOCTYPE"))?;
            reste = &r[f + 1..];
        } else if let Some(r) = reste.strip_prefix("</") {
            let f = r.find('>').ok_or(ErreurXml::MalForme("balise fermante"))?;
            let nom = nom_local(r[..f].trim());
            let n = pile
                .pop()
                .ok_or(ErreurXml::MalForme("fermeture orpheline"))?;
            if !n.nom.eq_ignore_ascii_case(&nom) {
                return Err(ErreurXml::MalForme("balises croisées"));
            }
            match pile.last_mut() {
                Some(parent) => parent.enfants.push(n),
                None => {
                    racine.get_or_insert(n);
                }
            }
            reste = &r[f + 1..];
        } else {
            // Balise ouvrante : chercher le `>` hors valeurs d'attribut.
            let r = &reste[1..];
            let mut guillemet: Option<char> = None;
            let mut fin = None;
            for (k, c) in r.char_indices() {
                match (guillemet, c) {
                    (Some(g), c) if c == g => guillemet = None,
                    (Some(_), _) => {}
                    (None, '"' | '\'') => guillemet = Some(c),
                    (None, '>') => {
                        fin = Some(k);
                        break;
                    }
                    _ => {}
                }
            }
            let f = fin.ok_or(ErreurXml::MalForme("balise ouvrante"))?;
            let contenu = &r[..f];
            let auto_fermante = contenu.ends_with('/');
            let contenu = contenu.trim_end_matches('/');
            let nom = contenu
                .split(|c: char| c.is_whitespace())
                .next()
                .filter(|n| !n.is_empty())
                .ok_or(ErreurXml::MalForme("nom de balise"))?;
            let n = Noeud {
                nom: nom_local(nom),
                ..Noeud::default()
            };
            if auto_fermante {
                match pile.last_mut() {
                    Some(parent) => parent.enfants.push(n),
                    None => {
                        racine.get_or_insert(n);
                    }
                }
            } else {
                if pile.len() >= PROFONDEUR_MAX {
                    return Err(ErreurXml::MalForme("profondeur"));
                }
                pile.push(n);
            }
            reste = &r[f + 1..];
        }
    }
    if !pile.is_empty() {
        return Err(ErreurXml::MalForme("élément non fermé"));
    }
    racine.ok_or(ErreurXml::MalForme("document vide"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TACHE: &str = r#"<?xml version="1.0" encoding="UTF-16"?>
<!-- commentaire -->
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Éditeur &amp; Cie</Author><URI>\Outil\Mise à jour</URI></RegistrationInfo>
  <Triggers><LogonTrigger><Enabled>true</Enabled></LogonTrigger><BootTrigger/></Triggers>
  <Actions Context="Author">
    <Exec><Command>"C:\a b\x.exe"</Command><Arguments>--x &gt; y &#233;&#x41;</Arguments></Exec>
  </Actions>
  <Data><![CDATA[<pas une balise>]]></Data>
</Task>"#;

    #[test]
    fn lecture_d_une_tache() {
        let t = analyser(TACHE).unwrap_or_default();
        assert_eq!(t.nom, "Task");
        assert_eq!(
            t.texte_de(&["RegistrationInfo", "Author"]),
            Some("Éditeur & Cie".into())
        );
        let declencheurs: Vec<&str> = t
            .enfant("Triggers")
            .map(|d| d.enfants.iter().map(|e| e.nom.as_str()).collect())
            .unwrap_or_default();
        assert_eq!(declencheurs, ["LogonTrigger", "BootTrigger"]);
        assert_eq!(
            t.texte_de(&["Actions", "Exec", "Command"]),
            Some("\"C:\\a b\\x.exe\"".into())
        );
        assert_eq!(
            t.texte_de(&["Actions", "Exec", "Arguments"]),
            Some("--x > y éA".into())
        );
        assert_eq!(t.texte_de(&["Data"]), Some("<pas une balise>".into()));
    }

    #[test]
    fn documents_invalides() {
        assert!(analyser("").is_err());
        assert!(analyser("<a><b></a></b>").is_err());
        assert!(analyser("<a>").is_err());
        assert!(analyser("</a>").is_err());
        assert!(analyser("<a attr='>'").is_err());
        assert_eq!(
            analyser("<a x='1>2'>t &inconnu; &</a>").map(|n| n.texte),
            Ok("t &inconnu; &".into())
        );
        let profond = "<a>".repeat(PROFONDEUR_MAX + 1);
        assert_eq!(analyser(&profond), Err(ErreurXml::MalForme("profondeur")));
    }

    #[test]
    fn decodage_utf16() {
        let mut le = vec![0xFF, 0xFE];
        le.extend("<a>é</a>".encode_utf16().flat_map(|u| u.to_le_bytes()));
        assert_eq!(decoder(&le), Ok("<a>é</a>".into()));
        let sans_bom: Vec<u8> = "<a/>"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        assert_eq!(decoder(&sans_bom), Ok("<a/>".into()));
        let mut be = vec![0xFE, 0xFF];
        be.extend("<a/>".encode_utf16().flat_map(|u| u.to_be_bytes()));
        assert_eq!(decoder(&be), Ok("<a/>".into()));
        assert_eq!(decoder(b"\xEF\xBB\xBF<a/>"), Ok("<a/>".into()));
        assert_eq!(decoder(&[0xFF, 0xFE, 0x00, 0xD8]), Err(ErreurXml::Encodage));
        assert_eq!(decoder(&[0xC3]), Err(ErreurXml::Encodage));
    }
}
