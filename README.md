# Diwall

Outil de sécurité grand public pour Windows, livré en un seul exe portable,
sans installation ni droits administrateur. Il répond à une question :
« Qu'est-ce qui a changé sur mon PC, et est-ce que c'est normal ? »

État : bêta 0.1 (téléchargement : dépôt public
[Diwall-releases](https://github.com/ValentinBertho/Diwall-releases)). L'exe
analyse les extensions de navigateur, les programmes au démarrage, les
logiciels d'accès à distance, les réglages souvent détournés et la version
de Windows : voir [Fonctionnel](#fonctionnel). Il ne modifie rien sans votre accord et ne fait aucun appel
réseau, sauf à votre demande : la mise à jour de la base de réputation (un
`GET` HTTPS, désactivé par défaut), le lien vers cybermalveillance.gouv.fr du
guide « arnaque au faux support » et « Signaler une erreur » (formulaire
GitHub pré-rempli, relu avant ouverture, sans donnée personnelle : voir
[`docs/contestation.md`](docs/contestation.md)), ouverts dans votre
navigateur.

Rappel d'analyse (désactivé par défaut, menu « … › Rappel d'analyse… ») :
Diwall crée alors une tâche planifiée Windows à votre nom,
`\Diwall\Diwall – rappel d'analyse`, sans droits administrateur, qui le
relance une fois par mois ou par semaine. Si vous déplacez l'exe, la tâche
est corrigée au lancement suivant ; « Tout effacer » la supprime.

Pour un PC souvent éteint ou en veille, le rappel peut aussi partir à
l'ouverture de session ou au déverrouillage, si la dernière analyse a plus
de 7 jours. Diwall ne s'affiche alors que s'il y a un nouvel élément à
vérifier ou à retirer, ou si l'analyse a échoué ; sinon il se referme. À
activer dans chaque compte Windows du PC.

- Spec produit : [`spec-v1-outil-securite-windows.md`](spec-v1-outil-securite-windows.md)
- Règles techniques : [`CLAUDE.md`](CLAUDE.md), choix de pile : [`docs/adr/0001-stack.md`](docs/adr/0001-stack.md)
- Suivi des critères d'acceptation : [`docs/suivi-criteres.md`](docs/suivi-criteres.md)
- Licence : GPL-3.0-or-later, voir [Licence](#licence)
- Écarts et questions : [`docs/questions-ouvertes.md`](docs/questions-ouvertes.md)
- Évolutions prévues : [`docs/cahier-evolutions.md`](docs/cahier-evolutions.md), schéma du rapport partageable : [`docs/schema-rapport.md`](docs/schema-rapport.md)

## Fonctionnel

### Le principe

Diwall fait l'inventaire de ce qui peut agir sur le PC sans qu'on le voie, et
donne un verdict par élément :

| Verdict | Sens |
|---|---|
| **OK** | rien à signaler ; certains cas courants portent une explication (« À savoir ») |
| **À vérifier** | un signe mérite un coup d'œil ; la raison et la marche à suivre sont affichées |
| **À retirer** | élément reconnu comme dangereux (aujourd'hui : extension signalée malveillante par la base de réputation) |
| **Non évalué** | Diwall n'a pas pu conclure (fichier illisible, droits insuffisants…) |

La première analyse sert de référence. Les suivantes montrent ce qui a
changé : nouveau, modifié (attribut suivi qui change, ex. une extension qui
gagne une permission) ou disparu. Deux changements sont en plus « À
vérifier » tant qu'ils durent : un programme signé qui ne l'est plus (ou
dont la signature est devenue invalide), et un éditeur ou un auteur
d'extension qui change. L'analyse est locale, dure quelques
secondes, peut être annulée, et ne modifie rien.

### Ce qui est analysé

**Extensions de navigateur** (Chrome, Edge, Brave, Firefox, tous les profils ;
aussi les versions Beta, Dev et Canary de Chrome et d'Edge, Brave Beta et
Nightly, Vivaldi, Opera, Opera GX et Firefox du Microsoft Store)
- Identifiant, version, provenance (boutique officielle, installation
  manuelle, imposée par stratégie), état (activée ou non), permissions et
  sites accessibles, traduits en phrases (« Peut lire et modifier tous les
  sites que vous visitez »…).
- « À retirer » si la base de réputation la signale malveillante ;
  « À vérifier » si elle est signalée risquée, si elle vient d'ailleurs que
  la boutique avec un accès à tous les sites ou une permission sensible
  (proxy, dialogue avec un programme du PC…), ou si une stratégie l'impose
  avec un accès à tous les sites.
- « À vérifier » aussi si une extension déjà installée obtient l'accès à
  tous les sites ou une permission sensible depuis l'analyse précédente.

**Réglages des navigateurs** (par profil)
- Page d'accueil, ouverture au démarrage (pages choisies, reprise de la
  session…), moteur de recherche, sites autorisés à envoyer des
  notifications (Chrome, Edge, Brave). Les adresses sont gardées sans leur
  partie « ?… », qui porte souvent un identifiant.
- Un changement apparaît dans « Ce qui a changé ». « À vérifier » si une
  extension impose l'un de ces réglages ou la page Nouvel onglet, ou si un
  fichier `user.js` de Firefox force la page d'accueil ou le moteur vers un
  site.

**Raccourcis de navigateur** (Bureau, menu Démarrer, barre des tâches)
- Raccourcis qui lancent un navigateur, avec leur cible et leurs arguments,
  suivis dans « Ce qui a changé ».
- « À vérifier » pour : adresse de site ajoutée à la cible, option qui
  charge une extension, change le proxy ou ouvre le pilotage à distance
  (`--load-extension`, `--proxy-server`, `--remote-debugging-port`…),
  raccourci au nom d'un navigateur qui lance un script.

**Téléchargements**
- Fichiers `.exe` et `.msi` des 30 derniers jours du dossier
  Téléchargements (même déplacé vers OneDrive) : éditeur vérifié par la
  signature, date. L'adresse d'origine du fichier n'est pas lue.
- « À vérifier » pour un programme non signé ou à la signature invalide.

**Démarrage** (clés `Run` et `RunOnce` de l'utilisateur et de la machine,
dossiers Démarrage, tâches planifiées hors Microsoft, `Shell` et `Userinit` de
`Winlogon`, débogueurs `Image File Execution Options`, `AppInit_DLLs`)
- Commande lancée, fichier réel derrière les raccourcis et les
  interpréteurs, éditeur vérifié par la signature, état activé ou désactivé
  (comme le Gestionnaire des tâches), déclencheurs des tâches.
- « À vérifier » pour : programme non signé hors de Program Files et de
  Windows (dossiers personnels, `ProgramData`, dossier Public, autre disque),
  lancement depuis le dossier temporaire, script lancé par PowerShell,
  Windows Script Host ou mshta, nom imitant un composant de Windows.
- `Winlogon`, débogueurs et `AppInit_DLLs` : montrés seulement s'ils ne sont
  pas à leur valeur normale, avec les mêmes règles. Un programme lancé à la
  place d'un outil d'accessibilité est toujours « À vérifier ». Diwall ne
  propose pas de les modifier.
- Un programme que Diwall n'a pas su juger reste « Non évalué » et il est
  nommé dans le bilan, comme pour les services.

**Accès à distance** (AnyDesk, TeamViewer et une trentaine d'autres)
- Détectés installés, en service ou en copie portable (Téléchargements et
  Bureau, même déplacés dans OneDrive, et Temp), avec signature et démarrage
  automatique. Un service est reconnu à son nom, à son fichier ou au
  signataire de ce fichier. Les programmes en cours d'exécution ne sont pas lus.
- Toujours « À vérifier » : l'utilisateur répond « Je l'utilise » ou « Je ne
  le reconnais pas ». La seconde réponse ouvre le guide « arnaque au faux
  support » (couper Internet, désinstaller, changer les mots de passe depuis
  un autre appareil, prévenir la banque, cybermalveillance.gouv.fr).

**Programmes et services**
- Programmes installés, comme dans Paramètres > Applications installées
  (machine et utilisateur ; composants système et mises à jour écartés) :
  nom, éditeur déclaré, version, date d'installation.
- Services Windows, sauf ceux dont le programme est dans le dossier de
  Windows et signé par Microsoft (pour un service hébergé par `svchost`, la DLL chargée) : programme, éditeur
  vérifié par la signature, type de démarrage, compte d'exécution. Un service
  qui passe par `cmd`, `rundll32` ou PowerShell est toujours listé. Si Diwall
  n'identifie pas ce qu'il lance, le bilan ne dit pas « vous pouvez fermer
  Diwall ».
- Un nouveau programme ou service apparaît dans « Ce qui a changé » ; il n'est
  « À vérifier » qu'avec un signe concret : service non signé ou à la
  signature invalide, lancé depuis les dossiers personnels ou le dossier
  temporaire, nom imitant un composant de Windows, programme installé dans
  le dossier temporaire ou Téléchargements.

**Comptes Windows**
- Comptes de ce PC (actifs ou non, administrateurs ou non) et membres du
  groupe Administrateurs (comptes Microsoft, de domaine ou d'organisation).
- Un compte administrateur ajouté apparaît dans « Ce qui a changé ».
  « À vérifier » pour : compte Administrateur intégré actif, compte Invité
  actif, autre compte administrateur actif créé depuis moins de 30 jours
  (plus ancien : « À savoir »).
- Les noms des comptes sont masqués dans le rapport exporté.

**Réglages** (réglages qu'un logiciel indésirable détourne)
- Pare-feu Windows désactivé sur un profil réseau (domaine, privé,
  public) ; règles entrantes ajoutées par un programme, suivies dans
  « Ce qui a changé ». Une règle qui ouvre l'entrée d'un logiciel d'accès à
  distance est aussi relevée dans la section Accès à distance.
- Windows Defender coupé par stratégie ; exclusions de Defender (une
  exclusion très large, comme le disque entier, Temp ou `.exe`, est signalée à part).
- Serveur proxy ou script de configuration automatique.
- Serveurs DNS saisis à la main, hors box et résolveurs publics connus.
- Fichier `hosts` : redirections vers Internet, sites de sécurité bloqués
  (les listes anti-publicité sont acceptées).
- Certificats racine ajoutés (inspection des connexions chiffrées).
- Page d'accueil, moteur de recherche ou pages de démarrage imposés aux
  navigateurs.
- Stratégies de navigateur (« Géré par votre organisation ») : noms des
  règles imposées, sans leur valeur. « À vérifier » si le PC n'est géré par
  aucune organisation (domaine, Microsoft Entra, gestion des appareils).
- Chaque contrôle donne une ligne : « Réglage d'origine », « Modifié » ou
  « Non lu ».

**Version de Windows**
- Édition, version, build et date de fin des mises à jour de sécurité.
  « À vérifier » à 90 jours, à 30 jours et après l'échéance ; pour
  Windows 10 après octobre 2025, guide pour vérifier les mises à jour
  étendues (ESU, jusqu'au 12 octobre 2027), que Diwall ne sait pas
  détecter.

### Les écrans

- Bilan : une phrase de conclusion, trois points au plus à regarder
  d'abord, ce qui a changé (ou les ajouts des 30 derniers jours à la
  première analyse), « Demander à un proche » et les cas « À savoir »
  repliés.
- Ce qui a changé : nouveautés, modifications et disparitions depuis
  l'analyse précédente. « Comparer avec une autre date » permet de choisir
  n'importe quelle analyse conservée, ou d'en garder une comme point de
  comparaison (« après réinstallation ») : elle n'est alors jamais
  supprimée. Le nombre d'analyses conservées se règle au même endroit (24
  par défaut, de 5 à 100).
- Détail de l'analyse : répartition par statut et une tuile par partie
  (Extensions, Démarrage, Accès à distance, Programmes et services,
  Réglages, Système). Chaque partie est un tableau triable et filtrable,
  avec un volet de détail. En bas, ce qui a été lu : durée, modules,
  avertissements, révision de la liste des logiciels signalés et bouton de
  mise à jour.
- Mes décisions : les éléments reconnus et les modifications faites par
  Diwall à votre demande, avec leur annulation.
- Vue parc (menu « … », Réglages avancés) : dossier de rapports partagé,
  dépôt du rapport de ce PC, liste des postes, synthèse à imprimer,
  référentiel commun (voir « Mode aidant et mode parc »).

### Ce que l'utilisateur peut faire

- Répondre à la question du volet (« Connaissez-vous ce programme ? ») :
  - Oui, je l'utilise : l'élément n'est plus signalé, dans tous les profils
    où il se trouve, et redevient visible s'il change. Une note libre peut
    l'accompagner. « Mes décisions » liste ces éléments, permet de se les
    faire signaler à nouveau, et d'exporter ou d'importer la liste en JSON.
    Un import est montré avant d'être appliqué, et ne peut masquer qu'un
    élément à vérifier identique sur ce PC, jamais un élément à retirer.
  - Non : Diwall affiche quoi faire.
  - Je ne sais pas : Diwall prépare une page à envoyer à un proche.
- Corriger ou reporter une protection (Windows, antivirus, pare-feu) :
  « Me le rappeler plus tard » la signale de nouveau après 30 jours.
- Retirer une extension : Diwall ouvre le bon navigateur sur le bon
  profil, affiche les étapes jusqu'à la page des extensions, et l'analyse
  suivante confirme la disparition.
- Ouvrir le bon réglage de Windows (applications au démarrage,
  Planificateur de tâches, applications installées, Services, Windows
  Update, protection antivirus, proxy, connexions réseau), avec le chemin
  pas à pas. Les écrans viennent d'une liste fermée écrite dans le code. Le
  fichier hosts et les certificats n'en font pas partie : Diwall conseille
  de demander de l'aide. « C'est fait, vérifier » relit ensuite la seule
  partie concernée et affiche : retiré, corrigé, modifié ou toujours présent.
- Empêcher un programme de s'ouvrir avec Windows ou bloquer une extension :
  seules écritures sur le système, toujours revues puis annulables (détail
  ci-dessous).
- Demander à un proche (Bilan, Ce qui a changé ou volet) : une page HTML
  lisible dans n'importe quel navigateur, imprimable en PDF, qui demande un
  avis point par point et contient une réponse prête à copier. Le nom d'utilisateur et le nom du PC sont masqués par
  défaut. La page ne contient aucun script et embarque les données de
  l'analyse au format décrit dans
  [`docs/schema-rapport.md`](docs/schema-rapport.md). Diwall n'envoie rien :
  le fichier est enregistré là où l'utilisateur le choisit. Les notes des
  éléments reconnus y figurent si « Inclure mes notes » est coché.
- Signaler une erreur de verdict : formulaire public pré-rempli, relu
  avant ouverture, sans donnée personnelle
  ([`docs/contestation.md`](docs/contestation.md)).
- Tester l'accès administrateur : certaines lectures (exclusions de
  Defender, tâches de Windows et des autres comptes) et l'action « Bloquer »
  demandent l'élévation.
- Ouvrir un rapport reçu (menu « … » ou glisser-déposer d'un `.html`
  ou `.json`) : affiché en lecture seule sous un bandeau « Rapport du PC X,
  analysé le… ».
- Nommer ce PC (menu « … », Réglages avancés) : nom libre repris dans les rapports et
  la vue parc.
- Rappel d'analyse (mensuel, hebdomadaire ou discret), analyse au lancement,
  mise à jour de la base au lancement : préférences du menu « … ».
- Quelqu'un a pris la main sur mon PC : bouton présent sur tous les
  écrans, avec les étapes à suivre après une arnaque au faux support.
- Tout effacer : historique, approbations, préférences, retraits
  demandés, rappel et sa tâche planifiée, nom du poste, réglages du parc,
  identifiant de secours du poste.

### Mode aidant et mode parc

Sans serveur : les rapports sont des fichiers que vous déplacez ou qu'un
dossier partagé synchronise. Détail et modèle de note d'information des
salariés : [`docs/mode-parc.md`](docs/mode-parc.md).

- Portable : un fichier `diwall.portable` à côté de l'exe, et les
  données vont dans `data\` à côté de lui (un sous-dossier par PC). Le
  rappel n'est alors pas proposé.
- Vue parc : un poste dépose `diwall-poste-<id>.json` dans le dossier
  choisi après chaque analyse (masqué par défaut, sans les notes) ; la vue
  liste les postes, signale ceux sans analyse depuis 30 jours et produit
  une synthèse HTML à imprimer en PDF.
- Référentiel commun (`diwall-referentiel.json`) : éléments acceptés et
  outils d'accès à distance autorisés pour tous les postes, appliqué sur un
  poste seulement après confirmation de son empreinte ; jamais sur un
  élément « À retirer ».
- Transparence : tant que le dépôt est actif, l'accueil du poste dit ce
  qui est relevé et où va le rapport.

### Base de réputation

Liste signée (Ed25519) d'extensions signalées, de logiciels d'accès à
distance et des dates de fin de support de Windows. Une copie est embarquée
dans l'exe ; la mise à jour (un `GET` HTTPS sur le site de Diwall, sans
aucune donnée du PC) est faite sur demande ou au lancement si la préférence
est activée. Une base dont la signature est invalide est refusée. Détail :
[Base de réputation](#base-de-réputation).

### Ce que l'exe écrit

Sous `%LOCALAPPDATA%\Diwall\` : le journal technique (`journal\diwall.log`,
1 Mo maximum, sans donnée personnelle), l'historique des analyses
(`historique\scan-<horodatage>.json`, les 24 dernières par défaut, plus
les analyses épinglées listées dans `historique\epingles.json`, voir
`docs/adr/0002-historique.md`), les préférences (`preferences.json`), les
retraits d'extension demandés (`retraits.json`), les éléments que vous avez
reconnus (`approbations.json`), le nom donné au poste
(`poste-libelle.json`), les réglages du parc (`parc.json`), l'identifiant de secours du poste
(`poste.txt`, seulement si `MachineGuid` est illisible), les sauvegardes des actions sur le système
(`sauvegardes\action-<id>.json`) et les données de la WebView. Un fichier
illisible est mis de côté (`….illisible-<horodatage>`), jamais effacé.
« Tout effacer… », dans le menu de la barre d'outils, supprime l'historique
et les approbations, mais garde les sauvegardes (sans elles, les actions ne
pourraient plus être annulées). « Tout effacer » supprime aussi
`preferences.json`, `retraits.json`, `rappel.json`, `poste.txt`,
`poste-libelle.json`, `parc.json` et la tâche
de rappel. Les rapports exportés sont écrits là où vous les enregistrez ;
en mode parc, le rapport du poste (et le référentiel, si vous le publiez)
dans le dossier choisi. Rien à côté de l'exe hors mode portable, rien dans
les profils de navigateur. Le registre n'est modifié que par les actions
que vous confirmez (ci-dessous). La seule autre trace hors de ce dossier
est la tâche planifiée `\Diwall\Diwall – rappel d'analyse`, si vous
l'activez.

En mode portable, tout ce qui précède est écrit sur la clé, dans
`data\postes\<id>\` (données de la WebView dans `data\webview\`) ;
seul l'identifiant de secours éventuel reste dans
`%LOCALAPPDATA%\Diwall\`.

### Ne plus ouvrir un programme avec Windows, bloquer une extension

Deux actions modifient le système, toujours en trois temps : Diwall montre
ce qui va changer (clé, valeur, état actuel et nouvel état sous « Détails
techniques »), écrit seulement après confirmation, et peut tout annuler
depuis « Mes décisions ».

- Ne plus l'ouvrir avec Windows (volet d'une entrée de démarrage) : comme le
  Gestionnaire des tâches, Diwall marque l'entrée désactivée
  (`…\Explorer\StartupApproved`) sans la supprimer. Entrées de votre compte :
  sans droits administrateur ; entrées communes (HKLM, dossier Démarrage
  commun) : l'invite Windows s'affiche. Non proposé pour `RunOnce`, les
  stratégies et les tâches planifiées.
- Bloquer cette extension (Options avancées, Chrome, Edge, Brave) :
  ajoute l'identifiant à la liste de blocage du navigateur
  (`HKLM\SOFTWARE\Policies\…\ExtensionInstallBlocklist`), au premier
  numéro libre, sans toucher aux autres valeurs. Demande les droits
  administrateur. Le navigateur affichera « Géré par votre organisation »
  tant que le blocage existe.

Garde-fous : l'état actuel est sauvegardé avant toute écriture ; juste avant
d'écrire, Diwall le relit et n'écrit rien s'il a changé depuis la revue ;
seule une liste fermée de clés peut être écrite (crate `ecriture`) ;
l'annulation remet la valeur d'origine à l'identique. Si une liste de blocage
est vide après l'annulation, Diwall retire aussi la clé : vide, elle suffit
pour que le navigateur affiche « Géré par votre organisation ».

### Au lancement

S'il existe déjà une analyse, Diwall en lance une nouvelle dès l'ouverture
(annulable) et montre ce qui a changé. Au premier lancement, l'accueil
attend un clic sur « Analyser ». Préférence : menu « … » → « Analyser au
lancement ».

### Retirer une extension

Le volet de détail d'une extension affiche les étapes, propose de copier
l'adresse de la page des extensions et d'ouvrir le navigateur concerné (bon
profil pour Chrome, Edge et Brave). Chrome n'accepte pas qu'un autre
programme ouvre cette page : il affiche un nouvel onglet, d'où l'étape
« menu, puis Extensions ».
Pour les autres navigateurs, Diwall ne lance rien (une version Beta partage
l'exe de la version stable, qui ouvrirait le mauvais navigateur) : il
affiche les étapes et note la demande. L'analyse suivante confirme que
l'extension a disparu.

### Confidentialité

Diwall n'envoie aucune donnée. WebView2, le composant de Windows qui
affiche sa fenêtre, peut envoyer des données de diagnostic à Microsoft
selon les réglages de confidentialité de Windows. Voir
[`docs/politique-confidentialite.md`](docs/politique-confidentialite.md),
résumée dans l'application (lien « Confidentialité ») et publiée sur le
site. Seule connexion possible, à votre demande : la mise à jour de la
base de réputation (bouton dans « Détail de l'analyse », ou
« Mettre à jour la liste des logiciels signalés » dans les réglages avancés
du menu « … », désactivé par défaut).

## Construire l'exe (Windows)

Prérequis : [Rust](https://rustup.rs) (la version est fixée par
`rust-toolchain.toml`), Node 22+, Build Tools Visual Studio (MSVC) et le
runtime WebView2 (présent sur Windows 10 à jour et Windows 11).

```bash
npm ci
```

```bash
npm run tauri build -- --no-bundle
```

L'exe est produit dans `target\release\diwall.exe`. C'est le seul fichier à
distribuer : le front est embarqué et le loader WebView2 est lié en statique
(cible MSVC).

L'exe n'est pas encore signé : Windows SmartScreen peut afficher « Windows a
protégé votre ordinateur ». Cliquer sur « Informations complémentaires » puis
« Exécuter quand même ». La signature est prête dans la release mais
inactive : [`docs/signature-de-code.md`](docs/signature-de-code.md).

Sur certains Windows 11, le contrôle intelligent des applications (Smart App
Control) bloque l'exe sans proposer « Exécuter quand même ». Il n'y a pas
d'exception par programme ; ne pas conseiller de le désactiver pour Diwall.

## Publier une version

1. Mettre `version` à jour dans `package.json` (source unique) et ajouter la
   version aux notes (`site/www/versions.html`, `site/www/en/releases.html`),
   avec le marqueur d'empreinte `<code data-champ="sha256-vX.Y.Z">à venir</code>`.
   La fiche « Télécharger » et ce marqueur sont remplis par la release
   (`scripts/site/maj_telechargement.py`).
   Faire les essais de [`docs/essais-windows.md`](docs/essais-windows.md).
2. Pousser un tag `vX.Y.Z` identique. `.github/workflows/release.yml`
   rejoue toute la CI sur le commit du tag (rien n'est publié si elle
   échoue), compile l'exe sans cache, calcule `SHA256SUMS` et publie la release dans
   le dépôt public [`ValentinBertho/Diwall-releases`](https://github.com/ValentinBertho/Diwall-releases)
   (une release déjà publiée n'est jamais modifiée).

   Prérequis, une fois : un jeton GitHub à grain fin (*Settings → Developer
   settings → Fine-grained tokens*) limité au seul dépôt `Diwall-releases`,
   permission Contents : Read and write, enregistré comme secret
   `DIWALL_RELEASES_TOKEN` de l'environnement `release` de ce dépôt
   (*Settings → Environments → release*). Le renouveler avant son expiration.
   Ajouter aussi à cet environnement le secret `RAILWAY_TOKEN` (voir
   `docs/base-reputation.md`) pour que le site soit redéployé sans
   approbation.
3. La release inscrit la version dans `reputation/derniere-version.json`,
   puis lance `base-publication.yml` : la liste signée suivante l'annonce aux
   utilisateurs qui mettent leur liste à jour. Le site doit être redéployé
   avec cette liste (approbation Railway sans `RAILWAY_TOKEN`).
4. Suivre [`docs/faux-positifs-antivirus.md`](docs/faux-positifs-antivirus.md).

## Développer

```bash
npm run tauri dev
```

Sous Linux, l'interface tourne aussi (utile pour développer) ; le registre est
alors vide. En build de debug, la variable `DIWALL_RACINE_DEV` fait pointer
`%LOCALAPPDATA%` et `%APPDATA%` vers `<racine>/LocalAppData` et
`<racine>/AppData`, par exemple vers une copie de
`crates/extensions/tests/fixtures/poste`. Elle est ignorée dans l'exe livré.

Compilation croisée depuis Linux, pour contrôler la compilation et la taille
seulement :

```bash
npx tauri build --target x86_64-pc-windows-gnu --no-bundle
```

Attention : en cible gnu, l'exe dépend de `WebView2Loader.dll` et n'est donc
pas portable. La cible MSVC (`cargo-xwin`) exige de télécharger le SDK
Microsoft.

### Interface et maquette

Interface d'application Windows classique, dans l'esprit de Paramètres de
Windows 11 et de Sécurité Windows (conventions Fluent 2) :

- barre du haut : nom de l'application, état de la dernière analyse,
  boutons « Quelqu'un a pris la main sur mon PC » et « Analyser », menu
  d'options ;
- colonne de gauche à quatre entrées (Bilan, Ce qui a changé, Détail de
  l'analyse, Mes décisions), plus la vue parc si elle est configurée,
  repliée en rail d'icônes sous 1180 px de large ;
- bilan : une phrase, trois points au plus, ce qui a changé, puis les cas
  « À savoir » repliés ; pas de score ; quand tout va bien, un écran calme
  qui dit qu'on peut fermer Diwall ;
- parties : un tableau par groupe de statut (nom en gras, contexte en
  légende, étiquettes « Nouveau » et « Modifié »), recherche, filtres,
  navigation au clavier ; volet de détail à droite dans un ordre fixe :
  pourquoi c'est signalé, une question, que faire, les faits, puis les
  détails techniques repliés ;
- statuts lus par la forme et le mot avant la couleur : cercle coché (OK),
  point d'interrogation (À vérifier), octogone (À retirer), cercle en
  pointillés (Non évalué).

La direction visuelle et la spécification des composants sont dans
`docs/design/`.

Aucune police embarquée : l'exe utilise les polices du système (Segoe UI
Variable pour le texte et les titres, Cascadia Mono ou Consolas pour les
valeurs techniques). Une seule couleur d'accent (sarcelle, `#0b6a73` en
clair, `#5cc8d1` en sombre), thème clair ou sombre selon Windows, icônes
SVG dessinées dans le projet (`src/composants/icones/`).

Pour voir l'interface sans Windows ni Tauri, un faux pont Tauri
(`scripts/maquette/pont.js`, données fictives) sert `dist/` et photographie
chaque écran en clair et en sombre, en 1440×900 et 1100×720 (fenêtre ouverte par défaut en 1200×720) :

```bash
npm run build
```

```bash
node scripts/maquette/capture.mjs docs/captures/refonte 2
```

Segoe UI et Cascadia Mono n'existant pas sous Linux, le script leur
substitue Inter et JetBrains Mono s'ils sont installés ; le rendu réel sous
Windows est donc légèrement différent. Les captures de référence sont dans
`docs/captures/refonte/` (réduites à 256 couleurs pour limiter leur poids).

## Tests

```bash
cargo test --workspace
```

```bash
cargo clippy --workspace --all-targets -- -D warnings
```

```bash
cargo deny check
```

```bash
npm run typecheck
```

```bash
npm run test
```

Les tests ne lisent jamais les vrais profils : le module Extensions est testé
sur un faux poste (`crates/extensions/tests/fixtures/`, voir son README), avec
un registre simulé. Le module Démarrage l'est sur un poste construit par le
test lui-même (`crates/demarrage/tests/poste.rs` : raccourcis et tâches
générés, registre et signatures simulés). Pour chacun, un test vérifie que le
scan ne crée ni ne modifie aucun fichier.

## Base de réputation

La base (VIG-60) donne la réputation des extensions (malveillante → « À
retirer », risquée → « À vérifier »), le catalogue des outils d'accès à
distance et la table de cycle de vie de Windows. C'est un fichier JSON
unique, signé en Ed25519 (format et procédure :
`crates/reputation/donnees/README.md`) :

- une copie est embarquée dans l'exe ;
- une copie locale `%LOCALAPPDATA%\Diwall\reputation\base.json` est lue si
  elle existe ; elle n'est utilisée que si sa signature est valide et sa
  révision plus récente. Sinon Diwall garde la copie embarquée et l'indique
  dans « Détail de l'analyse », avec la révision et la date de la liste.

Mise à jour en ligne (VIG-61, `docs/adr/0003-mise-a-jour-base.md`) : à la
demande de l'utilisateur seulement, la crate `telechargement` fait un `GET`
HTTPS vers `site-production-33e8e394.up.railway.app/reputation/v1/base.json`
(rustls, certificat vérifié par Windows), vérifie la signature et la
révision, puis écrit la copie locale. C'est le seul code réseau de Diwall ;
`cargo deny` interdit tout client HTTP généraliste et réserve `rustls` à
cette crate. Test contre le vrai site (jamais en CI) :

```bash
DIWALL_TEST_RESEAU=1 cargo test -p telechargement -- --ignored
```

La base est signée par la clé de production `49b49cc2677ca711`, seule clé de
confiance (`crates/reputation/src/enveloppe.rs`, procédure de rotation en
commentaire). Sa clé privée ne va jamais dans le dépôt : elle n'existe
que dans le secret `DIWALL_CLE_BASE` et la sauvegarde du mainteneur.

Outil interne de publication (non livré avec l'exe, VIG-62) :

```bash
cargo run -p publier-base -- generer-cle <fichier-hors-du-depot>
```

```bash
cargo run -p publier-base -- signer --cle <fichier-hors-du-depot> crates/reputation/donnees/charge.json crates/reputation/donnees/base.json --copie site/www/reputation/v1/base.json
```

`--copie` met à jour la base publiée par le site, identique octet pour
octet à la copie embarquée.

```bash
cargo run -p publier-base -- verifier crates/reputation/donnees/base.json
```

## Sources de la base de réputation

Extensions signalées : rapports d'éditeurs de sécurité et presse spécialisée
(source citée par entrée), et données modifiées à partir de « Extension IOC
data from malext.io (malicious_extension_sentry) », sous licence
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)
(<https://github.com/toborrm9/malicious_extension_sentry>) : seuls les
identifiants sont repris, filtrés et fusionnés ; sur cette seule source, une
extension est « risquée », jamais « malveillante ». Détails :
[`docs/base-reputation.md`](docs/base-reputation.md).

## Site

Le site public (VIG-83) est dans `site/` : pages statiques fr/en
(`site/www/`), sans script ni ressource externe : accueil, guide complet
(`guide.html`, `en/guide.html`), cas d'usage (`cas-usage.html`,
`en/use-cases.html`), questions fréquentes (`questions.html`, `en/faq.html`),
notes de version, confidentialité, et la base publiée
(`site/www/reputation/v1/base.json`). Il est servi par Caddy
(`site/Dockerfile`, `site/Caddyfile` : image épinglée par empreinte, aucun
journal d'accès, en-têtes de sécurité) et déployé sur Railway (projet
« Diwall », service `site`, dossier racine `/site`, port 8080).

Le servir en local, avec Docker :

```bash
docker build -t diwall-site site
```

```bash
docker run --rm -p 8080:8080 diwall-site
```

Ou, sans Docker, avec un binaire `caddy` (2.10) :

```bash
cd site && sed 's#root \* /srv#root * www#' Caddyfile > /tmp/Caddyfile.local && caddy run --config /tmp/Caddyfile.local --adapter caddyfile
```

Puis ouvrir `http://localhost:8080`.

Les captures du site (`site/www/captures/`, WebP 1600×1000, clair et
sombre) viennent de la maquette, en une seule taille de 1280×800 :

```bash
npm run build
```

```bash
DIWALL_TAILLES=site node scripts/maquette/capture.mjs /tmp/captures-site 2
```

```bash
python3 scripts/site/captures.py /tmp/captures-site
```

Le dernier script (Pillow) convertit les plans utilisés par le site ; la
correspondance plan → image est dans `PLANS`. À chaque version : mettre à jour les
champs `data-champ="version"` et `data-champ="sha256"` des pages et une
entrée dans `versions.html` / `en/releases.html`.

## Architecture

```
crates/noyau        éléments normalisés, interface des modules, orchestrateur (VIG-3)
crates/systeme      registre en lecture, dossiers connus, élévation à la demande (VIG-4)
crates/ecriture     seules écritures hors du dossier de données : liste fermée de clés, plans, revue, écart, sauvegarde, annulation (VIG-23, VIG-15)
crates/store        E/S confinées au dossier de données, écriture atomique
crates/destinations  « Ouvrir le bon réglage » : écran Windows par élément (liste fermée), constat après manipulation (cahier 1.2)
crates/rapport_export  rapport partageable : structure, masquage, page HTML sans script, relecture (cahier 1.1)
crates/historique   historique des analyses (JSON), écarts, approbations (VIG-50, VIG-51, VIG-53)
crates/extensions   navigateurs, profils, extensions Chromium et Firefox, réglages des profils (VIG-10 à 12, lot 2)
crates/demarrage    clés Run/RunOnce, dossiers Démarrage, tâches planifiées, Winlogon, IFEO, AppInit_DLLs, règles de suspicion (VIG-20 à 22)
crates/reputation   base de réputation signée : format, signature, copie embarquée ou locale (VIG-60)
crates/rappel       rappel d'analyse (mensuel, hebdomadaire ou discret) : tâche planifiée de l'utilisateur, réparation si l'exe a bougé (VIG-70)
outils/publier-base outil interne : générer la clé, signer, vérifier la base (VIG-62)

crates/acces_distance  outils de prise de contrôle à distance : installés, services, copies portables (VIG-30)
crates/reglages        réglages modifiés : Defender, proxy, DNS, hosts, certificats racine, pages imposées
crates/logiciels       programmes installés et services, sauf ceux de Windows (cahier, lot 2)
crates/fichiers_bureau raccourcis de navigateur détournés, exécutables récents de Téléchargements (cahier, lot 2)
crates/comptes_locaux  comptes Windows et membres du groupe Administrateurs (cahier, lot 2)
crates/pare_feu        lecture du pare-feu : profils désactivés, règles autorisées (cahier, lot 2)
crates/parc            mode parc : dépôt et lecture des rapports d'un dossier partagé, référentiel commun (cahier, lot 3)
crates/telechargement  mise à jour en ligne de la base : un GET HTTPS, rustls, seul code réseau (VIG-61)
site                site statique et base publiée, servis par Caddy (VIG-83)
src-tauri           application Tauri : commandes, événements, journal (VIG-2)
src                 interface Vue, en français et en anglais (choix dans le menu)
```

## Mesures

Mesurées le 10/12/2026.

| Mesure | Valeur | Conditions |
|---|---|---|
| Taille de l'exe Windows (livrable) | 6,32 Mio (6 623 232 octets) | cible `x86_64-pc-windows-msvc`, job `windows` de la CI, release (`opt-level = "s"`, LTO, symboles retirés). N'importe que des DLL du système (CRT liée statiquement, loader WebView2 statique). Cible : < 15 Mo |
| Taille de l'exe Windows (gnu, contrôle) | 4,44 Mio (4 655 104 octets) | cible `x86_64-pc-windows-gnu` depuis Linux ; non portable (dépend de `WebView2Loader.dll`) |
| Effet du module Démarrage | + 88 Kio (4 744 704 octets en gnu) | aucune nouvelle crate (parseurs `.lnk` et XML écrits à la main) ; l'exe MSVC devrait passer d'environ 6,32 à 6,4 Mio, à confirmer par la CI |
| Effet de la vérification Ed25519 | + 18,5 Kio (gnu Windows), + 19,5 Kio (Linux) | `ed25519-compact` sans fonctionnalité par défaut (`opt_size`), aucune dépendance transitive ; mesuré le 11/12/2026 sur un programme témoin avec et sans vérification, même profil release. La base embarquée ajoute 8,6 Kio |
| Effet de la mise à jour en ligne (rustls, ring) | + 0,89 Mio (5 446 656 → 6 384 128 octets en gnu) | mesuré le 14/12/2026, même profil release ; client HTTP maison, aucune autre dépendance réseau |
| Taille de l'exe Linux | 4,62 Mio | même profil release |
| Durée du scan, faux poste de test | 1 à 4 ms | 3 navigateurs, 7 profils, 13 extensions |
| Durée du scan, poste synthétique | 27 ms (600 extensions), 83 ms (3 000 extensions) | `cargo run --release -p extensions --example mesure_scan -- 5 40` puis `-- 10 100`, conteneur Linux, cache disque chaud |
| Durée du scan, vrai PC | à mesurer | durée affichée par l'écran de résultat. Cible : < 30 s |

## Licence

Diwall est un logiciel libre, publié sous la licence GNU GPL version 3 ou
ultérieure (`GPL-3.0-or-later`, texte complet dans [`LICENSE`](LICENSE)).
Vous pouvez l'utiliser, l'étudier, le modifier et le redistribuer. Une
version modifiée et redistribuée doit l'être sous la même licence, avec son
code source. Diwall est fourni sans aucune garantie (articles 15 et 16 de
la licence).

Les dépendances (crates Rust, paquets npm) gardent leurs propres licences,
toutes compatibles (MIT, Apache-2.0, BSD…, contrôlées par `cargo deny`). Les
données de la base de réputation issues de malext.io restent sous CC BY 4.0,
avec le crédit indiqué dans [Sources de la base de réputation](#sources-de-la-base-de-réputation).

Versions officielles. La licence ne protège pas le nom, et une copie
modifiée peut circuler sous le nom « Diwall ». Les seules versions
officielles sont publiées dans
[`ValentinBertho/Diwall-releases`](https://github.com/ValentinBertho/Diwall-releases)
et annoncées sur le site, avec leur empreinte SHA-256 (voir
[Publier une version](#publier-une-version)). Pour un outil de sécurité,
vérifiez l'empreinte avant de lancer un exe obtenu ailleurs.
