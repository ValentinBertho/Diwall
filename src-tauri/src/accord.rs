//! Accord entre modules : un même fichier ne peut pas être « OK » d'un côté
//! et à vérifier de l'autre.
//!
//! Le module Téléchargements juge la signature : un `AnyDesk.exe` authentique
//! y est « OK ». Le module Accès à distance signale ce même fichier. Le
//! fichier téléchargé reprend alors le motif de l'outil ; le bilan regroupe
//! les deux sur une ligne.
//!
//! Ne lit rien : travaille sur un rapport en mémoire, avant son
//! enregistrement.

use std::collections::HashMap;

use acces_distance::module::attr::EMPLACEMENTS;
use acces_distance::module::motifs::DETECTE;
use fichiers_bureau::telechargements::attr::CHEMIN;
use noyau::{Element, Genre, Motif, Rapport, Valeur, Verdict};

pub fn accorder(rapport: &mut Rapport) {
    let mut outils: HashMap<String, String> = HashMap::new();
    for e in rapport.modules.iter().flat_map(|m| &m.elements) {
        if e.genre == Genre::OutilAccesDistance
            && e.verdict == Verdict::AVerifier
            && let Some(Valeur::Ensemble(chemins)) = e.attributs.get(EMPLACEMENTS)
        {
            for c in chemins {
                outils.insert(c.clone(), e.libelle.clone());
            }
        }
    }
    for e in rapport.modules.iter_mut().flat_map(|m| &mut m.elements) {
        if e.genre == Genre::FichierTelecharge
            && let Some(Valeur::Texte(chemin)) = e.attributs.get(CHEMIN)
            && let Some(outil) = outils.get(chemin)
        {
            let motif = Motif {
                code: DETECTE.to_owned(),
                source: Some(outil.clone()),
            };
            signaler(e, motif);
        }
    }
}

/// Vérification ciblée : seul Téléchargements est relu, sans le module qui a
/// reconnu l'outil. Tant que le fichier est là, il reste signalé.
pub fn reporter(avant: &Element, apres: &mut Element) {
    if apres.genre == Genre::FichierTelecharge
        && let Some(m) = avant.motifs.iter().find(|m| m.code == DETECTE)
    {
        signaler(apres, m.clone());
    }
}

fn signaler(e: &mut Element, motif: Motif) {
    if e.motifs.iter().all(|m| m.code != motif.code) {
        e.motifs.push(motif);
    }
    if e.verdict != Verdict::ARetirer {
        e.verdict = Verdict::AVerifier;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use noyau::{CleElement, ResultatModule, Statut, VERSION_FORMAT};

    fn fichier(nom: &str) -> Element {
        let cle = CleElement::nouvelle(Genre::FichierTelecharge, &[nom]);
        let mut e = Element::nouveau(cle, Genre::FichierTelecharge, nom)
            .attribut(CHEMIN, format!(r"%USERPROFILE%\Downloads\{nom}"));
        e.verdict = Verdict::Ok;
        e
    }

    fn rapport(outil: Verdict) -> Rapport {
        let cle = CleElement::nouvelle(Genre::OutilAccesDistance, &["anydesk"]);
        let mut o = Element::nouveau(cle, Genre::OutilAccesDistance, "AnyDesk").attribut_suivi(
            EMPLACEMENTS,
            Valeur::Ensemble([r"%USERPROFILE%\Downloads\AnyDesk.exe".to_owned()].into()),
        );
        o.verdict = outil;
        Rapport {
            version_format: VERSION_FORMAT,
            debut_unix_ms: 0.0,
            duree_ms: 0,
            modules: vec![ResultatModule {
                module: "x".into(),
                statut: Statut::Complet,
                elements: vec![o, fichier("AnyDesk.exe"), fichier("autre.exe")],
                avertissements: Vec::new(),
                duree_ms: 0,
            }],
        }
    }

    #[test]
    fn le_fichier_suit_l_outil() {
        let mut r = rapport(Verdict::AVerifier);
        accorder(&mut r);
        accorder(&mut r);
        let e = &r.modules[0].elements;
        assert_eq!(e[1].verdict, Verdict::AVerifier);
        assert_eq!(e[1].motifs.len(), 1);
        assert_eq!(e[1].motifs[0].source.as_deref(), Some("AnyDesk"));
        assert_eq!(e[2].verdict, Verdict::Ok);
        // Relu seul : toujours signalé.
        let mut relu = fichier("AnyDesk.exe");
        reporter(&e[1], &mut relu);
        assert_eq!(relu.verdict, Verdict::AVerifier);
        // Outil intégré à Windows, jamais « À vérifier » : rien ne change.
        let mut r = rapport(Verdict::Ok);
        accorder(&mut r);
        assert_eq!(r.modules[0].elements[1].verdict, Verdict::Ok);
    }
}
