//! Module « Réglages modifiés » : un élément par contrôle.

use std::collections::BTreeSet;
use std::path::Path;

use noyau::{
    Avertissement, CleElement, Contexte, Element, Environnement, ErreurModule, ErreurRegistre,
    EtatAntivirus, Genre, Module, Motif, Registre, Ruche, SortieModule, Valeur, Verdict, codes,
};

use crate::certificats::{empreinte_valide, est_racine_windows, nom_certificat};
use crate::hosts;
use crate::reseau::{NatureDns, nature_dns, sans_identifiants, serveurs_dns};

pub const ID_MODULE: &str = "reglages";

/// Identifiants des contrôles (dernier segment de la clé de l'élément, et
/// clé de traduction `reglage.<id>` du libellé).
pub mod id {
    pub const DEFENDER: &str = "defender";
    pub const EXCLUSIONS: &str = "exclusionsDefender";
    pub const PROXY: &str = "proxy";
    pub const DNS: &str = "dns";
    pub const HOSTS: &str = "hosts";
    pub const CERTIFICATS: &str = "certificatsRacine";
    pub const NAVIGATEURS: &str = "pagesImposees";
    pub const PARE_FEU: &str = "pareFeu";
    pub const STRATEGIES_NAVIGATEURS: &str = "strategiesNavigateurs";
}

/// Codes propres à ce module (motifs de verdict).
pub mod code {
    pub const DEFENDER_DESACTIVE: &str = "defenderDesactive";
    /// Le Centre de sécurité ne voit aucun antivirus actif et à jour.
    pub const ANTIVIRUS_INACTIF: &str = "antivirusInactif";
    pub const ANTIVIRUS_EN_PAUSE: &str = "antivirusEnPause";
    pub const EXCLUSIONS_DEFENDER: &str = "exclusionsDefender";
    pub const EXCLUSION_LARGE: &str = "exclusionLarge";
    pub const PROXY_ACTIF: &str = "proxyActif";
    pub const SCRIPT_PROXY: &str = "scriptProxy";
    pub const DNS_INCONNU: &str = "dnsInconnu";
    pub const HOSTS_REDIRECTION: &str = "hostsRedirection";
    pub const HOSTS_SECURITE: &str = "hostsSecurite";
    pub const CERTIFICAT_AJOUTE: &str = "certificatRacineAjoute";
    /// Informatif : certificat d'un antivirus installé sur ce PC.
    pub const CERTIFICAT_ANTIVIRUS: &str = "certificatAntivirus";
    pub const PAGE_IMPOSEE: &str = "pageImposee";
    pub const PARE_FEU_DESACTIVE: &str = "pareFeuDesactive";
    pub const STRATEGIES_NAVIGATEURS: &str = "strategiesNavigateurs";
}

/// Noms des attributs.
pub mod attr {
    /// `conforme` (état d'origine), `modifie` ou `nonLu`.
    pub const CONSTAT: &str = "constat";
    pub const DESACTIVATIONS: &str = "desactivations";
    /// `code.etatAntivirus.*`, d'après le Centre de sécurité de Windows.
    pub const ETAT_ANTIVIRUS: &str = "etatAntivirus";
    pub const CHEMINS_EXCLUS: &str = "cheminsExclus";
    pub const EXTENSIONS_EXCLUES: &str = "extensionsExclues";
    pub const PROCESSUS_EXCLUS: &str = "processusExclus";
    pub const PROXY_ACTIF: &str = "proxyActif";
    pub const SERVEUR_PROXY: &str = "serveurProxy";
    pub const SCRIPT_PROXY: &str = "scriptProxy";
    pub const SERVEURS_DNS: &str = "serveursDns";
    pub const SERVEURS_DNS_INCONNUS: &str = "serveursDnsInconnus";
    pub const REDIRECTIONS: &str = "redirections";
    pub const REDIRECTIONS_LOCALES: &str = "redirectionsLocales";
    pub const SITES_SECURITE: &str = "sitesSecurite";
    pub const ENTREES_BLOCAGE: &str = "entreesBlocage";
    pub const ENTREES_NON_AFFICHEES: &str = "entreesNonAffichees";
    pub const CERTIFICATS: &str = "certificats";
    pub const PAGE_ACCUEIL: &str = "pageAccueil";
    pub const MOTEUR_RECHERCHE: &str = "moteurRecherche";
    pub const PAGES_DEMARRAGE: &str = "pagesDemarrage";
    pub const PROFILS_DESACTIVES: &str = "profilsDesactives";
    pub const PROFILS_PAR_STRATEGIE: &str = "profilsParStrategie";
    pub const REGLES_ENTRANTES: &str = "reglesEntrantes";
    /// « Navigateur : nom de la stratégie », sans sa valeur.
    pub const STRATEGIES: &str = "strategies";
    /// Gestion du poste par une organisation (`code.gestionPoste.*`) ;
    /// ensemble vide = PC personnel.
    pub const GESTION_POSTE: &str = "gestionPoste";
}

const CONFORME: &str = "conforme";
const MODIFIE: &str = "modifie";
const NON_LU: &str = "nonLu";

const STRATEGIES_DEFENDER: &str = r"SOFTWARE\Policies\Microsoft\Windows Defender";
const CLE_DEFENDER: &str = r"SOFTWARE\Microsoft\Windows Defender";
const CLE_INTERNET: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
const CLES_DNS: &[&str] = &[
    r"SYSTEM\CurrentControlSet\Services\Tcpip\Parameters",
    r"SYSTEM\CurrentControlSet\Services\Tcpip6\Parameters",
];

/// Réglages de stratégie qui coupent une protection de Defender :
/// (sous-clé relative aux stratégies, valeur, code affiché).
const COUPURES_DEFENDER: &[(&str, &str, &str)] = &[
    ("", "DisableAntiSpyware", "antiSpyware"),
    ("", "DisableAntiVirus", "antivirus"),
    (
        "Real-Time Protection",
        "DisableRealtimeMonitoring",
        "tempsReel",
    ),
    (
        "Real-Time Protection",
        "DisableBehaviorMonitoring",
        "comportement",
    ),
    (
        "Real-Time Protection",
        "DisableOnAccessProtection",
        "accesFichiers",
    ),
    (
        "Real-Time Protection",
        "DisableIOAVProtection",
        "telechargements",
    ),
    ("Real-Time Protection", "DisableScriptScanning", "scripts"),
    ("Spynet", "DisableBlockAtFirstSeen", "protectionCloud"),
];

/// Navigateurs dont les stratégies sont lues : (nom affiché, clé).
const NAVIGATEURS_CHROMIUM: &[(&str, &str)] = &[
    ("Chrome", r"SOFTWARE\Policies\Google\Chrome"),
    ("Edge", r"SOFTWARE\Policies\Microsoft\Edge"),
    ("Brave", r"SOFTWARE\Policies\BraveSoftware\Brave"),
];
const STRATEGIES_FIREFOX: &str = r"SOFTWARE\Policies\Mozilla\Firefox";

/// Sous-clé des stratégies Chromium où Diwall écrit ses blocages.
const LISTE_BLOCAGE: &str = "ExtensionInstallBlocklist";

#[derive(Debug, Default, Clone)]
pub struct ModuleReglages {
    /// Blocages posés par Diwall et toujours en vigueur : (clé de registre,
    /// identifiant d'extension), en minuscules.
    blocages: BTreeSet<(String, String)>,
}

impl ModuleReglages {
    /// Blocages d'extensions que Diwall a lui-même écrits, d'après ses
    /// sauvegardes : il ne les signale pas comme une règle inconnue.
    pub fn avec_blocages(mut self, blocages: impl IntoIterator<Item = (String, String)>) -> Self {
        self.blocages = blocages
            .into_iter()
            .map(|(cle, id)| (cle.to_lowercase(), id.trim().to_lowercase()))
            .collect();
        self
    }
}

fn chemin_reg(ruche: Ruche, chemin: &str) -> String {
    match ruche {
        Ruche::Utilisateur => format!(r"HKCU\{chemin}"),
        Ruche::Machine => format!(r"HKLM\{chemin}"),
    }
}

/// Lectures du registre avec avertissement en cas d'erreur : `None` signale
/// une lecture impossible (et non une clé absente).
struct Lecteur<'a> {
    reg: &'a dyn Registre,
    avert: &'a mut Vec<Avertissement>,
}

impl Lecteur<'_> {
    fn noter<T>(&mut self, ruche: Ruche, chemin: &str, r: Result<T, ErreurRegistre>) -> Option<T> {
        match r {
            Ok(v) => Some(v),
            Err(e) => {
                tracing::debug!("clé illisible");
                self.avert.push(Avertissement::new(
                    e.code(ruche),
                    Some(chemin_reg(ruche, chemin)),
                    e.to_string(),
                ));
                None
            }
        }
    }

    fn entier(&mut self, ruche: Ruche, chemin: &str, nom: &str) -> Option<Option<u64>> {
        let r = self.reg.valeur_entier(ruche, chemin, nom);
        self.noter(ruche, chemin, r)
    }

    fn texte(&mut self, ruche: Ruche, chemin: &str, nom: &str) -> Option<Option<String>> {
        let r = self.reg.valeur_texte(ruche, chemin, nom);
        self.noter(ruche, chemin, r)
            .map(|v| v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()))
    }

    fn textes(&mut self, ruche: Ruche, chemin: &str) -> Option<Vec<(String, String)>> {
        let r = self.reg.valeurs_texte(ruche, chemin);
        self.noter(ruche, chemin, r).map(Option::unwrap_or_default)
    }

    fn noms(&mut self, ruche: Ruche, chemin: &str) -> Option<Vec<String>> {
        let r = self.reg.noms_valeurs(ruche, chemin);
        self.noter(ruche, chemin, r).map(Option::unwrap_or_default)
    }

    fn sous_cles(&mut self, ruche: Ruche, chemin: &str) -> Option<Vec<String>> {
        let r = self.reg.sous_cles(ruche, chemin);
        self.noter(ruche, chemin, r).map(Option::unwrap_or_default)
    }
}

fn element(id: &str) -> Element {
    // Libellé technique : l'interface le traduit (`reglage.<id>`).
    Element::nouveau(
        CleElement::nouvelle(Genre::ReglageSysteme, &[id]),
        Genre::ReglageSysteme,
        id,
    )
}

fn motif(code: &str, source: Option<String>) -> Motif {
    Motif {
        code: code.to_owned(),
        source,
    }
}

/// Au plus un motif par code : les cas (serveurs, entrées…) sont regroupés
/// dans la source, tronquée au-delà de quelques-uns.
fn motif_groupe<'a>(e: &mut Element, code: &str, cas: impl IntoIterator<Item = &'a String>) {
    const MAX: usize = 3;
    let cas: Vec<&String> = cas.into_iter().collect();
    if cas.is_empty() {
        return;
    }
    let mut source = cas
        .iter()
        .take(MAX)
        .map(|c| c.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    if cas.len() > MAX {
        source.push_str(&format!(" (+{})", cas.len() - MAX));
    }
    e.motifs.push(motif(code, Some(source)));
}

fn ensemble(v: BTreeSet<String>) -> Valeur {
    Valeur::Ensemble(v)
}

/// Fixe constat et verdict d'après la lecture et les motifs relevés.
fn conclure(mut e: Element, lu: bool, modifie: bool) -> Element {
    let constat = if !lu {
        NON_LU
    } else if modifie || !e.motifs.is_empty() {
        MODIFIE
    } else {
        CONFORME
    };
    e = e.attribut_suivi(attr::CONSTAT, constat);
    e.verdict = if !e.motifs.is_empty() {
        Verdict::AVerifier
    } else if lu {
        Verdict::Ok
    } else {
        Verdict::NonEvalue
    };
    e
}

fn defender(l: &mut Lecteur, env: &Environnement) -> Element {
    let mut lu = true;
    let mut coupures = BTreeSet::new();
    for (sous, valeur, code_aff) in COUPURES_DEFENDER {
        let cle = if sous.is_empty() {
            STRATEGIES_DEFENDER.to_owned()
        } else {
            format!(r"{STRATEGIES_DEFENDER}\{sous}")
        };
        match l.entier(Ruche::Machine, &cle, valeur) {
            Some(Some(1)) => {
                coupures.insert((*code_aff).to_owned());
            }
            Some(_) => {}
            None => lu = false,
        }
    }
    let mut e = element(id::DEFENDER);
    if !coupures.is_empty() {
        e.motifs.push(motif(code::DEFENDER_DESACTIVE, None));
    }
    // Les stratégies ne disent rien d'une protection coupée à la main dans
    // Sécurité Windows : seul le Centre de sécurité connaît l'état réel.
    let etat = match env.poste.antivirus {
        Some(EtatAntivirus::Actif) => Valeur::from("actif"),
        Some(EtatAntivirus::Insuffisant) => {
            e.motifs.push(motif(code::ANTIVIRUS_INACTIF, None));
            Valeur::from("insuffisant")
        }
        Some(EtatAntivirus::EnPause) => {
            e.motifs.push(motif(code::ANTIVIRUS_EN_PAUSE, None));
            Valeur::from("enPause")
        }
        None => {
            lu = false;
            Valeur::Inconnu
        }
    };
    let e = e
        .attribut_suivi(attr::DESACTIVATIONS, ensemble(coupures))
        .attribut_suivi(attr::ETAT_ANTIVIRUS, etat);
    conclure(e, lu, false)
}

/// Exclusion qui soustrait une large part du disque à l'analyse : lecteur
/// entier, dossiers où atterrissent les téléchargements, ou extensions de
/// programmes et de scripts.
fn exclusion_large(chemin: &str) -> bool {
    let c = chemin
        .trim()
        .trim_end_matches(['\\', '/'])
        .to_ascii_lowercase();
    let lecteur = c.len() == 2 && c.ends_with(':');
    let dossier_sensible = [
        "\\temp",
        "\\tmp",
        "\\downloads",
        "\\téléchargements",
        "\\appdata",
        "\\users",
        "\\programdata",
        "\\windows",
    ]
    .iter()
    .any(|d| c.ends_with(d))
        || c.contains("%temp%")
        || c.contains("%appdata%")
        || c.contains("%userprofile%");
    lecteur || dossier_sensible || c.is_empty() || c == "*"
}

fn extension_large(ext: &str) -> bool {
    let e = ext
        .trim()
        .trim_start_matches(['*', '.'])
        .to_ascii_lowercase();
    matches!(
        e.as_str(),
        "exe"
            | "dll"
            | "scr"
            | "com"
            | "bat"
            | "cmd"
            | "ps1"
            | "vbs"
            | "js"
            | "jse"
            | "msi"
            | "hta"
            | "lnk"
            | "sys"
    )
}

fn exclusions(l: &mut Lecteur, env: &Environnement) -> Element {
    let mut lu = true;
    let mut chemins = BTreeSet::new();
    let mut exts = BTreeSet::new();
    let mut procs = BTreeSet::new();
    let mut larges = Vec::new();
    for racine in [CLE_DEFENDER, STRATEGIES_DEFENDER] {
        for (sous, cible) in [("Paths", 0), ("Extensions", 1), ("Processes", 2)] {
            let cle = format!(r"{racine}\Exclusions\{sous}");
            let Some(noms) = l.noms(Ruche::Machine, &cle) else {
                lu = false;
                continue;
            };
            for nom in noms.into_iter().filter(|n| !n.trim().is_empty()) {
                match cible {
                    0 => {
                        let affiche = env.chemin_affiche(Path::new(&nom));
                        if exclusion_large(&nom) || exclusion_large(&affiche) {
                            larges.push(affiche.clone());
                        }
                        chemins.insert(affiche);
                    }
                    1 => {
                        if extension_large(&nom) {
                            larges.push(nom.clone());
                        }
                        exts.insert(nom);
                    }
                    _ => {
                        let affiche = env.chemin_affiche(Path::new(&nom));
                        procs.insert(affiche);
                    }
                }
            }
        }
    }
    let mut e = element(id::EXCLUSIONS);
    if !(chemins.is_empty() && exts.is_empty() && procs.is_empty()) {
        e.motifs.push(motif(code::EXCLUSIONS_DEFENDER, None));
    }
    larges.sort();
    larges.dedup();
    motif_groupe(&mut e, code::EXCLUSION_LARGE, &larges);
    let inconnu = |v: BTreeSet<String>| {
        if lu || !v.is_empty() {
            ensemble(v)
        } else {
            Valeur::Inconnu
        }
    };
    let e = e
        .attribut_suivi(attr::CHEMINS_EXCLUS, inconnu(chemins))
        .attribut_suivi(attr::EXTENSIONS_EXCLUES, inconnu(exts))
        .attribut_suivi(attr::PROCESSUS_EXCLUS, inconnu(procs));
    conclure(e, lu, false)
}

fn proxy(l: &mut Lecteur) -> Element {
    let r = Ruche::Utilisateur;
    let actif = l.entier(r, CLE_INTERNET, "ProxyEnable");
    let serveur = l.texte(r, CLE_INTERNET, "ProxyServer");
    let script = l.texte(r, CLE_INTERNET, "AutoConfigURL");
    let lu = actif.is_some() && serveur.is_some() && script.is_some();
    let actif = actif.flatten().is_some_and(|v| v != 0);
    let serveur = serveur.flatten().map(|s| sans_identifiants(&s));
    let script = script.flatten().map(|s| sans_identifiants(&s));

    let mut e = element(id::PROXY);
    if actif && let Some(s) = &serveur {
        e.motifs.push(motif(code::PROXY_ACTIF, Some(s.clone())));
    }
    if let Some(s) = &script {
        e.motifs.push(motif(code::SCRIPT_PROXY, Some(s.clone())));
    }
    let texte = |v: Option<String>| v.map_or(Valeur::Ensemble(BTreeSet::new()), Valeur::Texte);
    let e = e
        .attribut_suivi(attr::PROXY_ACTIF, actif)
        // Le serveur mémorisé n'est suivi que s'il est utilisé.
        .attribut_suivi(attr::SERVEUR_PROXY, texte(serveur.filter(|_| actif)))
        .attribut_suivi(attr::SCRIPT_PROXY, texte(script));
    conclure(e, lu, false)
}

fn dns(l: &mut Lecteur) -> Element {
    let mut lu = true;
    let mut tous = BTreeSet::new();
    let mut inconnus = BTreeSet::new();
    let mut noter = |valeur: Option<String>| {
        for s in valeur.as_deref().map(serveurs_dns).unwrap_or_default() {
            if nature_dns(&s) == NatureDns::Inconnu {
                inconnus.insert(s.clone());
            }
            tous.insert(s);
        }
    };
    for base in CLES_DNS {
        match l.texte(Ruche::Machine, base, "NameServer") {
            Some(v) => noter(v),
            None => lu = false,
        }
        let cle_interfaces = format!(r"{base}\Interfaces");
        let Some(interfaces) = l.sous_cles(Ruche::Machine, &cle_interfaces) else {
            lu = false;
            continue;
        };
        for interface in interfaces {
            // Seuls les serveurs saisis à la main (`NameServer`) comptent ;
            // ceux du DHCP (`DhcpNameServer`) viennent du réseau.
            match l.texte(
                Ruche::Machine,
                &format!(r"{cle_interfaces}\{interface}"),
                "NameServer",
            ) {
                Some(v) => noter(v),
                None => lu = false,
            }
        }
    }
    let mut e = element(id::DNS);
    motif_groupe(&mut e, code::DNS_INCONNU, &inconnus);
    let modifie = !tous.is_empty();
    let e = e
        .attribut_suivi(attr::SERVEURS_DNS, ensemble(tous))
        .attribut(attr::SERVEURS_DNS_INCONNUS, ensemble(inconnus));
    conclure(e, lu, modifie)
}

/// Taille maximale lue : les plus grosses listes de blocage font une
/// vingtaine de mégaoctets.
const TAILLE_MAX_HOSTS: u64 = 32 * 1024 * 1024;

fn hosts_fichier(env: &Environnement, avert: &mut Vec<Avertissement>) -> Element {
    let e = element(id::HOSTS);
    let Some(windows) = &env.systeme.windows else {
        return conclure(e, false, false);
    };
    let chemin = windows
        .join("System32")
        .join("drivers")
        .join("etc")
        .join("hosts");
    let affiche = env.chemin_affiche(&chemin);
    let lecture = std::fs::File::open(&chemin).and_then(|f| {
        use std::io::Read;
        let mut octets = Vec::new();
        f.take(TAILLE_MAX_HOSTS).read_to_end(&mut octets)?;
        Ok(octets)
    });
    let octets = match lecture {
        Ok(o) => o,
        // Fichier absent : Windows fonctionne sans, rien n'est détourné.
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(err) => {
            avert.push(Avertissement::new(
                env.code_lecture(&chemin, &err, codes::FICHIER_ILLISIBLE),
                Some(affiche),
                err.to_string(),
            ));
            return conclure(e, false, false);
        }
    };
    let a = hosts::analyser(&octets);
    let mut e = e;
    motif_groupe(&mut e, code::HOSTS_REDIRECTION, &a.redirections);
    motif_groupe(&mut e, code::HOSTS_SECURITE, &a.securite);
    let modifie = a.entrees_blocage > 0 || !a.redirections_locales.is_empty();
    let mut e = e
        .attribut_suivi(attr::REDIRECTIONS, ensemble(a.redirections))
        .attribut_suivi(attr::SITES_SECURITE, ensemble(a.securite))
        .attribut(attr::REDIRECTIONS_LOCALES, ensemble(a.redirections_locales))
        .attribut(
            attr::ENTREES_BLOCAGE,
            Valeur::Entier(i64::try_from(a.entrees_blocage).unwrap_or(i64::MAX)),
        );
    if a.tronquees > 0 {
        e = e.attribut(
            attr::ENTREES_NON_AFFICHEES,
            Valeur::Entier(i64::try_from(a.tronquees).unwrap_or(i64::MAX)),
        );
    }
    conclure(e, true, modifie)
}

fn certificats(l: &mut Lecteur) -> Element {
    let mut lu = true;
    let mut ajoutes = BTreeSet::new();
    let emplacements = [
        (
            Ruche::Machine,
            r"SOFTWARE\Microsoft\SystemCertificates\ROOT\Certificates",
        ),
        (
            Ruche::Utilisateur,
            r"Software\Microsoft\SystemCertificates\Root\Certificates",
        ),
        (
            Ruche::Machine,
            r"SOFTWARE\Policies\Microsoft\SystemCertificates\Root\Certificates",
        ),
        (
            Ruche::Utilisateur,
            r"Software\Policies\Microsoft\SystemCertificates\Root\Certificates",
        ),
    ];
    for (ruche, cle) in emplacements {
        let Some(empreintes) = l.sous_cles(ruche, cle) else {
            lu = false;
            continue;
        };
        for empreinte in empreintes {
            if !empreinte_valide(&empreinte) || est_racine_windows(&empreinte) {
                continue;
            }
            let sous = format!(r"{cle}\{empreinte}");
            let r = l.reg.valeur_binaire(ruche, &sous, "Blob");
            let nom = l
                .noter(ruche, &sous, r)
                .flatten()
                .as_deref()
                .and_then(nom_certificat);
            let court = empreinte
                .get(..8)
                .unwrap_or(&empreinte)
                .to_ascii_uppercase();
            ajoutes.insert(format!(
                "{} ({court})",
                nom.unwrap_or_else(|| "?".to_owned())
            ));
        }
    }
    let mut e = element(id::CERTIFICATS);
    // Un antivirus installé ajoute son certificat pour vérifier les sites
    // sécurisés : à savoir, sans alerte. Le nom seul ne suffit pas (n'importe
    // qui peut l'imiter), il faut que le logiciel soit aussi installé.
    let installes = if ajoutes.is_empty() {
        BTreeSet::new()
    } else {
        antivirus_installes(l)
    };
    let (connus, autres): (Vec<&String>, Vec<&String>) = ajoutes.iter().partition(|c| {
        let c = c.to_lowercase();
        installes.iter().any(|a| c.contains(a))
    });
    motif_groupe(&mut e, code::CERTIFICAT_AJOUTE, autres.iter().copied());
    let seulement_connus = autres.is_empty() && !connus.is_empty();
    if seulement_connus {
        motif_groupe(&mut e, code::CERTIFICAT_ANTIVIRUS, connus.iter().copied());
    }
    let e = e.attribut_suivi(attr::CERTIFICATS, ensemble(ajoutes));
    let mut e = conclure(e, lu, false);
    if seulement_connus {
        e.verdict = if lu { Verdict::Ok } else { Verdict::NonEvalue };
    }
    e
}

/// Antivirus qui ajoutent un certificat racine pour l'analyse des sites
/// sécurisés (nom en minuscules, tel qu'il figure dans le certificat).
const ANTIVIRUS_AVEC_CERTIFICAT: &[&str] = &[
    "avast",
    "avg",
    "avira",
    "bitdefender",
    "eset",
    "g data",
    "kaspersky",
    "norton",
];

/// Ceux de la liste qui figurent parmi les programmes installés pour toute
/// la machine (une clé que seul un administrateur peut écrire).
fn antivirus_installes(l: &mut Lecteur) -> BTreeSet<&'static str> {
    let mut trouves = BTreeSet::new();
    for base in [
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ] {
        for nom in l.sous_cles(Ruche::Machine, base).unwrap_or_default() {
            let cle = format!(r"{base}\{nom}");
            let Ok(Some(affiche)) = l.reg.valeur_texte(Ruche::Machine, &cle, "DisplayName") else {
                continue;
            };
            let affiche = affiche.to_lowercase();
            trouves.extend(
                ANTIVIRUS_AVEC_CERTIFICAT
                    .iter()
                    .copied()
                    .filter(|a| affiche.split_whitespace().next() == a.split(' ').next()),
            );
        }
    }
    trouves
}

fn pages_imposees(l: &mut Lecteur) -> Element {
    let lu = std::cell::Cell::new(true);
    let mut accueil = BTreeSet::new();
    let mut moteur = BTreeSet::new();
    let mut demarrage = BTreeSet::new();
    let lire = |l: &mut Lecteur, ruche: Ruche, cle: &str, nom: &str| -> Option<String> {
        match l.texte(ruche, cle, nom) {
            Some(v) => v.map(|s| sans_identifiants(&s)),
            None => {
                lu.set(false);
                None
            }
        }
    };
    for ruche in [Ruche::Machine, Ruche::Utilisateur] {
        for (nav, cle) in NAVIGATEURS_CHROMIUM {
            for nom in ["HomepageLocation", "NewTabPageLocation"] {
                if let Some(v) = lire(l, ruche, cle, nom) {
                    accueil.insert(format!("{nav} : {v}"));
                }
            }
            if let Some(v) = lire(l, ruche, cle, "DefaultSearchProviderSearchURL") {
                moteur.insert(format!("{nav} : {v}"));
            }
            let urls = format!(r"{cle}\RestoreOnStartupURLs");
            match l.textes(ruche, &urls) {
                Some(v) => demarrage.extend(
                    v.into_iter()
                        .map(|(_, u)| u.trim().to_owned())
                        .filter(|u| !u.is_empty())
                        .map(|u| format!("{nav} : {}", sans_identifiants(&u))),
                ),
                None => lu.set(false),
            }
        }
        if let Some(v) = lire(l, ruche, &format!(r"{STRATEGIES_FIREFOX}\Homepage"), "URL") {
            accueil.insert(format!("Firefox : {v}"));
        }
        if let Some(v) = lire(
            l,
            ruche,
            &format!(r"{STRATEGIES_FIREFOX}\SearchEngines"),
            "Default",
        ) {
            moteur.insert(format!("Firefox : {v}"));
        }
    }
    let mut e = element(id::NAVIGATEURS);
    if !(accueil.is_empty() && moteur.is_empty() && demarrage.is_empty()) {
        e.motifs.push(motif(code::PAGE_IMPOSEE, None));
    }
    let e = e
        .attribut_suivi(attr::PAGE_ACCUEIL, ensemble(accueil))
        .attribut_suivi(attr::MOTEUR_RECHERCHE, ensemble(moteur))
        .attribut_suivi(attr::PAGES_DEMARRAGE, ensemble(demarrage));
    conclure(e, lu.get(), false)
}

/// Pare-feu de Windows : désactivé sur un profil (« À vérifier »), et règles
/// qui ouvrent le poste en entrée, ajoutées par un logiciel ou l'utilisateur
/// (suivies : une nouvelle règle apparaît dans Changements, sans alerte).
fn pare_feu(l: &mut Lecteur, env: &Environnement) -> Element {
    let etat = pare_feu::etat_profils(l.reg, l.avert);
    let (regles, regles_lues) = pare_feu::lire_regles(l.reg, l.avert);
    let codes_de = |p: &[pare_feu::Profil]| -> BTreeSet<String> {
        p.iter().map(|p| p.code().to_owned()).collect()
    };
    let entrantes: BTreeSet<String> = regles
        .iter()
        .filter(|r| r.entree_ajoutee(env))
        .map(|r| r.description(env))
        .collect();
    let mut e = element(id::PARE_FEU);
    if !etat.desactives.is_empty() {
        e.motifs.push(motif(code::PARE_FEU_DESACTIVE, None));
    }
    let mut e = e
        .attribut_suivi(
            attr::PROFILS_DESACTIVES,
            ensemble(codes_de(&etat.desactives)),
        )
        .attribut_suivi(attr::REGLES_ENTRANTES, ensemble(entrantes));
    if !etat.par_strategie.is_empty() {
        e = e.attribut(
            attr::PROFILS_PAR_STRATEGIE,
            ensemble(codes_de(&etat.par_strategie)),
        );
    }
    conclure(e, etat.lu && regles_lues, false)
}

/// Le poste est-il géré par une organisation ? Codes : `domaine` (stratégies
/// de groupe d'un domaine appliquées), `entra` (joint à Microsoft Entra),
/// `mdm` (inscrit à une gestion des appareils, Intune ou autre).
fn gestion_poste(l: &mut Lecteur) -> (BTreeSet<String>, bool) {
    let mut gestion = BTreeSet::new();
    let mut lu = true;
    match l.texte(
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Group Policy\State\Machine",
        "Distinguished-Name",
    ) {
        Some(Some(_)) => {
            gestion.insert("domaine".to_owned());
        }
        Some(None) => {}
        None => lu = false,
    }
    match l.sous_cles(
        Ruche::Machine,
        r"SYSTEM\CurrentControlSet\Control\CloudDomainJoin\JoinInfo",
    ) {
        Some(s) if !s.is_empty() => {
            gestion.insert("entra".to_owned());
        }
        Some(_) => {}
        None => lu = false,
    }
    let inscriptions = r"SOFTWARE\Microsoft\Enrollments";
    match l.sous_cles(Ruche::Machine, inscriptions) {
        Some(s) => {
            for sous in s {
                let cle = format!(r"{inscriptions}\{sous}");
                if let Some(Some(_)) = l.texte(Ruche::Machine, &cle, "ProviderID") {
                    gestion.insert("mdm".to_owned());
                }
            }
        }
        None => lu = false,
    }
    (gestion, lu)
}

/// La liste de blocage ne contient-elle que des extensions bloquées par
/// Diwall ? Une seule autre valeur, et la règle est signalée comme avant.
/// Une clé vide (blocages annulés) n'impose rien.
fn pose_par_diwall(l: &mut Lecteur, cle: &str, blocages: &BTreeSet<(String, String)>) -> bool {
    let cle_min = cle.to_lowercase();
    let (Some(noms), Some(valeurs)) = (l.noms(Ruche::Machine, cle), l.textes(Ruche::Machine, cle))
    else {
        return false;
    };
    !blocages.is_empty()
        && noms.len() == valeurs.len()
        && valeurs
            .iter()
            .all(|(_, v)| blocages.contains(&(cle_min.clone(), v.trim().to_lowercase())))
}

/// Stratégies de navigateur (« Géré par votre organisation ») : noms des
/// réglages imposés dans le registre. Sur un PC qu'aucune organisation ne
/// gère, c'est la marque d'un logiciel qui verrouille le navigateur.
fn strategies_navigateurs(l: &mut Lecteur, blocages: &BTreeSet<(String, String)>) -> Element {
    let mut lu = true;
    let mut strategies = BTreeSet::new();
    let cles = NAVIGATEURS_CHROMIUM
        .iter()
        .copied()
        .chain([("Firefox", STRATEGIES_FIREFOX)]);
    for (nav, cle) in cles {
        for ruche in [Ruche::Machine, Ruche::Utilisateur] {
            match (l.noms(ruche, cle), l.sous_cles(ruche, cle)) {
                (Some(noms), Some(mut sous)) => {
                    if ruche == Ruche::Machine {
                        sous.retain(|s| {
                            !(s.eq_ignore_ascii_case(LISTE_BLOCAGE)
                                && pose_par_diwall(l, &format!(r"{cle}\{s}"), blocages))
                        });
                    }
                    strategies.extend(
                        noms.into_iter()
                            .chain(sous)
                            .filter(|n| !n.is_empty())
                            .map(|n| format!("{nav} : {n}")),
                    );
                }
                _ => lu = false,
            }
        }
    }
    let (gestion, gestion_lue) = gestion_poste(l);
    let mut e = element(id::STRATEGIES_NAVIGATEURS);
    if !strategies.is_empty() && gestion.is_empty() && gestion_lue {
        e.motifs.push(motif(code::STRATEGIES_NAVIGATEURS, None));
    }
    let e = e
        .attribut_suivi(attr::STRATEGIES, ensemble(strategies))
        .attribut(attr::GESTION_POSTE, ensemble(gestion));
    conclure(e, lu && gestion_lue, false)
}

impl Module for ModuleReglages {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let env = &ctx.env;
        let mut sortie = SortieModule::default();
        let mut avert = Vec::new();
        {
            let mut l = Lecteur {
                reg: env.registre.as_ref(),
                avert: &mut avert,
            };
            let controles: [&dyn Fn(&mut Lecteur) -> Element; 8] = [
                &|l| defender(l, env),
                &|l| pare_feu(l, env),
                &|l| exclusions(l, env),
                &proxy,
                &dns,
                &certificats,
                &pages_imposees,
                &|l| strategies_navigateurs(l, &self.blocages),
            ];
            for controle in controles {
                if ctx.annulation.est_annulee() {
                    break;
                }
                sortie.elements.push(controle(&mut l));
            }
        }
        if !ctx.annulation.est_annulee() {
            sortie.elements.push(hosts_fichier(env, &mut avert));
        }
        let a_verifier = sortie
            .elements
            .iter()
            .filter(|e| e.verdict == Verdict::AVerifier)
            .count();
        tracing::info!(
            controles = sortie.elements.len(),
            a_verifier,
            "réglages analysés"
        );
        sortie.avertissements = avert;
        Ok(sortie)
    }
}

#[cfg(test)]
mod tests;
