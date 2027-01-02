# Diwall – Cahier des charges des évolutions

16 déc. 2026 · @Valentin

> Document fourni par le porteur du projet, versionné tel quel. Les
> décisions prises depuis sa rédaction et les écarts relevés sont tenus en
> fin de document (« Décisions et écarts »), sans réécrire le texte
> d'origine, à l'exception du principe 2, reformulé par décision du
> 16/12/2026 (texte d'origine conservé en note).

## Contexte et principes

Diwall (v0.1.1 bêta) est une application Windows portable qui inventorie ce
qui a changé sur le PC depuis la dernière analyse et donne un verdict par
élément : OK, À vérifier ou À retirer. Ces évolutions renforcent l'usage par
un aidant ou un référent informatique, sans changer la nature de l'outil.

Principes non négociables, à respecter dans chaque fonctionnalité :

1. **Local d'abord** : aucune donnée ne quitte le PC sans une action
   explicite de l'utilisateur (export, dépôt dans un dossier qu'il choisit).
2. **Rien sans revue explicite, tout est annulable** : Diwall ne modifie
   rien de lui-même. Il explique et ouvre le bon écran Windows ; les rares
   actions qu'il sait faire (désactiver au démarrage, bloquer une extension)
   montrent exactement ce qui sera écrit, attendent la confirmation et
   s'annulent depuis la vue Actions.
   *Texte d'origine : « Lecture seule : Diwall ne modifie, ne supprime et ne
   désactive rien. Il explique et ouvre le bon écran Windows ;
   l'utilisateur agit. » Reformulé (décision D1).*
3. **Pas d'installation, pas de service** : un seul .exe, aucun service ni
   processus résident. Toute tâche planifiée est créée uniquement à la
   demande de l'utilisateur et se retire en un clic.
4. **Pas un antivirus** : pas de score alarmiste, pas de « nettoyage », pas
   de vente incitative.
5. Chaque verdict cite sa source et reste contestable.
6. **Lisible par un non-technicien** : chaque élément signalé a une
   explication en une phrase et une marche à suivre.

## Lots et priorités

Les lots se livrent dans l'ordre. Chaque lot doit laisser l'application
utilisable et publiable.

| Lot | Contenu | Objectif |
|---|---|---|
| 1 | Rapport partageable, bouton « M'y emmener » avec vérification, éléments acceptés et notes, comparaison avec n'importe quelle analyse | Rendre Diwall utile à l'aidant dès maintenant |
| 2 | Nouveaux contrôles : comptes Windows, services, programmes installés, pare-feu, notifications et moteur de recherche des navigateurs, politiques « Géré par votre organisation », raccourcis détournés | Couvrir les scénarios d'arnaque courants |
| 3 | Mode portable sur clé USB, ouverture d'un rapport externe, vue parc multi-postes, outils d'accès à distance autorisés, rappel optionnel | Préparer les offres aidant, TPE et prestataire |

## Lot 1 : fonctionnalités prioritaires

### 1.1 Rapport partageable

- Bouton « Exporter le rapport » sur la Vue d'ensemble et l'écran
  Changements.
- Formats : HTML autonome (un seul fichier, sans ressource externe) et PDF.
- Contenu : nom du PC, date de l'analyse, éléments à vérifier, changements
  depuis l'analyse choisie, explication et marche à suivre par élément.
- Option « Masquer le nom d'utilisateur et le nom du PC », cochée par
  défaut.
- L'utilisateur choisit l'emplacement d'enregistrement. Aucun envoi
  automatique.
- Le fichier contient aussi les données brutes en JSON, pour qu'un autre
  Diwall puisse le réouvrir (lot 3).

### 1.2 Bouton « M'y emmener » et vérification

- Pour chaque élément à vérifier ou à retirer, un bouton ouvre l'écran
  Windows ou navigateur concerné :
  - extension : page des extensions du bon navigateur et du bon profil ;
  - démarrage : Gestionnaire des tâches > Démarrage, ou Planificateur de
    tâches ;
  - programme : Paramètres > Applications ;
  - réglage de sécurité : la page Windows Sécurité correspondante.
- Après l'action, un bouton « J'ai fait la manipulation » relance une
  analyse ciblée sur cet élément et affiche : retiré, toujours présent ou
  modifié.
- Si l'écran ne peut pas être ouvert directement, afficher le chemin pas à
  pas.

### 1.3 Éléments acceptés et notes

- Action « Je connais cet élément » : l'élément passe en OK et ne remonte
  plus, sauf s'il change (version, éditeur, permissions, chemin).
- Champ de note libre par élément (ex. « installé par moi pour la box »).
- Liste des éléments acceptés consultable, avec possibilité d'annuler.
- Export et import de cette liste en JSON.

### 1.4 Comparaison avec n'importe quelle analyse

- Sur l'écran Changements, un sélecteur permet de comparer à n'importe
  quelle analyse conservée, pas seulement la précédente.
- Nombre d'analyses conservées réglable (par défaut : 20).
- Une analyse peut être épinglée comme référence (ex. « après
  réinstallation »).

## Lot 2 : détection étendue

Chaque nouveau contrôle s'intègre au modèle existant : catégorie, statut,
emplacement, détail, explication, marche à suivre et prise en compte dans
les changements.

| Contrôle | Ce qu'on relève | Signalé « À vérifier » quand… |
|---|---|---|
| Comptes Windows | Comptes locaux, membres du groupe Administrateurs | Un compte ou un administrateur apparaît |
| Services | Services non Microsoft, éditeur, signature | Un service apparaît, ou son binaire n'est pas signé |
| Programmes installés | Nom, éditeur, date d'installation | Un programme apparaît depuis la dernière analyse |
| Téléchargements | Fichiers .exe et .msi récents du dossier Téléchargements, éditeur, signature | Un exécutable non signé apparaît |
| Pare-feu Windows | État par profil, règles entrantes ajoutées | Pare-feu désactivé, ou règle entrante pour un outil d'accès à distance |
| Notifications des navigateurs | Sites autorisés à envoyer des notifications | Un site apparaît, ou un site connu pour les fausses alertes |
| Moteur de recherche et page d'accueil | Valeur par navigateur et par profil | La valeur change |
| Politiques de navigateur | Clés de politiques imposées (registre) | Une politique apparaît sur un PC non géré par une organisation |
| Raccourcis de navigateur | Cible et arguments des raccourcis du Bureau, du menu Démarrer et de la barre des tâches | Un argument ou une URL est ajouté |
| Signature des programmes | Signature des éléments déjà suivis | Un programme signé auparavant ne l'est plus, ou sa signature a expiré |
| Extensions | Éditeur, présence sur le store | L'éditeur change, ou l'extension a été retirée du store (selon la base de réputation) |

Les contrôles qui demandent des droits administrateur affichent « Non
vérifié (droits insuffisants) » au lieu d'échouer.

## Lot 3 : mode aidant et mode parc

Le même moteur sert la famille, la TPE et le prestataire. Seules la
consolidation des rapports et leur présentation changent. Aucun serveur
Diwall n'est utilisé : les rapports transitent par des fichiers que
l'utilisateur déplace lui-même.

### 3.1 Mode portable (clé USB)

- Si un fichier `diwall.portable` est présent à côté de l'exe, les données
  sont stockées dans un dossier `data/` à côté de l'exe, et non dans
  `%LOCALAPPDATA%`.
- Un sous-dossier par PC, identifié par un identifiant local stable et un
  nom modifiable.
- À l'ouverture, Diwall reconnaît le PC et compare avec ses analyses
  précédentes stockées sur la clé.

### 3.2 Ouvrir un rapport externe

- Menu « Ouvrir un rapport » : charge un rapport exporté (lot 1.1) et
  l'affiche dans l'interface en lecture seule, avec un bandeau « Rapport du
  PC X, analysé le… ».
- Glisser-déposer du fichier accepté.

### 3.3 Vue parc

- L'utilisateur choisit un dossier de rapports (local, réseau, OneDrive,
  SharePoint synchronisé).
- Option sur chaque poste : « Déposer le rapport dans ce dossier après
  chaque analyse ».
- La vue parc liste les postes : nom, date de la dernière analyse, nombre
  d'éléments à vérifier, alerte si aucune analyse depuis plus de 30 jours.
- Clic sur un poste : ouverture de son rapport (3.2).
- Export d'un rapport de synthèse mensuel en PDF, lisible par un dirigeant
  non technicien.

### 3.4 Référentiel commun

- Fichier JSON de référentiel partagé (dans le dossier de rapports) :
  éléments acceptés pour tous les postes et outils d'accès à distance
  autorisés.
- Un outil d'accès à distance absent du référentiel reste « À vérifier ».

### 3.5 Rappel optionnel

- Réglage « Me rappeler d'analyser ce PC » : mensuel ou hebdomadaire.
- Crée une tâche planifiée Windows qui ouvre Diwall. Aucun processus
  résident.
- Désactiver le réglage supprime la tâche. La tâche est visible et nommée
  clairement (« Diwall – rappel d'analyse »).

### 3.6 Transparence pour le salarié

- En mode parc, l'écran d'accueil du poste indique ce qui est relevé et où
  le rapport est déposé.
- Aucun historique de navigation, contenu de fichier ou mot de passe n'est
  relevé.

## Exigences techniques

- **Stack** : conserver la stack actuelle (exe unique basé sur WebView2).
  Pas de nouveau framework sans justification écrite.
- **Cible** : Windows 10 22H2 et Windows 11, x64. Fonctionne sans droits
  administrateur ; les contrôles qui en demandent sont marqués « Non
  vérifié ».
- **Réseau** : aucune connexion sortante, sauf la mise à jour de la base de
  réputation et la vérification de version, toutes deux déclenchées par un
  clic.
- **Données** : stockage dans `%LOCALAPPDATA%\Diwall` (ou `data/` en mode
  portable). Format versionné avec migration automatique depuis la v0.1.
  Bouton « Tout effacer » conservé.
- **Rapports** : schéma JSON documenté et versionné (`schemaVersion`), car
  il est partagé entre postes.
- **Performance** : analyse complète en moins de 5 secondes sur un PC
  courant ; taille de l'exe sous 20 Mo.
- **Langues** : français et anglais pour tous les nouveaux textes, via les
  fichiers de traduction existants.
- **Accessibilité** : navigation au clavier, contraste suffisant, libellés
  lisibles par un lecteur d'écran, taille de texte agrandissable.
- **Signature** : prévoir l'étape de signature de code dans le pipeline de
  build, et publier l'empreinte SHA-256 de chaque version comme
  aujourd'hui.

## Hors périmètre

- Suppression, désactivation ou modification automatique d'un élément.
- Agent, service Windows ou processus résident.
- Serveur, compte utilisateur ou tableau de bord en ligne Diwall.
- Télémétrie, statistiques d'usage, rapports de plantage automatiques.
- Détection de malwares par signature ou analyse comportementale.
- Prise en main à distance, déploiement de logiciels, gestion des
  correctifs.
- Version macOS ou Linux.

## Critères d'acceptation et consignes pour l'IA de dev

### Pour chaque fonctionnalité

- [ ] Elle respecte les six principes de la première section ; en cas de
  doute, s'arrêter et poser la question.
- [ ] Tests unitaires sur la collecte et sur le calcul des changements
  (nouveau, modifié, disparu).
- [ ] Fonctionne avec et sans droits administrateur.
- [ ] Textes en français et en anglais, avec explication et marche à suivre
  pour chaque nouvel élément signalé.
- [ ] Une analyse créée en v0.1 s'ouvre et se compare toujours
  correctement.
- [ ] Aucune requête réseau nouvelle (vérifiable dans le code et à
  l'exécution).
- [ ] Notes de version mises à jour.

### Consignes de travail

1. Travailler lot par lot, fonctionnalité par fonctionnalité, avec un commit
   par fonctionnalité.
2. Avant de coder, lire le code existant et réutiliser le modèle de
   données, les composants d'interface et le système de traduction en
   place.
3. Proposer le schéma JSON du rapport (1.1) avant de l'implémenter, car les
   lots 3.2 à 3.4 en dépendent.
4. Ne pas ajouter de dépendance qui fait des appels réseau ou qui augmente
   fortement la taille de l'exe.
5. Signaler toute fonctionnalité impossible à réaliser sans droits
   administrateur ou sans service, plutôt que de contourner le principe.

---

## Décisions et écarts

### Décisions

- **D1 (16/12/2026) — principe 2 reformulé.** Les actions déjà livrées
  (désactiver au démarrage, bloquer une extension : revue, confirmation,
  sauvegarde, annulation) sont conservées. Le principe devient « Rien sans
  revue explicite, tout est annulable ». La ligne « Suppression,
  désactivation ou modification automatique » du hors périmètre reste
  vraie : rien n'est automatique.
- **D2 (16/12/2026) — schéma du rapport.** Proposition rédigée dans
  [`schema-rapport.md`](schema-rapport.md), validé le 16/12/2026 avec les
  quatre décisions de son §8 ; export implémenté (1.1). Pas d'aperçu dans
  l'application : l'utilisateur ouvre le fichier enregistré.

- **D3 (16/12/2026) — « M'y emmener » (1.2).** Les écrans ouverts sont une
  liste fermée (crate `destinations`) ; « Démarrage » ouvre Paramètres >
  Applications > Démarrage (le Gestionnaire des tâches n'a pas d'option
  documentée pour ouvrir son onglet Démarrage, il est cité dans les étapes).
  Les pages imposées par stratégie et les copies portables d'outils d'accès
  à distance n'ont pas d'écran : étapes seulement. La vérification relit le
  seul module de l'élément, sans l'enregistrer dans l'historique ; la liste
  affichée est mise à jour à l'analyse suivante. Un élément absent n'est
  déclaré « retiré » que si le module a été relu sans avertissement.

- **D4 (16/12/2026) — éléments reconnus et notes (1.3).** « Je connais cet
  élément » reprend l'approbation existante (VIG-53) : seul un élément « À
  vérifier » peut être reconnu, jamais un élément « À retirer ». La note
  (500 caractères au plus) est gardée avec l'approbation, ainsi que le
  libellé et le genre pour afficher la liste hors analyse. Le fichier
  `approbations.json` reste au format 1 (champs facultatifs). L'export est
  un JSON `diwall.elementsReconnus` v1 ; l'import est revu avant d'être
  appliqué, et une clé déjà connue prend l'empreinte importée en gardant
  la note locale si l'import n'en a pas.

- **D5 (16/12/2026) — comparaison avec n'importe quelle analyse (1.4).**
  Nombre d'analyses conservées réglable de 5 à 100, **24 par défaut** et
  non 20 : la spec d'origine (HIS-03) en demande au moins 24, et passer à
  20 supprimerait des analyses chez les utilisateurs actuels. Une analyse
  épinglée n'est jamais purgée et ne compte pas dans ce nombre ; si le
  fichier des épingles est illisible, la purge est suspendue. La
  comparaison par défaut reste l'analyse précédente ; une analyse épinglée
  apparaît en tête du sélecteur. La référence choisie vaut jusqu'à
  l'analyse suivante et est reprise dans le rapport exporté (`comparaison`,
  `epinglee`).

- **D6 (16/12/2026) — nouveauté ≠ « À vérifier », découpage du lot 2.**
  Proposition retenue : un élément nouveau apparaît dans Changements
  (« Nouveau ») et ne devient « À vérifier » qu'avec un signe concret (non
  signé, emplacement suspect, administrateur ajouté…). Signaler chaque
  programme, service ou compte nouveau produirait une alerte à chaque
  installation normale (principe 4). Le lot 2 est livré en sous-lots, une
  PR chacun : 2.1 programmes installés et services ; 2.2 comptes Windows et
  pare-feu ; 2.3 navigateurs (notifications, moteur de recherche et page
  d'accueil, stratégies « Géré par votre organisation ») ; 2.4 raccourcis
  détournés et Téléchargements ; 2.5 signatures perdues ou expirées et
  éditeur d'extension changé.

  *2.1, programmes et services.* Programmes : clés `Uninstall` (machine 64
  et 32 bits, utilisateur), sans les composants système ni les mises à
  jour, comme Paramètres > Applications installées ; l'éditeur est suivi,
  pas la version (sinon chaque mise à jour remplirait Changements) ;
  « À vérifier » seulement s'il est installé dans le dossier temporaire ou
  Téléchargements, « Non évalué » sinon (rien n'est vérifié). Services :
  services Win32 dont le programme (ou la DLL d'un service `svchost`) est
  hors du dossier de Windows ; un composant de Windows n'est pas listé, et
  créer un service demande déjà les droits administrateur. « À vérifier »
  si le programme n'est pas signé ou si sa signature est invalide, ou selon
  les règles du démarrage (dossier personnel ou temporaire, imitation d'un
  nom de Windows) ; « OK » s'il est signé. Les applications du Store (MSIX)
  ne sont pas lues. Tout est lisible sans droits administrateur.

  *2.2, comptes et pare-feu.* Comptes : comptes locaux normaux
  (`NetUserEnum`) et membres du groupe Administrateurs, retrouvé par son
  SID bien connu (le nom du groupe dépend de la langue). Un compte est
  identifié par son RID (local) ou son SID (externe), jamais par son nom ;
  « administrateur » et « actif » sont suivis. « À vérifier » : compte
  Administrateur intégré (RID 500) actif, Invité (RID 501) actif, autre
  administrateur actif que la session en cours ; un compte externe
  (Microsoft, domaine, Entra) est « Non évalué ». Les noms sont des
  données personnelles : jamais journalisés, masqués à l'export (catégorie
  `comptes`). Pare-feu : contrôle de la section Réglages lu dans le
  registre (`FirewallPolicy`, la stratégie l'emportant sur le réglage
  local) : profil désactivé = « À vérifier » ; règles entrantes autorisées
  ajoutées (hors règles intégrées « @… » et programmes de Windows)
  suivies, sans alerte à elles seules. Le module Accès à distance relève en
  plus une règle entrante dont le programme est un outil du catalogue.
  Aucune API COM du pare-feu : le registre suffit et reste testable.

  *2.3, navigateurs.* Un élément « réglages du profil » par profil, rangé
  sous le profil : page d'accueil, ouverture au démarrage, pages au
  démarrage, moteur de recherche, sites autorisés à notifier, tous suivis
  (un changement va dans Changements, D6). Chromium : `Preferences` et
  `Secure Preferences` (déjà lus pour les extensions, une seule lecture).
  « À vérifier » si une extension active impose un réglage
  (`chrome_settings_overrides`, `chrome_url_overrides.newtab`, préférences
  contrôlées) ou, sous Firefox, si `extension-settings.json` en désigne une
  ou si `user.js` force la page ou le moteur vers un site web (un `user.js`
  de durcissement — page vide — n'est pas signalé). Adresses sans requête
  ni fragment. Écart : les notifications de Firefox (`permissions.sqlite`)
  et son moteur exact (`search.json.mozlz4`) ne sont pas lus, pour ne pas
  embarquer SQLite ni LZ4 ; le moteur affiché vient de
  `browser.urlbar.placeholderName`. Le signal « site connu pour les
  fausses alertes » attend une liste de sites dans la base de réputation.
  Stratégies « Géré par votre organisation » : contrôle de Réglages qui
  liste les noms des stratégies (Chrome, Edge, Brave, Firefox ; HKLM et
  HKCU), jamais leurs valeurs ; « À vérifier » seulement si le poste n'est
  ni joint à un domaine (stratégies de groupe appliquées), ni à Microsoft
  Entra, ni inscrit à une gestion des appareils.

  *2.4, raccourcis et Téléchargements.* Crate `fichiers_bureau`, deux
  modules. Raccourcis : `.lnk` du Bureau (utilisateur, déplacé ou non, et
  public), du menu Démarrer (utilisateur et commun, trois niveaux) et de la
  barre des tâches, lus avec le parseur de `demarrage`. Seuls ceux qui
  lancent un navigateur, ou en portent le nom, sont listés ; cible et
  arguments suivis. « À vérifier » : adresse dans les arguments, option
  dangereuse (`--load-extension`, `--proxy-server`,
  `--remote-debugging-port`…), raccourci au nom d'un navigateur qui lance
  un script ou une invite de commandes. Arguments affichés sans requête
  d'adresse. Téléchargements : `.exe` et `.msi` du dossier lui-même, de
  moins de 30 jours (réglable), signature et éditeur suivis ; « À
  vérifier » si non signé ou signature invalide, « OK » si signé, « Non
  évalué » si la signature n'a pas pu être lue. Le flux `Zone.Identifier`
  (adresse d'origine) n'est pas lu : il révèle l'historique de navigation.
  « M'y emmener » donne les étapes (propriétés du raccourci, dossier
  Téléchargements) sans ouvrir d'écran.

  *2.5, signatures et éditeurs.* Règles appliquées en comparant à
  l'analyse précédente, avant l'enregistrement (`historique::evolution`) :
  attribut `signature` passé de signé (`valide`, `signee`, `mozilla`) à
  `nonSigne`, `invalide` ou `absente` → motif `signaturePerdue` ; attribut
  `editeur` (signataire) ou `auteur` (nouvel attribut suivi des
  extensions : `author` du manifest Chromium, `creator` de Firefox) changé
  → `editeurChange`. Le motif est reporté tant que la situation dure, et
  aussi à la vérification ciblée ; reconnaître l'élément le fait taire. Une
  signature « expirée » n'est pas distinguée : sans horodatage elle devient
  invalide, ce qui déclenche la même règle. Le retrait du store reste en
  attente d'un critère fiable (voir plus bas). Correctif de l'écart : un
  attribut absent d'un côté où il n'était pas suivi (ajouté ou retiré par
  une mise à jour de Diwall) n'est plus compté comme une modification.

- **D7 (16/12/2026) — lot 3, mode aidant et mode parc.** Livré en une
  seule PR, détail d'usage dans [`mode-parc.md`](mode-parc.md).

  *3.1, portable.* `diwall.portable` à côté de l'exe : données dans
  `data/postes/<id>/` (`<id>` = identifiant du poste du schéma §4.2),
  WebView dans `data/webview/` ; un identifiant invalide ramène au dossier
  local. L'identifiant de secours (si `MachineGuid` est illisible) reste
  dans le dossier local du PC : sur la clé, il serait partagé par tous les
  PC sans `MachineGuid`. Nom modifiable : `poste-libelle.json` (60
  caractères, sans caractère de contrôle), repris dans `poste.libelle` des
  rapports. Le rappel n'est pas proposé en portable (la tâche viserait un
  exe absent une fois la clé retirée).

  *3.2, rapport externe.* Menu ou glisser-déposer ; le chemin déposé reste
  côté Rust (l'événement ne transporte rien), le front demande ensuite
  `ouvrir_rapport`. Affichage dans les vues existantes en lecture seule :
  ni action, ni reconnaissance, ni export, ni comparaison.

  *3.3, parc.* Un seul fichier par poste, `diwall-poste-<id>.json`, remplacé
  à chaque analyse (écart au nom daté du schéma §2 : le dossier ne grossit
  pas et la vue parc n'a qu'un fichier à lire par poste ; l'export manuel
  garde le nom daté). Dépôt masqué par défaut, sans les notes, jamais
  bloquant pour l'analyse. Lecture bornée (500 fichiers, 16 Mo chacun) ;
  doublons d'identifiant aux noms différents signalés. Synthèse : page HTML
  statique à imprimer en PDF, comme le rapport (pas de bibliothèque PDF).

  *3.4, référentiel.* `diwall-referentiel.json` (schéma
  `diwall.referentiel` v1) : empreintes d'éléments acceptés et identifiants
  d'outils autorisés. Appliqué seulement après confirmation locale de son
  empreinte SHA-256, retiré dès qu'il change ; n'agit que sur « À
  vérifier », jamais sur « À retirer ». Publication depuis les éléments
  reconnus d'un poste, sans les notes, après double confirmation.

  *3.5, rappel.* Mensuel ou hebdomadaire ; tâche renommée
  `\Diwall\Diwall – rappel d'analyse`. L'ancienne tâche (`Rappel mensuel`)
  est remplacée sans avis au lancement suivant (version de tâche 2).

  *3.6, transparence.* Carte sur l'accueil dès que le dépôt est actif : ce
  qui est relevé, ce qui ne l'est jamais, dossier de dépôt ; modèle de note
  d'information des salariés dans `mode-parc.md`.

- **D8 (17/12/2026) — refonte visuelle.** La passation de design (jetons,
  composants, maquettes de tous les écrans) est intégrée ; référence dans
  [`design/`](design/README.md). Les anciens noms de jetons restent des
  alias des nouveaux. Pas de score : la barre de répartition des statuts
  montre des comptes. Le rouge est réservé à « À retirer » et à « Tout
  effacer ». Textes proposés par le design repris, sauf la partie
  « rapport exporté » (le rapport HTML garde sa mise en page, à reprendre
  à part). Les trois questions ouvertes du design sont notées dans
  [`questions-ouvertes.md`](questions-ouvertes.md).
- **D9 (22/12/2026) — parcours pour non-spécialistes.** À la suite d'un
  audit du produit :
  - la navigation passe à quatre entrées (Bilan, Ce qui a changé, Détail de
    l'analyse, Mes décisions), plus la vue parc si elle est configurée ;
  - le bilan montre au plus trois points d'abord, classés par danger. Ce
    classement ne sert qu'à l'ordre et n'est jamais affiché comme une note ;
  - un même élément présent dans plusieurs profils compte une fois, et la
    réponse vaut pour tous ;
  - des cas courants (certificat d'un antivirus installé, second
    administrateur ancien, page Nouvel onglet d'une extension) passent en
    « À savoir » : visibles, avec leur raison, sans alerte ;
  - une protection coupée se corrige ou se reporte de 30 jours, elle ne se
    reconnaît plus ;
  - l'aide « Quelqu'un a pris la main sur mon PC » est accessible partout ;
  - Diwall ne propose plus d'ouvrir le fichier hosts ni les certificats :
    une erreur y coupe des sites, il renvoie vers la personne qui aide.
- **D10 (29/12/2026) — trois défauts corrigés.** « À retirer » ne
  s'affichait jamais, faute d'entrée malveillante dans la base : une source
  forte suffit désormais (22 extensions). Une extension de la boutique qui
  gagne l'accès à tous les sites ou une permission sensible passe « À
  vérifier », et le reste tant qu'elle garde ce droit. L'interface se choisit
  en français ou en anglais dans le menu ; sans choix, elle suit Windows
  (anglais si Windows n'est pas en français).
- **D11 (30/12/2026) — « OK » veut dire « vérifié ».** Une entrée de
  démarrage, une tâche ou un service qui passe par un relais (`cmd`,
  `msiexec`, `rundll32`, navigateur…) est jugé sur ce qui est réellement
  lancé (`crates/demarrage/src/relais.rs`). Si la cible n'a pas pu être
  lue : « Non évalué ». Une partie lue en partie seulement interdit la
  phrase « Rien d'inquiétant, vous pouvez fermer Diwall ». Par ailleurs :
  - `crates/acces_distance/src/catalogue.json` est la seule liste d'outils
    d'accès à distance ; la base signée en est tirée ;
  - une extension listée sans raison publiée le dit (`extSansRaison`) ;
  - Diwall ne signale plus les blocages qu'il a écrits lui-même ;
  - un téléchargement de plus de 30 jours n'est plus dit « supprimé » ;
  - le guide d'arnaque garde les preuves et analyse avant de désinstaller.

  Limite assumée : les relais de Windows ne sont pas tous connus. Une
  commande signée Microsoft est jugée sur sa signature si elle ne figure pas
  dans la liste des relais.

- **D12 (30/12/2026) — version 0.2.0.**
  - DLL : l'exe ne cherche les siennes que dans `System32`
    (`/DEPENDENTLOADFLAG` et `SetDefaultDllDirectories`). `advapi32` et
    `netapi32` ne sont chargées qu'au premier usage : elles en appellent
    d'autres que l'option de lien ne protège pas. La CI ouvre l'exe dans un
    dossier qui contient un faux fichier pour chaque DLL de Windows.
  - Rapports de plantage de WebView2 : gardés sur le PC. Si WebView2 refuse
    ce réglage, Diwall s'ouvre quand même et l'écrit dans le journal.
  - Un outil d'accès à distance renommé est reconnu à son signataire
    (`signataireSuffit` dans le catalogue), seulement pour les éditeurs dont
    c'est le seul métier. Au plus 200 signatures lues par analyse.
  - Version dépassée : annoncée par la liste signée, donc visible seulement
    après une mise à jour de cette liste. Diwall ne télécharge pas l'exe.
  - Taille du texte : 100, 125, 150 ou 200 %, au menu ou au clavier.
- **D13 (30/12/2026) — rappel discret, pour les PC souvent éteints.**
  - Troisième choix du rappel, désactivé par défaut. La tâche se déclenche à
    l'ouverture de session, au déverrouillage et chaque jour à 11 h (PC en
    veille sans mot de passe). Aucun programme ne reste en mémoire.
  - Une analyse par semaine au plus, quelle que soit la façon dont la
    précédente a été lancée. PC éteint pendant l'analyse : nouvel essai le
    lendemain.
  - La décision est prise avant de créer la fenêtre. Elle s'ouvre pour un
    nouvel élément à vérifier ou à retirer, un élément reconnu qui a changé,
    une première analyse, ou une analyse incomplète ou en échec. Un élément
    déjà signalé et simplement mis à jour ne l'ouvre pas.
  - Pas de réseau, même si la mise à jour de la liste au lancement est
    activée. Les retraits d'extension en attente ne sont confirmés qu'à une
    analyse visible.
  - Sans droits administrateur, Windows refuse ces déclencheurs s'ils valent
    pour tous les comptes et les accepte pour le compte courant (essayé avec
    un compte standard). La tâche porte donc le SID du compte : à activer
    dans chaque compte Windows.
- **D14 (30/12/2026) — verdicts du démarrage, des services et du bilan.**
  - Un programme non signé lancé au démarrage, hors de Program Files et de
    Windows, passe « À vérifier », où qu'il soit rangé.
  - Un service rangé sous `C:\Windows` n'est ignoré que s'il est signé par
    Microsoft, comme les tâches planifiées. Un fichier introuvable n'est donc
    pas ignoré : le service est listé « Non évalué ».
  - Une lecture refusée faute de droits n'interdit plus la phrase de fin. Ce
    qui n'a pas été lu est nommé juste en dessous. Une vraie lecture en
    échec garde la réserve, comme un refus dans le profil ou la ruche de
    l'utilisateur, qu'il peut toujours lire.
  - Un programme de démarrage ou un service actif resté « Non évalué » est
    nommé sous la phrase de fin, sans la changer. Une entrée désactivée ou dont
    le fichier n'existe plus ne lance rien : elle n'est pas nommée.
  - Un accès à distance qui démarre avec Windows passe devant tous les autres
    points « À vérifier », et il est à régler maintenant. Un fichier signé
    seulement présent (Téléchargements, Bureau) est à regarder sans urgence.
  - Un programme signé dont le nom est à une lettre d'un composant de Windows
    reste signalé, sans urgence. Le nom exact hors de Windows reste urgent.
- **D15 (31/12/2026) — tâches lues par le planificateur.** Quand Windows
  refuse le dossier des tâches, Diwall les demande au planificateur
  (`ITaskService`), en lecture seule et sans nouvelle dépendance. Un compte
  ordinaire y voit ses tâches et celles prévues pour tous. La phrase de fin
  est suivie de « Les tâches réservées à l'administrateur n'ont pas été
  lues ». Si le planificateur ne répond pas non plus, la réserve reste.
- **D16 (31/12/2026) — liste de blocage vide.** Annuler un blocage laissait
  une clé `ExtensionInstallBlocklist` vide. Mesuré avec Edge et Chrome : le
  navigateur la compte comme une règle et reste « Géré par votre
  organisation ». Diwall retire donc cette clé quand elle ne contient plus
  rien. C'est la seule suppression de clé permise. Limite : si la clé était
  déjà là, vide, avant le blocage, elle est retirée aussi.
- **D17 (31/12/2026) — publication après la CI.** `release.yml` rejoue toute
  la CI sur le commit du tag au lieu de chercher un résultat passé : un
  commit poussé par un workflow n'en a pas.
- **D18 (31/12/2026) — raison d'un signalement.** La base publie la raison
  donnée par la source, dans le champ facultatif `raison` et une liste fermée
  de huit valeurs. `versionFormat` reste à 1 : les versions déjà publiées
  ignorent le champ, et une valeur future est lue comme absente. Le verdict
  reste « À vérifier ». Ne plus signaler une extension classée logiciel
  malveillant ou espion demande une confirmation. « Policy Violation » et
  « Removal reason Unknown » ne sont pas des raisons : ces entrées gardent
  `sansRaison`.
- **D19 (31/12/2026) — `Winlogon`, débogueurs IFEO et `AppInit_DLLs`.** Lus
  par le module Démarrage, en lecture seule, avec les mêmes règles de
  signature et de dossier. Un `Shell` ou un `Userinit` normal (le fichier de
  Windows seul, signé par Microsoft) n'est pas montré. Le débogueur est jugé
  sur la commande que Windows lance vraiment, avec le nom du programme
  remplacé en argument. Diwall ne propose pas de modifier ces clés : une
  erreur dans `Winlogon` empêcherait d'ouvrir une session.
- **D20 (31/12/2026) — outils d'accessibilité remplacés.** Un débogueur posé
  sur `sethc`, `utilman`, `osk`, `magnify`, `narrator`, `displayswitch` ou
  `atbroker` est « À vérifier » quel que soit le programme lancé, même signé
  par Microsoft : l'écran de connexion ouvre ces outils avant le mot de passe.
  Le bilan le range dans « À régler maintenant ». Exception aux règles
  communes de D19.

- **D21 (02/01/2027) — aucun service passé sous silence, dangers mieux
  classés.** Suite à l'audit de la 0.4.0.
  - Seul un composant de Windows est écarté de la liste : son programme ou sa
    DLL, dans le dossier de Windows et signé par Microsoft. Étaient écartés à
    tort : une DLL tierce lancée par `rundll32`, un `svchost.exe` placé
    ailleurs, une `ServiceDll` illisible ou introuvable, une commande sans
    chemin complet (`cmd /c …`, `%COMSPEC%`), un outil de Windows lancé par
    `cmd`, une fausse instance « par utilisateur ».
  - Un `svchost.exe` hors de `System32` et `SysWOW64` est « À vérifier » et à
    régler maintenant, même signé.
  - Un service actif dont le lancement n'est pas identifié interdit « vous
    pouvez fermer Diwall » : la phrase devient « Rien d'inquiétant dans ce qui
    a été lu ». Exception à D14, pour les services seulement.
  - Une clé de service refusée est signalée au lieu d'être ignorée.
  - Une extension que sa source classe logiciel malveillant ou espion est à
    régler maintenant, et la marche à suivre est de la retirer. Son verdict
    reste « À vérifier » (D18). Les autres raisons restent sans urgence.
  - Chaque motif qui alerte a un rang ; un test échoue si l'un est oublié.

### Écarts et points à trancher (propositions)
- **Référentiel commun (3.4).** Tranché (D7) : confirmation locale de
  l'empreinte, jamais d'effet sur « À retirer ». Le référentiel n'est pas
  signé ; une signature demanderait une clé privée à gérer par l'aidant.
- **Mode parc et salariés (3.3, 3.6).** Tranché (D7) : texte d'information
  type dans `docs/mode-parc.md`.
- **PDF (1.1).** Tauri ne génère pas de PDF ; une bibliothèque PDF
  alourdirait l'exe. Proposition : le PDF s'obtient en imprimant le rapport
  HTML (imprimante « Microsoft Print to PDF »), avec une feuille de style
  d'impression soignée.
- **Mode portable (3.1).** Écart assumé à `CLAUDE.md` §4 (dossier de données
  résolu par l'application) ; l'identifiant du poste est dérivé de
  `MachineGuid` par hachage, jamais du nom du PC (D7).
- **Lecture de SQLite (lot 2).** Les notifications de Firefox et le moteur
  de recherche de Chrome sont dans des bases SQLite : `rusqlite` (embarqué,
  environ 1 Mo) serait nécessaire, dans la limite de 20 Mo. Lot 2.3 : le
  moteur de Chrome est lu dans `Secure Preferences`, sans SQLite ; reste
  à trancher pour les notifications de Firefox.
- **Retrait du store (lot 2, extensions).** Dépend d'un critère fiable de
  retrait, en cours d'étude (diagnostic des titres de page de la collecte
  hebdomadaire).
- **Vérification de version.** Tranché (D12) : pas de requête nouvelle, le
  numéro de version voyage dans la liste signée. La mise à jour automatique
  de l'exe reste à trancher.
