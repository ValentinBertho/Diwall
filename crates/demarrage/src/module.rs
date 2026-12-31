//! Module « démarrage » : ce que Windows lance tout seul (VIG-20, 21, 22).
//!
//! Sources lues, toutes en **lecture seule** :
//! - clés `Run` / `RunOnce` de HKCU et HKLM, vues 64 et 32 bits
//!   (`WOW6432Node`), et la clé `Run` des stratégies d'Explorer ;
//! - dossiers Démarrage de l'utilisateur et commun ;
//! - `Winlogon`, débogueurs IFEO et `AppInit_DLLs`
//!   ([`crate::cles_sensibles`]) ;
//! - tâches planifiées (fichiers de `%SystemRoot%\System32\Tasks`, sinon
//!   planificateur : [`crate::planificateur`]), hors tâches Microsoft signées
//!   par Microsoft.
//!
//! Chaque entrée devient un [`Element`] rattaché à son emplacement, avec sa
//! commande, le fichier réellement lancé, sa signature et son éditeur, et les
//! motifs des règles de suspicion ([`crate::regles`]).

use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use noyau::{
    Avertissement, CleElement, Contexte, Element, Environnement, ErreurModule, EtatSignature,
    Genre, InfoFichier, Module, Motif, Ruche, SortieModule, Valeur, Verdict, Verificateur, codes,
};

use crate::activation::{self, Activation};
use crate::cles_sensibles::{
    APPINIT, IFEO, VALEURS_WINLOGON, WINLOGON, commandes_winlogon, dll_appinit,
};
use crate::ligne_commande::{decouper, developper, est_sous, existe, nom_fichier, vers_chemin};
use crate::lnk;
use crate::planificateur::{
    self, LectureTaches, PlanificateurAbsent, SourceTaches, TacheBrute, lire_borne,
};
use crate::regles::{self, Lancement};
use crate::relais;
use crate::taches::{self, Action};

pub const ID_MODULE: &str = "demarrage";

/// Noms des attributs (clés de traduction `attribut.<nom>`).
pub mod attr {
    // Suivis : un changement compte entre deux scans.
    pub const COMMANDE: &str = "commande";
    pub const CIBLE: &str = "cible";
    pub const SIGNATURE: &str = "signature";
    pub const EDITEUR: &str = "editeur";
    pub const DECLENCHEURS: &str = "declencheurs";
    pub const ETAT: &str = "etat";
    // Informatifs.
    pub const PROGRAMME: &str = "programme";
    /// Programme par lequel passe la commande (`cmd.exe`).
    pub const RELAIS: &str = "relais";
    pub const ARGUMENTS: &str = "arguments";
    pub const FICHIER_PRESENT: &str = "fichierPresent";
    pub const EDITEUR_DECLARE: &str = "editeurDeclare";
    pub const AUTEUR: &str = "auteur";
    pub const MASQUEE: &str = "masquee";
    pub const PRIVILEGES_ELEVES: &str = "privilegesEleves";
    pub const CHEMIN_TACHE: &str = "cheminTache";
    pub const AUTRES_ACTIONS: &str = "autresActions";
    pub const NATURE: &str = "nature";
    /// `AppInit_DLLs` : Windows charge-t-il ces bibliothèques
    /// (`LoadAppInit_DLLs`) ? Suivi.
    pub const CHARGEE: &str = "chargee";
    pub const CHEMIN: &str = "chemin";
    pub const TACHES_MICROSOFT_EXCLUES: &str = "tachesMicrosoftExclues";
    pub const TACHES_ILLISIBLES: &str = "tachesIllisibles";
}

/// Codes d'avertissement propres au module.
pub mod avertissements {
    /// Des tâches présentes n'ont pas pu être lues (panne, fichier trop
    /// gros) : un seul avertissement, avec le nombre en détail.
    pub const TACHES_ILLISIBLES: &str = "tachesIllisibles";
    /// Windows ne montre pas à ce compte les tâches réservées à
    /// l'administrateur. Ce n'est pas une panne.
    pub const TACHES_RESERVEES: &str = "tachesReservees";
}

struct EmplacementRegistre {
    segments: [&'static str; 2],
    ruche: Ruche,
    chemin: &'static str,
}

const EMPLACEMENTS_REGISTRE: &[EmplacementRegistre] = &[
    EmplacementRegistre {
        segments: ["run", "hkcu"],
        ruche: Ruche::Utilisateur,
        chemin: r"Software\Microsoft\Windows\CurrentVersion\Run",
    },
    EmplacementRegistre {
        segments: ["runonce", "hkcu"],
        ruche: Ruche::Utilisateur,
        chemin: r"Software\Microsoft\Windows\CurrentVersion\RunOnce",
    },
    EmplacementRegistre {
        segments: ["run", "hkcu32"],
        ruche: Ruche::Utilisateur,
        chemin: r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
    },
    EmplacementRegistre {
        segments: ["runonce", "hkcu32"],
        ruche: Ruche::Utilisateur,
        chemin: r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce",
    },
    EmplacementRegistre {
        segments: ["strategie", "hkcu"],
        ruche: Ruche::Utilisateur,
        chemin: r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run",
    },
    EmplacementRegistre {
        segments: ["run", "hklm"],
        ruche: Ruche::Machine,
        chemin: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
    },
    EmplacementRegistre {
        segments: ["runonce", "hklm"],
        ruche: Ruche::Machine,
        chemin: r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce",
    },
    EmplacementRegistre {
        segments: ["run", "hklm32"],
        ruche: Ruche::Machine,
        chemin: r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
    },
    EmplacementRegistre {
        segments: ["runonce", "hklm32"],
        ruche: Ruche::Machine,
        chemin: r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce",
    },
    EmplacementRegistre {
        segments: ["strategie", "hklm"],
        ruche: Ruche::Machine,
        chemin: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run",
    },
];

fn nom_ruche(r: Ruche) -> &'static str {
    match r {
        Ruche::Utilisateur => "HKCU",
        Ruche::Machine => "HKLM",
    }
}

const SOUS_DOSSIER_DEMARRAGE: &[&str] =
    &["Microsoft", "Windows", "Start Menu", "Programs", "Startup"];

/// Module « démarrage ». Le vérificateur de signature est injecté
/// (`systeme::verificateur_systeme()` dans l'application, faux en test).
pub struct ModuleDemarrage {
    verificateur: Arc<dyn Verificateur>,
    planificateur: Arc<dyn SourceTaches>,
}

impl ModuleDemarrage {
    pub fn new(verificateur: Arc<dyn Verificateur>) -> Self {
        Self {
            verificateur,
            planificateur: Arc::new(PlanificateurAbsent),
        }
    }

    /// Planificateur interrogé quand le dossier des tâches est refusé
    /// (`systeme::source_taches()` dans l'application).
    pub fn avec_planificateur(mut self, source: Arc<dyn SourceTaches>) -> Self {
        self.planificateur = source;
        self
    }
}

impl Module for ModuleDemarrage {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let mut a = Analyse {
            env: &ctx.env,
            verificateur: self.verificateur.as_ref(),
            cache: HashMap::new(),
            sortie: SortieModule::default(),
        };
        for e in EMPLACEMENTS_REGISTRE {
            if ctx.annulation.est_annulee() {
                return Ok(a.sortie);
            }
            a.cle_run(e);
        }
        a.dossier_demarrage("utilisateur", ctx.env.app_data.as_deref());
        a.dossier_demarrage("commun", ctx.env.systeme.program_data.as_deref());
        if ctx.annulation.est_annulee() {
            return Ok(a.sortie);
        }
        a.winlogon();
        a.appinit();
        a.debogueurs(ctx);
        if !ctx.annulation.est_annulee() {
            a.taches_planifiees(ctx, self.planificateur.as_ref());
        }
        Ok(a.sortie)
    }
}

/// Résultat de la résolution d'une ligne de commande.
struct Resolution {
    lancement: Lancement,
    arguments: Option<String>,
    info: InfoFichier,
    fichier_present: bool,
}

impl Resolution {
    /// Signature retenue pour le verdict : celle d'un relais ne dit rien de
    /// ce qu'il lance.
    fn signature_jugee(&self) -> EtatSignature {
        if self.lancement.direct() {
            self.info.signature
        } else {
            EtatSignature::Inconnue
        }
    }
}

struct Analyse<'a> {
    env: &'a Environnement,
    verificateur: &'a dyn Verificateur,
    cache: HashMap<PathBuf, InfoFichier>,
    sortie: SortieModule,
}

impl Analyse<'_> {
    fn avertir(&mut self, code: &str, chemin: Option<String>, detail: impl Into<String>) {
        self.sortie
            .avertissements
            .push(Avertissement::new(code, chemin, detail));
    }

    fn info(&mut self, chemin: &Path) -> InfoFichier {
        if let Some(i) = self.cache.get(chemin) {
            return i.clone();
        }
        let i = self.verificateur.verifier(chemin);
        self.cache.insert(chemin.to_path_buf(), i.clone());
        i
    }

    /// Résout une ligne de commande brute (avec `%VAR%`) jusqu'au fichier
    /// réellement lancé ([`relais`]). Si elle lance plusieurs programmes, le
    /// plus douteux est retenu.
    fn resoudre(&mut self, ligne: &str) -> Resolution {
        let arguments = decouper(&developper(ligne, self.env), &existe).arguments;
        let mut retenue: Option<(u8, Resolution)> = None;
        for mut lancement in relais::denouer(ligne, self.env, &existe) {
            let cible = lancement.cible.clone();
            let fichier_present = cible.as_deref().is_some_and(existe);
            let info = match (&cible, fichier_present) {
                (Some(c), true) => self.info(c),
                _ => InfoFichier::inconnu(),
            };
            lancement.signature = Some(info.signature);
            let doute = if regles::suspect(&regles::evaluer(&lancement, self.env)) {
                2
            } else {
                u8::from(!lancement.direct() || info.signature != EtatSignature::Valide)
            };
            if retenue.as_ref().is_none_or(|(d, _)| doute > *d) {
                retenue = Some((
                    doute,
                    Resolution {
                        lancement,
                        arguments: None,
                        info,
                        fichier_present,
                    },
                ));
            }
        }
        let mut r = retenue.map_or_else(
            || Resolution {
                lancement: Lancement::default(),
                arguments: None,
                info: InfoFichier::inconnu(),
                fichier_present: false,
            },
            |(_, r)| r,
        );
        r.arguments = (!arguments.is_empty()).then_some(arguments);
        r
    }

    /// Attributs et verdict communs à une entrée lancée par `r`.
    fn decrire(&self, mut e: Element, commande: &str, r: &Resolution) -> Element {
        let env = self.env;
        e = e
            .attribut_suivi(attr::COMMANDE, commande)
            .attribut_suivi(
                attr::CIBLE,
                r.lancement
                    .cible
                    .as_deref()
                    .map(|c| Valeur::Texte(env.chemin_affiche(c)))
                    .unwrap_or(Valeur::Inconnu),
            )
            .attribut_suivi(attr::SIGNATURE, r.info.signature.code())
            .attribut_suivi(
                attr::EDITEUR,
                r.info
                    .signataire
                    .clone()
                    .map(Valeur::Texte)
                    .unwrap_or(Valeur::Inconnu),
            )
            .attribut(attr::FICHIER_PRESENT, r.fichier_present);
        if r.info.signataire.is_none()
            && let Some(d) = &r.info.editeur_declare
        {
            e = e.attribut(attr::EDITEUR_DECLARE, d.as_str());
        }
        if let Some(p) = &r.lancement.programme
            && r.lancement.cible.as_ref() != Some(p)
        {
            e = e.attribut(attr::PROGRAMME, env.chemin_affiche(p));
        }
        if let Some(relais) = &r.lancement.relais {
            e = e.attribut(attr::RELAIS, relais.as_str());
        }
        if let Some(a) = &r.arguments {
            e = e.attribut(attr::ARGUMENTS, a.as_str());
        }
        e
    }

    fn conclure(e: &mut Element, motifs: Vec<Motif>, signatures: &[EtatSignature]) {
        let mut vus = BTreeSet::new();
        e.motifs = motifs
            .into_iter()
            .filter(|m| vus.insert((m.code.clone(), m.source.clone())))
            .collect();
        let diwall_seul = !e.motifs.is_empty() && e.motifs.iter().all(|m| m.code == codes::DIWALL);
        e.verdict = if diwall_seul {
            Verdict::Ok
        } else if regles::suspect(&e.motifs) {
            Verdict::AVerifier
        } else if !signatures.is_empty() && signatures.iter().all(|s| *s == EtatSignature::Valide) {
            Verdict::Ok
        } else {
            Verdict::NonEvalue
        };
    }

    fn emplacement(
        &mut self,
        segments: &[&str],
        libelle: String,
        nature: &str,
        chemin: Option<String>,
    ) -> Element {
        let cle = CleElement::nouvelle(Genre::EmplacementDemarrage, segments);
        let mut e = Element::nouveau(cle, Genre::EmplacementDemarrage, libelle)
            .attribut(attr::NATURE, nature);
        if let Some(c) = chemin {
            e = e.attribut(attr::CHEMIN, c);
        }
        e
    }

    // ------------------------------------------------------------ Registre --

    fn cle_run(&mut self, e: &EmplacementRegistre) {
        let libelle = format!("{}\\{}", nom_ruche(e.ruche), e.chemin);
        let valeurs = match self.env.registre.valeurs_texte(e.ruche, e.chemin) {
            Ok(Some(v)) if !v.is_empty() => v,
            Ok(_) => return,
            Err(err) => {
                self.avertir(err.code(e.ruche), Some(libelle), err.to_string());
                return;
            }
        };
        let conteneur = self.emplacement(&e.segments, libelle, "registre", None);
        let parent = conteneur.cle.clone();
        self.sortie.elements.push(conteneur);
        for (nom, commande) in valeurs {
            let nom_cle = if nom.is_empty() {
                "@".to_owned()
            } else {
                nom.to_lowercase()
            };
            let cle = CleElement::nouvelle(
                Genre::EntreeDemarrage,
                &[e.segments[0], e.segments[1], &nom_cle],
            );
            let activation = (!nom.is_empty())
                .then(|| self.activation(e.segments[0], e.segments[1], &nom))
                .flatten();
            let libelle = if nom.is_empty() {
                "(par défaut)".to_owned()
            } else {
                nom
            };
            let r = self.resoudre(&commande);
            let element =
                Element::nouveau(cle, Genre::EntreeDemarrage, libelle).avec_parent(&parent);
            let mut element =
                Self::avec_activation(self.decrire(element, &commande, &r), activation);
            let motifs = regles::evaluer(&r.lancement, self.env);
            Self::conclure(&mut element, motifs, &[r.signature_jugee()]);
            self.sortie.elements.push(element);
        }
    }

    // ---------------------------------------------------- Autres clés --

    /// Entrée qui lance `lignes` : la plus douteuse est décrite, les motifs
    /// et les signatures de toutes comptent.
    fn entree_registre(
        &self,
        segments: &[&str; 3],
        libelle: &str,
        parent: &CleElement,
        valeur: &str,
        resolutions: &[Resolution],
    ) -> Element {
        let cle = CleElement::nouvelle(Genre::EntreeDemarrage, segments);
        let mut e = Element::nouveau(cle, Genre::EntreeDemarrage, libelle).avec_parent(parent);
        let douteuse = resolutions.iter().max_by_key(|r| {
            let motifs = regles::evaluer(&r.lancement, self.env);
            (
                regles::suspect(&motifs),
                r.signature_jugee() != EtatSignature::Valide,
            )
        });
        if let Some(r) = douteuse {
            e = self.decrire(e, valeur, r);
        }
        let motifs = resolutions
            .iter()
            .flat_map(|r| regles::evaluer(&r.lancement, self.env))
            .collect();
        let signatures: Vec<EtatSignature> = resolutions
            .iter()
            .map(Resolution::signature_jugee)
            .collect();
        Self::conclure(&mut e, motifs, &signatures);
        e
    }

    /// Valeur texte non vide ; un refus ou une panne donne un avertissement.
    fn valeur_ou_avis(&mut self, ruche: Ruche, cle: &str, nom: &str) -> Option<String> {
        match self.env.registre.valeur_texte(ruche, cle, nom) {
            Ok(v) => v.filter(|v| !v.trim().is_empty()),
            Err(err) => {
                let chemin = format!("{}\\{cle}", nom_ruche(ruche));
                self.avertir(err.code(ruche), Some(chemin), err.to_string());
                None
            }
        }
    }

    /// Conteneur et entrées d'un emplacement, s'il y a des entrées.
    fn ranger(
        &mut self,
        nature: &str,
        portee: &str,
        chemin: String,
        entrees: impl FnOnce(&mut Self, &CleElement) -> Vec<Element>,
    ) {
        let conteneur = self.emplacement(&[nature, portee], chemin, nature, None);
        let entrees = entrees(self, &conteneur.cle);
        if !entrees.is_empty() {
            self.sortie.elements.push(conteneur);
            self.sortie.elements.extend(entrees);
        }
    }

    /// Le programme normal de Windows, seul et signé par Microsoft.
    fn est_normal(&self, resolutions: &[Resolution], normal: &[&str]) -> bool {
        let Some(windows) = &self.env.systeme.windows else {
            return false;
        };
        let attendu = normal.iter().fold(windows.clone(), |p, s| p.join(s));
        let [r] = resolutions else { return false };
        r.arguments.is_none()
            && r.lancement.cible.as_deref().is_some_and(|c| {
                c.components().count() == attendu.components().count() && est_sous(c, &attendu)
            })
            && r.signature_jugee() == EtatSignature::Valide
            && regles::signataire_microsoft(r.info.signataire.as_deref())
    }

    fn winlogon(&mut self) {
        for portee in ["hklm", "hkcu"] {
            let valeurs = VALEURS_WINLOGON.iter().filter(|v| v.portee == portee);
            let ruche = if portee == "hklm" {
                Ruche::Machine
            } else {
                Ruche::Utilisateur
            };
            let chemin = format!("{}\\{WINLOGON}", nom_ruche(ruche));
            self.ranger("winlogon", portee, chemin, |a, parent| {
                let mut entrees = Vec::new();
                for v in valeurs {
                    let Some(valeur) = a.valeur_ou_avis(v.ruche, WINLOGON, v.nom) else {
                        continue;
                    };
                    let resolutions: Vec<Resolution> = commandes_winlogon(&valeur)
                        .iter()
                        .map(|c| a.resoudre(c))
                        .collect();
                    if resolutions.is_empty() || a.est_normal(&resolutions, v.normal) {
                        continue;
                    }
                    let segments = ["winlogon", portee, &v.nom.to_lowercase()];
                    let libelle = format!("{} (Winlogon)", v.nom);
                    entrees.push(a.entree_registre(
                        &segments,
                        &libelle,
                        parent,
                        &valeur,
                        &resolutions,
                    ));
                }
                entrees
            });
        }
    }

    /// Une DLL que Windows ne charge pas pour l'instant (`LoadAppInit_DLLs`
    /// à 0, l'état normal) est montrée quand même : une seule valeur à
    /// changer suffit pour l'activer.
    fn appinit(&mut self) {
        for (portee, cle, dossier) in APPINIT {
            self.ranger("appinit", portee, format!("HKLM\\{cle}"), |a, parent| {
                let Some(valeur) = a.valeur_ou_avis(Ruche::Machine, cle, "AppInit_DLLs") else {
                    return Vec::new();
                };
                let resolutions: Vec<Resolution> = dll_appinit(&valeur)
                    .iter()
                    .map(|dll| {
                        let ligne = if dll.contains(['\\', '/']) {
                            format!("\"{dll}\"")
                        } else {
                            format!("\"%SystemRoot%\\{dossier}\\{dll}\"")
                        };
                        a.resoudre(&ligne)
                    })
                    .collect();
                if resolutions.is_empty() {
                    return Vec::new();
                }
                let chargee = a
                    .env
                    .registre
                    .valeur_entier(Ruche::Machine, cle, "LoadAppInit_DLLs")
                    .ok()
                    .flatten()
                    .is_some_and(|v| v != 0);
                let segments = ["appinit", portee, "appinit_dlls"];
                let e = a.entree_registre(&segments, "AppInit_DLLs", parent, &valeur, &resolutions);
                vec![e.attribut_suivi(attr::CHARGEE, chargee)]
            });
        }
    }

    /// Débogueurs `Image File Execution Options` : Windows lance le débogueur
    /// à la place du programme, dont il lui passe le nom.
    fn debogueurs(&mut self, ctx: &Contexte) {
        // Certaines versions de Windows montrent la même clé dans les deux
        // vues : une seule entrée suffit.
        let mut vus = BTreeSet::new();
        for (portee, cle) in IFEO {
            let programmes = match self.env.registre.sous_cles(Ruche::Machine, cle) {
                Ok(p) => p.unwrap_or_default(),
                Err(err) => {
                    let code = err.code(Ruche::Machine);
                    self.avertir(code, Some(format!("HKLM\\{cle}")), err.to_string());
                    continue;
                }
            };
            self.ranger("ifeo", portee, format!("HKLM\\{cle}"), |a, parent| {
                let mut entrees = Vec::new();
                for nom in programmes {
                    if ctx.annulation.est_annulee() {
                        break;
                    }
                    let sous_cle = format!("{cle}\\{nom}");
                    let Some(valeur) = a.valeur_ou_avis(Ruche::Machine, &sous_cle, "Debugger")
                    else {
                        continue;
                    };
                    let bas = nom.to_lowercase();
                    if !vus.insert((bas.clone(), valeur.clone())) {
                        continue;
                    }
                    let r = a.resoudre(&format!("{valeur} \"{nom}\""));
                    let segments = ["ifeo", portee, bas.as_str()];
                    // Le nom du programme lancé d'abord : c'est lui que la
                    // question « Connaissez-vous ce programme ? » vise.
                    let lance = r.lancement.cible.as_deref().and_then(Path::file_name);
                    let accessibilite = regles::accessibilite_remplacee(&nom);
                    let libelle = match lance {
                        Some(l) => format!("{} ({nom})", l.to_string_lossy()),
                        None => nom,
                    };
                    let mut e = a.entree_registre(&segments, &libelle, parent, &valeur, &[r]);
                    if let Some(motif) = accessibilite {
                        // Plus précis que « programme non identifié ».
                        e.motifs
                            .retain(|m| m.code != regles::code::LANCEMENT_OPAQUE);
                        e.motifs.insert(0, motif);
                        e.verdict = Verdict::AVerifier;
                    }
                    entrees.push(e);
                }
                entrees
            });
        }
    }

    // ------------------------------------------------- Dossiers Démarrage --

    fn dossier_demarrage(&mut self, portee: &'static str, base: Option<&Path>) {
        let Some(base) = base else { return };
        let dossier = SOUS_DOSSIER_DEMARRAGE
            .iter()
            .fold(base.to_path_buf(), |p, s| p.join(s));
        let affiche = self.env.chemin_affiche(&dossier);
        let lecture = match std::fs::read_dir(&dossier) {
            Ok(l) => l,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                let code = self
                    .env
                    .code_lecture(&dossier, &e, codes::DOSSIER_ILLISIBLE);
                self.avertir(code, Some(affiche), e.kind().to_string());
                return;
            }
        };
        let mut fichiers: Vec<PathBuf> = lecture
            .filter_map(Result::ok)
            .map(|d| d.path())
            .filter(|p| p.is_file())
            .filter(|p| nom_fichier(p).as_deref() != Some("desktop.ini"))
            .collect();
        if fichiers.is_empty() {
            return;
        }
        fichiers.sort();
        let conteneur = self.emplacement(&["dossier", portee], affiche.clone(), "dossier", None);
        let parent = conteneur.cle.clone();
        self.sortie.elements.push(conteneur);
        for fichier in fichiers {
            let nom = fichier
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let cle = CleElement::nouvelle(
                Genre::EntreeDemarrage,
                &["dossier", portee, &nom.to_lowercase()],
            );
            let element =
                Element::nouveau(cle, Genre::EntreeDemarrage, nom.clone()).avec_parent(&parent);
            let est_raccourci = nom.to_ascii_lowercase().ends_with(".lnk");
            let ligne = if est_raccourci {
                match self.lire_raccourci(&fichier) {
                    Some(l) => l,
                    None => {
                        let element = element
                            .attribut_suivi(attr::COMMANDE, Valeur::Inconnu)
                            .attribut_suivi(attr::CIBLE, Valeur::Inconnu);
                        self.sortie.elements.push(element);
                        continue;
                    }
                }
            } else {
                // Fichier déposé tel quel : il est lui-même lancé.
                format!("\"{}\"", fichier.to_string_lossy())
            };
            let r = self.resoudre(&ligne);
            let commande = if est_raccourci {
                ligne.clone()
            } else {
                self.env.chemin_affiche(&fichier)
            };
            let activation = self.activation("dossier", portee, &nom);
            let mut element =
                Self::avec_activation(self.decrire(element, &commande, &r), activation);
            let motifs = regles::evaluer(&r.lancement, self.env);
            Self::conclure(&mut element, motifs, &[r.signature_jugee()]);
            self.sortie.elements.push(element);
        }
    }

    /// État `StartupApproved` d'une entrée (VIG-23). `None` si la valeur est
    /// absente (l'entrée est alors activée) ou illisible : on ne signale pas
    /// d'avertissement pour une information secondaire.
    fn activation(&self, source: &str, portee: &str, nom: &str) -> Option<Activation> {
        let (ruche, chemin) = activation::emplacement(source, portee)?;
        let octets = self
            .env
            .registre
            .valeur_binaire(ruche, chemin, nom)
            .ok()??;
        activation::decoder(&octets)
    }

    /// Décision : l'attribut `etat` n'est posé que si Windows a enregistré
    /// un état (valeur présente), pour ne pas faire apparaître un changement
    /// sur toutes les entrées à la mise à jour de Diwall. Le verdict ne
    /// change pas : une entrée désactivée peut être réactivée par n'importe
    /// quel programme (même règle que les extensions désactivées).
    fn avec_activation(e: Element, activation: Option<Activation>) -> Element {
        match activation {
            Some(Activation::Activee) => e.attribut_suivi(attr::ETAT, "activee"),
            Some(Activation::Desactivee { .. }) => e.attribut_suivi(attr::ETAT, "desactivee"),
            None => e,
        }
    }

    /// Ligne de commande équivalente à un raccourci, ou `None` (avertissement
    /// déjà émis).
    fn lire_raccourci(&mut self, fichier: &Path) -> Option<String> {
        let affiche = self.env.chemin_affiche(fichier);
        let octets = match lire_borne(fichier) {
            Ok(o) => o,
            Err(e) => {
                let code = self.env.code_lecture(fichier, &e, codes::FICHIER_ILLISIBLE);
                self.avertir(code, Some(affiche), e.to_string());
                return None;
            }
        };
        let Some(r) = lnk::lire(&octets) else {
            self.avertir(
                codes::FORMAT_INATTENDU,
                Some(affiche),
                "raccourci illisible",
            );
            return None;
        };
        let Some(cible) = r.cible else {
            self.avertir(
                codes::FORMAT_INATTENDU,
                Some(affiche),
                "raccourci sans cible lisible",
            );
            return None;
        };
        let cible = if r.cible_relative {
            fichier
                .parent()
                .map(|d| d.join(vers_chemin(&cible)).to_string_lossy().into_owned())
                .unwrap_or(cible)
        } else {
            cible
        };
        Some(match r.arguments {
            Some(a) => format!("\"{cible}\" {a}"),
            None => format!("\"{cible}\""),
        })
    }

    // ------------------------------------------------ Tâches planifiées --

    fn taches_planifiees(&mut self, ctx: &Contexte, planificateur: &dyn SourceTaches) {
        let Some(windows) = self.env.systeme.windows.clone() else {
            return;
        };
        let racine = windows.join("System32").join("Tasks");
        let dossier = planificateur::lire_dossier(&racine);
        if matches!(&dossier, Err(e) if e.kind() == std::io::ErrorKind::NotFound) {
            return;
        }
        let affiche = self.env.chemin_affiche(&racine);
        match planificateur::completer(dossier, planificateur) {
            Ok(lecture) => self.presenter_taches(ctx, affiche, lecture),
            Err(e) => self.avertir(codes::DOSSIER_ILLISIBLE, Some(affiche), e),
        }
    }

    fn presenter_taches(&mut self, ctx: &Contexte, affiche: String, lecture: LectureTaches) {
        let mut conteneur = self.emplacement(&["taches"], affiche.clone(), "taches", None);
        let parent = conteneur.cle.clone();
        let mut elements = Vec::new();
        let mut exclues = 0i64;
        for TacheBrute { relatif, xml } in lecture.taches {
            if ctx.annulation.est_annulee() {
                break;
            }
            let tache = match taches::lire(&xml) {
                Ok(t) => t,
                Err(e) => {
                    let chemin = format!("{affiche}\\{}", relatif.join("\\"));
                    self.avertir(codes::FORMAT_INATTENDU, Some(chemin), e.to_string());
                    continue;
                }
            };
            match self.element_tache(&relatif, &tache, &parent) {
                Some(e) => elements.push(e),
                None => exclues += 1,
            }
        }
        let illisibles = lecture.illisibles;
        if illisibles > 0 {
            self.avertir(
                avertissements::TACHES_ILLISIBLES,
                Some(affiche.clone()),
                format!("{illisibles} tâche(s) illisible(s)"),
            );
        }
        if lecture.reservees {
            self.avertir(
                avertissements::TACHES_RESERVEES,
                Some(affiche),
                "tâches refusées à ce compte par Windows",
            );
        }
        conteneur = conteneur
            .attribut(attr::TACHES_MICROSOFT_EXCLUES, Valeur::Entier(exclues))
            .attribut(
                attr::TACHES_ILLISIBLES,
                Valeur::Entier(i64::from(illisibles)),
            );
        if !elements.is_empty() || illisibles > 0 {
            self.sortie.elements.push(conteneur);
            self.sortie.elements.extend(elements);
        }
    }

    fn texte_registre(&self, ruche: Ruche, cle: &str, nom: &str) -> Option<String> {
        self.env
            .registre
            .valeur_texte(ruche, cle, nom)
            .ok()
            .flatten()
            .filter(|v| !v.trim().is_empty())
    }

    /// Commande d'un objet COM, d'après le registre : DLL, programme, ou
    /// service qui l'héberge. HKCU l'emporte, comme pour Windows : c'est
    /// justement là qu'un détournement se loge.
    fn commande_com(&self, clsid: &str) -> Option<String> {
        let cle = format!(r"Software\Classes\CLSID\{clsid}");
        for ruche in [Ruche::Utilisateur, Ruche::Machine] {
            if let Some(dll) = self.texte_registre(ruche, &format!(r"{cle}\InprocServer32"), "") {
                return Some(format!("\"{}\"", dll.trim().trim_matches('"')));
            }
            if let Some(exe) = self.texte_registre(ruche, &format!(r"{cle}\LocalServer32"), "") {
                return Some(exe);
            }
        }
        let appid = self.texte_registre(Ruche::Machine, &cle, "AppID")?;
        let service = self.texte_registre(
            Ruche::Machine,
            &format!(r"Software\Classes\AppID\{appid}"),
            "LocalService",
        )?;
        let service = format!(r"SYSTEM\CurrentControlSet\Services\{service}");
        // `svchost` ne dit rien : la DLL du service est ce qui compte.
        self.texte_registre(
            Ruche::Machine,
            &format!(r"{service}\Parameters"),
            "ServiceDll",
        )
        .map(|dll| format!("\"{}\"", dll.trim().trim_matches('"')))
        .or_else(|| {
            self.texte_registre(Ruche::Machine, &service, "ImagePath")
                .filter(|image| !image.to_ascii_lowercase().contains("svchost"))
        })
    }

    /// Élément d'une tâche, ou `None` si c'est une tâche Microsoft dont tous
    /// les fichiers sont signés par Microsoft (exclue).
    fn element_tache(
        &mut self,
        relatif: &[String],
        tache: &taches::Tache,
        parent: &CleElement,
    ) -> Option<Element> {
        let chemin_tache = format!("\\{}", relatif.join("\\"));
        let sous_microsoft = relatif
            .first()
            .is_some_and(|d| d.eq_ignore_ascii_case("Microsoft"))
            && relatif.len() > 1;

        let mut lignes = Vec::new();
        let mut resolutions = Vec::new();
        for action in &tache.actions {
            let ligne = match action {
                Action::Exec {
                    commande,
                    arguments,
                } => {
                    let programme = if commande.starts_with('"') || !commande.contains(' ') {
                        commande.clone()
                    } else {
                        format!("\"{commande}\"")
                    };
                    match arguments {
                        Some(a) => format!("{programme} {a}"),
                        None => programme,
                    }
                }
                Action::ComHandler { clsid } => match self.commande_com(clsid) {
                    Some(commande) => commande,
                    None => {
                        lignes.push((format!("COM {clsid}"), None));
                        continue;
                    }
                },
                Action::Autre(nom) => {
                    lignes.push((nom.clone(), None));
                    continue;
                }
            };
            let r = self.resoudre(&ligne);
            resolutions.push(r);
            lignes.push((ligne, Some(resolutions.len() - 1)));
        }

        let signe_microsoft = |r: &Resolution| {
            r.signature_jugee() == EtatSignature::Valide
                && regles::signataire_microsoft(r.info.signataire.as_deref())
        };
        let toutes_resolues = lignes.iter().all(|(_, r)| r.is_some());
        if sous_microsoft && toutes_resolues && resolutions.iter().all(signe_microsoft) {
            return None;
        }

        let segments: Vec<String> = relatif.iter().map(|s| s.to_lowercase()).collect();
        let segments: Vec<&str> = segments.iter().map(String::as_str).collect();
        let cle = CleElement::nouvelle(Genre::TachePlanifiee, &segments);
        let libelle = relatif.last().cloned().unwrap_or_default();
        let mut e = Element::nouveau(cle, Genre::TachePlanifiee, libelle).avec_parent(parent);

        let premiere = lignes.iter().find_map(|(l, r)| r.map(|i| (l.clone(), i)));
        match premiere {
            Some((ligne, i)) => e = self.decrire(e, &ligne, &resolutions[i]),
            None => {
                let commande = lignes
                    .first()
                    .map(|(l, _)| Valeur::Texte(l.clone()))
                    .unwrap_or(Valeur::Inconnu);
                e = e
                    .attribut_suivi(attr::COMMANDE, commande)
                    .attribut_suivi(attr::CIBLE, Valeur::Inconnu);
            }
        }
        let autres: BTreeSet<String> = lignes.iter().skip(1).map(|(l, _)| l.clone()).collect();
        if !autres.is_empty() {
            e = e.attribut(attr::AUTRES_ACTIONS, autres);
        }
        e = e
            .attribut_suivi(attr::DECLENCHEURS, tache.declencheurs.clone())
            .attribut_suivi(
                attr::ETAT,
                if tache.active {
                    "activee"
                } else {
                    "desactivee"
                },
            )
            .attribut(attr::CHEMIN_TACHE, chemin_tache)
            .attribut(attr::MASQUEE, tache.masquee)
            .attribut(attr::PRIVILEGES_ELEVES, tache.privileges_eleves);
        if let Some(a) = &tache.auteur {
            e = e.attribut(attr::AUTEUR, a.as_str());
        }
        let motifs: Vec<Motif> = resolutions
            .iter()
            .flat_map(|r| regles::evaluer(&r.lancement, self.env))
            .collect();
        let signatures: Vec<EtatSignature> = resolutions
            .iter()
            .map(Resolution::signature_jugee)
            .collect();
        Self::conclure(&mut e, motifs, &signatures);
        Some(e)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use noyau::{Annulation, RegistreMemoire, VerificateurMemoire};

    use super::*;

    /// Compte ordinaire : le dossier des tâches est fermé, le planificateur
    /// répond. La tâche garde la même clé que lue par l'administrateur.
    #[test]
    fn taches_du_planificateur_presentees_comme_les_fichiers() {
        let env = Environnement::sous_racine(Path::new("/r"), Arc::new(RegistreMemoire::new()));
        let ctx = Contexte {
            env,
            annulation: Annulation::new(),
        };
        let v = VerificateurMemoire::new();
        let mut a = Analyse {
            env: &ctx.env,
            verificateur: &v,
            cache: HashMap::new(),
            sortie: SortieModule::default(),
        };
        let xml = r#"<?xml version="1.0" encoding="UTF-16"?><Task><Triggers><LogonTrigger/></Triggers>
            <Actions><Exec><Command>C:\Outils\é.exe</Command></Exec></Actions></Task>"#;
        let lecture = LectureTaches {
            taches: vec![TacheBrute {
                relatif: vec!["Éditeur".into(), "Agent".into()],
                xml: xml.into(),
            }],
            illisibles: 0,
            reservees: true,
        };
        a.presenter_taches(&ctx, r"%SystemRoot%\System32\Tasks".into(), lecture);
        let cles: Vec<&str> = a.sortie.elements.iter().map(|e| e.cle.as_str()).collect();
        assert_eq!(cles, ["emplacement:taches", "tache:éditeur/agent"]);
        let codes: Vec<&str> = a
            .sortie
            .avertissements
            .iter()
            .map(|a| a.code.as_str())
            .collect();
        assert_eq!(codes, [avertissements::TACHES_RESERVEES]);
    }
}
