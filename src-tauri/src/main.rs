// Pas de console sous Windows dans l'exe livré.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Avant tout le reste, mode administrateur compris : une DLL posée à
    // côté de l'exe n'est jamais chargée.
    systeme::proteger_chargement_dll();
    // Mode « action privilégiée » (VIG-4) : traité avant toute interface.
    if let Some(action) = systeme::elevation::lire_arguments(std::env::args_os().skip(1)) {
        let code = match action {
            // Écriture HKLM (VIG-23, VIG-15) : revalidée par `ecriture`.
            Ok(systeme::elevation::ActionPrivilegiee::EcrireRegistre { jetons }) => {
                ecriture::executer_eleve(
                    &jetons,
                    systeme::elevation::est_eleve(),
                    ecriture::registre_ecriture_systeme().as_ref(),
                )
            }
            Ok(action) => systeme::elevation::executer_action_privilegiee(&action),
            Err(_) => systeme::elevation::code_sortie::ARGUMENTS_INVALIDES,
        };
        std::process::exit(code);
    }
    diwall_lib::run();
}
