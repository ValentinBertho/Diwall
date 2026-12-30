//! Une analyse complète, sans Tauri : appelée par la commande `analyser` et
//! par l'analyse discrète, qui n'a pas encore de fenêtre.

use std::path::PathBuf;

use historique::Historique;
use historique::approbations::Approbations;
use noyau::{Annulation, Contexte, Progression};

use crate::commandes::rapport::{SourcesRapport, maintenant_ms};
use crate::etat::Etat;
use crate::parc::DepotVue;
use crate::suivi::{ResultatAnalyse, suivre, verifier_retraits};
use crate::travail::Travail;

/// Ce dont l'analyse a besoin, extrait de l'état pour servir dans un autre
/// fil.
pub struct Execution {
    historique: Option<Historique>,
    travail: Option<Travail>,
    approbations: Option<Approbations>,
    journal: Option<ecriture::journal::Journal>,
    dossier_donnees: Option<PathBuf>,
    sources: SourcesRapport,
}

impl Execution {
    pub fn depuis(etat: &Etat, version: String) -> Self {
        // Conservation choisie par l'utilisateur (cahier 1.4).
        let conservation = etat
            .travail
            .as_ref()
            .map(|t| t.preferences().conservation)
            .unwrap_or(24);
        Self {
            historique: etat
                .historique
                .clone()
                .map(|h| h.avec_conservation(conservation as usize)),
            travail: etat.travail.clone(),
            approbations: etat.approbations.clone(),
            journal: etat.journal.clone(),
            dossier_donnees: etat.dossier_donnees.clone(),
            sources: SourcesRapport::depuis(etat, version),
        }
    }

    /// Analyse, enregistre, compare. Seules écritures : notre propre dossier
    /// de données et, s'il est réglé, le dossier du parc. Sans
    /// `confirmer_retraits`, les retraits demandés restent en attente : leur
    /// confirmation doit être vue par l'utilisateur.
    pub fn lancer(
        &self,
        annulation: Annulation,
        confirmer_retraits: bool,
        progression: &(dyn Fn(Progression) + Sync),
    ) -> (ResultatAnalyse, Option<DepotVue>) {
        let ctx = Contexte {
            env: systeme::environnement_systeme(),
            annulation,
        };
        let travail = self.travail.as_ref();
        let base = crate::reputation::charger(self.dossier_donnees.as_deref(), &|p| {
            ctx.env.chemin_affiche(p)
        });
        let modules = crate::reputation::modules_avec(&base.base, self.journal.as_ref());
        let rapport = noyau::analyser(&modules, &ctx, &progression);
        let retraits = verifier_retraits(travail.filter(|_| confirmer_retraits), &rapport);
        let mut resultat = ResultatAnalyse {
            retraits,
            ..suivre(
                self.historique.as_ref(),
                self.approbations.as_ref(),
                rapport,
                crate::reputation::InfoBase::depuis(&base),
            )
        };
        // Cahier 3.4 : référentiel commun, s'il est confirmé sur ce poste.
        resultat.appliquer_referentiel(crate::parc::referentiel_actif(travail).as_ref());
        // Cahier 3.3 : dépôt dans le dossier du parc, si demandé.
        let depot =
            crate::parc::deposer_apres_analyse(travail, &self.sources, &resultat, maintenant_ms());
        (resultat, depot)
    }
}
