//! « Je reconnais cet élément » (VIG-53) : commandes minces autour de
//! `historique::approbations`. L'élément est cherché dans la dernière
//! analyse en mémoire : on approuve exactement ce que l'utilisateur a vu.

use historique::approbations::ErreurApprobation;
use noyau::CleElement;
use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::suivi::ResultatAnalyse;

fn erreur(e: ErreurApprobation) -> ErreurCommande {
    let code = match e {
        ErreurApprobation::Inconnu => CodeErreur::ElementInconnu,
        ErreurApprobation::NonApprouvable => CodeErreur::NonApprouvable,
        ErreurApprobation::FormatPlusRecent => CodeErreur::FormatPlusRecent,
        ErreurApprobation::Historique(_) => CodeErreur::Interne,
    };
    ErreurCommande::new(code, e.to_string())
}

/// Applique `action` au fichier puis recalcule les approbations du dernier
/// résultat, qui est renvoyé à jour.
fn modifier(
    etat: &Etat,
    action: impl FnOnce(
        &historique::approbations::Approbations,
        &ResultatAnalyse,
    ) -> Result<Vec<historique::Avis>, ErreurApprobation>,
) -> Result<ResultatAnalyse, ErreurCommande> {
    let approbations = etat.approbations.as_ref().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })?;
    let mut dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
    let resultat = dernier.as_mut().ok_or_else(|| {
        ErreurCommande::new(CodeErreur::ElementInconnu, "aucune analyse en mémoire")
    })?;
    let avis = action(approbations, resultat).map_err(erreur)?;
    resultat.appliquer_approbations(Some(approbations));
    for a in avis {
        if !resultat.avis.contains(&a) {
            resultat.avis.push(a);
        }
    }
    Ok(resultat.clone())
}

/// Reconnaît un élément « À vérifier » de la dernière analyse.
#[tauri::command]
#[specta::specta]
pub fn approuver(
    cle: CleElement,
    etat: State<'_, Etat>,
) -> Result<ResultatAnalyse, ErreurCommande> {
    let r = modifier(&etat, |a, r| a.approuver(&r.rapport, &cle))?;
    tracing::info!("élément approuvé");
    Ok(r)
}

/// Retire une approbation : l'élément compte de nouveau dans « À vérifier ».
#[tauri::command]
#[specta::specta]
pub fn retirer_approbation(
    cle: CleElement,
    etat: State<'_, Etat>,
) -> Result<ResultatAnalyse, ErreurCommande> {
    let r = modifier(&etat, |a, _| a.retirer(&cle))?;
    tracing::info!("approbation retirée");
    Ok(r)
}
