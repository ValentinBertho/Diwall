//! Lignes de commande Windows : développement des `%VAR%`, découpage
//! programme/arguments, résolution du fichier réellement lancé.
//!
//! Fonctions pures : l'existence d'un fichier est une fonction injectée, et
//! les variables viennent de l'[`Environnement`]. Aucune ne panique, quelle
//! que soit l'entrée (vérifié par proptest).

use std::path::{Path, PathBuf};

use noyau::Environnement;

/// Le fichier existe-t-il ? Un dossier que ce compte ne peut pas lire ne veut
/// pas dire « absent ».
pub fn existe(chemin: &Path) -> bool {
    match std::fs::metadata(chemin) {
        Ok(m) => m.is_file(),
        Err(e) => e.kind() == std::io::ErrorKind::PermissionDenied,
    }
}

/// Développe les `%VAR%` connues de l'environnement ; les autres restent
/// telles quelles (comme le fait Windows).
pub fn developper(texte: &str, env: &Environnement) -> String {
    let mut sortie = String::with_capacity(texte.len());
    let mut reste = texte;
    while let Some(debut) = reste.find('%') {
        sortie.push_str(&reste[..debut]);
        let apres = &reste[debut + 1..];
        match apres.find('%') {
            Some(fin) => {
                let nom = &apres[..fin];
                match (!nom.is_empty()).then(|| env.variable(nom)).flatten() {
                    Some(valeur) => {
                        sortie.push_str(&valeur.to_string_lossy());
                        reste = &apres[fin + 1..];
                    }
                    None => {
                        // Variable inconnue : on garde le premier `%` et on
                        // repart du second, qui peut ouvrir une autre variable.
                        sortie.push('%');
                        sortie.push_str(nom);
                        reste = &apres[fin..];
                    }
                }
            }
            None => {
                sortie.push_str(&reste[debut..]);
                reste = "";
            }
        }
    }
    sortie.push_str(reste);
    sortie
}

/// Chemin Windows (`C:\a\b`, `\\serveur\x`, ou chemin absolu de l'OS hôte
/// pour les tests) converti en `PathBuf` composant par composant, pour que
/// `\` et `/` soient des séparateurs sur tous les systèmes.
pub fn vers_chemin(texte: &str) -> PathBuf {
    let texte = texte.trim();
    let mut chemin = PathBuf::new();
    let reste = if texte.len() >= 2 && texte.as_bytes()[1] == b':' && texte.is_char_boundary(2) {
        chemin.push(format!("{}\\", &texte[..2]));
        &texte[2..]
    } else if texte.starts_with("\\\\") {
        return PathBuf::from(texte);
    } else if texte.starts_with('/') || texte.starts_with('\\') {
        chemin.push(std::path::MAIN_SEPARATOR_STR);
        texte
    } else {
        texte
    };
    for composant in reste.split(['\\', '/']).filter(|c| !c.is_empty()) {
        chemin.push(composant);
    }
    chemin
}

/// Le texte désigne-t-il un chemin absolu (Windows, ou de l'OS hôte) ?
pub fn est_absolu(texte: &str) -> bool {
    let o = texte.as_bytes();
    (o.len() >= 3 && o[0].is_ascii_alphabetic() && o[1] == b':' && matches!(o[2], b'\\' | b'/'))
        || texte.starts_with("\\\\")
        // Chemin enraciné (`\x` ou `/x`) : absolu sur le lecteur courant
        // sous Windows, absolu tout court sous Unix (fixtures de test).
        || texte.starts_with(['/', '\\'])
        || Path::new(texte).is_absolute()
}

/// Extensions de fichiers que Windows sait lancer directement.
const EXTENSIONS_LANCABLES: &[&str] = &[
    "exe", "com", "bat", "cmd", "scr", "pif", "vbs", "vbe", "js", "jse", "wsf", "wsh", "ps1",
    "hta", "msi", "lnk", "dll", "cpl",
];

fn a_extension_lancable(texte: &str) -> bool {
    Path::new(texte.trim())
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS_LANCABLES.contains(&e.to_ascii_lowercase().as_str()))
}

/// Ligne de commande découpée en programme et arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commande {
    pub programme: String,
    pub arguments: String,
}

/// Découpe une ligne (déjà développée) comme `CreateProcess` :
/// - programme entre guillemets : jusqu'au guillemet fermant ;
/// - sinon, préfixes de plus en plus longs jusqu'à un espace, le premier qui
///   existe l'emporte (`C:\Program Files\a.exe` sans guillemets) ; à défaut,
///   le premier préfixe qui se termine par une extension lançable ; à défaut,
///   le premier mot.
pub fn decouper(ligne: &str, existe: &dyn Fn(&Path) -> bool) -> Commande {
    let ligne = ligne.trim();
    if let Some(sans_guillemet) = ligne.strip_prefix('"') {
        let (programme, arguments) = match sans_guillemet.find('"') {
            Some(fin) => (&sans_guillemet[..fin], &sans_guillemet[fin + 1..]),
            None => (sans_guillemet, ""),
        };
        return Commande {
            programme: programme.trim().to_owned(),
            arguments: arguments.trim().to_owned(),
        };
    }
    let espaces: Vec<usize> = ligne
        .char_indices()
        .filter(|(_, c)| c.is_whitespace())
        .map(|(i, _)| i)
        .chain(std::iter::once(ligne.len()))
        .collect();
    let couper = |i: usize| Commande {
        programme: ligne[..i].trim().to_owned(),
        arguments: ligne[i..].trim().to_owned(),
    };
    if espaces.len() > 1 && est_absolu(ligne) {
        for &i in &espaces {
            let candidat = &ligne[..i];
            let chemin = vers_chemin(candidat);
            // `existe` répond pour un fichier (pas un dossier).
            if existe(&chemin) {
                return couper(i);
            }
            if Path::new(candidat).extension().is_none() {
                let avec_exe = vers_chemin(&format!("{candidat}.exe"));
                if existe(&avec_exe) {
                    return couper(i);
                }
            }
        }
        for &i in &espaces {
            if a_extension_lancable(&ligne[..i]) {
                return couper(i);
            }
        }
    }
    couper(espaces.first().copied().unwrap_or(ligne.len()))
}

/// Ligne de commande d'un service sans les préfixes du noyau
/// (`\SystemRoot\…`, `\??\C:\…`).
pub fn normaliser_service(ligne: &str) -> String {
    let ligne = ligne.trim();
    let ligne = ligne.strip_prefix(r"\??\").unwrap_or(ligne);
    match ligne.get(..12) {
        Some(debut) if debut.eq_ignore_ascii_case(r"\SystemRoot\") => {
            format!("%SystemRoot%\\{}", &ligne[12..])
        }
        _ => ligne.to_owned(),
    }
}

/// Chemin d'exécutable tiré d'une ligne de commande de service
/// (`"C:\…\AnyDesk.exe" --service`, `\SystemRoot\…`, `\??\C:\…`).
pub fn chemin_de_service(ligne: &str, env: &Environnement) -> Option<PathBuf> {
    let ligne = normaliser_service(ligne);
    let developpee = developper(&ligne, env);
    let commande = decouper(&developpee, &|p: &Path| p.is_file());
    let programme = commande.programme.trim();
    // Un chemin relatif (`System32\drivers\…`) dépend du lanceur : ignoré.
    est_absolu(programme).then(|| vers_chemin(programme))
}

/// Découpe des arguments à la manière de `CommandLineToArgvW` (simplifiée :
/// guillemets, `\"` échappé).
pub fn arguments(texte: &str) -> Vec<String> {
    let mut resultat = Vec::new();
    let mut courant = String::new();
    let mut entre_guillemets = false;
    let mut a_un_argument = false;
    let mut caracteres = texte.chars().peekable();
    while let Some(c) = caracteres.next() {
        match c {
            '\\' if caracteres.peek() == Some(&'"') => {
                courant.push('"');
                caracteres.next();
                a_un_argument = true;
            }
            '"' => {
                entre_guillemets = !entre_guillemets;
                a_un_argument = true;
            }
            c if c.is_whitespace() && !entre_guillemets => {
                if a_un_argument {
                    resultat.push(std::mem::take(&mut courant));
                    a_un_argument = false;
                }
            }
            c => {
                courant.push(c);
                a_un_argument = true;
            }
        }
    }
    if a_un_argument {
        resultat.push(courant);
    }
    resultat
}

/// Résout le programme en chemin : chemin absolu tel quel, nom seul cherché
/// dans `%SystemRoot%\System32` puis `%SystemRoot%` (avec `.exe` ajouté si
/// besoin). `None` si introuvable.
pub fn resoudre_programme(
    programme: &str,
    env: &Environnement,
    existe: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let programme = programme.trim();
    if programme.is_empty() {
        return None;
    }
    if est_absolu(programme) {
        return Some(vers_chemin(programme));
    }
    if programme.contains(['\\', '/']) {
        // Chemin relatif : dépend du dossier courant du lanceur, inconnu.
        return None;
    }
    let windows = env.systeme.windows.as_ref()?;
    let noms: Vec<String> = if Path::new(programme).extension().is_some() {
        vec![programme.to_owned()]
    } else {
        vec![format!("{programme}.exe"), programme.to_owned()]
    };
    for dossier in [windows.join("System32"), windows.clone()] {
        for nom in &noms {
            let candidat = dossier.join(nom);
            if existe(&candidat) {
                return Some(candidat);
            }
        }
    }
    None
}

/// Le chemin est-il sous `base` ? Comparaison insensible à la casse,
/// composant par composant, comme le système de fichiers de Windows.
pub fn est_sous(chemin: &Path, base: &Path) -> bool {
    let mut c = chemin.components();
    for b in base.components() {
        match c.next() {
            Some(x)
                if x.as_os_str().to_string_lossy().to_lowercase()
                    == b.as_os_str().to_string_lossy().to_lowercase() => {}
            _ => return false,
        }
    }
    true
}

/// Nom de fichier en minuscules (`svchost.exe`).
pub fn nom_fichier(chemin: &Path) -> Option<String> {
    chemin
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::RegistreMemoire;
    use std::sync::Arc;

    fn env() -> Environnement {
        Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()))
    }

    #[test]
    fn developpement_des_variables() {
        let e = env();
        // Les dossiers connus sont joints avec le séparateur de l'OS hôte.
        let r = |s: &str| Path::new("/r").join(s).display().to_string();
        assert_eq!(
            developper("%APPDATA%\\x.exe", &e),
            format!("{}\\x.exe", r("AppData"))
        );
        assert_eq!(developper("%windir%", &e), r("Windows"));
        assert_eq!(developper("50% %INCONNUE%", &e), "50% %INCONNUE%");
        assert_eq!(
            developper("%%TEMP%", &e),
            format!(
                "%{}",
                Path::new("/r").join("LocalAppData").join("Temp").display()
            )
        );
        assert_eq!(developper("a%b", &e), "a%b");
    }

    #[test]
    fn conversion_de_chemin() {
        assert_eq!(
            vers_chemin("/r/AppData\\Microsoft\\x.exe"),
            Path::new("/r/AppData/Microsoft/x.exe")
        );
        let c = vers_chemin("C:\\Program Files\\App\\a.exe");
        assert_eq!(
            c.file_name().map(|n| n.to_string_lossy().into_owned()),
            Some("a.exe".into())
        );
        assert!(est_absolu("C:\\x") && est_absolu("\\\\srv\\x") && est_absolu("/x"));
        assert!(!est_absolu("x.exe") && !est_absolu("C:x"));
    }

    #[test]
    fn decoupage_avec_et_sans_guillemets() {
        let jamais = |_: &Path| false;
        assert_eq!(
            decouper("\"C:\\Program Files\\A\\a.exe\" /min -x", &jamais),
            Commande {
                programme: "C:\\Program Files\\A\\a.exe".into(),
                arguments: "/min -x".into()
            }
        );
        assert_eq!(decouper("\"sans fin", &jamais).programme, "sans fin");
        // Sans guillemets, chemin inexistant : extension lançable.
        assert_eq!(
            decouper("C:\\Program Files\\A\\a.exe /min", &jamais),
            Commande {
                programme: "C:\\Program Files\\A\\a.exe".into(),
                arguments: "/min".into()
            }
        );
        // Sans guillemets, le premier préfixe existant l'emporte.
        let existe = |p: &Path| p == vers_chemin("/r/Mes Outils/outil");
        let c = decouper("/r/Mes Outils/outil --fond", &|p| {
            existe(p) || p == Path::new("/r/Mes Outils/outil.exe")
        });
        assert_eq!(c.programme, "/r/Mes Outils/outil");
        assert_eq!(
            decouper("rundll32.exe a.dll,X", &jamais).programme,
            "rundll32.exe"
        );
        assert_eq!(
            decouper("", &jamais),
            Commande {
                programme: String::new(),
                arguments: String::new()
            }
        );
    }

    #[test]
    fn decoupage_des_arguments() {
        assert_eq!(
            arguments(r#"-File "C:\a b\x.ps1" -w hidden"#),
            vec!["-File", r"C:\a b\x.ps1", "-w", "hidden"]
        );
        assert_eq!(arguments(r#""" x"#), vec!["", "x"]);
        assert_eq!(arguments(r#"a\"b"#), vec!["a\"b"]);
        assert!(arguments("   ").is_empty());
    }

    #[test]
    fn resolution_du_programme() {
        let e = env();
        let sys = Path::new("/r/Windows/System32/rundll32.exe").to_path_buf();
        let existe = |p: &Path| p == sys;
        assert_eq!(
            resoudre_programme("rundll32", &e, &existe),
            Some(sys.clone())
        );
        assert_eq!(
            resoudre_programme("rundll32.exe", &e, &existe),
            Some(sys.clone())
        );
        assert_eq!(resoudre_programme("inconnu.exe", &e, &existe), None);
        assert_eq!(resoudre_programme("rel\\a.exe", &e, &existe), None);
        assert_eq!(
            resoudre_programme("/x/a.exe", &e, &existe),
            Some(Path::new("/x/a.exe").into())
        );
    }

    #[test]
    fn inclusion_insensible_a_la_casse() {
        assert!(est_sous(
            Path::new("/R/WINDOWS/system32/a.exe"),
            Path::new("/r/Windows")
        ));
        assert!(!est_sous(
            Path::new("/r/Win/a.exe"),
            Path::new("/r/Windows")
        ));
        assert!(!est_sous(Path::new("/r"), Path::new("/r/Windows")));
    }
}
