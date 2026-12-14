//! Diagnostic de l'élévation à la demande (VIG-4).
//!
//! L'interface affiche l'explication AVANT d'appeler cette commande ; c'est
//! seulement ensuite que Windows présente son invite UAC.

use serde::Serialize;
use systeme::elevation::{
    ActionPrivilegiee, ErreurElevation, IssueElevation, code_sortie, executer_eleve,
};

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ResultatElevation {
    /// Le processus élevé a confirmé avoir les droits administrateur.
    Reussie,
    /// L'utilisateur a refusé l'invite Windows.
    Refusee,
    /// Pas d'élévation possible ici (hors Windows).
    NonPriseEnCharge,
    Echec {
        detail: String,
    },
}

#[tauri::command]
#[specta::specta]
pub async fn tester_elevation() -> ResultatElevation {
    let issue =
        tauri::async_runtime::spawn_blocking(|| executer_eleve(&ActionPrivilegiee::Diagnostic))
            .await;
    match issue {
        Ok(Ok(IssueElevation::Terminee {
            code: code_sortie::SUCCES,
        })) => ResultatElevation::Reussie,
        Ok(Ok(IssueElevation::Terminee { code })) => ResultatElevation::Echec {
            detail: format!("code de sortie {code}"),
        },
        Ok(Ok(IssueElevation::Refusee)) => ResultatElevation::Refusee,
        Ok(Err(ErreurElevation::NonPriseEnCharge)) => ResultatElevation::NonPriseEnCharge,
        Ok(Err(e)) => ResultatElevation::Echec {
            detail: e.to_string(),
        },
        Err(e) => ResultatElevation::Echec {
            detail: e.to_string(),
        },
    }
}
