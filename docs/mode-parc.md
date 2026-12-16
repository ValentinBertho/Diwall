# Mode aidant et mode parc (lot 3)

Diwall reste un exe local sans serveur. Le mode parc ne fait que déposer
des fichiers dans un dossier que vous choisissez et relire ces fichiers.
Personne d'autre que les personnes ayant accès à ce dossier ne voit les
rapports.

## Mode portable (clé USB)

1. Copiez `Diwall.exe` sur la clé.
2. Créez à côté un fichier vide nommé `diwall.portable`.
3. Lancez Diwall depuis la clé sur chaque PC.

Les données sont alors écrites sur la clé, dans `data\postes\<id>\` (un
sous-dossier par PC, `<id>` dérivé de `MachineGuid` par hachage, jamais du
nom du PC) ; les données de la WebView vont dans `data\webview\`. Rien n'est
écrit dans `%LOCALAPPDATA%`. En revenant sur un PC, Diwall retrouve ses
analyses précédentes et montre ce qui a changé.

Menu « … » → « Nom de ce poste… » : un nom libre (60 caractères au plus,
par exemple « PC de la comptabilité ») est enregistré dans le sous-dossier
du PC et repris dans les rapports et la vue parc.

Le rappel d'analyse n'est pas proposé en mode portable : la tâche planifiée
viserait un exe qui ne sera plus là une fois la clé retirée.

## Ouvrir un rapport reçu

Menu « … » → « Ouvrir un rapport… », ou glisser-déposer le fichier
(`.html` exporté ou `.json` déposé) sur la fenêtre. Le rapport s'affiche
dans les vues habituelles, en lecture seule, sous un bandeau « Rapport du
PC X, analysé le… ». Aucune action n'est proposée : rien ne concerne le PC
sur lequel vous le lisez. « Revenir à ce PC » ferme le rapport.

Un rapport n'est pas signé : son contenu peut avoir été modifié, ce que le
bandeau rappelle. Un fichier trop gros, invalide ou créé par une version
plus récente de Diwall est refusé entièrement.

## Vue parc

Menu « … » → « Vue parc ».

- **Dossier de rapports** : un dossier local, réseau, OneDrive ou SharePoint
  synchronisé. Diwall n'y écrit que le rapport de ce poste et, si vous le
  demandez, le référentiel commun ; il n'y supprime rien.
- **Ce poste** : « Déposer le rapport dans ce dossier après chaque
  analyse ». Le fichier `diwall-poste-<id>.json` est remplacé à chaque
  analyse (un seul fichier par poste, le dossier ne grossit pas). Le nom
  d'utilisateur, les profils et les comptes sont masqués par défaut ; les
  notes ne sont jamais déposées. Un dépôt raté (dossier débranché) est
  signalé en bas de la fenêtre, sans faire échouer l'analyse.
- **Postes** : nom, date de la dernière analyse, nombre d'éléments à
  vérifier et à retirer, alerte au-delà de 30 jours sans analyse. Un clic
  ouvre le rapport du poste. Deux PC clonés depuis la même image sans
  `sysprep` partagent un identifiant : la ligne est marquée « doublon » et
  le rapport le plus récent est affiché.
- **Synthèse** : « Enregistrer la synthèse » produit une page HTML sans
  script, lisible par un dirigeant non technicien ; ouvrez-la dans un
  navigateur et imprimez-la en PDF (« Microsoft Print to PDF »).

## Référentiel commun

`diwall-referentiel.json`, dans le dossier de rapports, liste des éléments
acceptés pour tous les postes et les outils d'accès à distance autorisés.

- **Publier** : « Publier mes éléments reconnus » remplace le référentiel
  par les éléments reconnus du poste (sans les notes), après une seconde
  confirmation. Un outil d'accès à distance reconnu devient un outil
  autorisé.
- **Appliquer** : sur chaque poste, le référentiel n'a aucun effet tant
  qu'il n'a pas été revu et confirmé (contenu, date, empreinte SHA-256).
  S'il change ensuite, il cesse de s'appliquer jusqu'à une nouvelle
  confirmation : quelqu'un qui peut écrire dans le dossier ne peut pas
  autoriser un outil sur tout le parc à l'insu des postes.
- **Limites** : seul un élément « À vérifier » peut être accepté. Un
  élément « À retirer » ne l'est jamais, et un élément modifié depuis son
  acceptation redevient « À vérifier ». Un outil d'accès à distance absent
  du référentiel reste « À vérifier ».

## Transparence et information des salariés

Quand le dépôt est activé, l'accueil du poste indique ce que le rapport
contient et où il est déposé. Diwall ne relève jamais l'historique de
navigation, le contenu des fichiers ni les mots de passe.

Relever l'état des postes des salariés est un traitement de données
personnelles : informez-les avant d'activer le dépôt. Modèle à adapter
(à faire relire si besoin par la personne chargée du RGPD) :

> **Information sur le contrôle de sécurité des postes de travail**
>
> Pour protéger le système d'information de [entreprise], le logiciel
> Diwall analyse votre poste [chaque mois / après chaque lancement].
>
> **Ce qui est relevé** : extensions de navigateur, programmes lancés au
> démarrage, outils d'accès à distance, programmes installés, services,
> comptes Windows du poste, état du pare-feu et des réglages de sécurité,
> ainsi que l'avis de Diwall sur chacun. Votre nom d'utilisateur et vos
> noms de profil sont masqués.
>
> **Ce qui n'est jamais relevé** : historique de navigation, contenu de vos
> fichiers, courriels, mots de passe.
>
> **Finalité** : repérer les logiciels indésirables et les réglages
> dangereux. Ces informations ne servent pas à évaluer votre travail.
>
> **Destinataire et conservation** : le rapport est déposé dans
> [dossier], accessible seulement à [personne ou prestataire]. Seul le
> dernier rapport de chaque poste est conservé. Diwall n'envoie rien à un
> serveur extérieur.
>
> **Base légale** : intérêt légitime de [entreprise] à assurer la sécurité
> de son système d'information.
>
> **Vos droits** : vous pouvez demander à consulter le rapport de votre
> poste ou poser toute question à [contact]. Vous pouvez aussi saisir la
> CNIL.
