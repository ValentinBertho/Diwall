//! Définition de la tâche planifiée, au format XML du Planificateur de
//! tâches (schéma `http://schemas.microsoft.com/windows/2004/02/mit/task`).
//!
//! Pourquoi un XML plutôt que les options de `schtasks /Create /SC MONTHLY` :
//! seul le XML permet de fixer `StartWhenAvailable` (rattraper le rappel si
//! le PC était éteint ce jour-là), d'autoriser le lancement sur batterie et
//! de retirer la limite de durée (Diwall est une fenêtre, pas un service).
//! Le texte est entièrement construit ici, à partir de valeurs validées :
//! aucune saisie de l'utilisateur, aucun nom d'utilisateur (la tâche est
//! enregistrée pour le compte qui l'appelle).

use std::path::{Path, PathBuf};

use crate::date::Date;

/// Nom complet de la tâche : dossier `\Diwall\` du Planificateur, nom
/// demandé par le cahier (3.5). Diwall ne crée, ne vérifie et ne supprime
/// **que** cette tâche, par son nom exact (et l'ancienne ci-dessous).
pub const NOM_TACHE: &str = r"\Diwall\Diwall – rappel d'analyse";

/// Nom de la tâche avant le lot 3.5 (v0.1.3 et antérieures) : supprimée
/// quand la nouvelle est créée, pour ne jamais laisser deux rappels.
pub const ANCIEN_NOM_TACHE: &str = r"\Diwall\Rappel mensuel";

/// Fréquence du rappel (cahier 3.5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Frequence {
    #[default]
    Mensuelle,
    Hebdomadaire,
}

const JOURS_SEMAINE: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Argument passé à l'exe par la tâche.
pub const ARGUMENT_RAPPEL: &str = "--rappel";

/// Heure locale du déclenchement (le PC est souvent allumé en fin de matinée ;
/// sinon `StartWhenAvailable` rattrape au démarrage suivant).
const HEURE: &str = "11:00:00";

/// Ce qui sera enregistré dans le Planificateur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionTache {
    /// Exe lancé par la tâche (chemin absolu de l'exe courant).
    pub executable: PathBuf,
    /// Premier jour de validité ; le jour du mois (ou de la semaine) du
    /// rappel en découle.
    pub debut: Date,
    pub frequence: Frequence,
}

impl DefinitionTache {
    /// Jour du mois du rappel : borné à 28 pour exister tous les mois
    /// (un déclencheur au 31 sauterait les mois courts).
    pub fn jour_du_mois(&self) -> u32 {
        self.debut.jour.clamp(1, 28)
    }

    /// Déclencheur selon la fréquence.
    fn calendrier(&self) -> String {
        match self.frequence {
            Frequence::Mensuelle => format!(
                "<ScheduleByMonth>
        <DaysOfMonth>
          <Day>{}</Day>
        </DaysOfMonth>
        <Months>
          <January /><February /><March /><April /><May /><June /><July /><August /><September /><October /><November /><December />
        </Months>
      </ScheduleByMonth>",
                self.jour_du_mois()
            ),
            Frequence::Hebdomadaire => format!(
                "<ScheduleByWeek>
        <DaysOfWeek>
          <{} />
        </DaysOfWeek>
        <WeeksInterval>1</WeeksInterval>
      </ScheduleByWeek>",
                JOURS_SEMAINE
                    .get(self.debut.jour_semaine() as usize)
                    .copied()
                    .unwrap_or("Monday")
            ),
        }
    }

    /// Document XML de la tâche.
    pub fn xml(&self) -> String {
        let commande = echapper(&self.executable.to_string_lossy());
        let debut = match self.frequence {
            Frequence::Mensuelle => Date {
                jour: self.jour_du_mois(),
                ..self.debut
            },
            Frequence::Hebdomadaire => self.debut,
        };
        let description = match self.frequence {
            Frequence::Mensuelle => "Rappel mensuel",
            Frequence::Hebdomadaire => "Rappel hebdomadaire",
        };
        format!(
            r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>Diwall</Author>
    <Description>{description} de Diwall, activé par l'utilisateur. Se désactive depuis Diwall (menu Plus d'options).</Description>
    <URI>{nom}</URI>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger>
      <StartBoundary>{debut}T{HEURE}</StartBoundary>
      <Enabled>true</Enabled>
      {calendrier}
    </CalendarTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT0S</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{commande}</Command>
      <Arguments>{ARGUMENT_RAPPEL}</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
            nom = echapper(NOM_TACHE),
            debut = debut.iso(),
            calendrier = self.calendrier(),
        )
    }

    /// Le XML encodé comme l'attend `schtasks /XML` : UTF-16 LE avec BOM
    /// (l'encodage déclaré dans l'en-tête).
    pub fn xml_utf16(&self) -> Vec<u8> {
        let mut octets = vec![0xFF, 0xFE];
        for u in self.xml().encode_utf16() {
            octets.extend_from_slice(&u.to_le_bytes());
        }
        octets
    }
}

/// Échappement XML des cinq caractères réservés.
fn echapper(s: &str) -> String {
    let mut r = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => r.push_str("&amp;"),
            '<' => r.push_str("&lt;"),
            '>' => r.push_str("&gt;"),
            '"' => r.push_str("&quot;"),
            '\'' => r.push_str("&apos;"),
            c => r.push(c),
        }
    }
    r
}

/// L'exe peut-il être confié à une tâche ? Chemin absolu, sans guillemet ni
/// caractère de contrôle (on ne passe jamais par un shell, mais le
/// Planificateur reconstruit une ligne de commande).
pub fn executable_valide(chemin: &Path) -> bool {
    let texte = chemin.to_string_lossy();
    crate::emplacement::est_absolu_windows(&texte)
        && !texte.contains('"')
        && !texte.chars().any(char::is_control)
        && texte.len() < 32_768
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn definition(chemin: &str, jour: u32) -> DefinitionTache {
        DefinitionTache {
            executable: PathBuf::from(chemin),
            debut: Date {
                annee: 2026,
                mois: 12,
                jour,
            },
            frequence: Frequence::Mensuelle,
        }
    }

    #[test]
    fn xml_hebdomadaire() {
        let d = DefinitionTache {
            frequence: Frequence::Hebdomadaire,
            ..definition(r"C:\Outils\Diwall.exe", 16)
        };
        let xml = d.xml();
        assert!(xml.contains("<Wednesday />"));
        assert!(xml.contains("<WeeksInterval>1</WeeksInterval>"));
        assert!(xml.contains("<StartBoundary>2026-12-16T11:00:00</StartBoundary>"));
        assert!(!xml.contains("ScheduleByMonth"));
        assert!(xml.contains("Rappel hebdomadaire de Diwall"));
    }

    #[test]
    fn xml_mensuel_sans_elevation() {
        let xml = definition(r"C:\Outils\Diwall.exe", 11).xml();
        assert!(xml.contains("<Day>11</Day>"));
        assert!(xml.contains("<StartBoundary>2026-12-11T11:00:00</StartBoundary>"));
        assert!(xml.contains("<StartWhenAvailable>true</StartWhenAvailable>"));
        assert!(xml.contains("<LogonType>InteractiveToken</LogonType>"));
        assert!(xml.contains("<RunLevel>LeastPrivilege</RunLevel>"));
        assert!(!xml.contains("HighestAvailable"));
        // Aucun compte nommé : la tâche appartient à qui l'enregistre.
        assert!(!xml.contains("<UserId>"));
        assert!(xml.contains(r"<Command>C:\Outils\Diwall.exe</Command>"));
        assert!(xml.contains("<Arguments>--rappel</Arguments>"));
        assert!(xml.contains(r"<URI>\Diwall\Diwall – rappel d&apos;analyse</URI>"));
        // Les douze mois.
        assert_eq!(xml.matches(" /><").count() + 1, 12);
    }

    #[test]
    fn jour_borne_a_28() {
        let d = definition(r"C:\D.exe", 31);
        assert_eq!(d.jour_du_mois(), 28);
        assert!(d.xml().contains("<StartBoundary>2026-12-28T"));
    }

    #[test]
    fn chemin_echappe() {
        let xml = definition(r"C:\R&D <x>\Diwall's.exe", 3).xml();
        assert!(xml.contains(r"<Command>C:\R&amp;D &lt;x&gt;\Diwall&apos;s.exe</Command>"));
    }

    #[test]
    fn utf16_avec_bom() {
        let octets = definition(r"C:\D.exe", 3).xml_utf16();
        assert_eq!(&octets[..4], &[0xFF, 0xFE, b'<', 0]);
        assert_eq!(octets.len() % 2, 0);
    }

    #[test]
    fn executables_refuses() {
        assert!(executable_valide(Path::new(r"C:\Outils\Diwall.exe")));
        assert!(executable_valide(Path::new(
            r"\\serveur\partage\Diwall.exe"
        )));
        assert!(!executable_valide(Path::new(r"Diwall.exe")));
        assert!(!executable_valide(Path::new(r#"C:\a"b\Diwall.exe"#)));
        assert!(!executable_valide(Path::new("C:\\a\nb\\Diwall.exe")));
    }
}
