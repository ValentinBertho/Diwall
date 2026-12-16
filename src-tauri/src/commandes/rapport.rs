//! Rapport partageable (cahier 1.1, schéma `docs/schema-rapport.md`).
//!
//! Deux temps, comme la contestation : `preparer_rapport` construit le
//! rapport (masqué par défaut) depuis la dernière analyse et le garde en
//! mémoire ; le front en rend l'aperçu et la page ; `enregistrer_rapport`
//! insère ces mêmes données dans la page et l'écrit là où l'utilisateur l'a
//! choisi. Rien n'est envoyé nulle part.

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use noyau::{Genre, Rapport, Registre, Ruche, Valeur};
use rapport_export::{Application, BaseRapport, Entree, Identites, RapportExport};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::erreur::{CodeErreur, ErreurCommande};
use crate::etat::Etat;
use crate::suivi::{ResultatAnalyse, Suivi};

/// Clé où Windows range l'identifiant de la machine.
const CLE_CRYPTOGRAPHIE: &str = r"SOFTWARE\Microsoft\Cryptography";
/// Identifiant de secours, si `MachineGuid` est illisible.
const FICHIER_POSTE: &str = "poste.txt";

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RapportPrepare {
    pub jeton: u32,
    pub rapport: RapportExport,
    /// Nom de fichier proposé dans « Enregistrer sous ».
    pub nom_fichier: String,
}

fn interne(detail: impl Into<String>) -> ErreurCommande {
    ErreurCommande::new(CodeErreur::Interne, detail)
}

fn dernier_segment(chemin: &str) -> Option<String> {
    chemin
        .trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Valeurs à masquer : session, profil Windows, nom du PC, noms des profils
/// de navigateur (sauf quand le nom affiché est le nom du dossier).
pub fn identites(getenv: impl Fn(&str) -> Option<String>, analyse: &Rapport) -> Identites {
    let mut utilisateur: Vec<String> = getenv("USERNAME").into_iter().collect();
    if let Some(s) = getenv("USERPROFILE").as_deref().and_then(dernier_segment) {
        utilisateur.push(s);
    }
    let poste = getenv("COMPUTERNAME").into_iter().collect();
    let profils = analyse
        .modules
        .iter()
        .flat_map(|m| m.elements.iter())
        .filter(|e| e.genre == Genre::ProfilNavigateur)
        .filter(|e| match e.attributs.get("dossierProfil") {
            Some(Valeur::Texte(d)) => d != &e.libelle,
            _ => true,
        })
        .map(|e| e.libelle.clone())
        .collect();
    // Comptes Windows : sauf ceux que crée Windows (« Administrateur »,
    // « Invité »… ne désignent personne, et les masquer défigurerait le
    // texte). Pour `DOMAINE\nom`, le nom seul est aussi masqué.
    let mut comptes: Vec<String> = Vec::new();
    for e in analyse
        .modules
        .iter()
        .flat_map(|m| m.elements.iter())
        .filter(|e| e.genre == Genre::CompteWindows && !e.attributs.contains_key("compteIntegre"))
    {
        comptes.push(e.libelle.clone());
        if let Some((_, nom)) = e.libelle.split_once('\\') {
            comptes.push(nom.to_owned());
        }
    }
    Identites {
        utilisateur,
        poste,
        profils,
        comptes,
    }
}

/// « Tout effacer » : supprime l'identifiant de secours (l'identifiant
/// dérivé de `MachineGuid` n'est stocké nulle part).
pub fn effacer_identifiant_poste(dossier: &Path) -> Result<(), String> {
    let chemin = store::CheminRelatif::new(FICHIER_POSTE).map_err(|e| e.to_string())?;
    store::Store::new(dossier)
        .supprimer(&chemin)
        .map_err(|e| e.to_string())
}

/// Identifiant du poste : dérivé de `MachineGuid`, sinon identifiant de
/// secours tiré une fois et gardé dans le dossier de données.
pub fn identifiant_poste(registre: &dyn Registre, dossier: Option<&Path>) -> String {
    if let Ok(Some(guid)) = registre.valeur_texte(Ruche::Machine, CLE_CRYPTOGRAPHIE, "MachineGuid")
        && let Some(id) = rapport_export::poste::depuis_machine_guid(&guid)
    {
        return id;
    }
    let graine = format!("{:?}-{}", std::time::SystemTime::now(), std::process::id());
    let nouveau = rapport_export::poste::de_secours(graine.as_bytes());
    let Some(dossier) = dossier else {
        return nouveau;
    };
    let store = store::Store::new(dossier);
    let Ok(chemin) = store::CheminRelatif::new(FICHIER_POSTE) else {
        return nouveau;
    };
    if let Ok(Some(octets)) = store.lire(&chemin, 64) {
        let lu = String::from_utf8_lossy(&octets).trim().to_owned();
        if rapport_export::poste::valide(&lu) {
            return lu;
        }
    }
    if let Err(e) = store.ecrire(&chemin, nouveau.as_bytes()) {
        tracing::warn!(erreur = %e, "identifiant de poste non conservé");
    }
    nouveau
}

pub fn maintenant_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64)
}

/// Ce qu'il faut, en plus du résultat, pour construire un rapport :
/// extrait de l'état pour servir aussi hors d'une commande (dépôt parc
/// après l'analyse, dans un fil séparé).
#[derive(Clone)]
pub struct SourcesRapport {
    pub approbations: Option<historique::approbations::Approbations>,
    pub historique: Option<historique::Historique>,
    pub poste_id: String,
    pub libelle: Option<String>,
    pub version: String,
}

impl SourcesRapport {
    pub fn depuis(etat: &Etat, version: String) -> Self {
        Self {
            approbations: etat.approbations.clone(),
            historique: etat.historique.clone(),
            poste_id: etat.poste.id.clone(),
            libelle: etat.travail.as_ref().and_then(|t| t.libelle_poste()),
            version,
        }
    }
}

/// Construit le rapport d'un résultat, masqué si `masquer`, avec les
/// notes des éléments reconnus si `inclure_notes`.
pub fn construire(
    sources: &SourcesRapport,
    resultat: &ResultatAnalyse,
    masquer: bool,
    inclure_notes: bool,
    langue: &str,
) -> Result<RapportExport, ErreurCommande> {
    let langue = if langue == "en" { "en" } else { "fr" }.to_owned();
    let approbations = match &sources.approbations {
        Some(a) => a.lister().map(|(l, _)| l).unwrap_or_default(),
        None => Vec::new(),
    };
    let ecart = match &resultat.suivi {
        Suivi::Ecart { ecart } => Some(ecart),
        _ => None,
    };
    let epingle_reference = match (ecart, &sources.historique) {
        (Some(e), Some(h)) => h.epingles().ok().and_then(|(l, _)| {
            l.into_iter()
                .find(|p| p.date_unix_ms as f64 == e.precedent_unix_ms)
                .map(|p| p.libelle)
        }),
        _ => None,
    };
    let ids = identites(|n| std::env::var(n).ok(), &resultat.rapport);
    // Le résumé compte comme l'interface : reconnus localement ou par le
    // référentiel commun (3.4).
    let approuves = resultat.tous_approuves();
    rapport_export::construire(Entree {
        analyse: &resultat.rapport,
        ecart,
        approuves: &approuves,
        approbations: &approbations,
        base: BaseRapport {
            revision: resultat.reputation.revision,
            publie_le: resultat.reputation.publie_le.clone(),
            origine: resultat.reputation.origine.clone(),
        },
        application: Application {
            nom: "Diwall".to_owned(),
            version: sources.version.clone(),
        },
        langue,
        poste_id: sources.poste_id.clone(),
        genere_le_unix_ms: maintenant_ms(),
        masquer: masquer.then_some(&ids),
        nom_poste: std::env::var("COMPUTERNAME").ok(),
        inclure_notes,
        epingle_reference,
        libelle: sources.libelle.clone(),
    })
    .map_err(|e| interne(e.to_string()))
}

/// Prépare le rapport de la dernière analyse, masqué si `masquer`, avec
/// les notes des éléments reconnus si `inclure_notes`.
#[tauri::command]
#[specta::specta]
pub fn preparer_rapport(
    masquer: bool,
    inclure_notes: bool,
    langue: String,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<RapportPrepare, ErreurCommande> {
    let resultat = etat
        .dernier_resultat
        .lock()
        .map_err(|_| interne("verrou empoisonné"))?
        .clone()
        .ok_or_else(|| {
            ErreurCommande::new(CodeErreur::AucuneAnalyse, "aucune analyse en mémoire")
        })?;
    let sources = SourcesRapport::depuis(&etat, app.package_info().version.to_string());
    let rapport = construire(&sources, &resultat, masquer, inclure_notes, &langue)?;
    let jeton = etat.prochain_jeton.fetch_add(1, Ordering::Relaxed);
    let nom_fichier = rapport_export::nom_fichier(&rapport);
    *etat
        .rapport_prepare
        .lock()
        .map_err(|_| interne("verrou empoisonné"))? = Some((jeton, rapport.clone()));
    tracing::info!(masque = masquer, "rapport préparé");
    Ok(RapportPrepare {
        jeton,
        rapport,
        nom_fichier,
    })
}

/// Écrit `contenu` à `chemin`, de façon atomique (fichier temporaire dans le
/// même dossier puis renommage).
pub(crate) fn ecrire(chemin: &Path, contenu: &[u8]) -> Result<(), String> {
    let dossier = chemin.parent().ok_or("dossier introuvable")?;
    let nom = chemin
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("nom de fichier invalide")?;
    let relatif = store::CheminRelatif::new(nom).map_err(|e| e.to_string())?;
    store::Store::new(dossier)
        .ecrire(&relatif, contenu)
        .map_err(|e| e.to_string())
}

/// Ajoute l'extension `ext` si l'utilisateur l'a retirée (`.htm` vaut
/// `.html`).
pub(crate) fn avec_extension(mut chemin: PathBuf, ext: &str) -> PathBuf {
    let bonne = chemin.extension().is_some_and(|e| {
        e.eq_ignore_ascii_case(ext) || (ext == "html" && e.eq_ignore_ascii_case("htm"))
    });
    if !bonne {
        let mut nom = chemin
            .file_name()
            .map(|n| n.to_os_string())
            .unwrap_or_default();
        nom.push(".");
        nom.push(ext);
        chemin.set_file_name(nom);
    }
    chemin
}

/// Insère les données préparées dans la page et l'enregistre là où
/// l'utilisateur le choisit. `Ok(None)` : enregistrement annulé. Renvoie le
/// nom du fichier écrit (sans le dossier).
#[tauri::command]
#[specta::specta]
pub async fn enregistrer_rapport(
    jeton: u32,
    page: String,
    app: AppHandle,
    etat: State<'_, Etat>,
) -> Result<Option<String>, ErreurCommande> {
    let rapport = {
        let prepare = etat
            .rapport_prepare
            .lock()
            .map_err(|_| interne("verrou empoisonné"))?;
        match prepare.as_ref() {
            Some((j, r)) if *j == jeton => r.clone(),
            _ => {
                return Err(ErreurCommande::new(
                    CodeErreur::RapportRefuse,
                    "préparation introuvable",
                ));
            }
        }
    };
    let contenu = rapport_export::html::assembler(&page, &rapport)
        .map_err(|e| ErreurCommande::new(CodeErreur::RapportRefuse, e.to_string()))?;
    let nom_propose = rapport_export::nom_fichier(&rapport);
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
    let chemin = avec_extension(
        choix.into_path().map_err(|e| interne(e.to_string()))?,
        "html",
    );
    let nom = chemin
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ecriture =
        tauri::async_runtime::spawn_blocking(move || ecrire(&chemin, contenu.as_bytes()))
            .await
            .map_err(|e| interne(e.to_string()))?;
    ecriture.map_err(|e| ErreurCommande::new(CodeErreur::EnregistrementEchoue, e))?;
    // Ni chemin ni nom de fichier dans le journal : ils peuvent contenir le
    // nom de session.
    tracing::info!("rapport enregistré");
    Ok(Some(nom))
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::{CleElement, Element, RegistreMemoire, ResultatModule, Statut};

    fn analyse() -> Rapport {
        let profil = |dossier: &str, nom: &str| {
            Element::nouveau(
                CleElement::nouvelle(Genre::ProfilNavigateur, &["chrome", dossier]),
                Genre::ProfilNavigateur,
                nom,
            )
            .attribut("dossierProfil", dossier)
        };
        Rapport {
            version_format: 1,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "extensions".into(),
                statut: Statut::Complet,
                elements: vec![
                    profil("Default", "Jean"),
                    profil("Profile 2", "Profile 2"),
                    Element::nouveau(
                        CleElement::nouvelle(Genre::CompteWindows, &["1002"]),
                        Genre::CompteWindows,
                        r"AzureAD\Marie Curie",
                    ),
                    Element::nouveau(
                        CleElement::nouvelle(Genre::CompteWindows, &["500"]),
                        Genre::CompteWindows,
                        "Administrateur",
                    )
                    .attribut("compteIntegre", "administrateur"),
                ],
                avertissements: vec![],
                duree_ms: 0,
            }],
        }
    }

    #[test]
    fn identites_depuis_l_environnement() {
        let env = |n: &str| match n {
            "USERNAME" => Some("jdupont".to_owned()),
            "USERPROFILE" => Some(r"C:\Users\jean.dupont\".to_owned()),
            "COMPUTERNAME" => Some("PC-SALON".to_owned()),
            _ => None,
        };
        let i = identites(env, &analyse());
        assert_eq!(i.utilisateur, ["jdupont", "jean.dupont"]);
        // Comptes Windows : nom complet et nom seul, jamais les comptes
        // créés par Windows.
        assert_eq!(i.comptes, [r"AzureAD\Marie Curie", "Marie Curie"]);
        assert_eq!(i.poste, ["PC-SALON"]);
        // « Profile 2 » est le nom du dossier : rien de personnel.
        assert_eq!(i.profils, ["Jean"]);
    }

    #[test]
    fn identifiant_depuis_machine_guid_ou_secours_conserve() {
        let reg = RegistreMemoire::new().avec_valeur(
            Ruche::Machine,
            CLE_CRYPTOGRAPHIE,
            "MachineGuid",
            "8f3b2c1a-0000-4000-8000-123456789abc",
        );
        let a = identifiant_poste(&reg, None);
        assert_eq!(
            Some(a),
            rapport_export::poste::depuis_machine_guid("8f3b2c1a-0000-4000-8000-123456789abc")
        );

        let dossier = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let vide = RegistreMemoire::new();
        let b = identifiant_poste(&vide, Some(dossier.path()));
        let c = identifiant_poste(&vide, Some(dossier.path()));
        assert!(rapport_export::poste::valide(&b));
        assert_eq!(b, c, "l'identifiant de secours est conservé");

        effacer_identifiant_poste(dossier.path()).unwrap_or_else(|e| panic!("{e}"));
        assert!(!dossier.path().join(FICHIER_POSTE).exists());
        // Déjà absent : pas d'erreur.
        effacer_identifiant_poste(dossier.path()).unwrap_or_else(|e| panic!("{e}"));
        let d = identifiant_poste(&vide, Some(dossier.path()));
        assert_ne!(b, d, "un nouvel identifiant est tiré après effacement");
    }

    #[test]
    fn extension_html_ajoutee() {
        assert_eq!(
            avec_extension(PathBuf::from("a/rapport"), "html"),
            PathBuf::from("a/rapport.html")
        );
        assert_eq!(
            avec_extension(PathBuf::from("a/r.HTML"), "html"),
            PathBuf::from("a/r.HTML")
        );
        assert_eq!(
            avec_extension(PathBuf::from("a/r.txt"), "html"),
            PathBuf::from("a/r.txt.html")
        );
    }

    #[test]
    fn ecriture_atomique() {
        let dossier = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let chemin = dossier.path().join("r.html");
        ecrire(&chemin, b"<!DOCTYPE html>").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            std::fs::read_to_string(&chemin).unwrap_or_default(),
            "<!DOCTYPE html>"
        );
    }
}
