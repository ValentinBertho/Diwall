//! Extensions Firefox imposées par une stratégie d'entreprise (EXT-03,
//! EXT-06), en lecture seule :
//!
//! - registre, HKLM puis HKCU, `SOFTWARE\Policies\Mozilla\Firefox` :
//!   valeur `ExtensionSettings` (JSON) et clé `Extensions\Locked` (un ID par
//!   valeur) ;
//! - `distribution\policies.json` dans le dossier d'installation de Firefox
//!   (déduit de `App Paths\firefox.exe`).
//!
//! `Extensions\Install` ne contient que des adresses de fichiers XPI, sans
//! ID : ces installations sont reconnues autrement, par
//! `installTelemetryInfo.source = "enterprise-policy"` dans `extensions.json`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use noyau::{Avertissement, Environnement, ErreurRegistre, Ruche, codes};
use serde_json::Value;

use crate::chromium::inventaire::est_absolu;
use crate::fichiers::{self, ProblemeFichier};

const CLE_STRATEGIES: &str = r"SOFTWARE\Policies\Mozilla\Firefox";

/// Modes de `ExtensionSettings` qui installent l'extension.
const MODES_IMPOSES: &[&str] = &["force_installed", "normal_installed"];

/// ID d'extension Firefox plausible : non vide, borné, sans espace ni
/// caractère de contrôle. `*` (réglage par défaut) n'est pas un ID.
fn est_id(id: &str) -> bool {
    !id.is_empty()
        && id != "*"
        && id.len() <= 256
        && !id.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// IDs installés d'office d'après un objet `ExtensionSettings`.
pub fn ids_depuis_extension_settings(v: &Value) -> BTreeSet<String> {
    v.as_object()
        .into_iter()
        .flatten()
        .filter(|(id, reglage)| {
            est_id(id)
                && reglage
                    .get("installation_mode")
                    .and_then(Value::as_str)
                    .is_some_and(|m| MODES_IMPOSES.contains(&m))
        })
        .map(|(id, _)| id.clone())
        .collect()
}

/// IDs imposés d'après le contenu d'un `policies.json`.
pub fn ids_depuis_policies_json(v: &Value) -> BTreeSet<String> {
    let strategies = v.get("policies");
    let mut ids = strategies
        .and_then(|p| p.get("ExtensionSettings"))
        .map(ids_depuis_extension_settings)
        .unwrap_or_default();
    if let Some(verrouillees) = strategies
        .and_then(|p| p.get("Extensions"))
        .and_then(|e| e.get("Locked"))
        .and_then(Value::as_array)
    {
        ids.extend(
            verrouillees
                .iter()
                .filter_map(Value::as_str)
                .filter(|id| est_id(id))
                .map(str::to_owned),
        );
    }
    ids
}

fn avertir_registre(avertissements: &mut Vec<Avertissement>, ruche: Ruche, e: &ErreurRegistre) {
    avertissements.push(Avertissement::new(e.code(ruche), None, e.to_string()));
}

fn ids_du_registre(
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for ruche in [Ruche::Machine, Ruche::Utilisateur] {
        match env
            .registre
            .valeur_texte(ruche, CLE_STRATEGIES, "ExtensionSettings")
        {
            Ok(Some(texte)) => match fichiers::json_depuis_octets(texte.as_bytes()) {
                Ok(v) => ids.extend(ids_depuis_extension_settings(&v)),
                Err(ProblemeFichier::FormatInattendu(d) | ProblemeFichier::Illisible(d)) => {
                    avertissements.push(Avertissement::new(
                        codes::FORMAT_INATTENDU,
                        None,
                        format!("stratégie ExtensionSettings de Firefox : {d}"),
                    ))
                }
                Err(ProblemeFichier::Absent) => {}
            },
            Ok(None) => {}
            Err(e) => avertir_registre(avertissements, ruche, &e),
        }
        match env
            .registre
            .valeurs_texte(ruche, &format!(r"{CLE_STRATEGIES}\Extensions\Locked"))
        {
            Ok(Some(valeurs)) => ids.extend(
                valeurs
                    .into_iter()
                    .map(|(_, v)| v.trim().to_owned())
                    .filter(|v| est_id(v)),
            ),
            Ok(None) => {}
            Err(e) => avertir_registre(avertissements, ruche, &e),
        }
    }
    ids
}

/// Dossier d'installation de Firefox d'après `App Paths\firefox.exe`
/// (HKCU, HKLM 64 puis 32 bits). Les erreurs de lecture sont déjà signalées
/// par la détection des navigateurs : pas de second avertissement ici.
pub fn dossier_installation(env: &Environnement) -> Option<PathBuf> {
    let bases = [
        (
            Ruche::Utilisateur,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
        ),
        (
            Ruche::Machine,
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths",
        ),
        (
            Ruche::Machine,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths",
        ),
    ];
    bases.iter().find_map(|(ruche, base)| {
        let exe = env
            .registre
            .valeur_texte(*ruche, &format!(r"{base}\firefox.exe"), "")
            .ok()
            .flatten()?;
        let exe = exe.trim().trim_matches('"');
        if !est_absolu(exe) {
            return None;
        }
        // Séparateurs Windows ou du système courant (fixtures).
        let fin = exe.rfind(['\\', '/'])?;
        Some(PathBuf::from(&exe[..fin]))
    })
}

fn ids_de_policies_json(
    installation: &Path,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> BTreeSet<String> {
    let chemin = installation.join("distribution").join("policies.json");
    match fichiers::lire_json(&chemin) {
        Ok(v) => ids_depuis_policies_json(&v),
        Err(p) => {
            avertissements.extend(p.avertissement(env, &chemin));
            BTreeSet::new()
        }
    }
}

/// IDs imposés par toutes les sources de stratégies.
pub fn ids_imposes(
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> BTreeSet<String> {
    let mut ids = ids_du_registre(env, avertissements);
    if let Some(installation) = dossier_installation(env) {
        ids.extend(ids_de_policies_json(&installation, env, avertissements));
    }
    ids
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use noyau::RegistreMemoire;
    use serde_json::json;

    use super::*;

    #[test]
    fn extension_settings() {
        let ids = ids_depuis_extension_settings(&json!({
            "*": {"installation_mode": "blocked"},
            "a@x": {"installation_mode": "force_installed"},
            "b@x": {"installation_mode": "normal_installed"},
            "c@x": {"installation_mode": "allowed"},
            "d x": {"installation_mode": "force_installed"},
            "e@x": "invalide"
        }));
        assert_eq!(ids, ["a@x", "b@x"].map(String::from).into());
        assert!(ids_depuis_extension_settings(&json!([1])).is_empty());
    }

    #[test]
    fn policies_json() {
        let ids = ids_depuis_policies_json(&json!({"policies": {
            "ExtensionSettings": {"a@x": {"installation_mode": "force_installed"}},
            "Extensions": {"Locked": ["{1234}", 5, ""], "Install": ["https://x/y.xpi"]}
        }}));
        assert_eq!(ids, ["a@x", "{1234}"].map(String::from).into());
        assert!(ids_depuis_policies_json(&json!({"policies": 3})).is_empty());
    }

    #[test]
    fn registre_et_erreurs() {
        let reg = RegistreMemoire::new()
            .avec_valeur(
                Ruche::Machine,
                CLE_STRATEGIES,
                "ExtensionSettings",
                "{\n\"a@x\": {\"installation_mode\": \"force_installed\"}\n}",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                CLE_STRATEGIES,
                "ExtensionSettings",
                "{pas du json",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                &format!(r"{CLE_STRATEGIES}\Extensions\Locked"),
                "1",
                " b@x ",
            )
            .avec_cle_illisible(
                Ruche::Machine,
                &format!(r"{CLE_STRATEGIES}\Extensions\Locked"),
            );
        let env = Environnement::sous_racine(Path::new("/x"), Arc::new(reg));
        let mut av = Vec::new();
        assert_eq!(
            ids_imposes(&env, &mut av),
            ["a@x", "b@x"].map(String::from).into()
        );
        let codes_vus: BTreeSet<&str> = av.iter().map(|a| a.code.as_str()).collect();
        assert_eq!(
            codes_vus,
            [codes::FORMAT_INATTENDU, codes::REGISTRE_ILLISIBLE].into()
        );
    }

    #[test]
    fn dossier_d_installation() {
        let app = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\firefox.exe";
        let reg = RegistreMemoire::new().avec_valeur(
            Ruche::Machine,
            app,
            "",
            r#""C:\Program Files\Mozilla Firefox\firefox.exe""#,
        );
        let env = Environnement::sous_racine(Path::new("/x"), Arc::new(reg));
        assert_eq!(
            dossier_installation(&env),
            Some(PathBuf::from(r"C:\Program Files\Mozilla Firefox"))
        );
        let reg = RegistreMemoire::new().avec_valeur(Ruche::Machine, app, "", "firefox.exe");
        let env = Environnement::sous_racine(Path::new("/x"), Arc::new(reg));
        assert_eq!(dossier_installation(&env), None);
    }
}
