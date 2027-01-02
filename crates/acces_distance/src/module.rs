//! Module « accès à distance » (VIG-30).
//!
//! Sources lues, toutes en **lecture seule** :
//! - programmes installés : clés `Uninstall` de HKLM (vues 64 et 32 bits)
//!   et de HKCU ;
//! - services : `HKLM\SYSTEM\CurrentControlSet\Services`, reconnus à leur
//!   nom, à leur fichier ou au signataire de ce fichier ;
//! - exécutables portables : Téléchargements et Bureau (là où l'utilisateur
//!   les a déplacés, et dans le profil), `%APPDATA%`,
//!   `%LOCALAPPDATA%` et `%TEMP%`, profondeur et nombre de fichiers bornés,
//!   sans suivre les liens ;
//! - exécutables au nom inconnu de Téléchargements, du Bureau et de
//!   `%TEMP%`, et programmes des clés `Run` : reconnus à leur signataire
//!   quand cet éditeur ne fait que de la prise en main (`support.exe` signé
//!   AnyDesk) ;
//! - démarrage automatique : service en démarrage automatique ou commande
//!   dans une clé `Run`/`RunOnce` ;
//! - Bureau à distance de Windows : activé ou non
//!   (`fDenyTSConnections`).
//!
//! Un élément par outil détecté, qui regroupe toutes ses traces.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use demarrage::ligne_commande::{chemin_de_service, nom_fichier, vers_chemin};
use noyau::{
    Avertissement, CleElement, Contexte, Element, Environnement, ErreurModule, EtatSignature,
    Genre, InfoFichier, Module, Motif, Ruche, SortieModule, SousClesIllisibles, Valeur, Verdict,
    Verificateur, codes,
};

use crate::catalogue::{Catalogue, Outil};

pub const ID_MODULE: &str = "accesDistance";

/// Noms des attributs (clés de traduction `attribut.<nom>`).
pub mod attr {
    // Suivis : un changement compte entre deux scans.
    pub const SOURCES: &str = "sources";
    pub const VERSION: &str = "version";
    pub const EDITEUR: &str = "editeur";
    pub const SIGNATURE: &str = "signature";
    pub const EMPLACEMENTS: &str = "emplacements";
    pub const DEMARRAGE_AUTO: &str = "demarrageAuto";
    pub const ETAT: &str = "etat";
    // Informatifs.
    pub const ID: &str = "id";
    pub const EDITEUR_DECLARE: &str = "editeurDeclare";
    pub const SERVICES: &str = "services";
    pub const INTEGRE_WINDOWS: &str = "integreWindows";
    pub const REGLES_ENTRANTES: &str = "reglesEntrantes";
}

/// Codes de motif (traduits par l'interface : `motif.<code>`).
pub mod motifs {
    pub const DETECTE: &str = "accesDistanceDetecte";
    pub const PORTABLE: &str = "accesDistancePortable";
    pub const SIGNATAIRE: &str = "accesDistanceSignataire";
    pub const NON_SIGNE: &str = "accesDistanceNonSigne";
    pub const EDITEUR_INATTENDU: &str = "accesDistanceEditeurInattendu";
    pub const DEMARRAGE_AUTO: &str = "accesDistanceDemarrageAuto";
    pub const REGLE_ENTRANTE: &str = "accesDistanceRegleEntrante";
}

/// Valeurs de l'attribut `sources` (`code.sources.<valeur>`).
pub mod sources {
    pub const INSTALLE: &str = "programmeInstalle";
    pub const SERVICE: &str = "service";
    pub const PORTABLE: &str = "portable";
    pub const SIGNATURE: &str = "signature";
    pub const PARE_FEU: &str = "pareFeu";
}

/// Réglages ajustables par les tests.
#[derive(Debug, Clone)]
pub struct Reglages {
    /// Profondeur maximale sous chaque dossier fouillé.
    pub profondeur: usize,
    /// Nombre maximal d'entrées examinées par dossier racine.
    pub max_entrees: usize,
    /// Nombre maximal de fichiers au nom inconnu dont on lit le signataire,
    /// les plus récents d'abord.
    pub max_signatures: usize,
    /// Au-delà, le fichier n'est pas un outil de prise en main (octets).
    pub max_taille: u64,
}

impl Default for Reglages {
    fn default() -> Self {
        Self {
            profondeur: 3,
            max_entrees: 20_000,
            max_signatures: 200,
            max_taille: 200 * 1024 * 1024,
        }
    }
}

const CLES_UNINSTALL: &[(Ruche, &str)] = &[
    (
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Ruche::Machine,
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
];

const CLE_SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";

const CLES_RUN: &[(Ruche, &str)] = &[
    (
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\Run",
    ),
    (
        Ruche::Utilisateur,
        r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
    ),
    (
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
    ),
    (
        Ruche::Machine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce",
    ),
    (
        Ruche::Machine,
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
    ),
];

const CLE_TERMINAL_SERVER: &str = r"SYSTEM\CurrentControlSet\Control\Terminal Server";

/// `Start` d'un service : 2 = démarrage automatique.
const SERVICE_AUTOMATIQUE: u64 = 2;

/// Programme installé repéré dans une clé `Uninstall`.
#[derive(Debug, Clone, Default)]
struct Installation {
    version: Option<String>,
    editeur_declare: Option<String>,
    emplacement: Option<PathBuf>,
}

#[derive(Debug, Clone)]
struct Service {
    nom: String,
    image: Option<PathBuf>,
    automatique: bool,
}

/// Toutes les traces d'un même outil.
#[derive(Debug, Clone, Default)]
pub(crate) struct Detection {
    installations: Vec<Installation>,
    services: Vec<Service>,
    /// Copies portables, avec « dans un dossier personnel exposé »
    /// (Téléchargements, Bureau, `%TEMP%`).
    portables: Vec<(PathBuf, bool)>,
    /// Fichiers reconnus à leur signataire, sous un autre nom.
    signes: Vec<PathBuf>,
    dans_run: bool,
    /// Règles du pare-feu qui autorisent ses connexions entrantes
    /// (descriptions sans donnée personnelle).
    regles_entrantes: BTreeSet<String>,
}

impl Detection {
    fn demarrage_auto(&self) -> bool {
        self.dans_run || self.services.iter().any(|s| s.automatique)
    }
}

/// Module « accès à distance ». Vérificateur de signature et catalogue
/// injectés (le catalogue viendra de la base de réputation, VIG-60).
pub struct ModuleAccesDistance {
    verificateur: Arc<dyn Verificateur>,
    catalogue: Arc<Catalogue>,
    reglages: Reglages,
}

impl ModuleAccesDistance {
    pub fn new(verificateur: Arc<dyn Verificateur>, catalogue: Arc<Catalogue>) -> Self {
        Self {
            verificateur,
            catalogue,
            reglages: Reglages::default(),
        }
    }

    pub fn avec_reglages(mut self, reglages: Reglages) -> Self {
        self.reglages = reglages;
        self
    }
}

impl Module for ModuleAccesDistance {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let mut a = Analyse {
            env: &ctx.env,
            catalogue: &self.catalogue,
            reglages: &self.reglages,
            detections: BTreeMap::new(),
            inconnus: Vec::new(),
            lances: BTreeSet::new(),
            services_inconnus: Vec::new(),
            sortie: SortieModule::default(),
        };
        a.programmes_installes();
        a.services();
        a.cles_run();
        a.pare_feu();
        for (dossier, expose, profondeur) in a.dossiers_fouilles() {
            if ctx.annulation.est_annulee() {
                return Ok(a.sortie);
            }
            a.fouiller(&dossier, expose, profondeur);
        }
        a.bureau_a_distance();
        let mut cache = HashMap::new();
        let mut verifier = |p: &Path| {
            cache
                .entry(p.to_path_buf())
                .or_insert_with(|| self.verificateur.verifier(p))
                .clone()
        };
        a.services_signes(ctx, &mut verifier);
        a.signataires(ctx, &mut verifier);
        let detections = std::mem::take(&mut a.detections);
        for (id, d) in detections {
            let Some(outil) = self.catalogue.outils.iter().find(|o| o.id == id) else {
                continue;
            };
            let element = decrire(outil, &d, &ctx.env, &mut verifier);
            a.sortie.elements.push(element);
        }
        Ok(a.sortie)
    }
}

struct Analyse<'a> {
    env: &'a Environnement,
    catalogue: &'a Catalogue,
    reglages: &'a Reglages,
    detections: BTreeMap<String, Detection>,
    /// Exécutables d'un dossier exposé au nom inconnu, avec leur date.
    inconnus: Vec<(SystemTime, PathBuf)>,
    /// Programmes des clés `Run` au nom inconnu.
    lances: BTreeSet<PathBuf>,
    /// Services dont ni le nom ni le fichier ne sont au catalogue.
    services_inconnus: Vec<(PathBuf, Service)>,
    sortie: SortieModule,
}

fn nom_ruche(r: Ruche) -> &'static str {
    match r {
        Ruche::Utilisateur => "HKCU",
        Ruche::Machine => "HKLM",
    }
}

impl Analyse<'_> {
    fn avertir(&mut self, code: &str, chemin: Option<String>, detail: impl Into<String>) {
        self.sortie
            .avertissements
            .push(Avertissement::new(code, chemin, detail));
    }

    fn detection(&mut self, id: &str) -> &mut Detection {
        self.detections.entry(id.to_owned()).or_default()
    }

    // --------------------------------------------- Programmes installés --

    fn programmes_installes(&mut self) {
        for &(ruche, base) in CLES_UNINSTALL {
            let libelle = format!("{}\\{base}", nom_ruche(ruche));
            let sous = match self.env.registre.sous_cles(ruche, base) {
                Ok(Some(s)) => s,
                Ok(None) => continue,
                Err(e) => {
                    self.avertir(e.code(ruche), Some(libelle), e.to_string());
                    continue;
                }
            };
            let mut illisibles = SousClesIllisibles::default();
            for nom in sous {
                let chemin = format!("{base}\\{nom}");
                let valeurs = match self.env.registre.valeurs_texte(ruche, &chemin) {
                    Ok(Some(v)) => v,
                    Ok(None) => continue,
                    Err(e) => {
                        illisibles.noter(ruche, &e);
                        continue;
                    }
                };
                let lire = |cle: &str| {
                    valeurs
                        .iter()
                        .find(|(n, _)| n.eq_ignore_ascii_case(cle))
                        .map(|(_, v)| v.trim().to_owned())
                        .filter(|v| !v.is_empty())
                };
                let Some(affiche) = lire("DisplayName") else {
                    continue;
                };
                let Some(outil) = self.catalogue.par_programme(&affiche) else {
                    continue;
                };
                let installation = Installation {
                    version: lire("DisplayVersion"),
                    editeur_declare: lire("Publisher"),
                    emplacement: lire("InstallLocation")
                        .map(|l| vers_chemin(l.trim_matches('"')))
                        .filter(|p| p.is_absolute() || p.has_root()),
                };
                let id = outil.id.clone();
                self.detection(&id).installations.push(installation);
            }
            self.sortie
                .avertissements
                .extend(illisibles.avertissement(libelle));
        }
    }

    // --------------------------------------------------------- Services --

    fn services(&mut self) {
        let sous = match self.env.registre.sous_cles(Ruche::Machine, CLE_SERVICES) {
            Ok(Some(s)) => s,
            Ok(None) => return,
            Err(e) => {
                self.avertir(
                    e.code(Ruche::Machine),
                    Some(format!("HKLM\\{CLE_SERVICES}")),
                    e.to_string(),
                );
                return;
            }
        };
        for nom in sous {
            let Some(outil) = self.catalogue.par_service(&nom) else {
                continue;
            };
            let id = outil.id.clone();
            let chemin = format!("{CLE_SERVICES}\\{nom}");
            let registre = &self.env.registre;
            let image = registre
                .valeur_texte(Ruche::Machine, &chemin, "ImagePath")
                .ok()
                .flatten()
                .and_then(|l| chemin_de_service(&l, self.env));
            let automatique = registre
                .valeur_entier(Ruche::Machine, &chemin, "Start")
                .ok()
                .flatten()
                == Some(SERVICE_AUTOMATIQUE);
            self.detection(&id).services.push(Service {
                nom,
                image,
                automatique,
            });
        }
        // Le nom d'un service se choisit à l'installation : les autres sont
        // jugés sur le fichier qu'ils lancent (avertissements déjà émis par
        // le module Programmes et services).
        for s in logiciels::services::lire(self.env, &mut Vec::new()) {
            if self.catalogue.par_service(&s.nom).is_some() {
                continue;
            }
            for fichier in s.variantes().into_iter().filter_map(|v| v.cible) {
                let service = Service {
                    nom: s.nom.clone(),
                    image: Some(fichier.clone()),
                    automatique: matches!(
                        s.type_demarrage,
                        logiciels::type_demarrage::AUTOMATIQUE
                            | logiciels::type_demarrage::AUTOMATIQUE_DIFFERE
                    ),
                };
                let outil = nom_fichier(&fichier)
                    .and_then(|n| self.catalogue.par_executable(&n))
                    .map(|o| o.id.clone());
                match outil {
                    Some(id) => self.detection(&id).services.push(service),
                    None => self.services_inconnus.push((fichier, service)),
                }
            }
        }
    }

    // ------------------------------------------------------- Clés Run --

    fn cles_run(&mut self) {
        let mut trouves = BTreeSet::new();
        for &(ruche, chemin) in CLES_RUN {
            // Une clé illisible est déjà signalée par le module Démarrage.
            let Ok(Some(valeurs)) = self.env.registre.valeurs_texte(ruche, chemin) else {
                continue;
            };
            for (_, commande) in valeurs {
                if let Some(outil) = outil_de_commande(self.catalogue, &commande) {
                    trouves.insert(outil.id.clone());
                } else if let Some(p) = chemin_de_service(&commande, self.env) {
                    self.lances.insert(p);
                }
            }
        }
        for id in trouves {
            self.detection(&id).dans_run = true;
        }
    }

    // ---------------------------------------------- Exécutables portables --

    /// (dossier, exposé, profondeur). Exposé : dossier où atterrit ce qu'on
    /// télécharge ou ce qu'un escroc fait lancer au téléphone.
    fn dossiers_fouilles(&self) -> Vec<(PathBuf, bool, usize)> {
        let p = self.reglages.profondeur;
        let mut d = Vec::new();
        // Registre illisible : signalé par les modules Raccourcis et
        // Téléchargements.
        let mut ignores = Vec::new();
        let telechargements = fichiers_bureau::emplacements_telechargements(self.env, &mut ignores);
        let bureau = fichiers_bureau::emplacements_bureau(self.env, &mut ignores);
        d.extend(
            telechargements
                .into_iter()
                .chain(bureau)
                .map(|x| (x, true, p)),
        );
        if let Some(t) = &self.env.systeme.temp {
            d.push((t.clone(), true, p));
        }
        if let Some(a) = &self.env.app_data {
            d.push((a.clone(), false, p));
        }
        if let Some(l) = &self.env.local_app_data {
            d.push((l.clone(), false, p));
        }
        d
    }

    fn fouiller(&mut self, racine: &Path, expose: bool, profondeur: usize) {
        let mut pile = vec![(racine.to_path_buf(), 0usize)];
        let mut vues = 0usize;
        while let Some((dossier, niveau)) = pile.pop() {
            let lecture = match std::fs::read_dir(&dossier) {
                Ok(l) => l,
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                // Sous-dossiers protégés (fréquents dans AppData) : ignorés
                // en silence ; seul un dossier racine illisible est signalé.
                Err(e) => {
                    if niveau == 0 {
                        self.avertir(
                            self.env
                                .code_lecture(&dossier, &e, codes::DOSSIER_ILLISIBLE),
                            Some(self.env.chemin_affiche(&dossier)),
                            e.kind().to_string(),
                        );
                    }
                    continue;
                }
            };
            for entree in lecture.filter_map(Result::ok) {
                vues += 1;
                if vues > self.reglages.max_entrees {
                    return;
                }
                // `file_type` ne suit pas les liens : liens symboliques et
                // jonctions sont ignorés (boucles, sortie du profil).
                let Ok(type_) = entree.file_type() else {
                    continue;
                };
                let chemin = entree.path();
                if type_.is_dir() {
                    if niveau + 1 < profondeur {
                        pile.push((chemin, niveau + 1));
                    }
                } else if type_.is_file() {
                    let Some(nom) = nom_fichier(&chemin) else {
                        continue;
                    };
                    if let Some(outil) = self.catalogue.par_executable(&nom) {
                        let id = outil.id.clone();
                        let d = self.detection(&id);
                        // %TEMP% est sous %LOCALAPPDATA% : pas de doublon.
                        match d.portables.iter_mut().find(|(p, _)| *p == chemin) {
                            Some(existant) => existant.1 |= expose,
                            None => d.portables.push((chemin, expose)),
                        }
                    } else if expose
                        && nom.to_lowercase().ends_with(".exe")
                        && let Ok(m) = entree.metadata()
                        && m.len() <= self.reglages.max_taille
                    {
                        let date = m.modified().unwrap_or(SystemTime::UNIX_EPOCH);
                        self.inconnus.push((date, chemin));
                    }
                }
            }
        }
    }

    // --------------------------------------------------- Signataires --

    /// Outil d'un service inconnu, d'après le signataire de son fichier :
    /// éditeur qui ne fait que cela, ou éditeur d'un outil dont un programme
    /// est rangé dans le même dossier (`AnyViewer\RCService.exe` à côté de
    /// `AnyViewer.exe`). Le booléen : le signataire a suffi.
    fn outil_du_service(&self, fichier: &Path, signataire: &str) -> Option<(&Outil, bool)> {
        if let Some(o) = self.catalogue.par_signataire(signataire) {
            return Some((o, true));
        }
        let nom = signataire.trim();
        let candidats: Vec<&Outil> = self
            .catalogue
            .outils
            .iter()
            .filter(|o| !o.integre_windows)
            .filter(|o| o.editeurs.iter().any(|e| e.eq_ignore_ascii_case(nom)))
            .collect();
        if candidats.is_empty() {
            return None;
        }
        std::fs::read_dir(fichier.parent()?)
            .ok()?
            .flatten()
            .take(self.reglages.max_entrees)
            .filter_map(|e| {
                self.catalogue
                    .par_executable(&e.file_name().to_string_lossy())
            })
            .find(|o| candidats.iter().any(|c| c.id == o.id))
            .map(|o| (o, false))
    }

    fn services_signes(&mut self, ctx: &Contexte, verifier: &mut dyn FnMut(&Path) -> InfoFichier) {
        for (fichier, service) in std::mem::take(&mut self.services_inconnus) {
            if ctx.annulation.est_annulee() {
                return;
            }
            let info = verifier(&fichier);
            if info.signature != EtatSignature::Valide {
                continue;
            }
            let Some((id, suffit)) = info
                .signataire
                .and_then(|s| self.outil_du_service(&fichier, &s))
                .map(|(o, suffit)| (o.id.clone(), suffit))
            else {
                continue;
            };
            let d = self.detection(&id);
            d.services.push(service);
            if suffit && !d.signes.contains(&fichier) {
                d.signes.push(fichier);
            }
        }
    }

    /// Outils renommés, reconnus à leur signataire. Seulement ceux dont
    /// aucune autre trace n'a été trouvée : un installateur oublié dans
    /// Téléchargements ne doit pas faire passer pour « modifié » un outil
    /// installé et déjà reconnu par l'utilisateur.
    fn signataires(&mut self, ctx: &Contexte, verifier: &mut dyn FnMut(&Path) -> InfoFichier) {
        let connus: BTreeSet<String> = self.detections.keys().cloned().collect();
        let mut fichiers = std::mem::take(&mut self.inconnus);
        fichiers.sort_unstable_by(|a, b| b.cmp(a));
        fichiers.truncate(self.reglages.max_signatures);
        let lances = std::mem::take(&mut self.lances);
        let tous = lances
            .into_iter()
            .map(|p| (p, true))
            .chain(fichiers.into_iter().map(|(_, p)| (p, false)));
        for (chemin, dans_run) in tous {
            if ctx.annulation.est_annulee() {
                return;
            }
            let info = verifier(&chemin);
            if info.signature != EtatSignature::Valide {
                continue;
            }
            let Some(outil) = info
                .signataire
                .and_then(|s| self.catalogue.par_signataire(&s))
                .filter(|o| !connus.contains(&o.id))
            else {
                continue;
            };
            let id = outil.id.clone();
            let d = self.detection(&id);
            d.dans_run |= dans_run;
            if !d.signes.contains(&chemin) {
                d.signes.push(chemin);
            }
        }
    }

    // ------------------------------------------------------ Pare-feu --

    /// Règles du pare-feu qui autorisent les connexions entrantes vers un
    /// exécutable du catalogue : l'outil peut alors être joint depuis le
    /// réseau sans action sur ce PC. Une clé illisible est déjà signalée par
    /// le module Réglages : pas de second avertissement ici.
    fn pare_feu(&mut self) {
        let mut ignores = Vec::new();
        let (regles, _) = pare_feu::lire_regles(self.env.registre.as_ref(), &mut ignores);
        for r in regles.iter().filter(|r| r.ouvre_en_entree()) {
            let Some(programme) = r.programme(self.env) else {
                continue;
            };
            let Some(nom) = nom_fichier(&programme) else {
                continue;
            };
            let Some(outil) = self.catalogue.par_executable(&nom) else {
                continue;
            };
            let id = outil.id.clone();
            let description = r.description(self.env);
            self.detection(&id).regles_entrantes.insert(description);
        }
    }

    // ------------------------------------------------ Bureau à distance --

    fn bureau_a_distance(&mut self) {
        let refus = self.env.registre.valeur_entier(
            Ruche::Machine,
            CLE_TERMINAL_SERVER,
            "fDenyTSConnections",
        );
        if let Ok(Some(0)) = refus {
            let cle = CleElement::nouvelle(Genre::OutilAccesDistance, &["bureauADistance"]);
            let mut e = Element::nouveau(cle, Genre::OutilAccesDistance, "Bureau à distance")
                .attribut(attr::ID, "bureauADistance")
                .attribut(attr::INTEGRE_WINDOWS, true)
                .attribut_suivi(attr::ETAT, "activee");
            e.verdict = Verdict::Ok;
            self.sortie.elements.push(e);
        }
    }
}

/// Outil dont un exécutable apparaît comme fichier lancé dans la commande
/// (précédé d'un séparateur ou d'un guillemet, ou en début de ligne).
fn outil_de_commande<'c>(catalogue: &'c Catalogue, commande: &str) -> Option<&'c Outil> {
    let bas = commande.to_lowercase();
    bas.match_indices(".exe").find_map(|(i, exe)| {
        let fin = i + exe.len();
        if !bas[fin..]
            .chars()
            .next()
            .is_none_or(|c| matches!(c, '"' | ' '))
        {
            return None;
        }
        let debut = bas[..i].rfind(['\\', '/', '"']).map_or(0, |d| d + 1);
        let nom = &bas[debut..fin];
        // `cmd /c anydesk.exe` : le nom peut aussi suivre un espace.
        catalogue.par_executable(nom).or_else(|| {
            nom.rsplit(' ')
                .next()
                .and_then(|n| catalogue.par_executable(n))
        })
    })
}

/// Gravité d'un état de signature pour retenir le pire.
fn rang(s: EtatSignature) -> u8 {
    match s {
        EtatSignature::Valide => 0,
        EtatSignature::Inconnue => 1,
        EtatSignature::NonSigne => 2,
        EtatSignature::Invalide => 3,
    }
}

/// Fichiers exécutables connus de la détection : copies portables, image
/// des services, exécutables attendus dans le dossier d'installation.
fn fichiers(outil: &Outil, d: &Detection) -> Vec<PathBuf> {
    let mut f: Vec<PathBuf> = d.portables.iter().map(|(p, _)| p.clone()).collect();
    f.extend(d.signes.iter().cloned());
    f.extend(d.services.iter().filter_map(|s| s.image.clone()));
    for i in &d.installations {
        if let Some(dossier) = &i.emplacement {
            f.extend(
                outil
                    .executables
                    .iter()
                    .map(|e| dossier.join(e))
                    .filter(|p| p.is_file()),
            );
        }
    }
    let mut vus = BTreeSet::new();
    f.retain(|p| vus.insert(p.clone()));
    f
}

/// Verdict et motifs d'un outil (fonction pure, testée).
pub(crate) fn juger(outil: &Outil, d: &Detection, infos: &[InfoFichier]) -> (Verdict, Vec<Motif>) {
    if outil.integre_windows {
        return (Verdict::Ok, Vec::new());
    }
    let motif = |code: &str| Motif {
        code: code.to_owned(),
        source: Some(outil.nom.clone()),
    };
    let mut m = vec![motif(motifs::DETECTE)];
    if d.portables.iter().any(|(_, expose)| *expose) {
        m.push(motif(motifs::PORTABLE));
    }
    if !d.signes.is_empty() {
        m.push(motif(motifs::SIGNATAIRE));
    }
    if infos.iter().any(|i| {
        matches!(
            i.signature,
            EtatSignature::NonSigne | EtatSignature::Invalide
        )
    }) {
        m.push(motif(motifs::NON_SIGNE));
    }
    let inattendu = !outil.editeurs.is_empty()
        && infos.iter().any(|i| {
            i.signature == EtatSignature::Valide
                && i.signataire.as_deref().is_some_and(|s| {
                    !outil
                        .editeurs
                        .iter()
                        .any(|e| e.eq_ignore_ascii_case(s.trim()))
                })
        });
    if inattendu {
        m.push(motif(motifs::EDITEUR_INATTENDU));
    }
    if d.demarrage_auto() {
        m.push(motif(motifs::DEMARRAGE_AUTO));
    }
    if !d.regles_entrantes.is_empty() {
        m.push(motif(motifs::REGLE_ENTRANTE));
    }
    (Verdict::AVerifier, m)
}

fn decrire(
    outil: &Outil,
    d: &Detection,
    env: &Environnement,
    verifier: &mut dyn FnMut(&Path) -> InfoFichier,
) -> Element {
    let fichiers = fichiers(outil, d);
    let infos: Vec<InfoFichier> = fichiers.iter().map(|p| verifier(p)).collect();

    let mut srcs = BTreeSet::new();
    if !d.installations.is_empty() {
        srcs.insert(sources::INSTALLE.to_owned());
    }
    if !d.services.is_empty() {
        srcs.insert(sources::SERVICE.to_owned());
    }
    if !d.portables.is_empty() {
        srcs.insert(sources::PORTABLE.to_owned());
    }
    if !d.signes.is_empty() {
        srcs.insert(sources::SIGNATURE.to_owned());
    }
    if !d.regles_entrantes.is_empty() {
        srcs.insert(sources::PARE_FEU.to_owned());
    }
    let mut emplacements: BTreeSet<String> =
        fichiers.iter().map(|p| env.chemin_affiche(p)).collect();
    for i in &d.installations {
        if let Some(e) = &i.emplacement {
            emplacements.insert(env.chemin_affiche(e));
        }
    }
    let version = d
        .installations
        .iter()
        .find_map(|i| i.version.clone())
        .map(Valeur::Texte)
        .unwrap_or(Valeur::Inconnu);
    let editeur = infos
        .iter()
        .find(|i| i.signature == EtatSignature::Valide)
        .and_then(|i| i.signataire.clone())
        .map(Valeur::Texte)
        .unwrap_or(Valeur::Inconnu);
    let signature = infos
        .iter()
        .map(|i| i.signature)
        .max_by_key(|s| rang(*s))
        .map(|s| Valeur::Texte(s.code().to_owned()))
        .unwrap_or(Valeur::Inconnu);

    let cle = CleElement::nouvelle(Genre::OutilAccesDistance, &[&outil.id]);
    let mut e = Element::nouveau(cle, Genre::OutilAccesDistance, outil.nom.clone())
        .attribut(attr::ID, outil.id.as_str())
        .attribut_suivi(attr::SOURCES, Valeur::Ensemble(srcs))
        .attribut_suivi(attr::VERSION, version)
        .attribut_suivi(attr::EDITEUR, editeur)
        .attribut_suivi(attr::SIGNATURE, signature)
        .attribut_suivi(attr::EMPLACEMENTS, Valeur::Ensemble(emplacements))
        .attribut_suivi(attr::DEMARRAGE_AUTO, d.demarrage_auto());
    if let Some(p) = d
        .installations
        .iter()
        .find_map(|i| i.editeur_declare.clone())
    {
        e = e.attribut(attr::EDITEUR_DECLARE, p);
    }
    if !d.services.is_empty() {
        e = e.attribut(
            attr::SERVICES,
            Valeur::Ensemble(d.services.iter().map(|s| s.nom.clone()).collect()),
        );
    }
    if !d.regles_entrantes.is_empty() {
        e = e.attribut(
            attr::REGLES_ENTRANTES,
            Valeur::Ensemble(d.regles_entrantes.clone()),
        );
    }
    if outil.integre_windows {
        e = e.attribut(attr::INTEGRE_WINDOWS, true);
    }
    let (verdict, motifs) = juger(outil, d, &infos);
    e.verdict = verdict;
    e.motifs = motifs;
    e
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn outil() -> Outil {
        Catalogue::embarque()
            .outils
            .into_iter()
            .find(|o| o.id == "anydesk")
            .unwrap()
    }

    fn codes_de(m: &[Motif]) -> Vec<&str> {
        m.iter().map(|m| m.code.as_str()).collect()
    }

    fn info(s: EtatSignature, signataire: Option<&str>) -> InfoFichier {
        InfoFichier {
            signature: s,
            signataire: signataire.map(str::to_owned),
            editeur_declare: None,
        }
    }

    #[test]
    fn verdicts() {
        let o = outil();
        let installe = Detection {
            installations: vec![Installation::default()],
            ..Default::default()
        };
        let (v, m) = juger(
            &o,
            &installe,
            &[info(EtatSignature::Valide, Some("AnyDesk Software GmbH"))],
        );
        assert_eq!(v, Verdict::AVerifier);
        assert_eq!(codes_de(&m), [motifs::DETECTE]);

        let portable = Detection {
            portables: vec![(PathBuf::from("/d/AnyDesk.exe"), true)],
            ..Default::default()
        };
        let (_, m) = juger(&o, &portable, &[info(EtatSignature::NonSigne, None)]);
        assert_eq!(
            codes_de(&m),
            [motifs::DETECTE, motifs::PORTABLE, motifs::NON_SIGNE]
        );

        let (_, m) = juger(
            &o,
            &installe,
            &[info(EtatSignature::Valide, Some("Autre Société"))],
        );
        assert!(codes_de(&m).contains(&motifs::EDITEUR_INATTENDU));

        let service = Detection {
            services: vec![Service {
                nom: "AnyDesk".into(),
                image: None,
                automatique: true,
            }],
            ..Default::default()
        };
        let (_, m) = juger(&o, &service, &[]);
        assert!(codes_de(&m).contains(&motifs::DEMARRAGE_AUTO));

        let mut integre = o.clone();
        integre.integre_windows = true;
        assert_eq!(juger(&integre, &portable, &[]), (Verdict::Ok, vec![]));
    }

    #[test]
    fn commandes_reconnues() {
        let c = Catalogue::embarque();
        let id = |s: &str| outil_de_commande(&c, s).map(|o| o.id.clone());
        assert_eq!(
            id(r#""C:\Program Files (x86)\AnyDesk\AnyDesk.exe" --tray"#).as_deref(),
            Some("anydesk")
        );
        assert_eq!(
            id(r"C:\x\tvnserver.exe -service").as_deref(),
            Some("tightvnc")
        );
        assert_eq!(
            id(r#""C:\Mes outils\AnyDesk (1).exe" --tray"#).as_deref(),
            Some("anydesk")
        );
        assert_eq!(id("cmd /c anydesk.exe").as_deref(), Some("anydesk"));
        assert_eq!(id(r"C:\x\notanydesk.exe"), None);
        assert_eq!(id(r"C:\x\anydesk.exe.bak"), None);
    }
}
