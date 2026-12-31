# Suivi des critères d'acceptation (M0 et début de l'epic Extensions)

La spec n'est pas modifiée ; les cases sont cochées ici. Légende :
`[x]` fait et testé, `[~]` fait mais pas vérifié sur un vrai Windows, `[ ]` non fait.

## Epic VIG-E1 — Socle

### VIG-1 — Choisir la stack (ADR)
- [ ] Prototype « hello registre + tâches planifiées » dans au moins 2 stacks : non fait, la pile est imposée par `CLAUDE.md`
- [~] Taille de l'exe et temps de démarrage mesurés : taille mesurée (6,32 Mio, exe MSVC de la CI) ; démarrage non mesuré
- [x] ADR rédigé et validé : `docs/adr/0001-stack.md`

### VIG-2 — Squelette de l'exe portable
- [x] Un seul exe, aucun fichier à côté : exe brut, front embarqué, données sous `%LOCALAPPDATA%\Diwall` ; vérifié sur l'exe MSVC de la CI : `dumpbin /dependents` ne liste que des DLL du système (ni `vcruntime140.dll`, ni `WebView2Loader.dll`)
- [~] Démarre sans droits administrateur : manifeste `asInvoker` embarqué (vérifié dans l'exe gnu) ; lancement réel sous Windows non testé
- [x] Interface en français

### VIG-3 — Architecture modulaire des analyses
- [x] Chaque module renvoie une liste d'éléments normalisée (id, type, attributs, verdict)
- [x] Un module en erreur n'interrompt pas les autres (erreur et panique testées)
- [x] Journal technique local pour le support (`%LOCALAPPDATA%\Diwall\journal`)

### VIG-4 — Élévation à la demande
- [~] Demande d'élévation uniquement sur les actions qui l'exigent : mécanisme `runas` + liste fermée d'actions ; branché sur les écritures HKLM (VIG-23, VIG-15) ; non testé sous Windows
- [x] Texte expliquant pourquoi avant l'invite Windows (dialogue « Tester l'accès administrateur »)

## Epic VIG-E2 — Module Extensions

### VIG-10 — Détecter navigateurs et profils
- [x] Chrome, Edge, Brave, Firefox détectés
- [x] Tous les profils listés, avec leur nom d'affichage
- [x] Navigateur non installé : ignoré sans erreur

### VIG-11 — Inventorier les extensions Chromium
- [x] ID, nom, version, permissions et hôtes lus depuis `manifest.json`
- [x] État activé ou désactivé
- [x] Source : store, mode développeur ou stratégie (+ « externe »)
- [x] Noms localisés (`__MSG_…__`) résolus

### VIG-12 — Inventorier les extensions Firefox
- [x] Lecture de `extensions.json` pour chaque profil (fichier absent : profil sans extension, sans avertissement ; fichier corrompu : avertissement, profil conservé)
- [x] Mêmes attributs que pour Chromium : mêmes attributs suivis (version, permissions, hôtes déclarés et accordés, état, source) et mêmes informatifs, plus `signature` ; nom traduit (`locales`, puis `defaultLocale`) ; source via `installTelemetryInfo`, `sourceURI`, `location`, `signedState` et les stratégies (registre `ExtensionSettings` / `Extensions\Locked`, `distribution\policies.json`)

### VIG-13 — Verdict à partir de la réputation et des permissions
- [x] Extension signalée : `À retirer`, avec la source (motif `extSignalee`) ; la base de réputation (VIG-60) est branchée, testée sur fixture (`vig13_reputation_de_la_base`). En plus : extension « risquée » → au moins `À vérifier` (motif `extRisquee`). La base livrée ne contient encore aucune extension (aucun ID inventé)
- [x] Permissions larges + hors store : `À vérifier` (hors store = mode développeur, logiciel tiers, source inconnue, non signée sous Firefox ; aussi : imposée par stratégie + tous les sites)
- [x] Autres cas : `OK`
- [x] Explication en une phrase non technique (`motif.<code>.texte`, fr et en, avec étapes)

Tous ces critères sont vérifiés sur fixtures ; aucun n'a encore été confronté
à de vrais profils Windows.

### VIG-14 — Action « retirer » guidée
- [~] Ouvre le bon navigateur sur le bon profil ; Chrome n'affiche pas la page des extensions demandée mais un nouvel onglet, d'où l'étape « menu, Extensions » et l'adresse à copier : commande `ouvrir_page_extensions(cle)` ; navigateur, dossier de profil et ID repris du dernier rapport (seule la clé vient de l'interface), exe trouvé dans `App Paths` (HKCU puis HKLM), lancé sans shell avec `--profile-directory=<dossier>` et `chrome|edge|brave://extensions/?id=<id>` ; Firefox : `about:addons` (sans choix de profil). Arguments validés et testés ; lancement réel non testé sous Windows
- [x] Instructions pas à pas affichées à côté (Chromium et Firefox, fr et en), y compris quand le navigateur est introuvable
- [x] Vérification au scan suivant : demande enregistrée dans `%LOCALAPPDATA%\Diwall\retraits.json` ; l'analyse suivante confirme le retrait (module Extensions complet) ou affiche un rappel

### VIG-15 — Action « bloquer » par stratégie (avancée)
- [x] Écrit la stratégie de liste de blocage pour l'ID concerné (admin) : `HKLM\SOFTWARE\Policies\{Google\Chrome, Microsoft\Edge, BraveSoftware\Brave}\ExtensionInstallBlocklist`, une valeur `REG_SZ` ajoutée au premier numéro libre, aucune autre valeur touchée ; écrite par le processus élevé (action privilégiée `ecrire-registre`, jetons revalidés) ; ID validé (32 lettres a–p), joker `*` refusé. Testé sur registre en mémoire et, en CI, dans le vrai registre, directement et par l'exe (`crates/ecriture/tests/windows_reel.rs`). Firefox exclu de cette version (voir questions ouvertes)
- [x] Avertit de l'affichage « géré par votre organisation » (et de l'impossibilité de réinstaller) dans la revue, avant toute écriture
- [x] Réversible depuis l'historique : vue « Actions », « Annuler » supprime exactement la valeur ajoutée, après contrôle d'écart, et la clé si elle est vide (D16)

## Epic VIG-E5 — Version de Windows

### VIG-40 — Détecter version et support
- [~] Édition, `DisplayVersion`, build : lus dans `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion` (+ `UBR`, repli `ReleaseId` et `CurrentBuildNumber`) ; produit déduit du build (Windows 11 dès 22000). Testé sur registres simulés (10 22H2 Famille, 11 23H2 Pro, 11 Entreprise, LTSC 2021 et IoT, Server, 8.1, valeurs manquantes ou corrompues), pas sur un vrai Windows
- [x] Date de fin de support d'après la table de cycle de vie : `crates/version_windows/src/cycle-de-vie.json` (format 1, embarquée, remplaçable par la base de réputation) ; certaines dates sont « à vérifier » (voir `docs/questions-ouvertes.md`)
- [x] Alertes à J-90, J-30 et à l'échéance : `etat_support(fin, aujourdhui)` pure, date injectée ; verdict « À vérifier » avec motif `finSupportJ90`, `finSupportJ30` ou `supportExpire` (« À retirer » n'a pas de sens pour le système)

### VIG-41 — Étude : état ESU de Windows 10 (spike)
- [x] Méthode fiable identifiée, ou conclusion « non détectable » : `docs/etudes/vig-41-esu-windows10.md` — pas de méthode à la fois fiable et légère pour le grand public ; piste « UBR postérieur à la fin de support » à valider sur de vrais postes
- [x] Repli : guide pour vérifier soi-même (motif `esuAVerifier`, étapes fr/en affichées dans l'arbre, aucun lien ouvert automatiquement)

## Epic VIG-E6 — Historique et « Ce qui a changé »

### VIG-50 — Stocker l'historique des scans
- [x] Fichier dans `%LOCALAPPDATA%\Diwall\` (écart n° 5), versionné : un JSON par analyse sous `historique\`, champ `versionFormat` ; format choisi dans `docs/adr/0002-historique.md`
- [x] 24 scans conservés au minimum (réglage par défaut, purge testée)
- [x] Historique conservé quand une nouvelle version de l'exe est lancée : dossier indépendant de l'exe ; fixture de format 1 figée et relue par test

### VIG-51 — Calculer les écarts
- [x] Ajouts, suppressions, modifications des attributs suivis (version, permissions, hôtes, état, source ; détail gagné/perdu pour les permissions, EXT-07). Chemin non suivi pour les extensions et signature pas encore disponible : voir questions ouvertes
- [x] Éléments nouvellement signalés, même s'ils n'ont pas changé (verdict aggravé) ; testé, mais aucun verdict réel tant que VIG-13 n'existe pas

### VIG-52 — Écran « Depuis votre dernière analyse »
- [x] Nouveautés en tête, triées par gravité
- [x] Message explicite s'il n'y a aucun changement
- [x] Inventaire complet accessible mais replié

Vérifié par tests (Rust, Vitest) et captures de l'écran avec un faux pont
Tauri ; pas encore sur un vrai Windows. Scan automatique au lancement
(spec §6.2) non fait.

## Epic VIG-E3 — Démarrage et tâches planifiées

### VIG-20 — Inventorier les entrées de démarrage
- [~] Clés `Run` / `RunOnce` HKCU et HKLM (32 et 64 bits), dossiers Démarrage : les deux ruches, vues `WOW6432Node` comprises, plus la clé `Run` des stratégies d'Explorer ; dossiers Démarrage utilisateur et commun ; raccourcis `.lnk` résolus (parseur maison). Testé sur poste fictif, pas sur un vrai Windows
- [~] Chemin, éditeur, signature numérique : fichier réellement lancé (y compris la DLL chargée par `rundll32` et le script lancé par PowerShell ou Windows Script Host), signature `WinVerifyTrust` intégrée ou par catalogue, sans réseau ; éditeur = signataire, sinon `CompanyName` affiché comme « déclaré ». L'implémentation Windows compile (cibles gnu et MSVC) mais n'a jamais été exécutée

- [~] En plus : `Shell` et `Userinit` de `Winlogon`, débogueurs `Image File Execution Options` (64 et 32 bits) et `AppInit_DLLs`, en lecture seule (`crates/demarrage/tests/cles_sensibles.rs`). Un débogueur et un `Shell` d'essai sont lus dans le vrai registre d'une machine de la CI (`cles_sensibles_lues`) ; `Userinit` et `AppInit_DLLs` seulement dans un registre simulé

### VIG-21 — Inventorier les tâches planifiées non Microsoft
- [~] Tâches listées avec leur déclencheur et leur action : lecture des fichiers XML de `%SystemRoot%\System32\Tasks` (UTF-16), actions `Exec` et `ComHandler` (DLL retrouvée dans le registre, HKCU prioritaire). Sans droits administrateur, une partie des fichiers est illisible : ils sont comptés et signalés par un seul avertissement
- [~] Tâches Microsoft signées exclues : tâche sous `\Microsoft\` et tous ses fichiers signés par Microsoft ; une tâche rangée sous `\Microsoft\` mais pas signée Microsoft reste affichée

### VIG-22 — Règles de suspicion
- [x] Non signé hors de Program Files et de Windows, ou dans `%TEMP%` : trois règles (`nonSigneDossierUtilisateur`, `nonSigneHorsProgrammes`, `cheminTemporaire`, cette dernière même pour un programme signé, voir questions ouvertes)
- [x] Script lancé par PowerShell ou `wscript` : aussi `pwsh`, `cscript`, `mshta`, et les fichiers de script déposés tels quels
- [x] Nom imitant un composant Windows : nom exact hors du dossier de Windows, ou nom à une lettre près (chiffres pris pour des lettres compris)
- [x] Chaque règle a un message explicatif (fr et en, affiché sous l'élément)

Verdict : `À vérifier` dès qu'une règle se déclenche, `OK` si tout est signé
sans motif, `Non évalué` sinon ; jamais `À retirer` sans base de réputation.

### VIG-23 — Désactiver de façon réversible
- [x] Export de l'entrée avant modification : avant toute écriture, le plan complet (état exact « avant » de chaque valeur) est sauvegardé atomiquement dans `%LOCALAPPDATA%\Diwall\sauvegardes\action-<id>.json` ; sans dossier de données, aucune écriture n'est proposée
- [x] Restauration depuis l'historique : vue « Actions », « Annuler » applique le plan inverse (valeur remise à l'identique ou supprimée si elle n'existait pas), avec la même revue et le même contrôle d'écart
- [~] Mécanisme : comme le Gestionnaire des tâches, valeur binaire `StartupApproved\{Run, Run32, StartupFolder}` (`03` + FILETIME), l'entrée `Run` ou le raccourci ne sont jamais supprimés ; HKCU sans élévation, HKLM et dossier commun par le processus élevé. Format à confirmer sur un vrai poste (voir questions ouvertes). RunOnce, stratégies et tâches planifiées : non proposés
- [x] Garde-fous : revue de ce qui sera écrit (clé, valeur, avant → après) avec confirmation ; relecture juste avant l'écriture (écart → rien n'est écrit) ; liste fermée de clés (crate `ecriture`) ; tests uniquement sur registre en mémoire
- [x] L'état « désactivée » est lu (attribut suivi `etat`) : une entrée désactivée dans le Gestionnaire des tâches n'apparaît plus comme active

## Epic VIG-E7 — Base de réputation

### VIG-60 — Format et signature de la base
- [x] Format documenté et versionné : `crates/reputation/donnees/README.md` et `//!` de la crate ; enveloppe `enveloppe: 1`, charge `versionFormat: 1` + `revision` + `publieLe` ; sections `extensions` (chromium/firefox), `accesDistance`, `cycleDeVie`
- [x] Signature vérifiée avant usage ; base invalide rejetée : Ed25519 (`ed25519-compact`), clés de confiance embarquées ; base absente, illisible, corrompue, mal signée, de clé inconnue ou de format plus récent → copie embarquée et avertissement, jamais de plantage (tests + proptest)

### VIG-61 — Mise à jour en ligne et copie embarquée (`docs/adr/0003-mise-a-jour-base.md`, accepté ; crate `telechargement`)
- [x] Téléchargement simple, sans données envoyées : un `GET` HTTPS (`Host`, `User-Agent: Diwall`, `Accept`, `Connection: close`), à la demande (bouton, ou option au lancement décochée par défaut) ; signature, révision strictement supérieure, écriture atomique ; plafond 8 Mio, délai 15 s, annulable. Testé contre un serveur local (requête exacte, révision ancienne, signature invalide, trop gros, délai, annulation) et proptest sur le parseur
- [~] Téléchargement réel depuis le site Railway : test `#[ignore]` (`DIWALL_TEST_RESEAU=1`), à lancer une fois le site déployé ; TLS avec le magasin de Windows non exécuté sur un vrai poste
- [x] Repli sur la copie embarquée hors ligne : copie embarquée par défaut, copie locale retenue seulement si valide et de révision supérieure
- [x] Date de la base affichée : révision, date et origine dans « Détails de l'analyse »

### VIG-62 — Outil interne de publication (`outils/publier-base`)
- [~] Ajout d'un signalement avec sa source : par édition de `charge.json` ; la source est obligatoire et vérifiée par `signer` (même validation que l'application). Pas de commande dédiée
- [x] Génération et signature du fichier : `generer-cle` (ne réécrit jamais un fichier existant, 0600), `signer` (valide puis revérifie), `verifier`, `extraire`
- [~] Publication sur le CDN : `signer … --copie site/www/reputation/v1/base.json` écrit la copie publiée par le site (test de validité et de révision) ; mise en ligne par le déploiement du site, pas encore fait

## Epic VIG-E8 — Distribution (partiel)

### VIG-81 — Prévention des faux positifs antivirus
- [ ] Soumission de chaque version aux principaux éditeurs antivirus : procédure écrite (`docs/faux-positifs-antivirus.md`), à faire à la main à chaque release ; métadonnées VERSIONINFO de l'exe renseignées (vérifiées dans l'exe gnu) ; release reproductible sans cache avec `SHA256SUMS` (`.github/workflows/release.yml`)

### VIG-82 — Politique de confidentialité
- [x] Texte court en français, accessible depuis l'outil et le site : `docs/politique-confidentialite.md`, lien « Confidentialité » en pied de fenêtre (texte embarqué, sans réseau, fr et en) et `site/www/confidentialite.html` (+ `en/privacy.html`) ; section sur la mise à jour de la base

### VIG-83 — Site de téléchargement (`site/`)
- [x] Page de téléchargement avec empreinte SHA-256 : section « Télécharger » (version, taille, configuration, empreinte, vérification par `Get-FileHash`, levée de SmartScreen) ; version, taille et empreinte remplies par la release ; le lien pointe vers les releases du dépôt public `Diwall-releases` ; site déployé sur Railway
- [x] Notes de version : `versions.html` et `en/releases.html`
- [ ] (Option) page publique des extensions signalées : non faite, la base ne contient encore aucune extension
- Site statique fr/en, sans ressource externe ni script, CSP stricte ; Caddy épinglé par empreinte, sans journal d'accès, utilisateur sans privilège (`site/Dockerfile`, `site/Caddyfile`, configuration validée par `caddy validate` et servie localement)

## Epic VIG-E8 — Statistiques

### VIG-71 — Statistiques anonymes opt-in et VIG-72 — Tableau de bord de rétention
- [ ] Non implémentées, par décision : `CLAUDE.md` §1 (« pas de télémétrie, pas de backend ») prime sur la spec. Alternative sans télémétrie (compteurs de téléchargement côté hébergeur, sans identifiant) décrite dans `docs/questions-ouvertes.md`

## Epic VIG-E4 — Accès à distance

### VIG-30 — Détecter les outils d'accès à distance
- [~] Programmes installés : clés `Uninstall` HKLM (64 et 32 bits) et HKCU, `DisplayName` rapproché du catalogue (préfixe suivi d'une fin de mot), version, éditeur déclaré, dossier d'installation. Testé sur poste fictif ; l'énumération des sous-clés (`Registre::sous_cles`) compile pour Windows mais n'a pas été exécutée
- [~] Services : `HKLM\SYSTEM\CurrentControlSet\Services`, service reconnu à son nom, au nom de son fichier ou au signataire de ce fichier (30/12/2026)
- [x] Exécutables portables : Téléchargements, Bureau, `%TEMP%`, `%APPDATA%`, `%LOCALAPPDATA%` ; profondeur 3 et 20 000 entrées par dossier au plus, liens symboliques et jonctions jamais suivis ; signature vérifiée par le `Verificateur` existant
- [x] Démarrage automatique : service `Start=2` ou commande dans une clé `Run`/`RunOnce`
- [x] Verdict : `À vérifier` (motif `accesDistanceDetecte`) aggravé par `accesDistancePortable` (Téléchargements, Bureau, Temp), `accesDistanceNonSigne`, `accesDistanceEditeurInattendu`, `accesDistanceDemarrageAuto` ; outil intégré à Windows (Assistance rapide, Bureau à distance activé) : `OK`, informatif
- [x] Catalogue embarqué (32 outils) derrière un `Catalogue` injecté, remplaçable par la base de réputation (VIG-60)
- [x] Lecture seule vérifiée par empreinte de l'arborescence ; aucune entrée ne fait paniquer le module (proptest)

### VIG-31 — Que faire face à un outil d'accès à distance
- [x] « Je l'utilise » : approuve l'élément (VIG-53)
- [x] « Je ne le reconnais pas » : guide pas à pas « arnaque au faux support » (ne pas rappeler, débrancher Internet, désinstaller par Paramètres > Applications, mots de passe depuis un autre appareil, banque, signalement)
- [x] Lien vers cybermalveillance.gouv.fr ouvert par une commande Rust à liste blanche (énumération `LienExterne`) et `tauri-plugin-opener` appelé côté Rust : aucune permission ajoutée au front. Aucune suppression automatique
- [ ] Ouverture réelle du navigateur sous Windows non testée

## Epic VIG-E6 (suite)

### VIG-53 — Approuver un élément
- [x] « Je reconnais cet élément » sur tout élément `À vérifier`
- [x] Enregistré dans `%LOCALAPPDATA%\Diwall\approbations.json` (écriture atomique ; fichier illisible mis de côté et signalé ; format plus récent jamais réécrit) : clé + empreinte des attributs suivis
- [x] Un élément approuvé ne compte plus dans « À vérifier », les compteurs ni la vue d'ensemble ; il reste visible avec le statut « Approuvé » et réapparaît s'il change (testé en Rust et Vitest)
- [x] Approbation retirable depuis le volet de détail
- [x] Un élément `À retirer` n'est jamais masqué

### VIG-54 — Effacer l'historique
- [x] « Tout effacer… » dans le menu de la barre d'outils, avec dialogue de confirmation (bouton par défaut : Annuler)
- [x] Supprime l'historique, les approbations et les préférences du front, uniquement dans notre dossier de données ; refusé pendant une analyse ; l'état est rechargé
- [x] Supprime aussi la tâche de rappel (VIG-70), en premier : si le Planificateur refuse, rien n'est effacé (testé avec le faux planificateur)

### VIG-70 — Rappel mensuel optionnel
- [x] Désactivé par défaut (`rappel.json` absent = désactivé) ; activé uniquement depuis « Plus d'options › Rappel mensuel… », dialogue qui dit exactement ce qui sera créé
- [~] Tâche planifiée : `\Diwall\Rappel mensuel`, utilisateur courant, sans élévation (`LeastPrivilege`, `InteractiveToken`, aucun compte nommé), déclencheur mensuel (jour ≤ 28, `StartWhenAvailable`), créée par `schtasks /Create /XML` ; définition et logique testées avec un faux planificateur, création réelle à vérifier sur un vrai poste
- [~] Rappel discret (D13) : ouverture de session, déverrouillage et chaque jour ; décision testée (`discret.rs`), parcours complet sur Windows en CI (`scripts/exe/discret.ps1`) ; déverrouillage réel à vérifier sur un vrai poste
- [~] Notification : la tâche relance Diwall avec `--rappel`, qui ouvre la fenêtre, lance l'analyse et affiche le bandeau « Analyse mensuelle ». Pas de notification Windows (toast) séparée : voir questions ouvertes
- [~] Exe déplacé : au lancement suivant de l'exe, la tâche est recréée pour le nouvel emplacement et l'utilisateur est averti ; lancé depuis un dossier temporaire (archive ouverte), l'activation est refusée et la tâche n'est pas redirigée. Tant que l'exe déplacé n'est pas relancé, la tâche échoue sans bruit (pas de lien de repli possible sans exe)
- [x] Désactivation : supprime la tâche (nom exact) ; « Tout effacer » aussi

### VIG-63 — Contestation d'un signalement
- [~] Formulaire : « Signaler une erreur… » dans le volet de détail (verdict « À vérifier » ou « À retirer », extension ou outil d'accès à distance), dialogue « Voici ce qui sera transmis », puis modèle d'issue GitHub pré-rempli (`.github/ISSUE_TEMPLATE/contestation.yml`). Le dépôt est privé : formulaire pas encore public (questions ouvertes)
- [x] Aucune donnée personnelle : genre, identifiant public, codes de motif, révision de la base, version ; URL construite et revérifiée côté Rust (préfixe exact, paramètres en liste blanche), testée
- [x] Procédure de traitement documentée : `docs/contestation.md`
