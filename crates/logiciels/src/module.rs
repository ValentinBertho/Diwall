//! Le module lui-même : programmes installés, puis services.

use std::collections::HashMap;
use std::sync::Arc;

use noyau::{
    Contexte, Element, ErreurModule, InfoFichier, Module, SortieModule, Verdict, Verificateur,
};

use crate::{programmes, services};

pub const ID_MODULE: &str = "logiciels";

fn doute(v: Verdict) -> u8 {
    match v {
        Verdict::Ok => 0,
        Verdict::NonEvalue => 1,
        Verdict::AVerifier => 2,
        Verdict::ARetirer => 3,
    }
}

/// Module « Programmes et services ». Le vérificateur de signature est
/// injecté (`WinVerifyTrust` sous Windows, mémoire en test).
pub struct ModuleLogiciels {
    verificateur: Arc<dyn Verificateur>,
}

impl ModuleLogiciels {
    pub fn new(verificateur: Arc<dyn Verificateur>) -> Self {
        Self { verificateur }
    }
}

impl Module for ModuleLogiciels {
    fn id(&self) -> &'static str {
        ID_MODULE
    }

    fn analyser(&self, ctx: &Contexte) -> Result<SortieModule, ErreurModule> {
        let env = &ctx.env;
        let mut sortie = SortieModule::default();
        sortie.elements = programmes::inventorier(env, &mut sortie.avertissements);
        let lus = services::lire(env, &mut sortie.avertissements);
        // Plusieurs services partagent parfois le même programme.
        let mut cache: HashMap<std::path::PathBuf, (InfoFichier, bool)> = HashMap::new();
        for s in &lus {
            // La vérification de signature est l'étape lente.
            if ctx.annulation.est_annulee() {
                break;
            }
            let mut retenu: Option<Element> = None;
            for v in s.variantes() {
                let (info, present) = match &v.cible {
                    Some(c) => cache
                        .entry(c.clone())
                        .or_insert_with(|| {
                            if demarrage::ligne_commande::existe(c) {
                                (self.verificateur.verifier(c), true)
                            } else {
                                (InfoFichier::inconnu(), false)
                            }
                        })
                        .clone(),
                    None => (InfoFichier::inconnu(), false),
                };
                if services::composant_de_windows(&v, &info) {
                    continue;
                }
                let e = services::decrire(&v, &info, present, env);
                // Plusieurs fichiers lancés : le plus douteux est montré.
                if retenu
                    .as_ref()
                    .is_none_or(|r| doute(e.verdict) > doute(r.verdict))
                {
                    retenu = Some(e);
                }
            }
            sortie.elements.extend(retenu);
        }
        Ok(sortie)
    }
}
