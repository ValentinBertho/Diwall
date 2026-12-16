//! Analyse du fichier `hosts` de Windows. Pure : reçoit les octets du
//! fichier, ne panique sur aucune entrée.

use std::collections::BTreeSet;
use std::net::IpAddr;

use crate::reseau::est_publique;

/// Domaines de mise à jour et d'éditeurs de sécurité : les bloquer ou les
/// rediriger empêche l'antivirus ou Windows Update de fonctionner, une
/// technique classique des logiciels malveillants. Un sous-domaine compte
/// (`www.malwarebytes.com`).
const DOMAINES_SECURITE: &[&str] = &[
    "windowsupdate.com",
    "windowsupdate.microsoft.com",
    "update.microsoft.com",
    "wdcp.microsoft.com",
    "wdcpalt.microsoft.com",
    "definitionupdates.microsoft.com",
    "smartscreen.microsoft.com",
    "smartscreen-prod.microsoft.com",
    "malwarebytes.com",
    "kaspersky.com",
    "kaspersky-labs.com",
    "eset.com",
    "avast.com",
    "avg.com",
    "bitdefender.com",
    "bitdefender.net",
    "norton.com",
    "symantec.com",
    "mcafee.com",
    "avira.com",
    "sophos.com",
    "trendmicro.com",
    "f-secure.com",
    "withsecure.com",
    "virustotal.com",
    "emsisoft.com",
    "adwcleaner.com",
    "hitmanpro.com",
];

/// Au-delà, les listes sont tronquées (fichiers de blocage de plusieurs
/// dizaines de milliers de lignes).
pub const MAX_LISTE: usize = 50;

/// Ce que le fichier contient d'utile au verdict.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AnalyseHosts {
    /// Domaines bloqués (redirigés vers 0.0.0.0 ou la boucle locale) :
    /// listes anti-publicité, en général voulues.
    pub entrees_blocage: usize,
    /// `domaine → ip` vers une adresse publique : détournement possible.
    pub redirections: BTreeSet<String>,
    /// `domaine → ip` vers une adresse du réseau local (NAS, développement).
    pub redirections_locales: BTreeSet<String>,
    /// Sites de sécurité bloqués ou redirigés.
    pub securite: BTreeSet<String>,
    /// Entrées non affichées faute de place.
    pub tronquees: usize,
}

fn domaine_securite(hote: &str) -> bool {
    DOMAINES_SECURITE.iter().any(|d| {
        hote == *d
            || hote
                .strip_suffix(d)
                .is_some_and(|debut| debut.ends_with('.'))
    })
}

/// Entrées présentes par défaut (ou ajoutées par Windows lui-même).
fn entree_systeme(hote: &str) -> bool {
    matches!(
        hote,
        "localhost" | "localhost.localdomain" | "ip6-localhost" | "ip6-loopback"
    )
}

/// Décode le fichier : UTF-8 (avec ou sans BOM) ou UTF-16 LE avec BOM ; le
/// reste est lu en remplaçant les octets invalides.
fn texte(octets: &[u8]) -> String {
    if let Some(reste) = octets.strip_prefix(&[0xFF, 0xFE]) {
        let unites: Vec<u16> = reste
            .chunks_exact(2)
            .map(|p| u16::from_le_bytes([p[0], p[1]]))
            .collect();
        return String::from_utf16_lossy(&unites);
    }
    let reste = octets.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(octets);
    String::from_utf8_lossy(reste).into_owned()
}

fn ajouter(liste: &mut BTreeSet<String>, tronquees: &mut usize, valeur: String) {
    if liste.len() < MAX_LISTE {
        liste.insert(valeur);
    } else if !liste.contains(&valeur) {
        *tronquees += 1;
    }
}

pub fn analyser(octets: &[u8]) -> AnalyseHosts {
    let mut a = AnalyseHosts::default();
    for ligne in texte(octets).lines() {
        let utile = ligne.split('#').next().unwrap_or("");
        let mut mots = utile.split_whitespace();
        let Some(ip) = mots.next() else { continue };
        let Ok(ip) = ip.parse::<IpAddr>() else {
            continue;
        };
        for hote in mots {
            let hote = hote.trim_end_matches('.').to_ascii_lowercase();
            if hote.is_empty() || entree_systeme(&hote) {
                continue;
            }
            let publique = est_publique(ip);
            let blocage = ip.is_unspecified() || ip.is_loopback();
            let fleche = format!("{hote} → {ip}");
            if domaine_securite(&hote) {
                ajouter(&mut a.securite, &mut a.tronquees, fleche.clone());
            }
            if blocage {
                a.entrees_blocage += 1;
            } else if publique {
                ajouter(&mut a.redirections, &mut a.tronquees, fleche);
            } else {
                ajouter(&mut a.redirections_locales, &mut a.tronquees, fleche);
            }
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEFAUT: &str = "# Copyright (c) 1993-2009 Microsoft Corp.\r\n#\r\n\
        # localhost name resolution is handled within DNS itself.\r\n\
        #\t127.0.0.1       localhost\r\n#\t::1             localhost\r\n";

    #[test]
    fn fichier_par_defaut_vide() {
        assert_eq!(analyser(DEFAUT.as_bytes()), AnalyseHosts::default());
        assert_eq!(
            analyser(b"127.0.0.1 localhost\n::1 localhost\n"),
            AnalyseHosts::default()
        );
    }

    #[test]
    fn blocages_redirections_et_securite() {
        let f = "0.0.0.0 ads.exemple.com tracker.exemple.net\n\
                 127.0.0.1 www.malwarebytes.com # bloqué\n\
                 203.0.113.7 www.banque.fr\n\
                 192.168.1.20 nas.maison\n\
                 pas-une-ip bidule\n\
                 0.0.0.0 faux-malwarebytes.com\n";
        let a = analyser(f.as_bytes());
        assert_eq!(a.entrees_blocage, 4);
        assert_eq!(
            a.redirections.iter().collect::<Vec<_>>(),
            ["www.banque.fr → 203.0.113.7"]
        );
        assert_eq!(a.redirections_locales.len(), 1);
        assert_eq!(
            a.securite.iter().collect::<Vec<_>>(),
            ["www.malwarebytes.com → 127.0.0.1"]
        );
    }

    #[test]
    fn utf16_et_bom() {
        let mut octets = vec![0xFF, 0xFE];
        for u in "8.8.8.8 update.microsoft.com\r\n".encode_utf16() {
            octets.extend(u.to_le_bytes());
        }
        let a = analyser(&octets);
        assert_eq!(a.redirections.len(), 1);
        assert_eq!(a.securite.len(), 1);
        let a = analyser(b"\xEF\xBB\xBF1.2.3.4 exemple.com");
        assert_eq!(a.redirections.len(), 1);
    }

    #[test]
    fn listes_tronquees() {
        let f: String = (0..MAX_LISTE + 5)
            .map(|i| format!("203.0.113.1 d{i}.exemple\n"))
            .collect();
        let a = analyser(f.as_bytes());
        assert_eq!(a.redirections.len(), MAX_LISTE);
        assert_eq!(a.tronquees, 5);
    }

    proptest::proptest! {
        #[test]
        fn jamais_de_panique(octets in proptest::collection::vec(proptest::num::u8::ANY, 0..400)) {
            let _ = analyser(&octets);
        }
    }
}
