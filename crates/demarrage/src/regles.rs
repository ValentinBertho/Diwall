//! Règles de suspicion des programmes lancés automatiquement (VIG-22).
//!
//! Chaque règle est une fonction pure sur un [`Lancement`] déjà résolu. Elle
//! renvoie au plus un [`Motif`] dont le code est stable ; l'interface le
//! traduit (`motif.<code>`) en une phrase non technique.
//!
//! Ces règles ne concluent jamais « à retirer » : sans base de réputation
//! (VIG-60), elles signalent seulement ce qui mérite un coup d'œil
//! (`Verdict::AVerifier`).

use std::path::{Path, PathBuf};

use noyau::{Environnement, EtatSignature, Motif};

use crate::ligne_commande::{est_sous, nom_fichier};

/// Codes stables des motifs.
pub mod code {
    /// Programme non signé (ou signature invalide) dans un dossier de
    /// l'utilisateur, là où n'importe quel programme peut écrire sans droits.
    pub const NON_SIGNE_DOSSIER_UTILISATEUR: &str = "nonSigneDossierUtilisateur";
    /// Programme non signé (ou signature invalide) rangé ailleurs : ni dans
    /// un dossier de l'utilisateur, ni dans `Program Files`, ni dans Windows
    /// (`C:\ProgramData`, `C:\Users\Public`, autre disque).
    pub const NON_SIGNE_HORS_PROGRAMMES: &str = "nonSigneHorsProgrammes";
    /// Programme lancé depuis le dossier temporaire.
    pub const CHEMIN_TEMPORAIRE: &str = "cheminTemporaire";
    /// Script lancé par un interpréteur (PowerShell, Windows Script Host,
    /// mshta) ou fichier de script lancé directement.
    pub const SCRIPT_INTERPRETE: &str = "scriptInterprete";
    /// Nom d'un composant de Windows hors du dossier de Windows, ou nom à
    /// une lettre près sans signature valide.
    pub const IMITATION_WINDOWS: &str = "imitationWindows";
    /// Nom à une lettre près d'un composant de Windows, mais programme signé
    /// (`service.exe`) : sans doute une coïncidence, à regarder sans urgence.
    pub const NOM_PROCHE_WINDOWS: &str = "nomProcheWindows";
    /// Un programme connu est lancé pour ouvrir ou télécharger une adresse.
    pub const LANCE_ADRESSE: &str = "lanceAdresse";
    /// La commande lance autre chose que Diwall ne sait pas lire : seul, ce
    /// motif donne « Non évalué », pas « À vérifier ».
    pub const LANCEMENT_OPAQUE: &str = "lancementOpaque";
    /// Un programme prend la place d'un outil d'accessibilité de Windows, que
    /// l'écran de connexion peut ouvrir (décision D20). Source : l'outil.
    pub const ACCESSIBILITE_REMPLACEE: &str = "accessibiliteRemplacee";
    /// Le navigateur est lancé avec une extension prise dans un dossier.
    pub const CHARGE_EXTENSION: &str = "chargeExtension";
}

/// Ce qu'une entrée lance, une fois la ligne de commande résolue.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lancement {
    /// Programme lancé (peut être un interpréteur ou un relais).
    pub programme: Option<PathBuf>,
    /// Interpréteur de script reconnu (nom de fichier en minuscules).
    pub interpreteur: Option<String>,
    /// Fichier réellement exécuté : le script, la DLL chargée par
    /// `rundll32`, ou le programme lui-même.
    pub cible: Option<PathBuf>,
    /// Signature de la cible.
    pub signature: Option<EtatSignature>,
    /// Programme par lequel passe la commande (`cmd.exe`), si la cible n'est
    /// pas lancée directement ([`crate::relais`]).
    pub relais: Option<String>,
    /// La commande ouvre ou télécharge une adresse Internet.
    pub adresse: bool,
    /// Navigateur lancé avec une extension prise dans un dossier.
    pub extension: bool,
    /// Le programme lance autre chose, que Diwall ne sait pas lire : jamais
    /// « OK ».
    pub opaque: bool,
}

impl Lancement {
    /// La signature de la cible suffit-elle à juger ce lancement ?
    pub fn direct(&self) -> bool {
        !(self.adresse || self.extension || self.opaque)
    }
}

/// Interpréteurs dont on signale l'usage au démarrage.
pub const INTERPRETEURS: &[&str] = &[
    "powershell.exe",
    "pwsh.exe",
    "wscript.exe",
    "cscript.exe",
    "mshta.exe",
];

/// Programmes que l'écran de connexion peut ouvrir : touches rémanentes,
/// options d'ergonomie, clavier visuel, loupe, narrateur, choix de l'écran.
const OUTILS_ACCESSIBILITE: &[&str] = &[
    "sethc.exe",
    "utilman.exe",
    "osk.exe",
    "magnify.exe",
    "narrator.exe",
    "displayswitch.exe",
    "atbroker.exe",
];

/// Extensions de scripts exécutés par un interpréteur.
const EXTENSIONS_SCRIPT: &[&str] = &["ps1", "vbs", "vbe", "js", "jse", "wsf", "wsh", "hta"];

/// Composants de Windows dont les noms sont souvent imités.
const COMPOSANTS_WINDOWS: &[&str] = &[
    "svchost",
    "csrss",
    "lsass",
    "winlogon",
    "services",
    "smss",
    "wininit",
    "explorer",
    "spoolsv",
    "taskhostw",
    "taskhost",
    "dwm",
    "conhost",
    "rundll32",
    "dllhost",
    "ctfmon",
    "sihost",
    "runtimebroker",
    "searchindexer",
    "searchhost",
    "msiexec",
    "wuauclt",
    "audiodg",
    "fontdrvhost",
    "lsaiso",
    "userinit",
    "regsvr32",
    "taskmgr",
    "powershell",
    "cmd",
    "mshta",
    "wscript",
    "cscript",
    "werfault",
    "smartscreen",
    "securityhealthservice",
];

fn est_script(chemin: &Path) -> bool {
    chemin
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS_SCRIPT.contains(&e.to_ascii_lowercase().as_str()))
}

/// Diwall lancé directement (tâche de rappel) : seul motif, informatif.
/// Avec un interpréteur ou un lanceur, les règles normales s'appliquent.
pub fn est_diwall(l: &Lancement, env: &Environnement) -> bool {
    l.interpreteur.is_none()
        && l.programme.is_some()
        && l.programme == l.cible
        && l.cible.as_deref().is_some_and(|c| env.est_diwall(c))
}

/// Le signataire est-il Microsoft ? Ne vaut que pour une signature valide.
pub fn signataire_microsoft(signataire: Option<&str>) -> bool {
    signataire.is_some_and(|s| s.to_lowercase().contains("microsoft"))
}

/// Règle « non signé hors de Program Files et de Windows » : dossier de
/// l'utilisateur, ou n'importe quel autre endroit du PC (décision D14).
pub fn non_signe(l: &Lancement, env: &Environnement) -> Option<Motif> {
    let cible = l.cible.as_ref()?;
    if !matches!(
        l.signature,
        Some(EtatSignature::NonSigne | EtatSignature::Invalide)
    ) {
        return None;
    }
    // Un script n'est jamais signé au sens Authenticode courant : la règle
    // « script interprété » le couvre déjà.
    if est_script(cible) {
        return None;
    }
    let utilisateur = [&env.profil_utilisateur, &env.local_app_data, &env.app_data];
    // Les dossiers de la machine l'emportent (utile si un profil est placé
    // de façon inhabituelle, et en test où tout est sous une même racine).
    let s = &env.systeme;
    let machine = [&s.windows, &s.program_files, &s.program_files_x86];
    let sous =
        |liste: &[&Option<PathBuf>]| liste.iter().copied().flatten().any(|d| est_sous(cible, d));
    if sous(&machine) {
        return None;
    }
    let code = if sous(&utilisateur) && !sous(&[&s.program_data]) {
        code::NON_SIGNE_DOSSIER_UTILISATEUR
    } else if s.windows.is_some() && s.program_files.is_some() {
        code::NON_SIGNE_HORS_PROGRAMMES
    } else {
        // Dossiers du système inconnus : impossible de dire « ailleurs ».
        return None;
    };
    Some(Motif {
        code: code.into(),
        source: None,
    })
}

/// Règle « lancé depuis le dossier temporaire » (signé ou non : un
/// programme installé n'a pas de raison de démarrer depuis `%TEMP%`).
pub fn chemin_temporaire(l: &Lancement, env: &Environnement) -> Option<Motif> {
    let temp = env.systeme.temp.as_ref()?;
    [&l.cible, &l.programme]
        .into_iter()
        .flatten()
        .any(|p| est_sous(p, temp))
        .then(|| Motif {
            code: code::CHEMIN_TEMPORAIRE.into(),
            source: None,
        })
}

/// Règle « script lancé par PowerShell ou Windows Script Host ».
pub fn script_interprete(l: &Lancement) -> Option<Motif> {
    if let Some(i) = &l.interpreteur {
        return Some(Motif {
            code: code::SCRIPT_INTERPRETE.into(),
            source: Some(i.clone()),
        });
    }
    let cible = l.cible.as_ref()?;
    est_script(cible).then(|| Motif {
        code: code::SCRIPT_INTERPRETE.into(),
        source: nom_fichier(cible),
    })
}

/// Règle « ouvre ou télécharge une adresse Internet ».
pub fn lance_adresse(l: &Lancement) -> Option<Motif> {
    l.adresse.then(|| Motif {
        code: code::LANCE_ADRESSE.into(),
        source: l.programme.as_deref().and_then(nom_fichier),
    })
}

/// Règle « navigateur lancé avec une extension hors de la boutique ».
pub fn charge_extension(l: &Lancement) -> Option<Motif> {
    l.extension.then(|| Motif {
        code: code::CHARGE_EXTENSION.into(),
        source: l.programme.as_deref().and_then(nom_fichier),
    })
}

/// Règle « ce qui est lancé n'a pas pu être lu ».
pub fn lancement_opaque(l: &Lancement) -> Option<Motif> {
    l.opaque.then(|| Motif {
        code: code::LANCEMENT_OPAQUE.into(),
        source: l.programme.as_deref().and_then(nom_fichier),
    })
}

/// Règle « prend la place d'un outil d'accessibilité » : `remplace` est le nom
/// du programme dont la clé porte le débogueur. Ces outils s'ouvrent avant la
/// connexion, avec tous les droits : la signature du remplaçant ne rassure
/// pas (`cmd.exe` est signé par Microsoft).
pub fn accessibilite_remplacee(remplace: &str) -> Option<Motif> {
    OUTILS_ACCESSIBILITE
        .iter()
        .any(|o| o.eq_ignore_ascii_case(remplace))
        .then(|| Motif {
            code: code::ACCESSIBILITE_REMPLACEE.into(),
            source: Some(remplace.to_owned()),
        })
}

/// Y a-t-il un motif de méfiance, et pas seulement un lancement illisible ?
pub fn suspect(motifs: &[Motif]) -> bool {
    motifs.iter().any(|m| m.code != code::LANCEMENT_OPAQUE)
}

/// Distance de Damerau-Levenshtein restreinte, bornée à `max + 1`.
fn distance(a: &str, b: &str, max: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > max {
        return max + 1;
    }
    let mut lignes = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, ligne) in lignes.iter_mut().enumerate() {
        ligne[0] = i;
    }
    for (j, case) in lignes[0].iter_mut().enumerate() {
        *case = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cout = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (lignes[i - 1][j] + 1)
                .min(lignes[i][j - 1] + 1)
                .min(lignes[i - 1][j - 1] + cout);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(lignes[i - 2][j - 2] + 1);
            }
            lignes[i][j] = v;
        }
    }
    lignes[a.len()][b.len()].min(max + 1)
}

/// Remplace les chiffres souvent pris pour des lettres (`svch0st`, `1sass`).
fn sans_homoglyphes(nom: &str) -> String {
    nom.chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '3' => 'e',
            '5' => 's',
            c => c,
        })
        .collect()
}

/// Composant de Windows imité par ce nom (sans extension, minuscules), et
/// s'il s'agit du nom exact.
fn composant_imite(base: &str) -> Option<(&'static str, bool)> {
    if let Some(c) = COMPOSANTS_WINDOWS.iter().find(|c| **c == base) {
        return Some((c, true));
    }
    let normalise = sans_homoglyphes(base);
    COMPOSANTS_WINDOWS
        .iter()
        // Les noms très courts (`dwm`, `cmd`, `smss`) donneraient trop de
        // faux positifs à une lettre près.
        .filter(|c| c.len() >= 5)
        .find(|c| normalise == **c || distance(&normalise, c, 1) <= 1)
        .map(|c| (*c, false))
}

/// Règle « nom qui imite un composant de Windows » : nom exact hors du
/// dossier de Windows, ou nom à une lettre près (où qu'il soit). Ce dernier
/// cas est plus léger si le programme est signé.
pub fn imitation_windows(l: &Lancement, env: &Environnement) -> Option<Motif> {
    let windows = env.systeme.windows.as_ref();
    [&l.cible, &l.programme]
        .into_iter()
        .flatten()
        .find_map(|p| {
            let nom = nom_fichier(p)?;
            let (base, ext) = nom.rsplit_once('.').unwrap_or((&nom, ""));
            if !matches!(ext, "exe" | "com" | "scr" | "dll" | "") {
                return None;
            }
            let (imite, exact) = composant_imite(base)?;
            let dans_windows = windows.is_some_and(|w| est_sous(p, w));
            let signe = l.signature == Some(EtatSignature::Valide) && l.cible.as_ref() == Some(p);
            let code = match (exact, signe) {
                (false, true) => code::NOM_PROCHE_WINDOWS,
                _ => code::IMITATION_WINDOWS,
            };
            (!exact || !dans_windows).then(|| Motif {
                code: code.into(),
                source: Some(format!("{imite}.exe")),
            })
        })
}

/// Toutes les règles, dans l'ordre d'affichage.
pub fn evaluer(l: &Lancement, env: &Environnement) -> Vec<Motif> {
    if est_diwall(l, env) {
        return vec![Motif {
            code: noyau::codes::DIWALL.to_owned(),
            source: None,
        }];
    }
    [
        non_signe(l, env),
        chemin_temporaire(l, env),
        script_interprete(l),
        lance_adresse(l),
        charge_extension(l),
        imitation_windows(l, env),
        lancement_opaque(l),
    ]
    .into_iter()
    .flatten()
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::RegistreMemoire;
    use std::sync::Arc;

    fn env() -> Environnement {
        Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()))
    }

    fn lancement(cible: &str, signature: EtatSignature) -> Lancement {
        Lancement {
            programme: Some(cible.into()),
            interpreteur: None,
            cible: Some(cible.into()),
            signature: Some(signature),
            ..Lancement::default()
        }
    }

    fn codes(l: &Lancement) -> Vec<String> {
        evaluer(l, &env()).into_iter().map(|m| m.code).collect()
    }

    #[test]
    fn outils_d_accessibilite_quelle_que_soit_la_casse() {
        assert!(accessibilite_remplacee("SETHC.EXE").is_some());
        assert!(accessibilite_remplacee("Magnify.exe").is_some());
        assert!(accessibilite_remplacee("taskmgr.exe").is_none());
    }

    #[test]
    fn non_signe_dans_le_profil() {
        let l = lancement("/r/AppData/Outil/agent.exe", EtatSignature::NonSigne);
        assert_eq!(codes(&l), [code::NON_SIGNE_DOSSIER_UTILISATEUR]);
        let l = lancement("/r/AppData/Outil/agent.exe", EtatSignature::Valide);
        assert!(codes(&l).is_empty());
        let l = lancement("/r/Program Files/A/a.exe", EtatSignature::NonSigne);
        assert!(codes(&l).is_empty());
        // Signature inconnue (fichier absent, hors Windows) : pas de motif.
        let l = lancement("/r/AppData/a.exe", EtatSignature::Inconnue);
        assert!(codes(&l).is_empty());
    }

    #[test]
    fn non_signe_hors_de_program_files_et_de_windows() {
        for ailleurs in [
            "/r/ProgramData/Updater/updsvc.exe",
            "/Users/Public/display.exe",
            "/autre disque/outil.exe",
        ] {
            for s in [EtatSignature::NonSigne, EtatSignature::Invalide] {
                assert_eq!(
                    codes(&lancement(ailleurs, s)),
                    [code::NON_SIGNE_HORS_PROGRAMMES],
                    "{ailleurs}"
                );
            }
            for s in [EtatSignature::Valide, EtatSignature::Inconnue] {
                assert!(codes(&lancement(ailleurs, s)).is_empty(), "{ailleurs}");
            }
        }
        for range in [
            "/r/Program Files/A/a.exe",
            "/r/Program Files (x86)/A/a.exe",
            "/r/Windows/a.exe",
        ] {
            assert!(codes(&lancement(range, EtatSignature::NonSigne)).is_empty());
        }
    }

    #[test]
    fn temporaire_meme_signe() {
        let l = lancement("/r/LocalAppData/Temp/x/maj.exe", EtatSignature::Valide);
        assert_eq!(codes(&l), [code::CHEMIN_TEMPORAIRE]);
        let l = lancement("/r/LocalAppData/Temp/x/maj.exe", EtatSignature::NonSigne);
        assert_eq!(
            codes(&l),
            [code::NON_SIGNE_DOSSIER_UTILISATEUR, code::CHEMIN_TEMPORAIRE]
        );
    }

    #[test]
    fn scripts() {
        let l = Lancement {
            programme: Some("/r/Windows/System32/WindowsPowerShell/v1.0/powershell.exe".into()),
            interpreteur: Some("powershell.exe".into()),
            cible: Some("/r/AppData/x.ps1".into()),
            signature: Some(EtatSignature::NonSigne),
            ..Lancement::default()
        };
        let m = evaluer(&l, &env());
        assert_eq!(m.len(), 1);
        assert_eq!(m[0].code, code::SCRIPT_INTERPRETE);
        assert_eq!(m[0].source.as_deref(), Some("powershell.exe"));
        let l = lancement("/r/AppData/Startup/a.VBS", EtatSignature::NonSigne);
        assert_eq!(codes(&l), [code::SCRIPT_INTERPRETE]);
    }

    #[test]
    fn imitations() {
        let l = lancement("/r/AppData/svchost.exe", EtatSignature::Valide);
        assert_eq!(codes(&l), [code::IMITATION_WINDOWS]);
        let l = lancement("/r/Windows/System32/svchost.exe", EtatSignature::Valide);
        assert!(codes(&l).is_empty());
        for nom in ["svch0st", "scvhost", "lsasss", "expl0rer", "winlog0n"] {
            let l = lancement(
                &format!("/r/Windows/System32/{nom}.exe"),
                EtatSignature::Valide,
            );
            // Signé : à regarder, sans urgence. Sinon : imitation.
            assert_eq!(codes(&l), [code::NOM_PROCHE_WINDOWS], "{nom}");
            let l = lancement(
                &format!("/r/Windows/System32/{nom}.exe"),
                EtatSignature::NonSigne,
            );
            assert_eq!(codes(&l), [code::IMITATION_WINDOWS], "{nom}");
        }
        let l = lancement("/r/Program Files/X/service.exe", EtatSignature::Valide);
        assert_eq!(codes(&l), [code::NOM_PROCHE_WINDOWS]);
        for nom in ["outil", "steam", "onedrive", "discord", "cmdline", "teams"] {
            let l = lancement(
                &format!("/r/Program Files/{nom}.exe"),
                EtatSignature::Valide,
            );
            assert!(codes(&l).is_empty(), "{nom}");
        }
        // Pas sur les documents.
        let l = lancement("/r/AppData/svchost.txt", EtatSignature::Valide);
        assert!(codes(&l).is_empty());
    }

    #[test]
    fn distances() {
        assert_eq!(distance("svchost", "svchost", 1), 0);
        assert_eq!(distance("scvhost", "svchost", 1), 1);
        assert_eq!(distance("abc", "xyz", 1), 2);
        assert_eq!(distance("", "abcdef", 1), 2);
    }
}
