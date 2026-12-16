//! Classement des serveurs DNS et nettoyage des adresses de proxy. Fonctions
//! pures, sans accès au système.

use std::net::IpAddr;

/// Résolveurs DNS publics connus : saisis à la main pour la vitesse, la vie
/// privée ou le filtrage, ils ne signalent rien d'anormal.
const RESOLVEURS_CONNUS: &[&str] = &[
    // Google Public DNS
    "8.8.8.8",
    "8.8.4.4",
    "2001:4860:4860::8888",
    "2001:4860:4860::8844",
    // Cloudflare (dont filtrage malveillants / adultes)
    "1.1.1.1",
    "1.0.0.1",
    "1.1.1.2",
    "1.0.0.2",
    "1.1.1.3",
    "1.0.0.3",
    "2606:4700:4700::1111",
    "2606:4700:4700::1001",
    "2606:4700:4700::1112",
    "2606:4700:4700::1002",
    "2606:4700:4700::1113",
    "2606:4700:4700::1003",
    // Quad9
    "9.9.9.9",
    "149.112.112.112",
    "9.9.9.10",
    "149.112.112.10",
    "9.9.9.11",
    "149.112.112.11",
    "2620:fe::fe",
    "2620:fe::9",
    "2620:fe::10",
    "2620:fe::fe:10",
    "2620:fe::11",
    "2620:fe::fe:11",
    // OpenDNS (Cisco)
    "208.67.222.222",
    "208.67.220.220",
    "208.67.222.123",
    "208.67.220.123",
    "2620:119:35::35",
    "2620:119:53::53",
    // AdGuard DNS
    "94.140.14.14",
    "94.140.15.15",
    "94.140.14.15",
    "94.140.15.16",
    "94.140.14.140",
    "94.140.14.141",
    "2a10:50c0::ad1:ff",
    "2a10:50c0::ad2:ff",
    // DNS0.eu
    "193.110.81.0",
    "185.253.5.0",
    "193.110.81.9",
    "185.253.5.9",
    // FDN (French Data Network)
    "80.67.169.12",
    "80.67.169.40",
];

/// Nature d'un serveur DNS saisi à la main.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NatureDns {
    /// Réseau local, boucle locale, VPN d'entreprise (adresses privées).
    Local,
    /// Résolveur public connu.
    Connu,
    /// Adresse publique inconnue : c'est ainsi que les « DNS changers »
    /// détournent le trafic.
    Inconnu,
    /// Texte qui n'est pas une adresse IP.
    Invalide,
}

fn est_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                // 100.64.0.0/10 : partage d'adresses des opérateurs (et VPN
                // comme Tailscale).
                || (o[0] == 100 && (o[1] & 0xC0) == 64)
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || (s[0] & 0xFE00) == 0xFC00 // fc00::/7 (adresses locales uniques)
                || (s[0] & 0xFFC0) == 0xFE80 // fe80::/10 (lien local)
                || (s[0] & 0xFFC0) == 0xFEC0 // fec0::/10 (site local, ancien
            // réglage par défaut de Windows : fec0:0:0:ffff::1…)
        }
    }
}

/// Classe une adresse de serveur DNS.
pub fn nature_dns(texte: &str) -> NatureDns {
    // Une adresse IPv6 peut porter un identifiant de zone (`fe80::1%12`).
    let sans_zone = texte.split('%').next().unwrap_or(texte);
    let Ok(ip) = sans_zone.parse::<IpAddr>() else {
        return NatureDns::Invalide;
    };
    if est_local(ip) {
        return NatureDns::Local;
    }
    let connu = RESOLVEURS_CONNUS
        .iter()
        .filter_map(|r| r.parse::<IpAddr>().ok())
        .any(|r| r == ip);
    if connu {
        NatureDns::Connu
    } else {
        NatureDns::Inconnu
    }
}

/// Découpe une valeur `NameServer` du registre (séparateurs : virgule,
/// espace ou point-virgule selon les versions de Windows).
pub fn serveurs_dns(valeur: &str) -> Vec<String> {
    valeur
        .split([',', ' ', ';', '\n'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

/// L'adresse IP est-elle publique (ni locale, ni non spécifiée) ? Sert au
/// fichier `hosts`.
pub fn est_publique(ip: IpAddr) -> bool {
    !est_local(ip)
}

/// Retire d'une adresse de proxy ou d'une URL les identifiants éventuels
/// (`http://utilisateur:motdepasse@hote:port` → `http://hote:port`), pour ne
/// jamais les afficher, les journaliser ni les conserver dans l'historique.
pub fn sans_identifiants(adresse: &str) -> String {
    // Une valeur ProxyServer peut lister plusieurs protocoles :
    // `http=hote:80;https=hote:443`.
    adresse
        .split(';')
        .map(|partie| {
            let (prefixe, reste) = match partie.find("://") {
                Some(i) => partie.split_at(i + 3),
                None => match partie.find('=') {
                    Some(i) => partie.split_at(i + 1),
                    None => ("", partie),
                },
            };
            // L'autorité s'arrête au premier « / », « ? » ou « # ».
            let fin = reste.find(['/', '?', '#']).unwrap_or(reste.len());
            let (autorite, chemin) = reste.split_at(fin);
            let hote = autorite.rsplit('@').next().unwrap_or(autorite);
            format!("{prefixe}{hote}{chemin}")
        })
        .collect::<Vec<_>>()
        .join(";")
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classement_des_serveurs_dns() {
        assert_eq!(nature_dns("192.168.1.1"), NatureDns::Local);
        assert_eq!(nature_dns("10.0.0.53"), NatureDns::Local);
        assert_eq!(nature_dns("100.100.100.100"), NatureDns::Local);
        assert_eq!(nature_dns("fe80::1%12"), NatureDns::Local);
        assert_eq!(nature_dns("fec0:0:0:ffff::1"), NatureDns::Local);
        assert_eq!(nature_dns("1.1.1.1"), NatureDns::Connu);
        assert_eq!(nature_dns("2620:FE::FE"), NatureDns::Connu);
        assert_eq!(nature_dns("2001:4860:4860:0:0:0:0:8888"), NatureDns::Connu);
        assert_eq!(nature_dns("85.255.112.36"), NatureDns::Inconnu);
        assert_eq!(nature_dns("pas-une-ip"), NatureDns::Invalide);
    }

    #[test]
    fn decoupage_de_nameserver() {
        assert_eq!(serveurs_dns("1.1.1.1,8.8.8.8"), ["1.1.1.1", "8.8.8.8"]);
        assert_eq!(serveurs_dns(" 1.1.1.1  9.9.9.9 "), ["1.1.1.1", "9.9.9.9"]);
        assert!(serveurs_dns("").is_empty());
    }

    #[test]
    fn identifiants_retires_des_proxies() {
        assert_eq!(sans_identifiants("proxy.local:8080"), "proxy.local:8080");
        assert_eq!(
            sans_identifiants("http://jean:secret@proxy.local:3128"),
            "http://proxy.local:3128"
        );
        assert_eq!(
            sans_identifiants("http=a:b@h1:80;https=h2:443"),
            "http=h1:80;https=h2:443"
        );
        assert_eq!(
            sans_identifiants("http://u:p@pac.exemple/proxy.pac?x=@y"),
            "http://pac.exemple/proxy.pac?x=@y"
        );
    }

    proptest::proptest! {
        #[test]
        fn jamais_de_panique(s in ".{0,200}") {
            let _ = nature_dns(&s);
            let _ = serveurs_dns(&s);
            let _ = sans_identifiants(&s);
        }
    }
}
