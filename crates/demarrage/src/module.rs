//! Module « démarrage » : ce que Windows lance tout seul (VIG-20, 21, 22).
//!
//! Sources lues, toutes en **lecture seule** :
//! - clés `Run` / `RunOnce` de HKCU et HKLM, vues 64 et 32 bits
//!   (`WOW6432Node`), et la clé `Run` des stratégies d'Explorer ;
//! - dossiers Démarrage de l'utilisateur et commun ;
//! - tâches planifiées (fichiers de `%SystemRoot%\System32\Tasks`), hors
//!   tâches Microsoft signées par Microsoft.
//!
//! Chaque entrée devient un [`Element`] rattaché à son emplacement, avec sa
//! commande, le fichier réellement lancé, sa signature et son éditeur, et les
//! motifs des règles de suspicion ([`crate::regles`]).

use std::collections::{BTreeSet, HashMap};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use noyau::{
    Avertissement, CleElement, Contexte, Element, Environnement, ErreurModule, EtatSignature,
    Genre, InfoFichier, Module, Motif, Ruche, SortieModule, Valeur, Verdict, Verificateur, codes,
};

use crate::activation::{self, Activation};
use crate::ligne_commande::{decouper, developper, nom_fichier, vers_chemin};
use crate::lnk;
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
    pub const CHEMIN: &str = "chemin";
    pub const TACHES_MICROSOFT_EXCLUES: &str = "tachesMicrosoftExclues";
    pub const TACHES_ILLISIBLES: &str = "tachesIllisibles";
}

/// Codes d'avertissement propres au module.
pub mod avertissements {
    /// Des fichiers de tâches n'ont pas pu être lus (droits insuffisants) :
    /// un seul avertissement, avec le nombre en détail.
    pub const TACHES_ILLISIBLES: &str = "tachesIllisibles";
}

/// Taille maximale d'un fichier de tâche ou de raccourci lu.
const TAILLE_MAX: u64 = 1024 * 1024;
/// Profondeur maximale des sous-dossiers de tâches.
const PROFONDEUR_TACHES: usize = 16;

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
}

impl ModuleDemarrage {
    pub fn new(verificateur: Arc<dyn Verificateur>) -> Self {
        Self { verificateur }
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
        if !ctx.annulation.est_annulee() {
            a.taches_planifiees(ctx);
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

fn existe(p: &Path) -> bool {
    p.is_file()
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
                self.avertir(codes::REGISTRE_ILLISIBLE, Some(libelle), err.to_string());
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
                self.avertir(
                    codes::DOSSIER_ILLISIBLE,
                    Some(affiche),
                    e.kind().to_string(),
                );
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
                self.avertir(codes::FICHIER_ILLISIBLE, Some(affiche), e);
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

    fn taches_planifiees(&mut self, ctx: &Contexte) {
        let Some(windows) = self.env.systeme.windows.clone() else {
            return;
        };
        let racine = windows.join("System32").join("Tasks");
        let affiche = self.env.chemin_affiche(&racine);
        let mut fichiers = Vec::new();
        let mut illisibles = 0u32;
        match std::fs::read_dir(&racine) {
            Ok(_) => lister_taches(&racine, &racine, 0, &mut fichiers, &mut illisibles),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => {
                self.avertir(
                    codes::DOSSIER_ILLISIBLE,
                    Some(affiche),
                    e.kind().to_string(),
                );
                return;
            }
        }
        fichiers.sort();
        let mut conteneur = self.emplacement(&["taches"], affiche.clone(), "taches", None);
        let parent = conteneur.cle.clone();
        let mut elements = Vec::new();
        let mut exclues = 0i64;
        for (relatif, fichier) in fichiers {
            if ctx.annulation.est_annulee() {
                break;
            }
            let octets = match lire_borne(&fichier) {
                Ok(o) => o,
                Err(_) => {
                    illisibles += 1;
                    continue;
                }
            };
            let tache = match taches::lire(&octets) {
                Ok(t) => t,
                Err(e) => {
                    self.avertir(
                        codes::FORMAT_INATTENDU,
                        Some(self.env.chemin_affiche(&fichier)),
                        e.to_string(),
                    );
                    continue;
                }
            };
            match self.element_tache(&relatif, &tache, &parent) {
                Some(e) => elements.push(e),
                None => exclues += 1,
            }
        }
        if illisibles > 0 {
            self.avertir(
                avertissements::TACHES_ILLISIBLES,
                Some(affiche),
                format!("{illisibles} fichier(s) de tâche illisible(s) sans droits administrateur"),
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
                && r.info
                    .signataire
                    .as_deref()
                    .is_some_and(|s| s.to_lowercase().contains("microsoft"))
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

/// Liste les fichiers de tâches sous `dossier` (chemin relatif en segments).
/// Un sous-dossier illisible compte comme une tâche illisible.
fn lister_taches(
    racine: &Path,
    dossier: &Path,
    profondeur: usize,
    fichiers: &mut Vec<(Vec<String>, PathBuf)>,
    illisibles: &mut u32,
) {
    if profondeur > PROFONDEUR_TACHES {
        return;
    }
    let Ok(lecture) = std::fs::read_dir(dossier) else {
        *illisibles += 1;
        return;
    };
    for entree in lecture.filter_map(Result::ok) {
        let p = entree.path();
        let Ok(type_) = entree.file_type() else {
            continue;
        };
        if type_.is_dir() {
            lister_taches(racine, &p, profondeur + 1, fichiers, illisibles);
        } else if type_.is_file() {
            let relatif: Vec<String> = p
                .strip_prefix(racine)
                .map(|r| {
                    r.components()
                        .map(|c| c.as_os_str().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            if !relatif.is_empty() {
                fichiers.push((relatif, p));
            }
        }
    }
}

/// Lit au plus [`TAILLE_MAX`] octets (un fichier plus gros n'est pas une
/// tâche ni un raccourci plausibles).
fn lire_borne(chemin: &Path) -> Result<Vec<u8>, String> {
    let f = std::fs::File::open(chemin).map_err(|e| e.kind().to_string())?;
    let mut octets = Vec::new();
    f.take(TAILLE_MAX + 1)
        .read_to_end(&mut octets)
        .map_err(|e| e.kind().to_string())?;
    if octets.len() as u64 > TAILLE_MAX {
        return Err("fichier trop volumineux".into());
    }
    Ok(octets)
}
