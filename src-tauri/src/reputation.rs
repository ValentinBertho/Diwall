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

use ecriture::journal::{EtatAction, Journal};
use ecriture::{GenreAction, ValeurRegistre};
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
            Niveau::Risquee if entree.sans_raison => Reputation::SansRaison {
                source: entree.source.clone(),
            },
            Niveau::Risquee => Reputation::Risquee {
                source: entree.source.clone(),
                raison: entree.raison.map(reputation::Raison::code),
            },
            Niveau::Saine => Reputation::Connue,
        })
    }
}

/// Modules d'analyse, dans l'ordre d'affichage, branchés sur `base`.
/// `journal` : sauvegardes des actions, pour ne pas signaler à
/// l'utilisateur les blocages que Diwall a écrits à sa demande.
pub fn modules_avec(base: &Arc<Base>, journal: Option<&Journal>) -> Vec<Box<dyn Module>> {
    let blocages = journal.map(blocages_en_vigueur).unwrap_or_default();
    // Plusieurs modules regardent les mêmes fichiers (Téléchargements,
    // services) : chaque signature n'est calculée qu'une fois par analyse.
    let verificateur: Arc<dyn noyau::Verificateur> = Arc::new(noyau::VerificateurCache::new(
        systeme::verificateur_systeme(),
    ));
    let mut version = version_windows::ModuleVersionWindows::default();
    if let Some(table) = base.cycle_de_vie() {
        version = version.avec_table(table.to_string());
    }
    let mut demarrage = demarrage::ModuleDemarrage::new(verificateur.clone());
    if let Some(planificateur) = systeme::source_taches() {
        demarrage = demarrage.avec_planificateur(planificateur);
    }
    vec![
        Box::new(version),
        Box::new(extensions::ModuleExtensions::avec_reputation(Arc::new(
            ReputationExtensions(Arc::clone(base)),
        ))),
        Box::new(demarrage),
        Box::new(acces_distance::ModuleAccesDistance::new(
            verificateur.clone(),
            Arc::new(catalogue_acces_distance(base)),
        )),
        Box::new(logiciels::ModuleLogiciels::new(verificateur.clone())),
        Box::new(comptes_locaux::ModuleComptes::new(systeme::source_comptes())),
        Box::new(fichiers_bureau::ModuleRaccourcis),
        Box::new(fichiers_bureau::ModuleTelechargements::new(verificateur)),
        Box::new(reglages::ModuleReglages::default().avec_blocages(blocages)),
    ]
}

/// (clé de registre, identifiant d'extension) des blocages appliqués et non
/// annulés.
fn blocages_en_vigueur(journal: &Journal) -> Vec<(String, String)> {
    journal
        .lister()
        .into_iter()
        .filter(|a| {
            a.etat == EtatAction::Appliquee && a.plan.genre == GenreAction::BloquerExtension
        })
        .flat_map(|a| a.plan.operations)
        .filter_map(|o| match o.apres {
            Some(ValeurRegistre::Texte(id)) => Some((o.cle.chemin().to_owned(), id)),
            _ => None,
        })
        .collect()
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
                signataire_suffit: o.signataire_suffit,
                executables: o.executables.iter().map(|e| e.to_lowercase()).collect(),
                programmes: o.desinstallation.clone(),
                // Dans la base, les noms de services sont des préfixes.
                services: o.services.iter().map(|s| format!("{s}*")).collect(),
                integre_windows: o.systeme,
                a_verifier: false,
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
    use std::time::{Duration, SystemTime};

    use noyau::{Annulation, Contexte, Environnement, RegistreMemoire, Ruche, Verdict};

    use super::*;

    #[test]
    fn base_embarquee_branchee() {
        let chargee = charger(None, &|p| p.display().to_string());
        assert_eq!(chargee.origine, Origine::Embarquee);
        let info = InfoBase::depuis(&chargee);
        assert!(info.revision >= 1);
        assert_eq!(info.origine, "embarquee");
        let ids: Vec<String> = modules_avec(&chargee.base, None)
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
              "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb":{"niveau":"risquee","source":"test","raison":"espion"},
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
                source: "test".into(),
                raison: Some("espion"),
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
    fn contexte(racine: &Path, registre: RegistreMemoire) -> Contexte {
        Contexte {
            env: Environnement::sous_racine(racine, Arc::new(registre)),
            annulation: Annulation::new(),
        }
    }

    fn ecrire(chemin: &Path) {
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        std::fs::write(chemin, b"MZ").unwrap();
    }

    /// Base telle que la publication l'écrit à partir du catalogue.
    fn base_du_catalogue() -> Arc<Base> {
        let catalogue: serde_json::Value = serde_json::from_str(include_str!(
            "../../crates/acces_distance/src/catalogue.json"
        ))
        .unwrap();
        let outils: Vec<serde_json::Value> = catalogue["outils"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| {
                serde_json::json!({"id": o["id"], "nom": o["nom"], "executables": o["executables"],
                    "editeurs": o["editeurs"].as_array().cloned().unwrap_or_default(),
                    "signataireSuffit": o["signataireSuffit"] == true})
            })
            .collect();
        let charge = serde_json::json!({"versionFormat": 1, "revision": 2,
            "publieLe": "2026-12-30", "extensions": {"chromium": {}, "firefox": {}},
            "accesDistance": outils});
        Arc::new(Base::depuis_json(&charge.to_string()).unwrap())
    }

    #[test]
    fn outils_de_prise_en_main_reconnus() {
        let modules = modules_avec(&base_du_catalogue(), None);
        let module = modules.iter().find(|m| m.id() == "accesDistance").unwrap();
        for nom in [
            "AnyDesk.exe",
            "AnyDesk (1).exe",
            "Supremo.exe",
            "AA_v3.exe",
            "AeroAdmin.exe",
            "RustDesk.exe",
            "TeamViewerQS.exe",
            "HopToDesk.exe",
            "Support-LogMeInRescue.exe",
            "ZA_Connect.exe",
            "getscreen.exe",
            "iperiusremote.exe",
            "dwagent.exe",
        ] {
            let dossier = tempfile::tempdir().unwrap();
            let racine = dossier.path().join("poste");
            ecrire(&racine.join("Downloads").join(nom));
            let sortie = module
                .analyser(&contexte(&racine, RegistreMemoire::new()))
                .unwrap();
            assert!(!sortie.elements.is_empty(), "{nom} non reconnu");
        }
    }

    /// Un service qui passe par `cmd` ou PowerShell n'est pas rangé parmi
    /// ceux de Windows.
    #[test]
    fn service_qui_lance_un_relais_reste_visible() {
        let dossier = tempfile::tempdir().unwrap();
        let racine = dossier.path().join("poste");
        ecrire(&racine.join("Windows/System32/cmd.exe"));
        ecrire(&racine.join("Windows/System32/WindowsPowerShell/v1.0/powershell.exe"));
        let mut registre = RegistreMemoire::new();
        for (nom, image) in [
            (
                "RelaisCmd",
                r"%SystemRoot%\System32\cmd.exe /c powershell -enc SQBFAFgA",
            ),
            (
                "RelaisPowershell",
                r"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe -enc SQBFAFgA",
            ),
        ] {
            let cle = format!(r"SYSTEM\CurrentControlSet\Services\{nom}");
            registre = registre
                .avec_valeur(Ruche::Machine, &cle, "ImagePath", image)
                .avec_entier(Ruche::Machine, &cle, "Type", 0x10)
                .avec_entier(Ruche::Machine, &cle, "Start", 2);
        }
        let ctx = contexte(&racine, registre);
        let modules = modules_avec(&base_du_catalogue(), None);
        let module = modules.iter().find(|m| m.id() == "logiciels").unwrap();
        assert_eq!(module.analyser(&ctx).unwrap().elements.len(), 2);
    }

    /// Blocage posé par Diwall : non signalé tant qu'il est en vigueur,
    /// d'après la sauvegarde de l'action.
    #[test]
    fn blocage_pose_par_diwall_non_signale() {
        let dossier = tempfile::tempdir().unwrap();
        let id = "abcdefghijklmnopabcdefghijklmnop";
        let nav = ecriture::NavigateurBlocage::depuis_id("chrome").unwrap();
        let plan = ecriture::plan::bloquer_extension("x", "Ext", nav, id, &[]).unwrap();
        let nom = plan.revue()[0].nom.clone();
        let journal = Journal::new(dossier.path().join("donnees"));
        let mut action = journal.preparer(plan, 1).unwrap();
        let registre =
            RegistreMemoire::new().avec_valeur(Ruche::Machine, nav.cle().chemin(), &nom, id);
        let ctx = contexte(dossier.path(), registre);
        let verdict = || {
            let modules = modules_avec(&base_du_catalogue(), Some(&journal));
            let module = modules.iter().find(|m| m.id() == "reglages").unwrap();
            let sortie = module.analyser(&ctx).unwrap();
            sortie
                .elements
                .iter()
                .find(|e| e.cle.as_str() == "reglage:strategiesNavigateurs")
                .unwrap()
                .verdict
        };
        assert_eq!(verdict(), Verdict::AVerifier);
        action.etat = EtatAction::Appliquee;
        journal.enregistrer(&action).unwrap();
        assert_ne!(verdict(), Verdict::AVerifier);
        action.etat = EtatAction::Annulee;
        journal.enregistrer(&action).unwrap();
        assert_eq!(verdict(), Verdict::AVerifier);
    }

    /// Un fichier de plus de 30 jours n'est plus relevé : il n'est pas
    /// « supprimé » pour autant.
    #[test]
    fn telechargement_de_plus_de_30_jours_non_supprime() {
        let dossier = tempfile::tempdir().unwrap();
        let racine = dossier.path().join("poste");
        ecrire(&racine.join("Downloads/installateur.exe"));
        let ctx = contexte(&racine, RegistreMemoire::new());
        let dans = |jours: u64| {
            let module =
                fichiers_bureau::ModuleTelechargements::new(systeme::verificateur_systeme())
                    .avec_reglages(fichiers_bureau::telechargements::Reglages {
                        maintenant: Some(SystemTime::now() + Duration::from_secs(jours * 86_400)),
                        ..Default::default()
                    });
            noyau::analyser(&[Box::new(module) as Box<dyn Module>], &ctx, &|_| {})
        };
        let (avant, apres) = (dans(5), dans(35));
        assert_eq!(avant.modules[0].elements.len(), 1);
        assert!(historique::comparer(&avant, &apres).changements.is_empty());
    }
}
