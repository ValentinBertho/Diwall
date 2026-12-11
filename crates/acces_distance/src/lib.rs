//! Module **Accès à distance** (VIG-30) : repère les logiciels qui
//! permettent de prendre le contrôle de ce PC à distance (AnyDesk,
//! TeamViewer, VNC…), arme favorite des arnaques au faux support.
//!
//! Sources : programmes installés (clés `Uninstall`), services, copies
//! portables dans les dossiers de l'utilisateur, démarrage automatique, et
//! l'état du Bureau à distance de Windows.
//!
//! Invariants :
//! - **lecture seule** : registre et fichiers sont lus, jamais modifiés ; la
//!   fouille des dossiers est bornée (profondeur, nombre d'entrées) et ne
//!   suit pas les liens ;
//! - un outil détecté donne **un** élément `À vérifier` qui regroupe toutes
//!   ses traces ; un outil intégré à Windows reste informatif (`Ok`) ;
//! - une source illisible produit un avertissement, jamais une erreur.
//!
//! Ce qu'il ne fait PAS : désinstaller, arrêter un service, juger si l'outil
//! est utilisé en ce moment (connexions réseau), ni consulter Internet. Le
//! catalogue est embarqué provisoirement ; il sera fourni par la base de
//! réputation (VIG-60) via [`Catalogue`].

pub mod catalogue;
pub mod module;

pub use catalogue::{Catalogue, Outil};
pub use module::{ID_MODULE, ModuleAccesDistance, Reglages};
