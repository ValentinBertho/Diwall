//! Le module lui-même : programmes installés, puis services.

use std::collections::HashMap;
use std::sync::Arc;

use noyau::{Contexte, ErreurModule, InfoFichier, Module, SortieModule, Verificateur};

use crate::{programmes, services};

pub const ID_MODULE: &str = "logiciels";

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
            let (info, present) = match &s.cible {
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
            if services::composant_de_windows(s, &info) {
                continue;
            }
            sortie
                .elements
                .push(services::decrire(s, &info, present, env));
        }
        Ok(sortie)
    }
}
