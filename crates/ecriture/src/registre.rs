//! Écriture dans le registre derrière un trait, et application d'opérations
//! avec **contrôle d'écart** : on relit l'état juste avant d'écrire ; s'il
//! n'est plus celui que l'utilisateur a vu, rien n'est écrit.

use std::collections::BTreeMap;
use std::sync::Mutex;

use crate::ErreurEcriture;
use crate::operation::{Operation, Portee, ValeurRegistre};

/// Accès en lecture et écriture aux valeurs de registre.
///
/// Les implémentations ne sont appelées que par [`appliquer`], qui valide
/// chaque opération (liste fermée de clés) avant tout appel.
pub trait RegistreEcriture: Send + Sync {
    /// Valeur actuelle ; `Ok(None)` si la clé ou la valeur est absente.
    fn lire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<ValeurRegistre>, ErreurEcriture>;

    /// Valeurs texte (`REG_SZ`) d'une clé, nom → texte ; vide si la clé
    /// n'existe pas. Sert à trouver le premier numéro libre d'une liste de
    /// blocage.
    fn valeurs_texte(
        &self,
        portee: Portee,
        chemin: &str,
    ) -> Result<Vec<(String, String)>, ErreurEcriture>;

    /// Crée ou remplace une valeur (crée la clé au besoin).
    fn ecrire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
        valeur: &ValeurRegistre,
    ) -> Result<(), ErreurEcriture>;

    /// Supprime une valeur (absente : succès). Ne supprime jamais de clé.
    fn supprimer(&self, portee: Portee, chemin: &str, nom: &str) -> Result<(), ErreurEcriture>;
}

/// Applique les opérations dans l'ordre, après avoir vérifié que chacune
/// est valide et que l'état actuel est exactement `avant`.
///
/// En cas d'échec d'écriture au milieu, les opérations déjà faites sont
/// défaites (au mieux) : l'erreur indique si ce retour arrière a réussi.
pub fn appliquer(ops: &[Operation], registre: &dyn RegistreEcriture) -> Result<(), ErreurEcriture> {
    for op in ops {
        op.valider()?;
    }
    verifier_ecart(ops, registre)?;
    for (i, op) in ops.iter().enumerate() {
        if let Err(e) = ecrire_une(op, registre) {
            let defait = ops[..i]
                .iter()
                .rev()
                .all(|fait| ecrire_une(&fait.inverse(), registre).is_ok());
            tracing::warn!(index = i, defait, "échec d'écriture du registre");
            return Err(if defait {
                e
            } else {
                ErreurEcriture::EtatIncertain
            });
        }
    }
    Ok(())
}

/// Relit chaque valeur et la compare à `avant`.
pub fn verifier_ecart(
    ops: &[Operation],
    registre: &dyn RegistreEcriture,
) -> Result<(), ErreurEcriture> {
    for (i, op) in ops.iter().enumerate() {
        let actuel = registre.lire(op.portee, op.cle.chemin(), &op.nom)?;
        if actuel != op.avant {
            tracing::info!(index = i, "écart entre la revue et le registre");
            return Err(ErreurEcriture::Ecart);
        }
    }
    Ok(())
}

fn ecrire_une(op: &Operation, registre: &dyn RegistreEcriture) -> Result<(), ErreurEcriture> {
    match &op.apres {
        Some(v) => registre.ecrire(op.portee, op.cle.chemin(), &op.nom, v),
        None => registre.supprimer(op.portee, op.cle.chemin(), &op.nom),
    }
}

/// Registre en mémoire pour les tests. Les chemins et noms sont comparés
/// sans casse, comme dans le vrai registre.
#[derive(Debug, Default)]
pub struct RegistreEcritureMemoire {
    valeurs: Mutex<BTreeMap<(Portee, String, String), ValeurRegistre>>,
    /// Écritures refusées (clé en lecture seule, droits insuffisants).
    refus: Mutex<Vec<(Portee, String)>>,
    /// Journal des écritures effectuées, pour les assertions.
    journal: Mutex<Vec<String>>,
}

fn cle(portee: Portee, chemin: &str, nom: &str) -> (Portee, String, String) {
    (portee, chemin.to_lowercase(), nom.to_lowercase())
}

impl RegistreEcritureMemoire {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn avec(self, portee: Portee, chemin: &str, nom: &str, v: ValeurRegistre) -> Self {
        if let Ok(mut m) = self.valeurs.lock() {
            m.insert(cle(portee, chemin, nom), v);
        }
        self
    }

    /// Toute écriture sous `chemin` échouera.
    pub fn refuser(self, portee: Portee, chemin: &str) -> Self {
        if let Ok(mut r) = self.refus.lock() {
            r.push((portee, chemin.to_lowercase()));
        }
        self
    }

    /// Lecture directe, pour les assertions.
    pub fn valeur(&self, portee: Portee, chemin: &str, nom: &str) -> Option<ValeurRegistre> {
        self.valeurs
            .lock()
            .ok()?
            .get(&cle(portee, chemin, nom))
            .cloned()
    }

    /// Valeurs d'une clé (nom en minuscules → valeur).
    pub fn valeurs_de(&self, portee: Portee, chemin: &str) -> Vec<(String, ValeurRegistre)> {
        let chemin = chemin.to_lowercase();
        self.valeurs
            .lock()
            .map(|m| {
                m.iter()
                    .filter(|((p, c, _), _)| *p == portee && *c == chemin)
                    .map(|((_, _, n), v)| (n.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn journal(&self) -> Vec<String> {
        self.journal.lock().map(|j| j.clone()).unwrap_or_default()
    }

    fn refuse(&self, portee: Portee, chemin: &str) -> bool {
        self.refus
            .lock()
            .map(|r| r.contains(&(portee, chemin.to_lowercase())))
            .unwrap_or(true)
    }

    fn noter(&self, s: String) {
        if let Ok(mut j) = self.journal.lock() {
            j.push(s);
        }
    }
}

impl RegistreEcriture for RegistreEcritureMemoire {
    fn lire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
    ) -> Result<Option<ValeurRegistre>, ErreurEcriture> {
        Ok(self.valeur(portee, chemin, nom))
    }

    fn valeurs_texte(
        &self,
        portee: Portee,
        chemin: &str,
    ) -> Result<Vec<(String, String)>, ErreurEcriture> {
        Ok(self
            .valeurs_de(portee, chemin)
            .into_iter()
            .filter_map(|(n, v)| match v {
                ValeurRegistre::Texte(t) => Some((n, t)),
                ValeurRegistre::Binaire(_) => None,
            })
            .collect())
    }

    fn ecrire(
        &self,
        portee: Portee,
        chemin: &str,
        nom: &str,
        valeur: &ValeurRegistre,
    ) -> Result<(), ErreurEcriture> {
        if self.refuse(portee, chemin) {
            return Err(ErreurEcriture::Registre("accès refusé".into()));
        }
        self.valeurs
            .lock()
            .map_err(|_| ErreurEcriture::Registre("verrou".into()))?
            .insert(cle(portee, chemin, nom), valeur.clone());
        self.noter(format!("ecrire {} {nom}", portee.prefixe()));
        Ok(())
    }

    fn supprimer(&self, portee: Portee, chemin: &str, nom: &str) -> Result<(), ErreurEcriture> {
        if self.refuse(portee, chemin) {
            return Err(ErreurEcriture::Registre("accès refusé".into()));
        }
        self.valeurs
            .lock()
            .map_err(|_| ErreurEcriture::Registre("verrou".into()))?
            .remove(&cle(portee, chemin, nom));
        self.noter(format!("supprimer {} {nom}", portee.prefixe()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::operation::CleAutorisee;

    fn desactiver(nom: &str, avant: Option<ValeurRegistre>) -> Operation {
        Operation {
            portee: Portee::Utilisateur,
            cle: CleAutorisee::DemarrageRun,
            nom: nom.into(),
            avant,
            apres: Some(ValeurRegistre::Binaire(vec![3; 12])),
        }
    }

    #[test]
    fn application_puis_annulation_restaurent_l_etat_exact() {
        let reg = RegistreEcritureMemoire::new();
        let op = desactiver("Outil", None);
        appliquer(std::slice::from_ref(&op), &reg).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            reg.valeur(
                Portee::Utilisateur,
                CleAutorisee::DemarrageRun.chemin(),
                "outil"
            ),
            op.apres
        );
        appliquer(&[op.inverse()], &reg).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            reg.valeur(
                Portee::Utilisateur,
                CleAutorisee::DemarrageRun.chemin(),
                "Outil"
            ),
            None
        );
    }

    #[test]
    fn ecart_rien_n_est_ecrit() {
        let reg = RegistreEcritureMemoire::new().avec(
            Portee::Utilisateur,
            CleAutorisee::DemarrageRun.chemin(),
            "Outil",
            ValeurRegistre::Binaire(vec![2; 12]),
        );
        // L'utilisateur a vu « absente », le registre a changé depuis.
        let r = appliquer(&[desactiver("Outil", None)], &reg);
        assert_eq!(r, Err(ErreurEcriture::Ecart));
        assert!(reg.journal().is_empty());
    }

    #[test]
    fn operation_invalide_rien_n_est_lu_ni_ecrit() {
        let reg = RegistreEcritureMemoire::new();
        let mut op = desactiver("Outil", None);
        op.cle = CleAutorisee::BlocageChrome;
        assert_eq!(
            appliquer(&[op], &reg),
            Err(ErreurEcriture::OperationRefusee)
        );
        assert!(reg.journal().is_empty());
    }

    #[test]
    fn echec_au_milieu_defait_le_debut() {
        let reg = RegistreEcritureMemoire::new()
            .refuser(Portee::Utilisateur, CleAutorisee::DemarrageRun32.chemin());
        let mut deuxieme = desactiver("B", None);
        deuxieme.cle = CleAutorisee::DemarrageRun32;
        let r = appliquer(&[desactiver("A", None), deuxieme], &reg);
        assert!(matches!(r, Err(ErreurEcriture::Registre(_))));
        assert_eq!(
            reg.valeur(
                Portee::Utilisateur,
                CleAutorisee::DemarrageRun.chemin(),
                "A"
            ),
            None
        );
    }
}
