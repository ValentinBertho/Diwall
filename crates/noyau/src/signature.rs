//! Signature numérique et éditeur d'un fichier exécutable (VIG-20).
//!
//! Le cœur ne sait pas vérifier une signature : il définit le contrat
//! [`Verificateur`], que la crate `systeme` implémente sous Windows
//! (`WinVerifyTrust`, sans réseau) et que les tests remplacent par un
//! [`VerificateurMemoire`]. Aucun module n'appelle Win32 lui-même.
//!
//! Ce que ce module ne fait PAS : aucune lecture de fichier.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Résultat de la vérification de signature.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtatSignature {
    /// Signature présente et valide (chaîne de confiance de Windows).
    Valide,
    /// Aucune signature (ni intégrée, ni par catalogue).
    NonSigne,
    /// Signature présente mais invalide (fichier modifié, certificat non
    /// approuvé ou expiré sans horodatage…).
    Invalide,
    /// Vérification impossible (fichier absent ou illisible, système autre
    /// que Windows).
    Inconnue,
}

impl EtatSignature {
    /// Code stable, traduit par l'interface (`code.signature.<code>`).
    pub fn code(self) -> &'static str {
        match self {
            EtatSignature::Valide => "valide",
            EtatSignature::NonSigne => "nonSigne",
            EtatSignature::Invalide => "invalide",
            EtatSignature::Inconnue => "inconnue",
        }
    }
}

/// Ce que l'on sait d'un fichier exécutable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InfoFichier {
    pub signature: EtatSignature,
    /// Nom du signataire (sujet du certificat), si la signature est valide.
    pub signataire: Option<String>,
    /// `CompanyName` de la ressource de version : **déclaré** par le fichier
    /// lui-même, donc non fiable sans signature.
    pub editeur_declare: Option<String>,
}

impl InfoFichier {
    pub fn inconnu() -> Self {
        Self {
            signature: EtatSignature::Inconnue,
            signataire: None,
            editeur_declare: None,
        }
    }
}

/// Vérifie la signature d'un fichier. **Lecture seule** et **sans réseau** :
/// l'implémentation réelle n'interroge ni les listes de révocation ni les
/// serveurs de certificats.
pub trait Verificateur: Send + Sync {
    fn verifier(&self, chemin: &Path) -> InfoFichier;
}

/// Retient chaque réponse d'un autre vérificateur : calculer une signature
/// oblige à lire tout le fichier. À créer pour **une** analyse, jamais plus :
/// un fichier remplacé ensuite ne serait pas relu.
pub struct VerificateurCache {
    reel: Arc<dyn Verificateur>,
    connus: Mutex<HashMap<PathBuf, InfoFichier>>,
}

impl VerificateurCache {
    pub fn new(reel: Arc<dyn Verificateur>) -> Self {
        Self {
            reel,
            connus: Mutex::default(),
        }
    }
}

impl Verificateur for VerificateurCache {
    fn verifier(&self, chemin: &Path) -> InfoFichier {
        if let Some(i) = self.connus.lock().ok().and_then(|c| c.get(chemin).cloned()) {
            return i;
        }
        // Verrou relâché pendant la lecture du fichier.
        let info = self.reel.verifier(chemin);
        if let Ok(mut c) = self.connus.lock() {
            c.insert(chemin.to_path_buf(), info.clone());
        }
        info
    }
}

/// Vérificateur en mémoire pour les tests (et par défaut hors Windows) :
/// renvoie [`InfoFichier::inconnu`] pour tout fichier non déclaré.
#[derive(Debug, Default, Clone)]
pub struct VerificateurMemoire {
    fichiers: BTreeMap<PathBuf, InfoFichier>,
}

impl VerificateurMemoire {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn avec(mut self, chemin: impl Into<PathBuf>, info: InfoFichier) -> Self {
        self.fichiers.insert(chemin.into(), info);
        self
    }

    /// Raccourci : fichier signé valide par `signataire`.
    pub fn signe(self, chemin: impl Into<PathBuf>, signataire: &str) -> Self {
        self.avec(
            chemin,
            InfoFichier {
                signature: EtatSignature::Valide,
                signataire: Some(signataire.to_owned()),
                editeur_declare: Some(signataire.to_owned()),
            },
        )
    }

    /// Raccourci : fichier non signé, éditeur déclaré éventuel.
    pub fn non_signe(self, chemin: impl Into<PathBuf>, editeur: Option<&str>) -> Self {
        self.avec(
            chemin,
            InfoFichier {
                signature: EtatSignature::NonSigne,
                signataire: None,
                editeur_declare: editeur.map(str::to_owned),
            },
        )
    }
}

impl Verificateur for VerificateurMemoire {
    fn verifier(&self, chemin: &Path) -> InfoFichier {
        // Comme le système de fichiers de Windows : casse et séparateur
        // (`/` ou `\`) indifférents.
        let normaliser = |p: &Path| p.to_string_lossy().replace('\\', "/").to_lowercase();
        let cible = normaliser(chemin);
        self.fichiers
            .get(chemin)
            .or_else(|| {
                self.fichiers
                    .iter()
                    .find(|(p, _)| normaliser(p) == cible)
                    .map(|(_, i)| i)
            })
            .cloned()
            .unwrap_or_else(InfoFichier::inconnu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memoire_inconnu_par_defaut() {
        let v = VerificateurMemoire::new().signe("/a.exe", "Éditeur");
        assert_eq!(
            v.verifier(Path::new("/a.exe")).signature,
            EtatSignature::Valide
        );
        assert_eq!(v.verifier(Path::new("/b.exe")), InfoFichier::inconnu());
        assert_eq!(EtatSignature::NonSigne.code(), "nonSigne");
    }

    #[test]
    fn cache_ne_verifie_qu_une_fois() {
        struct Compteur(Mutex<usize>);
        impl Verificateur for Compteur {
            fn verifier(&self, _: &Path) -> InfoFichier {
                if let Ok(mut n) = self.0.lock() {
                    *n += 1;
                }
                InfoFichier::inconnu()
            }
        }
        let c = Arc::new(Compteur(Mutex::new(0)));
        let v = VerificateurCache::new(c.clone());
        for p in ["/a.exe", "/a.exe", "/b.exe", "/a.exe"] {
            v.verifier(Path::new(p));
        }
        assert_eq!(c.0.lock().map(|n| *n).ok(), Some(2));
    }
}
