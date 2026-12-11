//! Aucune entrée du registre ni aucun nom de fichier ne fait paniquer le
//! module (règle de robustesse).

use std::path::Path;
use std::sync::Arc;

use acces_distance::{Catalogue, ModuleAccesDistance};
use noyau::{
    Annulation, Contexte, Environnement, Module, RegistreMemoire, Ruche, VerificateurMemoire,
};
use proptest::prelude::*;

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const SERVICES: &str = r"SYSTEM\CurrentControlSet\Services";
const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn registre_arbitraire(
        nom in ".{0,40}",
        affiche in ".{0,60}",
        emplacement in ".{0,80}",
        image in ".{0,120}",
        run in ".{0,120}",
        service in prop_oneof![Just("AnyDesk".to_owned()), Just("TeamViewer".to_owned()), "[^\\\\]{0,20}"],
        start in any::<u64>(),
    ) {
        let cle = format!(r"{UNINSTALL}\{nom}");
        let svc = format!(r"{SERVICES}\{service}");
        let registre = RegistreMemoire::new()
            .avec_valeur(Ruche::Machine, &cle, "DisplayName", &affiche)
            .avec_valeur(Ruche::Machine, &cle, "InstallLocation", &emplacement)
            .avec_valeur(Ruche::Machine, &svc, "ImagePath", &image)
            .avec_entier(Ruche::Machine, &svc, "Start", start)
            .avec_valeur(Ruche::Utilisateur, RUN, "x", &run);
        let ctx = Contexte {
            env: Environnement::sous_racine(Path::new("/inexistant/diwall"), Arc::new(registre)),
            annulation: Annulation::new(),
        };
        let module = ModuleAccesDistance::new(
            Arc::new(VerificateurMemoire::new()),
            Arc::new(Catalogue::embarque()),
        );
        prop_assert!(module.analyser(&ctx).is_ok());
    }

    #[test]
    fn catalogue_arbitraire(texte in ".{0,300}") {
        let _ = Catalogue::depuis_json(&texte);
    }
}
