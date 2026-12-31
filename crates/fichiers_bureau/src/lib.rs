//! Modules Raccourcis et Téléchargements de Diwall (cahier, lot 2.4).
//!
//! - [`raccourcis`] : raccourcis de navigateur du Bureau, du menu Démarrer
//!   et de la barre des tâches, avec leur cible et leurs arguments. Une
//!   adresse ou une option dangereuse ajoutée aux arguments, ou un
//!   raccourci « Chrome » qui lance un script, est « À vérifier ».
//! - [`telechargements`] : fichiers `.exe` et `.msi` récents du dossier
//!   Téléchargements, avec leur signature. Un exécutable non signé est
//!   « À vérifier ».
//!
//! Invariants : lecture seule, aucun réseau ; un dossier ou un fichier
//! illisible donne un avertissement, jamais un échec du module ; les
//! chemins affichés passent par `Environnement::chemin_affiche` (jamais le
//! nom de session) ; les adresses sont gardées sans requête ni fragment.
//!
//! Ce que cette crate ne fait PAS : elle ne lit pas le flux
//! `Zone.Identifier` (adresse d'origine d'un téléchargement), qui révèle
//! l'historique de navigation, et ne modifie aucun raccourci.

use std::path::{Path, PathBuf};

use noyau::{Avertissement, Environnement, Ruche, codes};

pub mod raccourcis;
pub mod telechargements;

pub use raccourcis::ModuleRaccourcis;
pub use telechargements::ModuleTelechargements;

const USER_SHELL_FOLDERS: &str =
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";

/// Dossier connu de l'utilisateur, éventuellement déplacé (OneDrive, autre
/// disque) : `User Shell Folders` d'abord, sinon `%USERPROFILE%\<defaut>`.
pub fn dossier_utilisateur(
    env: &Environnement,
    nom_valeur: &str,
    defaut: &str,
    avert: &mut Vec<Avertissement>,
) -> Option<PathBuf> {
    match env
        .registre
        .valeur_texte(Ruche::Utilisateur, USER_SHELL_FOLDERS, nom_valeur)
    {
        Ok(Some(v)) if !v.trim().is_empty() => {
            let developpe = demarrage::ligne_commande::developper(v.trim(), env);
            // Variable inconnue de l'environnement : on retombe sur le
            // dossier par défaut plutôt que de lire un chemin faux.
            if !developpe.contains('%') {
                return Some(demarrage::ligne_commande::vers_chemin(&developpe));
            }
        }
        Ok(_) => {}
        Err(e) => avert.push(Avertissement::new(
            e.code(Ruche::Utilisateur),
            Some(format!(r"HKCU\{USER_SHELL_FOLDERS}")),
            e.to_string(),
        )),
    }
    env.profil_utilisateur.as_ref().map(|p| p.join(defaut))
}

/// Nom de Téléchargements dans `User Shell Folders`.
pub const TELECHARGEMENTS: &str = "{374DE290-123F-4565-9164-39C4925E467B}";

/// Le vrai dossier, puis celui du profil s'il est ailleurs : après un
/// déplacement vers OneDrive, l'ancien peut encore servir.
fn emplacements(
    env: &Environnement,
    nom_valeur: &str,
    defaut: &str,
    avert: &mut Vec<Avertissement>,
) -> Vec<PathBuf> {
    let mut d: Vec<PathBuf> = dossier_utilisateur(env, nom_valeur, defaut, avert)
        .into_iter()
        .collect();
    d.extend(env.profil_utilisateur.as_ref().map(|p| p.join(defaut)));
    d.dedup();
    d
}

pub fn emplacements_telechargements(
    env: &Environnement,
    avert: &mut Vec<Avertissement>,
) -> Vec<PathBuf> {
    emplacements(env, TELECHARGEMENTS, "Downloads", avert)
}

pub fn emplacements_bureau(env: &Environnement, avert: &mut Vec<Avertissement>) -> Vec<PathBuf> {
    emplacements(env, "Desktop", "Desktop", avert)
}

/// Fichiers d'un dossier jusqu'à `profondeur` niveaux (1 = le dossier
/// seul), au plus `max` ; `None` si le dossier n'existe pas.
pub fn fichiers(
    dossier: &Path,
    profondeur: usize,
    max: usize,
    env: &Environnement,
    avert: &mut Vec<Avertissement>,
) -> Option<Vec<PathBuf>> {
    let mut res = Vec::new();
    let mut a_lire = vec![(dossier.to_path_buf(), 1usize)];
    let mut existe = false;
    while let Some((d, niveau)) = a_lire.pop() {
        let lecture = match std::fs::read_dir(&d) {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                avert.push(Avertissement::new(
                    env.code_lecture(&d, &e, codes::DOSSIER_ILLISIBLE),
                    Some(env.chemin_affiche(&d)),
                    e.kind().to_string(),
                ));
                continue;
            }
        };
        existe = true;
        for entree in lecture.flatten() {
            let Ok(type_) = entree.file_type() else {
                continue;
            };
            // Pas de lien symbolique ni de jonction : on reste dans le
            // dossier visé.
            if type_.is_dir() && niveau < profondeur {
                a_lire.push((entree.path(), niveau + 1));
            } else if type_.is_file() {
                res.push(entree.path());
                if res.len() >= max {
                    res.sort();
                    return Some(res);
                }
            }
        }
    }
    res.sort();
    existe.then_some(res)
}

/// Adresse sans identifiants de connexion, requête ni fragment.
pub fn sans_requete(url: &str) -> String {
    let fin = url.find(['?', '#']).unwrap_or(url.len());
    let url = &url[..fin];
    match url.find("://") {
        Some(i) => {
            let (schema, reste) = url.split_at(i + 3);
            let fin_autorite = reste.find('/').unwrap_or(reste.len());
            let (autorite, chemin) = reste.split_at(fin_autorite);
            let hote = autorite.rsplit('@').next().unwrap_or(autorite);
            format!("{schema}{hote}{chemin}")
        }
        None => url.to_owned(),
    }
}

pub use noyau::date_iso;

#[cfg(test)]
mod tests;
