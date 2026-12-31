//! Tâches planifiées vues par le compte courant, demandées au planificateur
//! de Windows (`ITaskService`).
//!
//! Lecture seule : aucune tâche n'est créée, modifiée ni lancée ici. Les
//! accents arrivent intacts, ce que la sortie de `schtasks` ne garantit pas.

#![allow(unsafe_code)]

use demarrage::{SourceTaches, TacheEnregistree};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::TaskScheduler::{
    ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Result};

/// Profondeur maximale des sous-dossiers.
const PROFONDEUR: usize = 16;

pub struct Planificateur;

impl SourceTaches for Planificateur {
    fn lister(&self) -> std::result::Result<Vec<TacheEnregistree>, String> {
        let _com = Com::ouvrir();
        lister().map_err(|e| format!("planificateur : {e}"))
    }
}

/// COM ouvert sur ce fil, refermé à la fin. Un fil déjà préparé dans un autre
/// mode reste utilisable : l'échec n'est pas une erreur.
struct Com(bool);

impl Com {
    fn ouvrir() -> Self {
        // SAFETY : appel sans pointeur ; équilibré par `drop` s'il réussit.
        Self(unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY : répond à l'ouverture réussie sur le même fil ; les
            // objets COM de `lister` sont déjà libérés.
            unsafe { CoUninitialize() };
        }
    }
}

fn lister() -> Result<Vec<TacheEnregistree>> {
    let vide = VARIANT::default();
    // SAFETY : COM est prêt sur ce fil ; les variants vides désignent le PC
    // et le compte courants.
    let racine = unsafe {
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        service.Connect(&vide, &vide, &vide, &vide)?;
        service.GetFolder(&BSTR::from("\\"))?
    };
    let mut taches = Vec::new();
    taches_de(&racine, &mut taches)?;
    let mut a_lire = vec![(racine, 0usize)];
    while let Some((dossier, niveau)) = a_lire.pop() {
        if niveau >= PROFONDEUR {
            continue;
        }
        // Un dossier refusé à ce compte n'empêche pas de lire les autres.
        for d in sous_dossiers(&dossier).unwrap_or_default() {
            let _ = taches_de(&d, &mut taches);
            a_lire.push((d, niveau + 1));
        }
    }
    Ok(taches)
}

fn sous_dossiers(dossier: &ITaskFolder) -> Result<Vec<ITaskFolder>> {
    // SAFETY : interface valide ; les collections commencent à 1.
    unsafe {
        let liste = dossier.GetFolders(0)?;
        Ok((1..=liste.Count()?)
            .filter_map(|i| liste.get_Item(&VARIANT::from(i)).ok())
            .collect())
    }
}

fn taches_de(dossier: &ITaskFolder, sortie: &mut Vec<TacheEnregistree>) -> Result<()> {
    // SAFETY : interface valide ; les collections commencent à 1.
    unsafe {
        let liste = dossier.GetTasks(TASK_ENUM_HIDDEN.0)?;
        for i in 1..=liste.Count()? {
            let Ok(tache) = liste.get_Item(&VARIANT::from(i)) else {
                continue;
            };
            if let Ok(chemin) = tache.Path() {
                sortie.push(TacheEnregistree {
                    chemin: chemin.to_string(),
                    xml: tache.Xml().ok().map(|x| x.to_string()),
                });
            }
        }
    }
    Ok(())
}
