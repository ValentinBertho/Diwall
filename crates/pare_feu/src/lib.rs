//! Pare-feu Windows, lu dans le registre (cahier des évolutions, lot 2.2).
//!
//! Rôle : dire, pour chaque profil réseau (domaine, privé, public), si le
//! pare-feu de Windows est activé, et lire ses règles pour repérer celles
//! qui **autorisent des connexions entrantes** et qui ont été ajoutées par un
//! logiciel ou par l'utilisateur.
//!
//! Sources :
//! - `HKLM\SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\
//!   FirewallPolicy` : état par profil (`EnableFirewall`) et règles
//!   (`FirewallRules`, une valeur texte par règle) ;
//! - `HKLM\SOFTWARE\Policies\Microsoft\WindowsFirewall` : les mêmes réglages
//!   imposés par stratégie, qui l'emportent.
//!
//! Invariants :
//! - lecture seule, aucun appel réseau, aucune API du pare-feu (COM) : le
//!   registre suffit et se lit sans droits administrateur ;
//! - l'analyseur de règle ne panique sur aucune entrée (vérifié par
//!   proptest) ; une règle illisible est ignorée ;
//! - une clé illisible donne un avertissement, jamais une erreur.
//!
//! Ce que cette crate ne fait PAS : elle ne sait pas si un autre pare-feu
//! (suite de sécurité) a pris le relais d'un pare-feu de Windows désactivé,
//! ni quel profil est actif sur la connexion en cours. Elle ne modifie rien.

use std::path::PathBuf;

use demarrage::ligne_commande::{developper, est_absolu, est_sous, vers_chemin};
use noyau::{Avertissement, Environnement, Registre, Ruche, codes};

pub const CLE_POLITIQUE: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy";
pub const CLE_STRATEGIES: &str = r"SOFTWARE\Policies\Microsoft\WindowsFirewall";

/// Profil réseau du pare-feu.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Profil {
    Domaine,
    Prive,
    Public,
}

impl Profil {
    pub const TOUS: [Profil; 3] = [Profil::Domaine, Profil::Prive, Profil::Public];

    /// Code stable, traduit par l'interface (`code.profilsDesactives.<code>`).
    pub fn code(self) -> &'static str {
        match self {
            Profil::Domaine => "domaine",
            Profil::Prive => "prive",
            Profil::Public => "public",
        }
    }

    /// Sous-clé de la configuration locale (le profil privé s'y appelle
    /// « Standard »).
    fn cle_locale(self) -> &'static str {
        match self {
            Profil::Domaine => "DomainProfile",
            Profil::Prive => "StandardProfile",
            Profil::Public => "PublicProfile",
        }
    }

    /// Sous-clé des stratégies.
    fn cle_strategie(self) -> &'static str {
        match self {
            Profil::Domaine => "DomainProfile",
            Profil::Prive => "PrivateProfile",
            Profil::Public => "PublicProfile",
        }
    }
}

/// État du pare-feu sur les trois profils.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EtatProfils {
    /// Profils où le pare-feu est désactivé.
    pub desactives: Vec<Profil>,
    /// Parmi eux, ceux où la désactivation vient d'une stratégie.
    pub par_strategie: Vec<Profil>,
    /// Toutes les valeurs ont pu être lues.
    pub lu: bool,
}

fn chemin_affiche(chemin: &str) -> String {
    format!(r"HKLM\{chemin}")
}

/// État du pare-feu par profil. Une valeur absente vaut « activé », comme
/// pour Windows.
pub fn etat_profils(reg: &dyn Registre, avert: &mut Vec<Avertissement>) -> EtatProfils {
    let mut etat = EtatProfils {
        lu: true,
        ..Default::default()
    };
    for profil in Profil::TOUS {
        let strategie = format!(r"{CLE_STRATEGIES}\{}", profil.cle_strategie());
        let locale = format!(r"{CLE_POLITIQUE}\{}", profil.cle_locale());
        let mut lire =
            |chemin: &str| match reg.valeur_entier(Ruche::Machine, chemin, "EnableFirewall") {
                Ok(v) => v,
                Err(e) => {
                    avert.push(Avertissement::new(
                        codes::REGISTRE_ILLISIBLE,
                        Some(chemin_affiche(chemin)),
                        e.to_string(),
                    ));
                    etat.lu = false;
                    None
                }
            };
        let impose = lire(&strategie);
        let valeur = impose.or_else(|| lire(&locale));
        if valeur == Some(0) {
            etat.desactives.push(profil);
            if impose.is_some() {
                etat.par_strategie.push(profil);
            }
        }
    }
    etat
}

/// Règle du pare-feu, telle qu'écrite dans le registre :
/// `v2.33|Action=Allow|Active=TRUE|Dir=In|Protocol=6|LPort=5900|App=…|Name=…|`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Regle {
    pub autorise: bool,
    pub active: bool,
    pub entrante: bool,
    /// Programme visé, tel qu'écrit (variables `%…%` non développées).
    pub app: Option<String>,
    /// Service visé.
    pub service: Option<String>,
    /// Ports locaux (`LPort`, répétable).
    pub ports_locaux: Vec<String>,
    /// Numéro de protocole (6 = TCP, 17 = UDP).
    pub protocole: Option<String>,
    /// Nom : une référence de ressource (`@FirewallAPI.dll,-…`) désigne une
    /// règle livrée avec Windows ou une application du système.
    pub nom: Option<String>,
}

/// Lit une règle. `None` si le texte n'a pas la forme attendue.
pub fn analyser_regle(texte: &str) -> Option<Regle> {
    let mut champs = texte.split('|');
    let version = champs.next()?.trim();
    if !version.starts_with('v') || version.len() < 2 {
        return None;
    }
    let mut r = Regle::default();
    for champ in champs {
        let Some((cle, valeur)) = champ.split_once('=') else {
            continue;
        };
        let valeur = valeur.trim();
        match cle.trim().to_ascii_lowercase().as_str() {
            "action" => r.autorise = valeur.eq_ignore_ascii_case("allow"),
            "active" => r.active = valeur.eq_ignore_ascii_case("true"),
            "dir" => r.entrante = valeur.eq_ignore_ascii_case("in"),
            "app" if !valeur.is_empty() => r.app = Some(valeur.to_owned()),
            "svc" if !valeur.is_empty() => r.service = Some(valeur.to_owned()),
            "lport" if !valeur.is_empty() => r.ports_locaux.push(valeur.to_owned()),
            "protocol" if !valeur.is_empty() => r.protocole = Some(valeur.to_owned()),
            "name" if !valeur.is_empty() => r.nom = Some(valeur.to_owned()),
            _ => {}
        }
    }
    Some(r)
}

impl Regle {
    /// Règle active qui autorise des connexions entrantes.
    pub fn ouvre_en_entree(&self) -> bool {
        self.autorise && self.active && self.entrante
    }

    /// Règle livrée avec Windows (nom en référence de ressource).
    pub fn integree(&self) -> bool {
        self.nom.as_deref().is_some_and(|n| n.starts_with('@'))
    }

    /// Chemin absolu du programme visé, variables développées.
    pub fn programme(&self, env: &Environnement) -> Option<PathBuf> {
        let app = self.app.as_deref()?.trim().trim_matches('"');
        let developpe = developper(app, env);
        est_absolu(&developpe).then(|| vers_chemin(&developpe))
    }

    /// Règle ajoutée par un logiciel ou l'utilisateur qui ouvre le poste en
    /// entrée : ni livrée avec Windows, ni limitée à un programme du dossier
    /// de Windows.
    pub fn entree_ajoutee(&self, env: &Environnement) -> bool {
        if !self.ouvre_en_entree() || self.integree() {
            return false;
        }
        let windows = env.systeme.windows.as_deref();
        !matches!(
            (self.programme(env), windows),
            (Some(p), Some(w)) if est_sous(&p, w)
        )
    }

    /// Ce que la règle ouvre, présentable et sans donnée personnelle : le
    /// programme (chemin raccourci), sinon le service, sinon les ports.
    pub fn description(&self, env: &Environnement) -> String {
        if let Some(p) = self.programme(env) {
            return env.chemin_affiche(&p);
        }
        if let Some(app) = &self.app {
            return app.clone();
        }
        if let Some(s) = &self.service {
            return format!("service {s}");
        }
        let protocole = match self.protocole.as_deref() {
            Some("6") => " TCP",
            Some("17") => " UDP",
            _ => "",
        };
        if self.ports_locaux.is_empty() {
            format!("*{protocole}")
        } else {
            format!("port {}{protocole}", self.ports_locaux.join(", "))
        }
    }
}

/// Toutes les règles lisibles (configuration locale puis stratégies).
pub fn lire_regles(reg: &dyn Registre, avert: &mut Vec<Avertissement>) -> (Vec<Regle>, bool) {
    let mut regles = Vec::new();
    let mut lu = true;
    for base in [CLE_POLITIQUE, CLE_STRATEGIES] {
        let chemin = format!(r"{base}\FirewallRules");
        match reg.valeurs_texte(Ruche::Machine, &chemin) {
            Ok(Some(v)) => regles.extend(v.iter().filter_map(|(_, t)| analyser_regle(t))),
            Ok(None) => {}
            Err(e) => {
                avert.push(Avertissement::new(
                    codes::REGISTRE_ILLISIBLE,
                    Some(chemin_affiche(&chemin)),
                    e.to_string(),
                ));
                lu = false;
            }
        }
    }
    (regles, lu)
}

#[cfg(test)]
mod tests;
