//! Module « Version de Windows » : un seul élément décrivant le système.

use noyau::{
    Avertissement, CleElement, Contexte, Element, ErreurModule, Genre, Module, Motif, Registre,
    Ruche, SortieModule, Valeur, Verdict, codes,
};

use crate::cycle_de_vie::{Famille, Produit, Table};
use crate::date::Jour;
use crate::support::{EtatSupport, etat_support};

pub const ID_MODULE: &str = "versionWindows";

/// Clé lue (HKLM, lecture seule).
pub const CLE_VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

/// Codes propres à ce module.
pub mod code {
    /// Clé `CurrentVersion` absente : pas un Windows (ou registre vide).
    pub const VERSION_INTROUVABLE: &str = "versionIntrouvable";
    /// Windows Server : hors du périmètre de Diwall.
    pub const SYSTEME_HORS_PERIMETRE: &str = "systemeHorsPerimetre";
    /// Build absent de la table de cycle de vie (souvent : plus récent).
    pub const VERSION_HORS_TABLE: &str = "versionHorsTable";
    /// Table embarquée illisible (ne doit jamais arriver : testée).
    pub const TABLE_ILLISIBLE: &str = "tableCycleDeVieIllisible";
    /// Table fournie par la base de réputation refusée : la table embarquée
    /// est utilisée à la place.
    pub const TABLE_BASE_REFUSEE: &str = "tableCycleDeVieBaseRefusee";

    // Motifs de verdict.
    pub const FIN_SUPPORT_J90: &str = "finSupportJ90";
    pub const FIN_SUPPORT_J30: &str = "finSupportJ30";
    pub const SUPPORT_EXPIRE: &str = "supportExpire";
    /// Windows 10 22H2 après sa fin de support, pendant la période où des
    /// mises à jour étendues (ESU) peuvent encore le couvrir : Diwall ne sait
    /// pas le vérifier (VIG-41), l'utilisateur est guidé.
    pub const ESU_A_VERIFIER: &str = "esuAVerifier";
}

/// Noms des attributs.
pub mod attr {
    // Suivis : un changement compte entre deux scans.
    pub const EDITION: &str = "edition";
    pub const VERSION: &str = "version";
    pub const ETAT_SUPPORT: &str = "etatSupport";
    // Informatifs.
    pub const PRODUIT: &str = "produit";
    pub const FAMILLE_EDITIONS: &str = "familleEditions";
    pub const BUILD: &str = "build";
    pub const TYPE_INSTALLATION: &str = "typeInstallation";
    pub const FIN_SUPPORT: &str = "finSupport";
    pub const FIN_SUPPORT_APPROXIMATIVE: &str = "finSupportApproximative";
    pub const JOURS_AVANT_FIN: &str = "joursAvantFin";
    pub const FIN_ESU: &str = "finEsu";
    pub const REVISION_TABLE: &str = "revisionTable";
}

/// États de support hors calcul de date.
const ETAT_INCONNU: &str = "inconnu";
const ETAT_HORS_PERIMETRE: &str = "horsPerimetre";

/// Source de la date du jour, injectée pour les tests.
#[derive(Debug, Clone, Copy, Default)]
pub enum Horloge {
    #[default]
    Systeme,
    Fixe(Jour),
}

impl Horloge {
    fn aujourdhui(self) -> Jour {
        match self {
            Horloge::Systeme => Jour::aujourdhui_utc(),
            Horloge::Fixe(j) => j,
        }
    }
}

#[derive(Debug, Default, Clone)]
pub struct ModuleVersionWindows {
    pub horloge: Horloge,
    /// Table de cycle de vie fournie par la base de réputation (VIG-60), au
    /// format de `cycle-de-vie.json`. `None` : table embarquée seule. Une
    /// table refusée produit un avertissement et laisse place à la table
    /// embarquée.
    pub table_base: Option<String>,
}

impl ModuleVersionWindows {
    pub fn avec_date(jour: Jour) -> Self {
        Self {
            horloge: Horloge::Fixe(jour),
            table_base: None,
        }
    }

    /// Ajoute la table de la base de réputation.
    pub fn avec_table(mut self, json: String) -> Self {
        self.table_base = Some(json);
        self
    }

    /// La plus récente des deux tables : une base ancienne ne doit pas
    /// annuler une correction livrée avec l'exe.
    fn table(&self, avert: &mut Vec<Avertissement>) -> Result<Table, ErreurModule> {
        let embarquee = Table::embarquee().map_err(|detail| ErreurModule {
            code: code::TABLE_ILLISIBLE.to_owned(),
            detail,
        });
        if let Some(json) = &self.table_base {
            match Table::depuis_json(json) {
                // Révisions au format AAAA-MM-JJ : l'ordre du texte suffit.
                Ok(t) => {
                    return Ok(match embarquee {
                        Ok(e) if e.revision > t.revision => e,
                        _ => t,
                    });
                }
                Err(detail) => {
                    tracing::warn!(%detail, "table de cycle de vie de la base refusée");
                    avert.push(Avertissement::new(code::TABLE_BASE_REFUSEE, None, detail));
                }
            }
        }
        embarquee
    }
}

/// Valeurs brutes lues dans le registre.
#[derive(Debug, Default)]
struct Brut {
    nom_produit: Option<String>,
    edition: Option<String>,
    version_affichee: Option<String>,
    build: Option<String>,
    ubr: Option<u64>,
    type_installation: Option<String>,
}

fn non_vide(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn lire(registre: &dyn Registre, avert: &mut Vec<Avertissement>) -> Option<Brut> {
    let chemin = format!(r"HKLM\{CLE_VERSION}");
    let valeurs = match registre.valeurs_texte(Ruche::Machine, CLE_VERSION) {
        Ok(Some(v)) => v,
        Ok(None) => {
            avert.push(Avertissement::new(
                code::VERSION_INTROUVABLE,
                Some(chemin),
                "clé absente",
            ));
            return None;
        }
        Err(e) => {
            avert.push(Avertissement::new(
                codes::REGISTRE_ILLISIBLE,
                Some(chemin),
                e.to_string(),
            ));
            return None;
        }
    };
    let texte = |nom: &str| {
        non_vide(
            valeurs
                .iter()
                .find(|(n, _)| n.eq_ignore_ascii_case(nom))
                .map(|(_, v)| v.clone()),
        )
    };
    let ubr = match registre.valeur_entier(Ruche::Machine, CLE_VERSION, "UBR") {
        Ok(v) => v,
        Err(e) => {
            avert.push(Avertissement::new(
                codes::REGISTRE_ILLISIBLE,
                Some(chemin),
                e.to_string(),
            ));
            None
        }
    };
    Some(Brut {
        nom_produit: texte("ProductName"),
        edition: texte("EditionID"),
        version_affichee: texte("DisplayVersion").or_else(|| texte("ReleaseId")),
        build: texte("CurrentBuild").or_else(|| texte("CurrentBuildNumber")),
        ubr,
        type_installation: texte("InstallationType"),
    })
}

fn texte_ou_inconnu(v: &Option<String>) -> Valeur {
    v.as_deref().map_or(Valeur::Inconnu, Valeur::from)
}

fn motif(code: &str, table: &Table) -> Motif {
    Motif {
        code: code.to_owned(),
        source: Some(format!("cycleDeVie:{}", table.revision)),
    }
}

/// Construit l'élément à partir des valeurs brutes. Pure : testable sans
/// registre.
fn evaluer(
    brut: &Brut,
    table: &Table,
    aujourdhui: Jour,
    avert: &mut Vec<Avertissement>,
) -> Element {
    let chemin = Some(format!(r"HKLM\{CLE_VERSION}"));
    let build: Option<u32> = match &brut.build {
        Some(b) => match b.parse() {
            Ok(n) => Some(n),
            Err(_) => {
                avert.push(Avertissement::new(
                    codes::FORMAT_INATTENDU,
                    chemin.clone(),
                    "CurrentBuild n'est pas un nombre",
                ));
                None
            }
        },
        None => {
            avert.push(Avertissement::new(
                codes::FORMAT_INATTENDU,
                chemin.clone(),
                "CurrentBuild absent",
            ));
            None
        }
    };
    let famille = Famille::depuis(brut.edition.as_deref(), brut.type_installation.as_deref());
    let produit = build.map(Produit::depuis_build);
    let fin = build.and_then(|b| table.fin_support(b, famille));
    let version = brut
        .version_affichee
        .clone()
        .or_else(|| build.and_then(|b| table.nom_version(b)).map(str::to_owned));

    // Libellé technique, sans traduction ni donnée personnelle.
    let libelle = match (produit, famille) {
        (_, Famille::Serveur) | (Some(Produit::Ancien), _) | (None, _) => brut
            .nom_produit
            .clone()
            .unwrap_or_else(|| "Windows".to_owned()),
        (Some(p), _) => {
            let base = if p == Produit::Windows11 {
                "Windows 11"
            } else {
                "Windows 10"
            };
            match (fin.as_ref().and_then(|f| f.nom_ltsc.as_deref()), &version) {
                (Some(ltsc), _) => format!("{base} {ltsc}"),
                (None, Some(v)) => format!("{base} {v}"),
                (None, None) => base.to_owned(),
            }
        }
    };

    let build_complet = match (build, brut.ubr) {
        (Some(b), Some(u)) => Valeur::from(format!("{b}.{u}")),
        (Some(b), None) => Valeur::from(b.to_string()),
        (None, _) => Valeur::Inconnu,
    };

    let mut e = Element::nouveau(
        CleElement::nouvelle(Genre::VersionWindows, &["systeme"]),
        Genre::VersionWindows,
        libelle,
    )
    .attribut_suivi(attr::EDITION, texte_ou_inconnu(&brut.edition))
    .attribut_suivi(attr::VERSION, texte_ou_inconnu(&version))
    .attribut(
        attr::PRODUIT,
        produit.map_or(Valeur::Inconnu, |p| p.code().into()),
    )
    .attribut(attr::FAMILLE_EDITIONS, famille.code())
    .attribut(attr::BUILD, build_complet)
    .attribut(
        attr::TYPE_INSTALLATION,
        texte_ou_inconnu(&brut.type_installation),
    )
    .attribut(attr::REVISION_TABLE, table.revision.as_str());

    if famille == Famille::Serveur {
        avert.push(Avertissement::new(
            code::SYSTEME_HORS_PERIMETRE,
            chemin,
            "Windows Server",
        ));
        return e.attribut_suivi(attr::ETAT_SUPPORT, ETAT_HORS_PERIMETRE);
    }

    if produit == Some(Produit::Ancien) {
        // Windows 8.1 et antérieurs : support terminé (au plus tard le
        // 10 janvier 2023), date exacte non tenue dans la table.
        e = e
            .attribut_suivi(attr::ETAT_SUPPORT, EtatSupport::Expire.code())
            .attribut(attr::FIN_SUPPORT, Valeur::Inconnu);
        e.verdict = Verdict::AVerifier;
        e.motifs.push(motif(code::SUPPORT_EXPIRE, table));
        return e;
    }

    let Some(fin) = fin else {
        if let Some(b) = build {
            avert.push(Avertissement::new(
                code::VERSION_HORS_TABLE,
                chemin,
                format!("build {b} absent de la table {}", table.revision),
            ));
        }
        return e
            .attribut_suivi(attr::ETAT_SUPPORT, ETAT_INCONNU)
            .attribut(attr::FIN_SUPPORT, Valeur::Inconnu);
    };

    let (restants, etat) = etat_support(fin.fin, aujourdhui);
    e = e
        .attribut_suivi(attr::ETAT_SUPPORT, etat.code())
        .attribut(attr::FIN_SUPPORT, fin.fin.to_string())
        .attribut(attr::JOURS_AVANT_FIN, Valeur::Entier(restants));
    if fin.borne {
        e = e.attribut(attr::FIN_SUPPORT_APPROXIMATIVE, true);
    }

    // Verdict : « À retirer » n'a pas de sens pour le système lui-même. Une
    // fin proche ou dépassée donne « À vérifier » avec un motif explicite.
    let motif_etat = match etat {
        EtatSupport::Supporte => None,
        EtatSupport::FinProche90 => Some(code::FIN_SUPPORT_J90),
        EtatSupport::FinProche30 => Some(code::FIN_SUPPORT_J30),
        EtatSupport::Expire => Some(code::SUPPORT_EXPIRE),
    };
    e.verdict = if motif_etat.is_some() {
        Verdict::AVerifier
    } else {
        Verdict::Ok
    };
    if let Some(m) = motif_etat {
        e.motifs.push(motif(m, table));
    }

    // Windows 10 22H2 hors support : des mises à jour étendues (ESU) peuvent
    // encore le couvrir. Détection non fiable (VIG-41) → guide.
    let esu = table.esu_windows10;
    if etat == EtatSupport::Expire
        && build == Some(esu.build)
        && !fin.borne
        && matches!(
            famille,
            Famille::GrandPublic | Famille::Entreprise | Famille::Inconnue
        )
    {
        let fin_esu = if famille == Famille::Entreprise {
            esu.fin_entreprise
        } else {
            esu.fin_grand_public
        };
        e = e.attribut(attr::FIN_ESU, fin_esu.to_string());
        if aujourdhui <= fin_esu {
            // Le PC est peut-être encore protégé : dire « ne reçoit plus de
            // mises à jour » en même temps serait contradictoire.
            e.motifs = vec![motif(code::ESU_A_VERIFIER, table)];
        }
    }
    e
}

impl Module for ModuleVersionWindows {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let mut sortie = SortieModule::default();
        let table = self.table(&mut sortie.avertissements)?;
        if let Some(brut) = lire(ctx.env.registre.as_ref(), &mut sortie.avertissements) {
            let e = evaluer(
                &brut,
                &table,
                self.horloge.aujourdhui(),
                &mut sortie.avertissements,
            );
            tracing::info!(
                etat = e.texte(attr::ETAT_SUPPORT).unwrap_or("?"),
                "version de Windows analysée"
            );
            sortie.elements.push(e);
        }
        Ok(sortie)
    }
}
