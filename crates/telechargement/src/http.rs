//! HTTP/1.1 réduit au strict nécessaire : une requête `GET` et la lecture de
//! sa réponse (`200` seulement, corps en `Content-Length`, en `chunked` ou
//! jusqu'à la fermeture). Pas de redirection, pas de compression (on ne la
//! demande pas : une réponse compressée est refusée).
//!
//! Le parseur lit par une fonction `lire` fournie par l'appelant (délai et
//! annulation y sont gérés) ; il ne panique sur aucune entrée et borne tout
//! ce qu'il garde en mémoire.

use crate::Erreur;
use crate::url::Url;

/// Taille maximale de la ligne d'état et des en-têtes.
const ENTETES_MAX: usize = 16 * 1024;

/// Texte exact de la requête. Rien qui identifie le poste ou l'utilisateur :
/// pas de version de Diwall, pas de langue, pas d'en-tête conditionnel
/// (`If-None-Match` peut servir de pisteur, `If-Modified-Since` révélerait
/// la révision déjà présente).
pub fn requete(url: &Url) -> Vec<u8> {
    format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: Diwall\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        url.chemin,
        url.hote_entete()
    )
    .into_bytes()
}

/// Source d'octets : `Ok(0)` signifie fin du flux.
pub type Lire<'a> = dyn FnMut(&mut [u8]) -> Result<usize, Erreur> + 'a;

/// Tampon de lecture : octets reçus mais pas encore consommés.
struct Tampon<'a, 'b> {
    lire: &'a mut Lire<'b>,
    octets: Vec<u8>,
    fin: bool,
}

impl Tampon<'_, '_> {
    /// Lit un morceau de plus ; `false` en fin de flux.
    fn remplir(&mut self) -> Result<bool, Erreur> {
        if self.fin {
            return Ok(false);
        }
        let mut morceau = [0u8; 8192];
        let n = (self.lire)(&mut morceau)?;
        if n == 0 {
            self.fin = true;
            return Ok(false);
        }
        self.octets
            .extend_from_slice(morceau.get(..n).ok_or(Erreur::Reponse("lecture"))?);
        Ok(true)
    }

    /// Ligne terminée par CRLF (sans le CRLF), bornée à `max` octets.
    fn ligne(&mut self, max: usize) -> Result<Vec<u8>, Erreur> {
        loop {
            if let Some(i) = self.octets.windows(2).position(|w| w == b"\r\n") {
                let ligne: Vec<u8> = self.octets.drain(..i + 2).take(i).collect();
                return Ok(ligne);
            }
            if self.octets.len() > max {
                return Err(Erreur::Reponse("ligne trop longue"));
            }
            if !self.remplir()? {
                return Err(Erreur::Reponse("réponse tronquée"));
            }
        }
    }

    /// Exactement `n` octets, ajoutés à `corps`.
    fn exactement(&mut self, n: usize, corps: &mut Vec<u8>) -> Result<(), Erreur> {
        while self.octets.len() < n {
            if !self.remplir()? {
                return Err(Erreur::Reponse("corps tronqué"));
            }
        }
        corps.extend(self.octets.drain(..n));
        Ok(())
    }
}

#[derive(Debug, Default)]
struct Entetes {
    longueur: Option<usize>,
    morceaux: bool,
}

fn analyser_statut(ligne: &[u8]) -> Result<u16, Erreur> {
    let texte = std::str::from_utf8(ligne).map_err(|_| Erreur::Reponse("ligne d'état"))?;
    let mut parties = texte.splitn(3, ' ');
    let version = parties.next().unwrap_or_default();
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(Erreur::Reponse("version HTTP"));
    }
    let code = parties.next().unwrap_or_default();
    if code.len() != 3 {
        return Err(Erreur::Reponse("code d'état"));
    }
    code.parse().map_err(|_| Erreur::Reponse("code d'état"))
}

fn analyser_entetes(tampon: &mut Tampon<'_, '_>) -> Result<Entetes, Erreur> {
    let mut entetes = Entetes::default();
    let mut total = 0usize;
    loop {
        let ligne = tampon.ligne(ENTETES_MAX)?;
        total = total.saturating_add(ligne.len() + 2);
        if total > ENTETES_MAX {
            return Err(Erreur::Reponse("en-têtes trop longs"));
        }
        if ligne.is_empty() {
            return Ok(entetes);
        }
        let texte = std::str::from_utf8(&ligne).map_err(|_| Erreur::Reponse("en-tête"))?;
        let Some((nom, valeur)) = texte.split_once(':') else {
            return Err(Erreur::Reponse("en-tête"));
        };
        let valeur = valeur.trim();
        match nom.trim().to_ascii_lowercase().as_str() {
            "content-length" => {
                let n: usize = valeur
                    .parse()
                    .map_err(|_| Erreur::Reponse("Content-Length"))?;
                // Deux longueurs différentes : réponse ambiguë, refusée.
                if entetes.longueur.is_some_and(|l| l != n) {
                    return Err(Erreur::Reponse("Content-Length"));
                }
                entetes.longueur = Some(n);
            }
            "transfer-encoding" => {
                if valeur.eq_ignore_ascii_case("chunked") {
                    entetes.morceaux = true;
                } else if !valeur.eq_ignore_ascii_case("identity") {
                    return Err(Erreur::Reponse("Transfer-Encoding"));
                }
            }
            "content-encoding" if !valeur.eq_ignore_ascii_case("identity") => {
                return Err(Erreur::Reponse("Content-Encoding"));
            }
            _ => {}
        }
    }
}

/// Lit la réponse et renvoie son corps si le statut est `200`.
pub fn lire_reponse(lire: &mut Lire<'_>, taille_max: usize) -> Result<Vec<u8>, Erreur> {
    let mut tampon = Tampon {
        lire,
        octets: Vec::new(),
        fin: false,
    };
    let statut = analyser_statut(&tampon.ligne(ENTETES_MAX)?)?;
    let entetes = analyser_entetes(&mut tampon)?;
    if statut != 200 {
        return Err(Erreur::Http(statut));
    }

    let mut corps = Vec::new();
    if entetes.morceaux {
        loop {
            let ligne = tampon.ligne(1024)?;
            let texte = std::str::from_utf8(&ligne).map_err(|_| Erreur::Reponse("morceau"))?;
            let taille_hex = texte.split(';').next().unwrap_or_default().trim();
            if taille_hex.is_empty() || taille_hex.len() > 16 {
                return Err(Erreur::Reponse("morceau"));
            }
            let taille =
                usize::from_str_radix(taille_hex, 16).map_err(|_| Erreur::Reponse("morceau"))?;
            if taille == 0 {
                // Les en-têtes de fin éventuels sont ignorés : la connexion
                // est fermée juste après.
                return Ok(corps);
            }
            if taille > taille_max.saturating_sub(corps.len()) {
                return Err(Erreur::TropGrand);
            }
            tampon.exactement(taille, &mut corps)?;
            let mut fin = Vec::with_capacity(2);
            tampon.exactement(2, &mut fin)?;
            if fin != b"\r\n" {
                return Err(Erreur::Reponse("morceau"));
            }
        }
    } else if let Some(n) = entetes.longueur {
        if n > taille_max {
            return Err(Erreur::TropGrand);
        }
        tampon.exactement(n, &mut corps)?;
        Ok(corps)
    } else {
        // Ni longueur ni morceaux : le corps va jusqu'à la fermeture. Une
        // troncature est sans danger : la signature la refusera.
        loop {
            if tampon.octets.len() > taille_max {
                return Err(Erreur::TropGrand);
            }
            if !tampon.remplir()? {
                return Ok(std::mem::take(&mut tampon.octets));
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Source qui livre `octets` par morceaux de `pas` octets.
    fn depuis(octets: &[u8], pas: usize) -> impl FnMut(&mut [u8]) -> Result<usize, Erreur> + '_ {
        let mut pos = 0;
        move |buf: &mut [u8]| {
            let n = pas.max(1).min(buf.len()).min(octets.len() - pos);
            buf[..n].copy_from_slice(&octets[pos..pos + n]);
            pos += n;
            Ok(n)
        }
    }

    fn lire(octets: &[u8], max: usize) -> Result<Vec<u8>, Erreur> {
        let mut source = depuis(octets, 8192);
        let r = lire_reponse(&mut source, max);
        // Le découpage de la lecture ne change jamais le résultat.
        for pas in [1, 3] {
            let mut source = depuis(octets, pas);
            assert_eq!(
                format!("{r:?}"),
                format!("{:?}", lire_reponse(&mut source, max))
            );
        }
        r
    }

    #[test]
    fn requete_minimale() {
        let url = Url::analyser("https://exemple.org/reputation/v1/base.json").unwrap();
        assert_eq!(
            String::from_utf8(requete(&url)).unwrap(),
            "GET /reputation/v1/base.json HTTP/1.1\r\nHost: exemple.org\r\nUser-Agent: Diwall\r\nAccept: */*\r\nConnection: close\r\n\r\n"
        );
    }

    #[test]
    fn corps_avec_longueur() {
        let r = b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nContent-Type: application/json\r\n\r\nbonjour";
        assert_eq!(lire(r, 100).unwrap(), b"bonjo");
    }

    #[test]
    fn corps_par_morceaux() {
        let r = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nbonj\r\n3;x=y\r\nour\r\n0\r\nFin: 1\r\n\r\n";
        assert_eq!(lire(r, 100).unwrap(), b"bonjour");
    }

    #[test]
    fn corps_jusqu_a_la_fermeture() {
        let r = b"HTTP/1.0 200 OK\r\n\r\nbonjour";
        assert_eq!(lire(r, 100).unwrap(), b"bonjour");
    }

    #[test]
    fn statut_autre_que_200() {
        let r = b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n";
        assert!(matches!(lire(r, 100), Err(Erreur::Http(404))));
        let r = b"HTTP/1.1 301 Moved\r\nLocation: http://ailleurs/\r\n\r\n";
        assert!(matches!(lire(r, 100), Err(Erreur::Http(301))));
    }

    #[test]
    fn trop_grand() {
        let r = b"HTTP/1.1 200 OK\r\nContent-Length: 101\r\n\r\n";
        assert!(matches!(lire(r, 100), Err(Erreur::TropGrand)));
        let r = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n65\r\n";
        assert!(matches!(lire(r, 100), Err(Erreur::TropGrand)));
        let mut r = b"HTTP/1.1 200 OK\r\n\r\n".to_vec();
        r.extend(std::iter::repeat_n(b'x', 101));
        assert!(matches!(lire(&r, 100), Err(Erreur::TropGrand)));
    }

    #[test]
    fn reponses_refusees() {
        for r in [
            &b"HTTP/1.1 200 OK\r\nContent-Encoding: gzip\r\n\r\n"[..],
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: gzip\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nContent-Length: 3\r\n\r\nabc",
            b"HTTP/1.1 200 OK\r\nContent-Length: -1\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nContent-Length: 10\r\n\r\ncourt",
            b"HTTP/2 200\r\n\r\n",
            b"SSH-2.0-OpenSSH\r\n",
            b"HTTP/1.1 2000 OK\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nSansDeuxPoints\r\n\r\n",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\nzz\r\n",
            b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n2\r\nabXX\r\n0\r\n\r\n",
            b"HTTP/1.1 200 OK\r\n",
            b"",
        ] {
            assert!(lire(r, 100).is_err(), "{}", String::from_utf8_lossy(r));
        }
    }

    #[test]
    fn entetes_bornes() {
        let mut r = b"HTTP/1.1 200 OK\r\n".to_vec();
        for _ in 0..2000 {
            r.extend_from_slice(b"X-Bourrage: aaaaaaaaaa\r\n");
        }
        assert!(matches!(lire(&r, 100), Err(Erreur::Reponse(_))));
    }

    proptest! {
        #[test]
        fn octets_arbitraires_sans_panique(octets in proptest::collection::vec(any::<u8>(), 0..4096)) {
            let mut source = depuis(&octets, 7);
            let _ = lire_reponse(&mut source, 1024);
        }

        #[test]
        fn reponses_plausibles_sans_panique(
            statut in "[0-9]{3}",
            entetes in proptest::collection::vec(("[A-Za-z-]{1,20}", "[ -~]{0,30}"), 0..6),
            corps in proptest::collection::vec(any::<u8>(), 0..512),
        ) {
            let mut r = format!("HTTP/1.1 {statut} X\r\n").into_bytes();
            for (n, v) in entetes {
                r.extend(format!("{n}: {v}\r\n").into_bytes());
            }
            r.extend_from_slice(b"\r\n");
            r.extend(corps);
            let mut source = depuis(&r, 13);
            let _ = lire_reponse(&mut source, 256);
        }
    }
}
