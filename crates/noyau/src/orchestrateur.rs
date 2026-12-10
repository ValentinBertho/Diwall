//! Exécution des modules et assemblage du rapport (VIG-3).
//!
//! Invariants :
//! - chaque module tourne dans son propre thread ; une erreur **ou une
//!   panique** d'un module devient un [`Statut::Echec`] et n'empêche pas les
//!   autres de rendre leurs résultats ;
//! - l'ordre des modules dans le rapport est celui de la liste fournie, quel
//!   que soit l'ordre de fin ;
//! - chaque étape est journalisée via `tracing` (identifiants techniques et
//!   chiffres seulement, jamais de libellé).

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::element::Element;
use crate::module::{Avertissement, Contexte, Module};

/// Version du format de [`Rapport`] (base de l'historique, VIG-50).
pub const VERSION_FORMAT: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Statut {
    /// Aucun avertissement.
    Complet,
    /// Résultats présents, avec au moins un avertissement.
    Partiel,
    /// Le module n'a rien pu produire.
    Echec { code: String, detail: String },
    /// Analyse annulée avant ou pendant ce module.
    Annule,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct ResultatModule {
    pub module: String,
    pub statut: Statut,
    pub elements: Vec<Element>,
    pub avertissements: Vec<Avertissement>,
    pub duree_ms: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Rapport {
    pub version_format: u32,
    /// Début du scan, en millisecondes depuis l'époque Unix (f64 pour être
    /// représentable tel quel côté TypeScript).
    pub debut_unix_ms: f64,
    pub duree_ms: u32,
    pub modules: Vec<ResultatModule>,
}

impl Rapport {
    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.modules.iter().flat_map(|m| m.elements.iter())
    }
}

/// Avancement publié pendant l'analyse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Progression {
    Debut {
        module: &'static str,
    },
    Fin {
        module: &'static str,
        statut: Statut,
    },
}

fn duree_ms(depuis: Instant) -> u32 {
    u32::try_from(depuis.elapsed().as_millis()).unwrap_or(u32::MAX)
}

fn executer_un(module: &dyn Module, ctx: &Contexte) -> ResultatModule {
    let id = module.id();
    let debut = Instant::now();
    if ctx.annulation.est_annulee() {
        return ResultatModule {
            module: id.to_owned(),
            statut: Statut::Annule,
            elements: Vec::new(),
            avertissements: Vec::new(),
            duree_ms: 0,
        };
    }
    tracing::info!(module = id, "début du module");
    let issue = catch_unwind(AssertUnwindSafe(|| module.analyser(ctx)));
    let (statut, elements, avertissements) = match issue {
        Ok(Ok(sortie)) => {
            let statut = if ctx.annulation.est_annulee() {
                Statut::Annule
            } else if sortie.avertissements.is_empty() {
                Statut::Complet
            } else {
                Statut::Partiel
            };
            (statut, sortie.elements, sortie.avertissements)
        }
        Ok(Err(e)) => {
            tracing::warn!(module = id, code = %e.code, detail = %e.detail, "échec du module");
            (
                Statut::Echec {
                    code: e.code,
                    detail: e.detail,
                },
                Vec::new(),
                Vec::new(),
            )
        }
        Err(charge) => {
            let detail = charge
                .downcast_ref::<&str>()
                .map(|s| (*s).to_owned())
                .or_else(|| charge.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "panique sans message".to_owned());
            tracing::error!(module = id, %detail, "panique du module");
            (
                Statut::Echec {
                    code: "panique".to_owned(),
                    detail,
                },
                Vec::new(),
                Vec::new(),
            )
        }
    };
    for a in &avertissements {
        tracing::warn!(module = id, code = %a.code, chemin = ?a.chemin, detail = %a.detail, "avertissement");
    }
    let resultat = ResultatModule {
        module: id.to_owned(),
        statut,
        elements,
        avertissements,
        duree_ms: duree_ms(debut),
    };
    tracing::info!(
        module = id,
        elements = resultat.elements.len(),
        avertissements = resultat.avertissements.len(),
        duree_ms = resultat.duree_ms,
        "fin du module"
    );
    resultat
}

/// Exécute tous les modules en parallèle et assemble le rapport.
///
/// `observateur` est appelé depuis les threads des modules : il doit être
/// `Sync` et rapide (typiquement : émettre un événement vers l'interface).
pub fn analyser(
    modules: &[Box<dyn Module>],
    ctx: &Contexte,
    observateur: &(dyn Fn(Progression) + Sync),
) -> Rapport {
    let debut = Instant::now();
    let debut_unix_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as f64)
        .unwrap_or(0.0);
    tracing::info!(modules = modules.len(), "début de l'analyse");

    let resultats: Vec<ResultatModule> = std::thread::scope(|portee| {
        let poignees: Vec<_> = modules
            .iter()
            .map(|m| {
                let module: &dyn Module = m.as_ref();
                let fil = std::thread::Builder::new()
                    .name(format!("module-{}", module.id()))
                    .spawn_scoped(portee, move || {
                        observateur(Progression::Debut {
                            module: module.id(),
                        });
                        let r = executer_un(module, ctx);
                        observateur(Progression::Fin {
                            module: module.id(),
                            statut: r.statut.clone(),
                        });
                        r
                    });
                (module.id(), fil)
            })
            .collect();
        poignees
            .into_iter()
            .map(|(id, fil)| {
                // Si le thread n'a pas pu être créé ou s'est terminé de façon
                // anormale (panique de l'observateur), on rend un échec.
                let echec = |detail: &str| ResultatModule {
                    module: id.to_owned(),
                    statut: Statut::Echec {
                        code: "thread".to_owned(),
                        detail: detail.to_owned(),
                    },
                    elements: Vec::new(),
                    avertissements: Vec::new(),
                    duree_ms: 0,
                };
                match fil {
                    Ok(f) => f.join().unwrap_or_else(|_| echec("fin anormale du thread")),
                    Err(_) => echec("thread non créé"),
                }
            })
            .collect()
    });

    let rapport = Rapport {
        version_format: VERSION_FORMAT,
        debut_unix_ms,
        duree_ms: duree_ms(debut),
        modules: resultats,
    };
    tracing::info!(duree_ms = rapport.duree_ms, "fin de l'analyse");
    rapport
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::element::{CleElement, Genre};
    use crate::environnement::{Annulation, Environnement, RegistreMemoire};
    use crate::module::{ErreurModule, SortieModule};

    struct Bon;
    impl Module for Bon {
        fn id(&self) -> &'static str {
            "bon"
        }
        fn analyser(&self, _: &Contexte) -> Result<SortieModule, ErreurModule> {
            let cle = CleElement::nouvelle(Genre::Navigateur, &["x"]);
            Ok(SortieModule {
                elements: vec![Element::nouveau(cle, Genre::Navigateur, "X")],
                avertissements: vec![],
            })
        }
    }

    struct Partiel;
    impl Module for Partiel {
        fn id(&self) -> &'static str {
            "partiel"
        }
        fn analyser(&self, _: &Contexte) -> Result<SortieModule, ErreurModule> {
            Ok(SortieModule {
                elements: vec![],
                avertissements: vec![Avertissement::new("fichierIllisible", None, "test")],
            })
        }
    }

    struct EnErreur;
    impl Module for EnErreur {
        fn id(&self) -> &'static str {
            "erreur"
        }
        fn analyser(&self, _: &Contexte) -> Result<SortieModule, ErreurModule> {
            Err(ErreurModule {
                code: "indisponible".into(),
                detail: "test".into(),
            })
        }
    }

    struct Panique;
    impl Module for Panique {
        fn id(&self) -> &'static str {
            "panique"
        }
        fn analyser(&self, _: &Contexte) -> Result<SortieModule, ErreurModule> {
            panic!("boum")
        }
    }

    fn contexte() -> Contexte {
        Contexte {
            env: Environnement::sous_racine(
                std::path::Path::new("/inexistant"),
                Arc::new(RegistreMemoire::new()),
            ),
            annulation: Annulation::new(),
        }
    }

    #[test]
    fn un_module_en_echec_ne_bloque_pas_les_autres() {
        let modules: Vec<Box<dyn Module>> = vec![
            Box::new(Panique),
            Box::new(EnErreur),
            Box::new(Bon),
            Box::new(Partiel),
        ];
        let vus = Mutex::new(Vec::new());
        let rapport = analyser(&modules, &contexte(), &|p| {
            if let Ok(mut v) = vus.lock() {
                v.push(p);
            }
        });

        let ids: Vec<_> = rapport.modules.iter().map(|m| m.module.as_str()).collect();
        assert_eq!(ids, ["panique", "erreur", "bon", "partiel"]);
        assert!(
            matches!(&rapport.modules[0].statut, Statut::Echec { code, detail } if code == "panique" && detail == "boum")
        );
        assert!(
            matches!(&rapport.modules[1].statut, Statut::Echec { code, .. } if code == "indisponible")
        );
        assert_eq!(rapport.modules[2].statut, Statut::Complet);
        assert_eq!(rapport.modules[2].elements.len(), 1);
        assert_eq!(rapport.modules[3].statut, Statut::Partiel);
        assert_eq!(rapport.elements().count(), 1);
        assert_eq!(rapport.version_format, VERSION_FORMAT);
        // Un début et une fin par module.
        assert_eq!(vus.lock().map(|v| v.len()).unwrap_or(0), 8);
    }

    #[test]
    fn analyse_annulee() {
        let ctx = contexte();
        ctx.annulation.annuler();
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Bon)];
        let rapport = analyser(&modules, &ctx, &|_| {});
        assert_eq!(rapport.modules[0].statut, Statut::Annule);
        assert!(rapport.modules[0].elements.is_empty());
    }

    #[test]
    fn rapport_serialisable_aller_retour() {
        let modules: Vec<Box<dyn Module>> = vec![Box::new(Bon), Box::new(EnErreur)];
        let rapport = analyser(&modules, &contexte(), &|_| {});
        let json = serde_json::to_string(&rapport).unwrap_or_default();
        let relu: Result<Rapport, _> = serde_json::from_str(&json);
        assert_eq!(relu.ok(), Some(rapport));
    }
}
