//! Verdict d'une extension (VIG-13, EXT-05, EXT-06), Chromium et Firefox.
//!
//! Fonction pure sur ce que l'inventaire a lu : source, permissions et hôtes.
//! Règles (détail et justification dans `docs/questions-ouvertes.md`) :
//!
//! - signalée comme malveillante par la base de réputation (VIG-60) →
//!   `À retirer`, avec la source du signalement ;
//! - signalée comme risquée → au moins `À vérifier`, avec la source, en plus
//!   des motifs des règles ci-dessous ;
//! - installée hors de la boutique (mode développeur, logiciel tiers, source
//!   inconnue, non signée sous Firefox) **et** accès étendu (tous les sites
//!   ou permission sensible) → `À vérifier` ;
//! - hors boutique et permissions illisibles → `À vérifier` (on ne peut pas
//!   conclure, et l'origine n'est pas rassurante) ;
//! - servie par la boutique mais ajoutée par un autre logiciel, avec un accès
//!   étendu → `À vérifier`, avec un motif qui ne la dit pas « hors boutique » ;
//! - imposée par une stratégie **et** accès à tous les sites → `À vérifier` :
//!   normal sur un PC d'entreprise, mais une stratégie imposée est aussi un
//!   procédé connu des logiciels publicitaires sur un PC personnel ;
//! - tout le reste → `OK`, y compris une extension de la boutique qui lit
//!   tous les sites (cas très courant : bloqueurs, gestionnaires de mots de
//!   passe) ; l'attribut `accesTousSites` le dit sans dégrader le verdict.
//!
//! Une extension désactivée garde le même verdict : elle peut être réactivée
//! à tout moment, et la désactivation est déjà visible dans l'attribut `etat`.
//!
//! Ce module ne lit rien et n'écrit rien : il ne fait que décider.

use std::collections::BTreeSet;

use noyau::{Motif, Verdict};

use crate::source::Source;

/// Codes de motif stables : contrat avec l'interface (`motif.<code>`) et
/// avec l'historique. Ne pas renommer.
pub mod code {
    pub const HORS_STORE_ACCES_TOUS_SITES: &str = "extHorsStoreTousSites";
    pub const HORS_STORE_PERMISSION_SENSIBLE: &str = "extHorsStorePermissionSensible";
    pub const HORS_STORE_PERMISSIONS_INCONNUES: &str = "extHorsStorePermissionsInconnues";
    pub const STRATEGIE_ACCES_TOUS_SITES: &str = "extStrategieTousSites";
    pub const SIGNALEE: &str = "extSignalee";
    pub const RISQUEE: &str = "extRisquee";
    /// Signalée ou retirée de la boutique, sans que la source dise pourquoi.
    pub const SANS_RAISON: &str = "extSansRaison";
    /// De la boutique, mais ajoutée par un autre logiciel.
    pub const POSEE_PAR_LOGICIEL: &str = "extPoseeParLogiciel";
}

/// Permissions d'API qui donnent, seules, un pouvoir étendu sur le
/// navigateur ou le système, quelle que soit la liste des sites :
/// - `debugger` : contrôle complet des pages via le protocole des outils de
///   développement (lecture des mots de passe saisis, des cookies…) ;
/// - `nativeMessaging` : dialogue avec un programme installé sur le PC, hors
///   du navigateur ;
/// - `proxy` : peut faire passer toute la navigation par un serveur tiers ;
/// - `management` : peut désactiver ou désinstaller d'autres extensions (un
///   bloqueur de publicité, une extension de sécurité).
///
/// Volontairement courte : `tabs`, `cookies`, `history`, `downloads`… sont
/// très répandues dans des extensions saines et ne disent rien seules.
pub const PERMISSIONS_SENSIBLES: &[&str] = &["debugger", "nativeMessaging", "proxy", "management"];

/// Réputation d'une extension, fournie par la base (VIG-60).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reputation {
    /// Signalée comme malveillante ; `source` = origine du signalement.
    Malveillante { source: String },
    /// Comportement douteux signalé (publicité injectée, collecte
    /// excessive…) ; `source` = origine du signalement.
    /// `raison` : code de la raison donnée par cette source (liste fermée de
    /// la base), si elle en donne une.
    Risquee {
        source: String,
        raison: Option<&'static str>,
    },
    /// Signalée sans raison connue : aucun comportement n'est reproché.
    SansRaison { source: String },
    /// Connue mais sans signalement : n'influence pas le verdict.
    Connue,
}

/// Ce que le verdict regarde. Les ensembles valent `None` quand
/// l'information n'a pas pu être lue (manifest absent ou corrompu).
#[derive(Debug, Clone, Copy)]
pub struct Entree<'a> {
    pub source: Source,
    /// Servie par la boutique, même si un autre logiciel l'a ajoutée.
    pub depuis_store: bool,
    pub permissions: Option<&'a BTreeSet<String>>,
    pub hotes_declares: Option<&'a BTreeSet<String>>,
    pub hotes_accordes: Option<&'a BTreeSet<String>>,
    pub reputation: Option<&'a Reputation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub verdict: Verdict,
    pub motifs: Vec<Motif>,
    /// `None` si aucun hôte n'a pu être lu.
    pub acces_tous_sites: Option<bool>,
}

/// Un motif d'hôte couvre-t-il tous les sites ? `<all_urls>`, ou un schéma
/// web (`*`, `http`, `https`, `ws`, `wss`) ou `file` avec l'hôte `*` (pas
/// `*.exemple.fr`). Insensible à la casse ; tout format inattendu → `false`.
pub fn est_hote_large(motif: &str) -> bool {
    let m = motif.trim().to_ascii_lowercase();
    if m == "<all_urls>" {
        return true;
    }
    let Some((schema, reste)) = m.split_once("://") else {
        return false;
    };
    if schema == "file" {
        return true;
    }
    if !matches!(schema, "*" | "http" | "https" | "ws" | "wss") {
        return false;
    }
    let hote = reste.split('/').next().unwrap_or_default();
    // Un port éventuel (`*:8080`) ne restreint pas les sites.
    hote.split(':').next() == Some("*")
}

fn large(ens: Option<&BTreeSet<String>>) -> Option<bool> {
    ens.map(|e| e.iter().any(|h| est_hote_large(h)))
}

/// Accès effectif à tous les sites. Les hôtes accordés priment quand ils
/// sont connus et non vides (l'utilisateur a pu restreindre l'accès) ;
/// sinon on retient les hôtes déclarés (y compris `content_scripts`) : en
/// cas de doute, on préfère signaler.
pub fn acces_tous_sites(
    declares: Option<&BTreeSet<String>>,
    accordes: Option<&BTreeSet<String>>,
) -> Option<bool> {
    match accordes {
        Some(a) if !a.is_empty() => large(Some(a)),
        _ => large(declares),
    }
}

pub fn permission_sensible(permissions: Option<&BTreeSet<String>>) -> bool {
    permissions.is_some_and(|p| {
        p.iter()
            .any(|x| PERMISSIONS_SENSIBLES.contains(&x.as_str()))
    })
}

fn motif(code: &str) -> Motif {
    Motif {
        code: code.to_owned(),
        source: None,
    }
}

pub fn decider(e: Entree<'_>) -> Decision {
    let tous_sites = acces_tous_sites(e.hotes_declares, e.hotes_accordes);
    let sensible = permission_sensible(e.permissions);
    let decision = |verdict, motifs| Decision {
        verdict,
        motifs,
        acces_tous_sites: tous_sites,
    };

    if let Some(Reputation::Malveillante { source }) = e.reputation {
        return decision(
            Verdict::ARetirer,
            vec![Motif {
                code: code::SIGNALEE.to_owned(),
                source: Some(source.clone()),
            }],
        );
    }

    let regles = match e.source {
        // Un logiciel installé (antivirus, lecteur PDF…) peut ajouter une
        // extension de la boutique : ne pas la dire « hors boutique ».
        Source::Externe if e.depuis_store => {
            if tous_sites == Some(true) || sensible {
                decision(Verdict::AVerifier, vec![motif(code::POSEE_PAR_LOGICIEL)])
            } else {
                decision(Verdict::Ok, Vec::new())
            }
        }
        Source::ModeDeveloppeur | Source::Externe | Source::Inconnue => {
            let mut motifs = Vec::new();
            if tous_sites == Some(true) {
                motifs.push(motif(code::HORS_STORE_ACCES_TOUS_SITES));
            }
            if sensible {
                motifs.push(motif(code::HORS_STORE_PERMISSION_SENSIBLE));
            }
            if e.permissions.is_none() && e.hotes_declares.is_none() {
                motifs.push(motif(code::HORS_STORE_PERMISSIONS_INCONNUES));
            }
            if motifs.is_empty() {
                decision(Verdict::Ok, motifs)
            } else {
                decision(Verdict::AVerifier, motifs)
            }
        }
        Source::Strategie if tous_sites == Some(true) => decision(
            Verdict::AVerifier,
            vec![motif(code::STRATEGIE_ACCES_TOUS_SITES)],
        ),
        Source::Strategie | Source::Store => decision(Verdict::Ok, Vec::new()),
    };
    let (code, source) = match e.reputation {
        Some(Reputation::Risquee { source, .. }) => (code::RISQUEE, source),
        Some(Reputation::SansRaison { source }) => (code::SANS_RAISON, source),
        _ => return regles,
    };
    let mut motifs = vec![Motif {
        code: code.to_owned(),
        source: Some(source.clone()),
    }];
    motifs.extend(regles.motifs);
    decision(Verdict::AVerifier, motifs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ens(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn hotes_larges() {
        for h in [
            "<all_urls>",
            "*://*/*",
            "https://*/*",
            "http://*/",
            "HTTPS://*/*",
            "file:///*",
            "*://*:8080/*",
            "wss://*/*",
        ] {
            assert!(est_hote_large(h), "{h}");
        }
        for h in [
            "*://*.banque.fr/*",
            "https://exemple.fr/*",
            "chrome://*/*",
            "",
            "tabs",
            "*",
            "://",
        ] {
            assert!(!est_hote_large(h), "{h}");
        }
    }

    #[test]
    fn hotes_accordes_priment_s_ils_sont_connus() {
        let d = ens(&["<all_urls>"]);
        let a = ens(&["https://exemple.fr/*"]);
        assert_eq!(acces_tous_sites(Some(&d), Some(&a)), Some(false));
        assert_eq!(acces_tous_sites(Some(&d), Some(&ens(&[]))), Some(true));
        assert_eq!(acces_tous_sites(Some(&d), None), Some(true));
        assert_eq!(acces_tous_sites(None, None), None);
    }

    struct Cas {
        source: Source,
        perms: Option<&'static [&'static str]>,
        hotes: Option<&'static [&'static str]>,
        verdict: Verdict,
        motifs: &'static [&'static str],
    }

    #[test]
    #[rustfmt::skip]
    fn table_de_decision() {
        use Source::*;
        let cas = [
            // Boutique : toujours OK, même avec tous les sites.
            Cas { source: Store, perms: Some(&["tabs"]), hotes: Some(&["<all_urls>"]), verdict: Verdict::Ok, motifs: &[] },
            Cas { source: Store, perms: Some(&["debugger"]), hotes: Some(&[]), verdict: Verdict::Ok, motifs: &[] },
            Cas { source: Store, perms: None, hotes: None, verdict: Verdict::Ok, motifs: &[] },
            // Hors boutique.
            Cas { source: ModeDeveloppeur, perms: Some(&[]), hotes: Some(&["*://*/*"]), verdict: Verdict::AVerifier, motifs: &[code::HORS_STORE_ACCES_TOUS_SITES] },
            Cas { source: Externe, perms: Some(&["nativeMessaging"]), hotes: Some(&[]), verdict: Verdict::AVerifier, motifs: &[code::HORS_STORE_PERMISSION_SENSIBLE] },
            Cas { source: Inconnue, perms: Some(&["proxy"]), hotes: Some(&["<all_urls>"]), verdict: Verdict::AVerifier, motifs: &[code::HORS_STORE_ACCES_TOUS_SITES, code::HORS_STORE_PERMISSION_SENSIBLE] },
            Cas { source: ModeDeveloppeur, perms: Some(&["storage"]), hotes: Some(&["https://exemple.fr/*"]), verdict: Verdict::Ok, motifs: &[] },
            Cas { source: Externe, perms: None, hotes: None, verdict: Verdict::AVerifier, motifs: &[code::HORS_STORE_PERMISSIONS_INCONNUES] },
            // Stratégie.
            Cas { source: Strategie, perms: Some(&[]), hotes: Some(&["<all_urls>"]), verdict: Verdict::AVerifier, motifs: &[code::STRATEGIE_ACCES_TOUS_SITES] },
            Cas { source: Strategie, perms: Some(&["management"]), hotes: Some(&[]), verdict: Verdict::Ok, motifs: &[] },
            Cas { source: Strategie, perms: None, hotes: None, verdict: Verdict::Ok, motifs: &[] },
        ];
        for (i, c) in cas.iter().enumerate() {
            let p = c.perms.map(ens);
            let h = c.hotes.map(ens);
            let d = decider(Entree {
                source: c.source,
                depuis_store: false,
                permissions: p.as_ref(),
                hotes_declares: h.as_ref(),
                hotes_accordes: None,
                reputation: None,
            });
            assert_eq!(d.verdict, c.verdict, "cas {i}");
            let codes: Vec<&str> = d.motifs.iter().map(|m| m.code.as_str()).collect();
            assert_eq!(codes, c.motifs, "cas {i}");
        }
    }

    #[test]
    fn reputation_malveillante_prime() {
        let r = Reputation::Malveillante {
            source: "liste-x".into(),
        };
        let d = decider(Entree {
            source: Source::Store,
            depuis_store: false,
            permissions: None,
            hotes_declares: None,
            hotes_accordes: None,
            reputation: Some(&r),
        });
        assert_eq!(d.verdict, Verdict::ARetirer);
        assert_eq!(d.motifs[0].source.as_deref(), Some("liste-x"));
        let connue = decider(Entree {
            source: Source::Store,
            depuis_store: false,
            permissions: None,
            hotes_declares: None,
            hotes_accordes: None,
            reputation: Some(&Reputation::Connue),
        });
        assert_eq!(connue.verdict, Verdict::Ok);
    }

    #[test]
    fn reputation_risquee_au_moins_a_verifier() {
        let r = Reputation::Risquee {
            source: "liste-y".into(),
            raison: Some("espion"),
        };
        let store = decider(Entree {
            source: Source::Store,
            depuis_store: false,
            permissions: None,
            hotes_declares: None,
            hotes_accordes: None,
            reputation: Some(&r),
        });
        assert_eq!(store.verdict, Verdict::AVerifier);
        assert_eq!(store.motifs.len(), 1);
        assert_eq!(store.motifs[0].code, code::RISQUEE);
        assert_eq!(store.motifs[0].source.as_deref(), Some("liste-y"));
        // Les motifs des règles de permissions s'ajoutent.
        let hotes = ens(&["<all_urls>"]);
        let dev = decider(Entree {
            source: Source::ModeDeveloppeur,
            depuis_store: false,
            permissions: None,
            hotes_declares: Some(&hotes),
            hotes_accordes: None,
            reputation: Some(&r),
        });
        let codes: Vec<&str> = dev.motifs.iter().map(|m| m.code.as_str()).collect();
        assert_eq!(codes, [code::RISQUEE, code::HORS_STORE_ACCES_TOUS_SITES]);
    }
}
