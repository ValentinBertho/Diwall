//! Télécharger, vérifier, comparer, écrire.

use std::path::Path;

use noyau::Annulation;
use reputation::{CLES_DE_CONFIANCE, DOSSIER_LOCAL, NOM_FICHIER};
use store::{CheminRelatif, Store};

use crate::transport::{Transport, echanger};
use crate::url::Url;
use crate::{Erreur, Reglages};

/// Ce qu'a donné une mise à jour réussie.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Issue {
    /// La base publiée n'est pas plus récente que celle en service : rien
    /// n'est écrit (cas normal).
    DejaAJour { revision: u64 },
    /// Base plus récente écrite ; elle servira dès l'analyse suivante.
    MiseAJour {
        ancienne: u64,
        nouvelle: u64,
        /// Date de publication (AAAA-MM-JJ, vérifiée par `reputation`).
        publie_le: String,
    },
}

/// Mise à jour réelle : adresse donnée (en pratique [`crate::URL_BASE`]),
/// clés de confiance et copie embarquée de l'exe.
pub fn mettre_a_jour(
    transport: &dyn Transport,
    url: &str,
    reglages: &Reglages,
    annulation: &Annulation,
    dossier_donnees: &Path,
) -> Result<Issue, Erreur> {
    mettre_a_jour_avec(
        transport,
        url,
        reglages,
        annulation,
        dossier_donnees,
        reputation::copie_embarquee(),
        CLES_DE_CONFIANCE,
    )
}

/// Variante injectable (tests) : copie embarquée et clés fournies.
pub fn mettre_a_jour_avec(
    transport: &dyn Transport,
    url: &str,
    reglages: &Reglages,
    annulation: &Annulation,
    dossier_donnees: &Path,
    embarquee: &[u8],
    cles: &[[u8; 32]],
) -> Result<Issue, Erreur> {
    let url = Url::analyser(url)?;
    tracing::info!("mise à jour de la base de réputation : téléchargement");
    let octets = echanger(transport, &url, reglages, annulation)?;

    // Exactement la vérification de la copie locale : enveloppe, clé de
    // confiance, signature, format, contenu.
    let recue = reputation::ouvrir(&octets, cles).map_err(|e| {
        tracing::warn!(erreur = %e, "base téléchargée refusée");
        Erreur::Base(e)
    })?;

    // Révision monotone : jamais de retour vers une base signée plus
    // ancienne (rejeu), y compris par rapport à la copie locale actuelle.
    let en_service =
        reputation::charger_avec(embarquee, cles, Some(dossier_donnees), &|_| String::new())
            .base
            .revision();
    if recue.revision() <= en_service {
        tracing::info!(
            publiee = recue.revision(),
            en_service,
            "base de réputation déjà à jour"
        );
        return Ok(Issue::DejaAJour {
            revision: en_service,
        });
    }

    // Dernière occasion d'annuler : après, l'écriture va jusqu'au bout.
    if annulation.est_annulee() {
        return Err(Erreur::Annulee);
    }
    let chemin = CheminRelatif::new(DOSSIER_LOCAL)
        .and_then(|d| d.joindre(NOM_FICHIER))
        .map_err(|e| Erreur::Ecriture(e.to_string()))?;
    Store::new(dossier_donnees)
        .ecrire(&chemin, &octets)
        .map_err(|e| Erreur::Ecriture(e.to_string()))?;
    tracing::info!(
        ancienne = en_service,
        nouvelle = recue.revision(),
        "base de réputation mise à jour"
    );
    Ok(Issue::MiseAJour {
        ancienne: en_service,
        nouvelle: recue.revision(),
        publie_le: recue.publie_le().to_owned(),
    })
}
