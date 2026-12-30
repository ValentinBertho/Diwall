//! Six pièges qu'une version précédente laissait passer : chacun doit être
//! signalé, et ouvrir la fenêtre du rappel discret.
//!
//! Poste fictif : dossiers et exécutables dans un `TempDir`, registre et
//! signatures en mémoire. Le catalogue est celui de la crate : la base
//! signée le recopie à la publication suivante.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use historique::{Historique, Reglages};
use noyau::{
    Annulation, Contexte, Element, Environnement, Module, Rapport, RegistreMemoire, Ruche, Statut,
    Verdict, VerificateurMemoire,
};

use crate::reputation::InfoBase;
use crate::suivi::{ResultatAnalyse, suivre};

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";
const DOSSIERS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders";

struct Poste {
    _temp: tempfile::TempDir,
    disque: PathBuf,
    registre: RegistreMemoire,
    signatures: VerificateurMemoire,
}

impl Poste {
    /// Un PC sain : un programme signé au démarrage, un service de Windows,
    /// un service tiers signé, et le Bureau dans OneDrive.
    fn sain() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let disque = temp.path().to_path_buf();
        Self {
            _temp: temp,
            disque,
            registre: RegistreMemoire::new().avec_valeur(
                Ruche::Utilisateur,
                DOSSIERS,
                "Desktop",
                r"%USERPROFILE%\OneDrive\Bureau",
            ),
            signatures: VerificateurMemoire::new(),
        }
        .run("Editeur", "profil/Program Files/E/e.exe", Some("Éditeur"))
        .service(
            "Spooler",
            "profil/Windows/System32/spoolsv.exe",
            Some("Microsoft Windows"),
        )
        .service("Tiers", "profil/Program Files/T/t.exe", Some("Tiers SA"))
    }

    fn chemin(&self, relatif: &str) -> PathBuf {
        relatif
            .split('/')
            .fold(self.disque.clone(), |p, c| p.join(c))
    }

    fn fichier(mut self, relatif: &str, signataire: Option<&str>) -> Self {
        let p = self.chemin(relatif);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, b"MZ").unwrap();
        self.signatures = match signataire {
            Some(s) => self.signatures.signe(p, s),
            None => self.signatures.non_signe(p, None),
        };
        self
    }

    fn run(self, nom: &str, relatif: &str, signataire: Option<&str>) -> Self {
        let commande = format!("\"{}\"", self.chemin(relatif).display());
        let mut p = self.fichier(relatif, signataire);
        p.registre = p
            .registre
            .avec_valeur(Ruche::Utilisateur, RUN, nom, &commande);
        p
    }

    fn service(self, nom: &str, relatif: &str, signataire: Option<&str>) -> Self {
        let cle = format!(r"{SERVICES}\{nom}");
        let image = format!("\"{}\"", self.chemin(relatif).display());
        let mut p = self.fichier(relatif, signataire);
        p.registre = p
            .registre
            .avec_entier(Ruche::Machine, &cle, "Type", 0x10)
            .avec_entier(Ruche::Machine, &cle, "Start", 2)
            .avec_valeur(Ruche::Machine, &cle, "ImagePath", &image);
        p
    }

    fn analyser(&self) -> Rapport {
        let v = Arc::new(self.signatures.clone());
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(demarrage::ModuleDemarrage::new(v.clone())),
            Box::new(acces_distance::ModuleAccesDistance::new(
                v.clone(),
                Arc::new(acces_distance::Catalogue::embarque()),
            )),
            Box::new(logiciels::ModuleLogiciels::new(v.clone())),
            Box::new(fichiers_bureau::ModuleTelechargements::new(v)),
        ];
        let profil = self.disque.join("profil");
        let ctx = Contexte {
            env: Environnement::sous_racine(&profil, Arc::new(self.registre.clone())),
            annulation: Annulation::new(),
        };
        noyau::analyser(&modules, &ctx, &|_| {})
    }
}

fn info() -> InfoBase {
    InfoBase {
        revision: 1,
        publie_le: "2026-12-30".into(),
        origine: "embarquee".into(),
        avertissements: Vec::new(),
    }
}

/// Analyse du PC sain, puis du même PC avec le piège.
fn apres(h: &Path, piege: &Poste) -> ResultatAnalyse {
    let h = Historique::new(h, Reglages::default());
    suivre(Some(&h), None, Poste::sain().analyser(), info());
    suivre(Some(&h), None, piege.analyser(), info())
}

fn signales(r: &Rapport) -> Vec<&Element> {
    r.modules
        .iter()
        .flat_map(|m| &m.elements)
        .filter(|e| e.verdict == Verdict::AVerifier)
        .collect()
}

#[test]
fn six_pieges_signales_et_fenetre_du_rappel_ouverte() {
    let netsupport = "profil/AppData/WinSupport/client32.exe";
    let cas: Vec<(&str, Poste, &str, &str)> = vec![
        (
            "1. Run, C:\\ProgramData, non signé",
            Poste::sain().run("Updater", "profil/ProgramData/Updater/updsvc.exe", None),
            "demarrage:run/hkcu/updater",
            "nonSigneHorsProgrammes",
        ),
        (
            "2. Run, C:\\Users\\Public, non signé",
            Poste::sain().run("Display", "Public/display.exe", None),
            "demarrage:run/hkcu/display",
            "nonSigneHorsProgrammes",
        ),
        (
            "3. Run, NetSupport signé dans %APPDATA%",
            Poste::sain().run("WinSupport", netsupport, Some("NetSupport Ltd")),
            "acces:netsupport",
            "accesDistanceDemarrageAuto",
        ),
        (
            "4. Service Action1, signé, sous C:\\Windows",
            Poste::sain().service(
                "A1Agent",
                "profil/Windows/Action1/action1_agent.exe",
                Some("Action1 Corporation"),
            ),
            "acces:action1",
            "accesDistanceDemarrageAuto",
        ),
        (
            "5. Service non signé dans C:\\Windows\\Temp",
            Poste::sain().service("SysCache", "profil/Windows/Temp/syscache.exe", None),
            "service:syscache",
            "serviceNonSigne",
        ),
        (
            "6. AnyDesk signé sur un Bureau déplacé dans OneDrive",
            Poste::sain().fichier(
                "profil/OneDrive/Bureau/AnyDesk.exe",
                Some("AnyDesk Software GmbH"),
            ),
            "acces:anydesk",
            "accesDistancePortable",
        ),
    ];
    for (nom, poste, cle, motif) in cas {
        let temp = tempfile::tempdir().unwrap();
        let r = apres(temp.path(), &poste);
        let liste = signales(&r.rapport);
        let e = liste
            .iter()
            .find(|e| e.cle.as_str() == cle)
            .unwrap_or_else(|| panic!("{nom} : non signalé ({liste:#?})"));
        assert!(
            e.motifs.iter().any(|m| m.code == motif),
            "{nom} : {:?}",
            e.motifs
        );
        assert_eq!(
            crate::discret::a_montrer(&r, &BTreeSet::new()),
            Some("élément à vérifier"),
            "{nom}"
        );
    }
}

#[test]
fn pc_sain_sans_rien_a_signaler() {
    let temp = tempfile::tempdir().unwrap();
    let r = apres(temp.path(), &Poste::sain());
    assert!(
        r.rapport
            .modules
            .iter()
            .all(|m| m.statut == Statut::Complet)
    );
    let elements: Vec<_> = r.rapport.modules.iter().flat_map(|m| &m.elements).collect();
    // Le service de Windows n'est pas listé, le tiers et l'éditeur sont OK.
    assert!(elements.iter().all(|e| e.cle.as_str() != "service:spooler"));
    assert_eq!(
        elements.iter().filter(|e| e.verdict == Verdict::Ok).count(),
        2
    );
    assert!(signales(&r.rapport).is_empty());
    assert_eq!(crate::discret::a_montrer(&r, &BTreeSet::new()), None);
}
