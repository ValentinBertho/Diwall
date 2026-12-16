//! Comparaison avec n'importe quelle analyse conservée, épingles (cahier
//! 1.4). Lecture seule sur le système ; écritures limitées au dossier de
//! l'historique (`epingles.json`). Les dates venant du front sont validées
//! puis cherchées parmi les fichiers existants : jamais un chemin.

use historique::epingles::ErreurEpingle;
use historique::{AnalyseConservee, Historique};
use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::suivi::{ResultatAnalyse, Suivi};

fn interne(detail: impl Into<String>) -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, detail)
}

fn historique(etat: &Etat) -> Result<&Historique, ErreurCommande> {
    etat.historique.as_ref().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })
}

/// Date reçue du front : entière, positive, finie.
pub fn date_valide(date_unix_ms: f64) -> Result<u64, ErreurCommande> {
    if date_unix_ms.is_finite() && date_unix_ms >= 0.0 && date_unix_ms.fract() == 0.0 {
        Ok(date_unix_ms as u64)
    } else {
        Err(ErreurCommande::new(
            CodeErreur::AnalyseIntrouvable,
            "date invalide",
        ))
    }
}

fn erreur_epingle(e: ErreurEpingle) -> ErreurCommande {
    let code = match e {
        ErreurEpingle::AnalyseInconnue => CodeErreur::AnalyseIntrouvable,
        ErreurEpingle::LibelleInvalide => CodeErreur::LibelleInvalide,
        ErreurEpingle::TropDEpingles => CodeErreur::TropDEpingles,
        ErreurEpingle::FichierIndisponible => CodeErreur::EpinglesIndisponibles,
        ErreurEpingle::Historique(_) => CodeErreur::Interne,
    };
    ErreurCommande::new(code, e.to_string())
}

/// Analyses conservées, de la plus récente à la plus ancienne, avec leur
/// épingle éventuelle.
#[tauri::command]
#[specta::specta]
pub fn analyses_conservees(etat: State<'_, Etat>) -> Result<Vec<AnalyseConservee>, ErreurCommande> {
    historique(&etat)?
        .analyses()
        .map(|(l, _)| l)
        .map_err(|e| interne(e.to_string()))
}

/// Compare la dernière analyse à celle commencée à `date_unix_ms` ; le
/// résultat (onglet Changements, rapport exporté) en tient compte jusqu'à
/// la prochaine analyse.
#[tauri::command]
#[specta::specta]
pub fn comparer_avec(
    date_unix_ms: f64,
    etat: State<'_, Etat>,
) -> Result<ResultatAnalyse, ErreurCommande> {
    let date = date_valide(date_unix_ms)?;
    let (reference, avis) = historique(&etat)?
        .lire_analyse(date)
        .map_err(|e| interne(e.to_string()))?;
    let reference = reference.ok_or_else(|| {
        ErreurCommande::new(CodeErreur::AnalyseIntrouvable, "analyse introuvable")
    })?;
    let mut dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| interne("verrou empoisonné"))?;
    let resultat = dernier
        .as_mut()
        .ok_or_else(|| ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse"))?;
    if reference.debut_unix_ms >= resultat.rapport.debut_unix_ms {
        return Err(ErreurCommande::new(
            CodeErreur::AnalyseIntrouvable,
            "la référence doit précéder l'analyse affichée",
        ));
    }
    resultat.suivi = Suivi::Ecart {
        ecart: historique::ecart::comparer(&reference, &resultat.rapport),
    };
    for a in avis {
        if !resultat.avis.contains(&a) {
            resultat.avis.push(a);
        }
    }
    tracing::info!("comparaison avec une analyse choisie");
    Ok(resultat.clone())
}

/// Épingle (ou renomme) une analyse conservée.
#[tauri::command]
#[specta::specta]
pub fn epingler_analyse(
    date_unix_ms: f64,
    libelle: String,
    etat: State<'_, Etat>,
) -> Result<Vec<AnalyseConservee>, ErreurCommande> {
    let h = historique(&etat)?;
    h.epingler(date_valide(date_unix_ms)?, &libelle)
        .map_err(erreur_epingle)?;
    h.analyses()
        .map(|(l, _)| l)
        .map_err(|e| interne(e.to_string()))
}

/// Retire l'épingle d'une analyse.
#[tauri::command]
#[specta::specta]
pub fn desepingler_analyse(
    date_unix_ms: f64,
    etat: State<'_, Etat>,
) -> Result<Vec<AnalyseConservee>, ErreurCommande> {
    let h = historique(&etat)?;
    h.desepingler(date_valide(date_unix_ms)?)
        .map_err(erreur_epingle)?;
    h.analyses()
        .map(|(l, _)| l)
        .map_err(|e| interne(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_valides() {
        assert_eq!(
            date_valide(1_765_360_800_000.0).ok(),
            Some(1_765_360_800_000)
        );
        for d in [-1.0, 1.5, f64::NAN, f64::INFINITY] {
            assert!(date_valide(d).is_err(), "{d}");
        }
    }
}
