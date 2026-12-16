//! Module « Réglages modifiés ».
//!
//! Rôle : relever les réglages du système qu'un logiciel indésirable modifie
//! pour se protéger ou détourner le trafic, et dire s'ils s'écartent de
//! l'état d'origine de Windows :
//!
//! - protection de Windows Defender coupée par stratégie ;
//! - exclusions de Windows Defender (dossiers, extensions, processus) ;
//! - serveur proxy ou script de configuration automatique ;
//! - serveurs DNS saisis à la main, hors résolveurs publics connus ;
//! - fichier `hosts` : redirections et sites de sécurité bloqués ;
//! - certificats racine ajoutés (inspection du trafic chiffré) ;
//! - page d'accueil, moteur de recherche ou pages de démarrage imposés aux
//!   navigateurs par stratégie.
//!
//! Chaque contrôle donne **toujours** un élément (genre
//! [`noyau::Genre::ReglageSysteme`]), conforme ou non, pour que l'interface
//! montre ce qui a été vérifié et que l'historique signale un changement.
//!
//! Invariants :
//! - lecture seule (trait [`noyau::Registre`] et lecture de fichier), aucun
//!   appel réseau ;
//! - une clé ou un fichier illisible donne un avertissement et un élément
//!   « non évalué », jamais une erreur ;
//! - les chemins affichés passent par
//!   [`noyau::Environnement::chemin_affiche`] ; les identifiants retirés des
//!   adresses de proxy (`utilisateur:motdepasse@`) ne sont jamais conservés ;
//! - les analyseurs (certificats, `hosts`) ne paniquent sur aucune entrée.
//!
//! Ce que ce module ne fait PAS : il ne lit pas l'état de Windows Defender
//! hors stratégies (un antivirus tiers le met légitimement en veille), ni les
//! réglages DNS chiffrés ou ceux du routeur, ni les stratégies des
//! navigateurs autres que Chrome, Edge, Brave et Firefox. Il ne corrige rien.

pub mod certificats;
pub mod hosts;
pub mod module;
pub mod reseau;

pub use module::{ID_MODULE, ModuleReglages, attr, code};
