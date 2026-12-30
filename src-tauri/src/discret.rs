//! Rappel discret : Windows lance Diwall à l'ouverture de session, au
//! déverrouillage et une fois par jour. Tout se décide ici, avant de créer
//! la moindre fenêtre : si la dernière analyse a moins de sept jours, ou si
//! l'analyse ne trouve rien de nouveau, Diwall se referme sans s'afficher.
//!
//! Aucun accès réseau : la base de réputation n'est pas mise à jour ici.

use std::collections::BTreeSet;

use historique::{Nature, RaisonNonCompare, gravite};
use noyau::{Annulation, CleElement};

use crate::commandes::rapport::maintenant_ms;
use crate::etat::Etat;
use crate::execution::Execution;
use crate::suivi::{ResultatAnalyse, Suivi};
use crate::travail::{EtatRappel, FrequenceRappel};

const JOUR_MS: f64 = 86_400_000.0;
/// Une analyse par semaine au plus.
const INTERVALLE_MS: f64 = 7.0 * JOUR_MS;

/// Faut-il analyser maintenant ? `derniere` : dernière analyse enregistrée,
/// quelle que soit la façon dont elle a été lancée. Une date dans le futur
/// (horloge reculée) ne bloque pas le rappel.
pub fn a_faire(r: &EtatRappel, derniere: Option<f64>, maintenant: f64) -> bool {
    let recente =
        derniere.is_some_and(|d| maintenant - d < INTERVALLE_MS && d - maintenant < JOUR_MS);
    let en_attente = r
        .pas_avant_unix_ms
        .is_some_and(|p| maintenant < p && p - maintenant <= INTERVALLE_MS);
    r.actif && r.frequence == FrequenceRappel::Discrete && !recente && !en_attente
}

/// Pourquoi la fenêtre s'ouvre ; `None` : rien à montrer. `reconnus` : tout
/// ce que l'utilisateur a un jour reconnu, même changé depuis.
pub fn a_montrer(r: &ResultatAnalyse, reconnus: &BTreeSet<CleElement>) -> Option<&'static str> {
    let ecart = match &r.suivi {
        Suivi::Ecart { ecart } => ecart,
        Suivi::PremiereAnalyse => return Some("première analyse"),
        Suivi::NonEnregistree | Suivi::Indisponible { .. } => return Some("analyse en échec"),
    };
    if ecart
        .modules_non_compares
        .iter()
        .any(|m| m.raison == RaisonNonCompare::EchecActuel)
    {
        return Some("lecture incomplète");
    }
    let approuves = r.tous_approuves();
    ecart
        .changements
        .iter()
        .any(|c| {
            let signale = gravite(c.verdict) > 0 && !approuves.contains(&c.cle);
            signale
                && match c.nature {
                    Nature::Ajout | Nature::NouvellementSignale => true,
                    // Déjà signalé et simplement mis à jour : l'utilisateur
                    // l'a déjà vu. Reconnu puis changé : il ne l'est plus.
                    Nature::Modification => {
                        c.verdict_precedent.map_or(0, gravite) < gravite(c.verdict)
                            || reconnus.contains(&c.cle)
                    }
                    Nature::Suppression => false,
                }
        })
        .then_some("élément à vérifier")
}

/// Analyse si c'est le moment. Renvoie vrai s'il faut ouvrir la fenêtre :
/// `etat` porte alors le résultat, que l'interface affiche tel quel.
pub fn executer(etat: &Etat, version: String) -> Option<&'static str> {
    let (travail, h) = (etat.travail.as_ref()?, etat.historique.as_ref()?);
    let derniere = h.resume().ok().and_then(|r| r.derniere_unix_ms);
    if !a_faire(&travail.rappel(), derniere, maintenant_ms()) {
        return None;
    }
    // PC éteint pendant l'analyse : on retente le lendemain, pas à chaque
    // déverrouillage. Si même cela ne s'écrit pas, on ne lance rien en
    // boucle : l'utilisateur est prévenu par la fenêtre.
    let reporter = |delai: f64| {
        travail.definir_rappel(&EtatRappel {
            pas_avant_unix_ms: Some(maintenant_ms() + delai),
            ..travail.rappel()
        })
    };
    if reporter(JOUR_MS).is_err() {
        return Some("dossier de données en lecture seule");
    }
    let execution = Execution::depuis(etat, version);
    // Fil à part : les bibliothèques Windows appelées ne doivent rien régler
    // sur le fil principal, qui créera peut-être la fenêtre.
    let fini =
        std::thread::spawn(move || execution.lancer(Annulation::new(), false, &|_| {})).join();
    let _ = reporter(INTERVALLE_MS);
    let Ok((resultat, depot)) = fini else {
        return Some("analyse en échec");
    };
    let reconnus = etat
        .approbations
        .as_ref()
        .and_then(|a| a.lister().ok())
        .map(|(l, _)| l.into_iter().map(|a| a.cle).collect())
        .unwrap_or_default();
    let raison = a_montrer(&resultat, &reconnus);
    if let Ok(mut d) = etat.dernier_resultat.lock() {
        *d = Some(resultat);
    }
    if let Ok(mut d) = etat.dernier_depot.lock() {
        *d = depot;
    }
    raison
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use historique::{Changement, Ecart, ModuleNonCompare};
    use noyau::{Genre, Rapport, VERSION_FORMAT, Verdict};

    const T: f64 = 1_800_000_000_000.0;

    fn actif() -> EtatRappel {
        EtatRappel {
            actif: true,
            frequence: FrequenceRappel::Discrete,
            ..Default::default()
        }
    }

    #[test]
    fn une_analyse_par_semaine_au_plus() {
        let r = actif();
        assert!(a_faire(&r, None, T));
        assert!(!a_faire(&r, Some(T - 6.9 * JOUR_MS), T));
        assert!(a_faire(&r, Some(T - 7.0 * JOUR_MS), T));
        // Horloge reculée d'un an : l'ancienne date ne bloque rien.
        assert!(a_faire(&r, Some(T + 365.0 * JOUR_MS), T));
        for inactif in [
            EtatRappel::default(),
            EtatRappel {
                frequence: FrequenceRappel::Hebdomadaire,
                ..actif()
            },
        ] {
            assert!(!a_faire(&inactif, None, T));
        }
    }

    #[test]
    fn pas_de_nouvel_essai_a_chaque_deverrouillage() {
        let r = |p: f64| EtatRappel {
            pas_avant_unix_ms: Some(p),
            ..actif()
        };
        assert!(!a_faire(&r(T + 1.0), None, T));
        assert!(a_faire(&r(T), None, T));
        assert!(a_faire(&r(T + 30.0 * JOUR_MS), None, T));
    }

    fn changement(nature: Nature, avant: Option<Verdict>, verdict: Verdict) -> Changement {
        Changement {
            module: "logiciels".into(),
            cle: CleElement::nouvelle(Genre::ProgrammeInstalle, &["x"]),
            genre: Genre::ProgrammeInstalle,
            parent: None,
            libelle: "X".into(),
            nature,
            verdict,
            verdict_precedent: avant,
            attributs: Vec::new(),
            incertain: false,
        }
    }

    fn resultat(suivi: Suivi) -> ResultatAnalyse {
        ResultatAnalyse {
            rapport: Rapport {
                version_format: VERSION_FORMAT,
                debut_unix_ms: T,
                duree_ms: 0,
                modules: Vec::new(),
            },
            suivi,
            avis: Vec::new(),
            reputation: crate::reputation::InfoBase {
                revision: 1,
                publie_le: "2026-12-11".into(),
                origine: "embarquee".into(),
                avertissements: Vec::new(),
            },
            retraits: Default::default(),
            approuves: Vec::new(),
            approuves_referentiel: Vec::new(),
        }
    }

    fn ecart(changements: Vec<Changement>) -> Suivi {
        Suivi::Ecart {
            ecart: Ecart {
                precedent_unix_ms: 0.0,
                actuel_unix_ms: T,
                changements,
                modules_non_compares: Vec::new(),
            },
        }
    }

    fn montre(c: Changement) -> bool {
        a_montrer(&resultat(ecart(vec![c])), &BTreeSet::new()).is_some()
    }

    #[test]
    fn fenetre_seulement_s_il_y_a_du_nouveau_a_verifier() {
        use Nature::*;
        use Verdict::*;
        assert_eq!(a_montrer(&resultat(ecart(vec![])), &BTreeSet::new()), None);
        assert!(montre(changement(Ajout, None, AVerifier)));
        assert!(montre(changement(Ajout, None, ARetirer)));
        assert!(montre(changement(NouvellementSignale, Some(Ok), AVerifier)));
        assert!(montre(changement(Modification, Some(Ok), AVerifier)));
        assert!(montre(changement(Modification, Some(AVerifier), ARetirer)));
        // Sans danger, déjà signalé, ou parti.
        assert!(!montre(changement(Ajout, None, Ok)));
        assert!(!montre(changement(Ajout, None, NonEvalue)));
        assert!(!montre(changement(
            Modification,
            Some(AVerifier),
            AVerifier
        )));
        assert!(!montre(changement(Suppression, Some(ARetirer), ARetirer)));
    }

    #[test]
    fn element_reconnu() {
        let c = changement(
            Nature::Modification,
            Some(Verdict::AVerifier),
            Verdict::AVerifier,
        );
        let reconnus = BTreeSet::from([c.cle.clone()]);
        // Changé depuis : il est de nouveau à vérifier.
        assert!(a_montrer(&resultat(ecart(vec![c.clone()])), &reconnus).is_some());
        // Toujours couvert (référentiel commun) : rien à montrer.
        let r = ResultatAnalyse {
            approuves_referentiel: vec![c.cle.clone()],
            ..resultat(ecart(vec![c]))
        };
        assert_eq!(a_montrer(&r, &reconnus), None);
    }

    #[test]
    fn echec_toujours_montre() {
        let vide = BTreeSet::new();
        assert!(a_montrer(&resultat(Suivi::Indisponible { detail: "x".into() }), &vide).is_some());
        assert!(a_montrer(&resultat(Suivi::PremiereAnalyse), &vide).is_some());
        let mut e = resultat(ecart(vec![]));
        if let Suivi::Ecart { ecart } = &mut e.suivi {
            ecart.modules_non_compares.push(ModuleNonCompare {
                module: "comptes".into(),
                raison: RaisonNonCompare::EchecActuel,
            });
        }
        assert!(a_montrer(&e, &vide).is_some());
    }
}
