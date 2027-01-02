//! Services Windows (`HKLM\SYSTEM\CurrentControlSet\Services`).
//!
//! Seuls les services Win32 (processus propre ou partagé) sont relus ; les
//! pilotes sont écartés, comme les instances de services par utilisateur (nom
//! suffixé d'un identifiant de session, qui change à chaque ouverture) si
//! elles sont la copie fidèle de leur modèle, qui est lu. Le
//! fichier jugé est le programme lancé, ou la DLL chargée pour un service
//! hébergé par `svchost.exe` (`Parameters\ServiceDll`). Un service dont ce
//! fichier est dans le dossier de Windows et signé par Microsoft est un
//! composant du système : il n'est pas listé (décision D14). Le dossier seul
//! ne suffit pas, Action1 s'installe dans `C:\Windows\Action1`.
//!
//! Tout autre service est listé (décision D21), y compris celui dont Diwall
//! ne trouve pas le fichier : « Non évalué » plutôt que passé sous silence.
//! La signature d'un fichier de Windows ne blanchit ni ce qu'il lance
//! (`cmd`, `rundll32`), ni un `svchost.exe` posé ailleurs qu'à sa place.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use demarrage::ligne_commande::{
    chemin_de_service, decouper, developper, est_absolu, est_sous, existe, nom_fichier,
    normaliser_service, resoudre_programme, vers_chemin,
};
use demarrage::regles::{self, Lancement};
use demarrage::relais;
use noyau::{
    Avertissement, CleElement, Element, Environnement, EtatSignature, Genre, InfoFichier, Motif,
    Ruche, SousClesIllisibles, Valeur, Verdict,
};

use crate::{attr, motifs, type_demarrage};

pub const CLE_SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

/// Bits de `Type` : service dans son propre processus ou partagé.
const TYPE_WIN32: u64 = 0x10 | 0x20;
/// Bit de `Type` : service par utilisateur (modèle et instances).
const TYPE_PAR_UTILISATEUR: u64 = 0x40;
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
    /// interpréteur, ou si ce qu'il charge n'a pas pu être identifié.
    pub detour: Option<Lancement>,
    /// Autres lancements de la même commande (`cmd /c a & b`) : chacun est
    /// jugé ([`ServiceLu::variantes`]).
    pub autres: Vec<Lancement>,
    /// Programme nommé `svchost.exe`, ailleurs qu'à la place de celui de
    /// Windows.
    pub faux_hote: bool,
    /// Fichier rangé dans le dossier de Windows : à ignorer s'il est signé
    /// par Microsoft ([`composant_de_windows`]).
    pub dans_windows: bool,
    pub type_demarrage: &'static str,
    pub compte: Option<String>,
}

impl ServiceLu {
    /// Le même service, une fois par fichier qu'il lance.
    pub fn variantes(&self) -> Vec<ServiceLu> {
        let seul = ServiceLu {
            autres: Vec::new(),
            ..self.clone()
        };
        let autres = self.autres.iter().map(|l| ServiceLu {
            cible: l.cible.clone(),
            detour: Some(l.clone()),
            ..seul.clone()
        });
        std::iter::once(seul.clone()).chain(autres).collect()
    }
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

/// DLL d'un service hébergé par `svchost.exe`.
enum Dll {
    Fichier(PathBuf),
    /// Aucune n'est déclarée : `svchost` ne charge rien.
    Absente,
    /// Déclarée, mais refusée à la lecture ou introuvable.
    Inconnue,
}

/// `ServiceDll` (`%SystemRoot%\…`, guillemets, ou nom seul cherché dans
/// `System32`), dans `Parameters`, sinon dans la clé du service.
fn lire_dll(
    chemin: &str,
    dans_la_cle: Option<String>,
    env: &Environnement,
    illisibles: &mut SousClesIllisibles,
) -> Dll {
    let parametres = format!("{chemin}\\Parameters");
    let valeur = match env
        .registre
        .valeur_texte(Ruche::Machine, &parametres, "ServiceDll")
    {
        Ok(v) => v.or(dans_la_cle),
        Err(e) => {
            illisibles.noter(Ruche::Machine, &e);
            return Dll::Inconnue;
        }
    };
    let Some(valeur) = valeur else {
        return Dll::Absente;
    };
    let developpee = developper(valeur.trim().trim_matches('"'), env);
    resoudre_programme(&developpee, env, &existe).map_or(Dll::Inconnue, Dll::Fichier)
}

/// Commande dont le programme est un chemin complet, si possible. Le
/// gestionnaire de services part de `System32` : `system32\x.exe` et
/// `x\y.exe` y désignent un fichier précis. L'extension peut manquer.
fn completer(commande: &str, env: &Environnement) -> String {
    let normalisee = normaliser_service(commande);
    let c = decouper(&developper(&normalisee, env), &existe);
    let bases: Vec<PathBuf> = if est_absolu(&c.programme) {
        vec![vers_chemin(&c.programme)]
    } else if c.programme.contains(['\\', '/']) {
        let relatif = vers_chemin(&c.programme);
        let windows = env.systeme.windows.iter();
        windows
            .flat_map(|w| [w.join("System32").join(&relatif), w.join(&relatif)])
            .collect()
    } else {
        // Nom seul : cherché par `resoudre_programme`.
        Vec::new()
    };
    let trouve = bases.into_iter().find_map(|b| {
        if existe(&b) {
            return Some(b);
        }
        let exe = PathBuf::from(format!("{}.exe", b.display()));
        (b.extension().is_none() && existe(&exe)).then_some(exe)
    });
    match trouve {
        Some(p) => format!("\"{}\" {}", p.display(), c.arguments),
        None => normalisee,
    }
}

/// Le `svchost.exe` de Windows, à sa place.
fn est_hote_de_windows(programme: &Path, env: &Environnement) -> bool {
    // Dossier de Windows inconnu : rien ne permet de le dire faux.
    env.systeme.windows.as_ref().is_none_or(|w| {
        ["System32", "SysWOW64"].iter().any(|d| {
            let attendu = w.join(d).join("svchost.exe");
            est_sous(programme, &attendu) && est_sous(&attendu, programme)
        })
    })
}

/// Lancements réels d'un service qui passe par un relais ou un interpréteur.
/// Vide : service ordinaire. Aucun service de Windows ne démarre ainsi.
fn detours(commande: &str, env: &Environnement) -> Vec<Lancement> {
    let windows = env.systeme.windows.as_deref();
    // Une DLL introuvable laisse `rundll32` comme cible : ce n'est pas lui
    // qu'il faut juger.
    let charge_dll = |l: &Lancement| {
        l.programme
            .as_deref()
            .and_then(nom_fichier)
            .is_some_and(|n| matches!(n.as_str(), "rundll32.exe" | "regsvr32.exe"))
    };
    relais::denouer(commande, env, &existe)
        .into_iter()
        .filter(|l| {
            l.relais.is_some()
                || l.interpreteur.is_some()
                || !l.direct()
                || l.cible != l.programme
                || charge_dll(l)
        })
        .map(|mut l| {
            // `cmd /c net.exe user …` : avec un outil de Windows, ce sont
            // les arguments qui comptent, et Diwall ne les lit pas.
            l.opaque |= l.interpreteur.is_none()
                && l.cible
                    .as_deref()
                    .is_some_and(|c| windows.is_some_and(|w| est_sous(c, w)));
            l
        })
        .collect()
}

/// Instance d'un service par utilisateur, copie fidèle de son modèle
/// (`CDPUserSvc_1a2b3` pour `CDPUserSvc`) : le modèle est lu à sa place.
/// Le nom et le type seuls ne prouvent rien, ils se choisissent. Windows
/// développe les variables dans l'instance (`C:\Windows\…`), pas dans le
/// modèle (`%SystemRoot%\…`) : la comparaison se fait une fois développé.
fn copie_du_modele(nom: &str, chemin: &str, commande: &str, env: &Environnement) -> bool {
    let registre = &env.registre;
    let comparable = |v: &str| developper(&normaliser_service(v), env).to_lowercase();
    let Some((modele, suffixe)) = nom.rsplit_once('_') else {
        return false;
    };
    if suffixe.is_empty() || !suffixe.bytes().all(|c| c.is_ascii_hexdigit()) {
        return false;
    }
    let chemin_modele = format!("{CLE_SERVICES}\\{modele}");
    let genre = registre.valeur_entier(Ruche::Machine, &chemin_modele, "Type");
    let Ok(Some(genre)) = genre else { return false };
    if genre & TYPE_WIN32 == 0
        || genre & TYPE_PAR_UTILISATEUR == 0
        || genre & TYPE_INSTANCE_UTILISATEUR != 0
    {
        return false;
    }
    let texte = |cle: &str, n: &str| {
        registre
            .valeur_texte(Ruche::Machine, cle, n)
            .map(|v| v.map(|v| comparable(&v)))
    };
    if texte(&chemin_modele, "ImagePath") != Ok(Some(comparable(commande))) {
        return false;
    }
    ["", "\\Parameters"].iter().all(
        |sous| match texte(&format!("{chemin}{sous}"), "ServiceDll") {
            Ok(None) => true,
            Ok(dll) => texte(&format!("{chemin_modele}{sous}"), "ServiceDll") == Ok(dll),
            Err(_) => false,
        },
    )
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
                e.code(Ruche::Machine),
                Some(format!("HKLM\\{CLE_SERVICES}")),
                e.to_string(),
            ));
            return Vec::new();
        }
    };
    let windows = env.systeme.windows.as_deref();
    let mut lus = Vec::new();
    let mut illisibles = SousClesIllisibles::default();
    for nom in sous {
        let chemin = format!("{CLE_SERVICES}\\{nom}");
        let entier = |n: &str| registre.valeur_entier(Ruche::Machine, &chemin, n);
        let genre = match entier("Type") {
            Ok(Some(g)) => g,
            Ok(None) => continue,
            Err(e) => {
                illisibles.noter(Ruche::Machine, &e);
                continue;
            }
        };
        if genre & TYPE_WIN32 == 0 {
            continue;
        }
        let valeurs = match registre.valeurs_texte(Ruche::Machine, &chemin) {
            Ok(Some(v)) => v,
            Ok(None) => continue,
            Err(e) => {
                illisibles.noter(Ruche::Machine, &e);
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
        if genre & TYPE_INSTANCE_UTILISATEUR != 0 && copie_du_modele(&nom, &chemin, &commande, env)
        {
            continue;
        }
        let complete = completer(&commande, env);
        let programme = chemin_de_service(&complete, env).or_else(|| {
            let c = decouper(&developper(&complete, env), &existe);
            resoudre_programme(&c.programme, env, &existe)
        });
        let nomme_hote = programme
            .as_deref()
            .and_then(nom_fichier)
            .is_some_and(|n| n == "svchost.exe");
        let hote = nomme_hote
            && programme
                .as_deref()
                .is_some_and(|p| est_hote_de_windows(p, env));
        let inconnu = || Lancement {
            programme: programme.clone(),
            opaque: true,
            ..Lancement::default()
        };
        // Service qui passe par `cmd`, PowerShell… : ce qui est lancé
        // compte, pas le relais de Windows.
        let mut lancements = Vec::new();
        let mut cible = None;
        if hote {
            match lire_dll(&chemin, texte("ServiceDll"), env, &mut illisibles) {
                Dll::Fichier(dll) => cible = Some(dll),
                Dll::Absente => {}
                Dll::Inconnue => lancements.push(inconnu()),
            }
        } else if programme.is_some() {
            lancements = detours(&complete, env);
            cible = programme.clone();
        } else {
            lancements.push(inconnu());
        }
        let mut lancements = lancements.into_iter();
        let detour = lancements.next();
        if let Some(l) = &detour {
            cible = l.cible.clone();
        }
        let faux_hote = nomme_hote && !hote;
        let dans_windows = detour.is_none()
            && !faux_hote
            && cible
                .as_deref()
                .is_some_and(|c| windows.is_some_and(|w| est_sous(c, w)));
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
            detour,
            autres: lancements.collect(),
            faux_hote,
            dans_windows,
            type_demarrage: type_demarrage(
                entier("Start").ok().flatten(),
                entier("DelayedAutostart") == Ok(Some(1)),
            ),
            compte: texte("ObjectName"),
            nom,
        });
    }
    avertissements.extend(illisibles.avertissement(format!("HKLM\\{CLE_SERVICES}")));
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
    if s.faux_hote {
        liste.push(Motif {
            code: regles::code::IMITATION_WINDOWS.to_owned(),
            source: Some("svchost.exe".to_owned()),
        });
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
        .attribut(
            attr::FICHIER_PRESENT,
            // Fichier non identifié : ne pas le dire absent, le bilan
            // croirait que rien n'est lancé.
            if s.cible.is_none() && s.detour.is_some() {
                Valeur::Inconnu
            } else {
                present.into()
            },
        );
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
