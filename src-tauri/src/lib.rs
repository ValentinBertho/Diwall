//! Application Diwall : seule crate qui connaît Tauri.
//!
//! Rôle : brancher les modules d'analyse, exposer des commandes minces au
//! front, publier l'avancement par événements, tenir le journal technique.
//!
//! Ce qu'elle ne fait PAS : aucune analyse elle-même (crates `noyau`, `demarrage`,
//! `extensions`), aucun appel Win32 (crate `systeme`) ni aucune écriture
//! directe du registre (crate `ecriture`). Le seul accès réseau est la mise
//! à jour de la base de réputation (crate `telechargement`), sur demande de
//! l'utilisateur.

mod actions;
mod commandes;
mod contestation;
mod erreur;
mod etat;
mod evenements;
mod rappel;
mod reputation;
mod suivi;
mod travail;

use std::path::PathBuf;

use noyau::Module;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

/// Nom du dossier de données sous `%LOCALAPPDATA%` (questions ouvertes n° 5).
pub const DOSSIER_DONNEES: &str = "Diwall";

/// Modules d'analyse, dans l'ordre d'affichage, sans base de réputation
/// (identifiants pour `etat()`). L'analyse utilise
/// [`reputation::modules_avec`].
pub fn modules() -> Vec<Box<dyn Module>> {
    let verificateur = systeme::verificateur_systeme();
    vec![
        Box::new(version_windows::ModuleVersionWindows::default()),
        Box::new(extensions::ModuleExtensions::default()),
        Box::new(demarrage::ModuleDemarrage::new(verificateur.clone())),
        // Catalogue embarqué en attendant la base de réputation (VIG-60).
        Box::new(acces_distance::ModuleAccesDistance::new(
            verificateur.clone(),
            std::sync::Arc::new(acces_distance::Catalogue::embarque()),
        )),
        Box::new(logiciels::ModuleLogiciels::new(verificateur.clone())),
        Box::new(comptes_locaux::ModuleComptes::new(systeme::source_comptes())),
        Box::new(fichiers_bureau::ModuleRaccourcis),
        Box::new(fichiers_bureau::ModuleTelechargements::new(verificateur)),
        Box::new(reglages::ModuleReglages),
    ]
}

fn constructeur_specta() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        .commands(tauri_specta::collect_commands![
            commandes::analyse::etat,
            commandes::analyse::analyser,
            commandes::analyse::annuler_analyse,
            commandes::elevation::tester_elevation,
            commandes::retrait::ouvrir_page_extensions,
            commandes::destinations::destination_de,
            commandes::destinations::ouvrir_destination,
            commandes::destinations::verifier_element,
            commandes::preferences::definir_preferences,
            commandes::approbations::approuver,
            commandes::approbations::retirer_approbation,
            commandes::historique::analyses_conservees,
            commandes::historique::comparer_avec,
            commandes::historique::epingler_analyse,
            commandes::historique::desepingler_analyse,
            commandes::approbations::lister_reconnus,
            commandes::approbations::definir_note,
            commandes::approbations::exporter_reconnus,
            commandes::approbations::preparer_import_reconnus,
            commandes::approbations::appliquer_import_reconnus,
            commandes::donnees::tout_effacer,
            commandes::liens::ouvrir_lien,
            commandes::rappel::definir_rappel,
            commandes::contestation::apercu_contestation,
            commandes::contestation::ouvrir_contestation,
            commandes::actions::preparer_desactivation,
            commandes::actions::preparer_blocage,
            commandes::actions::preparer_annulation,
            commandes::actions::abandonner_revue,
            commandes::actions::appliquer_revue,
            commandes::actions::actions,
            commandes::base::mettre_a_jour_base,
            commandes::base::annuler_mise_a_jour_base,
            commandes::rapport::preparer_rapport,
            commandes::rapport::enregistrer_rapport,
        ])
        .events(tauri_specta::collect_events![
            evenements::ProgressionAnalyse
        ])
}

/// Exporte `src/bindings.ts` (appelé par le test `export_bindings`).
pub fn exporter_bindings(chemin: &std::path::Path) -> Result<(), String> {
    constructeur_specta()
        .export(
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::Number)
                .header("// @ts-nocheck\n// GÉNÉRÉ par tauri-specta : ne pas éditer à la main.\n"),
            chemin,
        )
        .map_err(|e| e.to_string())
}

/// `%LOCALAPPDATA%\Diwall` : journal, historique et données WebView2. Jamais
/// à côté de l'exe (VIG-2 : « aucun fichier à côté »).
fn dossier_donnees(app: &tauri::App) -> Option<PathBuf> {
    app.path()
        .local_data_dir()
        .ok()
        .map(|d| d.join(DOSSIER_DONNEES))
}

fn plugin_journal(dossier: Option<PathBuf>) -> tauri::plugin::TauriPlugin<tauri::Wry> {
    use tauri_plugin_log::{RotationStrategy, Target, TargetKind};
    let mut cibles = vec![];
    if let Some(d) = dossier {
        cibles.push(Target::new(TargetKind::Folder {
            path: d.join("journal"),
            file_name: Some("diwall".into()),
        }));
    }
    if cfg!(debug_assertions) {
        cibles.push(Target::new(TargetKind::Stdout));
    }
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets(cibles)
        .level(log::LevelFilter::Info)
        // Les dépendances bavardes (WebView, tao) restent en avertissement.
        .level_for("tao", log::LevelFilter::Warn)
        .level_for("wry", log::LevelFilter::Warn)
        .rotation_strategy(RotationStrategy::KeepOne)
        .max_file_size(1_000_000)
        .build()
}

/// Planificateur réel sous Windows avec un dossier de données ; factice
/// sinon (le rappel est alors présenté comme indisponible).
fn contexte_rappel(dossier: Option<&std::path::Path>) -> etat::ContexteRappel {
    let lance_par_rappel = std::env::args_os().any(|a| a == ::rappel::ARGUMENT_RAPPEL);
    #[cfg(windows)]
    if let Some(d) = dossier {
        let racine = std::env::var("SystemRoot").ok();
        return etat::ContexteRappel {
            planificateur: std::sync::Arc::new(::rappel::PlanificateurWindows::new(
                racine.as_deref(),
                d.to_path_buf(),
            )),
            disponible: true,
            lance_par_rappel,
        };
    }
    let _ = dossier;
    etat::ContexteRappel {
        planificateur: std::sync::Arc::new(::rappel::PlanificateurIndisponible),
        disponible: false,
        lance_par_rappel,
    }
}

/// VIG-70 : au lancement, rappel activé → la tâche doit viser l'exe courant
/// (exe portable déplacé). Hors du fil principal : `schtasks` est un
/// processus externe.
fn verifier_rappel(app: tauri::AppHandle) {
    tauri::async_runtime::spawn_blocking(move || {
        let etat = app.state::<etat::Etat>();
        let (Some(travail), Ok(exe)) = (etat.travail.as_ref(), std::env::current_exe()) else {
            return;
        };
        let temp = std::env::var("TEMP").ok();
        let avis = crate::rappel::au_lancement(
            etat.planificateur.as_ref(),
            travail,
            &crate::rappel::Lancement {
                exe: &exe,
                dossier_temp: temp.as_deref(),
                aujourd_hui: ::rappel::Date::aujourd_hui(),
            },
        );
        if let Ok(mut a) = etat.avis_rappel.lock() {
            *a = avis;
        }
    });
}

pub fn run() {
    let specta = constructeur_specta();
    let resultat = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(specta.invoke_handler())
        .setup(move |app| {
            let dossier = dossier_donnees(app);
            // Historique sous %LOCALAPPDATA%\Diwall\historique : indépendant
            // de l'emplacement de l'exe (VIG-50).
            let historique = dossier
                .clone()
                .map(|d| historique::Historique::new(d, historique::Reglages::default()));
            let travail = dossier.clone().map(travail::Travail::new);
            let approbations = dossier
                .clone()
                .map(historique::approbations::Approbations::new);
            let contexte_rappel = contexte_rappel(dossier.as_deref());
            app.manage(etat::Etat::new(
                historique,
                travail,
                dossier.clone(),
                approbations,
                contexte_rappel,
            ));
            app.handle().plugin(plugin_journal(dossier.clone()))?;
            specta.mount_events(app);
            verifier_rappel(app.handle().clone());
            tracing::info!(
                version = %app.package_info().version,
                eleve = systeme::elevation::est_eleve(),
                "démarrage"
            );

            let mut fenetre = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Diwall")
                .inner_size(1040.0, 720.0)
                .min_inner_size(720.0, 500.0);
            if let Some(d) = dossier {
                // Données WebView2 sous %LOCALAPPDATA%\Diwall, pas sous
                // l'identifiant ni à côté de l'exe.
                fenetre = fenetre.data_directory(d.join("webview"));
            }
            fenetre.build()?;
            Ok(())
        })
        .build(tauri::generate_context!());

    match resultat {
        Ok(app) => app.run(|app, evenement| {
            if let tauri::RunEvent::ExitRequested { .. } = evenement {
                tracing::info!("fermeture");
                // Une mise à jour en cours s'arrête sans rien écrire.
                if let Some(etat) = app.try_state::<etat::Etat>()
                    && let Ok(en_cours) = etat.mise_a_jour_base.lock()
                    && let Some(a) = en_cours.as_ref()
                {
                    a.annuler();
                }
            }
        }),
        Err(e) => {
            tracing::error!(erreur = %e, "démarrage impossible");
            systeme::message_erreur(
                "Diwall ne peut pas démarrer",
                "L'interface de Diwall n'a pas pu s'ouvrir.\n\n\
                 Cause la plus probable : le composant Microsoft Edge WebView2 \
                 est absent de ce PC. Il est inclus dans Windows 11 et dans \
                 Windows 10 à jour ; vous pouvez l'installer depuis le site de \
                 Microsoft (« WebView2 Runtime »), puis relancer Diwall.",
            );
        }
    }
}

#[cfg(test)]
mod tests {
    /// Régénère `src/bindings.ts`. La CI vérifie ensuite `git diff --exit-code`.
    #[test]
    fn export_bindings() {
        let chemin = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../src/bindings.ts");
        assert_eq!(super::exporter_bindings(&chemin), Ok(()));
    }
}
