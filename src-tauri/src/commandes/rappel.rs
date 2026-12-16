//! Rappel (VIG-70, cahier 3.5) : activation à la demande de l'utilisateur.

use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::rappel::{Lancement, RappelVue, changer};
use crate::travail::FrequenceRappel;

/// Active ou désactive le rappel, puis renvoie son nouvel état.
#[tauri::command]
#[specta::specta]
pub async fn definir_rappel(
    actif: bool,
    frequence: FrequenceRappel,
    etat: State<'_, Etat>,
) -> Result<RappelVue, ErreurCommande> {
    if !etat.rappel_disponible {
        return Err(ErreurCommande::new(
            CodeErreur::RappelIndisponible,
            "rappel indisponible",
        ));
    }
    let travail = etat.travail.clone().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })?;
    let planificateur = etat.planificateur.clone();
    let exe = std::env::current_exe()
        .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.kind().to_string()))?;
    // `schtasks` est un processus externe : hors du fil des commandes async.
    tauri::async_runtime::spawn_blocking(move || {
        let temp = std::env::var("TEMP").ok();
        changer(
            planificateur.as_ref(),
            &travail,
            actif,
            frequence,
            &Lancement {
                exe: &exe,
                dossier_temp: temp.as_deref(),
                aujourd_hui: ::rappel::Date::aujourd_hui(),
            },
        )
    })
    .await
    .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))??;
    if let Ok(mut avis) = etat.avis_rappel.lock() {
        *avis = None;
    }
    Ok(etat.rappel_vue())
}
