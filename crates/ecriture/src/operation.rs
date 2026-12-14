//! Une opération = une valeur de registre, dans une **clé de la liste
//! fermée** ([`CleAutorisee`]), avec son état exact avant et après.
//!
//! Tout ce qui vient de l'extérieur (front, processus non élevé) est revalidé
//! par [`Operation::valider`] avant usage : ruche permise pour la clé, nom de
//! valeur plausible, type et contenu de valeur attendus pour la clé.

use serde::{Deserialize, Serialize};

use crate::ErreurEcriture;

/// Ruche visée. Distincte de [`noyau::Ruche`] pour porter `serde` sans
/// toucher au noyau.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum Portee {
    /// `HKEY_CURRENT_USER` : écrit par le processus normal, jamais par le
    /// processus élevé (dont le HKCU peut être celui d'un autre compte,
    /// celui de l'administrateur qui a saisi son mot de passe).
    Utilisateur,
    /// `HKEY_LOCAL_MACHINE` : écrit uniquement par le processus élevé.
    Machine,
}

impl Portee {
    pub fn ruche(self) -> noyau::Ruche {
        match self {
            Portee::Utilisateur => noyau::Ruche::Utilisateur,
            Portee::Machine => noyau::Ruche::Machine,
        }
    }

    pub fn depuis_ruche(r: noyau::Ruche) -> Self {
        match r {
            noyau::Ruche::Utilisateur => Portee::Utilisateur,
            noyau::Ruche::Machine => Portee::Machine,
        }
    }

    pub fn prefixe(self) -> &'static str {
        match self {
            Portee::Utilisateur => "HKCU",
            Portee::Machine => "HKLM",
        }
    }
}

/// Les seules clés où Diwall écrit. Liste fermée : ajouter une clé est un
/// changement de code relu, jamais une donnée.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub enum CleAutorisee {
    /// `…\Explorer\StartupApproved\Run` (VIG-23).
    DemarrageRun,
    /// `…\Explorer\StartupApproved\Run32` (VIG-23).
    DemarrageRun32,
    /// `…\Explorer\StartupApproved\StartupFolder` (VIG-23).
    DemarrageDossier,
    /// `SOFTWARE\Policies\Google\Chrome\ExtensionInstallBlocklist` (VIG-15).
    BlocageChrome,
    /// `SOFTWARE\Policies\Microsoft\Edge\ExtensionInstallBlocklist`.
    BlocageEdge,
    /// `SOFTWARE\Policies\BraveSoftware\Brave\ExtensionInstallBlocklist`.
    BlocageBrave,
}

const TOUTES: [CleAutorisee; 6] = [
    CleAutorisee::DemarrageRun,
    CleAutorisee::DemarrageRun32,
    CleAutorisee::DemarrageDossier,
    CleAutorisee::BlocageChrome,
    CleAutorisee::BlocageEdge,
    CleAutorisee::BlocageBrave,
];

/// Taille maximale d'une valeur `StartupApproved` acceptée (Windows écrit
/// 12 octets ; on tolère un peu plus pour pouvoir restaurer exactement ce
/// qu'on a trouvé).
const BINAIRE_MAX: usize = 32;
/// Longueur maximale d'un nom de valeur (limite du registre : 16 383
/// caractères ; une entrée de démarrage n'en a jamais besoin d'autant).
const NOM_MAX: usize = 255;
/// Numéro maximal dans une liste de blocage.
const NUMERO_MAX: u32 = 9999;

impl CleAutorisee {
    pub fn toutes() -> &'static [CleAutorisee] {
        &TOUTES
    }

    /// Chemin relatif à la ruche.
    pub fn chemin(self) -> &'static str {
        match self {
            CleAutorisee::DemarrageRun => demarrage::activation::CHEMIN_RUN,
            CleAutorisee::DemarrageRun32 => demarrage::activation::CHEMIN_RUN32,
            CleAutorisee::DemarrageDossier => demarrage::activation::CHEMIN_DOSSIER,
            CleAutorisee::BlocageChrome => {
                r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallBlocklist"
            }
            CleAutorisee::BlocageEdge => {
                r"SOFTWARE\Policies\Microsoft\Edge\ExtensionInstallBlocklist"
            }
            CleAutorisee::BlocageBrave => {
                r"SOFTWARE\Policies\BraveSoftware\Brave\ExtensionInstallBlocklist"
            }
        }
    }

    /// Nom court, utilisé sur la ligne de commande du processus élevé.
    pub fn nom_court(self) -> &'static str {
        match self {
            CleAutorisee::DemarrageRun => "demarrage-run",
            CleAutorisee::DemarrageRun32 => "demarrage-run32",
            CleAutorisee::DemarrageDossier => "demarrage-dossier",
            CleAutorisee::BlocageChrome => "blocage-chrome",
            CleAutorisee::BlocageEdge => "blocage-edge",
            CleAutorisee::BlocageBrave => "blocage-brave",
        }
    }

    pub fn depuis_nom_court(nom: &str) -> Option<Self> {
        TOUTES.iter().copied().find(|c| c.nom_court() == nom)
    }

    /// Correspondance avec le chemin `StartupApproved` du module démarrage.
    pub fn depuis_chemin_demarrage(chemin: &str) -> Option<Self> {
        [
            CleAutorisee::DemarrageRun,
            CleAutorisee::DemarrageRun32,
            CleAutorisee::DemarrageDossier,
        ]
        .into_iter()
        .find(|c| c.chemin() == chemin)
    }

    pub fn est_blocage(self) -> bool {
        matches!(
            self,
            CleAutorisee::BlocageChrome | CleAutorisee::BlocageEdge | CleAutorisee::BlocageBrave
        )
    }

    /// Les listes de blocage ne s'écrivent qu'en HKLM (stratégie machine,
    /// prioritaire et non modifiable par un programme sans droits).
    pub fn portee_permise(self, p: Portee) -> bool {
        !self.est_blocage() || p == Portee::Machine
    }

    fn valeur_permise(self, v: &ValeurRegistre) -> bool {
        match (self.est_blocage(), v) {
            (false, ValeurRegistre::Binaire(o)) => !o.is_empty() && o.len() <= BINAIRE_MAX,
            (true, ValeurRegistre::Texte(t)) => est_id_extension(t),
            _ => false,
        }
    }

    fn nom_permis(self, nom: &str) -> bool {
        if self.est_blocage() {
            // `1`, `2`… sans zéro en tête.
            !nom.starts_with('0')
                && nom
                    .parse::<u32>()
                    .is_ok_and(|n| (1..=NUMERO_MAX).contains(&n) && n.to_string() == nom)
        } else {
            !nom.is_empty() && nom.chars().count() <= NOM_MAX && !nom.chars().any(char::is_control)
        }
    }
}

/// Identifiant d'extension Chromium : 32 lettres de `a` à `p`.
pub fn est_id_extension(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// Valeur de registre telle qu'elle est lue ou écrite. Seuls les deux types
/// utilisés par Diwall existent ; tout autre type rencontré est une erreur
/// ([`ErreurEcriture::TypeInattendu`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "type", content = "donnees", rename_all = "camelCase")]
pub enum ValeurRegistre {
    /// `REG_BINARY`
    Binaire(Vec<u8>),
    /// `REG_SZ`
    Texte(String),
}

impl ValeurRegistre {
    /// Rendu lisible pour la revue : octets en hexadécimal, texte tel quel.
    pub fn affichage(&self) -> String {
        match self {
            ValeurRegistre::Binaire(o) => o
                .iter()
                .map(|b| format!("{b:02X}"))
                .collect::<Vec<_>>()
                .join(" "),
            ValeurRegistre::Texte(t) => t.clone(),
        }
    }
}

/// Une valeur à faire passer de `avant` à `apres` (`None` = absente).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    pub portee: Portee,
    pub cle: CleAutorisee,
    pub nom: String,
    pub avant: Option<ValeurRegistre>,
    pub apres: Option<ValeurRegistre>,
}

impl Operation {
    /// Vérifie que l'opération respecte la liste fermée.
    pub fn valider(&self) -> Result<(), ErreurEcriture> {
        let ok = self.cle.portee_permise(self.portee)
            && self.cle.nom_permis(&self.nom)
            && self.avant != self.apres
            && [&self.avant, &self.apres]
                .into_iter()
                .flatten()
                .all(|v| self.cle.valeur_permise(v));
        if ok {
            Ok(())
        } else {
            Err(ErreurEcriture::OperationRefusee)
        }
    }

    /// Opération qui défait celle-ci.
    pub fn inverse(&self) -> Self {
        Self {
            avant: self.apres.clone(),
            apres: self.avant.clone(),
            ..self.clone()
        }
    }

    /// `HKLM\SOFTWARE\…` : emplacement complet, pour la revue.
    pub fn emplacement(&self) -> String {
        format!("{}\\{}", self.portee.prefixe(), self.cle.chemin())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "abcdefghijklmnopabcdefghijklmnop";

    fn op(cle: CleAutorisee, portee: Portee, nom: &str, apres: ValeurRegistre) -> Operation {
        Operation {
            portee,
            cle,
            nom: nom.into(),
            avant: None,
            apres: Some(apres),
        }
    }

    #[test]
    fn noms_courts_aller_retour() {
        for c in CleAutorisee::toutes() {
            assert_eq!(CleAutorisee::depuis_nom_court(c.nom_court()), Some(*c));
        }
        assert_eq!(CleAutorisee::depuis_nom_court("run"), None);
    }

    #[test]
    fn ids_d_extension() {
        assert!(est_id_extension(ID));
        assert!(!est_id_extension("abcdefghijklmnopabcdefghijklmnoq"));
        assert!(!est_id_extension("ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP"));
        assert!(!est_id_extension("*"));
        assert!(!est_id_extension(""));
    }

    #[test]
    fn blocage_valide_en_hklm_seulement() {
        let t = ValeurRegistre::Texte(ID.into());
        assert!(
            op(CleAutorisee::BlocageEdge, Portee::Machine, "3", t.clone())
                .valider()
                .is_ok()
        );
        assert!(
            op(
                CleAutorisee::BlocageEdge,
                Portee::Utilisateur,
                "3",
                t.clone()
            )
            .valider()
            .is_err()
        );
        for nom in ["0", "03", "-1", "10000", "a", "", "1 "] {
            assert!(
                op(CleAutorisee::BlocageChrome, Portee::Machine, nom, t.clone())
                    .valider()
                    .is_err(),
                "{nom:?}"
            );
        }
        // Le joker `*` bloquerait TOUTES les extensions : refusé.
        assert!(
            op(
                CleAutorisee::BlocageChrome,
                Portee::Machine,
                "1",
                ValeurRegistre::Texte("*".into())
            )
            .valider()
            .is_err()
        );
        assert!(
            op(
                CleAutorisee::BlocageChrome,
                Portee::Machine,
                "1",
                ValeurRegistre::Binaire(vec![1])
            )
            .valider()
            .is_err()
        );
    }

    #[test]
    fn demarrage_binaire_borne() {
        let b = ValeurRegistre::Binaire(vec![3; 12]);
        assert!(
            op(
                CleAutorisee::DemarrageRun,
                Portee::Utilisateur,
                "Outil",
                b.clone()
            )
            .valider()
            .is_ok()
        );
        assert!(
            op(
                CleAutorisee::DemarrageRun,
                Portee::Machine,
                "Outil",
                b.clone()
            )
            .valider()
            .is_ok()
        );
        assert!(
            op(
                CleAutorisee::DemarrageRun,
                Portee::Machine,
                "a\u{0}b",
                b.clone()
            )
            .valider()
            .is_err()
        );
        for o in [vec![], vec![3; 33]] {
            assert!(
                op(
                    CleAutorisee::DemarrageRun,
                    Portee::Machine,
                    "Outil",
                    ValeurRegistre::Binaire(o)
                )
                .valider()
                .is_err()
            );
        }
        // Rien à faire : refusé.
        let mut nulle = op(CleAutorisee::DemarrageRun, Portee::Machine, "Outil", b);
        nulle.avant = nulle.apres.clone();
        assert!(nulle.valider().is_err());
    }

    #[test]
    fn inverse_echange_avant_apres() {
        let o = op(
            CleAutorisee::DemarrageRun,
            Portee::Utilisateur,
            "Outil",
            ValeurRegistre::Binaire(vec![3; 12]),
        );
        let i = o.inverse();
        assert_eq!(i.avant, o.apres);
        assert_eq!(i.apres, None);
        assert_eq!(i.inverse(), o);
    }
}
