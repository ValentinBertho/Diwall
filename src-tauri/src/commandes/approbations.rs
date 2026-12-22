//! « Je reconnais cet élément » (VIG-53) et liste des éléments reconnus
//! avec notes, export et import (cahier 1.3) : commandes minces autour de
//! `historique::approbations`. L'élément est cherché dans la dernière
//! analyse en mémoire : on approuve exactement ce que l'utilisateur a vu.
//! L'import passe par une revue (`preparer_import_reconnus`) avant d'être
//! appliqué ; les fichiers sont choisis dans la boîte de dialogue de
//! Windows, appelée depuis Rust.

use std::sync::atomic::Ordering;

use historique::approbations::{
    Approbation, Approbations, ErreurApprobation, echange, empreinte, rappel_le,
};
use noyau::{CleElement, Genre};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::suivi::ResultatAnalyse;

fn erreur(e: ErreurApprobation) -> ErreurCommande {
    let code = match e {
        ErreurApprobation::Inconnu => CodeErreur::ElementInconnu,
        ErreurApprobation::NonApprouvable => CodeErreur::NonApprouvable,
        ErreurApprobation::FormatPlusRecent => CodeErreur::FormatPlusRecent,
        ErreurApprobation::NoteTropLongue => CodeErreur::NoteTropLongue,
        ErreurApprobation::NonApprouve => CodeErreur::NonApprouve,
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

fn interne(detail: impl Into<String>) -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, detail)
}

fn fichier(etat: &Etat) -> Result<&Approbations, ErreurCommande> {
    etat.approbations.as_ref().ok_or_else(|| {
        ErreurCommande::new(
            CodeErreur::DonneesIndisponibles,
            "dossier de données introuvable",
        )
    })
}

/// Où en est un élément reconnu par rapport à la dernière analyse.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum EtatReconnu {
    /// Présent et inchangé : il ne compte pas dans « À vérifier ».
    EnVigueur,
    /// Présent mais changé (ou désormais jugé autrement) : il est de
    /// nouveau signalé.
    Modifie,
    /// Protection mise en attente, délai écoulé : de nouveau signalée.
    Echu,
    /// Absent de la dernière analyse.
    Absent,
    /// Aucune analyse dans cette session.
    SansAnalyse,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ReconnuVue {
    pub cle: CleElement,
    /// Libellé actuel si l'élément est dans la dernière analyse, sinon celui
    /// gardé lors de l'approbation.
    pub libelle: Option<String>,
    pub genre: Option<Genre>,
    pub date_unix_ms: f64,
    pub note: Option<String>,
    pub etat: EtatReconnu,
    /// Protection en attente : date à laquelle elle sera de nouveau
    /// signalée. `null` pour un élément reconnu sans limite.
    pub rappel_le_unix_ms: Option<f64>,
}

fn genre_de(texte: Option<&str>) -> Option<Genre> {
    serde_json::from_value(serde_json::Value::String(texte?.to_owned())).ok()
}

/// Fonction pure : la liste vue depuis la dernière analyse.
pub fn vues(liste: &[Approbation], resultat: Option<&ResultatAnalyse>) -> Vec<ReconnuVue> {
    let mut v: Vec<ReconnuVue> = liste
        .iter()
        .map(|a| {
            let element = resultat.and_then(|r| r.rapport.elements().find(|e| e.cle == a.cle));
            let etat = match (resultat, element) {
                (None, _) => EtatReconnu::SansAnalyse,
                (Some(_), None) => EtatReconnu::Absent,
                (Some(r), Some(_)) if r.approuves.contains(&a.cle) => EtatReconnu::EnVigueur,
                (Some(_), Some(e)) if rappel_le(a).is_some() && a.empreinte == empreinte(e) => {
                    EtatReconnu::Echu
                }
                (Some(_), Some(_)) => EtatReconnu::Modifie,
            };
            ReconnuVue {
                cle: a.cle.clone(),
                libelle: element
                    .map(|e| e.libelle.clone())
                    .or_else(|| a.libelle.clone()),
                genre: element
                    .map(|e| e.genre)
                    .or_else(|| genre_de(a.genre.as_deref())),
                date_unix_ms: a.date_unix_ms as f64,
                note: a.note.clone(),
                etat,
                rappel_le_unix_ms: rappel_le(a).map(|d| d as f64),
            }
        })
        .collect();
    // Ce qui demande de l'attention d'abord, puis par libellé.
    let rang = |e: EtatReconnu| match e {
        EtatReconnu::Modifie | EtatReconnu::Echu => 0,
        EtatReconnu::EnVigueur => 1,
        EtatReconnu::Absent | EtatReconnu::SansAnalyse => 2,
    };
    v.sort_by(|a, b| {
        rang(a.etat).cmp(&rang(b.etat)).then_with(|| {
            a.libelle
                .as_deref()
                .unwrap_or("")
                .to_lowercase()
                .cmp(&b.libelle.as_deref().unwrap_or("").to_lowercase())
        })
    });
    v
}

/// Liste des éléments reconnus (cahier 1.3).
#[tauri::command]
#[specta::specta]
pub fn lister_reconnus(etat: State<'_, Etat>) -> Result<Vec<ReconnuVue>, ErreurCommande> {
    let (liste, _) = fichier(&etat)?
        .lister()
        .map_err(|e| interne(e.to_string()))?;
    let dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| interne("verrou empoisonné"))?;
    Ok(vues(&liste, dernier.as_ref()))
}

/// Note libre d'un élément reconnu ; `None` ou texte vide l'efface.
#[tauri::command]
#[specta::specta]
pub fn definir_note(
    cle: CleElement,
    note: Option<String>,
    etat: State<'_, Etat>,
) -> Result<(), ErreurCommande> {
    fichier(&etat)?
        .definir_note(&cle, note.as_deref())
        .map_err(erreur)?;
    // Pas de contenu de note dans le journal.
    tracing::info!("note enregistrée");
    Ok(())
}

fn nom_export(maintenant_ms: f64) -> String {
    format!(
        "diwall-elements-reconnus-{}.json",
        rapport_export::date::jour_utc(maintenant_ms)
    )
}

fn maintenant_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0)
}

/// Exporte la liste là où l'utilisateur le choisit. `Ok(None)` : annulé.
#[tauri::command]
#[specta::specta]
pub async fn exporter_reconnus(
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<String>, ErreurCommande> {
    let (liste, _) = fichier(&etat)?
        .lister()
        .map_err(|e| interne(e.to_string()))?;
    let maintenant = maintenant_ms();
    let contenu = echange::exporter(&liste, maintenant as u64).map_err(interne)?;
    let nom_propose = nom_export(maintenant);
    let choix = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_file_name(nom_propose)
            .add_filter("JSON", &["json"])
            .blocking_save_file()
    })
    .await
    .map_err(|e| interne(e.to_string()))?;
    let Some(choix) = choix else {
        return Ok(None);
    };
    let chemin = super::rapport::avec_extension(
        choix.into_path().map_err(|e| interne(e.to_string()))?,
        "json",
    );
    let nom = chemin
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    tauri::async_runtime::spawn_blocking(move || super::rapport::ecrire(&chemin, &contenu))
        .await
        .map_err(|e| interne(e.to_string()))?
        .map_err(|e| ErreurCommande::new(CodeErreur::EnregistrementEchoue, e))?;
    tracing::info!(n = liste.len(), "éléments reconnus exportés");
    Ok(Some(nom))
}

/// Ce que l'import ajouterait, montré avant confirmation.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportPrepare {
    pub jeton: u32,
    pub bilan: echange::Bilan,
    /// Entrées du fichier refusées (format inattendu).
    pub ignorees: u32,
    /// Entrées valides du fichier, pour la revue.
    pub elements: Vec<ReconnuVue>,
}

fn refus_import(r: echange::Refus) -> ErreurCommande {
    match r {
        echange::Refus::VersionPlusRecente(v) => {
            ErreurCommande::new(CodeErreur::ImportPlusRecent, format!("version {v}"))
        }
        autre => ErreurCommande::new(CodeErreur::ImportRefuse, format!("{autre:?}")),
    }
}

/// Lit le fichier choisi et prépare la revue. `Ok(None)` : annulé.
#[tauri::command]
#[specta::specta]
pub async fn preparer_import_reconnus(
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<ImportPrepare>, ErreurCommande> {
    let choix = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("JSON", &["json"])
            .blocking_pick_file()
    })
    .await
    .map_err(|e| interne(e.to_string()))?;
    let Some(choix) = choix else {
        return Ok(None);
    };
    let chemin = choix.into_path().map_err(|e| interne(e.to_string()))?;
    let octets = tauri::async_runtime::spawn_blocking(move || lire_borne(&chemin))
        .await
        .map_err(|e| interne(e.to_string()))?
        .map_err(refus_import)?;
    let lu = echange::lire(&octets).map_err(refus_import)?;
    let (actuelles, _) = fichier(&etat)?
        .lister()
        .map_err(|e| interne(e.to_string()))?;
    let (_, bilan) = echange::fusionner(actuelles, lu.elements.clone());
    let elements = vues(&lu.elements, None);
    let jeton = etat.prochain_jeton.fetch_add(1, Ordering::Relaxed);
    *etat
        .import_prepare
        .lock()
        .map_err(|_| interne("verrou empoisonné"))? = Some((jeton, lu.elements));
    tracing::info!(n = elements.len(), ignorees = lu.ignorees, "import préparé");
    Ok(Some(ImportPrepare {
        jeton,
        bilan,
        ignorees: lu.ignorees,
        elements,
    }))
}

/// Lit au plus `TAILLE_MAX` + 1 octets : un fichier trop grand est refusé
/// sans être chargé en entier.
fn lire_borne(chemin: &std::path::Path) -> Result<Vec<u8>, echange::Refus> {
    use std::io::Read;
    let f = std::fs::File::open(chemin).map_err(|_| echange::Refus::Invalide)?;
    let mut octets = Vec::new();
    f.take(echange::TAILLE_MAX as u64 + 1)
        .read_to_end(&mut octets)
        .map_err(|_| echange::Refus::Invalide)?;
    if octets.len() > echange::TAILLE_MAX {
        return Err(echange::Refus::TropGrand);
    }
    Ok(octets)
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportApplique {
    pub bilan: echange::Bilan,
    /// Dernier résultat, approbations recalculées ; `None` sans analyse.
    pub resultat: Option<ResultatAnalyse>,
}

/// Applique l'import revu par l'utilisateur.
#[tauri::command]
#[specta::specta]
pub fn appliquer_import_reconnus(
    jeton: u32,
    etat: State<'_, Etat>,
) -> Result<ImportApplique, ErreurCommande> {
    let elements = {
        let mut prepare = etat
            .import_prepare
            .lock()
            .map_err(|_| interne("verrou empoisonné"))?;
        match prepare.take() {
            Some((j, e)) if j == jeton => e,
            _ => {
                return Err(ErreurCommande::new(
                    CodeErreur::ImportRefuse,
                    "import introuvable",
                ));
            }
        }
    };
    let approbations = fichier(&etat)?;
    let (bilan, avis) = approbations.importer(elements).map_err(erreur)?;
    let mut dernier = etat
        .dernier_resultat
        .lock()
        .map_err(|_| interne("verrou empoisonné"))?;
    if let Some(r) = dernier.as_mut() {
        r.appliquer_approbations(Some(approbations));
        for a in avis {
            if !r.avis.contains(&a) {
                r.avis.push(a);
            }
        }
    }
    tracing::info!(
        nouvelles = bilan.nouvelles,
        mises_a_jour = bilan.mises_a_jour,
        "import appliqué"
    );
    Ok(ImportApplique {
        bilan,
        resultat: dernier.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reputation::InfoBase;
    use crate::suivi::Suivi;
    use noyau::{Element, Rapport, ResultatModule, Statut, Verdict};

    fn ap(cle: &CleElement, libelle: &str) -> Approbation {
        Approbation {
            cle: cle.clone(),
            empreinte: "0123456789abcdef".into(),
            date_unix_ms: 1,
            libelle: Some(libelle.into()),
            genre: Some("tachePlanifiee".into()),
            note: Some("note".into()),
        }
    }

    #[test]
    fn etats_par_rapport_a_la_derniere_analyse() {
        let cle = |n: &str| CleElement::nouvelle(Genre::TachePlanifiee, &[n]);
        let element = |n: &str| {
            let mut e = Element::nouveau(cle(n), Genre::TachePlanifiee, format!("{n} (actuel)"));
            e.verdict = Verdict::AVerifier;
            e
        };
        let resultat = ResultatAnalyse {
            rapport: Rapport {
                version_format: noyau::VERSION_FORMAT,
                debut_unix_ms: 0.0,
                duree_ms: 0,
                modules: vec![ResultatModule {
                    module: "demarrage".into(),
                    statut: Statut::Complet,
                    elements: vec![element("vigueur"), element("change")],
                    avertissements: vec![],
                    duree_ms: 0,
                }],
            },
            suivi: Suivi::PremiereAnalyse,
            avis: vec![],
            reputation: InfoBase {
                revision: 0,
                publie_le: String::new(),
                origine: "aucune".into(),
                avertissements: vec![],
            },
            retraits: Default::default(),
            approuves: vec![cle("vigueur")],
            approuves_referentiel: vec![],
        };
        let liste = vec![
            ap(&cle("absent"), "Absent"),
            ap(&cle("vigueur"), "Vigueur"),
            ap(&cle("change"), "Change"),
        ];
        let v = vues(&liste, Some(&resultat));
        let etats: Vec<_> = v
            .iter()
            .map(|x| (x.cle.as_str().to_owned(), x.etat))
            .collect();
        assert_eq!(
            etats,
            vec![
                ("tache:change".to_owned(), EtatReconnu::Modifie),
                ("tache:vigueur".to_owned(), EtatReconnu::EnVigueur),
                ("tache:absent".to_owned(), EtatReconnu::Absent),
            ]
        );
        assert_eq!(v[0].libelle.as_deref(), Some("change (actuel)"));
        assert_eq!(v[2].libelle.as_deref(), Some("Absent"), "libellé gardé");
        assert_eq!(v[2].genre, Some(Genre::TachePlanifiee));

        let sans = vues(&liste, None);
        assert!(sans.iter().all(|x| x.etat == EtatReconnu::SansAnalyse));
    }
}
