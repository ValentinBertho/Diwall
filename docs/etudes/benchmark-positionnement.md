# Étude : benchmark et positionnement de Diwall

Statut : **proposition**, à trancher par le porteur du projet.
Date : 17/12/2026. Recherche documentaire seulement : aucun outil concurrent
n'a été installé ni essayé.

## Question

Les lots 1 à 3 du cahier sont livrés. Qu'est-ce qui rend Diwall unique
aujourd'hui, et quelles évolutions le rendraient difficile à remplacer, sans
renier ses principes (local, sans serveur, sans télémétrie, lecture seule par
défaut, écritures confirmées et annulables) ?

## 1. Carte des alternatives

| Famille | Exemples | Ce qu'ils font bien | Ce qu'ils ne font pas |
|---|---|---|---|
| Suites antivirus grand public | Norton, Avast, Bitdefender, Malwarebytes | Détection par signature, protection en temps réel, blocage de sites | Expliquer *ce qui a changé* et *pourquoi c'est là* ; compte et télémétrie obligatoires ; agent résident |
| Nettoyeurs ponctuels | Malwarebytes AdwCleaner, Microsoft Safety Scanner | Suppression d'adwares et de pirates de navigateur en un clic | Aucune mémoire entre deux passages, suppression peu transparente, pas de vue « avant/après » |
| Extension anti-arnaque | Malwarebytes Browser Guard (Search Reputation, Scam Guard Lite en 2026) | Prévention au moment de la navigation | Ne voit rien hors du navigateur (démarrage, accès à distance, comptes) |
| Outils experts | Sysinternals Autoruns, Farbar Recovery Scan Tool (FRST) | Exhaustivité ; FRST : journal envoyé à un bénévole qui rédige un script de correction | Illisibles pour un non-technicien ; comparaison et VirusTotal à combiner à la main (Autoruns) ; la correction FRST est un script sans revue ni annulation |
| Scanners d'extensions | CRXCheck, Extension Trust Scanner, ExtensionShield… (extensions Chrome) | Score de risque par extension | Un seul navigateur, score de permissions sans réputation ; certains envoient les identifiants d'extension à leur serveur |
| Outils de Microsoft | Sécurité Windows, PC Manager, « baseline protection » (annoncée pour 2027) | Gratuits, intégrés, centrés sur le durcissement du système (Secure Boot, VBS…) | Rien sur les extensions, l'accès à distance ou les changements suspects ; pas de rapport à partager |
| RMM pour TPE | Action1 (gratuit jusqu'à 200 postes), NinjaOne, Atera | Inventaire, correctifs, déploiement, prise en main | Agent résident, serveur dans le cloud, compte ; surdimensionné pour 3 à 20 postes ou pour aider un proche |
| Dispositifs publics français | Autodiagnostic ssi.economie.gouv.fr, MonAideCyber, test France Num, Cybermalveillance.gouv.fr | Questionnaires de maturité, mise en relation avec des prestataires, aide aux victimes | Aucun n'examine le PC lui-même |

## 2. Ce qui est déjà unique

1. **« Qu'est-ce qui a changé, et est-ce normal ? »** : un historique local
   des analyses, des comparaisons et une référence épinglée. Les nettoyeurs
   n'ont aucune mémoire, et Autoruns demande une comparaison manuelle.
2. **Une seule vue sur les vecteurs des arnaques grand public** : extensions
   de 4 familles de navigateurs, outils d'accès à distance, démarrage,
   réglages détournés, comptes, raccourcis. Les autres outils n'en couvrent
   qu'une partie.
3. **L'aidant sans prise en main** : un rapport HTML sans script, masqué par
   défaut, relu dans Diwall en lecture seule. FRST fait la même chose pour
   des experts, avec un journal brut.
4. **Le mode parc sans agent ni serveur** : un dossier partagé, un
   référentiel confirmé sur chaque poste, une note d'information RGPD.
   Aucun RMM ne fonctionne sans cloud.
5. **La confiance par construction** : exe portable, aucune télémétrie,
   écritures en liste fermée, revue puis annulation, sources ouvertes
   (GPL), base de réputation signée.

Il faut garder ces cinq points et les mettre en avant. Il ne faut **pas**
courir derrière les suites antivirus (signatures, temps réel) ni derrière la
« baseline protection » de Microsoft (durcissement du système) : Diwall y
perdrait sa légèreté et sa lisibilité.

## 3. Le créneau à occuper

Aucun outil trouvé ne sert la personne **pendant ou juste après une
arnaque**, ni son aidant, avec des preuves lisibles. Les conseils publiés
(Norton, McAfee, Bitdefender, NordVPN) se limitent à « débranchez le PC,
faites-le vérifier par un spécialiste, prévenez votre banque ». Personne ne
répond aux questions qui suivent :

- quelqu'un s'est-il connecté à mon PC, quand et combien de temps ?
- qu'est-ce qui a été installé ou modifié ce jour-là ?
- qu'est-ce que je dois changer maintenant, et dans quel ordre ?
- que puis-je fournir à ma banque, à la police ou à Cybermalveillance ?

Proposition de positionnement :

> **Diwall, le contrôle après coup** : il montre ce qui a changé sur le PC,
> qui s'y est connecté et quoi faire, sans rien envoyer, pour la personne
> et pour celle qui l'aide.

## 4. Idées qui rendraient Diwall unique (par ordre de valeur)

Chaque idée respecte les principes : lecture locale, aucun réseau, données
personnelles masquées, écritures seulement par la liste fermée.

### 4.1 Sessions d'accès à distance passées — « Qui s'est connecté ? »

AnyDesk, TeamViewer, RustDesk et d'autres tiennent des journaux locaux des
connexions entrantes : date, durée et identifiant distant. Diwall les lirait
et les afficherait : « Connexion entrante le 12/03 à 14:05, pendant 42 min,
depuis l'identifiant 123 456 789 ».

- C'est la preuve qui manque aux victimes, et elle complète le module Accès à
  distance (qui sait seulement que l'outil est présent).
- **À étudier** : emplacement et format de chaque journal (fichiers texte
  sous `%APPDATA%` et `%ProgramData%`), à décrire dans le catalogue des
  outils de la base de réputation ; tests sur fixtures.
- Une session **en cours** donnerait un bandeau rouge sur l'accueil :
  « Une prise en main à distance est en cours », avec un bouton qui ouvre
  « M'y emmener » pour la couper.

### 4.2 Chronologie — « Que s'est-il passé ce jour-là ? »

Une vue qui range tous les éléments par date d'apparition, à partir de
l'historique des analyses, de la date d'installation des extensions et des
programmes, de la date de création des tâches et des services, et des
sessions à distance (4.1). Elle regroupe ce qui est arrivé en même temps :
« 5 éléments installés entre 14:05 et 14:20 ». Un sélecteur de date
(« le jour de l'appel ») filtre la vue.

- Aucun outil grand public ne propose cette lecture ; Autoruns et FRST ne
  donnent que des listes.
- Le regroupement dans le temps révèle aussi les **paquets indésirables** :
  un programme installé avec son extension, sa tâche planifiée et son
  service.

### 4.3 Traces de commandes collées (ClickFix)

Les fausses vérifications « Je ne suis pas un robot » font coller une
commande dans Win+R ou dans un terminal. C'est l'attaque grand public la
plus répandue en 2025 et 2026. Deux traces locales existent :

- `HKCU\…\Explorer\RunMRU` : les dernières commandes tapées dans Win+R. Il
  n'a pas d'horodatage et peut être effacé ;
- l'historique PowerShell (PSReadLine, `ConsoleHost_history.txt`) : il
  couvre les variantes de 2026 qui passent par le terminal (Win+X, I).

Diwall signalerait seulement les motifs dangereux (téléchargement puis
exécution, `-enc`, `mshta`, `curl … | iex`), **sans afficher la commande en
entier**, car une commande collée peut contenir un mot de passe. Il
proposerait d'ouvrir le parcours 4.4.

- Les produits de sécurité pour entreprises (Elastic, ManageEngine)
  détectent ce motif ; aucun outil grand public ne l'explique.
- **À trancher** : lire l'historique PowerShell entre dans le principe
  « ne lit pas le contenu des fichiers ». Une lecture par motifs, sans
  stockage ni affichage du texte, reste défendable mais doit figurer
  dans la politique de confidentialité.

### 4.4 Parcours « Je pense avoir été arnaqué »

Un parcours guidé qui assemble 4.1 à 4.3 et l'existant :

1. couper la prise en main (accès à distance détecté → « M'y emmener ») ;
2. ce qui a changé depuis le jour indiqué (chronologie) ;
3. retirer ou désactiver, avec revue puis annulation ;
4. **reprendre ses comptes** : une liste fermée de liens officiels
   « Se déconnecter partout » et « Changer le mot de passe » (Google,
   Microsoft, Apple, Facebook, Amazon, impots.gouv, Ameli…), dans le bon
   ordre (messagerie d'abord). Changer le mot de passe ne coupe pas une
   session déjà volée, d'où la déconnexion de tous les appareils ;
5. prévenir la banque, signaler sur Cybermalveillance.gouv.fr et appeler le
   17Cyber (liens et numéros officiels, rien n'est envoyé).

### 4.5 Dossier de signalement

Un export HTML ou PDF « Dossier pour ma banque / ma plainte » : la
chronologie, les sessions à distance, les éléments retirés et les dates.
Il est horodaté et porte l'empreinte des analyses d'origine. Il reprend le
schéma du rapport (1.1) avec un modèle de page dédié.

- Aucun outil grand public ne produit ce document. Il donne une utilité
  concrète à l'historique local.

### 4.6 Plan d'aide à distance, sans prise en main

Une version sûre de la « fixlist » de FRST : l'aidant reçoit le rapport,
coche dans **son** Diwall les actions à faire (désactiver ce démarrage,
bloquer cette extension, ouvrir cette page), puis exporte un **plan**
(fichier JSON). La personne aidée l'ouvre : Diwall vérifie que chaque
élément est identique à ce que l'aidant a vu (comme pour l'import des
approbations), montre la revue habituelle et applique chaque action avec sa
sauvegarde et son annulation.

- L'aidant n'a besoin ni de prendre la main ni de demander d'installer
  AnyDesk, c'est-à-dire l'inverse du geste des escrocs. Le message est
  simple : « un vrai aidant n'a jamais besoin de prendre la main ».
- Seules les actions de la liste fermée sont possibles, jamais un script.

### 4.7 Garde-fou pendant l'appel

Un outil d'accès à distance qui vient d'apparaître, ou une session en cours
(4.1), affiche un avertissement en clair sur l'accueil : « Un conseiller
de Microsoft, de votre banque ou de la police ne vous demande jamais
d'installer ce logiciel ». Pour rester sans processus résident, cela ne
joue qu'au lancement de Diwall et avec le rappel.

### 4.8 Idées secondaires

- **Feu tricolore** sur l'accueil, avec une phrase (« Votre PC va bien »).
- **Origine des éléments** : « installée par le programme X » (préférences
  externes, même minute d'installation).
- **Mode « après réinstallation »** : épingler automatiquement la première
  analyse d'un Windows neuf comme référence.
- **Rapport lisible par le 17Cyber ou un prestataire ExpertCyber** : un
  champ « contexte » libre dans l'export.

## 5. Ce qu'il ne faut pas faire

- Détection par signature, protection en temps réel, agent résident : c'est
  le terrain des antivirus, et ce serait contraire aux principes.
- Score de risque par extension sans réputation : les scanners d'extensions
  le font déjà, et un score qui alarme pour rien va contre le principe
  n°4.
- Lire les mots de passe, cookies ou historiques pour « vérifier les fuites » :
  interdit par la spec. On guide vers les pages officielles à la place.
- Une prise en main à distance intégrée : elle détruirait le message de 4.6.

## 6. Proposition de lot 4 « après l'arnaque »

| Ordre | Contenu | Effort estimé | Réseau |
|---|---|---|---|
| 4.1 | Sessions d'accès à distance (journaux locaux) et bandeau de session en cours | moyen (formats à étudier) | aucun |
| 4.2 | Chronologie et regroupement dans le temps | moyen | aucun |
| 4.3 | Traces ClickFix (RunMRU, historique PowerShell par motifs) | faible à moyen | aucun |
| 4.4 | Parcours « Je pense avoir été arnaqué » et liste fermée de liens officiels | faible | aucun (liens ouverts par l'utilisateur) |
| 4.5 | Dossier de signalement | faible (réutilise l'export) | aucun |
| 4.6 | Plan d'aide à distance | moyen à élevé | aucun |

Avant de commencer : trancher 4.3 (lecture de l'historique PowerShell) et
vérifier sur de vrais postes le format des journaux de 4.1.

## Sources

- FRST, tutoriel et forum d'aide : [BleepingComputer](https://www.bleepingcomputer.com/forums/t/781976/frst-tutorial-how-to-use-farbar-recovery-scan-tool/)
- Autoruns, VirusTotal et comparaison : [SANS ISC](https://isc.sans.edu/diary/Autoruns+and+VirusTotal/19933), [Microsoft Learn](https://learn.microsoft.com/en-us/sysinternals/downloads/autoruns)
- Malwarebytes : [Browser Guard 2026](https://www.malwarebytes.com/blog/product/2026/09/new-browser-guard-features-add-protection-before-and-after-you-click), [AdwCleaner](https://www.malwarebytes.com/adwcleaner/)
- Scanners d'extensions : [Extension Trust Scanner](https://chromewebstore.google.com/detail/extension-trust-scanner/ejajgpeoemenhfkcpfkeimdgpcfeciob), [CRXCheck](https://chromewebstore.google.com/detail/egnncdipmaeoogjjbdadoccfaafkmpbi), [Akamai, outils de sécurité des extensions](https://www.akamai.com/resources/white-paper/best-extention-security-tools)
- Arnaques à l'assistance : [McAfee](https://www.mcafee.com/blogs/other-blogs/mcafee-labs/technical-support-scams-what-to-look-out-for/), [Bitdefender](https://www.bitdefender.com/consumer/support/answer/106621/), [AnyDesk](https://anydesk.com/en/abuse-prevention)
- ClickFix et RunMRU : [Elastic](https://www.elastic.co/docs/reference/security/prebuilt-rules/rules/windows/execution_windows_clickfix_runmru), [variantes 2026 hors RunMRU](https://www.trackr.live/?p=1192)
- Voleurs de données : [Bitwarden](https://bitwarden.com/resources/infostealer-malware-response/)
- Microsoft : [baseline protection](https://www.malwarebytes.com/blog/news/2026/11/new-windows-security-check-could-let-apps-block-access), [PC Manager](https://tech.yahoo.com/computing/articles/microsoft-pc-manager-worth-using-120305154.html)
- RMM pour TPE : [Atera, RMM gratuits](https://www.atera.com/fr/blog/free-rmm-software/), [comparatif NinjaOne et Atera](https://resources.rework.com/fr/tools/it-management/ninjaone-vs-atera)
- Dispositifs publics : [economie.gouv.fr](https://www.economie.gouv.fr/entreprises/gerer-son-entreprise-au-quotidien/assurer-sa-cybersecurite-et-la-protection-de-ses-donnees/cybersecurite-des-dispositifs-publics-gratuits), [MesServicesCyber](https://www.info.gouv.fr/actualite/messervicescyber-le-portail-pour-votre-securite-numerique)
