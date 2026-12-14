//! « Signaler une erreur » (VIG-63) : aperçu puis ouverture du formulaire.
//! Les deux commandes reconstruisent le contenu depuis la dernière analyse :
//! ce qui est ouvert est exactement ce que l'utilisateur a relu.

use noyau::CleElement;
use tauri::{AppHandle, State};
use tauri_plugin_opener::OpenerExt;

use crate::contestation::{Contestation, Refus, construire, url_autorisee};
use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

fn preparer(
    app: &AppHandle,
    etat: &Etat,
    cle: &CleElement,
) -> Result<Contestation, ErreurCommande> {
    let dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
    let resultat = dernier.as_ref().ok_or_else(|| {
        ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse en mémoire")
    })?;
    let element = resultat
        .rapport
        .modules
        .iter()
        .flat_map(|m| m.elements.iter())
        .find(|e| &e.cle == cle)
        .ok_or_else(|| ErreurCommande::new(CodeErreur::ElementInconnu, "élément absent"))?;
    construire(
        element,
        resultat.reputation.revision,
        &app.package_info().version.to_string(),
    )
    .map_err(|r| {
        let detail = match r {
            Refus::VerdictNonConteste => "verdict sans signalement",
            Refus::SansIdentifiantPublic => "pas d'identifiant public",
        };
        ErreurCommande::new(CodeErreur::NonContestable, detail)
    })
}

/// Ce qui sera transmis, à montrer avant l'ouverture.
#[tauri::command]
#[specta::specta]
pub fn apercu_contestation(
    cle: CleElement,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Contestation, ErreurCommande> {
    preparer(&app, &etat, &cle)
}

/// Ouvre le formulaire pré-rempli dans le navigateur par défaut.
#[tauri::command]
#[specta::specta]
pub fn ouvrir_contestation(
    cle: CleElement,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<(), ErreurCommande> {
    let c = preparer(&app, &etat, &cle)?;
    if !url_autorisee(&c.url) {
        return Err(ErreurCommande::new(
            CodeErreur::Interne,
            "URL hors liste blanche",
        ));
    }
    tracing::info!("formulaire de contestation ouvert");
    app.opener()
        .open_url(c.url, None::<&str>)
        .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))
}
