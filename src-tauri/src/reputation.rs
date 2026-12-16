//! Branchement de la base de réputation (VIG-60, VIG-13) sur les modules
//! d'analyse.
//!
//! Les crates `extensions` et `version_windows` ne dépendent pas de la crate
//! `reputation` : `extensions` consulte un `trait SourceReputation`,
//! `version_windows` reçoit sa table en JSON. Les adaptateurs vivent ici.
//!
//! La base est rechargée à chaque analyse (lecture d'un fichier de quelques
//! dizaines de Ko) : une copie locale plus récente est prise en compte sans
//! relancer l'exe.

use std::path::Path;
use std::sync::Arc;

use extensions::{Famille, SourceReputation, verdict::Reputation};
use noyau::{Avertissement, Module};
use reputation::{Base, BaseChargee, FamilleNavigateur, Niveau, Origine};
use serde::Serialize;

/// Adaptateur : la base vue par le module des extensions.
#[derive(Debug)]
pub struct ReputationExtensions(pub Arc<Base>);

impl SourceReputation for ReputationExtensions {
    fn extension(&self, famille: Famille, id: &str) -> Option<Reputation> {
        let famille = match famille {
            Famille::Chromium => FamilleNavigateur::Chromium,
            Famille::Firefox => FamilleNavigateur::Firefox,
        };
        let entree = self.0.extension(famille, id)?;
        Some(match entree.niveau {
            Niveau::Malveillante => Reputation::Malveillante {
                source: entree.source.clone(),
            },
            Niveau::Risquee => Reputation::Risquee {
                source: entree.source.clone(),
            },
            Niveau::Saine => Reputation::Connue,
        })
    }
}

/// Modules d'analyse, dans l'ordre d'affichage, branchés sur `base`.
pub fn modules_avec(base: &Arc<Base>) -> Vec<Box<dyn Module>> {
    let verificateur = systeme::verificateur_systeme();
    let mut version = version_windows::ModuleVersionWindows::default();
    if let Some(table) = base.cycle_de_vie() {
        version = version.avec_table(table.to_string());
    }
    vec![
        Box::new(version),
        Box::new(extensions::ModuleExtensions::avec_reputation(Arc::new(
            ReputationExtensions(Arc::clone(base)),
        ))),
        Box::new(demarrage::ModuleDemarrage::new(verificateur.clone())),
        Box::new(acces_distance::ModuleAccesDistance::new(
            verificateur.clone(),
            Arc::new(catalogue_acces_distance(base)),
        )),
        Box::new(logiciels::ModuleLogiciels::new(verificateur.clone())),
        Box::new(comptes_locaux::ModuleComptes::new(systeme::source_comptes())),
        Box::new(fichiers_bureau::ModuleRaccourcis),
        Box::new(fichiers_bureau::ModuleTelechargements::new(verificateur)),
        Box::new(reglages::ModuleReglages),
    ]
}

/// Catalogue d'accès à distance tiré de la base signée ; repli sur le
/// catalogue embarqué de la crate si la base n'en contient aucun.
fn catalogue_acces_distance(base: &Base) -> acces_distance::Catalogue {
    let outils = base.acces_distance();
    if outils.is_empty() {
        return acces_distance::Catalogue::embarque();
    }
    acces_distance::Catalogue {
        version_format: acces_distance::catalogue::VERSION_FORMAT,
        revision: base.publie_le().to_string(),
        outils: outils
            .iter()
            .map(|o| acces_distance::catalogue::Outil {
                id: o.id.clone(),
                nom: o.nom.clone(),
                editeurs: o.editeurs.clone(),
                executables: o.executables.iter().map(|e| e.to_lowercase()).collect(),
                programmes: o.desinstallation.clone(),
                // Dans la base, les noms de services sont des préfixes.
                services: o.services.iter().map(|s| format!("{s}*")).collect(),
                integre_windows: o.systeme,
            })
            .collect(),
    }
}

/// Base utilisée pour une analyse, telle qu'affichée dans « Détails de
/// l'analyse ».
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InfoBase {
    /// 0 si aucune base n'est utilisable.
    pub revision: u64,
    /// Date de publication (AAAA-MM-JJ), vide si aucune base.
    pub publie_le: String,
    /// `embarquee`, `locale` ou `aucune`.
    pub origine: String,
    pub avertissements: Vec<Avertissement>,
}

impl InfoBase {
    pub fn depuis(chargee: &BaseChargee) -> Self {
        Self {
            revision: chargee.base.revision(),
            publie_le: chargee.base.publie_le().to_owned(),
            origine: chargee.origine.code().to_owned(),
            avertissements: chargee.avertissements.clone(),
        }
    }
}

/// Charge la base : copie locale sous `dossier_donnees` si elle est valide et
/// plus récente, sinon copie embarquée. Ne panique jamais.
pub fn charger(
    dossier_donnees: Option<&Path>,
    chemin_affiche: &dyn Fn(&Path) -> String,
) -> BaseChargee {
    let chargee = reputation::charger(dossier_donnees, chemin_affiche);
    tracing::info!(
        revision = chargee.base.revision(),
        origine = chargee.origine.code(),
        avertissements = chargee.avertissements.len(),
        "base de réputation"
    );
    if chargee.origine == Origine::Aucune {
        tracing::warn!("aucune base de réputation utilisable");
    }
    chargee
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn base_embarquee_branchee() {
        let chargee = charger(None, &|p| p.display().to_string());
        assert_eq!(chargee.origine, Origine::Embarquee);
        let info = InfoBase::depuis(&chargee);
        assert!(info.revision >= 1);
        assert_eq!(info.origine, "embarquee");
        let ids: Vec<String> = modules_avec(&chargee.base)
            .iter()
            .map(|m| m.id().to_owned())
            .collect();
        let attendus: Vec<String> = crate::modules().iter().map(|m| m.id().to_owned()).collect();
        assert_eq!(ids, attendus);
    }

    #[test]
    fn adaptateur_traduit_les_niveaux() {
        let charge = r#"{"versionFormat":1,"revision":2,"publieLe":"2026-12-11",
            "extensions":{"chromium":{
              "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa":{"niveau":"malveillante","source":"test"},
              "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb":{"niveau":"risquee","source":"test"},
              "cccccccccccccccccccccccccccccccc":{"niveau":"saine","source":"test"}},
              "firefox":{}},
            "accesDistance":[]}"#;
        let base = Arc::new(Base::depuis_json(charge).unwrap());
        let a = ReputationExtensions(base);
        assert_eq!(
            a.extension(Famille::Chromium, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            Some(Reputation::Malveillante {
                source: "test".into()
            })
        );
        assert_eq!(
            a.extension(Famille::Chromium, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
            Some(Reputation::Risquee {
                source: "test".into()
            })
        );
        assert_eq!(
            a.extension(Famille::Chromium, "cccccccccccccccccccccccccccccccc"),
            Some(Reputation::Connue)
        );
        assert_eq!(
            a.extension(Famille::Firefox, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            None
        );
    }
}
