//! Module « démarrage » de Diwall (VIG-20, VIG-21, VIG-22).
//!
//! Rôle : inventorier ce que Windows lance sans que l'utilisateur le demande
//! (clés `Run`/`RunOnce`, dossiers Démarrage, tâches planifiées non
//! Microsoft, `Winlogon`, débogueurs IFEO, `AppInit_DLLs`), en déduire le fichier réellement exécuté, sa signature et son
//! éditeur, et signaler ce qui mérite un coup d'œil (règles de suspicion).
//!
//! Invariants :
//! - **lecture seule** : aucune écriture dans le registre ni dans les
//!   fichiers ; la désactivation (VIG-23) n'est pas faite ici : on lit
//!   seulement son état ([`activation`]) ; l'écriture est dans la crate
//!   `ecriture` ;
//! - **aucun réseau** : la vérification de signature est injectée
//!   ([`noyau::Verificateur`]) et l'implémentation réelle n'interroge aucun
//!   serveur ;
//! - **robustesse** : registre ou fichier illisible, raccourci ou XML
//!   inattendu → avertissement, jamais d'erreur ni de panique ; les parseurs
//!   ([`lnk`], [`xml`], [`ligne_commande`]) sont couverts par proptest.
//!
//! Ce que la crate ne fait PAS : appeler Win32 (crate `systeme`), juger un
//! programme « à retirer » (il faut la base de réputation, VIG-60).

pub mod activation;
pub mod cles_sensibles;
pub mod ligne_commande;
pub mod lnk;
pub mod module;
pub mod planificateur;
pub mod regles;
pub mod relais;
pub mod taches;
pub mod xml;

pub use module::{ID_MODULE, ModuleDemarrage};
pub use planificateur::{SourceTaches, TacheEnregistree};
