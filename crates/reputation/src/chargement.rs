//! Choix de la base à utiliser : copie embarquée ou copie locale.
//!
//! La copie locale (`<données>\reputation\base.json`) n'est lue que si elle
//! existe ; c'est là que la mise à jour en ligne (VIG-61) la déposera. Elle
//! n'est retenue que si elle est valide **et** plus récente que la copie
//! embarquée : une base locale périmée (exe mis à jour depuis) est ignorée
//! sans avertissement, une base locale inutilisable l'est avec un
//! avertissement.

use std::path::Path;
use std::sync::Arc;

use noyau::Avertissement;

use crate::enveloppe::{CLES_DE_CONFIANCE, ErreurBase, TAILLE_MAX, ouvrir};
use crate::modele::Base;
use crate::{DOSSIER_LOCAL, NOM_FICHIER};

/// Copie embarquée, signée (voir `donnees/README.md`).
const EMBARQUEE: &[u8] = include_bytes!("../donnees/base.json");

/// Octets de la copie embarquée (pour comparer une base téléchargée à la
/// base en service, VIG-61).
pub fn copie_embarquee() -> &'static [u8] {
    EMBARQUEE
}

/// Codes d'avertissement (contrat avec l'interface : `avertissement.<code>`).
pub mod codes {
    /// Copie locale présente mais illisible (droits, verrou…).
    pub const LOCALE_ILLISIBLE: &str = "baseReputationIllisible";
    /// Copie locale lue mais refusée (signature, format, contenu).
    pub const LOCALE_INVALIDE: &str = "baseReputationInvalide";
    /// Copie embarquée refusée : ne devrait jamais arriver (testé).
    pub const EMBARQUEE_INVALIDE: &str = "baseReputationEmbarqueeInvalide";
}

/// D'où vient la base retenue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origine {
    Embarquee,
    Locale,
    /// Aucune base valide : base vide, verdicts sur les permissions seules.
    Aucune,
}

impl Origine {
    pub fn code(self) -> &'static str {
        match self {
            Origine::Embarquee => "embarquee",
            Origine::Locale => "locale",
            Origine::Aucune => "aucune",
        }
    }
}

#[derive(Debug, Clone)]
pub struct BaseChargee {
    pub base: Arc<Base>,
    pub origine: Origine,
    pub avertissements: Vec<Avertissement>,
}

/// Charge la base avec les clés de confiance et la copie embarquée de
/// l'exe. `dossier_donnees` : `%LOCALAPPDATA%\Diwall` (ou `None` s'il est
/// introuvable). `chemin_affiche` masque les dossiers de l'utilisateur dans
/// les avertissements.
pub fn charger(
    dossier_donnees: Option<&Path>,
    chemin_affiche: &dyn Fn(&Path) -> String,
) -> BaseChargee {
    charger_avec(
        EMBARQUEE,
        CLES_DE_CONFIANCE,
        dossier_donnees,
        chemin_affiche,
    )
}

fn lire_locale(chemin: &Path) -> Result<Option<Vec<u8>>, String> {
    use std::io::Read;
    let fichier = match std::fs::File::open(chemin) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };
    let mut octets = Vec::new();
    // Lecture bornée : un fichier aberrant ne doit pas saturer la mémoire.
    let limite = u64::try_from(TAILLE_MAX)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    fichier
        .take(limite)
        .read_to_end(&mut octets)
        .map_err(|e| e.to_string())?;
    Ok(Some(octets))
}

/// Variante injectable (tests) : copie embarquée et clés fournies.
pub fn charger_avec(
    embarquee: &[u8],
    cles: &[[u8; 32]],
    dossier_donnees: Option<&Path>,
    chemin_affiche: &dyn Fn(&Path) -> String,
) -> BaseChargee {
    let mut avertissements = Vec::new();
    let (mut base, mut origine) = match ouvrir(embarquee, cles) {
        Ok(b) => (b, Origine::Embarquee),
        Err(e) => {
            tracing::error!(erreur = %e, "copie embarquée de la base de réputation refusée");
            avertissements.push(Avertissement::new(
                codes::EMBARQUEE_INVALIDE,
                None,
                e.to_string(),
            ));
            (Base::vide(), Origine::Aucune)
        }
    };

    if let Some(dossier) = dossier_donnees {
        let chemin = dossier.join(DOSSIER_LOCAL).join(NOM_FICHIER);
        let affiche = || Some(chemin_affiche(&chemin));
        match lire_locale(&chemin) {
            Ok(None) => {}
            Err(e) => {
                avertissements.push(Avertissement::new(codes::LOCALE_ILLISIBLE, affiche(), e))
            }
            Ok(Some(octets)) => match ouvrir(&octets, cles) {
                Ok(locale) if locale.revision() > base.revision() => {
                    base = locale;
                    origine = Origine::Locale;
                }
                Ok(locale) => {
                    tracing::info!(
                        locale = locale.revision(),
                        retenue = base.revision(),
                        "copie locale de la base plus ancienne : ignorée"
                    );
                }
                Err(e) => {
                    let detail = match &e {
                        ErreurBase::FormatRecent(_) | ErreurBase::EnveloppeRecente(_) => {
                            format!("{e} (mettez Diwall à jour)")
                        }
                        _ => e.to_string(),
                    };
                    tracing::warn!(erreur = %e, "copie locale de la base refusée");
                    avertissements.push(Avertissement::new(
                        codes::LOCALE_INVALIDE,
                        affiche(),
                        detail,
                    ));
                }
            },
        }
    }

    tracing::info!(
        revision = base.revision(),
        origine = origine.code(),
        "base de réputation chargée"
    );
    BaseChargee {
        base: Arc::new(base),
        origine,
        avertissements,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::modele::{FamilleNavigateur, Niveau};

    #[test]
    fn copie_embarquee_valide() {
        let b = ouvrir(EMBARQUEE, CLES_DE_CONFIANCE).unwrap();
        // La copie embarquée est signée par la clé de production.
        let enveloppe: serde_json::Value = serde_json::from_slice(EMBARQUEE).unwrap();
        assert_eq!(enveloppe["cle"], "49b49cc2677ca711");
        assert!(b.revision() >= 1);
        // La liste des extensions est calculée par la publication
        // (docs/base-reputation.md) ; son contenu n'est pas figé ici. Garde-fou :
        // une extension très répandue n'y figure jamais comme « malveillante »
        // sans relecture (reputation/vigilance.json, contrôlé par la collecte).
        for id in [
            "cjpalhdlnbpafiamejdnhcphjbkeiagm",
            "nngceckbapebfimnlniiiahkandclblb",
        ] {
            assert!(
                b.extension(FamilleNavigateur::Chromium, id)
                    .is_none_or(|e| !matches!(e.niveau, Niveau::Malveillante)),
                "{id} classée malveillante"
            );
        }
        assert!(!b.acces_distance().is_empty());
        assert!(b.cycle_de_vie().is_some());
    }

    #[test]
    fn sans_dossier_local() {
        let c = charger(None, &|p| p.display().to_string());
        assert_eq!(c.origine, Origine::Embarquee);
        assert!(c.avertissements.is_empty());
    }
}
