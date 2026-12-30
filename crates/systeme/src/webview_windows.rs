//! Environnement WebView2 de la fenêtre, rapports de plantage gardés sur le
//! PC.
//!
//! Par défaut, quand un processus de WebView2 plante, un extrait de sa
//! mémoire part chez Microsoft : il peut contenir ce qui était à l'écran.
//! `IsCustomCrashReportingEnabled` garde ce fichier dans le dossier de
//! données. Tauri ne l'expose pas : l'environnement est créé ici, avec les
//! mêmes options que wry (`create_environment`), puis passé à la fenêtre.

#![allow(unsafe_code)]

use std::path::Path;
use std::sync::mpsc;

use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Environment,
    ICoreWebView2EnvironmentOptions,
};
use webview2_com::{
    CoreWebView2EnvironmentOptions, CreateCoreWebView2EnvironmentCompletedHandler, wait_with_pump,
};
use windows::Win32::Foundation::{E_POINTER, E_UNEXPECTED};
use windows::Win32::Globalization::{
    GetUserDefaultUILanguage, LCIDToLocaleName, LOCALE_ALLOW_NEUTRAL_NAMES,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH;
use windows::core::{Error, HSTRING, PCWSTR};

/// Arguments par défaut de wry, repris tels quels.
const ARGUMENTS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection";

/// À appeler sur le fil de l'interface : la réponse arrive par sa file de
/// messages.
pub fn environnement(donnees: &Path) -> Result<ICoreWebView2Environment, String> {
    creer(donnees).map_err(|e| e.to_string())
}

fn creer(donnees: &Path) -> Result<ICoreWebView2Environment, webview2_com::Error> {
    let (tx, rx) = mpsc::channel();
    let options = CoreWebView2EnvironmentOptions::default();
    // SAFETY : `options` n'est pas encore partagé ; les textes vivent
    // pendant l'appel, qui les copie ; appel sur le fil de l'interface.
    unsafe {
        // Aucune fenêtre n'existe encore : COM n'est pas prêt sur ce fil. La
        // fenêtre le demandera à son tour, dans le même mode : sans effet.
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        options.set_is_custom_crash_reporting_enabled(true);
        options.set_additional_browser_arguments(ARGUMENTS.to_owned());
        options.set_language(langue());
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &HSTRING::from(donnees),
            &ICoreWebView2EnvironmentOptions::from(options),
            &CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
                move |code, environnement| {
                    let r = code.and_then(|()| environnement.ok_or_else(|| Error::from(E_POINTER)));
                    tx.send(r).map_err(|_| Error::from(E_UNEXPECTED))
                },
            )),
        )?;
    }
    Ok(wait_with_pump(rx)??)
}

/// Langue d'affichage de Windows : l'interface la lit pour choisir entre le
/// français et l'anglais. Vide si Windows ne répond pas (celle du moteur).
fn langue() -> String {
    let mut nom = [0u16; LOCALE_NAME_MAX_LENGTH as usize];
    // SAFETY : tampon valide en écriture, longueur donnée par la tranche.
    let n = unsafe {
        LCIDToLocaleName(
            u32::from(GetUserDefaultUILanguage()),
            Some(&mut nom),
            LOCALE_ALLOW_NEUTRAL_NAMES,
        )
    };
    // `n` compte le zéro final.
    let fin = usize::try_from(n).unwrap_or(0).saturating_sub(1);
    String::from_utf16_lossy(&nom[..fin])
}
