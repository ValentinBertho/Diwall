//! Tests de bout en bout du module Extensions sur le faux poste
//! `tests/fixtures/poste` (voir son README). Aucun vrai profil n'est lu.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use extensions::ModuleExtensions;
use noyau::{
    Annulation, Contexte, Element, Environnement, Genre, Module, RegistreMemoire, Ruche,
    SortieModule, Statut, Valeur,
};
use sha2::{Digest, Sha256};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccc";
const D: &str = "dddddddddddddddddddddddddddddddd";
const E: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const F: &str = "ffffffffffffffffffffffffffffffff";
const G: &str = "gggggggggggggggggggggggggggggggg";
const I: &str = "iiiiiiiiiiiiiiiiiiiiiiiiiiiiiiii";
const J: &str = "jjjjjjjjjjjjjjjjjjjjjjjjjjjjjjjj";
const K: &str = "kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
const L: &str = "llllllllllllllllllllllllllllllll";
const N: &str = "nnnnnnnnnnnnnnnnnnnnnnnnnnnnnnnn";

fn source_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/poste")
}

/// Copie récursive en remplaçant `{{RACINE}}` par le chemin de la copie
/// (échappé pour JSON, brut pour profiles.ini).
fn copier(src: &Path, dst: &Path, racine: &Path) {
    std::fs::create_dir_all(dst).unwrap_or_else(|e| panic!("création {dst:?} : {e}"));
    let entrees = std::fs::read_dir(src).unwrap_or_else(|e| panic!("lecture {src:?} : {e}"));
    for entree in entrees.flatten() {
        let (s, d) = (entree.path(), dst.join(entree.file_name()));
        if s.is_dir() {
            copier(&s, &d, racine);
            continue;
        }
        let octets = std::fs::read(&s).unwrap_or_default();
        let octets = match String::from_utf8(octets.clone()) {
            Ok(texte) if texte.contains("{{RACINE}}") => {
                let brut = racine.to_string_lossy().into_owned();
                let remplacement = if s.file_name().is_some_and(|n| n == "profiles.ini") {
                    brut
                } else {
                    let json = serde_json::to_string(&brut).unwrap_or_default();
                    json[1..json.len() - 1].to_owned()
                };
                texte.replace("{{RACINE}}", &remplacement).into_bytes()
            }
            _ => octets,
        };
        std::fs::write(&d, octets).unwrap_or_else(|e| panic!("écriture {d:?} : {e}"));
    }
}

fn registre() -> RegistreMemoire {
    let app_paths = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths";
    RegistreMemoire::new()
        .avec_valeur(
            Ruche::Machine,
            &format!(r"{app_paths}\chrome.exe"),
            "",
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        )
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths\msedge.exe",
            "",
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        )
        .avec_valeur(
            Ruche::Machine,
            r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallForcelist",
            "1",
            &format!("{D};https://clients2.google.com/service/update2/crx"),
        )
}

struct Poste {
    _temp: tempfile::TempDir,
    racine: PathBuf,
}

impl Poste {
    fn nouveau() -> Self {
        let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir : {e}"));
        let racine = temp.path().join("poste");
        copier(&source_fixtures(), &racine, &racine);
        Self {
            _temp: temp,
            racine,
        }
    }

    fn env(&self, registre: RegistreMemoire) -> Environnement {
        Environnement::sous_racine(&self.racine, Arc::new(registre))
    }
}

fn analyser(env: Environnement, annulation: Annulation) -> SortieModule {
    let ctx = Contexte { env, annulation };
    ModuleExtensions
        .analyser(&ctx)
        .unwrap_or_else(|e| panic!("le module ne doit pas échouer : {e}"))
}

struct Resultat {
    sortie: SortieModule,
    par_cle: BTreeMap<String, Element>,
}

impl Resultat {
    fn sur_le_poste() -> (Poste, Self) {
        let poste = Poste::nouveau();
        let sortie = analyser(poste.env(registre()), Annulation::new());
        (poste, Self::depuis(sortie))
    }

    fn depuis(sortie: SortieModule) -> Self {
        let par_cle = sortie
            .elements
            .iter()
            .map(|e| (e.cle.as_str().to_owned(), e.clone()))
            .collect();
        Self { sortie, par_cle }
    }

    fn el(&self, cle: &str) -> &Element {
        self.par_cle.get(cle).unwrap_or_else(|| {
            panic!(
                "élément absent : {cle}\nprésents : {:?}",
                self.par_cle.keys()
            )
        })
    }

    fn ext(&self, nav: &str, profil: &str, id: &str) -> &Element {
        self.el(&format!("ext.chromium:{nav}/{profil}/{id}"))
    }

    fn cles(&self, genre: Genre) -> BTreeSet<String> {
        self.sortie
            .elements
            .iter()
            .filter(|e| e.genre == genre)
            .map(|e| e.cle.as_str().to_owned())
            .collect()
    }

    fn avertissements(&self, code: &str) -> Vec<&noyau::Avertissement> {
        self.sortie
            .avertissements
            .iter()
            .filter(|a| a.code == code)
            .collect()
    }
}

fn ens(v: &[&str]) -> Valeur {
    Valeur::Ensemble(v.iter().map(|s| (*s).to_owned()).collect())
}

fn txt(v: &str) -> Valeur {
    Valeur::Texte(v.to_owned())
}

// ---------------------------------------------------------------- VIG-10 --

#[test]
fn vig10_navigateurs_detectes_et_brave_absent_ignore() {
    let (_p, r) = Resultat::sur_le_poste();
    assert_eq!(
        r.cles(Genre::Navigateur),
        ["navigateur:chrome", "navigateur:edge", "navigateur:firefox"]
            .map(String::from)
            .into()
    );
    assert_eq!(r.el("navigateur:chrome").libelle, "Google Chrome");
    assert_eq!(
        r.el("navigateur:chrome").valeur("installe"),
        Some(&Valeur::Booleen(true))
    );
    // Edge : App Paths dans la vue 32 bits.
    assert_eq!(
        r.el("navigateur:edge").valeur("installe"),
        Some(&Valeur::Booleen(true))
    );
    // Firefox : données présentes, pas d'App Paths.
    assert_eq!(
        r.el("navigateur:firefox").valeur("installe"),
        Some(&Valeur::Booleen(false))
    );
    assert_eq!(
        r.el("navigateur:firefox").valeur("famille"),
        Some(&txt("firefox"))
    );
}

#[test]
fn vig10_tous_les_profils_chromium_avec_nom_affiche() {
    let (_p, r) = Resultat::sur_le_poste();
    let chrome: BTreeMap<_, _> = r
        .sortie
        .elements
        .iter()
        .filter(|e| {
            e.genre == Genre::ProfilNavigateur
                && e.parent
                    .as_ref()
                    .is_some_and(|p| p.as_str() == "navigateur:chrome")
        })
        .map(|e| (e.cle.as_str().to_owned(), e.libelle.clone()))
        .collect();
    assert_eq!(
        chrome,
        [
            ("profil:chrome/Default", "Personne 1"),
            ("profil:chrome/Profile 1", "Travail"),
            ("profil:chrome/Profile 2", "Préférences cassées"),
            // Absent de Local State : nom technique.
            ("profil:chrome/Profile 9", "Profile 9"),
        ]
        .map(|(a, b)| (a.to_owned(), b.to_owned()))
        .into()
    );
    assert_eq!(
        r.el("navigateur:chrome").valeur("nombreProfils"),
        Some(&Valeur::Entier(4))
    );
}

#[test]
fn vig10_local_state_corrompu_repli_sur_les_dossiers() {
    let (_p, r) = Resultat::sur_le_poste();
    assert_eq!(r.el("profil:edge/Default").libelle, "Default");
    assert!(r.avertissements("formatInattendu").iter().any(
        |a| a.chemin.as_deref() == Some(r"%LOCALAPPDATA%\Microsoft\Edge\User Data\Local State")
    ));
}

#[test]
fn vig10_profils_firefox() {
    let (_p, r) = Resultat::sur_le_poste();
    assert_eq!(
        r.el("profil:firefox/abcd1234.default-release").libelle,
        "default-release"
    );
    let travail = r.el("profil:firefox/firefox-travail");
    assert_eq!(travail.libelle, "Travail");
    // Profil hors du dossier standard : chemin affiché sans nom de session.
    assert_eq!(
        travail.valeur("dossier"),
        Some(&txt(r"%USERPROFILE%\AutreDisque\firefox-travail"))
    );
    assert_eq!(
        travail.valeur("extensionsAnalysees"),
        Some(&Valeur::Booleen(false))
    );
    assert_eq!(r.avertissements("profilIntrouvable").len(), 1);
    assert_eq!(
        r.el("navigateur:firefox").valeur("nombreProfils"),
        Some(&Valeur::Entier(2))
    );
}

#[test]
fn vig10_poste_sans_navigateur_ni_erreur() {
    let temp = tempfile::tempdir().unwrap_or_else(|e| panic!("{e}"));
    let env = Environnement::sous_racine(temp.path(), Arc::new(RegistreMemoire::new()));
    let s = analyser(env, Annulation::new());
    assert!(s.elements.is_empty());
    assert!(s.avertissements.is_empty());

    // Variables d'environnement absentes.
    let env = Environnement {
        local_app_data: None,
        app_data: None,
        profil_utilisateur: None,
        systeme: Default::default(),
        registre: Arc::new(RegistreMemoire::new()),
    };
    let s = analyser(env, Annulation::new());
    assert!(s.elements.is_empty() && s.avertissements.is_empty());
}

// ---------------------------------------------------------------- VIG-11 --

#[test]
fn vig11_extensions_listees_composants_et_residus_exclus() {
    let (_p, r) = Resultat::sur_le_poste();
    let ids: BTreeSet<String> = r
        .cles(Genre::ExtensionChromium)
        .into_iter()
        .filter_map(|c| {
            c.strip_prefix("ext.chromium:chrome/Default/")
                .map(str::to_owned)
        })
        .collect();
    assert_eq!(
        ids,
        [A, B, C, D, E, F, G, I, J, K, L].map(String::from).into()
    );
}

#[test]
fn vig11_attributs_lus_depuis_le_manifest() {
    let (_p, r) = Resultat::sur_le_poste();
    let a = r.ext("chrome", "Default", A);
    assert_eq!(a.valeur("id"), Some(&txt(A)));
    assert_eq!(a.valeur("version"), Some(&txt("2.0.0")));
    assert_eq!(a.valeur("versionManifest"), Some(&Valeur::Entier(3)));
    assert_eq!(a.valeur("permissions"), Some(&ens(&["storage", "tabs"])));
    assert_eq!(a.valeur("hotesDeclares"), Some(&ens(&["<all_urls>"])));
    assert_eq!(a.valeur("hotesAccordes"), Some(&ens(&["<all_urls>"])));
    assert_eq!(
        a.valeur("permissionsOptionnelles"),
        Some(&ens(&["downloads"]))
    );
    assert_eq!(
        a.valeur("chemin"),
        Some(&txt(&format!(
            r"%LOCALAPPDATA%\Google\Chrome\User Data\Default\Extensions\{A}\2.0.0_0"
        )))
    );
    assert_eq!(
        a.parent.as_ref().map(|p| p.as_str()),
        Some("profil:chrome/Default")
    );
    for suivi in [
        "version",
        "permissions",
        "hotesDeclares",
        "hotesAccordes",
        "etat",
        "source",
    ] {
        assert!(
            a.attributs_suivis.contains(suivi),
            "{suivi} doit être suivi"
        );
    }

    // MV2 : hôtes dans `permissions` et `content_scripts`.
    let i = r.ext("chrome", "Default", I);
    assert_eq!(i.valeur("permissions"), Some(&ens(&["cookies"])));
    assert_eq!(
        i.valeur("hotesDeclares"),
        Some(&ens(&["*://*.banque.fr/*", "<all_urls>"]))
    );
    assert_eq!(
        i.valeur("hotesAccordes"),
        Some(&ens(&["*://*.banque.fr/*"]))
    );
    assert_eq!(
        i.valeur("accesSitesRestreint"),
        Some(&Valeur::Booleen(true))
    );
}

#[test]
fn vig11_etat_active_ou_desactive() {
    let (_p, r) = Resultat::sur_le_poste();
    assert_eq!(
        r.ext("chrome", "Default", A).valeur("etat"),
        Some(&txt("activee"))
    );
    let b = r.ext("chrome", "Default", B);
    assert_eq!(b.valeur("etat"), Some(&txt("desactivee")));
    assert_eq!(b.valeur("raisonsDesactivation"), Some(&ens(&["1"])));
    // Présente sur disque mais absente des préférences.
    assert_eq!(
        r.ext("chrome", "Default", J).valeur("etat"),
        Some(&txt("inconnu"))
    );
}

#[test]
fn vig11_source_store_developpeur_strategie_externe() {
    let (_p, r) = Resultat::sur_le_poste();
    let source = |id: &str| r.ext("chrome", "Default", id).valeur("source").cloned();
    assert_eq!(source(A), Some(txt("store")));
    assert_eq!(source(C), Some(txt("modeDeveloppeur")));
    assert_eq!(source(D), Some(txt("strategie"))); // registre
    assert_eq!(source(E), Some(txt("strategie"))); // location 7
    assert_eq!(source(I), Some(txt("externe")));
    assert_eq!(source(J), Some(txt("inconnue")));
    // Store Edge reconnu par son URL de mise à jour.
    assert_eq!(
        r.ext("edge", "Default", N).valeur("source"),
        Some(&txt("store"))
    );
    // Extension en développement : chemin absolu hors du profil.
    assert_eq!(
        r.ext("chrome", "Default", C).valeur("chemin"),
        Some(&txt(r"%USERPROFILE%\Dev\mon-extension"))
    );
    assert_eq!(
        r.ext("chrome", "Default", C).libelle,
        "Mon extension en développement"
    );
}

#[test]
fn vig11_noms_localises_resolus() {
    let (_p, r) = Resultat::sur_le_poste();
    // fr prioritaire sur default_locale (en).
    assert_eq!(r.ext("chrome", "Default", A).libelle, "Bloqueur de pubs");
    // Pas de fr : default_locale de, clé en majuscules, BOM.
    assert_eq!(r.ext("chrome", "Default", K).libelle, "Wetter");
    // Introuvable : l'ID sert de libellé.
    assert_eq!(r.ext("chrome", "Default", L).libelle, L);
}

#[test]
fn vig11_plusieurs_versions_sur_disque() {
    let (_p, r) = Resultat::sur_le_poste();
    // Sans préférences : la plus récente (1.10.0 > 1.9.0).
    assert_eq!(
        r.ext("chrome", "Default", J).valeur("version"),
        Some(&txt("1.10.0"))
    );
    // Avec préférences : la version désignée, pas l'ancienne restée sur disque.
    assert_eq!(
        r.ext("chrome", "Default", A).valeur("version"),
        Some(&txt("2.0.0"))
    );
    // Même extension dans un autre profil : élément distinct.
    let travail = r.ext("chrome", "Profile 1", A);
    assert_eq!(travail.valeur("version"), Some(&txt("1.0.0")));
    assert_ne!(travail.cle, r.ext("chrome", "Default", A).cle);
}

#[test]
fn vig11_extension_corrompue_ou_absente_avertit_sans_bloquer() {
    let (_p, r) = Resultat::sur_le_poste();
    let f = r.ext("chrome", "Default", F);
    assert_eq!(f.libelle, F);
    assert_eq!(f.valeur("permissions"), Some(&Valeur::Inconnu));
    assert!(r.avertissements("formatInattendu").iter().any(|a| {
        a.chemin
            .as_deref()
            .is_some_and(|c| c.contains(F) && c.ends_with("manifest.json"))
    }));

    // Un seul avertissement pour le manifest corrompu.
    assert!(
        !r.avertissements("manifestIntrouvable")
            .iter()
            .any(|a| a.detail.contains(F))
    );

    let g = r.ext("chrome", "Default", G);
    assert_eq!(g.valeur("version"), Some(&Valeur::Inconnu));
    assert!(
        r.avertissements("manifestIntrouvable")
            .iter()
            .any(|a| a.detail.contains(G))
    );
}

#[test]
fn vig11_preferences_illisibles_avertissent() {
    let (_p, r) = Resultat::sur_le_poste();
    assert!(
        r.avertissements("fichierIllisible")
            .iter()
            .any(|a| a.chemin.as_deref()
                == Some(r"%LOCALAPPDATA%\Google\Chrome\User Data\Profile 2\Preferences"))
    );
    // Le profil reste listé.
    r.el("profil:chrome/Profile 2");
}

// ------------------------------------------------- Robustesse et sécurité --

#[test]
fn aucun_chemin_personnel_dans_les_avertissements() {
    let (poste, r) = Resultat::sur_le_poste();
    let racine = poste.racine.to_string_lossy().into_owned();
    for a in &r.sortie.avertissements {
        assert!(!a.detail.contains(&racine), "détail : {}", a.detail);
        if let Some(c) = &a.chemin {
            assert!(c.starts_with('%'), "chemin non masqué : {c}");
        }
    }
    for e in &r.sortie.elements {
        for v in e.attributs.values() {
            if let Valeur::Texte(t) = v {
                assert!(!t.contains(&racine), "attribut non masqué : {t}");
            }
        }
    }
}

#[test]
fn registre_illisible_avertit_sans_bloquer() {
    let poste = Poste::nouveau();
    let reg = registre().avec_cle_illisible(
        Ruche::Utilisateur,
        r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallForcelist",
    );
    let r = Resultat::depuis(analyser(poste.env(reg), Annulation::new()));
    assert!(!r.avertissements("registreIllisible").is_empty());
    // La stratégie HKLM reste lue.
    assert_eq!(
        r.ext("chrome", "Default", D).valeur("source"),
        Some(&txt("strategie"))
    );
}

/// Empreinte de l'arborescence : contenu et date de chaque fichier, liste
/// des entrées de chaque dossier (créations et suppressions).
///
/// La date d'un dossier n'est pas comparée : sous NTFS, celle que renvoie le
/// parcours du dossier parent est mise à jour en différé, ce qui donnerait
/// de faux écarts sans rapport avec le scan.
fn empreinte(dossier: &Path) -> BTreeMap<PathBuf, (Vec<u8>, Option<std::time::SystemTime>)> {
    let mut res = BTreeMap::new();
    let mut pile = vec![dossier.to_path_buf()];
    while let Some(d) = pile.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                pile.push(p.clone());
                res.insert(p, (Vec::new(), None));
            } else {
                // Métadonnées lues sur le fichier lui-même, pas dans l'entrée
                // de dossier (copie potentiellement en retard sous Windows).
                let date = std::fs::metadata(&p).and_then(|m| m.modified()).ok();
                let h = Sha256::digest(std::fs::read(&p).unwrap_or_default()).to_vec();
                res.insert(p, (h, date));
            }
        }
    }
    res
}

#[test]
fn lecture_seule_aucun_fichier_modifie_ni_cree() {
    let poste = Poste::nouveau();
    let avant = empreinte(&poste.racine);
    let _ = analyser(poste.env(registre()), Annulation::new());
    let apres = empreinte(&poste.racine);
    assert_eq!(avant.len(), apres.len(), "fichier créé ou supprimé");
    assert_eq!(avant, apres, "fichier modifié");
}

#[test]
fn annulation_avant_les_profils() {
    let poste = Poste::nouveau();
    let annulation = Annulation::new();
    annulation.annuler();
    let r = Resultat::depuis(analyser(poste.env(registre()), annulation));
    assert!(r.cles(Genre::ExtensionChromium).is_empty());
    assert!(r.cles(Genre::ProfilNavigateur).is_empty());
}

#[test]
fn via_l_orchestrateur_statut_partiel_et_resultat_deterministe() {
    let poste = Poste::nouveau();
    let modules: Vec<Box<dyn Module>> = vec![Box::new(ModuleExtensions)];
    let ctx = Contexte {
        env: poste.env(registre()),
        annulation: Annulation::new(),
    };
    let r1 = noyau::analyser(&modules, &ctx, &|_| {});
    let r2 = noyau::analyser(&modules, &ctx, &|_| {});
    assert_eq!(r1.modules[0].module, "extensions");
    assert_eq!(r1.modules[0].statut, Statut::Partiel);
    assert_eq!(r1.modules[0].elements, r2.modules[0].elements);
    assert_eq!(r1.modules[0].avertissements, r2.modules[0].avertissements);
}
