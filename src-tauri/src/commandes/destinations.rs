//! « M'y emmener » et « J'ai fait la manipulation » (cahier 1.2).
//!
//! Le front ne transmet que la **clé** d'un élément de la dernière analyse.
//! L'écran ouvert vient d'une liste fermée (`destinations::Destination`),
//! jamais d'une donnée analysée ; il est ouvert par le shell de Windows
//! (`tauri-plugin-opener` appelé depuis Rust, sans permission pour le
//! front). La vérification relance le seul module de l'élément, en lecture
//! seule, sans toucher à l'historique.

use destinations::{Cible, Constat, Destination};
use noyau::{Annulation, Contexte, Element, Rapport, Statut};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

fn interne(detail: impl Into<String>) -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, detail)
}

/// L'élément et son module, relus dans la dernière analyse.
fn element_signale(etat: &Etat, cle: &str) -> Result<(Element, String), ErreurCommande> {
    let dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| interne("verrou empoisonné"))?;
    let resultat = dernier
        .as_ref()
        .ok_or_else(|| ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse"))?;
    trouver(&resultat.rapport, cle)
        .ok_or_else(|| ErreurCommande::new(CodeErreur::ElementInconnu, "élément absent"))
}

fn trouver(rapport: &Rapport, cle: &str) -> Option<(Element, String)> {
    rapport.modules.iter().find_map(|m| {
        m.elements
            .iter()
            .find(|e| e.cle.as_str() == cle)
            .map(|e| (e.clone(), m.module.clone()))
    })
}

/// Destination proposée pour un élément (`None` pour un conteneur).
#[tauri::command]
#[specta::specta]
pub fn destination_de(
    cle: String,
    etat: State<'_, Etat>,
) -> Result<Option<Destination>, ErreurCommande> {
    let (element, _) = element_signale(&etat, &cle)?;
    Ok(destinations::destination(&element))
}

#[tauri::command]
#[specta::specta]
pub fn ouvrir_destination(
    cle: String,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Destination, ErreurCommande> {
    let (element, _) = element_signale(&etat, &cle)?;
    let destination = destinations::destination(&element)
        .ok_or_else(|| ErreurCommande::new(CodeErreur::NonPrisEnCharge, "aucun écran"))?;
    let cible = destination
        .cible()
        .ok_or_else(|| ErreurCommande::new(CodeErreur::NonPrisEnCharge, "pas d'écran à ouvrir"))?;
    let impossible = |detail: String| {
        tracing::warn!(?destination, detail, "écran non ouvert");
        ErreurCommande::new(CodeErreur::OuvertureImpossible, detail)
    };
    match cible {
        Cible::Uri(uri) => app
            .opener()
            .open_url(uri, None::<&str>)
            .map_err(|e| impossible(e.to_string()))?,
        Cible::SousWindows(relatif) => {
            let chemin = systeme::environnement_systeme()
                .systeme
                .windows
                .map(|w| w.join(relatif))
                .ok_or_else(|| impossible("dossier de Windows inconnu".into()))?;
            if !chemin.exists() {
                return Err(impossible("cible absente".into()));
            }
            app.opener()
                .open_path(chemin.to_string_lossy(), None::<&str>)
                .map_err(|e| impossible(e.to_string()))?;
        }
    }
    tracing::info!(?destination, "écran Windows ouvert");
    Ok(destination)
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct VerificationElement {
    pub cle: String,
    pub constat: Constat,
    /// L'élément tel qu'il vient d'être relu, s'il est encore présent.
    pub element: Option<Element>,
}

/// Relit le seul module de l'élément et dit ce qui a changé. Partage le
/// verrou de l'analyse : impossible pendant une analyse complète.
#[tauri::command]
#[specta::specta]
pub async fn verifier_element(
    cle: String,
    etat: State<'_, Etat>,
) -> Result<VerificationElement, ErreurCommande> {
    let (avant, module) = element_signale(&etat, &cle)?;
    let annulation = Annulation::new();
    {
        let mut en_cours = etat
            .analyse_en_cours
            .lock()
            .map_err(|_| interne("verrou empoisonné"))?;
        if en_cours.is_some() {
            return Err(ErreurCommande::new(
                CodeErreur::AnalyseEnCours,
                "une analyse est déjà en cours",
            ));
        }
        *en_cours = Some(annulation.clone());
    }
    let dossier = etat.dossier_donnees.clone();
    let travail = etat.travail.clone();
    let journal = etat.journal.clone();
    let relu = tauri::async_runtime::spawn_blocking(move || {
        let ctx = Contexte {
            env: systeme::environnement_systeme(),
            annulation,
        };
        let base = crate::reputation::charger(dossier.as_deref(), &|p| ctx.env.chemin_affiche(p));
        let modules: Vec<_> = crate::reputation::modules_avec(&base.base, journal.as_ref())
            .into_iter()
            .filter(|m| m.id() == module)
            .collect();
        let rapport = noyau::analyser(&modules, &ctx, &|_| {});
        // Une extension retirée confirme aussi sa demande de retrait.
        crate::suivi::verifier_retraits(travail.as_ref(), &rapport);
        rapport
    })
    .await;
    if let Ok(mut en_cours) = etat.analyse_en_cours.lock() {
        *en_cours = None;
    }
    let rapport = relu.map_err(|e| interne(e.to_string()))?;
    let complet = rapport
        .modules
        .first()
        .is_some_and(|m| m.statut == Statut::Complet);
    let apres = trouver(&rapport, &cle).map(|(mut e, _)| {
        // Signature perdue, éditeur changé : reportés depuis l'élément
        // signalé tant que la situation dure.
        historique::evolution::evoluer_element(&avant, &mut e);
        crate::accord::reporter(&avant, &mut e);
        e
    });
    let constat = destinations::constater(&avant, apres.as_ref(), complet);
    tracing::info!(?constat, "vérification ciblée");
    Ok(VerificationElement {
        cle,
        constat,
        element: apres,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::{CleElement, Genre, ResultatModule};

    #[test]
    fn trouver_rend_l_element_et_son_module() {
        let e = Element::nouveau(
            CleElement::nouvelle(Genre::ReglageSysteme, &["proxy"]),
            Genre::ReglageSysteme,
            "proxy",
        );
        let rapport = Rapport {
            version_format: noyau::VERSION_FORMAT,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "reglages".into(),
                statut: Statut::Complet,
                elements: vec![e],
                avertissements: vec![],
                duree_ms: 0,
            }],
        };
        let (trouve, module) = trouver(&rapport, "reglage:proxy").unwrap_or_else(|| panic!());
        assert_eq!(module, "reglages");
        assert_eq!(destinations::destination(&trouve), Some(Destination::Proxy));
        assert!(trouver(&rapport, "reglage:dns").is_none());
    }
}
