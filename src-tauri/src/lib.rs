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

mod accord;
mod actions;
mod commandes;
mod contestation;
mod discret;
mod emplacement;
mod erreur;
mod etat;
mod evenements;
mod execution;
mod parc;
#[cfg(test)]
mod pieges;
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
        Box::new(reglages::ModuleReglages::default()),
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
            commandes::actions::ecritures_action,
            commandes::base::mettre_a_jour_base,
            commandes::base::annuler_mise_a_jour_base,
            commandes::base::nouvelle_version,
            commandes::rapport::preparer_rapport,
            commandes::rapport::enregistrer_rapport,
            commandes::parc::definir_libelle_poste,
            commandes::parc::ouvrir_rapport,
            commandes::parc::choisir_dossier_parc,
            commandes::parc::oublier_dossier_parc,
            commandes::parc::definir_depot,
            commandes::parc::lister_parc,
            commandes::parc::etat_referentiel,
            commandes::parc::confirmer_referentiel,
            commandes::parc::ignorer_referentiel,
            commandes::parc::publier_referentiel,
            commandes::parc::enregistrer_synthese,
        ])
        .events(tauri_specta::collect_events![
            evenements::ProgressionAnalyse,
            evenements::FichierDepose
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
/// à côté de l'exe (VIG-2 : « aucun fichier à côté »), sauf en mode
/// portable, choisi explicitement par un fichier `diwall.portable` (3.1,
/// voir [`emplacement`]).
fn dossier_local(app: &tauri::App) -> Option<PathBuf> {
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

/// Lancé par la tâche du rappel discret ?
fn lance_discretement() -> bool {
    std::env::args_os().any(|a| a == ::rappel::ARGUMENT_DISCRET)
}

/// Planificateur réel sous Windows avec un dossier de données ; factice
/// sinon (le rappel est alors présenté comme indisponible). En mode
/// portable aussi : une tâche vers une clé débranchée échouerait.
fn contexte_rappel(dossier: Option<&std::path::Path>, portable: bool) -> etat::ContexteRappel {
    let lance_par_rappel =
        std::env::args_os().any(|a| a == ::rappel::ARGUMENT_RAPPEL) || lance_discretement();
    #[cfg(windows)]
    if let Some(d) = dossier.filter(|_| !portable) {
        let racine = std::env::var("SystemRoot").ok();
        return etat::ContexteRappel {
            planificateur: std::sync::Arc::new(::rappel::PlanificateurWindows::new(
                racine.as_deref(),
                d.to_path_buf(),
                systeme::sid_compte(),
            )),
            disponible: true,
            lance_par_rappel,
        };
    }
    let _ = (dossier, portable);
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

/// Cahier 3.2 : un fichier déposé sur la fenêtre est gardé côté Rust (le
/// premier seulement) et signalé au front, qui en demande l'ouverture.
fn fichier_depose(fenetre: &tauri::Window, evenement: &tauri::WindowEvent) {
    use tauri_specta::Event;
    let tauri::WindowEvent::DragDrop(tauri::DragDropEvent::Drop { paths, .. }) = evenement else {
        return;
    };
    let Some(chemin) = paths.first() else {
        return;
    };
    let app = fenetre.app_handle();
    if let Some(etat) = app.try_state::<etat::Etat>()
        && let Ok(mut depose) = etat.fichier_depose.lock()
    {
        *depose = Some(chemin.clone());
    }
    let evenement = evenements::FichierDepose {};
    if let Err(e) = evenement.emit(app) {
        tracing::warn!(erreur = %e, "événement de dépôt non émis");
    }
}

/// État et emplacements, établis avant la fenêtre : l'analyse discrète en a
/// besoin et peut se terminer sans jamais en ouvrir.
struct Prepare {
    etat: etat::Etat,
    emplacement: Option<emplacement::Emplacement>,
    dossier: Option<PathBuf>,
    portable: bool,
    taille_texte: travail::TailleTexte,
}

fn preparer(local: Option<PathBuf>) -> Prepare {
    // Identifiant calculé une fois : le repli (MachineGuid illisible)
    // est conservé dans le dossier local, jamais sur la clé.
    let poste_id = commandes::rapport::identifiant_poste(
        systeme::registre_systeme().as_ref(),
        local.as_deref(),
    );
    let exe = std::env::current_exe().ok();
    let emplacement = emplacement::resoudre(
        exe.as_deref(),
        local.clone(),
        |p| p.is_file(),
        || poste_id.clone(),
    );
    let dossier = emplacement.as_ref().map(|e| e.donnees.clone());
    let portable = emplacement.as_ref().and_then(|e| e.portable.clone());
    // Historique sous %LOCALAPPDATA%\Diwall\historique : indépendant
    // de l'emplacement de l'exe (VIG-50).
    let historique = dossier
        .clone()
        .map(|d| historique::Historique::new(d, historique::Reglages::default()));
    let travail = dossier.clone().map(travail::Travail::new);
    let approbations = dossier
        .clone()
        .map(historique::approbations::Approbations::new);
    let contexte_rappel = contexte_rappel(dossier.as_deref(), portable.is_some());
    let taille_texte = travail
        .as_ref()
        .map(|t| t.preferences().taille_texte)
        .unwrap_or_default();
    let mut etat = etat::Etat::new(
        historique,
        travail,
        dossier.clone(),
        approbations,
        contexte_rappel,
    );
    etat.poste = etat::Poste {
        id: poste_id,
        portable: portable.clone(),
        dossier_local: local,
    };
    Prepare {
        etat,
        emplacement,
        dossier,
        portable: portable.is_some(),
        taille_texte,
    }
}

pub fn run() {
    let mut prepare = None;
    // Hors Windows, pas de tâche : l'argument ouvre Diwall normalement.
    if cfg!(windows) && lance_discretement() {
        let local =
            std::env::var_os("LOCALAPPDATA").map(|d| PathBuf::from(d).join(DOSSIER_DONNEES));
        let p = preparer(local);
        match discret::executer(&p.etat, env!("CARGO_PKG_VERSION").to_owned()) {
            Some(raison) => prepare = Some((p, raison)),
            None => return,
        }
    }
    let specta = constructeur_specta();
    let resultat = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(specta.invoke_handler())
        .on_window_event(fichier_depose)
        .setup(move |app| {
            let (prepare, discret) = match prepare {
                Some((p, raison)) => (p, Some(raison)),
                None => (preparer(dossier_local(app)), None),
            };
            let Prepare {
                etat,
                emplacement,
                dossier,
                portable,
                taille_texte,
            } = prepare;
            app.manage(etat);
            app.handle().plugin(plugin_journal(dossier))?;
            specta.mount_events(app);
            verifier_rappel(app.handle().clone());
            tracing::info!(
                version = %app.package_info().version,
                eleve = systeme::elevation::est_eleve(),
                portable,
                "démarrage"
            );
            if let Some(raison) = discret {
                tracing::info!(raison, "rappel discret : fenêtre ouverte");
            }

            let mut fenetre = WebviewWindowBuilder::new(app, "main", WebviewUrl::default())
                .title("Diwall")
                // 1200 px : la barre latérale garde ses libellés (elle passe
                // en icônes sous 1180 px) et la fenêtre tient sur un écran
                // de 1366 × 768.
                .inner_size(1200.0, 720.0)
                .min_inner_size(720.0, 500.0);
            if let Some(e) = emplacement {
                // Données WebView2 sous %LOCALAPPDATA%\Diwall (ou data\ en
                // mode portable), pas sous l'identifiant ni à côté de l'exe.
                #[cfg(windows)]
                match systeme::environnement_webview(&e.webview) {
                    Ok(env) => {
                        tracing::info!("environnement WebView2 prêt");
                        fenetre = fenetre.with_environment(env);
                    }
                    // Sans lui, la fenêtre s'ouvre comme avant : seuls les
                    // rapports de plantage repartiraient chez Microsoft.
                    Err(erreur) => {
                        tracing::warn!(%erreur, "environnement WebView2 refusé");
                    }
                }
                fenetre = fenetre.data_directory(e.webview);
            }
            let fenetre = fenetre.build()?;
            if let Err(e) = fenetre.set_zoom(taille_texte.facteur()) {
                tracing::warn!(erreur = %e, "taille du texte");
            }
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
