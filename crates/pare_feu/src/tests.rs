#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::sync::Arc;

use noyau::RegistreMemoire;

use super::*;

fn env() -> Environnement {
    Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()))
}

#[test]
fn lecture_d_une_regle() {
    let r = analyser_regle(
        "v2.33|Action=Allow|Active=TRUE|Dir=In|Protocol=6|LPort=5900|LPort=5901|App=%ProgramFiles%\\VNC\\vnc.exe|Name=VNC|",
    )
    .unwrap();
    assert!(r.ouvre_en_entree());
    assert!(!r.integree());
    assert_eq!(r.ports_locaux, ["5900", "5901"]);
    assert_eq!(r.protocole.as_deref(), Some("6"));
    assert_eq!(r.description(&env()), r"%ProgramFiles%\VNC\vnc.exe");

    let sortante = analyser_regle("v2.10|Action=Allow|Active=TRUE|Dir=Out|Name=x|").unwrap();
    assert!(!sortante.ouvre_en_entree());
    let bloquee = analyser_regle("v2.10|Action=Block|Active=TRUE|Dir=In|Name=x|").unwrap();
    assert!(!bloquee.ouvre_en_entree());
    let inactive = analyser_regle("v2.10|Action=Allow|Active=FALSE|Dir=In|Name=x|").unwrap();
    assert!(!inactive.ouvre_en_entree());
    assert_eq!(analyser_regle("pas une règle"), None);
    assert_eq!(analyser_regle(""), None);
}

#[test]
fn regles_ajoutees_seulement() {
    let e = env();
    let ajoutee = |t: &str| analyser_regle(t).unwrap().entree_ajoutee(&e);
    // Livrée avec Windows (nom en ressource) ou programme de Windows : non.
    assert!(!ajoutee(
        "v2.33|Action=Allow|Active=TRUE|Dir=In|App=%SystemRoot%\\system32\\svchost.exe|Name=@FirewallAPI.dll,-28502|"
    ));
    assert!(!ajoutee(
        "v2.33|Action=Allow|Active=TRUE|Dir=In|App=%SystemRoot%\\system32\\x.exe|Name=Partage|"
    ));
    // Programme hors de Windows, ou ports seuls : oui.
    assert!(ajoutee(
        "v2.33|Action=Allow|Active=TRUE|Dir=In|App=%LOCALAPPDATA%\\Jeu\\jeu.exe|Name=Jeu|"
    ));
    assert!(ajoutee(
        "v2.33|Action=Allow|Active=TRUE|Dir=In|Protocol=17|LPort=3389|Name=x|"
    ));
}

#[test]
fn descriptions_sans_donnee_personnelle() {
    let e = env();
    let d = |t: &str| analyser_regle(t).unwrap().description(&e);
    assert_eq!(
        d("v2.33|Action=Allow|Active=TRUE|Dir=In|App=/r/AppData/Outil/o.exe|Name=x|"),
        r"%APPDATA%\Outil\o.exe"
    );
    assert_eq!(d("v2.33|Dir=In|Svc=Partage|Name=x|"), "service Partage");
    assert_eq!(
        d("v2.33|Dir=In|Protocol=6|LPort=3389|Name=x|"),
        "port 3389 TCP"
    );
    assert_eq!(d("v2.33|Dir=In|Name=x|"), "*");
}

const DOMAINE: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\DomainProfile";
const PRIVE: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\StandardProfile";
const PUBLIC: &str =
    r"SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\PublicProfile";

#[test]
fn etat_par_profil_et_strategie() {
    let mut avert = Vec::new();
    // Rien d'écrit : activé partout.
    let e = etat_profils(&RegistreMemoire::new(), &mut avert);
    assert!(e.lu && e.desactives.is_empty());

    let r = RegistreMemoire::new()
        .avec_entier(Ruche::Machine, DOMAINE, "EnableFirewall", 1)
        .avec_entier(Ruche::Machine, PRIVE, "EnableFirewall", 0)
        .avec_entier(Ruche::Machine, PUBLIC, "EnableFirewall", 1)
        // La stratégie l'emporte : public coupé, privé réactivé.
        .avec_entier(
            Ruche::Machine,
            r"SOFTWARE\Policies\Microsoft\WindowsFirewall\PublicProfile",
            "EnableFirewall",
            0,
        )
        .avec_entier(
            Ruche::Machine,
            r"SOFTWARE\Policies\Microsoft\WindowsFirewall\PrivateProfile",
            "EnableFirewall",
            1,
        );
    let e = etat_profils(&r, &mut avert);
    assert_eq!(e.desactives, [Profil::Public]);
    assert_eq!(e.par_strategie, [Profil::Public]);
    assert!(avert.is_empty());
}

#[test]
fn cles_illisibles() {
    let r = RegistreMemoire::new()
        .avec_cle_illisible(Ruche::Machine, PUBLIC)
        .avec_cle_illisible(Ruche::Machine, &format!(r"{CLE_POLITIQUE}\FirewallRules"));
    let mut avert = Vec::new();
    assert!(!etat_profils(&r, &mut avert).lu);
    let (regles, lu) = lire_regles(&r, &mut avert);
    assert!(regles.is_empty() && !lu);
    assert_eq!(avert.len(), 2);
}

#[test]
fn regles_des_deux_sources() {
    let r = RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{CLE_POLITIQUE}\FirewallRules"),
            "{1}",
            "v2.33|Action=Allow|Active=TRUE|Dir=In|LPort=80|Name=a|",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{CLE_POLITIQUE}\FirewallRules"),
            "{2}",
            "illisible",
        )
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{CLE_STRATEGIES}\FirewallRules"),
            "{3}",
            "v2.33|Action=Allow|Active=TRUE|Dir=In|LPort=443|Name=b|",
        );
    let mut avert = Vec::new();
    let (regles, lu) = lire_regles(&r, &mut avert);
    assert!(lu);
    assert_eq!(regles.len(), 2);
}

mod robustesse {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        fn aucune_panique(texte in "\\PC{0,200}", app in "\\PC{0,80}") {
            if let Some(r) = analyser_regle(&texte) {
                let _ = r.description(&env());
                let _ = r.entree_ajoutee(&env());
            }
            let t = format!("v2.33|Action=Allow|Active=TRUE|Dir=In|App={app}|LPort={app}|");
            let r = analyser_regle(&t).unwrap();
            let _ = r.description(&env());
            let _ = r.entree_ajoutee(&env());
        }
    }
}
