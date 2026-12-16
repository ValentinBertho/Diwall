//! Commandes du lot 3 : nom du poste et mode portable (3.1), ouverture
//! d'un rapport externe (3.2), vue parc (3.3), référentiel commun (3.4).
//!
//! Les chemins choisis passent par les boîtes de dialogue de Windows
//! (`tauri-plugin-dialog`) ; le front ne fournit jamais de chemin, seulement
//! le nom d'un fichier du dossier de rapports, confiné par la crate `parc`.

use std::path::{Path, PathBuf};

use parc::ListeParc;
use rapport_export::RapportExport;
use rapport_export::html::RefusLecture;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::parc::{ParcVue, ReferentielVue};
use crate::travail::{ReglagesParc, Travail, normaliser_libelle};

fn interne(detail: impl Into<String>) -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, detail)
}

fn travail(etat: &Etat) -> Result<Travail, ErreurCommande> {
    etat.travail.clone().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })
}

/// Identité du poste présentée au front (3.1, 3.6).
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PosteVue {
    pub id: String,
    /// Nom donné par l'aidant.
    pub libelle: Option<String>,
    /// Nom du PC (`COMPUTERNAME`), affiché localement seulement.
    pub nom_pc: Option<String>,
    /// Mode portable (clé USB).
    pub portable: bool,
    /// Dossier `data\` de la clé, en mode portable.
    pub dossier_portable: Option<String>,
}

pub fn poste_vue(etat: &Etat) -> PosteVue {
    PosteVue {
        id: etat.poste.id.clone(),
        libelle: etat.travail.as_ref().and_then(|t| t.libelle_poste()),
        nom_pc: std::env::var("COMPUTERNAME").ok(),
        portable: etat.poste.portable.is_some(),
        dossier_portable: etat
            .poste
            .portable
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned()),
    }
}

pub fn parc_vue(etat: &Etat) -> ParcVue {
    let reglages = etat.travail.as_ref().map(|t| t.parc()).unwrap_or_default();
    let depot = etat.dernier_depot.lock().ok().and_then(|d| d.clone());
    crate::parc::vue(&reglages, depot)
}

/// Nomme ce poste (vide : retire le nom).
#[tauri::command]
#[specta::specta]
pub fn definir_libelle_poste(
    libelle: Option<String>,
    etat: State<'_, Etat>,
) -> Result<PosteVue, ErreurCommande> {
    let libelle = normaliser_libelle(libelle.as_deref())
        .map_err(|e| ErreurCommande::new(CodeErreur::LibelleInvalide, e))?;
    travail(&etat)?
        .definir_libelle_poste(libelle)
        .map_err(interne)?;
    Ok(poste_vue(&etat))
}

/// D'où vient le rapport à ouvrir.
#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SourceRapport {
    /// Boîte de dialogue « Ouvrir ».
    Choisir,
    /// Dernier fichier déposé sur la fenêtre.
    Depose,
    /// Fichier du dossier de rapports (nom seul).
    Parc { fichier: String },
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RapportOuvert {
    pub rapport: RapportExport,
    /// Nom du fichier (sans le dossier), pour le bandeau.
    pub fichier: String,
}

fn refus(e: RefusLecture) -> ErreurCommande {
    match e {
        RefusLecture::VersionPlusRecente(v) => {
            ErreurCommande::new(CodeErreur::RapportPlusRecent, format!("schemaVersion {v}"))
        }
        RefusLecture::TropGrand => {
            ErreurCommande::new(CodeErreur::RapportIllisible, "rapport trop volumineux")
        }
        RefusLecture::PasUnRapport => {
            ErreurCommande::new(CodeErreur::RapportIllisible, "pas un rapport Diwall")
        }
        // Le détail serde peut citer un extrait du fichier : on ne le
        // renvoie pas.
        RefusLecture::Invalide(_) => {
            ErreurCommande::new(CodeErreur::RapportIllisible, "rapport invalide")
        }
    }
}

fn nom_seul(chemin: &Path) -> String {
    chemin
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn dossier_parc(etat: &Etat) -> Result<PathBuf, ErreurCommande> {
    etat.travail
        .as_ref()
        .and_then(|t| t.parc().dossier)
        .map(PathBuf::from)
        .ok_or_else(|| {
            ErreurCommande::new(CodeErreur::DossierParcIndisponible, "aucun dossier choisi")
        })
}

/// Ouvre un rapport exporté (3.2) pour l'afficher en lecture seule.
/// `Ok(None)` : ouverture annulée (ou rien de déposé).
#[tauri::command]
#[specta::specta]
pub async fn ouvrir_rapport(
    source: SourceRapport,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<RapportOuvert>, ErreurCommande> {
    enum Cible {
        Chemin(PathBuf),
        Parc(PathBuf, String),
    }
    let cible = match source {
        SourceRapport::Choisir => {
            let choix = tauri::async_runtime::spawn_blocking(move || {
                app.dialog()
                    .file()
                    .add_filter("Rapport Diwall", &["html", "htm", "json"])
                    .blocking_pick_file()
            })
            .await
            .map_err(|e| interne(e.to_string()))?;
            let Some(choix) = choix else {
                return Ok(None);
            };
            Cible::Chemin(choix.into_path().map_err(|e| interne(e.to_string()))?)
        }
        SourceRapport::Depose => {
            let depose = etat
                .fichier_depose
                .lock()
                .map_err(|_| interne("verrou empoisonné"))?
                .take();
            let Some(chemin) = depose else {
                return Ok(None);
            };
            Cible::Chemin(chemin)
        }
        SourceRapport::Parc { fichier } => Cible::Parc(dossier_parc(&etat)?, fichier),
    };
    let ouvert = tauri::async_runtime::spawn_blocking(move || match cible {
        Cible::Chemin(c) => parc::lire_chemin(&c).map(|r| (r, nom_seul(&c))),
        Cible::Parc(d, f) => parc::lire_rapport(&d, &f).map(|r| (r, f)),
    })
    .await
    .map_err(|e| interne(e.to_string()))?;
    let (rapport, fichier) = ouvert.map_err(refus)?;
    tracing::info!("rapport externe ouvert");
    Ok(Some(RapportOuvert { rapport, fichier }))
}

/// Choisit le dossier de rapports du parc (3.3). `Ok(None)` : annulé.
#[tauri::command]
#[specta::specta]
pub async fn choisir_dossier_parc(
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<ParcVue>, ErreurCommande> {
    let t = travail(&etat)?;
    let choix =
        tauri::async_runtime::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
            .await
            .map_err(|e| interne(e.to_string()))?;
    let Some(choix) = choix else {
        return Ok(None);
    };
    let dossier = choix.into_path().map_err(|e| interne(e.to_string()))?;
    let mut r = t.parc();
    if r.dossier.as_deref() != Some(&*dossier.to_string_lossy()) {
        // Nouveau dossier : le référentiel confirmé était celui de l'ancien.
        r.referentiel_confirme = None;
    }
    r.dossier = Some(dossier.to_string_lossy().into_owned());
    t.definir_parc(&r).map_err(interne)?;
    recalculer_referentiel(&etat);
    tracing::info!("dossier du parc choisi");
    Ok(Some(parc_vue(&etat)))
}

/// Oublie le dossier de rapports : plus de dépôt ni de référentiel. Les
/// fichiers déjà déposés restent dans le dossier.
#[tauri::command]
#[specta::specta]
pub fn oublier_dossier_parc(etat: State<'_, Etat>) -> Result<ParcVue, ErreurCommande> {
    let t = travail(&etat)?;
    t.definir_parc(&ReglagesParc {
        masquer: t.parc().masquer,
        ..ReglagesParc::default()
    })
    .map_err(interne)?;
    recalculer_referentiel(&etat);
    Ok(parc_vue(&etat))
}

/// Option « Déposer le rapport dans ce dossier après chaque analyse ».
#[tauri::command]
#[specta::specta]
pub fn definir_depot(
    deposer: bool,
    masquer: bool,
    etat: State<'_, Etat>,
) -> Result<ParcVue, ErreurCommande> {
    let t = travail(&etat)?;
    let mut r = t.parc();
    if deposer && r.dossier.is_none() {
        return Err(ErreurCommande::new(
            CodeErreur::DossierParcIndisponible,
            "aucun dossier choisi",
        ));
    }
    r.deposer = deposer;
    r.masquer = masquer;
    t.definir_parc(&r).map_err(interne)?;
    tracing::info!(deposer, masquer, "dépôt parc réglé");
    Ok(parc_vue(&etat))
}

/// Liste les postes du dossier de rapports.
#[tauri::command]
#[specta::specta]
pub async fn lister_parc(etat: State<'_, Etat>) -> Result<ListeParc, ErreurCommande> {
    let dossier = dossier_parc(&etat)?;
    tauri::async_runtime::spawn_blocking(move || parc::lister(&dossier))
        .await
        .map_err(|e| interne(e.to_string()))?
        .map_err(|e| ErreurCommande::new(CodeErreur::DossierParcIndisponible, e.to_string()))
}

/// Recalcule les éléments acceptés par le référentiel sur la dernière
/// analyse en mémoire (après une confirmation ou un changement de dossier).
fn recalculer_referentiel(etat: &Etat) {
    let actif = crate::parc::referentiel_actif(etat.travail.as_ref());
    if let Ok(mut dernier) = etat.dernier_resultat.lock()
        && let Some(r) = dernier.as_mut()
    {
        r.appliquer_referentiel(actif.as_ref());
    }
}

/// État du référentiel commun du dossier (lit le fichier).
#[tauri::command]
#[specta::specta]
pub async fn etat_referentiel(etat: State<'_, Etat>) -> Result<ReferentielVue, ErreurCommande> {
    let r = travail(&etat)?.parc();
    tauri::async_runtime::spawn_blocking(move || crate::parc::etat_referentiel(&r))
        .await
        .map_err(|e| interne(e.to_string()))
}

/// Confirme sur ce poste le référentiel **tel qu'il a été montré** :
/// `empreinte` est celle de la revue ; si le fichier a changé depuis, rien
/// n'est confirmé (`Ecart`).
#[tauri::command]
#[specta::specta]
pub async fn confirmer_referentiel(
    empreinte: String,
    etat: State<'_, Etat>,
) -> Result<ReferentielVue, ErreurCommande> {
    let t = travail(&etat)?;
    let r = t.parc();
    let lu = tauri::async_runtime::spawn_blocking(move || crate::parc::etat_referentiel(&r))
        .await
        .map_err(|e| interne(e.to_string()))?;
    let lu = match lu {
        ReferentielVue::AConfirmer { lu, .. } | ReferentielVue::Confirme { lu } => lu,
        _ => {
            return Err(ErreurCommande::new(
                CodeErreur::ReferentielIllisible,
                "référentiel absent ou illisible",
            ));
        }
    };
    if lu.empreinte != empreinte {
        return Err(ErreurCommande::new(
            CodeErreur::Ecart,
            "le référentiel a changé depuis la revue",
        ));
    }
    let mut r = t.parc();
    r.referentiel_confirme = Some(empreinte);
    t.definir_parc(&r).map_err(interne)?;
    recalculer_referentiel(&etat);
    tracing::info!("référentiel commun confirmé");
    Ok(ReferentielVue::Confirme { lu })
}

/// Cesse d'appliquer le référentiel sur ce poste.
#[tauri::command]
#[specta::specta]
pub async fn ignorer_referentiel(etat: State<'_, Etat>) -> Result<ReferentielVue, ErreurCommande> {
    let t = travail(&etat)?;
    let mut r = t.parc();
    r.referentiel_confirme = None;
    t.definir_parc(&r).map_err(interne)?;
    recalculer_referentiel(&etat);
    tracing::info!("référentiel commun ignoré");
    tauri::async_runtime::spawn_blocking(move || crate::parc::etat_referentiel(&r))
        .await
        .map_err(|e| interne(e.to_string()))
}

/// Écrit dans le dossier un référentiel construit à partir des éléments
/// reconnus de ce poste (remplace l'existant), puis le confirme ici : son
/// auteur l'a vu. Les notes ne sont pas reprises.
#[tauri::command]
#[specta::specta]
pub async fn publier_referentiel(
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<ReferentielVue, ErreurCommande> {
    let t = travail(&etat)?;
    let dossier = dossier_parc(&etat)?;
    let approbations = match &etat.approbations {
        Some(a) => a
            .lister()
            .map(|(l, _)| l)
            .map_err(|e| interne(e.to_string()))?,
        None => Vec::new(),
    };
    let rapport = etat
        .dernier_resultat
        .lock()
        .ok()
        .and_then(|r| r.as_ref().map(|r| r.rapport.clone()));
    let referentiel = parc::referentiel::construire(
        &approbations,
        rapport.as_ref(),
        crate::commandes::rapport::maintenant_ms(),
        &app.package_info().version.to_string(),
    );
    let empreinte = tauri::async_runtime::spawn_blocking(move || {
        parc::ecrire_referentiel(&dossier, &referentiel)
    })
    .await
    .map_err(|e| interne(e.to_string()))?
    .map_err(|e| ErreurCommande::new(CodeErreur::DossierParcIndisponible, e.to_string()))?;
    let mut r = t.parc();
    r.referentiel_confirme = Some(empreinte);
    t.definir_parc(&r).map_err(interne)?;
    recalculer_referentiel(&etat);
    tracing::info!("référentiel commun publié");
    tauri::async_runtime::spawn_blocking(move || crate::parc::etat_referentiel(&r))
        .await
        .map_err(|e| interne(e.to_string()))
}

/// Enregistre la synthèse du parc (page HTML rendue par le front, sans
/// script) là où l'utilisateur le choisit ; il l'imprime en PDF. `Ok(None)` :
/// annulé.
#[tauri::command]
#[specta::specta]
pub async fn enregistrer_synthese(
    page: String,
    nom_propose: String,
    app: AppHandle,
) -> Result<Option<String>, ErreurCommande> {
    controler_page(&page)?;
    let nom_propose = nom_fichier_sur(&nom_propose);
    let choix = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_file_name(nom_propose)
            .add_filter("HTML", &["html"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| interne(e.to_string()))?;
    let Some(choix) = choix else {
        return Ok(None);
    };
    let chemin = crate::commandes::rapport::avec_extension(
        choix.into_path().map_err(|e| interne(e.to_string()))?,
        "html",
    );
    let nom = nom_seul(&chemin);
    tauri::async_runtime::spawn_blocking(move || {
        crate::commandes::rapport::ecrire(&chemin, page.as_bytes())
    })
    .await
    .map_err(|e| interne(e.to_string()))?
    .map_err(|e| ErreurCommande::new(CodeErreur::EnregistrementEchoue, e))?;
    tracing::info!("synthèse du parc enregistrée");
    Ok(Some(nom))
}

/// Même contrôle que la page du rapport : HTML statique, CSP, pas de
/// script.
pub fn controler_page(page: &str) -> Result<(), ErreurCommande> {
    let minuscules = page.to_ascii_lowercase();
    let ok = minuscules.trim_start().starts_with("<!doctype html>")
        && !minuscules.contains("<script")
        && minuscules.contains("content-security-policy")
        && page.len() <= 4 * 1024 * 1024;
    if ok {
        Ok(())
    } else {
        Err(ErreurCommande::new(
            CodeErreur::RapportRefuse,
            "page refusée",
        ))
    }
}

/// Nom de fichier proposé : caractères sûrs seulement.
fn nom_fichier_sur(nom: &str) -> String {
    let sur: String = nom
        .chars()
        .filter(|c| c.is_alphanumeric() || "-_.".contains(*c))
        .take(80)
        .collect();
    if sur.is_empty() {
        "diwall-synthese.html".into()
    } else {
        sur
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_de_synthese_controlee() {
        let bonne = "<!doctype html><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'\"><p>ok";
        assert!(controler_page(bonne).is_ok());
        assert!(controler_page(&format!("{bonne}<script>x</script>")).is_err());
        assert!(controler_page("<html><p>sans doctype").is_err());
        assert!(controler_page("<!doctype html><p>sans CSP").is_err());
    }

    #[test]
    fn nom_propose_nettoye() {
        assert_eq!(
            nom_fichier_sur("diwall-parc-2026-12.html"),
            "diwall-parc-2026-12.html"
        );
        assert_eq!(nom_fichier_sur("../../a b.html"), "....ab.html");
        assert_eq!(nom_fichier_sur("///"), "diwall-synthese.html");
    }
}
