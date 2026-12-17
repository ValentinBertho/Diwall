//! Logique des actions qui modifient le système (VIG-23, VIG-15), sans
//! Tauri : construction du plan à partir du dernier rapport, application
//! (directe en HKCU, par le processus élevé en HKLM), sauvegarde et
//! annulation. Les commandes de `commandes::actions` ne font qu'appeler ces
//! fonctions avec les vraies implémentations.

use ecriture::journal::{Action, EtatAction, Journal};
use ecriture::{
    ErreurEcriture, GenreAction, LigneRevue, NavigateurBlocage, Plan, Portee, RegistreEcriture,
    code_sortie,
};
use noyau::{Element, Genre, Rapport};
use serde::Serialize;
use systeme::elevation::{ErreurElevation, IssueElevation};

use crate::erreur::{CodeErreur, ErreurCommande};

/// Ce que l'utilisateur doit voir et confirmer avant toute écriture.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Revue {
    /// À renvoyer à `appliquer_revue` : désigne le plan gardé côté Rust (le
    /// front ne transmet jamais d'opération).
    pub jeton: u32,
    pub genre: GenreAction,
    /// `true` : annulation d'une action précédente.
    pub annulation: bool,
    pub libelle: String,
    pub lignes: Vec<LigneRevue>,
    /// L'invite Windows (UAC) va s'afficher.
    pub eleve: bool,
    /// Codes d'avertissement traduits par le front (`revue.avertissement.*`).
    pub avertissements: Vec<String>,
}

/// Plan en attente de confirmation.
#[derive(Debug, Clone)]
pub struct PlanEnAttente {
    pub jeton: u32,
    pub plan: Plan,
    /// Identifiant de l'action annulée, pour une annulation.
    pub annule: Option<String>,
}

impl PlanEnAttente {
    pub fn revue(&self) -> Revue {
        let mut avertissements = Vec::new();
        if self.plan.genre == GenreAction::BloquerExtension && self.annule.is_none() {
            avertissements.push("geree".to_owned());
            avertissements.push("bloquee".to_owned());
        }
        if self.plan.eleve() {
            avertissements.push("elevation".to_owned());
        }
        Revue {
            jeton: self.jeton,
            genre: self.plan.genre,
            annulation: self.annule.is_some(),
            libelle: self.plan.libelle.clone(),
            lignes: self.plan.revue(),
            eleve: self.plan.eleve(),
            avertissements,
        }
    }
}

fn erreur(e: ErreurEcriture) -> ErreurCommande {
    let code = match e {
        ErreurEcriture::Ecart => CodeErreur::Ecart,
        ErreurEcriture::DejaFait => CodeErreur::DejaFait,
        ErreurEcriture::OperationRefusee | ErreurEcriture::TypeInattendu => {
            CodeErreur::NonPrisEnCharge
        }
        ErreurEcriture::ActionInconnue => CodeErreur::ActionInconnue,
        ErreurEcriture::Registre(_) => CodeErreur::EcritureEchouee,
        ErreurEcriture::EtatIncertain => CodeErreur::EtatIncertain,
        ErreurEcriture::Sauvegarde(_) => CodeErreur::DonneesIndisponibles,
    };
    ErreurCommande::new(code, e.to_string())
}

fn element<'a>(rapport: &'a Rapport, cle: &str) -> Result<&'a Element, ErreurCommande> {
    rapport
        .modules
        .iter()
        .flat_map(|m| m.elements.iter())
        .find(|e| e.cle.as_str() == cle)
        .ok_or_else(|| ErreurCommande::new(CodeErreur::ElementInconnu, "élément inconnu"))
}

/// VIG-23 : plan de désactivation d'une entrée de démarrage du rapport.
pub fn plan_desactivation(
    rapport: &Rapport,
    cle: &str,
    registre: &dyn RegistreEcriture,
    maintenant_ms: u64,
) -> Result<Plan, ErreurCommande> {
    let e = element(rapport, cle)?;
    let non_pris = || ErreurCommande::new(CodeErreur::NonPrisEnCharge, "entrée non gérée");
    if e.genre != Genre::EntreeDemarrage {
        return Err(non_pris());
    }
    // `demarrage:run/hkcu/<nom>` : source et portée viennent de la clé
    // (construite par le module, jamais par le front).
    let chemin = cle
        .strip_prefix(&format!("{}:", demarrage::ID_MODULE))
        .ok_or_else(non_pris)?;
    let segments: Vec<&str> = chemin.split('/').collect();
    let [source, portee, nom_cle] = segments.as_slice() else {
        return Err(non_pris());
    };
    if *nom_cle == "@" {
        return Err(non_pris());
    }
    let (ruche, chemin_sa) =
        demarrage::activation::emplacement(source, portee).ok_or_else(non_pris)?;
    let cle_autorisee =
        ecriture::CleAutorisee::depuis_chemin_demarrage(chemin_sa).ok_or_else(non_pris)?;
    // Le nom exact (casse comprise) est le libellé ; la clé est en minuscules.
    let nom = e.libelle.as_str();
    if nom.to_lowercase() != *nom_cle {
        return Err(non_pris());
    }
    let portee = Portee::depuis_ruche(ruche);
    let avant = registre
        .lire(portee, cle_autorisee.chemin(), nom)
        .map_err(erreur)?;
    ecriture::plan::desactiver_demarrage(
        cle,
        nom,
        portee,
        cle_autorisee,
        nom,
        avant,
        demarrage::activation::filetime_depuis_unix_ms(maintenant_ms),
    )
    .map_err(erreur)
}

/// VIG-15 : plan de blocage d'une extension Chromium du rapport.
pub fn plan_blocage(
    rapport: &Rapport,
    cle: &str,
    registre: &dyn RegistreEcriture,
) -> Result<Plan, ErreurCommande> {
    let e = element(rapport, cle)?;
    let cible = extensions::retrait::cible(rapport, cle)
        .map_err(|err| ErreurCommande::new(CodeErreur::ElementInconnu, err.to_string()))?;
    let extensions::retrait::CibleRetrait::Chromium { navigateur, id, .. } = cible else {
        return Err(ErreurCommande::new(
            CodeErreur::NonPrisEnCharge,
            "navigateur non géré",
        ));
    };
    let navigateur = NavigateurBlocage::depuis_id(navigateur.id)
        .ok_or_else(|| ErreurCommande::new(CodeErreur::NonPrisEnCharge, "navigateur non géré"))?;
    let existantes = registre
        .valeurs_texte(Portee::Machine, navigateur.cle().chemin())
        .map_err(erreur)?;
    ecriture::plan::bloquer_extension(cle, &e.libelle, navigateur, &id, &existantes).map_err(erreur)
}

/// Lance le processus élevé pour une opération (injecté : vrai
/// `executer_eleve` dans l'application, simulation en test).
pub type Elevateur<'a> =
    &'a (dyn Fn(&[String; 4]) -> Result<IssueElevation, ErreurElevation> + Sync);

/// Écrit le plan : directement en HKCU, par le processus élevé en HKLM.
/// Un plan élevé n'a qu'une opération (une invite UAC par écriture).
fn executer(
    plan: &Plan,
    registre: &dyn RegistreEcriture,
    elevateur: Elevateur<'_>,
) -> Result<(), ErreurCommande> {
    if !plan.eleve() {
        return ecriture::appliquer(&plan.operations, registre).map_err(erreur);
    }
    let [op] = plan.operations.as_slice() else {
        return Err(ErreurCommande::new(
            CodeErreur::Interne,
            "plan élevé multiple",
        ));
    };
    // Contrôle d'écart aussi côté non élevé : évite une invite UAC inutile.
    ecriture::registre::verifier_ecart(std::slice::from_ref(op), registre).map_err(erreur)?;
    let jetons = ecriture::arguments::encoder(op).map_err(erreur)?;
    match elevateur(&jetons) {
        Ok(IssueElevation::Terminee { code }) if code == code_sortie::SUCCES => Ok(()),
        Ok(IssueElevation::Terminee { code }) if code == code_sortie::ECART => Err(
            ErreurCommande::new(CodeErreur::Ecart, "écart constaté par le processus élevé"),
        ),
        Ok(IssueElevation::Terminee { code }) => Err(ErreurCommande::new(
            CodeErreur::EcritureEchouee,
            format!("code de sortie {code}"),
        )),
        Ok(IssueElevation::Refusee) => Err(ErreurCommande::new(
            CodeErreur::ElevationRefusee,
            "invite refusée",
        )),
        Err(ErreurElevation::NonPriseEnCharge) => Err(ErreurCommande::new(
            CodeErreur::NonPrisEnCharge,
            "élévation non prise en charge",
        )),
        Err(e) => Err(ErreurCommande::new(
            CodeErreur::EcritureEchouee,
            e.to_string(),
        )),
    }
}

/// Applique un plan confirmé : sauvegarde d'abord, écriture ensuite.
///
/// - nouvelle action : la sauvegarde (`Preparee`) est créée, puis l'écriture
///   faite ; succès → `Appliquee` ; écart, refus de l'UAC ou échec sans
///   modification → la sauvegarde est retirée (rien n'a changé) ; état
///   incertain → elle est gardée (`Preparee`) pour permettre l'annulation ;
/// - annulation : l'action d'origine passe à `Annulee` après succès.
pub fn appliquer(
    attente: &PlanEnAttente,
    journal: &Journal,
    registre: &dyn RegistreEcriture,
    elevateur: Elevateur<'_>,
    maintenant_ms: u64,
) -> Result<Action, ErreurCommande> {
    if let Some(id) = &attente.annule {
        let mut action = journal.lire(id).map_err(erreur)?;
        executer(&attente.plan, registre, elevateur)?;
        action.etat = EtatAction::Annulee;
        action.annulee_unix_ms = Some(maintenant_ms as f64);
        journal.enregistrer(&action).map_err(erreur)?;
        tracing::info!(action = %action.id, "action annulée");
        return Ok(action);
    }
    let mut action = journal
        .preparer(attente.plan.clone(), maintenant_ms)
        .map_err(erreur)?;
    match executer(&attente.plan, registre, elevateur) {
        Ok(()) => {
            action.etat = EtatAction::Appliquee;
            journal.enregistrer(&action).map_err(erreur)?;
            tracing::info!(action = %action.id, genre = ?action.plan.genre, "action appliquée");
            Ok(action)
        }
        Err(e) => {
            if e.code != CodeErreur::EtatIncertain
                && let Err(err) = journal.oublier(&action.id)
            {
                tracing::warn!(erreur = %err, "sauvegarde inutile non retirée");
            }
            Err(e)
        }
    }
}

/// Ce que Diwall a écrit pour une action enregistrée, dans la forme de la
/// revue (clé, valeur, ancienne → nouvelle). Lecture seule : sert au lien
/// « Voir ce qui a été écrit » de la vue Actions, même après annulation.
pub fn ecritures_action(journal: &Journal, id: &str) -> Result<Vec<LigneRevue>, ErreurCommande> {
    Ok(journal.lire(id).map_err(erreur)?.plan.revue())
}

/// Plan d'annulation d'une action appliquée (ou interrompue).
pub fn plan_annulation(journal: &Journal, id: &str) -> Result<Plan, ErreurCommande> {
    let action = journal.lire(id).map_err(erreur)?;
    if action.etat == EtatAction::Annulee {
        return Err(ErreurCommande::new(CodeErreur::DejaFait, "déjà annulée"));
    }
    Ok(action.plan.inverse())
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecriture::{CleAutorisee, RegistreEcritureMemoire, ValeurRegistre};
    use noyau::{CleElement, Element, Genre, Rapport, ResultatModule, Statut};

    fn rapport(elements: Vec<Element>, module: &str) -> Rapport {
        Rapport {
            version_format: noyau::VERSION_FORMAT,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: module.to_owned(),
                statut: Statut::Complet,
                elements,
                avertissements: vec![],
                duree_ms: 0,
            }],
        }
    }

    fn entree(segments: &[&str], libelle: &str) -> Element {
        Element::nouveau(
            CleElement::nouvelle(Genre::EntreeDemarrage, segments),
            Genre::EntreeDemarrage,
            libelle,
        )
    }

    fn sans_elevation() -> impl Fn(&[String; 4]) -> Result<IssueElevation, ErreurElevation> + Sync {
        |_| panic!("aucune élévation attendue")
    }

    #[test]
    fn desactivation_hkcu_puis_annulation() {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let journal = Journal::new(temp.path());
        let reg = RegistreEcritureMemoire::new();
        let r = rapport(
            vec![entree(&["run", "hkcu", "outil"], "Outil")],
            "demarrage",
        );
        let cle = "demarrage:run/hkcu/outil";
        let plan = plan_desactivation(&r, cle, &reg, 1_700_000_000_000)
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(!plan.eleve());
        let attente = PlanEnAttente {
            jeton: 1,
            plan,
            annule: None,
        };
        assert!(attente.revue().avertissements.is_empty());
        let action = appliquer(
            &attente,
            &journal,
            &reg,
            &sans_elevation(),
            1_700_000_000_000,
        )
        .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(action.etat, EtatAction::Appliquee);
        let ecrite = reg.valeur(
            Portee::Utilisateur,
            CleAutorisee::DemarrageRun.chemin(),
            "Outil",
        );
        assert!(matches!(ecrite, Some(ValeurRegistre::Binaire(ref o)) if o[0] == 3));
        // Deuxième désactivation : déjà fait.
        assert_eq!(
            plan_desactivation(&r, cle, &reg, 0)
                .map_err(|e| e.code)
                .err(),
            Some(CodeErreur::DejaFait)
        );

        let ecrit = ecritures_action(&journal, &action.id).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(ecrit.len(), 1);
        assert!(ecrit[0].emplacement.starts_with("HKCU\\"));
        assert_eq!(ecrit[0].nom, "Outil");
        assert_eq!(ecrit[0].avant, None);
        assert!(
            ecrit[0]
                .apres
                .as_deref()
                .is_some_and(|v| v.starts_with("03"))
        );
        assert!(ecritures_action(&journal, "../autre").is_err());

        let inverse = plan_annulation(&journal, &action.id).unwrap_or_else(|e| panic!("{e:?}"));
        let attente = PlanEnAttente {
            jeton: 2,
            plan: inverse,
            annule: Some(action.id.clone()),
        };
        assert!(attente.revue().annulation);
        let annulee = appliquer(&attente, &journal, &reg, &sans_elevation(), 5)
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(annulee.etat, EtatAction::Annulee);
        assert_eq!(
            reg.valeur(
                Portee::Utilisateur,
                CleAutorisee::DemarrageRun.chemin(),
                "Outil"
            ),
            None
        );
        assert_eq!(journal.lister().len(), 1);
        // Toujours lisible après annulation : c'est l'écriture d'origine.
        assert_eq!(
            ecritures_action(&journal, &action.id).map(|l| l.len()).ok(),
            Some(1)
        );
        assert_eq!(
            plan_annulation(&journal, &action.id)
                .map_err(|e| e.code)
                .err(),
            Some(CodeErreur::DejaFait)
        );
    }

    #[test]
    fn ecart_rien_ecrit_et_pas_de_sauvegarde() {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let journal = Journal::new(temp.path());
        let reg = RegistreEcritureMemoire::new();
        let r = rapport(
            vec![entree(&["dossier", "utilisateur", "a.lnk"], "A.lnk")],
            "demarrage",
        );
        let plan = plan_desactivation(&r, "demarrage:dossier/utilisateur/a.lnk", &reg, 0)
            .unwrap_or_else(|e| panic!("{e:?}"));
        // Un autre programme écrit la valeur entre la revue et la confirmation.
        let reg = reg.avec(
            Portee::Utilisateur,
            CleAutorisee::DemarrageDossier.chemin(),
            "A.lnk",
            ValeurRegistre::Binaire(vec![2; 12]),
        );
        let attente = PlanEnAttente {
            jeton: 1,
            plan,
            annule: None,
        };
        let r = appliquer(&attente, &journal, &reg, &sans_elevation(), 0);
        assert_eq!(r.map_err(|e| e.code).err(), Some(CodeErreur::Ecart));
        assert!(journal.lister().is_empty());
        assert!(reg.journal().is_empty());
    }

    #[test]
    fn entrees_non_gerees() {
        let reg = RegistreEcritureMemoire::new();
        for (segments, libelle) in [
            (vec!["runonce", "hkcu", "x"], "X"),
            (vec!["strategie", "hklm", "x"], "X"),
            (vec!["run", "hkcu", "@"], "(par défaut)"),
        ] {
            let e = entree(&segments, libelle);
            let cle = e.cle.as_str().to_owned();
            let r = rapport(vec![e], "demarrage");
            assert_eq!(
                plan_desactivation(&r, &cle, &reg, 0)
                    .map_err(|e| e.code)
                    .err(),
                Some(CodeErreur::NonPrisEnCharge),
                "{cle}"
            );
        }
        let r = rapport(vec![], "demarrage");
        assert_eq!(
            plan_desactivation(&r, "demarrage:run/hkcu/x", &reg, 0)
                .map_err(|e| e.code)
                .err(),
            Some(CodeErreur::ElementInconnu)
        );
    }

    #[test]
    fn hklm_passe_par_le_processus_eleve() {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
        let journal = Journal::new(temp.path());
        let reg = RegistreEcritureMemoire::new();
        let r = rapport(
            vec![entree(&["run", "hklm32", "agent"], "Agent")],
            "demarrage",
        );
        let plan = plan_desactivation(&r, "demarrage:run/hklm32/agent", &reg, 0)
            .unwrap_or_else(|e| panic!("{e:?}"));
        assert!(plan.eleve());
        let attente = PlanEnAttente {
            jeton: 1,
            plan,
            annule: None,
        };
        assert_eq!(attente.revue().avertissements, vec!["elevation"]);

        // Refus de l'UAC : rien d'écrit, pas de sauvegarde.
        let refus = |_: &[String; 4]| Ok(IssueElevation::Refusee);
        let res = appliquer(&attente, &journal, &reg, &refus, 0);
        assert_eq!(
            res.map_err(|e| e.code).err(),
            Some(CodeErreur::ElevationRefusee)
        );
        assert!(journal.lister().is_empty());

        // Processus élevé simulé : mêmes jetons, même crate `ecriture`.
        let eleve = |j: &[String; 4]| {
            Ok(IssueElevation::Terminee {
                code: ecriture::executer_eleve(j, true, &reg),
            })
        };
        let action =
            appliquer(&attente, &journal, &reg, &eleve, 0).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(action.etat, EtatAction::Appliquee);
        assert!(
            reg.valeur(
                Portee::Machine,
                CleAutorisee::DemarrageRun32.chemin(),
                "agent"
            )
            .is_some()
        );
    }
}
