//! Services Windows (`HKLM\SYSTEM\CurrentControlSet\Services`).
//!
//! Seuls les services Win32 (processus propre ou partagé) sont relus ; les
//! pilotes et les instances de services par utilisateur (nom suffixé d'un
//! identifiant de session, qui change à chaque ouverture) sont écartés. Le
//! fichier jugé est le programme lancé, ou la DLL chargée pour un service
//! hébergé par `svchost.exe` (`Parameters\ServiceDll`). Un service dont ce
//! fichier est dans le dossier de Windows et signé par Microsoft est un
//! composant du système : il n'est pas listé (décision D14). Le dossier seul
//! ne suffit pas, Action1 s'installe dans `C:\Windows\Action1`.

use std::collections::BTreeSet;
use std::path::PathBuf;

use demarrage::ligne_commande::{
    chemin_de_service, developper, est_absolu, est_sous, existe, nom_fichier, normaliser_service,
    vers_chemin,
};
use demarrage::regles::{self, Lancement};
use demarrage::relais;
use noyau::{
    Avertissement, CleElement, Element, Environnement, EtatSignature, Genre, InfoFichier, Motif,
    Ruche, Valeur, Verdict, codes,
};

use crate::{attr, motifs, type_demarrage};

pub const CLE_SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

/// Bits de `Type` : service dans son propre processus ou partagé.
const TYPE_WIN32: u64 = 0x10 | 0x20;
/// Bit de `Type` : instance d'un service par utilisateur.
const TYPE_INSTANCE_UTILISATEUR: u64 = 0x80;

/// Service relu dans le registre, avant vérification de signature.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceLu {
    pub nom: String,
    pub libelle: String,
    pub commande: String,
    /// Programme lancé (`ImagePath`).
    pub programme: Option<PathBuf>,
    /// Fichier jugé : DLL d'un service `svchost`, sinon le programme.
    pub cible: Option<PathBuf>,
    /// Lancement réel, si la commande passe par un relais ou un
    /// interpréteur.
    pub detour: Option<Lancement>,
    /// Fichier rangé dans le dossier de Windows : à ignorer s'il est signé
    /// par Microsoft ([`composant_de_windows`]).
    pub dans_windows: bool,
    pub type_demarrage: &'static str,
    pub compte: Option<String>,
}

/// Composant de Windows, à ne pas lister : dans son dossier **et** signé par
/// Microsoft.
pub fn composant_de_windows(s: &ServiceLu, info: &InfoFichier) -> bool {
    s.dans_windows
        && info.signature == EtatSignature::Valide
        && regles::signataire_microsoft(info.signataire.as_deref())
}

fn type_demarrage(start: Option<u64>, differe: bool) -> &'static str {
    match start {
        Some(2) if differe => type_demarrage::AUTOMATIQUE_DIFFERE,
        Some(2) => type_demarrage::AUTOMATIQUE,
        Some(3) => type_demarrage::MANUEL,
        Some(4) => type_demarrage::DESACTIVE,
        _ => type_demarrage::INCONNU,
    }
}

/// Chemin absolu d'une valeur `ServiceDll` (`%SystemRoot%\…`, guillemets).
fn chemin_dll(valeur: &str, env: &Environnement) -> Option<PathBuf> {
    let developpee = developper(valeur.trim().trim_matches('"'), env);
    est_absolu(&developpee).then(|| vers_chemin(&developpee))
}

/// Lancement réel d'un service qui passe par un relais ou un interpréteur,
/// et s'il reste dans le dossier de Windows. `None` : service ordinaire.
fn detour(commande: &str, env: &Environnement) -> Option<(Lancement, bool)> {
    let windows = env.systeme.windows.as_deref();
    let commande = normaliser_service(commande);
    relais::denouer(&commande, env, &existe)
        .into_iter()
        .filter(|l| l.relais.is_some() || l.interpreteur.is_some() || !l.direct())
        .map(|l| {
            let interne = l.interpreteur.is_none()
                && l.direct()
                && l.cible
                    .as_deref()
                    .is_some_and(|c| windows.is_some_and(|w| est_sous(c, w)));
            (l, interne)
        })
        .max_by_key(|(l, interne)| (!interne, regles::suspect(&regles::evaluer(l, env))))
}

/// Services Win32, triés par nom. Ceux de Windows y sont : seule leur
/// signature permet de les écarter ([`composant_de_windows`]).
pub fn lire(env: &Environnement, avertissements: &mut Vec<Avertissement>) -> Vec<ServiceLu> {
    let registre = &env.registre;
    let sous = match registre.sous_cles(Ruche::Machine, CLE_SERVICES) {
        Ok(Some(s)) => s,
        Ok(None) => return Vec::new(),
        Err(e) => {
            avertissements.push(Avertissement::new(
                codes::REGISTRE_ILLISIBLE,
                Some(format!("HKLM\\{CLE_SERVICES}")),
                e.to_string(),
            ));
            return Vec::new();
        }
    };
    let windows = env.systeme.windows.as_deref();
    let mut lus = Vec::new();
    let mut illisibles = 0usize;
    for nom in sous {
        let chemin = format!("{CLE_SERVICES}\\{nom}");
        let entier = |n: &str| {
            registre
                .valeur_entier(Ruche::Machine, &chemin, n)
                .ok()
                .flatten()
        };
        let Some(genre) = entier("Type") else {
            continue;
        };
        if genre & TYPE_WIN32 == 0 || genre & TYPE_INSTANCE_UTILISATEUR != 0 {
            continue;
        }
        let valeurs = match registre.valeurs_texte(Ruche::Machine, &chemin) {
            Ok(Some(v)) => v,
            Ok(None) => continue,
            Err(_) => {
                illisibles += 1;
                continue;
            }
        };
        let texte = |n: &str| {
            valeurs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(n))
                .map(|(_, v)| v.trim().to_owned())
                .filter(|v| !v.is_empty())
        };
        let Some(commande) = texte("ImagePath") else {
            continue;
        };
        let programme = chemin_de_service(&commande, env);
        let hote = programme
            .as_deref()
            .and_then(nom_fichier)
            .is_some_and(|n| n == "svchost.exe");
        let dll = hote
            .then(|| {
                registre
                    .valeur_texte(
                        Ruche::Machine,
                        &format!("{chemin}\\Parameters"),
                        "ServiceDll",
                    )
                    .ok()
                    .flatten()
                    .or_else(|| texte("ServiceDll"))
            })
            .flatten()
            .and_then(|v| chemin_dll(&v, env));
        // Service qui passe par `cmd`, PowerShell… : ce qui est lancé
        // compte, pas le relais de Windows. Le plus douteux est retenu.
        let detour = (dll.is_none() && programme.is_some())
            .then(|| detour(&commande, env))
            .flatten();
        let (cible, dans_windows) = match &detour {
            Some((l, interne)) => (l.cible.clone(), *interne),
            None => {
                // Chemin relatif au lanceur : non listé.
                let Some(fichier) = dll.or_else(|| programme.clone()) else {
                    continue;
                };
                let dans_windows = windows.is_some_and(|w| est_sous(&fichier, w));
                (Some(fichier), dans_windows)
            }
        };
        // Un nom affiché en ressource (`@%SystemRoot%\…dll,-100`) ne se
        // résout pas sans charger la DLL : on garde le nom du service.
        let libelle = texte("DisplayName")
            .filter(|d| !d.starts_with('@'))
            .unwrap_or_else(|| nom.clone());
        lus.push(ServiceLu {
            libelle,
            commande,
            programme,
            cible,
            detour: detour.map(|(l, _)| l),
            dans_windows,
            type_demarrage: type_demarrage(entier("Start"), entier("DelayedAutostart") == Some(1)),
            compte: texte("ObjectName"),
            nom,
        });
    }
    if illisibles > 0 {
        avertissements.push(Avertissement::new(
            codes::REGISTRE_ILLISIBLE,
            Some(format!("HKLM\\{CLE_SERVICES}")),
            format!("{illisibles} sous-clé(s) illisible(s)"),
        ));
    }
    lus
}

/// Motifs et verdict d'un service, d'après sa signature et les règles de
/// suspicion du démarrage (dossier personnel, dossier temporaire, script,
/// imitation d'un composant de Windows).
pub fn juger(s: &ServiceLu, info: &InfoFichier, env: &Environnement) -> (Verdict, Vec<Motif>) {
    let lancement = match &s.detour {
        Some(l) => Lancement {
            signature: Some(info.signature),
            ..l.clone()
        },
        None => Lancement {
            programme: s.programme.clone(),
            cible: s.cible.clone(),
            signature: Some(info.signature),
            ..Lancement::default()
        },
    };
    let mut liste = regles::evaluer(&lancement, env);
    // Un service non signé est signalé où qu'il soit : le dossier n'ajoute
    // rien, et le motif du service donne la bonne marche à suivre.
    liste.retain(|m| m.code != regles::code::NON_SIGNE_HORS_PROGRAMMES);
    // La règle « non signé dans un dossier personnel » dit déjà l'essentiel.
    let deja = liste
        .iter()
        .any(|m| m.code == regles::code::NON_SIGNE_DOSSIER_UTILISATEUR);
    let propre = match info.signature {
        EtatSignature::NonSigne if !deja => Some(motifs::SERVICE_NON_SIGNE),
        EtatSignature::Invalide if !deja => Some(motifs::SERVICE_SIGNATURE_INVALIDE),
        _ => None,
    };
    if let Some(code) = propre {
        liste.insert(
            0,
            Motif {
                code: code.to_owned(),
                source: None,
            },
        );
    }
    let mut vus = BTreeSet::new();
    liste.retain(|m| vus.insert(m.code.clone()));
    let verdict = if regles::suspect(&liste) {
        Verdict::AVerifier
    } else if info.signature == EtatSignature::Valide && lancement.direct() {
        Verdict::Ok
    } else {
        Verdict::NonEvalue
    };
    (verdict, liste)
}

/// Élément d'un service.
pub fn decrire(s: &ServiceLu, info: &InfoFichier, present: bool, env: &Environnement) -> Element {
    let cle = CleElement::nouvelle(Genre::Service, &[&s.nom.to_lowercase()]);
    let mut e = Element::nouveau(cle, Genre::Service, s.libelle.clone())
        .attribut_suivi(attr::COMMANDE, s.commande.as_str())
        .attribut_suivi(
            attr::CIBLE,
            s.cible
                .as_deref()
                .map(|c| Valeur::Texte(env.chemin_affiche(c)))
                .unwrap_or(Valeur::Inconnu),
        )
        .attribut_suivi(attr::SIGNATURE, info.signature.code())
        .attribut_suivi(
            attr::EDITEUR,
            info.signataire
                .clone()
                .map(Valeur::Texte)
                .unwrap_or(Valeur::Inconnu),
        )
        .attribut_suivi(attr::TYPE_DEMARRAGE, s.type_demarrage)
        .attribut(attr::NOM_SERVICE, s.nom.as_str())
        .attribut(attr::FICHIER_PRESENT, present);
    if info.signataire.is_none()
        && let Some(d) = &info.editeur_declare
    {
        e = e.attribut(attr::EDITEUR_DECLARE, d.as_str());
    }
    if let Some(c) = &s.compte {
        e = e.attribut(attr::COMPTE, c.as_str());
    }
    let (verdict, liste) = juger(s, info, env);
    e.verdict = verdict;
    e.motifs = liste;
    e
}
