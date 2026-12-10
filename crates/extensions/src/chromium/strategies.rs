//! Extensions imposées par une stratégie (GPO / registre) : liste
//! `ExtensionInstallForcelist` sous `SOFTWARE\Policies\<éditeur>\<navigateur>`,
//! dans HKLM et HKCU (EXT-03, EXT-06).
//!
//! Lecture seule. Les valeurs ont la forme `id;url_de_mise_a_jour` ou `id`.

use std::collections::BTreeSet;

use noyau::{Avertissement, Environnement, Ruche, codes};

/// ID d'extension Chromium : 32 lettres de `a` à `p`.
pub fn est_id_extension(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|b| (b'a'..=b'p').contains(&b))
}

/// Extrait l'ID d'une valeur de `ExtensionInstallForcelist`.
pub fn id_depuis_valeur(valeur: &str) -> Option<String> {
    let id = valeur.split(';').next()?.trim().to_ascii_lowercase();
    est_id_extension(&id).then_some(id)
}

/// IDs imposés par stratégie pour la clé `cle_strategies` (ex. `Google\Chrome`).
pub fn ids_imposes(
    cle_strategies: &str,
    env: &Environnement,
    avertissements: &mut Vec<Avertissement>,
) -> BTreeSet<String> {
    let chemin = format!(r"SOFTWARE\Policies\{cle_strategies}\ExtensionInstallForcelist");
    let mut ids = BTreeSet::new();
    for ruche in [Ruche::Machine, Ruche::Utilisateur] {
        match env.registre.valeurs_texte(ruche, &chemin) {
            Ok(Some(valeurs)) => {
                ids.extend(valeurs.iter().filter_map(|(_, v)| id_depuis_valeur(v)))
            }
            Ok(None) => {}
            Err(e) => avertissements.push(Avertissement::new(
                codes::REGISTRE_ILLISIBLE,
                None,
                e.to_string(),
            )),
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use noyau::RegistreMemoire;

    use super::*;

    #[test]
    fn ids() {
        assert!(est_id_extension("aapocclcgogkmnckokdopfmhonfmgoek"));
        assert!(!est_id_extension("aapocclcgogkmnckokdopfmhonfmgoez"));
        assert!(!est_id_extension("Temp"));
        assert_eq!(
            id_depuis_valeur(" AAPOCCLCGOGKMNCKOKDOPFMHONFMGOEK;https://x/crx"),
            Some("aapocclcgogkmnckokdopfmhonfmgoek".into())
        );
        assert_eq!(id_depuis_valeur("pas-un-id;https://x"), None);
    }

    #[test]
    fn lecture_hklm_hkcu_et_erreur() {
        let cle = r"SOFTWARE\Policies\Google\Chrome\ExtensionInstallForcelist";
        let reg = RegistreMemoire::new()
            .avec_valeur(
                Ruche::Machine,
                cle,
                "1",
                "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa;https://u",
            )
            .avec_valeur(
                Ruche::Utilisateur,
                cle,
                "1",
                "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            )
            .avec_cle_illisible(
                Ruche::Machine,
                r"SOFTWARE\Policies\Microsoft\Edge\ExtensionInstallForcelist",
            );
        let env = Environnement::sous_racine(std::path::Path::new("/x"), Arc::new(reg));
        let mut av = Vec::new();
        let ids = ids_imposes(r"Google\Chrome", &env, &mut av);
        assert_eq!(ids.len(), 2);
        assert!(av.is_empty());
        assert!(ids_imposes(r"Microsoft\Edge", &env, &mut av).is_empty());
        assert_eq!(av.len(), 1);
        assert_eq!(av[0].code, codes::REGISTRE_ILLISIBLE);
    }
}
