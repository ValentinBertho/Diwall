//! Module **Programmes et services** (cahier des évolutions, lot 2).
//!
//! Rôle : inventorier ce qui est installé sur le poste, pour que l'historique
//! signale ce qui apparaît d'une analyse à l'autre :
//!
//! - les **programmes installés** déclarés dans les clés `Uninstall` (ce que
//!   montre Paramètres > Applications installées) : nom, éditeur, version,
//!   date d'installation ;
//! - les **services Windows** dont le programme est hors du dossier de
//!   Windows : programme réellement lancé, signature, éditeur, type de
//!   démarrage.
//!
//! Règle de verdict (décision D6 du cahier) : un élément **nouveau** apparaît
//! dans Changements, il ne devient « À vérifier » qu'avec un signe concret
//! (service non signé ou à la signature invalide, programme lancé depuis un
//! dossier personnel ou temporaire, nom qui imite Windows, programme installé
//! dans le dossier temporaire ou Téléchargements). Une installation normale
//! ne produit donc aucune alerte.
//!
//! Invariants :
//! - **lecture seule** : registre (trait [`noyau::Registre`]) et vérification
//!   de signature (trait [`noyau::Verificateur`]) seulement, aucun appel
//!   réseau ;
//! - une clé illisible produit un avertissement, jamais une erreur ;
//! - les clés d'éléments viennent d'identifiants techniques (nom de sous-clé
//!   `Uninstall`, nom de service), jamais d'un nom affiché ;
//! - les chemins affichés passent par
//!   [`noyau::Environnement::chemin_affiche`].
//!
//! Ce que ce module ne fait PAS : il ne lit pas les applications du Store
//! (paquets MSIX), ni les pilotes, ni les services dont le programme est
//! dans le dossier de Windows (composants du système : en installer un
//! demande déjà les droits administrateur). Il ne désinstalle et n'arrête
//! rien.

pub mod module;
pub mod programmes;
pub mod services;

pub use module::{ID_MODULE, ModuleLogiciels};

/// Noms des attributs (clés de traduction `attribut.<nom>`).
pub mod attr {
    // Programmes installés. L'éditeur d'un programme est celui que déclare
    // son installateur dans le registre, sans vérification.
    pub const EDITEUR_PROGRAMME: &str = "editeurDeclare";
    pub const VERSION: &str = "version";
    pub const DATE_INSTALLATION: &str = "dateInstallation";
    pub const DOSSIER: &str = "dossier";
    pub const PORTEE: &str = "portee";
    // Services.
    pub const NOM_SERVICE: &str = "nomService";
    pub const COMMANDE: &str = "commande";
    pub const CIBLE: &str = "cible";
    pub const SIGNATURE: &str = "signature";
    pub const EDITEUR: &str = "editeur";
    pub const EDITEUR_DECLARE: &str = "editeurDeclare";
    pub const FICHIER_PRESENT: &str = "fichierPresent";
    pub const TYPE_DEMARRAGE: &str = "typeDemarrage";
    pub const COMPTE: &str = "compte";
}

/// Codes de motif propres au module (traduits : `motif.<code>`). Les règles
/// de `demarrage::regles` s'appliquent aussi aux services.
pub mod motifs {
    /// Programme d'un service sans signature.
    pub const SERVICE_NON_SIGNE: &str = "serviceNonSigne";
    /// Programme d'un service à la signature invalide.
    pub const SERVICE_SIGNATURE_INVALIDE: &str = "serviceSignatureInvalide";
    /// Programme installé dans le dossier temporaire ou Téléchargements.
    pub const PROGRAMME_DOSSIER_EXPOSE: &str = "programmeDossierExpose";
}

/// Valeurs de l'attribut `portee` (`code.portee.<valeur>`).
pub mod portee {
    pub const MACHINE: &str = "machine";
    pub const UTILISATEUR: &str = "utilisateur";
}

/// Valeurs de l'attribut `typeDemarrage` (`code.typeDemarrage.<valeur>`).
pub mod type_demarrage {
    pub const AUTOMATIQUE: &str = "automatique";
    pub const AUTOMATIQUE_DIFFERE: &str = "automatiqueDiffere";
    pub const MANUEL: &str = "manuel";
    pub const DESACTIVE: &str = "desactive";
    pub const INCONNU: &str = "inconnu";
}

#[cfg(test)]
mod tests;
