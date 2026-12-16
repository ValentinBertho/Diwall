//! Commandes de l'analyse : lancement, annulation, état.

use historique::Resume;
use noyau::{Annulation, Contexte, Progression};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::evenements::ProgressionAnalyse;
use crate::suivi::{ResultatAnalyse, suivre, verifier_retraits};
use crate::travail::Preferences;
use extensions::retrait::RetraitDemande;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct EtatApp {
    pub version: String,
    /// Identifiants des modules disponibles, dans l'ordre d'affichage.
    pub modules: Vec<String>,
    pub analyse_en_cours: bool,
    /// Résultat de la dernière analyse de cette session (mémoire).
    pub dernier_resultat: Option<ResultatAnalyse>,
    /// Historique sur disque ; `None` s'il est indisponible.
    pub historique: Option<Resume>,
    pub est_eleve: bool,
    pub preferences: Preferences,
    /// Retraits d'extension demandés, pas encore confirmés (VIG-14).
    pub retraits_demandes: Vec<RetraitDemande>,
    /// Rappel mensuel (VIG-70).
    pub rappel: crate::rappel::RappelVue,
}

#[tauri::command]
#[specta::specta]
pub fn etat(app: AppHandle, etat: State<'_, Etat>) -> EtatApp {
    EtatApp {
        version: app.package_info().version.to_string(),
        modules: crate::modules().iter().map(|m| m.id().to_owned()).collect(),
        analyse_en_cours: etat
            .analyse_en_cours
            .lock()
            .map(|a| a.is_some())
            .unwrap_or(false),
        dernier_resultat: etat.dernier_resultat.lock().ok().and_then(|r| r.clone()),
        // Simple liste du dossier : pas de relecture des analyses.
        historique: etat.historique.as_ref().and_then(|h| match h.resume() {
            Ok(r) => Some(r),
            Err(e) => {
                tracing::warn!(erreur = %e, "historique illisible");
                None
            }
        }),
        est_eleve: systeme::elevation::est_eleve(),
        preferences: etat
            .travail
            .as_ref()
            .map(|t| t.preferences())
            .unwrap_or_default(),
        retraits_demandes: etat
            .travail
            .as_ref()
            .map(|t| t.retraits())
            .unwrap_or_default(),
        rappel: etat.rappel_vue(),
    }
}

/// Lance une analyse complète (lecture seule sur le système), l'enregistre
/// dans l'historique et la compare à la précédente. L'avancement est publié
/// par l'événement `ProgressionAnalyse`.
#[tauri::command]
#[specta::specta]
pub async fn analyser(
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<ResultatAnalyse, ErreurCommande> {
    let annulation = Annulation::new();
    {
        let mut en_cours = etat
            .analyse_en_cours
            .lock()
            .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
        if en_cours.is_some() {
            return Err(ErreurCommande::new(
                CodeErreur::AnalyseEnCours,
                "une analyse est déjà en cours",
            ));
        }
        *en_cours = Some(annulation.clone());
    }

    let app_fil = app.clone();
    // Conservation choisie par l'utilisateur (cahier 1.4).
    let conservation = etat
        .travail
        .as_ref()
        .map(|t| t.preferences().conservation)
        .unwrap_or(24);
    let historique = etat
        .historique
        .clone()
        .map(|h| h.avec_conservation(conservation as usize));
    let dossier_donnees = etat.dossier_donnees.clone();
    let travail = etat.travail.clone();
    let approbations = etat.approbations.clone();
    let resultat = tauri::async_runtime::spawn_blocking(move || {
        let ctx = Contexte {
            env: systeme::environnement_systeme(),
            annulation,
        };
        let base =
            crate::reputation::charger(dossier_donnees.as_deref(), &|p| ctx.env.chemin_affiche(p));
        let modules = crate::reputation::modules_avec(&base.base);
        let rapport = noyau::analyser(&modules, &ctx, &|p| {
            let evenement = match p {
                Progression::Debut { module } => ProgressionAnalyse {
                    module: module.to_owned(),
                    statut: None,
                },
                Progression::Fin { module, statut } => ProgressionAnalyse {
                    module: module.to_owned(),
                    statut: Some(statut),
                },
            };
            if let Err(e) = evenement.emit(&app_fil) {
                tracing::warn!(erreur = %e, "événement d'avancement non émis");
            }
        });
        // Seules écritures : dans notre propre dossier de données.
        let retraits = verifier_retraits(travail.as_ref(), &rapport);
        ResultatAnalyse {
            retraits,
            ..suivre(
                historique.as_ref(),
                approbations.as_ref(),
                rapport,
                crate::reputation::InfoBase::depuis(&base),
            )
        }
    })
    .await;

    // Toujours libérer le verrou d'analyse, même en cas d'échec.
    if let Ok(mut en_cours) = etat.analyse_en_cours.lock() {
        *en_cours = None;
    }
    let resultat = resultat.map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))?;
    if let Ok(mut dernier) = etat.dernier_resultat.lock() {
        *dernier = Some(resultat.clone());
    }
    Ok(resultat)
}

#[tauri::command]
#[specta::specta]
pub fn annuler_analyse(etat: State<'_, Etat>) {
    if let Ok(en_cours) = etat.analyse_en_cours.lock()
        && let Some(a) = en_cours.as_ref()
    {
        tracing::info!("annulation de l'analyse demandée");
        a.annuler();
    }
}
