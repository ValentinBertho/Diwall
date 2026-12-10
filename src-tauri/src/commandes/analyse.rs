//! Commandes de l'analyse : lancement, annulation, état.

use noyau::{Annulation, Contexte, Progression, Rapport};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_specta::Event;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::evenements::ProgressionAnalyse;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct EtatApp {
    pub version: String,
    /// Identifiants des modules disponibles, dans l'ordre d'affichage.
    pub modules: Vec<String>,
    pub analyse_en_cours: bool,
    pub dernier_rapport: Option<Rapport>,
    pub est_eleve: bool,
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
        dernier_rapport: etat.dernier_rapport.lock().ok().and_then(|r| r.clone()),
        est_eleve: systeme::elevation::est_eleve(),
    }
}

/// Lance une analyse complète (lecture seule) et renvoie le rapport.
/// L'avancement est publié par l'événement `ProgressionAnalyse`.
#[tauri::command]
#[specta::specta]
pub async fn analyser(app: AppHandle, etat: State<'_, Etat>) -> Result<Rapport, ErreurCommande> {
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
    let resultat = tauri::async_runtime::spawn_blocking(move || {
        let ctx = Contexte {
            env: systeme::environnement_systeme(),
            annulation,
        };
        let modules = crate::modules();
        noyau::analyser(&modules, &ctx, &|p| {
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
        })
    })
    .await;

    // Toujours libérer le verrou d'analyse, même en cas d'échec.
    if let Ok(mut en_cours) = etat.analyse_en_cours.lock() {
        *en_cours = None;
    }
    let rapport = resultat.map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))?;
    if let Ok(mut dernier) = etat.dernier_rapport.lock() {
        *dernier = Some(rapport.clone());
    }
    Ok(rapport)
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
