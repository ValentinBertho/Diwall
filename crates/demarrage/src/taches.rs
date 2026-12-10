//! Définition d'une tâche planifiée, lue depuis son fichier XML
//! (`%SystemRoot%\System32\Tasks\…`) (VIG-21).
//!
//! Pourquoi les fichiers et pas l'API COM `ITaskService` : pas de COM à
//! écrire en `unsafe` (windows-sys n'expose pas les interfaces COM, et la
//! crate `windows` alourdirait l'exe), et tout se teste sur fixtures. Le prix :
//! sans droits administrateur, certains fichiers sont illisibles ; ils sont
//! comptés et signalés par un seul avertissement.

use std::collections::BTreeSet;

use crate::xml::{self, ErreurXml, Noeud};

/// Action d'une tâche.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    /// Lance un programme.
    Exec {
        commande: String,
        arguments: Option<String>,
    },
    /// Charge un objet COM (DLL désignée par le registre).
    ComHandler { clsid: String },
    /// Autre action (courriel, message : obsolètes), nom de l'élément XML.
    Autre(String),
}

/// Ce qui est retenu d'une tâche.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tache {
    pub auteur: Option<String>,
    /// Codes des déclencheurs actifs (`ouvertureSession`, `demarrage`…).
    pub declencheurs: BTreeSet<String>,
    pub actions: Vec<Action>,
    pub active: bool,
    pub masquee: bool,
    pub privileges_eleves: bool,
}

/// Code stable d'un déclencheur (traduit par l'interface).
fn code_declencheur(nom: &str) -> String {
    match nom {
        "LogonTrigger" => "ouvertureSession",
        "BootTrigger" => "demarrage",
        "TimeTrigger" => "horaire",
        "CalendarTrigger" => "calendrier",
        "IdleTrigger" => "inactivite",
        "EventTrigger" => "evenement",
        "RegistrationTrigger" => "enregistrement",
        "SessionStateChangeTrigger" => "changementSession",
        "WnfStateChangeTrigger" => "etatSysteme",
        autre => return autre.to_owned(),
    }
    .to_owned()
}

fn booleen(n: &Noeud, chemin: &[&str], defaut: bool) -> bool {
    match n.texte_de(chemin).as_deref() {
        Some("true" | "1") => true,
        Some("false" | "0") => false,
        _ => defaut,
    }
}

/// Lit une tâche depuis le contenu brut de son fichier.
pub fn lire(octets: &[u8]) -> Result<Tache, ErreurXml> {
    let racine = xml::analyser(&xml::decoder(octets)?)?;
    if !racine.nom.eq_ignore_ascii_case("Task") {
        return Err(ErreurXml::MalForme("racine"));
    }
    let declencheurs = racine
        .enfant("Triggers")
        .map(|d| {
            d.enfants
                .iter()
                .filter(|t| booleen(t, &["Enabled"], true))
                .map(|t| code_declencheur(&t.nom))
                .collect()
        })
        .unwrap_or_default();
    let actions = racine
        .enfant("Actions")
        .map(|a| {
            a.enfants
                .iter()
                .map(|e| match e.nom.as_str() {
                    "Exec" => Action::Exec {
                        commande: e.texte_de(&["Command"]).unwrap_or_default(),
                        arguments: e.texte_de(&["Arguments"]),
                    },
                    "ComHandler" => Action::ComHandler {
                        clsid: e.texte_de(&["ClassId"]).unwrap_or_default(),
                    },
                    autre => Action::Autre(autre.to_owned()),
                })
                .collect()
        })
        .unwrap_or_default();
    let privileges_eleves = racine.enfant("Principals").is_some_and(|p| {
        p.enfants.iter().any(|pr| {
            pr.texte_de(&["RunLevel"]).as_deref() == Some("HighestAvailable")
                || pr.texte_de(&["UserId"]).is_some_and(|u| {
                    matches!(
                        u.to_ascii_uppercase().as_str(),
                        "S-1-5-18" | "SYSTEM" | "NT AUTHORITY\\SYSTEM"
                    )
                })
        })
    });
    Ok(Tache {
        auteur: racine.texte_de(&["RegistrationInfo", "Author"]),
        declencheurs,
        actions,
        active: booleen(&racine, &["Settings", "Enabled"], true),
        masquee: booleen(&racine, &["Settings", "Hidden"], false),
        privileges_eleves,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utf16(s: &str) -> Vec<u8> {
        let mut o = vec![0xFF, 0xFE];
        o.extend(s.encode_utf16().flat_map(|u| u.to_le_bytes()));
        o
    }

    #[test]
    fn tache_complete() {
        let t = lire(&utf16(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo><Author>Outil</Author></RegistrationInfo>
  <Triggers>
    <LogonTrigger/>
    <TimeTrigger><Enabled>false</Enabled></TimeTrigger>
    <CalendarTrigger><ScheduleByDay/></CalendarTrigger>
  </Triggers>
  <Principals><Principal id="Author"><RunLevel>HighestAvailable</RunLevel></Principal></Principals>
  <Settings><Enabled>false</Enabled><Hidden>true</Hidden></Settings>
  <Actions Context="Author">
    <Exec><Command>%LOCALAPPDATA%\Outil\maj.exe</Command><Arguments>/silencieux</Arguments></Exec>
    <ComHandler><ClassId>{0000-1}</ClassId></ComHandler>
    <SendEmail/>
  </Actions>
</Task>"#,
        ))
        .unwrap_or_default();
        assert_eq!(t.auteur.as_deref(), Some("Outil"));
        assert_eq!(
            t.declencheurs
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["calendrier", "ouvertureSession"]
        );
        assert!(!t.active && t.masquee && t.privileges_eleves);
        assert_eq!(
            t.actions,
            [
                Action::Exec {
                    commande: "%LOCALAPPDATA%\\Outil\\maj.exe".into(),
                    arguments: Some("/silencieux".into())
                },
                Action::ComHandler {
                    clsid: "{0000-1}".into()
                },
                Action::Autre("SendEmail".into()),
            ]
        );
    }

    #[test]
    fn valeurs_par_defaut_et_erreurs() {
        let t = lire(b"<Task><Actions><Exec><Command>a.exe</Command></Exec></Actions></Task>");
        let t = t.unwrap_or_default();
        assert!(t.active && !t.masquee && !t.privileges_eleves);
        assert!(t.declencheurs.is_empty());
        assert_eq!(lire(b"<Autre/>"), Err(ErreurXml::MalForme("racine")));
        assert!(lire(b"\xFF\xFE\x00").is_err());
    }
}
