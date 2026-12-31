//! Retrait guidé d'une extension (VIG-14) : ouvre le bon navigateur, sur le
//! bon profil. Diwall ne retire rien lui-même. L'adresse de la page des
//! extensions est donnée au navigateur, mais Chrome l'ignore et affiche un
//! nouvel onglet : l'interface ne dit donc jamais que la page est ouverte.
//!
//! Le front ne transmet que la **clé** de l'élément : navigateur, profil et
//! identifiant sont relus dans le dernier rapport et validés
//! (`extensions::retrait`). Le navigateur est lancé sans shell, avec des
//! arguments séparés. C'est le seul effet sur le système, et il n'a lieu que
//! sur action explicite de l'utilisateur.

use extensions::retrait::{self, ErreurRetrait, RetraitDemande};
use serde::Serialize;
use tauri::State;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RetraitLance {
    /// Identifiant du navigateur (`chrome`, `edge`, `brave`, `firefox`),
    /// pour choisir les instructions affichées.
    pub navigateur: String,
    /// « Navigateur · profil ».
    pub lieu: String,
}

#[tauri::command]
#[specta::specta]
pub fn ouvrir_page_extensions(
    cle: String,
    etat: State<'_, Etat>,
) -> Result<RetraitLance, ErreurCommande> {
    let (cible, libelle) = {
        let dernier = etat
            .dernier_resultat
            .lock()
            .map_err(|_| ErreurCommande::new(CodeErreur::Interne, "verrou empoisonné"))?;
        let resultat = dernier.as_ref().ok_or_else(|| {
            ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse en mémoire")
        })?;
        let cible = retrait::cible(&resultat.rapport, &cle).map_err(|e| match e {
            ErreurRetrait::ElementInconnu | ErreurRetrait::PasUneExtension => {
                ErreurCommande::new(CodeErreur::ElementInconnu, e.to_string())
            }
            _ => ErreurCommande::new(CodeErreur::Interne, e.to_string()),
        })?;
        let libelle = resultat
            .rapport
            .modules
            .iter()
            .flat_map(|m| m.elements.iter())
            .find(|e| e.cle.as_str() == cle)
            .map(|e| e.libelle.clone())
            .unwrap_or_default();
        (cible, libelle)
    };
    let lieu = retrait::lieu(&cible);
    let navigateur = cible.navigateur();

    // La demande est gardée même si le navigateur ne s'ouvre pas : retirée à
    // la main en suivant les instructions, l'extension sera vérifiée au scan
    // suivant de la même façon.
    if let Some(t) = etat.travail.as_ref() {
        let demande = RetraitDemande {
            cle: cle.clone(),
            libelle,
            lieu: lieu.clone(),
            demande_unix_ms: maintenant_ms(),
        };
        if let Err(e) = t.definir_retraits(retrait::ajouter(t.retraits(), demande)) {
            tracing::warn!(erreur = %e, "retrait demandé non enregistré");
        }
    }

    let env = systeme::environnement_systeme();
    let introuvable = || {
        ErreurCommande::new(
            CodeErreur::NavigateurIntrouvable,
            format!("exe de {} introuvable", navigateur.id),
        )
    };
    let exe = retrait::chemin_exe(navigateur, &env)
        .filter(|p| p.is_file())
        .ok_or_else(introuvable)?;
    std::process::Command::new(&exe)
        .args(cible.arguments())
        .spawn()
        .map_err(|e| {
            tracing::warn!(navigateur = navigateur.id, erreur = %e, "lancement impossible");
            introuvable()
        })?;
    tracing::info!(navigateur = navigateur.id, "navigateur lancé");
    Ok(RetraitLance {
        navigateur: navigateur.id.to_owned(),
        lieu,
    })
}

fn maintenant_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}
