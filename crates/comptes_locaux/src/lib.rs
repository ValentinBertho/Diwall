//! Module **Comptes** (cahier des évolutions, lot 2.2).
//!
//! Rôle : inventorier les comptes locaux de Windows et les membres du groupe
//! Administrateurs, pour que l'historique signale un compte ou un
//! administrateur qui apparaît, et relever ce qui mérite un coup d'œil :
//!
//! - le compte « Administrateur » intégré activé (désactivé par défaut,
//!   souvent réactivé par un intrus) ;
//! - le compte « Invité » activé ;
//! - un autre compte administrateur actif que celui de la session (simple
//!   information s'il sert depuis plus de 30 jours : c'est le cas courant
//!   d'un second adulte du foyer).
//!
//! La lecture du système passe par le trait [`SourceComptes`] : la crate
//! `systeme` l'implémente sous Windows (API `NetUserEnum` et
//! `NetLocalGroupGetMembers`, lisibles sans droits administrateur sur un
//! poste de travail) ; les tests utilisent [`SourceMemoire`].
//!
//! Invariants :
//! - lecture seule, aucun appel réseau ;
//! - la clé d'un compte local est son **numéro relatif** (RID), jamais son
//!   nom ni l'identifiant de la machine ; un membre externe est désigné par
//!   son SID ;
//! - le nom d'un compte est une donnée personnelle (souvent le prénom) : il
//!   n'est jamais journalisé, et le rapport exporté le masque.
//!
//! Ce que ce module ne fait PAS : il ne lit ni les mots de passe ni leur
//! ancienneté, ni les sessions ouvertes, ni les comptes d'un domaine en
//! dehors du groupe Administrateurs. Il ne modifie rien.

use noyau::{
    CleElement, Contexte, Element, ErreurModule, Genre, Module, Motif, SortieModule, Verdict,
};

pub const ID_MODULE: &str = "comptes";

/// Numéros relatifs des comptes créés par Windows.
pub mod rid {
    pub const ADMINISTRATEUR: u32 = 500;
    pub const INVITE: u32 = 501;
    pub const PAR_DEFAUT: u32 = 503;
    pub const WDAG: u32 = 504;
}

/// Noms des attributs (clés de traduction `attribut.<nom>`).
pub mod attr {
    pub const ADMINISTRATEUR: &str = "administrateur";
    pub const COMPTE_ACTIF: &str = "compteActif";
    pub const COMPTE_INTEGRE: &str = "compteIntegre";
    pub const SESSION_COURANTE: &str = "sessionCourante";
    pub const ORIGINE: &str = "origine";
}

/// Codes de motif (`motif.<code>`).
pub mod motifs {
    pub const ADMINISTRATEUR_INTEGRE_ACTIF: &str = "compteAdministrateurIntegreActif";
    pub const INVITE_ACTIF: &str = "compteInviteActif";
    pub const AUTRE_ADMINISTRATEUR: &str = "autreAdministrateur";
    /// Informatif : même cas, pour un compte utilisé de longue date.
    pub const AUTRE_ADMINISTRATEUR_ANCIEN: &str = "autreAdministrateurAncien";
}

/// Compte local, tel que lu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompteLocal {
    /// Nom de connexion : donnée personnelle, jamais journalisée.
    pub nom: String,
    /// Numéro relatif (dernière partie du SID).
    pub rid: u32,
    pub actif: bool,
    /// Membre du groupe Administrateurs.
    pub administrateur: bool,
    /// Compte de la session qui lance Diwall.
    pub courant: bool,
}

/// Membre du groupe Administrateurs qui n'est pas un compte local (compte ou
/// groupe d'un domaine, compte Microsoft Entra).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MembreExterne {
    /// `DOMAINE\nom`, ou le SID si le nom ne se résout pas.
    pub nom: String,
    pub sid: String,
    /// Groupe (et non compte d'utilisateur).
    pub groupe: bool,
}

/// Ce que la source sait des comptes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Comptes {
    pub locaux: Vec<CompteLocal>,
    pub externes: Vec<MembreExterne>,
}

/// Lecture des comptes, injectée. `Err` : lecture impossible (message
/// technique sans donnée personnelle).
pub trait SourceComptes: Send + Sync {
    fn lire(&self) -> Result<Comptes, String>;
}

/// Source fixe : tests, et hors Windows (aucun compte).
#[derive(Debug, Clone)]
pub struct SourceMemoire(pub Result<Comptes, String>);

impl Default for SourceMemoire {
    fn default() -> Self {
        Self(Ok(Comptes::default()))
    }
}

impl SourceComptes for SourceMemoire {
    fn lire(&self) -> Result<Comptes, String> {
        self.0.clone()
    }
}

/// Rapproche la liste des comptes locaux (nom, RID, actif) et les membres
/// du groupe Administrateurs (`DOMAINE\nom`, SID, groupe ?). Un membre est
/// local quand son domaine est le nom du PC ; son RID est la dernière partie
/// du SID. `domaine_session` et `utilisateur_session` désignent la session
/// courante (`USERDOMAIN`, `USERNAME`). Fonction pure.
pub fn assembler(
    utilisateurs: Vec<(String, u32, bool)>,
    membres: Vec<(String, String, bool)>,
    ordinateur: &str,
    domaine_session: &str,
    utilisateur_session: &str,
) -> Comptes {
    let mut admins_locaux = std::collections::BTreeSet::new();
    let mut externes = Vec::new();
    for (nom, sid, groupe) in membres {
        let domaine = nom.split_once('\\').map(|(d, _)| d).unwrap_or("");
        let rid = sid.rsplit('-').next().and_then(|r| r.parse::<u32>().ok());
        let local = !ordinateur.is_empty() && domaine.eq_ignore_ascii_case(ordinateur);
        match (local, rid) {
            (true, Some(rid)) => {
                admins_locaux.insert(rid);
            }
            _ => externes.push(MembreExterne {
                nom: if nom.is_empty() { sid.clone() } else { nom },
                sid,
                groupe,
            }),
        }
    }
    let session_locale = domaine_session.eq_ignore_ascii_case(ordinateur);
    let locaux = utilisateurs
        .into_iter()
        .map(|(nom, rid, actif)| CompteLocal {
            courant: session_locale && nom.eq_ignore_ascii_case(utilisateur_session),
            administrateur: admins_locaux.contains(&rid),
            nom,
            rid,
            actif,
        })
        .collect();
    Comptes { locaux, externes }
}

fn motif(code: &str) -> Motif {
    Motif {
        code: code.to_owned(),
        source: None,
    }
}

/// Code du compte intégré (`code.compteIntegre.<code>`), s'il en est un.
fn integre(rid: u32) -> Option<&'static str> {
    match rid {
        rid::ADMINISTRATEUR => Some("administrateur"),
        rid::INVITE => Some("invite"),
        rid::PAR_DEFAUT => Some("parDefaut"),
        rid::WDAG => Some("wdag"),
        _ => None,
    }
}

/// Verdict et motifs d'un compte local (fonction pure).
pub fn juger(c: &CompteLocal) -> (Verdict, Vec<Motif>) {
    let mut m = Vec::new();
    if c.actif {
        match c.rid {
            rid::ADMINISTRATEUR => m.push(motif(motifs::ADMINISTRATEUR_INTEGRE_ACTIF)),
            rid::INVITE => m.push(motif(motifs::INVITE_ACTIF)),
            _ if c.administrateur && !c.courant => m.push(motif(motifs::AUTRE_ADMINISTRATEUR)),
            _ => {}
        }
    }
    let verdict = if m.is_empty() {
        Verdict::Ok
    } else {
        Verdict::AVerifier
    };
    (verdict, m)
}

/// Élément d'un compte local.
pub fn decrire_local(c: &CompteLocal) -> Element {
    let cle = CleElement::nouvelle(Genre::CompteWindows, &[&c.rid.to_string()]);
    let mut e = Element::nouveau(cle, Genre::CompteWindows, c.nom.clone())
        .attribut_suivi(attr::ADMINISTRATEUR, c.administrateur)
        .attribut_suivi(attr::COMPTE_ACTIF, c.actif)
        .attribut(attr::ORIGINE, "local")
        .attribut(attr::SESSION_COURANTE, c.courant);
    if let Some(code) = integre(c.rid) {
        e = e.attribut(attr::COMPTE_INTEGRE, code);
    }
    let (verdict, liste) = juger(c);
    e.verdict = verdict;
    e.motifs = liste;
    e
}

/// Élément d'un membre externe du groupe Administrateurs : informatif (un
/// poste géré par une organisation en a normalement).
pub fn decrire_externe(m: &MembreExterne) -> Element {
    let cle = CleElement::nouvelle(Genre::CompteWindows, &[&m.sid]);
    let mut e = Element::nouveau(cle, Genre::CompteWindows, m.nom.clone())
        .attribut_suivi(attr::ADMINISTRATEUR, true)
        .attribut(attr::ORIGINE, if m.groupe { "groupe" } else { "externe" });
    e.verdict = Verdict::NonEvalue;
    e
}

/// Ancienneté à partir de laquelle un compte n'étonne plus.
const ANCIENNETE: std::time::Duration = std::time::Duration::from_secs(30 * 86_400);

/// Vrai si le compte a un dossier personnel créé il y a plus de 30 jours, à
/// côté de celui de la session. Dans le doute, faux : l'alerte reste.
fn utilise_depuis_longtemps(env: &noyau::Environnement, nom: &str) -> bool {
    // Le nom vient de Windows, mais il ne doit désigner qu'un dossier voisin.
    if nom.is_empty() || nom.contains(['/', '\\', ':']) || nom.starts_with('.') {
        return false;
    }
    let age = env
        .profil_utilisateur
        .as_deref()
        .and_then(std::path::Path::parent)
        .map(|d| d.join(nom))
        .and_then(|d| std::fs::metadata(d).ok())
        .filter(std::fs::Metadata::is_dir)
        .and_then(|m| m.created().ok())
        .and_then(|c| c.elapsed().ok());
    assez_ancien(age)
}

fn assez_ancien(age: Option<std::time::Duration>) -> bool {
    age.is_some_and(|a| a > ANCIENNETE)
}

/// Module « Comptes ».
pub struct ModuleComptes {
    source: std::sync::Arc<dyn SourceComptes>,
}

impl ModuleComptes {
    pub fn new(source: std::sync::Arc<dyn SourceComptes>) -> Self {
        Self { source }
    }
}

impl Module for ModuleComptes {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let comptes = self.source.lire().map_err(|detail| ErreurModule {
            code: "comptesIllisibles".into(),
            detail,
        })?;
        let mut sortie = SortieModule::default();
        sortie.elements.extend(comptes.locaux.iter().map(|c| {
            let mut e = decrire_local(c);
            if e.motifs
                .iter()
                .all(|m| m.code == motifs::AUTRE_ADMINISTRATEUR)
                && !e.motifs.is_empty()
                && utilise_depuis_longtemps(&ctx.env, &c.nom)
            {
                e.motifs = vec![motif(motifs::AUTRE_ADMINISTRATEUR_ANCIEN)];
                e.verdict = Verdict::Ok;
            }
            e
        }));
        sortie
            .elements
            .extend(comptes.externes.iter().map(decrire_externe));
        Ok(sortie)
    }
}

#[cfg(test)]
mod tests;
