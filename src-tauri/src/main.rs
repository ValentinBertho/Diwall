// Pas de console sous Windows dans l'exe livré.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Mode « action privilégiée » (VIG-4) : traité avant toute interface.
    if let Some(action) = systeme::elevation::lire_arguments(std::env::args_os().skip(1)) {
        let code = match action {
            Ok(action) => systeme::elevation::executer_action_privilegiee(action),
            Err(_) => systeme::elevation::code_sortie::ARGUMENTS_INVALIDES,
        };
        std::process::exit(code);
    }
    diwall_lib::run();
}
