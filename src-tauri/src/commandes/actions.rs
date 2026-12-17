//! Actions qui modifient le système (VIG-23, VIG-15), en deux temps :
//!
//! 1. `preparer_*` calcule le plan à partir du dernier rapport et de l'état
//!    actuel du registre, le garde côté Rust et renvoie la **revue** ;
//! 2. `appliquer_revue(jeton)` écrit ce plan-là, et seulement lui, après
//!    l'avoir sauvegardé et avoir revérifié l'état (contrôle d'écart).
//!
//! Le front ne transmet qu'une clé d'élément, un identifiant d'action ou un
//! jeton : jamais de chemin de registre ni de valeur.

use std::sync::atomic::Ordering;

use ecriture::journal::Action;
use ecriture::plan::Plan;
use tauri::State;

use crate::actions::{self, PlanEnAttente, Revue};
use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

fn verrou() -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné")
}

fn maintenant_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Sans dossier de données, pas de sauvegarde, donc pas d'écriture.
fn exiger_journal(etat: &Etat) -> Result<&ecriture::journal::Journal, ErreurCommande> {
    etat.journal.as_ref().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })
}

fn garder(etat: &Etat, plan: Plan, annule: Option<String>) -> Result<Revue, ErreurCommande> {
    let attente = PlanEnAttente {
        jeton: etat.prochain_jeton.fetch_add(1, Ordering::Relaxed),
        plan,
        annule,
    };
    let revue = attente.revue();
    *etat.plan_en_attente.lock().map_err(|_| verrou())? = Some(attente);
    Ok(revue)
}

fn avec_rapport<T>(
    etat: &Etat,
    f: impl FnOnce(&noyau::Rapport) -> Result<T, ErreurCommande>,
) -> Result<T, ErreurCommande> {
    let dernier = etat.dernier_resultat.lock().map_err(|_| verrou())?;
    let resultat = dernier.as_ref().ok_or_else(|| {
        ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse en mémoire")
    })?;
    f(&resultat.rapport)
}

/// VIG-23 : revue de la désactivation d'une entrée de démarrage.
#[tauri::command]
#[specta::specta]
pub fn preparer_desactivation(cle: String, etat: State<'_, Etat>) -> Result<Revue, ErreurCommande> {
    exiger_journal(&etat)?;
    let plan = avec_rapport(&etat, |r| {
        actions::plan_desactivation(r, &cle, etat.registre_ecriture.as_ref(), maintenant_ms())
    })?;
    garder(&etat, plan, None)
}

/// VIG-15 : revue du blocage d'une extension par stratégie.
#[tauri::command]
#[specta::specta]
pub fn preparer_blocage(cle: String, etat: State<'_, Etat>) -> Result<Revue, ErreurCommande> {
    exiger_journal(&etat)?;
    let plan = avec_rapport(&etat, |r| {
        actions::plan_blocage(r, &cle, etat.registre_ecriture.as_ref())
    })?;
    garder(&etat, plan, None)
}

/// Revue de l'annulation d'une action enregistrée.
#[tauri::command]
#[specta::specta]
pub fn preparer_annulation(id: String, etat: State<'_, Etat>) -> Result<Revue, ErreurCommande> {
    let plan = actions::plan_annulation(exiger_journal(&etat)?, &id)?;
    garder(&etat, plan, Some(id))
}

/// Oublie la revue en cours (l'utilisateur a fermé le dialogue).
#[tauri::command]
#[specta::specta]
pub fn abandonner_revue(etat: State<'_, Etat>) -> Result<(), ErreurCommande> {
    *etat.plan_en_attente.lock().map_err(|_| verrou())? = None;
    Ok(())
}

/// Écrit le plan de la revue `jeton`, confirmée par l'utilisateur.
#[tauri::command]
#[specta::specta]
pub async fn appliquer_revue(jeton: u32, etat: State<'_, Etat>) -> Result<Action, ErreurCommande> {
    // Le plan est retiré de l'attente : une revue ne s'applique qu'une fois.
    let attente = {
        let mut a = etat.plan_en_attente.lock().map_err(|_| verrou())?;
        match a.take() {
            Some(p) if p.jeton == jeton => p,
            autre => {
                *a = autre;
                return Err(ErreurCommande::new(
                    CodeErreur::Ecart,
                    "cette revue n'est plus la revue en cours",
                ));
            }
        }
    };
    let journal = exiger_journal(&etat)?.clone();
    let registre = etat.registre_ecriture.clone();
    // L'élévation attend la fin du processus élevé : hors du fil async.
    tauri::async_runtime::spawn_blocking(move || {
        let elevateur = |jetons: &[String; 4]| {
            systeme::elevation::executer_eleve(
                &systeme::elevation::ActionPrivilegiee::EcrireRegistre {
                    jetons: jetons.clone(),
                },
            )
        };
        actions::appliquer(
            &attente,
            &journal,
            registre.as_ref(),
            &elevateur,
            maintenant_ms(),
        )
    })
    .await
    .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))?
}

/// Ce qui a été écrit pour une action enregistrée (lecture seule).
#[tauri::command]
#[specta::specta]
pub fn ecritures_action(
    id: String,
    etat: State<'_, Etat>,
) -> Result<Vec<ecriture::LigneRevue>, ErreurCommande> {
    actions::ecritures_action(exiger_journal(&etat)?, &id)
}

/// Actions enregistrées, de la plus récente à la plus ancienne.
#[tauri::command]
#[specta::specta]
pub fn actions(etat: State<'_, Etat>) -> Vec<Action> {
    etat.journal
        .as_ref()
        .map(ecriture::journal::Journal::lister)
        .unwrap_or_default()
}
