//! Erreur renvoyée au front : un code stable (traduit côté interface) et un
//! détail technique sans donnée personnelle.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum CodeErreur {
    AnalyseEnCours,
    /// Aucune analyse en mémoire : relancer une analyse.
    AucuneAnalyse,
    /// L'élément n'est pas (ou plus) dans le dernier rapport, ou n'est pas
    /// une extension là où une extension est attendue.
    ElementInconnu,
    /// Exe du navigateur introuvable : l'interface affiche la marche à suivre.
    NavigateurIntrouvable,
    /// Seul un élément « À vérifier » peut être approuvé.
    NonApprouvable,
    /// Fichier enregistré par une version plus récente de Diwall : il n'est
    /// pas réécrit.
    FormatPlusRecent,
    /// Dossier de données introuvable.
    DonneesIndisponibles,
    /// Rappel mensuel indisponible (hors Windows).
    RappelIndisponible,
    /// Le Planificateur de tâches a refusé l'opération.
    Planificateur,
    /// L'exe tourne depuis un dossier temporaire (archive ouverte) : une
    /// tâche planifiée ne peut pas le viser durablement.
    EmplacementTemporaire,
    /// L'élément n'a pas de verdict à contester ou pas d'identifiant public.
    NonContestable,
    /// L'état du système n'est plus celui montré dans la revue : rien n'a
    /// été écrit (VIG-23, VIG-15).
    Ecart,
    /// L'effet demandé est déjà en place (entrée déjà désactivée, extension
    /// déjà bloquée).
    DejaFait,
    /// Action non proposée pour cet élément (RunOnce, stratégie, tâche
    /// planifiée, extension Firefox…).
    NonPrisEnCharge,
    /// L'utilisateur a refusé l'invite Windows (UAC) : rien n'a été écrit.
    ElevationRefusee,
    /// Échec d'écriture du registre ; rien n'a été modifié.
    EcritureEchouee,
    /// Échec au milieu d'une écriture dont le retour arrière n'a pas abouti :
    /// la sauvegarde est gardée pour permettre l'annulation.
    EtatIncertain,
    /// Action introuvable dans les sauvegardes.
    ActionInconnue,
    /// Une mise à jour de la base est déjà en cours.
    MiseAJourEnCours,
    /// Serveur de la base injoignable (hors ligne, pare-feu, DNS).
    Reseau,
    /// Délai dépassé.
    Delai,
    /// Certificat du serveur refusé par Windows.
    Certificat,
    /// Fichier reçu refusé (réponse illisible, signature, format) : rien n'a
    /// été écrit.
    BaseRefusee,
    /// Opération annulée par l'utilisateur.
    Annulee,
    /// Rapport : page refusée (contrôle de l'enveloppe) ou préparation
    /// introuvable (analyse relancée entre l'aperçu et l'enregistrement).
    RapportRefuse,
    /// Le fichier choisi n'a pas pu être écrit.
    EnregistrementEchoue,
    /// L'écran Windows n'a pas pu être ouvert (le front affiche alors le
    /// chemin pas à pas).
    OuvertureImpossible,
    /// Note trop longue (500 caractères au plus).
    NoteTropLongue,
    /// Note sur un élément qui n'est pas reconnu.
    NonApprouve,
    /// Fichier importé refusé (pas une liste Diwall, trop grand, illisible).
    ImportRefuse,
    /// Liste importée d'une version plus récente de Diwall.
    ImportPlusRecent,
    /// Analyse conservée introuvable ou illisible (cahier 1.4).
    AnalyseIntrouvable,
    /// Libellé d'épingle vide, trop long ou invalide.
    LibelleInvalide,
    /// Nombre maximal d'analyses épinglées atteint.
    TropDEpingles,
    /// Fichier des épingles illisible ou d'une version plus récente.
    EpinglesIndisponibles,
    /// Rapport ouvert refusé : pas un rapport Diwall, trop grand ou
    /// invalide (cahier 3.2).
    RapportIllisible,
    /// Rapport créé par une version plus récente de Diwall.
    RapportPlusRecent,
    /// Dossier de rapports du parc absent, introuvable ou non accessible
    /// en écriture (3.3).
    DossierParcIndisponible,
    /// Référentiel commun absent, illisible ou d'une version plus récente
    /// (3.4).
    ReferentielIllisible,
    Interne,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ErreurCommande {
    pub code: CodeErreur,
    pub detail: String,
}

impl ErreurCommande {
    pub fn new(code: CodeErreur, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}
