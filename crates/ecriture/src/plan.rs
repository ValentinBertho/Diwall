//! Plans d'écriture : ce que Diwall va écrire, calculé à partir de l'état
//! lu (fonctions pures), puis montré **tel quel** à l'utilisateur avant
//! toute écriture.

use serde::{Deserialize, Serialize};

use crate::ErreurEcriture;
use crate::operation::{CleAutorisee, Operation, Portee, ValeurRegistre, est_id_extension};

/// Nature de l'action, pour le libellé et le choix des avertissements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum GenreAction {
    /// VIG-23 : désactiver une entrée de démarrage (`StartupApproved`).
    DesactiverDemarrage,
    /// VIG-15 : bloquer une extension par la stratégie du navigateur.
    BloquerExtension,
}

/// Navigateurs dont la liste de blocage est gérée. Firefox est exclu de
/// cette version : sa stratégie est un JSON unique (`ExtensionSettings`)
/// qu'il faudrait fusionner sans rien perdre (voir questions ouvertes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum NavigateurBlocage {
    Chrome,
    Edge,
    Brave,
}

impl NavigateurBlocage {
    pub fn depuis_id(id: &str) -> Option<Self> {
        match id {
            "chrome" => Some(Self::Chrome),
            "edge" => Some(Self::Edge),
            "brave" => Some(Self::Brave),
            _ => None,
        }
    }

    pub fn cle(self) -> CleAutorisee {
        match self {
            Self::Chrome => CleAutorisee::BlocageChrome,
            Self::Edge => CleAutorisee::BlocageEdge,
            Self::Brave => CleAutorisee::BlocageBrave,
        }
    }
}

/// Plan prêt à être revu puis appliqué.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub genre: GenreAction,
    /// Clé de l'élément du rapport concerné (`demarrage:run/hkcu/outil`).
    pub cle_element: String,
    /// Libellé affiché de l'élément.
    pub libelle: String,
    pub operations: Vec<Operation>,
}

impl Plan {
    /// Faut-il l'élévation (au moins une opération en HKLM) ?
    pub fn eleve(&self) -> bool {
        self.operations.iter().any(|o| o.portee == Portee::Machine)
    }

    /// Plan qui défait celui-ci (opérations inversées, ordre inverse).
    pub fn inverse(&self) -> Plan {
        Plan {
            operations: self
                .operations
                .iter()
                .rev()
                .map(Operation::inverse)
                .collect(),
            ..self.clone()
        }
    }

    /// Lignes de la revue, dans l'ordre d'application.
    pub fn revue(&self) -> Vec<LigneRevue> {
        self.operations
            .iter()
            .map(|o| LigneRevue {
                emplacement: o.emplacement(),
                nom: o.nom.clone(),
                avant: o.avant.as_ref().map(ValeurRegistre::affichage),
                apres: o.apres.as_ref().map(ValeurRegistre::affichage),
            })
            .collect()
    }
}

/// Une ligne de la revue : « clé, valeur, ancienne → nouvelle ».
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct LigneRevue {
    pub emplacement: String,
    pub nom: String,
    /// `None` : valeur absente.
    pub avant: Option<String>,
    pub apres: Option<String>,
}

/// VIG-23. `avant` est la valeur `StartupApproved` actuelle (lue juste
/// avant de construire le plan). `filetime` date la désactivation, comme le
/// fait le Gestionnaire des tâches.
pub fn desactiver_demarrage(
    cle_element: &str,
    libelle: &str,
    portee: Portee,
    cle: CleAutorisee,
    nom: &str,
    avant: Option<ValeurRegistre>,
    filetime: u64,
) -> Result<Plan, ErreurEcriture> {
    if cle.est_blocage() {
        return Err(ErreurEcriture::OperationRefusee);
    }
    match &avant {
        None => {}
        Some(ValeurRegistre::Binaire(o)) => {
            if matches!(
                demarrage::activation::decoder(o),
                Some(demarrage::activation::Activation::Desactivee { .. })
            ) {
                return Err(ErreurEcriture::DejaFait);
            }
        }
        Some(ValeurRegistre::Texte(_)) => return Err(ErreurEcriture::TypeInattendu),
    }
    let op = Operation {
        portee,
        cle,
        nom: nom.to_owned(),
        avant,
        apres: Some(ValeurRegistre::Binaire(
            demarrage::activation::encoder_desactivee(filetime).to_vec(),
        )),
    };
    op.valider()?;
    Ok(Plan {
        genre: GenreAction::DesactiverDemarrage,
        cle_element: cle_element.to_owned(),
        libelle: libelle.to_owned(),
        operations: vec![op],
    })
}

/// VIG-15. `existantes` : valeurs actuelles de la liste de blocage du
/// navigateur (nom → texte). Diwall ajoute une valeur au **premier numéro
/// libre** et ne touche à aucune autre.
pub fn bloquer_extension(
    cle_element: &str,
    libelle: &str,
    navigateur: NavigateurBlocage,
    id: &str,
    existantes: &[(String, String)],
) -> Result<Plan, ErreurEcriture> {
    if !est_id_extension(id) {
        return Err(ErreurEcriture::OperationRefusee);
    }
    if existantes
        .iter()
        .any(|(_, v)| v.trim().eq_ignore_ascii_case(id) || v.trim() == "*")
    {
        // Déjà bloquée (ou toutes les extensions le sont) : rien à faire.
        return Err(ErreurEcriture::DejaFait);
    }
    let numero = premier_numero_libre(existantes.iter().map(|(n, _)| n.as_str()))
        .ok_or(ErreurEcriture::OperationRefusee)?;
    let op = Operation {
        portee: Portee::Machine,
        cle: navigateur.cle(),
        nom: numero.to_string(),
        avant: None,
        apres: Some(ValeurRegistre::Texte(id.to_owned())),
    };
    op.valider()?;
    Ok(Plan {
        genre: GenreAction::BloquerExtension,
        cle_element: cle_element.to_owned(),
        libelle: libelle.to_owned(),
        operations: vec![op],
    })
}

/// Plus petit entier ≥ 1 qui n'est pas déjà un nom de valeur. Les noms non
/// numériques (rares, ignorés par le navigateur) ne gênent pas.
pub fn premier_numero_libre<'a>(noms: impl IntoIterator<Item = &'a str>) -> Option<u32> {
    let pris: std::collections::BTreeSet<u32> = noms
        .into_iter()
        .filter_map(|n| n.trim().parse::<u32>().ok())
        .collect();
    (1..=9999).find(|n| !pris.contains(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";

    #[test]
    fn premier_numero() {
        assert_eq!(premier_numero_libre([]), Some(1));
        assert_eq!(premier_numero_libre(["1", "2", "4"]), Some(3));
        assert_eq!(premier_numero_libre(["2", "x", "03"]), Some(1));
        assert_eq!(premier_numero_libre(["1", "3", "2"]), Some(4));
    }

    #[test]
    fn blocage_ajoute_sans_toucher_au_reste() {
        let existantes = vec![
            (
                "1".to_owned(),
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_owned(),
            ),
            (
                "2".to_owned(),
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb".to_owned(),
            ),
        ];
        let p = bloquer_extension("e", "Ext", NavigateurBlocage::Edge, ID, &existantes)
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(p.eleve());
        assert_eq!(p.operations.len(), 1);
        let op = &p.operations[0];
        assert_eq!(op.nom, "3");
        assert_eq!(op.avant, None);
        assert_eq!(op.cle, CleAutorisee::BlocageEdge);
        assert_eq!(
            p.revue()[0].emplacement,
            r"HKLM\SOFTWARE\Policies\Microsoft\Edge\ExtensionInstallBlocklist"
        );
    }

    #[test]
    fn blocage_deja_present_ou_id_invalide() {
        let deja = vec![("7".to_owned(), ID.to_uppercase())];
        assert_eq!(
            bloquer_extension("e", "x", NavigateurBlocage::Chrome, ID, &deja),
            Err(ErreurEcriture::DejaFait)
        );
        assert_eq!(
            bloquer_extension("e", "x", NavigateurBlocage::Chrome, "*", &[]),
            Err(ErreurEcriture::OperationRefusee)
        );
    }

    #[test]
    fn desactivation_et_inverse() {
        let p = desactiver_demarrage(
            "demarrage:run/hkcu/outil",
            "Outil",
            Portee::Utilisateur,
            CleAutorisee::DemarrageRun,
            "Outil",
            None,
            5,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert!(!p.eleve());
        let l = &p.revue()[0];
        assert_eq!(l.avant, None);
        assert_eq!(
            l.apres.as_deref(),
            Some("03 00 00 00 05 00 00 00 00 00 00 00")
        );
        let inv = p.inverse();
        assert_eq!(inv.operations[0].apres, None);
        assert_eq!(inv.inverse(), p);
    }

    #[test]
    fn desactivation_deja_faite() {
        let avant = Some(ValeurRegistre::Binaire(
            demarrage::activation::encoder_desactivee(9).to_vec(),
        ));
        assert_eq!(
            desactiver_demarrage(
                "e",
                "x",
                Portee::Machine,
                CleAutorisee::DemarrageRun,
                "x",
                avant,
                1
            ),
            Err(ErreurEcriture::DejaFait)
        );
        // Valeur activée existante (02…) : on la remplace, et l'annulation la
        // remettra à l'identique.
        let activee = ValeurRegistre::Binaire(vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let p = desactiver_demarrage(
            "e",
            "x",
            Portee::Machine,
            CleAutorisee::DemarrageRun32,
            "x",
            Some(activee.clone()),
            1,
        )
        .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(p.inverse().operations[0].apres, Some(activee));
    }
}
