//! Exécutables récents du dossier Téléchargements (cahier, lot 2.4).
//!
//! Une arnaque au faux support ou un faux logiciel passe presque toujours
//! par un `.exe` ou un `.msi` téléchargé. Seuls les fichiers récents (30
//! jours par défaut) du dossier lui-même sont lus : c'est là que le
//! navigateur les dépose, et un vieil installateur oublié n'apprend rien.
//! Un fichier non signé ou à la signature invalide est « À vérifier » ; un
//! nouveau fichier signé apparaît seulement dans Changements (cahier, D6).

use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use noyau::{
    CleElement, Contexte, Element, ErreurModule, Genre, Module, Motif, SortieModule, Valeur,
    Verdict, signature::EtatSignature, signature::Verificateur,
};

pub const ID_MODULE: &str = "telechargements";

pub mod attr {
    pub const CHEMIN: &str = "chemin";
    pub const SIGNATURE: &str = "signature";
    pub const EDITEUR: &str = "editeur";
    pub const EDITEUR_DECLARE: &str = "editeurDeclare";
    pub const DATE: &str = "dateFichier";
    /// Taille en kio, arrondie au-dessus.
    pub const TAILLE: &str = "tailleKo";
}

pub mod motifs {
    pub const NON_SIGNE: &str = "telechargementNonSigne";
    pub const SIGNATURE_INVALIDE: &str = "telechargementSignatureInvalide";
}

const EXTENSIONS: &[&str] = &["exe", "msi"];

/// Constantes ajustables par les tests.
#[derive(Debug, Clone)]
pub struct Reglages {
    /// Âge maximal d'un fichier listé.
    pub age_max: Duration,
    /// Nombre maximal de fichiers examinés dans le dossier.
    pub fichiers_max: usize,
    /// Instant de référence ; `None` = maintenant.
    pub maintenant: Option<SystemTime>,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            age_max: Duration::from_secs(30 * 86_400),
            fichiers_max: 5_000,
            maintenant: None,
        }
    }
}

pub struct ModuleTelechargements {
    verificateur: Arc<dyn Verificateur>,
    reglages: Reglages,
}

impl std::fmt::Debug for ModuleTelechargements {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModuleTelechargements")
            .field("reglages", &self.reglages)
            .finish_non_exhaustive()
    }
}

impl ModuleTelechargements {
    pub fn new(verificateur: Arc<dyn Verificateur>) -> Self {
        Self {
            verificateur,
            reglages: Reglages::default(),
        }
    }

    pub fn avec_reglages(mut self, reglages: Reglages) -> Self {
        self.reglages = reglages;
        self
    }

    fn decrire(&self, fichier: &Path, modifie: SystemTime, taille: u64, ctx: &Contexte) -> Element {
        let nom = fichier
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let cle = CleElement::nouvelle(Genre::FichierTelecharge, &[&nom.to_lowercase()]);
        let info = self.verificateur.verifier(fichier);
        let secondes = modifie
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut e = Element::nouveau(cle, Genre::FichierTelecharge, nom)
            .attribut(attr::CHEMIN, ctx.env.chemin_affiche(fichier))
            .attribut_suivi(attr::SIGNATURE, info.signature.code())
            .attribut_suivi(
                attr::EDITEUR,
                info.signataire
                    .clone()
                    .map(Valeur::Texte)
                    .unwrap_or(Valeur::Inconnu),
            )
            .attribut(
                attr::EDITEUR_DECLARE,
                info.editeur_declare
                    .clone()
                    .map(Valeur::Texte)
                    .unwrap_or(Valeur::Inconnu),
            )
            .attribut(attr::DATE, crate::date_iso(secondes))
            .attribut(
                attr::TAILLE,
                Valeur::Entier(i64::try_from(taille.div_ceil(1024)).unwrap_or(i64::MAX)),
            );
        let (verdict, motif) = match info.signature {
            EtatSignature::Valide => (Verdict::Ok, None),
            EtatSignature::NonSigne => (Verdict::AVerifier, Some(motifs::NON_SIGNE)),
            EtatSignature::Invalide => (Verdict::AVerifier, Some(motifs::SIGNATURE_INVALIDE)),
            EtatSignature::Inconnue => (Verdict::NonEvalue, None),
        };
        e.verdict = verdict;
        // Diwall n'est pas encore signé : il ne doit pas inviter à se
        // supprimer lui-même.
        if verdict != Verdict::Ok && ctx.env.est_diwall(fichier) {
            e.verdict = Verdict::Ok;
            e.motifs.push(Motif {
                code: noyau::codes::DIWALL.to_owned(),
                source: None,
            });
            return e;
        }
        if let Some(code) = motif {
            e.motifs.push(Motif {
                code: code.to_owned(),
                // Éditeur que le fichier prétend avoir : utile pour
                // reconnaître une imitation (« AnyDesk Software »…).
                source: info.editeur_declare,
            });
        }
        e
    }
}

impl Module for ModuleTelechargements {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let mut sortie = SortieModule::default();
        let mut avert = Vec::new();
        let maintenant = self.reglages.maintenant.unwrap_or_else(SystemTime::now);
        let dossier = crate::dossier_utilisateur(
            &ctx.env,
            "{374DE290-123F-4565-9164-39C4925E467B}",
            "Downloads",
            &mut avert,
        );
        let liste = dossier
            .as_deref()
            .and_then(|d| crate::fichiers(d, 1, self.reglages.fichiers_max, &ctx.env, &mut avert))
            .unwrap_or_default();
        for fichier in liste {
            if ctx.annulation.est_annulee() {
                break;
            }
            let executable = fichier
                .extension()
                .and_then(|x| x.to_str())
                .is_some_and(|x| EXTENSIONS.iter().any(|e| x.eq_ignore_ascii_case(e)));
            if !executable {
                continue;
            }
            let Ok(meta) = std::fs::metadata(&fichier) else {
                continue;
            };
            let Ok(modifie) = meta.modified() else {
                continue;
            };
            // Un fichier daté du futur (horloge, copie) compte comme récent.
            let age = maintenant.duration_since(modifie).unwrap_or_default();
            if age > self.reglages.age_max {
                continue;
            }
            sortie
                .elements
                .push(self.decrire(&fichier, modifie, meta.len(), ctx));
        }
        tracing::info!(fichiers = sortie.elements.len(), "téléchargements analysés");
        sortie.avertissements = avert;
        Ok(sortie)
    }
}
