//! « Tout effacer » (VIG-54) : supprime la tâche de rappel mensuel (VIG-70),
//! l'historique, les approbations, les préférences et les retraits demandés,
//! uniquement dans notre dossier de données. Les préférences purement
//! visuelles (localStorage) sont effacées par le front.
//!
//! Décision (VIG-23, VIG-15) : les sauvegardes des actions faites sur le
//! système (`sauvegardes\`) sont **conservées** : les effacer rendrait ces
//! modifications impossibles à annuler depuis Diwall. Le dialogue le dit.

use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

#[tauri::command]
#[specta::specta]
pub fn tout_effacer(etat: State<'_, Etat>) -> Result<(), ErreurCommande> {
    let interne =
        |e: &dyn std::fmt::Display| ErreurCommande::new(CodeErreur::Interne, e.to_string());
    // Verrou d'analyse tenu jusqu'au bout : aucune analyse ne peut démarrer
    // (et réécrire l'historique) pendant l'effacement.
    let en_cours = etat
        .analyse_en_cours
        .lock()
        .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
    if en_cours.is_some() {
        return Err(ErreurCommande::new(
            CodeErreur::AnalyseEnCours,
            "une analyse est en cours",
        ));
    }
    // La tâche d'abord : si le Planificateur refuse, rien n'est effacé et
    // l'utilisateur peut réessayer sans état à moitié nettoyé.
    crate::rappel::effacer(etat.planificateur.as_ref(), etat.travail.as_ref())?;
    if let Ok(mut avis) = etat.avis_rappel.lock() {
        *avis = None;
    }
    if let Some(h) = &etat.historique {
        h.effacer().map_err(|e| interne(&e))?;
    }
    if let Some(a) = &etat.approbations {
        a.effacer().map_err(|e| interne(&e))?;
    }
    if let Ok(mut dernier) = etat.dernier_resultat.lock() {
        *dernier = None;
    }
    if let Some(d) = &etat.poste.dossier_local {
        crate::commandes::rapport::effacer_identifiant_poste(d).map_err(|e| interne(&e))?;
    }
    if let Some(t) = &etat.travail {
        t.effacer().map_err(|e| interne(&e))?;
    }
    if let Ok(mut prepare) = etat.rapport_prepare.lock() {
        *prepare = None;
    }
    if let Ok(mut prepare) = etat.import_prepare.lock() {
        *prepare = None;
    }
    drop(en_cours);
    tracing::info!("données effacées à la demande de l'utilisateur");
    Ok(())
}
