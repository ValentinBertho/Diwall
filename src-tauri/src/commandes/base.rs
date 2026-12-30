//! Mise à jour de la base de réputation (VIG-61), seulement à la demande de
//! l'utilisateur : bouton dans les détails de l'analyse, ou case « Vérifier
//! à chaque lancement » (désactivée par défaut).
//!
//! La commande est mince : elle refuse une seconde mise à jour simultanée,
//! délègue tout à la crate `telechargement` dans un fil bloquant, et traduit
//! l'erreur en code stable. Aucune permission `http` côté front.

use noyau::Annulation;
use serde::Serialize;
use tauri::State;
use telechargement::{Erreur, Issue, Reglages, TransportTls, URL_BASE};

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

/// Ce que l'interface affiche après une mise à jour réussie.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase", tag = "type")]
pub enum ResultatMiseAJour {
    /// Rien de plus récent : la base en service est conservée.
    DejaAJour { revision: u32 },
    /// Base plus récente enregistrée : elle sert dès l'analyse suivante.
    MiseAJour {
        ancienne: u32,
        nouvelle: u32,
        // specta ignore `rename_all_fields` : renommage explicite.
        #[serde(rename = "publieLe")]
        publie_le: String,
    },
}

/// Les révisions tiennent largement sur 32 bits ; `u32` évite un `bigint`
/// côté TypeScript.
fn r32(n: u64) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

impl From<Issue> for ResultatMiseAJour {
    fn from(i: Issue) -> Self {
        match i {
            Issue::DejaAJour { revision } => Self::DejaAJour {
                revision: r32(revision),
            },
            Issue::MiseAJour {
                ancienne,
                nouvelle,
                publie_le,
            } => Self::MiseAJour {
                ancienne: r32(ancienne),
                nouvelle: r32(nouvelle),
                publie_le,
            },
        }
    }
}

fn erreur(e: &Erreur) -> ErreurCommande {
    let code = match e {
        Erreur::Annulee => CodeErreur::Annulee,
        Erreur::Delai => CodeErreur::Delai,
        Erreur::Url(_) | Erreur::Reseau(_) => CodeErreur::Reseau,
        Erreur::Tls(_) => CodeErreur::Certificat,
        Erreur::Http(_) | Erreur::Reponse(_) | Erreur::TropGrand | Erreur::Base(_) => {
            CodeErreur::BaseRefusee
        }
        Erreur::Ecriture(_) => CodeErreur::Interne,
    };
    ErreurCommande::new(code, e.to_string())
}

#[tauri::command]
#[specta::specta]
pub async fn mettre_a_jour_base(
    etat: State<'_, Etat>,
) -> Result<ResultatMiseAJour, ErreurCommande> {
    let dossier = etat.dossier_donnees.clone().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })?;
    let annulation = Annulation::new();
    {
        let mut en_cours = etat
            .mise_a_jour_base
            .lock()
            .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
        if en_cours.is_some() {
            return Err(ErreurCommande::new(
                CodeErreur::MiseAJourEnCours,
                "une mise à jour est déjà en cours",
            ));
        }
        *en_cours = Some(annulation.clone());
    }

    let resultat = tauri::async_runtime::spawn_blocking(move || {
        telechargement::mettre_a_jour(
            &TransportTls,
            URL_BASE,
            &Reglages::default(),
            &annulation,
            &dossier,
        )
    })
    .await;

    // Toujours libérer le verrou, même en cas d'échec.
    if let Ok(mut en_cours) = etat.mise_a_jour_base.lock() {
        *en_cours = None;
    }
    match resultat {
        Ok(Ok(issue)) => Ok(issue.into()),
        Ok(Err(e)) => {
            tracing::warn!(erreur = %e, "mise à jour de la base échouée");
            Err(erreur(&e))
        }
        Err(e) => Err(ErreurCommande::new(CodeErreur::Interne, e.to_string())),
    }
}

#[tauri::command]
#[specta::specta]
pub fn annuler_mise_a_jour_base(etat: State<'_, Etat>) {
    if let Ok(en_cours) = etat.mise_a_jour_base.lock()
        && let Some(a) = en_cours.as_ref()
    {
        tracing::info!("annulation de la mise à jour de la base demandée");
        a.annuler();
    }
}

/// Version à annoncer : celle de la liste, si elle est plus récente que
/// `actuelle`.
fn a_annoncer(derniere: Option<reputation::Version>, actuelle: &str) -> Option<String> {
    let derniere = derniere?;
    (derniere > reputation::Version::lire(actuelle)?).then(|| derniere.to_string())
}

/// Version de Diwall plus récente que celle-ci, d'après la liste signée en
/// service. Aucune requête : le numéro arrive avec la liste, quand
/// l'utilisateur la met à jour.
#[tauri::command]
#[specta::specta]
pub async fn nouvelle_version(
    app: tauri::AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<String>, ErreurCommande> {
    let dossier = etat.dossier_donnees.clone();
    let actuelle = app.package_info().version.to_string();
    tauri::async_runtime::spawn_blocking(move || {
        let chargee = crate::reputation::charger(dossier.as_deref(), &|_| String::new());
        a_annoncer(chargee.base.derniere_version(), &actuelle)
    })
    .await
    .map_err(|e| ErreurCommande::new(CodeErreur::Interne, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_d_erreur() {
        assert_eq!(erreur(&Erreur::Delai).code, CodeErreur::Delai);
        assert_eq!(erreur(&Erreur::Reseau("x".into())).code, CodeErreur::Reseau);
        assert_eq!(
            erreur(&Erreur::Tls("x".into())).code,
            CodeErreur::Certificat
        );
        assert_eq!(erreur(&Erreur::Http(404)).code, CodeErreur::BaseRefusee);
        assert_eq!(
            erreur(&Erreur::Base(reputation::ErreurBase::SignatureInvalide)).code,
            CodeErreur::BaseRefusee
        );
        assert_eq!(erreur(&Erreur::Annulee).code, CodeErreur::Annulee);
    }

    #[test]
    fn version_annoncee_si_plus_recente() {
        let v = reputation::Version::lire;
        assert_eq!(a_annoncer(v("0.10.0"), "0.9.0").as_deref(), Some("0.10.0"));
        assert_eq!(a_annoncer(v("0.2.0"), "0.2.0"), None);
        // Exe plus récent que la liste qu'il embarque : cas normal.
        assert_eq!(a_annoncer(v("0.1.9"), "0.2.0"), None);
        assert_eq!(a_annoncer(None, "0.2.0"), None);
    }

    #[test]
    fn revisions_bornees() {
        assert_eq!(r32(7), 7);
        assert_eq!(r32(u64::MAX), u32::MAX);
    }
}
