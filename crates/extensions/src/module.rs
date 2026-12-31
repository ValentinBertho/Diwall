//! Module d'analyse « extensions » : navigateurs → profils → extensions,
//! convertis en éléments normalisés (VIG-3, VIG-10, VIG-11).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use noyau::{
    Avertissement, CleElement, Contexte, Element, ErreurModule, Genre, Module, Motif, SortieModule,
    Valeur, Verdict,
};

use crate::chromium::inventaire::{self, ExtensionInventoriee};
use crate::chromium::preferences::EtatActivation;
use crate::chromium::strategies;
use crate::fichiers::{self, ProblemeFichier};
use crate::firefox::extensions_json::{ExtensionFirefox, signature};
use crate::firefox::{inventaire as inventaire_firefox, strategies as strategies_firefox};
use crate::navigateurs::{self, Famille, NavigateurDetecte, Profil};
use crate::reglages_profil::{self, ReglagesProfil};
use crate::source::Source;
use crate::verdict;

pub const ID_MODULE: &str = "extensions";

/// Noms d'attributs : contrat avec l'interface (`attribut.<nom>`) et avec
/// l'historique. Ne pas renommer sans migration.
pub mod attr {
    pub const FAMILLE: &str = "famille";
    pub const INSTALLE: &str = "installe";
    pub const DOSSIER: &str = "dossier";
    pub const NOMBRE_PROFILS: &str = "nombreProfils";
    pub const DOSSIER_PROFIL: &str = "dossierProfil";
    pub const EXTENSIONS_ANALYSEES: &str = "extensionsAnalysees";
    pub const ID: &str = "id";
    pub const VERSION: &str = "version";
    pub const VERSION_MANIFEST: &str = "versionManifest";
    pub const PERMISSIONS: &str = "permissions";
    pub const HOTES_DECLARES: &str = "hotesDeclares";
    pub const HOTES_ACCORDES: &str = "hotesAccordes";
    pub const PERMISSIONS_OPTIONNELLES: &str = "permissionsOptionnelles";
    pub const HOTES_OPTIONNELS: &str = "hotesOptionnels";
    pub const ETAT: &str = "etat";
    pub const RAISONS_DESACTIVATION: &str = "raisonsDesactivation";
    pub const SOURCE: &str = "source";
    pub const CHEMIN: &str = "chemin";
    pub const URL_MISE_A_JOUR: &str = "urlMiseAJour";
    pub const ACCES_SITES_RESTREINT: &str = "accesSitesRestreint";
    /// Firefox : état de la signature Mozilla (`code.signature.*`).
    pub const SIGNATURE: &str = "signature";
    /// Accès effectif à tous les sites (informatif, calculé par le verdict).
    pub const ACCES_TOUS_SITES: &str = "accesTousSites";
    /// Raison donnée par la liste publique qui signale l'extension.
    pub const RAISON_SIGNALEMENT: &str = "raisonSignalement";
    /// Auteur déclaré (manifest Chromium, `creator` Firefox), suivi : un
    /// changement d'auteur peut trahir la revente de l'extension (lot 2.5).
    pub const AUTEUR: &str = "auteur";
    // Réglages du profil (cahier, lot 2.3).
    pub const PAGE_ACCUEIL: &str = "pageAccueil";
    pub const OUVERTURE_DEMARRAGE: &str = "ouvertureDemarrage";
    pub const PAGES_DEMARRAGE: &str = "pagesDemarrage";
    pub const MOTEUR_RECHERCHE: &str = "moteurRecherche";
    pub const SITES_NOTIFICATIONS: &str = "sitesNotifications";
    /// Codes des réglages imposés par une extension (`code.reglagesImposes.*`).
    pub const REGLAGES_IMPOSES: &str = "reglagesImposes";
    /// Noms des extensions qui les imposent.
    /// `AAAA-MM-JJ`, informatif : sert aux ajouts récents.
    pub const DATE_INSTALLATION: &str = "dateInstallation";
    pub const IMPOSE_PAR: &str = "imposePar";
    /// Firefox : réglages fixés par `user.js` (`code.reglagesImposes.*`).
    pub const USER_JS: &str = "userJs";
}

/// Motifs des réglages du profil.
pub mod motifs {
    pub const IMPOSE_PAR_EXTENSION: &str = "reglageImposeParExtension";
    /// Informatif : seule la page Nouvel onglet est remplacée.
    pub const NOUVEL_ONGLET: &str = "nouvelOngletParExtension";
    pub const USER_JS: &str = "reglageImposeUserJs";
}

fn code_etat(etat: Option<EtatActivation>) -> &'static str {
    match etat {
        Some(EtatActivation::Activee) => "activee",
        Some(EtatActivation::Desactivee) => "desactivee",
        None => "inconnu",
    }
}

fn chemin_affiche(chemin: Option<&std::path::Path>, ctx: &Contexte) -> Valeur {
    chemin
        .map(|c| Valeur::Texte(ctx.env.chemin_affiche(c)))
        .unwrap_or(Valeur::Inconnu)
}

/// Source de réputation des extensions (VIG-60). Implémentée par
/// l'application à partir de la base signée (`crates/reputation`) ; ce
/// module n'en dépend pas, pour rester sans cryptographie et testable avec
/// une réputation en mémoire.
pub trait SourceReputation: Send + Sync + std::fmt::Debug {
    fn extension(&self, famille: Famille, id: &str) -> Option<verdict::Reputation>;
}

/// Module « extensions ». Sans source de réputation, les verdicts reposent
/// sur la source et les permissions seules.
#[derive(Debug, Default, Clone)]
pub struct ModuleExtensions {
    pub reputation: Option<Arc<dyn SourceReputation>>,
}

impl ModuleExtensions {
    pub fn avec_reputation(reputation: Arc<dyn SourceReputation>) -> Self {
        Self {
            reputation: Some(reputation),
        }
    }

    fn consulter(&self, famille: Famille, id: &str) -> Option<verdict::Reputation> {
        self.reputation
            .as_ref()
            .and_then(|r| r.extension(famille, id))
    }
}

fn ensemble(v: &Option<BTreeSet<String>>) -> Valeur {
    v.clone().map(Valeur::Ensemble).unwrap_or(Valeur::Inconnu)
}

fn texte(v: &Option<String>) -> Valeur {
    v.clone().map(Valeur::Texte).unwrap_or(Valeur::Inconnu)
}

/// Applique le verdict (VIG-13), avec la réputation de la base (VIG-60)
/// quand elle connaît l'extension.
fn avec_verdict(
    mut el: Element,
    (source, depuis_store): (Source, bool),
    permissions: Option<&BTreeSet<String>>,
    hotes_declares: Option<&BTreeSet<String>>,
    hotes_accordes: Option<&BTreeSet<String>>,
    reputation: Option<&verdict::Reputation>,
) -> Element {
    let d = verdict::decider(verdict::Entree {
        source,
        depuis_store,
        permissions,
        hotes_declares,
        hotes_accordes,
        reputation,
    });
    el.verdict = d.verdict;
    el.motifs = d.motifs;
    if let Some(verdict::Reputation::Risquee {
        raison: Some(raison),
        ..
    }) = reputation
    {
        // Pas un attribut suivi : une liste mise à jour n'est pas un
        // changement sur le PC, et ne remet pas en cause une réponse donnée.
        el = el.attribut(attr::RAISON_SIGNALEMENT, *raison);
    }
    el.attribut(
        attr::ACCES_TOUS_SITES,
        d.acces_tous_sites
            .map(Valeur::Booleen)
            .unwrap_or(Valeur::Inconnu),
    )
}

fn element_navigateur(n: &NavigateurDetecte, ctx: &Contexte) -> Element {
    let cle = CleElement::nouvelle(Genre::Navigateur, &[n.def.id]);
    Element::nouveau(cle, Genre::Navigateur, n.def.nom)
        .attribut(attr::FAMILLE, n.def.famille.nom())
        .attribut(
            attr::INSTALLE,
            n.installe.map(Valeur::Booleen).unwrap_or(Valeur::Inconnu),
        )
        .attribut(attr::DOSSIER, ctx.env.chemin_affiche(&n.dossier))
        .attribut(
            attr::NOMBRE_PROFILS,
            Valeur::Entier(i64::try_from(n.profils.len()).unwrap_or(i64::MAX)),
        )
}

fn element_profil(
    n: &NavigateurDetecte,
    p: &Profil,
    parent: &CleElement,
    ctx: &Contexte,
) -> Element {
    let cle = CleElement::nouvelle(Genre::ProfilNavigateur, &[n.def.id, &p.id_dossier]);
    Element::nouveau(cle, Genre::ProfilNavigateur, p.nom_affiche.clone())
        .avec_parent(parent)
        .attribut(attr::DOSSIER_PROFIL, p.id_dossier.clone())
        .attribut(attr::DOSSIER, ctx.env.chemin_affiche(&p.dossier))
        .attribut(attr::EXTENSIONS_ANALYSEES, true)
}

fn element_extension(
    nav: &str,
    profil: &Profil,
    e: &ExtensionInventoriee,
    parent: &CleElement,
    ctx: &Contexte,
    reputation: Option<&verdict::Reputation>,
) -> Element {
    let cle = CleElement::nouvelle(Genre::ExtensionChromium, &[nav, &profil.id_dossier, &e.id]);
    let etat = code_etat(e.etat);
    let raisons: BTreeSet<String> = e.raisons_desactivation.iter().map(i64::to_string).collect();
    let el = Element::nouveau(
        cle,
        Genre::ExtensionChromium,
        e.nom.clone().unwrap_or_else(|| e.id.clone()),
    )
    .avec_parent(parent)
    .attribut(attr::ID, e.id.clone())
    // Suivis : tout changement entre deux scans est significatif (VIG-51).
    .attribut_suivi(attr::VERSION, texte(&e.version))
    .attribut_suivi(attr::PERMISSIONS, ensemble(&e.permissions))
    .attribut_suivi(attr::HOTES_DECLARES, ensemble(&e.hotes_declares))
    .attribut_suivi(attr::HOTES_ACCORDES, ensemble(&e.hotes_accordes))
    .attribut_suivi(attr::ETAT, etat)
    .attribut_suivi(attr::SOURCE, e.source.code())
    .attribut_suivi(attr::AUTEUR, texte(&e.auteur))
    // Informatifs.
    .attribut(
        attr::VERSION_MANIFEST,
        e.manifest_version
            .map(Valeur::Entier)
            .unwrap_or(Valeur::Inconnu),
    )
    .attribut(
        attr::PERMISSIONS_OPTIONNELLES,
        ensemble(&e.permissions_optionnelles),
    )
    .attribut(attr::HOTES_OPTIONNELS, ensemble(&e.hotes_optionnels))
    .attribut(attr::RAISONS_DESACTIVATION, raisons)
    .attribut(attr::CHEMIN, chemin_affiche(e.chemin.as_deref(), ctx))
    .attribut(attr::URL_MISE_A_JOUR, texte(&e.url_mise_a_jour))
    .attribut(
        attr::ACCES_SITES_RESTREINT,
        e.acces_sites_restreint
            .map(Valeur::Booleen)
            .unwrap_or(Valeur::Inconnu),
    );
    let el = avec_date(el, e.date_installation.as_deref());
    avec_verdict(
        el,
        (e.source, e.depuis_store),
        e.permissions.as_ref(),
        e.hotes_declares.as_ref(),
        e.hotes_accordes.as_ref(),
        reputation,
    )
}

/// Même contrat d'attributs que [`element_extension`] (suivis identiques),
/// pour que l'historique et le verdict traitent les deux familles pareil.
fn element_extension_firefox(
    profil: &Profil,
    e: &ExtensionFirefox,
    parent: &CleElement,
    ctx: &Contexte,
    reputation: Option<&verdict::Reputation>,
) -> Element {
    let cle = CleElement::nouvelle(
        Genre::ExtensionFirefox,
        &["firefox", &profil.id_dossier, &e.id],
    );
    let el = Element::nouveau(
        cle,
        Genre::ExtensionFirefox,
        e.nom.clone().unwrap_or_else(|| e.id.clone()),
    )
    .avec_parent(parent)
    .attribut(attr::ID, e.id.clone())
    .attribut_suivi(attr::VERSION, texte(&e.version))
    .attribut_suivi(attr::PERMISSIONS, ensemble(&e.permissions))
    .attribut_suivi(attr::HOTES_DECLARES, ensemble(&e.hotes_declares))
    .attribut_suivi(attr::HOTES_ACCORDES, ensemble(&e.hotes_accordes))
    .attribut_suivi(attr::ETAT, code_etat(e.etat))
    .attribut_suivi(attr::SOURCE, e.source.code())
    .attribut_suivi(attr::AUTEUR, texte(&e.auteur))
    .attribut(
        attr::VERSION_MANIFEST,
        e.manifest_version
            .map(Valeur::Entier)
            .unwrap_or(Valeur::Inconnu),
    )
    .attribut(
        attr::PERMISSIONS_OPTIONNELLES,
        ensemble(&e.permissions_optionnelles),
    )
    .attribut(attr::HOTES_OPTIONNELS, ensemble(&e.hotes_optionnels))
    .attribut(attr::RAISONS_DESACTIVATION, e.raisons_desactivation.clone())
    .attribut(attr::SIGNATURE, signature::code(e.signature))
    .attribut(
        attr::CHEMIN,
        chemin_affiche(e.chemin.as_deref().map(std::path::Path::new), ctx),
    )
    .attribut(attr::URL_MISE_A_JOUR, texte(&e.url_mise_a_jour));
    let el = avec_date(el, e.date_installation.as_deref());
    avec_verdict(
        el,
        (e.source, e.source == Source::Store),
        e.permissions.as_ref(),
        e.hotes_declares.as_ref(),
        e.hotes_accordes.as_ref(),
        reputation,
    )
}

fn avec_date(el: Element, date: Option<&str>) -> Element {
    match date {
        Some(d) => el.attribut(attr::DATE_INSTALLATION, d),
        None => el,
    }
}

fn texte_ou_inconnu(v: Option<&str>) -> Valeur {
    v.map(|s| Valeur::Texte(s.to_owned()))
        .unwrap_or(Valeur::Inconnu)
}

/// Élément « réglages du profil ». Une valeur qui change apparaît dans
/// Changements ; « À vérifier » seulement si une extension ou un `user.js`
/// impose un réglage (cahier, D6).
fn element_reglages(
    n: &NavigateurDetecte,
    p: &Profil,
    r: &ReglagesProfil,
    imposes: &BTreeMap<&'static str, BTreeSet<String>>,
    parent: &CleElement,
) -> Element {
    let cle = CleElement::nouvelle(Genre::ReglagesNavigateur, &[n.def.id, &p.id_dossier]);
    let nouvel_onglet_seul = imposes
        .keys()
        .all(|c| *c == reglages_profil::reglage::NOUVEL_ONGLET);
    let codes: BTreeSet<String> = imposes.keys().map(|c| (*c).to_owned()).collect();
    let noms: BTreeSet<String> = imposes.values().flatten().cloned().collect();
    let mut e = Element::nouveau(cle, Genre::ReglagesNavigateur, p.nom_affiche.clone())
        .avec_parent(parent)
        .attribut_suivi(
            attr::PAGE_ACCUEIL,
            texte_ou_inconnu(r.page_accueil.as_deref()),
        )
        .attribut_suivi(attr::OUVERTURE_DEMARRAGE, texte_ou_inconnu(r.ouverture))
        .attribut_suivi(attr::PAGES_DEMARRAGE, r.pages_demarrage.clone())
        .attribut_suivi(
            attr::MOTEUR_RECHERCHE,
            texte_ou_inconnu(r.moteur.as_deref()),
        )
        .attribut_suivi(attr::REGLAGES_IMPOSES, codes)
        .attribut_suivi(attr::IMPOSE_PAR, noms.clone());
    if let Some(sites) = &r.notifications {
        e = e.attribut_suivi(attr::SITES_NOTIFICATIONS, sites.clone());
    }
    // Toujours présent (vide compris) : l'apparition d'un `user.js` est un
    // changement, et l'écart ne compare que les attributs suivis des deux
    // côtés.
    let codes: BTreeSet<String> = r.user_js.iter().map(|c| (*c).to_owned()).collect();
    e = e.attribut_suivi(attr::USER_JS, codes);
    if !r.user_js.is_empty() {
        e.motifs.push(Motif {
            code: motifs::USER_JS.to_owned(),
            source: Some("user.js".to_owned()),
        });
    }
    if !noms.is_empty() {
        e.motifs.push(Motif {
            // La page Nouvel onglet est ce qu'on installe pour elle-même
            // (photo, tâches…) : elle ne détourne aucune recherche.
            code: if nouvel_onglet_seul {
                motifs::NOUVEL_ONGLET
            } else {
                motifs::IMPOSE_PAR_EXTENSION
            }
            .to_owned(),
            source: Some(noms.into_iter().collect::<Vec<_>>().join(", ")),
        });
    }
    e.verdict = if e.motifs.iter().any(|m| m.code != motifs::NOUVEL_ONGLET) {
        Verdict::AVerifier
    } else if r.page_accueil.is_none() {
        // Préférences illisibles ou absentes : rien n'a été vérifié.
        Verdict::NonEvalue
    } else {
        Verdict::Ok
    };
    e
}

/// Fichier texte facultatif d'un profil (absent = vide).
fn texte_facultatif(
    chemin: &Path,
    ctx: &Contexte,
    avertissements: &mut Vec<Avertissement>,
) -> String {
    match fichiers::lire_octets(chemin) {
        Ok(o) => String::from_utf8_lossy(&o).into_owned(),
        Err(ProblemeFichier::Absent) => String::new(),
        Err(p) => {
            avertissements.extend(p.avertissement(&ctx.env, chemin));
            String::new()
        }
    }
}

/// Réglages d'un profil Firefox et identifiants des extensions qui en
/// imposent.
fn reglages_firefox(
    dossier: &Path,
    ctx: &Contexte,
    avertissements: &mut Vec<Avertissement>,
) -> (ReglagesProfil, BTreeMap<&'static str, BTreeSet<String>>) {
    let prefs = reglages_profil::prefs_js(&texte_facultatif(
        &dossier.join("prefs.js"),
        ctx,
        avertissements,
    ));
    let user_js = reglages_profil::prefs_js(&texte_facultatif(
        &dossier.join("user.js"),
        ctx,
        avertissements,
    ));
    let chemin = dossier.join("extension-settings.json");
    let imposes = match fichiers::lire_json(&chemin) {
        Ok(v) => reglages_profil::imposes_firefox(&v),
        Err(ProblemeFichier::Absent) => BTreeMap::new(),
        Err(p) => {
            avertissements.extend(p.avertissement(&ctx.env, &chemin));
            BTreeMap::new()
        }
    };
    (reglages_profil::firefox(&prefs, &user_js), imposes)
}

impl Module for ModuleExtensions {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let mut avertissements: Vec<Avertissement> = Vec::new();
        let mut elements = Vec::new();

        for nav in navigateurs::detecter(&ctx.env, &mut avertissements) {
            let el_nav = element_navigateur(&nav, ctx);
            let cle_nav = el_nav.cle.clone();
            elements.push(el_nav);

            let imposees = match (nav.def.famille, nav.def.cle_strategies) {
                (Famille::Chromium, Some(cle)) => {
                    strategies::ids_imposes(cle, &ctx.env, &mut avertissements)
                }
                (Famille::Firefox, _) => {
                    strategies_firefox::ids_imposes(&ctx.env, &mut avertissements)
                }
                _ => BTreeSet::new(),
            };

            for profil in &nav.profils {
                if ctx.annulation.est_annulee() {
                    return Ok(SortieModule {
                        elements,
                        avertissements,
                    });
                }
                let el_profil = element_profil(&nav, profil, &cle_nav, ctx);
                let cle_profil = el_profil.cle.clone();
                elements.push(el_profil);

                let avant = elements.len();
                let mut imposes: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
                let reglages = match nav.def.famille {
                    Famille::Chromium => {
                        let (prefs, securisees) = inventaire::lire_les_preferences(
                            &profil.dossier,
                            &ctx.env,
                            &mut avertissements,
                        );
                        let extensions = inventaire::inventorier_avec(
                            &profil.dossier,
                            prefs.as_ref(),
                            securisees.as_ref(),
                            &imposees,
                            &ctx.env,
                            &mut avertissements,
                        );
                        for e in &extensions {
                            let nom = e.nom.clone().unwrap_or_else(|| e.id.clone());
                            for code in &e.impose {
                                imposes.entry(code).or_default().insert(nom.clone());
                            }
                        }
                        elements.extend(extensions.iter().map(|e| {
                            let r = self.consulter(Famille::Chromium, &e.id);
                            element_extension(nav.def.id, profil, e, &cle_profil, ctx, r.as_ref())
                        }));
                        reglages_profil::chromium(prefs.as_ref(), securisees.as_ref())
                    }
                    Famille::Firefox => {
                        let extensions = inventaire_firefox::inventorier_profil(
                            &profil.dossier,
                            &imposees,
                            &ctx.env,
                            &mut avertissements,
                        );
                        let (reglages, par_id) =
                            reglages_firefox(&profil.dossier, ctx, &mut avertissements);
                        for (code, ids) in par_id {
                            let noms = ids.into_iter().map(|id| {
                                extensions
                                    .iter()
                                    .find(|e| e.id == id)
                                    .and_then(|e| e.nom.clone())
                                    .unwrap_or(id)
                            });
                            imposes.entry(code).or_default().extend(noms);
                        }
                        elements.extend(extensions.iter().map(|e| {
                            let r = self.consulter(Famille::Firefox, &e.id);
                            element_extension_firefox(profil, e, &cle_profil, ctx, r.as_ref())
                        }));
                        reglages
                    }
                };
                elements.push(element_reglages(
                    &nav,
                    profil,
                    &reglages,
                    &imposes,
                    &cle_profil,
                ));
                tracing::info!(
                    navigateur = nav.def.id,
                    profil = %profil.id_dossier,
                    extensions = elements.len() - avant,
                    "profil inventorié"
                );
            }
        }

        Ok(SortieModule {
            elements,
            avertissements,
        })
    }
}
