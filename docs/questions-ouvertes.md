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

## Historique et écarts (VIG-50 à VIG-52), à valider

- **Écart à `CLAUDE.md` §4 : pas de SQLite.** L'historique est un fichier
  JSON par analyse (`docs/adr/0002-historique.md`) : rien de plus dans l'exe,
  une corruption ne touche qu'une analyse. À valider.
- **Arborescence** : `CLAUDE.md` distingue `cache/` et `travail/`.
  L'historique n'est pas re-dérivable (une analyse passée ne se refait pas) :
  il relève de `travail/`. Il est rangé dans `historique/` directement, sans
  sous-dossier par compte (Diwall n'a pas de comptes).
- **Module partiel** : il suffit d'un fichier illisible pour qu'un module
  soit `Partiel`. Ses disparitions sont alors montrées, mais marquées
  « peut-être seulement non lu » ; les ajouts et modifications restent
  certains. Un module en échec ou annulé n'est pas comparé du tout.
- **Référence par module** : on compare à la dernière analyse lisible, en
  entier. Si un module y était en échec, il n'est pas comparé cette fois,
  même si une analyse plus ancienne l'avait réussi. Améliorable si besoin.
- **« Chemin » et « signature » (HIS-02)** : un écart ne porte que sur les
  attributs que le module déclare « suivis ». Pour les extensions, le chemin
  n'est pas suivi (il change à chaque mise à jour, en double de la version) ;
  la signature n'existe pas encore (module Démarrage, VIG-20).
- **Nouveau module** (ex. Firefox, Démarrage) : à sa première analyse, il
  n'est pas comparé (« analysé pour la première fois »), pour ne pas afficher
  tout son inventaire comme « nouveau ». En revanche, si un module existant
  se met à produire un nouveau **genre** d'élément (ex. extensions Firefox
  dans le module Extensions), elles apparaîtront toutes comme nouvelles une
  fois.
- **Scan automatique au lancement** (spec §6.2) : non fait ; l'accueil
  affiche la date de la dernière analyse et l'utilisateur clique sur
  Analyser. Le choix « automatique ou sur clic » demande une préférence.
- **Gravité** : tant que VIG-13 ne donne pas de verdicts, toutes les
  nouveautés ont la même gravité ; l'ordre est alors : signalés, nouveaux,
  modifiés.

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
- **Firefox (VIG-12) : modules exclus.** Thèmes, langues, dictionnaires et
  modules `sitepermission` (`type` différent de `extension`) ne sont pas
  inventoriés : ils n'exécutent pas de code de page. Les modules livrés avec
  Firefox (`location` `app-builtin`, `app-system-defaults`,
  `app-system-addons`) sont exclus comme les composants Chromium. À
  confirmer : un module `sitepermission` accorde des droits (MIDI…) à un site ;
  faut-il le montrer ?
- **Firefox : hôtes accordés.** Manifest V2 : hôtes demandés accordés à
  l'installation, plus les origines facultatives de
  `extension-preferences.json`. Manifest V3 : seules ces dernières (accès aux
  sites retirable). Format non documenté par Mozilla, à valider sur de vrais
  profils, de même que le champ `requestedPermissions` (présent selon la
  version de Firefox). Les `content_scripts` ne sont pas dans
  `extensions.json` : le XPI n'est pas ouvert (pas de lecteur zip, taille de
  l'exe), ils ne sont donc pas comptés dans les hôtes déclarés.
- **Firefox : source.** Priorité : stratégie (`installTelemetryInfo.source`
  `enterprise-policy`, ou ID dans `ExtensionSettings` / `Extensions\Locked`)
  > mode développeur (`app-temporary`, ou `signedState` ≤ 0 : temporaire ou
  non signée) > externe (`location` dans un dossier partagé ou le registre,
  `foreignInstall`, `distribution`) > store (`sourceURI` sur
  addons.mozilla.org, ou télémétrie `amo` / `disco`) > inconnue.
  `Extensions\Install` ne donne que des adresses de XPI, sans ID.
  `policies.json` n'est cherché que dans le dossier d'installation déduit de
  `App Paths\firefox.exe`.
- **Registre : `REG_MULTI_SZ`.** Désormais lu (lignes jointes par `\n`) pour la
  stratégie `ExtensionSettings` de Firefox ; vérifié sur fixtures seulement.
- **Spec et consigne de session** : la consigne demande de « cocher les
  critères de la spec » mais aussi de ne pas modifier la spec. Les cases sont
  tenues dans `docs/suivi-criteres.md`.

## Version de Windows (VIG-40, VIG-41)

- **Dates « à vérifier » dans `cycle-de-vie.json`** (marquées `"aVerifier":
  true`) : Windows 11 25H2 (2027-10-12 / 2028-10-10), Windows 10 1909, 2004,
  20H2, 21H1 (déjà expirées, sans effet sur le verdict), LTSB 2015, LTSC
  2024 (IoT 2034-10-10), fin de l'ESU organisations (2028-10-10). À confronter
  à la page de cycle de vie Microsoft avant la bêta, puis à livrer avec la
  base de réputation (VIG-60).
- **Windows 11 IoT Entreprise (hors LTSC)** est rangé avec Entreprise/Éducation ;
  **Windows 11 SE** (`CloudEdition`…) n'est pas reconnu (calendrier grand
  public par prudence). À vérifier.
- **ESU organisations sur une édition Professionnel** : traité comme grand
  public (fin ESU 13/10/2026). Après cette date, le guide ESU disparaît alors
  que le poste peut être couvert ; le verdict reste « À vérifier ».
- **Verdict d'un système hors support** : « À vérifier » et non « À retirer »
  (on ne retire pas Windows). La spec ne précise pas le verdict d'un élément
  « système » ; à valider produit.
- **Date du jour en UTC** (pas l'heure locale) : écart d'au plus un jour sur
  les seuils J-90 / J-30, assumé pour ne pas lire le fuseau horaire.
- **Windows Server** : un élément est produit avec l'état « Non évalué » et un
  avertissement `systemeHorsPerimetre` ; faut-il plutôt refuser l'analyse
  entière sur Server ?
- **Texte du guide ESU** : écrit d'après l'interface de Windows Update telle
  que connue, sans vérification sur un vrai poste ; à relire au mot près.
- **Nouveau motif affiché dans l'arbre** : les motifs (`motif.<code>.texte`,
  `etape1…`) sont désormais affichés sous le libellé ; les modules
  Extensions (VIG-13) pourront s'en servir.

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

## Verdict des extensions sans réputation (VIG-13 partiel)

Validé le 10/12/2026 : un premier verdict fondé seulement sur la source et
les permissions (`crates/extensions/src/verdict.rs`). Choix à relire :

- **« Tous les sites »** : `<all_urls>`, ou un schéma `*`, `http`, `https`,
  `ws`, `wss` avec l'hôte `*` (un port éventuel ne change rien), ou tout motif
  `file://`. `*://*.exemple.fr/*` n'est **pas** large. Les hôtes accordés
  priment quand ils sont connus et non vides (l'utilisateur a pu restreindre
  l'accès) ; sinon les hôtes déclarés, `content_scripts` compris côté
  Chromium. Côté Firefox, les `content_scripts` ne sont pas dans
  `extensions.json` (voir plus haut) : une extension Firefox qui n'injecte
  des scripts que via `content_scripts` n'est pas vue comme « tous les
  sites ».
- **Permissions sensibles**, liste volontairement courte : `debugger`,
  `nativeMessaging`, `proxy`, `management`. Écartées car trop courantes dans
  des extensions saines : `tabs`, `cookies`, `history`, `downloads`,
  `clipboardRead`, `webRequest(Blocking)`, `declarativeNetRequest` (ces deux
  dernières ne valent que combinées à des hôtes larges, déjà couverts). À
  enrichir avec la base de réputation.
- **Hors boutique** = `modeDeveloppeur` (dont Firefox temporaire ou non
  signée), `externe` (logiciel tiers), `inconnue`. Hors boutique **sans**
  accès large ni permission sensible → `OK`. Hors boutique avec permissions
  illisibles (manifest absent ou corrompu) → `À vérifier` (motif
  `extHorsStorePermissionsInconnues`) : on ne peut pas conclure.
- **Stratégie** : `OK` par défaut (PC géré), mais `À vérifier` si l'extension
  lit tous les sites (motif `extStrategieTousSites`) : sur un PC personnel,
  forcer une extension par stratégie est un procédé connu des logiciels
  publicitaires, et la spec (EXT-06) demande de signaler les stratégies
  « non attendues », ce que l'on ne sait pas distinguer sans savoir si le PC
  est géré. À rediscuter : détecter un PC géré (domaine, Intune) ?
- **Boutique** : toujours `OK`, même avec accès à tous les sites (bloqueurs,
  gestionnaires de mots de passe…). L'information reste visible dans
  l'attribut informatif `accesTousSites`, sans motif (un motif n'accompagne
  qu'un verdict autre que `OK`).
- **Extension désactivée** : même verdict qu'activée (elle peut être
  réactivée, y compris par un logiciel tiers) ; l'état est déjà visible.
- **« À retirer »** n'est jamais produit tant que la base de réputation
  (VIG-60) n'existe pas ; la fonction accepte déjà une `Reputation`
  (`Malveillante { source }` → `À retirer`, motif `extSignalee`).
- **Extensions de la boutique au manifest illisible** : `OK` (la source est
  rassurante) avec `accesTousSites` inconnu. À confirmer.

## Accès à distance, approbations, effacement (VIG-30, 31, 53, 54)

- **Catalogue provisoire** : embarqué dans `crates/acces_distance`
  (`catalogue.json`), à remplacer par la base de réputation (VIG-60). N'y
  figurent que des attributs dont on est raisonnablement sûr ; à vérifier
  sur de vrais postes : noms de services de Splashtop, LogMeIn, Supremo,
  AeroAdmin, UltraViewer ; signataires exacts (raisons sociales qui ont
  changé : AnyDesk/philandro, TeamViewer Germany GmbH/TeamViewer GmbH,
  ConnectWise) ; préfixe `ScreenConnect Client (…)`. Un signataire absent
  de la liste donne `accesDistanceEditeurInattendu` : faux positif possible
  après un changement de raison sociale.
- **Assistance rapide (Quick Assist)** : dans le catalogue, intégrée à
  Windows donc `OK`. Elle est rarement trouvée (application du Store, hors
  des dossiers fouillés) ; c'est pourtant l'outil le plus utilisé par les
  escrocs depuis 2023. Faut-il la signaler autrement (rappel informatif) ?
- **Bureau à distance** : élément `OK` informatif quand
  `fDenyTSConnections = 0`. Choix prudent (usage légitime en entreprise) ;
  à rediscuter pour un PC personnel exposé.
- **Profondeur de fouille** : 3 niveaux, 20 000 entrées par dossier. Un
  outil rangé plus profond dans `%LOCALAPPDATA%` n'est pas vu s'il n'est ni
  installé ni service.
- **Approbations** : empreinte FNV-1a 64 bits des attributs suivis (pas
  cryptographique : détecte un changement, ne protège pas contre une
  modification volontaire du fichier, qui supposerait déjà l'accès au
  compte). Rangées dans la crate `historique` (module `approbations`) pour
  partager les avis et le dossier de données plutôt qu'une nouvelle crate.
  Approuver demande une analyse en mémoire : on approuve exactement ce qui a
  été vu.
- **Tout effacer** : les copies mises de côté (`….illisible-…`) et les
  analyses d'un format plus récent sont aussi supprimées (demande explicite).
  Le journal technique et les données de la WebView ne sont pas effacés ;
  le front n'a aujourd'hui aucune préférence dans `localStorage` (préfixe
  réservé `diwall.`). VIG-70 (tâche de rappel) : à brancher dans
  `tout_effacer`.
- **tauri-plugin-opener** : ajouté comme demandé (tire `zbus` sous Linux
  seulement). Alternative sans dépendance si la taille de l'exe devient
  critique : lancer `explorer.exe <url>` depuis Rust.
- Captures existantes (`docs/captures/refonte/`) prises avant l'ajout de la
  section : la barre latérale n'y montre pas encore « Accès à distance ».
