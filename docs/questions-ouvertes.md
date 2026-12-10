# Questions ouvertes et écarts

Écarts entre `CLAUDE.md` (gabarit générique) et la spec v1, et points à
trancher. La spec n'est pas modifiée ; ce fichier fait le lien.

## Écarts tranchés (validés le 10/12/2026)

| # | Sujet | `CLAUDE.md` | Spec | Décision |
|---|---|---|---|---|
| 1 | Distribution | Installeurs NSIS/dmg/AppImage, 5 cibles | Exe portable, Windows x64 | Exe brut `tauri build --no-bundle`, Windows x64 seul |
| 2 | Mises à jour | `tauri-plugin-updater` | Portable | Pas d'updater |
| 3 | `unsafe` | Interdit sauf `secrets` | VIG-4 exige des appels Win32 | Exception limitée à `crates/systeme` |
| 4 | Langues | fr + en obligatoires | fr seul en v1 | `en.json` maintenu en parité (test) |
| 5 | Dossier de données | `%LOCALAPPDATA%\<identifiant>` | `%LOCALAPPDATA%\Vigie\` | `%LOCALAPPDATA%\Diwall\`, identifiant `fr.diwall.app` |
| 6 | Interface | WebView2 | Portable, sans admin | WebView2 requis ; message clair s'il manque |
| 7 | Verdict | — | 3 verdicts | 4ᵉ valeur `NonEvalue` tant que VIG-13 n'est pas fait |
| 8 | Source d'extension | — | store / développeur / stratégie | + `externe` (logiciel tiers), extensions internes exclues |
| 9 | Hôtes | — | « permissions réelles » | Hôtes déclarés (manifest) **et** accordés (Preferences) |
| 10 | Navigateur installé | — | VIG-10 | Détecté par son dossier de données ; « installé » d'après `App Paths` |
| 11 | VIG-1 | Pile fixée | Prototype dans 2 piles | ADR de consignation ; critère non coché |
| 12 | VIG-4 sans action | — | « Mécanisme seulement » | Action `Diagnostic` en lecture seule |
| 13 | Branches | — | `feat/vig-e*` | Branches locales ; push sur accord |

## Questions encore ouvertes

- **Tests sur données réelles** : `CLAUDE.md` §11 autorise des tests
  `#[ignore]` sur données réelles ; la consigne de session l'interdit. Aucun
  n'a été écrit. À rediscuter pour mesurer le scan sur un vrai poste.
- **Navigateurs hors liste** : Chrome Beta/Dev/Canary, Edge Beta/Dev/Canary,
  Firefox installé depuis le Microsoft Store (profils sous
  `%LOCALAPPDATA%\Packages\Mozilla.Firefox_*\LocalCache\Roaming\…`), Opera et
  Vivaldi ne sont pas encore détectés.
- **Préférences protégées** : Chrome peut déplacer l'état des extensions entre
  `Preferences` et `Secure Preferences` selon la version ; on lit les deux et
  on fusionne (Secure Preferences prioritaire). À valider sur de vrais postes.
- **Hôtes accordés** : les clés `granted_permissions` / `active_permissions`
  et `withholding_permissions` n'ont pas de format documenté ; leur lecture
  est faite « au mieux » et peut être absente.
- **WebView2 absent** : faut-il une sortie texte de secours (exe utilisable
  en console) ? Non fait dans ce jalon.
- **Nom d'affichage des profils** : il peut contenir le vrai nom de la
  personne (compte Google) ; il est affiché mais jamais journalisé.

## Constats de la session du 10/12/2026

- **Exe unique = cible MSVC obligatoire.** En cible `x86_64-pc-windows-gnu`,
  `webview2-com-sys` lie `WebView2Loader.dll` dynamiquement : l'exe ne serait
  plus autonome. La compilation croisée MSVC depuis Linux (`cargo-xwin`)
  télécharge le SDK Microsoft (licence à accepter) et a été bloquée par le
  réseau de l'environnement. Le job `windows` de `.github/workflows/ci.yml`
  produit l'exe MSVC ; il n'a pas encore tourné (rien n'a été poussé).
- **Rien n'a été exécuté sur un vrai Windows** : registre réel, élévation
  (`runas`), message en l'absence de WebView2, lecture de vrais profils.
- **Identifiant Tauri** `fr.diwall.app` : Tauri avertit qu'un identifiant
  finissant par `.app` gêne sous macOS. Sans effet pour Windows seul ; à
  changer si macOS revient un jour.
- **Actions GitHub** : épinglées par version, pas encore par SHA de commit
  (exigence de `CLAUDE.md` §13).
- **Écarts mineurs à `CLAUDE.md`** : pas de `tauri-plugin-window-state` (taille
  et position de fenêtre non mémorisées) ; polices système (Segoe UI) plutôt
  que `@fontsource` embarquées, pour la taille de l'exe.
- **Stratégie `ExtensionSettings`** (JSON dans le registre, autre façon
  d'imposer ou de bloquer des extensions) : non lue, seule
  `ExtensionInstallForcelist` l'est.
- **Codes de désactivation Chromium** (`disable_reasons`) : affichés en
  numérique ; leur traduction suppose une table par version de Chromium.
- **Spec et consigne de session** : la consigne demande de « cocher les
  critères de la spec » mais aussi de ne pas modifier la spec. Les cases sont
  tenues dans `docs/suivi-criteres.md`.

## Module Démarrage (VIG-20 à VIG-22)

- **Tâches illisibles sans droits administrateur.** Les fichiers de
  `System32\Tasks` sont lus directement (pas d'API COM `ITaskService`, qui
  demanderait du COM en `unsafe` ou la crate `windows`, plus lourde). Sans
  élévation, beaucoup de fichiers sont refusés : ils sont comptés
  (`tachesIllisibles`) et signalés par un avertissement. Faut-il proposer
  « Analyser aussi les tâches protégées » via l'élévation (VIG-4), ou passer
  par `ITaskService`, qui voit les tâches de l'utilisateur sans droits ? À
  mesurer sur de vrais postes.
- **État « désactivé » dans le Gestionnaire des tâches.** Windows le stocke
  dans `Explorer\StartupApproved\Run` (valeurs binaires). Le trait `Registre`
  ne lit que du texte : une entrée désactivée par l'utilisateur apparaît donc
  comme active. À ajouter (lecture binaire en lecture seule).
- **Date d'apparition (DEM-03).** Le registre ne date pas les valeurs : la
  date d'apparition viendra de l'historique (VIG-50/51, « vu pour la première
  fois le … »). Non fait ici.
- **Révocation non vérifiée.** La signature est vérifiée sans réseau
  (aucun contrôle de révocation, récupération limitée au cache) : un
  certificat révoqué depuis peut apparaître valide. Conforme à « aucun appel
  réseau » ; à signaler dans la documentation utilisateur.
- **`%TEMP%` même signé.** DEM-04 cite « chemin dans `%TEMP%` » à part ;
  VIG-22 l'associe à « non signé ». On a suivi DEM-04 (motif même si signé :
  un programme installé n'a pas de raison de démarrer depuis `%TEMP%`). À
  confirmer.
- **`%ProgramData%`** est inscriptible par tout utilisateur mais n'est pas un
  « dossier utilisateur » au sens de la spec : un programme non signé qui y
  est installé ne déclenche pas la règle. À trancher.
- **Raccourcis sans chemin lisible** (cible désignée uniquement par une liste
  d'identifiants du Shell, ex. applications du Store) : élément affiché avec
  une cible inconnue et un avertissement `formatInattendu`.
- **Vue 32 bits** : une entrée de `WOW6432Node` qui cite `System32` désigne en
  réalité `SysWOW64` ; la signature est vérifiée sur le fichier de
  `System32`. Écart sans conséquence pour les binaires Microsoft, à corriger
  si besoin.
- **Verdict sans motif** : `OK` seulement si tout fichier lancé est signé ;
  sinon `Non évalué` (pas de base de réputation pour conclure).
- **Rien n'a tourné sur un vrai Windows** : `WinVerifyTrust` (fichier et
  catalogue), `CompanyName`, lecture réelle de `System32\Tasks`.
