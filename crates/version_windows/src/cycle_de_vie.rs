//! Table de cycle de vie embarquée (WIN-02).
//!
//! Fichier JSON versionné (`cycle-de-vie.json`), inclus dans l'exe : aucun
//! appel réseau. Son format est pensé pour être livré plus tard avec la base
//! de réputation signée (VIG-60) : [`Table::depuis_json`] prendra alors la
//! copie à jour, et la copie embarquée restera le repli.
//!
//! Clé de recherche : le **numéro de build**, plus fiable que `DisplayVersion`
//! (absent des anciennes versions) et que `ProductName` (qui affiche
//! « Windows 10 » sur Windows 11).

use serde::Deserialize;

use crate::date::Jour;

/// Version du format du fichier comprise par ce code.
pub const FORMAT: u32 = 1;

const EMBARQUEE: &str = include_str!("cycle-de-vie.json");

/// Dernier build de Windows 10 (22H2) : toute version de Windows 10 hors
/// LTSC a fini son support au plus tard à la date de celle-ci.
pub const BUILD_WINDOWS10_22H2: u32 = 19045;

/// Premier build de Windows 11.
pub const BUILD_WINDOWS11: u32 = 22000;

/// Premier build de Windows 10.
pub const BUILD_WINDOWS10: u32 = 10240;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Produit {
    /// Windows 8.1 ou plus ancien : plus aucun support.
    Ancien,
    Windows10,
    Windows11,
}

impl Produit {
    pub fn depuis_build(build: u32) -> Self {
        if build >= BUILD_WINDOWS11 {
            Produit::Windows11
        } else if build >= BUILD_WINDOWS10 {
            Produit::Windows10
        } else {
            Produit::Ancien
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Produit::Ancien => "ancien",
            Produit::Windows10 => "windows10",
            Produit::Windows11 => "windows11",
        }
    }
}

/// Famille d'éditions : chaque famille a son propre calendrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Famille {
    /// Famille, Professionnel, Pro Éducation, Pro pour stations de travail.
    GrandPublic,
    /// Entreprise, Éducation, IoT Entreprise (hors LTSC).
    Entreprise,
    /// Entreprise LTSC / LTSB.
    Ltsc,
    /// IoT Entreprise LTSC.
    LtscIot,
    /// Windows Server : hors du périmètre de Diwall.
    Serveur,
    /// Édition non reconnue : calendrier grand public, le plus court (prudent).
    Inconnue,
}

impl Famille {
    /// Déduit la famille de `EditionID` et `InstallationType`.
    pub fn depuis(edition: Option<&str>, type_installation: Option<&str>) -> Self {
        if type_installation.is_some_and(|t| t.trim().to_ascii_lowercase().starts_with("server")) {
            return Famille::Serveur;
        }
        let Some(e) = edition.map(|e| e.trim().to_ascii_lowercase()) else {
            return Famille::Inconnue;
        };
        if e.starts_with("iotenterprises") {
            Famille::LtscIot
        } else if e.starts_with("enterprises") {
            Famille::Ltsc
        } else if e.starts_with("core") || e.starts_with("professional") {
            Famille::GrandPublic
        } else if e.starts_with("enterprise")
            || e.starts_with("education")
            || e.starts_with("iotenterprise")
            // Entreprise multisession : même calendrier qu'Entreprise.
            || e == "serverrdsh"
        {
            Famille::Entreprise
        } else if e.starts_with("server") {
            Famille::Serveur
        } else {
            Famille::Inconnue
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Famille::GrandPublic => "grandPublic",
            Famille::Entreprise => "entreprise",
            Famille::Ltsc => "ltsc",
            Famille::LtscIot => "ltscIot",
            Famille::Serveur => "serveur",
            Famille::Inconnue => "inconnue",
        }
    }

    fn est_ltsc(self) -> bool {
        matches!(self, Famille::Ltsc | Famille::LtscIot)
    }
}

/// Fin de support trouvée pour un poste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FinSupport {
    pub fin: Jour,
    /// `true` si la date est une borne (« au plus tard ») et non la date
    /// exacte : version de Windows 10 trop ancienne pour être dans la table.
    pub borne: bool,
    /// Nom commercial de la version LTSC (« LTSC 2021 »), le cas échéant.
    pub nom_ltsc: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fichier {
    format: u32,
    revision: String,
    versions: Vec<VersionBrute>,
    ltsc: Vec<LtscBrute>,
    esu_windows10: EsuBrute,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct VersionBrute {
    produit: String,
    build: u32,
    version: String,
    fin_grand_public: String,
    fin_entreprise: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LtscBrute {
    build: u32,
    nom: String,
    fin: String,
    fin_iot: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EsuBrute {
    build: u32,
    fin_grand_public: String,
    fin_entreprise: String,
}

#[derive(Debug, Clone)]
struct EntreeVersion {
    build: u32,
    version: String,
    fin_grand_public: Jour,
    fin_entreprise: Jour,
}

#[derive(Debug, Clone)]
struct EntreeLtsc {
    build: u32,
    nom: String,
    fin: Jour,
    fin_iot: Jour,
}

/// Mises à jour de sécurité étendues (ESU) de Windows 10 22H2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EsuWindows10 {
    pub build: u32,
    /// Fin du programme ESU grand public (une seule année).
    pub fin_grand_public: Jour,
    /// Fin maximale du programme ESU pour les organisations.
    pub fin_entreprise: Jour,
}

/// Table validée : toutes les dates sont correctes, aucun build en double.
#[derive(Debug, Clone)]
pub struct Table {
    pub revision: String,
    versions: Vec<EntreeVersion>,
    ltsc: Vec<EntreeLtsc>,
    pub esu_windows10: EsuWindows10,
}

impl Table {
    /// Copie embarquée dans l'exe.
    pub fn embarquee() -> Result<Self, String> {
        Self::depuis_json(EMBARQUEE)
    }

    /// Lit et valide une table. Refuse un format plus récent que ce code.
    pub fn depuis_json(texte: &str) -> Result<Self, String> {
        let f: Fichier = serde_json::from_str(texte).map_err(|e| format!("JSON invalide : {e}"))?;
        if f.format != FORMAT {
            return Err(format!("format {} non pris en charge", f.format));
        }
        let date = |t: &str| Jour::depuis_iso(t).ok_or_else(|| format!("date invalide : {t}"));
        let mut versions = Vec::new();
        for v in f.versions {
            let attendu = Produit::depuis_build(v.build).code();
            if v.produit != attendu {
                return Err(format!("build {} déclaré {}", v.build, v.produit));
            }
            if versions.iter().any(|e: &EntreeVersion| e.build == v.build) {
                return Err(format!("build {} en double", v.build));
            }
            versions.push(EntreeVersion {
                build: v.build,
                version: v.version,
                fin_grand_public: date(&v.fin_grand_public)?,
                fin_entreprise: date(&v.fin_entreprise)?,
            });
        }
        let mut ltsc = Vec::new();
        for l in f.ltsc {
            if ltsc.iter().any(|e: &EntreeLtsc| e.build == l.build) {
                return Err(format!("LTSC {} en double", l.build));
            }
            ltsc.push(EntreeLtsc {
                build: l.build,
                nom: l.nom,
                fin: date(&l.fin)?,
                fin_iot: date(&l.fin_iot)?,
            });
        }
        let esu_windows10 = EsuWindows10 {
            build: f.esu_windows10.build,
            fin_grand_public: date(&f.esu_windows10.fin_grand_public)?,
            fin_entreprise: date(&f.esu_windows10.fin_entreprise)?,
        };
        Ok(Self {
            revision: f.revision,
            versions,
            ltsc,
            esu_windows10,
        })
    }

    /// Nom de version (« 23H2 ») connu pour ce build, en repli de
    /// `DisplayVersion`.
    pub fn nom_version(&self, build: u32) -> Option<&str> {
        self.versions
            .iter()
            .find(|v| v.build == build)
            .map(|v| v.version.as_str())
    }

    /// Fin de support d'un poste. `None` si la table ne connaît pas ce cas
    /// (version plus récente que la table, serveur).
    pub fn fin_support(&self, build: u32, famille: Famille) -> Option<FinSupport> {
        if famille == Famille::Serveur {
            return None;
        }
        if famille.est_ltsc() {
            return self
                .ltsc
                .iter()
                .find(|l| l.build == build)
                .map(|l| FinSupport {
                    fin: if famille == Famille::LtscIot {
                        l.fin_iot
                    } else {
                        l.fin
                    },
                    borne: false,
                    nom_ltsc: Some(l.nom.clone()),
                });
        }
        if let Some(v) = self.versions.iter().find(|v| v.build == build) {
            return Some(FinSupport {
                fin: if famille == Famille::Entreprise {
                    v.fin_entreprise
                } else {
                    v.fin_grand_public
                },
                borne: false,
                nom_ltsc: None,
            });
        }
        // Windows 10 trop ancien pour la table : son support a fini au plus
        // tard avec la 22H2, la dernière version.
        if Produit::depuis_build(build) == Produit::Windows10 && build < BUILD_WINDOWS10_22H2 {
            let derniere = self
                .versions
                .iter()
                .find(|v| v.build == BUILD_WINDOWS10_22H2)?;
            return Some(FinSupport {
                fin: derniere.fin_entreprise.max(derniere.fin_grand_public),
                borne: true,
                nom_ltsc: None,
            });
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(t: &str) -> Jour {
        Jour::depuis_iso(t).unwrap_or_else(|| panic!("{t}"))
    }

    fn table() -> Table {
        Table::embarquee().unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn table_embarquee_valide() {
        let t = table();
        assert!(!t.revision.is_empty());
        assert_eq!(t.nom_version(22631), Some("23H2"));
        assert_eq!(t.esu_windows10.fin_grand_public, j("2027-10-12"));
    }

    #[test]
    fn familles_depuis_edition() {
        let cas = [
            ("Core", Famille::GrandPublic),
            ("CoreSingleLanguage", Famille::GrandPublic),
            ("Professional", Famille::GrandPublic),
            ("ProfessionalEducation", Famille::GrandPublic),
            ("ProfessionalWorkstation", Famille::GrandPublic),
            ("Enterprise", Famille::Entreprise),
            ("EnterpriseN", Famille::Entreprise),
            ("Education", Famille::Entreprise),
            ("IoTEnterprise", Famille::Entreprise),
            ("ServerRdsh", Famille::Entreprise),
            ("EnterpriseS", Famille::Ltsc),
            ("EnterpriseSN", Famille::Ltsc),
            ("IoTEnterpriseS", Famille::LtscIot),
            ("ServerStandard", Famille::Serveur),
            ("Inventee", Famille::Inconnue),
        ];
        for (edition, attendue) in cas {
            assert_eq!(
                Famille::depuis(Some(edition), Some("Client")),
                attendue,
                "{edition}"
            );
        }
        assert_eq!(
            Famille::depuis(Some("Enterprise"), Some("Server Core")),
            Famille::Serveur
        );
        assert_eq!(Famille::depuis(None, None), Famille::Inconnue);
    }

    #[test]
    fn fins_de_support() {
        let t = table();
        let fin = |b, f| t.fin_support(b, f).map(|s| s.fin);
        assert_eq!(fin(19045, Famille::GrandPublic), Some(j("2025-10-14")));
        assert_eq!(fin(22631, Famille::GrandPublic), Some(j("2025-11-11")));
        assert_eq!(fin(22631, Famille::Entreprise), Some(j("2026-11-10")));
        assert_eq!(fin(22631, Famille::Inconnue), Some(j("2025-11-11")));
        assert_eq!(fin(19044, Famille::Ltsc), Some(j("2027-01-12")));
        assert_eq!(fin(19044, Famille::LtscIot), Some(j("2032-01-13")));
        assert_eq!(fin(19044, Famille::GrandPublic), Some(j("2023-06-13")));
        let ltsc = t.fin_support(17763, Famille::Ltsc);
        assert_eq!(ltsc.and_then(|s| s.nom_ltsc).as_deref(), Some("LTSC 2019"));
        // Windows 10 1809 hors LTSC : borne « au plus tard ».
        let ancien = t.fin_support(17763, Famille::GrandPublic);
        assert_eq!(ancien.as_ref().map(|s| s.borne), Some(true));
        assert_eq!(ancien.map(|s| s.fin), Some(j("2025-10-14")));
        // Inconnus : Windows 11 plus récent que la table, serveur.
        assert_eq!(t.fin_support(29999, Famille::GrandPublic), None);
        assert_eq!(t.fin_support(19045, Famille::Serveur), None);
        assert_eq!(t.fin_support(18362, Famille::Ltsc), None);
    }

    #[test]
    fn tables_invalides_refusees() {
        assert!(Table::depuis_json("").is_err());
        assert!(Table::depuis_json("{}").is_err());
        let base = EMBARQUEE.replace("\"format\": 1", "\"format\": 2");
        assert!(Table::depuis_json(&base).is_err_and(|e| e.contains("format 2")));
        let date = EMBARQUEE.replace("2025-10-14", "2025-13-14");
        assert!(Table::depuis_json(&date).is_err());
        let produit = EMBARQUEE.replacen(
            "\"produit\": \"windows11\"",
            "\"produit\": \"windows10\"",
            1,
        );
        assert!(Table::depuis_json(&produit).is_err());
    }
}
