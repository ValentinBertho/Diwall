//! Réglages d'un profil de navigateur (cahier, lot 2.3) : page d'accueil,
//! ouverture au démarrage, moteur de recherche, sites autorisés à envoyer
//! des notifications, et extensions qui imposent l'un de ces réglages.
//!
//! Lecture seule, comme le reste de la crate : `Preferences` et
//! `Secure Preferences` (Chromium), `prefs.js`, `user.js` et
//! `extension-settings.json` (Firefox). Aucune adresse n'est conservée
//! avec sa requête ni son fragment : une page d'accueil détournée porte
//! souvent un identifiant de suivi, et une adresse peut contenir des
//! données personnelles.
//!
//! Ce que ce module ne fait PAS : les notifications de Firefox
//! (`permissions.sqlite`) et son moteur de recherche exact
//! (`search.json.mozlz4`) demanderaient SQLite et LZ4 ; le nom du moteur
//! est pris dans `browser.urlbar.placeholderName`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Map, Value};

/// Codes des réglages qu'une extension peut imposer (`code.reglagesImposes.*`).
pub mod reglage {
    pub const PAGE_ACCUEIL: &str = "pageAccueil";
    pub const MOTEUR: &str = "moteurRecherche";
    pub const PAGES_DEMARRAGE: &str = "pagesDemarrage";
    pub const NOUVEL_ONGLET: &str = "nouvelOnglet";
}

/// Codes de l'ouverture au démarrage (`code.ouvertureDemarrage.*`).
pub mod ouverture {
    pub const NOUVEL_ONGLET: &str = "nouvelOnglet";
    pub const REPRENDRE: &str = "reprendre";
    pub const PAGES: &str = "pages";
    pub const ACCUEIL: &str = "accueil";
    pub const PAGE_VIDE: &str = "pageVide";
}

/// Valeurs codées de la page d'accueil et du moteur.
pub const PAR_DEFAUT: &str = "parDefaut";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReglagesProfil {
    /// Adresse nettoyée, ou [`ouverture::NOUVEL_ONGLET`] / [`PAR_DEFAUT`].
    pub page_accueil: Option<String>,
    pub ouverture: Option<&'static str>,
    pub pages_demarrage: BTreeSet<String>,
    /// « Nom (hôte) », ou [`PAR_DEFAUT`].
    pub moteur: Option<String>,
    /// Origines autorisées ; `None` si l'information n'est pas lue
    /// (Firefox).
    pub notifications: Option<BTreeSet<String>>,
    /// Réglages imposés par une extension : code → identifiants.
    pub imposes: BTreeMap<&'static str, BTreeSet<String>>,
    /// Firefox : réglages fixés par un fichier `user.js` vers une adresse
    /// web (codes de [`reglage`]).
    pub user_js: BTreeSet<&'static str>,
}

/// Adresse sans identifiants de connexion, requête ni fragment.
pub fn adresse_nettoyee(url: &str) -> String {
    let url = url.trim();
    let fin = url.find(['?', '#']).unwrap_or(url.len());
    let url = &url[..fin];
    match url.find("://") {
        Some(i) => {
            let (schema, reste) = url.split_at(i + 3);
            let fin_autorite = reste.find('/').unwrap_or(reste.len());
            let (autorite, chemin) = reste.split_at(fin_autorite);
            let hote = autorite.rsplit('@').next().unwrap_or(autorite);
            format!("{schema}{hote}{chemin}")
        }
        None => url.to_owned(),
    }
}

/// Hôte d'une adresse, s'il ne contient pas de modèle (`{google:baseURL}`).
fn hote(url: &str) -> Option<String> {
    let reste = &url[url.find("://")? + 3..];
    let fin = reste.find(['/', '?', '#']).unwrap_or(reste.len());
    let autorite = &reste[..fin];
    let hote = autorite.rsplit('@').next().unwrap_or(autorite);
    (!hote.is_empty() && !hote.contains('{')).then(|| hote.to_ascii_lowercase())
}

fn moteur(nom: Option<&str>, url: Option<&str>) -> Option<String> {
    let nom = nom.map(str::trim).filter(|n| !n.is_empty());
    match (nom, url.and_then(hote)) {
        (Some(n), Some(h)) => Some(format!("{n} ({h})")),
        (Some(n), None) => Some(n.to_owned()),
        (None, Some(h)) => Some(h),
        (None, None) => None,
    }
}

// ---------------------------------------------------------------- Chromium

/// Préférence Chromium par chemin pointé : `Secure Preferences` l'emporte
/// (réglages protégés par empreinte sous Windows).
fn pref<'a>(fichiers: &[Option<&'a Value>; 2], chemin: &str) -> Option<&'a Value> {
    let pointeur = format!("/{}", chemin.replace('.', "/"));
    fichiers
        .iter()
        .rev()
        .flatten()
        .find_map(|v| v.pointer(&pointeur))
}

/// Origine affichable d'un motif de réglage de contenu
/// (`https://site.fr:443,*` → `https://site.fr`).
fn origine_notification(motif: &str) -> Option<String> {
    let principal = motif.split(',').next()?.trim();
    let principal = principal.strip_prefix("[*.]").unwrap_or(principal);
    if principal.is_empty() || principal == "*" {
        return None;
    }
    let sans_port = principal
        .strip_suffix(":443")
        .filter(|_| principal.starts_with("https://"))
        .or_else(|| {
            principal
                .strip_suffix(":80")
                .filter(|_| principal.starts_with("http://"))
        })
        .unwrap_or(principal);
    Some(adresse_nettoyee(sans_port))
}

/// Réglages lus dans `Preferences` et `Secure Preferences`.
pub fn chromium(preferences: Option<&Value>, securisees: Option<&Value>) -> ReglagesProfil {
    let f = [preferences, securisees];
    let mut r = ReglagesProfil::default();
    if preferences.is_none() && securisees.is_none() {
        return r;
    }

    let accueil_nouvel_onglet = pref(&f, "homepage_is_newtabpage")
        .and_then(Value::as_bool)
        .unwrap_or(true);
    let accueil = pref(&f, "homepage")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    r.page_accueil = Some(match accueil {
        Some(url) if !accueil_nouvel_onglet => adresse_nettoyee(url),
        _ => ouverture::NOUVEL_ONGLET.to_owned(),
    });

    // `session.restore_on_startup` : 1 = reprendre, 4 = pages, 5 = nouvel
    // onglet (valeur par défaut).
    r.ouverture = Some(
        match pref(&f, "session.restore_on_startup").and_then(Value::as_i64) {
            Some(1) => ouverture::REPRENDRE,
            Some(4) => ouverture::PAGES,
            _ => ouverture::NOUVEL_ONGLET,
        },
    );
    if r.ouverture == Some(ouverture::PAGES) {
        r.pages_demarrage = pref(&f, "session.startup_urls")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .filter(|u| !u.trim().is_empty())
            .map(adresse_nettoyee)
            .collect();
    }

    // Moteur choisi : copie dans `default_search_provider_data` ; absente,
    // c'est le moteur d'origine du navigateur.
    let donnees = pref(&f, "default_search_provider_data.template_url_data");
    r.moteur = Some(
        donnees
            .and_then(|d| {
                moteur(
                    d.get("short_name").and_then(Value::as_str),
                    d.get("url").and_then(Value::as_str),
                )
            })
            .unwrap_or_else(|| PAR_DEFAUT.to_owned()),
    );

    let exceptions =
        pref(&f, "profile.content_settings.exceptions.notifications").and_then(Value::as_object);
    r.notifications = Some(
        exceptions
            .into_iter()
            .flatten()
            // 1 = autoriser, 2 = bloquer.
            .filter(|(_, v)| v.get("setting").and_then(Value::as_i64) == Some(1))
            .filter_map(|(motif, _)| origine_notification(motif))
            .collect(),
    );
    r
}

/// Réglages qu'une extension Chromium impose : déclarés par son manifest
/// (`chrome_settings_overrides`, `chrome_url_overrides.newtab`) ou
/// enregistrés dans ses préférences contrôlées.
pub fn imposes_par_extension(
    manifest: Option<&Value>,
    reglage_prefs: Option<&Map<String, Value>>,
) -> BTreeSet<&'static str> {
    let mut codes = BTreeSet::new();
    if let Some(m) = manifest {
        if let Some(o) = m.get("chrome_settings_overrides") {
            if o.get("homepage").is_some() {
                codes.insert(reglage::PAGE_ACCUEIL);
            }
            if o.get("search_provider").is_some() {
                codes.insert(reglage::MOTEUR);
            }
            if o.get("startup_pages").is_some() {
                codes.insert(reglage::PAGES_DEMARRAGE);
            }
        }
        if m.pointer("/chrome_url_overrides/newtab").is_some() {
            codes.insert(reglage::NOUVEL_ONGLET);
        }
    }
    for cle in ["preferences", "regular_only_preferences"] {
        let Some(p) = reglage_prefs
            .and_then(|r| r.get(cle))
            .and_then(Value::as_object)
        else {
            continue;
        };
        for nom in p.keys() {
            let code = match nom.as_str() {
                "homepage" | "homepage_is_newtabpage" => reglage::PAGE_ACCUEIL,
                "session.startup_urls" | "session.restore_on_startup" => reglage::PAGES_DEMARRAGE,
                n if n.starts_with("default_search_provider") => reglage::MOTEUR,
                _ => continue,
            };
            codes.insert(code);
        }
    }
    codes
}

// ----------------------------------------------------------------- Firefox

/// Valeur d'une préférence de `prefs.js` / `user.js`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValeurPref {
    Texte(String),
    Entier(i64),
    Booleen(bool),
}

/// Lit les lignes `user_pref("nom", valeur);` (et `pref(...)`). Une ligne
/// mal formée est ignorée.
pub fn prefs_js(texte: &str) -> BTreeMap<String, ValeurPref> {
    let mut res = BTreeMap::new();
    for ligne in texte.lines() {
        let l = ligne.trim();
        let Some(reste) = l
            .strip_prefix("user_pref(")
            .or_else(|| l.strip_prefix("pref("))
        else {
            continue;
        };
        let Some((nom, reste)) = chaine_js(reste.trim_start()) else {
            continue;
        };
        let Some(reste) = reste.trim_start().strip_prefix(',') else {
            continue;
        };
        let reste = reste.trim_start();
        let valeur = if reste.starts_with('"') {
            match chaine_js(reste) {
                Some((s, _)) => ValeurPref::Texte(s),
                None => continue,
            }
        } else {
            let brut = reste.split(')').next().unwrap_or("").trim();
            match brut {
                "true" => ValeurPref::Booleen(true),
                "false" => ValeurPref::Booleen(false),
                n => match n.parse() {
                    Ok(n) => ValeurPref::Entier(n),
                    Err(_) => continue,
                },
            }
        };
        res.insert(nom, valeur);
    }
    res
}

/// Chaîne JavaScript entre guillemets doubles, avec `\"` et `\\` ; rend la
/// chaîne et ce qui suit.
fn chaine_js(s: &str) -> Option<(String, &str)> {
    let mut car = s.strip_prefix('"')?.char_indices();
    let mut res = String::new();
    while let Some((i, c)) = car.next() {
        match c {
            '\\' => match car.next()?.1 {
                'n' => res.push('\n'),
                autre => res.push(autre),
            },
            '"' => return Some((res, &s[i + 2..])),
            c => res.push(c),
        }
    }
    None
}

fn texte_pref<'a>(p: &'a BTreeMap<String, ValeurPref>, nom: &str) -> Option<&'a str> {
    match p.get(nom) {
        Some(ValeurPref::Texte(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn est_web(url: &str) -> bool {
    let u = url.trim().to_ascii_lowercase();
    u.starts_with("http://") || u.starts_with("https://")
}

/// Réglages d'un profil Firefox d'après `prefs.js` et `user.js`.
pub fn firefox(
    prefs: &BTreeMap<String, ValeurPref>,
    user_js: &BTreeMap<String, ValeurPref>,
) -> ReglagesProfil {
    let mut r = ReglagesProfil::default();
    let pages: Vec<String> = texte_pref(prefs, "browser.startup.homepage")
        .unwrap_or("")
        .split('|')
        .map(str::trim)
        .filter(|u| !u.is_empty() && !u.starts_with("about:") && !u.starts_with("chrome:"))
        .map(adresse_nettoyee)
        .collect();
    r.page_accueil = Some(if pages.is_empty() {
        ouverture::NOUVEL_ONGLET.to_owned()
    } else {
        pages.join(" | ")
    });
    // `browser.startup.page` : 0 = page vide, 1 = accueil (défaut),
    // 3 = reprendre la session.
    r.ouverture = Some(match prefs.get("browser.startup.page") {
        Some(ValeurPref::Entier(0)) => ouverture::PAGE_VIDE,
        Some(ValeurPref::Entier(3)) => ouverture::REPRENDRE,
        _ => ouverture::ACCUEIL,
    });
    r.moteur = Some(
        texte_pref(prefs, "browser.urlbar.placeholderName")
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map_or_else(|| PAR_DEFAUT.to_owned(), str::to_owned),
    );

    // `user.js` réécrit les préférences à chaque lancement : un pirate de
    // navigateur s'en sert pour verrouiller sa page. Un réglage de
    // confidentialité (page vide, about:home) n'est pas un signe.
    for (nom, v) in user_js {
        let code = match nom.as_str() {
            "browser.startup.homepage" => reglage::PAGE_ACCUEIL,
            "browser.newtab.url" | "browser.newtabpage.pinned" => reglage::NOUVEL_ONGLET,
            n if n.starts_with("browser.search.") || n == "keyword.URL" => reglage::MOTEUR,
            _ => continue,
        };
        if matches!(v, ValeurPref::Texte(s) if est_web(s) || code == reglage::MOTEUR) {
            r.user_js.insert(code);
        }
    }
    r
}

/// Réglages imposés par des extensions d'après `extension-settings.json` :
/// pour chaque réglage, les entrées actives de `precedenceList`.
pub fn imposes_firefox(v: &Value) -> BTreeMap<&'static str, BTreeSet<String>> {
    let mut res: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    let Some(types) = v.as_object() else {
        return res;
    };
    for (type_, reglages) in types {
        let Some(reglages) = reglages.as_object() else {
            continue;
        };
        for (nom, contenu) in reglages {
            let code = match (type_.as_str(), nom.as_str()) {
                (_, "homepage_override") => reglage::PAGE_ACCUEIL,
                (_, "newTabURL") => reglage::NOUVEL_ONGLET,
                ("default_search", _) => reglage::MOTEUR,
                _ => continue,
            };
            let ids = contenu
                .get("precedenceList")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|e| e.get("enabled").and_then(Value::as_bool) != Some(false))
                .filter_map(|e| e.get("id").and_then(Value::as_str))
                .map(str::to_owned);
            res.entry(code).or_default().extend(ids);
        }
    }
    res.retain(|_, ids| !ids.is_empty());
    res
}

#[cfg(test)]
mod tests;
