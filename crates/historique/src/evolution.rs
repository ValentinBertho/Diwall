//! Signes qui ne se voient qu'en comparant deux analyses (cahier, lot 2.5) :
//!
//! - **signature perdue** : un fichier signé à l'analyse précédente ne
//!   l'est plus, ou sa signature est devenue invalide (fichier remplacé ou
//!   modifié, certificat expiré sans horodatage) ;
//! - **éditeur changé** : l'éditeur vérifié d'un programme, ou l'auteur
//!   déclaré d'une extension, n'est plus le même (extension revendue,
//!   programme remplacé par un autre portant le même nom) ;
//! - **droits gagnés** : une extension déjà installée obtient l'accès à tous
//!   les sites, ou une permission sensible qu'elle n'avait pas. Son verdict
//!   seul resterait « OK » si elle vient de la boutique.
//!
//! Le motif est ajouté à l'élément de l'analyse **avant** son
//! enregistrement, puis reporté aux analyses suivantes tant que la
//! situation dure (signature toujours absente, éditeur inchangé depuis) :
//! sinon il disparaîtrait dès la deuxième analyse, qui ne verrait plus de
//! différence. L'utilisateur le fait taire en le reconnaissant
//! (approbations).
//!
//! Ce module ne lit rien : il compare deux rapports en mémoire.

use std::collections::{BTreeMap, BTreeSet};

use noyau::{CleElement, Element, Genre, Motif, Rapport, Valeur, Verdict};

use crate::ecart::gravite;

pub mod motifs {
    pub const SIGNATURE_PERDUE: &str = "signaturePerdue";
    pub const EDITEUR_CHANGE: &str = "editeurChange";
    pub const TOUS_SITES_GAGNE: &str = "extGagneTousSites";
    pub const PERMISSION_SENSIBLE_GAGNEE: &str = "extGagnePermissionSensible";
}

/// Attribut de signature (codes de `noyau::EtatSignature` et de Firefox).
const SIGNATURE: &str = "signature";
const SIGNEE: &[&str] = &["valide", "signee", "mozilla"];
const NON_SIGNEE: &[&str] = &["nonSigne", "invalide", "absente"];
/// Éditeur vérifié par la signature, auteur déclaré d'une extension.
const EDITEURS: &[&str] = &["editeur", "auteur"];

/// Accès effectif à tous les sites et permissions d'une extension.
const ACCES_TOUS_SITES: &str = "accesTousSites";
const PERMISSIONS: &str = "permissions";
/// Même liste que `extensions::verdict::PERMISSIONS_SENSIBLES` (un test le
/// vérifie) : cette crate ne dépend d'aucun module d'analyse.
const PERMISSIONS_SENSIBLES: &[&str] = &["debugger", "nativeMessaging", "proxy", "management"];

fn est_extension(genre: Genre) -> bool {
    matches!(genre, Genre::ExtensionChromium | Genre::ExtensionFirefox)
}

/// `auteur` ne vaut que pour les extensions : celui d'une tâche planifiée
/// est souvent un nom de session, qu'aucun motif ne doit recopier.
fn compare(genre: Genre, nom: &str) -> bool {
    nom != "auteur" || est_extension(genre)
}

fn texte<'a>(e: &'a Element, nom: &str) -> Option<&'a str> {
    match e.attributs.get(nom) {
        Some(Valeur::Texte(t)) => Some(t.trim()).filter(|t| !t.is_empty()),
        _ => None,
    }
}

fn booleen(e: &Element, nom: &str) -> Option<bool> {
    match e.attributs.get(nom) {
        Some(Valeur::Booleen(b)) => Some(*b),
        _ => None,
    }
}

fn ensemble<'a>(e: &'a Element, nom: &str) -> Option<&'a BTreeSet<String>> {
    match e.attributs.get(nom) {
        Some(Valeur::Ensemble(s)) => Some(s),
        _ => None,
    }
}

/// Droits gagnés par une extension, ou gardés depuis le gain signalé. Une
/// valeur inconnue d'un côté ne permet aucune conclusion.
fn evoluer_droits(avant: &Element, apres: &mut Element) {
    if booleen(apres, ACCES_TOUS_SITES) == Some(true)
        && (booleen(avant, ACCES_TOUS_SITES) == Some(false)
            || a_motif(avant, motifs::TOUS_SITES_GAGNE))
    {
        signaler(apres, motifs::TOUS_SITES_GAGNE, None);
    }
    let Some(n) = ensemble(apres, PERMISSIONS) else {
        return;
    };
    let deja: BTreeSet<&str> = reporter_motif(avant, motifs::PERMISSION_SENSIBLE_GAGNEE)
        .and_then(|m| m.source.as_deref())
        .map(|s| s.split(", ").collect())
        .unwrap_or_default();
    let v = ensemble(avant, PERMISSIONS);
    let gagnees: Vec<&str> = PERMISSIONS_SENSIBLES
        .iter()
        .copied()
        .filter(|p| n.contains(*p) && (deja.contains(p) || v.is_some_and(|v| !v.contains(*p))))
        .collect();
    if !gagnees.is_empty() {
        let source = Some(gagnees.join(", "));
        signaler(apres, motifs::PERMISSION_SENSIBLE_GAGNEE, source);
    }
}

fn a_motif(e: &Element, code: &str) -> bool {
    e.motifs.iter().any(|m| m.code == code)
}

fn signaler(e: &mut Element, code: &str, source: Option<String>) {
    if a_motif(e, code) {
        return;
    }
    e.motifs.push(Motif {
        code: code.to_owned(),
        source,
    });
    if gravite(e.verdict) < gravite(Verdict::AVerifier) {
        e.verdict = Verdict::AVerifier;
    }
}

fn reporter_motif<'a>(e: &'a Element, code: &str) -> Option<&'a Motif> {
    e.motifs.iter().find(|m| m.code == code)
}

/// Règles appliquées à un élément présent dans les deux analyses. Sert
/// aussi à la vérification ciblée, qui relit un seul module : sans elle, un
/// élément signalé par ces règles paraîtrait « résolu ».
pub fn evoluer_element(avant: &Element, apres: &mut Element) {
    // Signature perdue, ou toujours absente depuis.
    if let (Some(v), Some(n)) = (texte(avant, SIGNATURE), texte(apres, SIGNATURE)) {
        let encore = NON_SIGNEE.contains(&n);
        if SIGNEE.contains(&v) && encore {
            let source = EDITEURS
                .iter()
                .filter(|a| compare(avant.genre, a))
                .find_map(|a| texte(avant, a))
                .map(str::to_owned);
            signaler(apres, motifs::SIGNATURE_PERDUE, source);
        } else if encore && let Some(m) = reporter_motif(avant, motifs::SIGNATURE_PERDUE) {
            let source = m.source.clone();
            signaler(apres, motifs::SIGNATURE_PERDUE, source);
        }
    }
    if est_extension(apres.genre) {
        evoluer_droits(avant, apres);
    }
    // Éditeur changé, ou inchangé depuis le changement signalé.
    let genre = apres.genre;
    for nom in EDITEURS.iter().filter(|n| compare(genre, n)) {
        let (Some(v), Some(n)) = (texte(avant, nom), texte(apres, nom)) else {
            continue;
        };
        if !v.eq_ignore_ascii_case(n) {
            signaler(apres, motifs::EDITEUR_CHANGE, Some(format!("{v} → {n}")));
        } else if let Some(m) = reporter_motif(avant, motifs::EDITEUR_CHANGE) {
            let source = m.source.clone();
            signaler(apres, motifs::EDITEUR_CHANGE, source);
        }
    }
}

/// Ajoute à `actuel` les motifs tirés de la comparaison avec `precedent`.
/// Rend le nombre d'éléments qui ont reçu un motif.
pub fn appliquer(precedent: &Rapport, actuel: &mut Rapport) -> usize {
    let avant: BTreeMap<&CleElement, &Element> = precedent
        .modules
        .iter()
        .flat_map(|m| m.elements.iter())
        .map(|e| (&e.cle, e))
        .collect();
    let mut touches = 0;
    for e in actuel
        .modules
        .iter_mut()
        .flat_map(|m| m.elements.iter_mut())
    {
        let Some(v) = avant.get(&e.cle) else {
            continue;
        };
        let motifs_avant = e.motifs.len();
        evoluer_element(v, e);
        if e.motifs.len() > motifs_avant {
            touches += 1;
        }
    }
    if touches > 0 {
        tracing::info!(elements = touches, "signes d'évolution relevés");
    }
    touches
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use noyau::{ResultatModule, Statut, VERSION_FORMAT};

    use super::*;

    fn rapport(elements: Vec<Element>) -> Rapport {
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: 1.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "m".into(),
                statut: Statut::Complet,
                elements,
                avertissements: Vec::new(),
                duree_ms: 0,
            }],
        }
    }

    fn service(signature: &str, editeur: Option<&str>) -> Element {
        let mut e = Element::nouveau(
            CleElement::nouvelle(Genre::Service, &["agent"]),
            Genre::Service,
            "Agent",
        )
        .attribut_suivi("signature", signature);
        if let Some(x) = editeur {
            e = e.attribut_suivi("editeur", x);
        }
        e.verdict = Verdict::Ok;
        e
    }

    fn el(r: &Rapport) -> &Element {
        &r.modules[0].elements[0]
    }

    fn codes(e: &Element) -> Vec<&str> {
        e.motifs.iter().map(|m| m.code.as_str()).collect()
    }

    #[test]
    fn signature_perdue_puis_reportee() {
        let a = rapport(vec![service("valide", Some("Éditeur SA"))]);
        let mut b = rapport(vec![service("nonSigne", None)]);
        assert_eq!(appliquer(&a, &mut b), 1);
        assert_eq!(el(&b).verdict, Verdict::AVerifier);
        assert_eq!(codes(el(&b)), [motifs::SIGNATURE_PERDUE]);
        assert_eq!(el(&b).motifs[0].source.as_deref(), Some("Éditeur SA"));
        // Analyse suivante : toujours non signé, le motif reste.
        let mut c = rapport(vec![service("nonSigne", None)]);
        appliquer(&b, &mut c);
        assert_eq!(codes(el(&c)), [motifs::SIGNATURE_PERDUE]);
        // Signé de nouveau : le motif tombe.
        let mut d = rapport(vec![service("valide", Some("Éditeur SA"))]);
        assert_eq!(appliquer(&c, &mut d), 0);
        assert_eq!(el(&d).verdict, Verdict::Ok);
    }

    #[test]
    fn jamais_signe_rien_a_dire() {
        let a = rapport(vec![service("nonSigne", None)]);
        let mut b = rapport(vec![service("nonSigne", None)]);
        assert_eq!(appliquer(&a, &mut b), 0);
        let a = rapport(vec![service("inconnue", None)]);
        let mut b = rapport(vec![service("invalide", None)]);
        assert_eq!(appliquer(&a, &mut b), 0);
    }

    #[test]
    fn editeur_change_puis_reporte() {
        let ext = |auteur: &str| {
            let mut e = Element::nouveau(
                CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Default", "a"]),
                Genre::ExtensionChromium,
                "A",
            )
            .attribut_suivi("auteur", auteur);
            e.verdict = Verdict::Ok;
            e
        };
        let a = rapport(vec![ext("Développeur d'origine")]);
        let mut b = rapport(vec![ext("Acheteur Ltd")]);
        appliquer(&a, &mut b);
        assert_eq!(codes(el(&b)), [motifs::EDITEUR_CHANGE]);
        assert_eq!(
            el(&b).motifs[0].source.as_deref(),
            Some("Développeur d'origine → Acheteur Ltd")
        );
        let mut c = rapport(vec![ext("Acheteur Ltd")]);
        appliquer(&b, &mut c);
        assert_eq!(codes(el(&c)), [motifs::EDITEUR_CHANGE]);
        // La casse seule ne compte pas.
        let mut d = rapport(vec![ext("acheteur ltd")]);
        let a2 = rapport(vec![ext("Acheteur Ltd")]);
        assert_eq!(appliquer(&a2, &mut d), 0);
    }

    fn ext_droits(tous_sites: Option<bool>, permissions: &[&str]) -> Element {
        let ens: BTreeSet<String> = permissions.iter().map(|p| (*p).to_owned()).collect();
        let mut e = Element::nouveau(
            CleElement::nouvelle(Genre::ExtensionChromium, &["chrome", "Default", "a"]),
            Genre::ExtensionChromium,
            "A",
        )
        .attribut_suivi("permissions", ens)
        .attribut(
            "accesTousSites",
            tous_sites.map_or(Valeur::Inconnu, Valeur::Booleen),
        );
        e.verdict = Verdict::Ok;
        e
    }

    #[test]
    fn acces_a_tous_les_sites_gagne_puis_reporte() {
        let a = rapport(vec![ext_droits(Some(false), &["storage"])]);
        let mut b = rapport(vec![ext_droits(Some(true), &["storage"])]);
        assert_eq!(appliquer(&a, &mut b), 1);
        assert_eq!(el(&b).verdict, Verdict::AVerifier);
        assert_eq!(codes(el(&b)), [motifs::TOUS_SITES_GAGNE]);
        let mut c = rapport(vec![ext_droits(Some(true), &["storage"])]);
        appliquer(&b, &mut c);
        assert_eq!(codes(el(&c)), [motifs::TOUS_SITES_GAGNE]);
        // Accès de nouveau restreint : le motif tombe.
        let mut d = rapport(vec![ext_droits(Some(false), &["storage"])]);
        assert_eq!(appliquer(&c, &mut d), 0);
        assert_eq!(el(&d).verdict, Verdict::Ok);
    }

    #[test]
    fn permission_sensible_gagnee_puis_reportee() {
        let a = rapport(vec![ext_droits(Some(false), &["storage"])]);
        let mut b = rapport(vec![ext_droits(Some(false), &["storage", "proxy"])]);
        appliquer(&a, &mut b);
        assert_eq!(codes(el(&b)), [motifs::PERMISSION_SENSIBLE_GAGNEE]);
        assert_eq!(el(&b).motifs[0].source.as_deref(), Some("proxy"));
        // Une seconde s'ajoute à la première, déjà signalée.
        let mut c = rapport(vec![ext_droits(Some(false), &["debugger", "proxy"])]);
        appliquer(&b, &mut c);
        assert_eq!(el(&c).motifs[0].source.as_deref(), Some("debugger, proxy"));
        let mut d = rapport(vec![ext_droits(Some(false), &["storage"])]);
        assert_eq!(appliquer(&c, &mut d), 0);
    }

    #[test]
    fn droits_deja_la_inconnus_ou_ordinaires_rien_a_dire() {
        for (avant, apres) in [
            // Droits larges dès le départ : le choix a été fait à l'installation.
            (
                ext_droits(Some(true), &["proxy"]),
                ext_droits(Some(true), &["proxy"]),
            ),
            (ext_droits(None, &[]), ext_droits(Some(true), &[])),
            (
                ext_droits(Some(false), &[]),
                ext_droits(Some(false), &["tabs", "cookies"]),
            ),
        ] {
            let a = rapport(vec![avant]);
            let mut b = rapport(vec![apres]);
            assert_eq!(appliquer(&a, &mut b), 0);
            assert_eq!(el(&b).verdict, Verdict::Ok);
        }
    }

    #[test]
    fn permissions_sensibles_identiques_au_verdict() {
        assert_eq!(
            PERMISSIONS_SENSIBLES,
            extensions::verdict::PERMISSIONS_SENSIBLES
        );
    }

    #[test]
    fn auteur_d_une_tache_ignore() {
        let tache = |auteur: &str| {
            Element::nouveau(
                CleElement::nouvelle(Genre::TachePlanifiee, &["t"]),
                Genre::TachePlanifiee,
                "T",
            )
            .attribut_suivi("auteur", auteur)
        };
        let a = rapport(vec![tache(r"PC\jean")]);
        let mut b = rapport(vec![tache(r"PC\marie")]);
        assert_eq!(appliquer(&a, &mut b), 0);
    }

    #[test]
    fn verdict_a_retirer_conserve() {
        let a = rapport(vec![service("valide", None)]);
        let mut e = service("invalide", None);
        e.verdict = Verdict::ARetirer;
        let mut b = rapport(vec![e]);
        appliquer(&a, &mut b);
        assert_eq!(el(&b).verdict, Verdict::ARetirer);
        assert_eq!(codes(el(&b)), [motifs::SIGNATURE_PERDUE]);
    }
}
