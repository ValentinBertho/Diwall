//! Transmission d'une opération HKLM au processus élevé.
//!
//! Le processus élevé (`--action-privilegiee ecrire-registre a b c d`)
//! reçoit l'opération en **quatre jetons** composés uniquement de
//! `[a-z0-9:-]` : nom court de la clé (liste fermée), nom de valeur, valeur
//! avant, valeur après, ces trois derniers en hexadécimal. Pas d'espace, pas
//! de guillemet, donc aucun problème d'échappement de la ligne de commande.
//! Le processus élevé **revalide** tout ([`decoder`]) : clé dans la liste
//! fermée, portée HKLM uniquement, valeurs permises pour la clé.

use crate::ErreurEcriture;
use crate::operation::{CleAutorisee, Operation, Portee, ValeurRegistre};

/// Nom de l'action privilégiée (après `--action-privilegiee`).
pub const ACTION: &str = "ecrire-registre";
/// Longueur maximale d'un jeton.
pub const JETON_MAX: usize = 1100;

fn hex(o: &[u8]) -> String {
    o.iter().map(|b| format!("{b:02x}")).collect()
}

fn depuis_hex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok())
        .collect()
}

fn valeur(v: &Option<ValeurRegistre>) -> String {
    match v {
        None => "absente".into(),
        Some(ValeurRegistre::Binaire(o)) => format!("bin:{}", hex(o)),
        Some(ValeurRegistre::Texte(t)) => format!("sz:{}", hex(t.as_bytes())),
    }
}

fn lire_valeur(s: &str) -> Option<Option<ValeurRegistre>> {
    if s == "absente" {
        return Some(None);
    }
    if let Some(h) = s.strip_prefix("bin:") {
        return Some(Some(ValeurRegistre::Binaire(depuis_hex(h)?)));
    }
    let h = s.strip_prefix("sz:")?;
    Some(Some(ValeurRegistre::Texte(
        String::from_utf8(depuis_hex(h)?).ok()?,
    )))
}

/// Jetons d'une opération HKLM. Refuse toute opération invalide ou en HKCU.
pub fn encoder(op: &Operation) -> Result<[String; 4], ErreurEcriture> {
    op.valider()?;
    if op.portee != Portee::Machine {
        return Err(ErreurEcriture::OperationRefusee);
    }
    let jetons = [
        op.cle.nom_court().to_owned(),
        format!("h:{}", hex(op.nom.as_bytes())),
        valeur(&op.avant),
        valeur(&op.apres),
    ];
    if jetons.iter().any(|j| j.len() > JETON_MAX) {
        return Err(ErreurEcriture::OperationRefusee);
    }
    Ok(jetons)
}

/// Un jeton n'a que des caractères sûrs et une longueur bornée.
pub fn jeton_sur(j: &str) -> bool {
    !j.is_empty()
        && j.len() <= JETON_MAX
        && j.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b':' || b == b'-')
}

/// Relit et revalide une opération reçue par le processus élevé.
pub fn decoder(jetons: &[String]) -> Result<Operation, ErreurEcriture> {
    let refus = || ErreurEcriture::OperationRefusee;
    let [cle, nom, avant, apres] = jetons else {
        return Err(refus());
    };
    if !jetons.iter().all(|j| jeton_sur(j)) {
        return Err(refus());
    }
    let cle = CleAutorisee::depuis_nom_court(cle).ok_or_else(refus)?;
    let nom = nom
        .strip_prefix("h:")
        .and_then(depuis_hex)
        .and_then(|o| String::from_utf8(o).ok())
        .ok_or_else(refus)?;
    let op = Operation {
        portee: Portee::Machine,
        cle,
        nom,
        avant: lire_valeur(avant).ok_or_else(refus)?,
        apres: lire_valeur(apres).ok_or_else(refus)?,
    };
    op.valider()?;
    Ok(op)
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn op() -> Operation {
        Operation {
            portee: Portee::Machine,
            cle: CleAutorisee::DemarrageRun32,
            nom: "Mon outil « é »".into(),
            avant: Some(ValeurRegistre::Binaire(vec![2; 12])),
            apres: Some(ValeurRegistre::Binaire(vec![3; 12])),
        }
    }

    #[test]
    fn aller_retour() {
        let j = encoder(&op()).unwrap_or_else(|e| panic!("{e}"));
        assert!(j.iter().all(|t| jeton_sur(t)));
        assert_eq!(decoder(&j), Ok(op()));
        let blocage = Operation {
            portee: Portee::Machine,
            cle: CleAutorisee::BlocageBrave,
            nom: "12".into(),
            avant: None,
            apres: Some(ValeurRegistre::Texte(
                "abcdefghijklmnopabcdefghijklmnop".into(),
            )),
        };
        let j = encoder(&blocage).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(decoder(&j), Ok(blocage));
    }

    #[test]
    fn hkcu_jamais_transmis_au_processus_eleve() {
        let mut o = op();
        o.portee = Portee::Utilisateur;
        assert_eq!(encoder(&o), Err(ErreurEcriture::OperationRefusee));
    }

    #[test]
    fn refus_de_tout_le_reste() {
        let bons = encoder(&op()).unwrap_or_else(|e| panic!("{e}"));
        let refus = Err(ErreurEcriture::OperationRefusee);
        let mut j = bons.to_vec();
        j[0] = "run".into();
        assert_eq!(decoder(&j), refus);
        let mut j = bons.to_vec();
        j[1] = "Outil".into();
        assert_eq!(decoder(&j), refus);
        let mut j = bons.to_vec();
        j[3] = "bin:zz".into();
        assert_eq!(decoder(&j), refus);
        let mut j = bons.to_vec();
        j[3] = "C:\\x".into();
        assert_eq!(decoder(&j), refus);
        assert_eq!(decoder(&bons[..3]), refus);
        let mut j = bons.to_vec();
        j.push("x".into());
        assert_eq!(decoder(&j), refus);
        // Blocage avec le joker `*` (73 = 0x2a).
        let j = vec![
            "blocage-chrome".into(),
            "h:31".into(),
            "absente".into(),
            "sz:2a".into(),
        ];
        assert_eq!(decoder(&j), refus);
    }

    proptest! {
        #[test]
        fn decodage_sans_panique(j in proptest::collection::vec("[a-z0-9:-]{0,40}|.{0,20}", 0..6)) {
            let _ = decoder(&j);
        }
    }
}
