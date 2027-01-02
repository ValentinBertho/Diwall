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
| 9 | Hôtes | — | « permissions réelles » | Hôtes déclarés (manifest) et accordés (Preferences) |
| 10 | Navigateur installé | — | VIG-10 | Détecté par son dossier de données ; « installé » d'après `App Paths` |
| 11 | VIG-1 | Pile fixée | Prototype dans 2 piles | ADR de consignation ; critère non coché |
| 12 | VIG-4 sans action | — | « Mécanisme seulement » | Action `Diagnostic` en lecture seule |
| 13 | Branches | — | `feat/vig-e*` | Branches locales ; push sur accord |

## Historique et écarts (VIG-50 à VIG-52), à valider

- Écart à `CLAUDE.md` §4 : pas de SQLite. L'historique est un fichier
  JSON par analyse (`docs/adr/0002-historique.md`) : rien de plus dans l'exe,
  une corruption ne touche qu'une analyse. À valider.
- Arborescence : `CLAUDE.md` distingue `cache/` et `travail/`.
  L'historique n'est pas re-dérivable (une analyse passée ne se refait pas) :
  il relève de `travail/`. Il est rangé dans `historique/` directement, sans
  sous-dossier par compte (Diwall n'a pas de comptes).
- Module partiel : il suffit d'un fichier illisible pour qu'un module
  soit `Partiel`. Ses disparitions sont alors montrées, mais marquées
  « peut-être seulement non lu » ; les ajouts et modifications restent
  certains. Un module en échec ou annulé n'est pas comparé du tout.
- Référence par module : on compare à la dernière analyse lisible, en
  entier. Si un module y était en échec, il n'est pas comparé cette fois,
  même si une analyse plus ancienne l'avait réussi. Améliorable si besoin.
- « Chemin » et « signature » (HIS-02) : un écart ne porte que sur les
  attributs que le module déclare « suivis ». Pour les extensions, le chemin
  n'est pas suivi (il change à chaque mise à jour, en double de la version) ;
  la signature n'existe pas encore (module Démarrage, VIG-20).
- Nouveau module (ex. Firefox, Démarrage) : à sa première analyse, il
  n'est pas comparé (« analysé pour la première fois »), pour ne pas afficher
  tout son inventaire comme « nouveau ». En revanche, si un module existant
  se met à produire un nouveau genre d'élément (ex. extensions Firefox
  dans le module Extensions), elles apparaîtront toutes comme nouvelles une
  fois.
- Scan automatique au lancement (spec §6.2) : fait. Une analyse démarre
  au lancement s'il en existe déjà une (au premier lancement, l'accueil
  reste affiché) ; préférence « Analyser au lancement » dans le menu « … »,
  active par défaut, enregistrée côté Rust
  (`%LOCALAPPDATA%\Diwall\preferences.json`) ; l'analyse reste annulable.
- Gravité : tant que VIG-13 ne donne pas de verdicts, toutes les
  nouveautés ont la même gravité ; l'ordre est alors : signalés, nouveaux,
  modifiés.

## Questions encore ouvertes

- Tests sur données réelles : `CLAUDE.md` §11 autorise des tests
  `#[ignore]` sur données réelles ; la consigne de session l'interdit. Aucun
  n'a été écrit. À rediscuter pour mesurer le scan sur un vrai poste.
- Navigateurs hors liste : traité (v0.1.4). Chrome et Edge
  Beta/Dev/Canary, Brave Beta/Nightly, Vivaldi, Opera, Opera GX et Firefox
  du Microsoft Store sont analysés ; leur page des extensions n'est pas
  ouverte par Diwall (exe non identifiable avec certitude), « installé »
  est inconnu. Chemins à confirmer sur de vrais postes, en particulier
  Opera (profil à la racine de `Opera Stable` ou sous-dossier `Default`).
- Préférences protégées : Chrome peut déplacer l'état des extensions entre
  `Preferences` et `Secure Preferences` selon la version ; on lit les deux et
  on fusionne (Secure Preferences prioritaire). À valider sur de vrais postes.
- Hôtes accordés : les clés `granted_permissions` / `active_permissions`
  et `withholding_permissions` n'ont pas de format documenté ; leur lecture
  est faite « au mieux » et peut être absente.
- WebView2 absent : faut-il une sortie texte de secours (exe utilisable
  en console) ? Non fait dans ce jalon.
- Nom d'affichage des profils : il peut contenir le vrai nom de la
  personne (compte Google) ; il est affiché mais jamais journalisé.

## Constats de la session du 10/12/2026

- Exe unique = cible MSVC obligatoire. En cible `x86_64-pc-windows-gnu`,
  `webview2-com-sys` lie `WebView2Loader.dll` dynamiquement : l'exe ne serait
  plus autonome. La compilation croisée MSVC depuis Linux (`cargo-xwin`)
  télécharge le SDK Microsoft (licence à accepter) et a été bloquée par le
  réseau de l'environnement. Le job `windows` de `.github/workflows/ci.yml`
  produit l'exe MSVC ; il n'a pas encore tourné (rien n'a été poussé).
- Rien n'a été exécuté sur un vrai Windows : registre réel, élévation
  (`runas`), message en l'absence de WebView2, lecture de vrais profils.
- Identifiant Tauri `fr.diwall.app` : Tauri avertit qu'un identifiant
  finissant par `.app` gêne sous macOS. Sans effet pour Windows seul ; à
  changer si macOS revient un jour.
- Actions GitHub : épinglées par SHA de commit (version en commentaire),
  permissions par job, Dependabot mensuel ; workflow de release sur tag
  `vX.Y.Z` (Windows seul, sans cache, publication sans exécuter de code du
  projet). Signature Authenticode et `latest.json` (mise à jour automatique)
  restent commentés faute de secrets. Le tag doit égaler la version de
  `package.json` : la CI vérifie au lieu de réécrire la version.
- Écarts mineurs à `CLAUDE.md` : pas de `tauri-plugin-window-state` (taille
  et position de fenêtre non mémorisées) ; polices système (Segoe UI) plutôt
  que `@fontsource` embarquées, pour la taille de l'exe.
- Stratégie `ExtensionSettings` (JSON dans le registre, autre façon
  d'imposer ou de bloquer des extensions) : non lue, seule
  `ExtensionInstallForcelist` l'est.
- Codes de désactivation Chromium (`disable_reasons`) : affichés en
  numérique ; leur traduction suppose une table par version de Chromium.
- Firefox (VIG-12) : modules exclus. Thèmes, langues, dictionnaires et
  modules `sitepermission` (`type` différent de `extension`) ne sont pas
  inventoriés : ils n'exécutent pas de code de page. Les modules livrés avec
  Firefox (`location` `app-builtin`, `app-system-defaults`,
  `app-system-addons`) sont exclus comme les composants Chromium. À
  confirmer : un module `sitepermission` accorde des droits (MIDI…) à un site ;
  faut-il le montrer ?
- Firefox : hôtes accordés. Manifest V2 : hôtes demandés accordés à
  l'installation, plus les origines facultatives de
  `extension-preferences.json`. Manifest V3 : seules ces dernières (accès aux
  sites retirable). Format non documenté par Mozilla, à valider sur de vrais
  profils, de même que le champ `requestedPermissions` (présent selon la
  version de Firefox). Les `content_scripts` ne sont pas dans
  `extensions.json` : le XPI n'est pas ouvert (pas de lecteur zip, taille de
  l'exe), ils ne sont donc pas comptés dans les hôtes déclarés.
- Firefox : source. Priorité : stratégie (`installTelemetryInfo.source`
  `enterprise-policy`, ou ID dans `ExtensionSettings` / `Extensions\Locked`)
  > mode développeur (`app-temporary`, ou `signedState` ≤ 0 : temporaire ou
  non signée) > externe (`location` dans un dossier partagé ou le registre,
  `foreignInstall`, `distribution`) > store (`sourceURI` sur
  addons.mozilla.org, ou télémétrie `amo` / `disco`) > inconnue.
  `Extensions\Install` ne donne que des adresses de XPI, sans ID.
  `policies.json` n'est cherché que dans le dossier d'installation déduit de
  `App Paths\firefox.exe`.
- Registre : `REG_MULTI_SZ`. Désormais lu (lignes jointes par `\n`) pour la
  stratégie `ExtensionSettings` de Firefox ; vérifié sur fixtures seulement.
- Spec et consigne de session : la consigne demande de « cocher les
  critères de la spec » mais aussi de ne pas modifier la spec. Les cases sont
  tenues dans `docs/suivi-criteres.md`.

## Version de Windows (VIG-40, VIG-41)

- Dates « à vérifier » dans `cycle-de-vie.json` (marquées `"aVerifier":
  true`) : Windows 11 25H2 (2027-10-12 / 2028-10-10), Windows 10 1909, 2004,
  20H2, 21H1 (déjà expirées, sans effet sur le verdict), LTSB 2015, LTSC
  2024 (IoT 2034-10-10), fin de l'ESU organisations (2028-10-10). À confronter
  à la page de cycle de vie Microsoft avant la bêta, puis à livrer avec la
  base de réputation (VIG-60).
- Windows 11 IoT Entreprise (hors LTSC) est rangé avec Entreprise/Éducation ;
  Windows 11 SE (`CloudEdition`…) n'est pas reconnu (calendrier grand
  public par prudence). À vérifier.
- ESU organisations sur une édition Professionnel : traité comme grand
  public (fin ESU 12/10/2027 depuis la prolongation annoncée par Microsoft). Après cette date, le guide ESU disparaît alors
  que le poste peut être couvert ; le verdict reste « À vérifier ».
- Verdict d'un système hors support : « À vérifier » et non « À retirer »
  (on ne retire pas Windows). La spec ne précise pas le verdict d'un élément
  « système » ; à valider produit.
- Date du jour en UTC (pas l'heure locale) : écart d'au plus un jour sur
  les seuils J-90 / J-30, assumé pour ne pas lire le fuseau horaire.
- Windows Server : un élément est produit avec l'état « Non évalué » et un
  avertissement `systemeHorsPerimetre` ; faut-il plutôt refuser l'analyse
  entière sur Server ?
- Texte du guide ESU : écrit d'après l'interface de Windows Update telle
  que connue, sans vérification sur un vrai poste ; à relire au mot près.
- Nouveau motif affiché dans l'arbre : les motifs (`motif.<code>.texte`,
  `etape1…`) sont désormais affichés sous le libellé ; les modules
  Extensions (VIG-13) pourront s'en servir.

## Module Démarrage (VIG-20 à VIG-22)

- Tâches sans droits administrateur. Tranché (D15). Mesuré dans la CI
  (Windows Server 2022 et 2025, Windows 11) avec un compte standard : le
  dossier `System32\Tasks` est refusé en entier, 0 tâche lue. Le
  planificateur de Windows en montre 125 à 185 sur 165 à 257, dont celles de
  ce compte et celles prévues pour tous, pas celles de SYSTEM. Diwall le lui
  demande donc (`ITaskService`, dans la crate `systeme`) quand le dossier est
  refusé. Il ne dit pas combien de tâches il tait : Diwall l'écrit sans
  donner de nombre.
- État « désactivé » dans le Gestionnaire des tâches. Réglé (VIG-23) :
  lecture binaire ajoutée au trait `Registre`, attribut suivi `etat`. Voir
  la section « Écritures réversibles ».
- Date d'apparition (DEM-03). Le registre ne date pas les valeurs : la
  date d'apparition viendra de l'historique (VIG-50/51, « vu pour la première
  fois le … »). Non fait ici.
- Révocation non vérifiée. La signature est vérifiée sans réseau
  (aucun contrôle de révocation, récupération limitée au cache) : un
  certificat révoqué depuis peut apparaître valide. Conforme à « aucun appel
  réseau » ; dit dans le guide du site depuis le 30/12/2026.
- `%TEMP%` même signé. DEM-04 cite « chemin dans `%TEMP%` » à part ;
  VIG-22 l'associe à « non signé ». On a suivi DEM-04 (motif même si signé :
  un programme installé n'a pas de raison de démarrer depuis `%TEMP%`). À
  confirmer.
- `%ProgramData%` est inscriptible par tout utilisateur mais n'est pas un
  « dossier utilisateur » au sens de la spec : un programme non signé qui y
  est installé ne déclenche pas la règle. Tranché le 30/12/2026 (D14) : il
  est signalé, comme partout hors de Program Files et de Windows.
- Raccourcis sans chemin lisible (cible désignée uniquement par une liste
  d'identifiants du Shell, ex. applications du Store) : élément affiché avec
  une cible inconnue et un avertissement `formatInattendu`.
- Vue 32 bits : une entrée de `WOW6432Node` qui cite `System32` désigne en
  réalité `SysWOW64` ; la signature est vérifiée sur le fichier de
  `System32`. Écart sans conséquence pour les binaires Microsoft, à corriger
  si besoin.
- Verdict sans motif : `OK` seulement si tout fichier lancé est signé ;
  sinon `Non évalué` (pas de base de réputation pour conclure).
- Rien n'a tourné sur un vrai Windows : `WinVerifyTrust` (fichier et
  catalogue), `CompanyName`, lecture réelle de `System32\Tasks`.

## Verdict des extensions sans réputation (VIG-13 partiel)

Validé le 10/12/2026 : un premier verdict fondé seulement sur la source et
les permissions (`crates/extensions/src/verdict.rs`). Choix à relire :

- « Tous les sites » : `<all_urls>`, ou un schéma `*`, `http`, `https`,
  `ws`, `wss` avec l'hôte `*` (un port éventuel ne change rien), ou tout motif
  `file://`. `*://*.exemple.fr/*` n'est pas large. Les hôtes accordés
  priment quand ils sont connus et non vides (l'utilisateur a pu restreindre
  l'accès) ; sinon les hôtes déclarés, `content_scripts` compris côté
  Chromium. Côté Firefox, les `content_scripts` ne sont pas dans
  `extensions.json` (voir plus haut) : une extension Firefox qui n'injecte
  des scripts que via `content_scripts` n'est pas vue comme « tous les
  sites ».
- Permissions sensibles, liste volontairement courte : `debugger`,
  `nativeMessaging`, `proxy`, `management`. Écartées car trop courantes dans
  des extensions saines : `tabs`, `cookies`, `history`, `downloads`,
  `clipboardRead`, `webRequest(Blocking)`, `declarativeNetRequest` (ces deux
  dernières ne valent que combinées à des hôtes larges, déjà couverts). À
  enrichir avec la base de réputation.
- Hors boutique = `modeDeveloppeur` (dont Firefox temporaire ou non
  signée), `externe` (logiciel tiers), `inconnue`. Hors boutique sans
  accès large ni permission sensible → `OK`. Hors boutique avec permissions
  illisibles (manifest absent ou corrompu) → `À vérifier` (motif
  `extHorsStorePermissionsInconnues`) : on ne peut pas conclure.
- Stratégie : `OK` par défaut (PC géré), mais `À vérifier` si l'extension
  lit tous les sites (motif `extStrategieTousSites`) : sur un PC personnel,
  forcer une extension par stratégie est un procédé connu des logiciels
  publicitaires, et la spec (EXT-06) demande de signaler les stratégies
  « non attendues », ce que l'on ne sait pas distinguer sans savoir si le PC
  est géré. À rediscuter : détecter un PC géré (domaine, Intune) ?
- Boutique : toujours `OK`, même avec accès à tous les sites (bloqueurs,
  gestionnaires de mots de passe…). L'information reste visible dans
  l'attribut informatif `accesTousSites`, sans motif (un motif n'accompagne
  qu'un verdict autre que `OK`).
- Extension désactivée : même verdict qu'activée (elle peut être
  réactivée, y compris par un logiciel tiers) ; l'état est déjà visible.
- « À retirer » est produit pour une extension que la base de réputation
  signale comme malveillante (VIG-60, voir la section dédiée) ; la base
  livrée n'en contient encore aucune.
- Extensions de la boutique au manifest illisible : `OK` (la source est
  rassurante) avec `accesTousSites` inconnu. À confirmer.

## Base de réputation (VIG-60 à VIG-62)

- Clé de production à générer. *Résolu (2026-12-15)* : clé
  `49b49cc2677ca711`, privée dans le secret `DIWALL_CLE_BASE` et la
  sauvegarde du mainteneur ; la clé de développement est retirée des clés de
  confiance. Texte d'origine : la copie embarquée est signée par une
  clé de développement dont la clé privée a été détruite. Avant la
  première version publique, le mainteneur doit lancer
  `publier-base generer-cle` hors du dépôt, remplacer `CLE_DEVELOPPEMENT`
  dans `crates/reputation/src/enveloppe.rs` par la clé publique affichée,
  re-signer `charge.json` et conserver la clé privée hors ligne. Qui détient
  la clé, et où (coffre matériel, poste dédié) ?
- Aucune extension dans la base. Pour ne rien inventer, `extensions` est
  vide : « À retirer » ne se déclenche donc sur aucun vrai poste tant que la
  base n'est pas alimentée à partir de sources vérifiables (alertes
  publiques des éditeurs de navigateurs, chercheurs). Quelles sources
  retient-on, et qui les relit ?
- Catalogue `accesDistance` à vérifier. Seuls AnyDesk, TeamViewer,
  Chrome Remote Desktop et l'Assistance rapide sont marqués sûrs ; les
  onze autres (RustDesk, UltraViewer, Supremo, Splashtop, LogMeIn,
  ScreenConnect, Ammyy Admin, AeroAdmin, RealVNC, TightVNC, UltraVNC) portent
  `aVerifier: true` : éditeurs, noms d'exécutables et de services à
  confronter à de vraies installations.
- Services : préfixes. Les noms de service du catalogue sont comparés
  comme des préfixes sans casse (certains outils suffixent leur service
  par une version ou un identifiant). Le chantier E4 doit suivre cette
  sémantique ; à confirmer sur de vrais postes.
- Table de cycle de vie en double. `cycleDeVie` de la base est une copie
  de `crates/version_windows/src/cycle-de-vie.json` (un test vérifie
  qu'elles sont identiques dans la base embarquée). La table de la base
  prime ; si elle est illisible, Diwall reprend la table embarquée avec
  l'avertissement `tableCycleDeVieBaseRefusee`. À terme, ne garder que
  celle de la base ?
- Mise à jour en ligne : tranché le 14/12/2026 (ADR 0003 accepté) :
  option à activer, désactivée par défaut, fichier servi par le site sur
  Railway. Voir la section « Site et mise à jour en ligne ».
- Extension « saine » dans la base : n'influence pas le verdict (les
  règles de permissions s'appliquent quand même). Faut-il qu'une entrée
  `saine` neutralise un « À vérifier » dû aux permissions ?
- Ajout d'un signalement (VIG-62) : se fait en éditant `charge.json` ;
  une commande `ajouter` dédiée n'a pas été écrite (elle réordonnerait le
  fichier). Suffisant pour un usage interne ?

## Retrait guidé, confidentialité, distribution (VIG-14, VIG-81, VIG-82)

- URL `chrome://` en argument : Chrome ouvre un nouvel onglet au lieu de
  la page des extensions (essayé sous Linux seulement). L'adresse reste
  passée au navigateur avec `--profile-directory`, au cas où un autre
  l'accepte, mais Diwall ne dit plus que la page s'est ouverte : il affiche
  toujours l'étape « menu, Extensions » et propose de copier l'adresse. À
  essayer sous Windows avec Chrome, Edge, Brave et Firefox.
- Firefox : lancé sur `about:addons` sans `-P <profil>` : `-P` exige le
  nom du profil (pas son dossier) et échoue si Firefox est déjà ouvert sur un
  autre profil. L'utilisateur choisit le profil ; les instructions le
  rappellent.
- Exe du navigateur : pris dans `App Paths` (HKCU, HKLM, WOW6432Node) ;
  chemin absolu se terminant par le nom attendu (`chrome.exe`, `msedge.exe`,
  `brave.exe`, `firefox.exe`). Si rien n'est trouvé, aucun lancement, et
  l'interface invite à ouvrir le navigateur soi-même.
- Demande de retrait enregistrée avant le lancement, pour que le retrait
  fait à la main soit aussi vérifié. Stockage : `retraits.json` (200 demandes
  au plus) ; une demande disparaît quand l'analyse suivante confirme le
  retrait. Si le module Extensions est partiel ou en erreur, rien n'est
  conclu. Une extension réapparue plus tard n'est plus signalée comme telle.
- Éditeur affiché dans l'exe (`CompanyName`, `LegalCopyright`) : « Diwall »
  et « © 2026 Diwall. Tous droits réservés. », provisoires faute de nom
  d'éditeur ou de licence (`Cargo.toml` : `UNLICENSED`). À remplacer.
- Certificat de signature de code : non disponible ; sans lui,
  SmartScreen et des antivirus continueront de signaler l'exe. Voie retenue :
  SignPath Foundation, gratuit pour les projets libres. La demande est à
  déposer par l'éditeur ([`signature-de-code.md`](signature-de-code.md)).
- Politique de confidentialité : texte rédigé (`docs/`), résumé dans
  l'application. La mention « Tout effacer » suppose la fonction de l'epic
  E4 ; sinon, l'effacement manuel est décrit. Contact RGPD à préciser quand
  l'éditeur sera connu.

## Accès à distance, approbations, effacement (VIG-30, 31, 53, 54)

- Catalogue provisoire : embarqué dans `crates/acces_distance`
  (`catalogue.json`), à remplacer par la base de réputation (VIG-60). N'y
  figurent que des attributs dont on est raisonnablement sûr ; à vérifier
  sur de vrais postes : noms de services de Splashtop, LogMeIn, Supremo,
  AeroAdmin, UltraViewer ; signataires exacts (raisons sociales qui ont
  changé : AnyDesk/philandro, TeamViewer Germany GmbH/TeamViewer GmbH,
  ConnectWise) ; préfixe `ScreenConnect Client (…)`. Un signataire absent
  de la liste donne `accesDistanceEditeurInattendu` : faux positif possible
  après un changement de raison sociale.
- Assistance rapide (Quick Assist) : dans le catalogue, intégrée à
  Windows donc `OK`. Elle est rarement trouvée (application du Store, hors
  des dossiers fouillés) ; c'est pourtant l'outil le plus utilisé par les
  escrocs depuis 2023. Faut-il la signaler autrement (rappel informatif) ?
- Bureau à distance : élément `OK` informatif quand
  `fDenyTSConnections = 0`. Choix prudent (usage légitime en entreprise) ;
  à rediscuter pour un PC personnel exposé.
- Profondeur de fouille : 3 niveaux, 20 000 entrées par dossier. Un
  outil rangé plus profond dans `%LOCALAPPDATA%` n'est pas vu s'il n'est ni
  installé ni service.
- Approbations : empreinte FNV-1a 64 bits des attributs suivis (pas
  cryptographique : détecte un changement, ne protège pas contre une
  modification volontaire du fichier, qui supposerait déjà l'accès au
  compte). Rangées dans la crate `historique` (module `approbations`) pour
  partager les avis et le dossier de données plutôt qu'une nouvelle crate.
  Approuver demande une analyse en mémoire : on approuve exactement ce qui a
  été vu.
- Tout effacer : les copies mises de côté (`….illisible-…`) et les
  analyses d'un format plus récent sont aussi supprimées (demande explicite).
  Le journal technique et les données de la WebView ne sont pas effacés ;
  le front n'a aujourd'hui aucune préférence dans `localStorage` (préfixe
  réservé `diwall.`). La tâche de rappel (VIG-70) est supprimée
  en premier.
- tauri-plugin-opener : ajouté comme demandé (tire `zbus` sous Linux
  seulement). Alternative sans dépendance si la taille de l'exe devient
  critique : lancer `explorer.exe <url>` depuis Rust.
- Captures existantes (`docs/captures/refonte/`) prises avant l'ajout de la
  section : la barre latérale n'y montre pas encore « Accès à distance ».

## Rappel mensuel et contestation (VIG-70, VIG-63)

- `schtasks /XML` plutôt que l'API COM : aucune dépendance ni `unsafe`,
  et seul le XML fixe `StartWhenAvailable` (rattrapage si le PC était
  éteint), l'absence de limite de durée et le lancement sur batterie.
  Création sans élévation par un compte standard, avec `InteractiveToken`
  et sans `<UserId>` : définition acceptée par le Planificateur (validation
  seule, machine Windows de la CI, 29/12/2026). Jusqu'à la 0.1.7,
  l'activation échouait toujours : Diwall gardait le fichier XML ouvert
  pendant l'appel à `schtasks`. Création réelle à confirmer sur un poste.
- Cible mémorisée plutôt que relue : `schtasks /Query /XML` écrit dans
  la page de code de la console ; un chemin accentué y serait illisible. On
  compare donc l'exe courant à la cible enregistrée dans
  `rappel.json`, et on vérifie seulement l'existence de la tâche
  (code de sortie). Une tâche modifiée à la main dans le Planificateur n'est
  pas détectée.
- Pas de notification Windows (toast) : la spec parle de « notification
  Windows ». La tâche relance Diwall, qui analyse et affiche le bandeau
  « Analyse mensuelle » : c'est la notification. Un toast demanderait un
  AppUserModelID enregistré (raccourci dans le menu Démarrer), contraire à
  l'exe portable sans installation. À confirmer.
- Exe déplacé : réparé au lancement suivant de l'exe. Tant qu'il n'est
  pas relancé, la tâche échoue sans bruit ; aucun « lien de repli » n'est
  possible sans exe à lancer. Depuis un dossier temporaire (exe ouvert dans
  une archive zip), l'activation est refusée et la tâche n'est pas
  redirigée.
- Jour du rappel : jour d'activation, borné à 28 ; 11 h locale.
- Dépôt privé : *résolu en 0.1.1 (2026-12-15)* : le formulaire est
  publié dans le dépôt public `Diwall-releases`, vers lequel pointe
  `PREFIXE` ; le site y renvoie les éditeurs d'extensions. Texte d'origine :
  le lien « Signaler une erreur » ouvre un modèle d'issue
  du dépôt `ValentinBertho/Diwall`, aujourd'hui privé : seules les
  personnes qui y ont accès peuvent l'utiliser, et le critère « formulaire
  public pour les éditeurs d'extensions » n'est pas tenu. Pistes : rendre le
  dépôt public (ou un dépôt public dédié aux signalements), ou un formulaire
  sur le site (`https://site-production-33e8e394.up.railway.app`, chantier
  distinct) qui ne transmettrait que les mêmes champs. Le mécanisme
  (préfixe exact, paramètres en liste blanche) se transpose en changeant
  `PREFIXE` dans `src-tauri/src/contestation.rs`.
- Éléments contestables : extensions et outils d'accès à distance
  seulement. Une entrée de démarrage n'a pas d'identifiant public (son
  identité est un chemin local) : on ne propose pas de la contester.
- Libellé du pied de fenêtre : devenu « Aucune modification sans votre
  accord » avec les actions d'écriture (VIG-23/15) ; couvre aussi le rappel.

## Écritures réversibles (VIG-23, VIG-15)

Décisions prises :

- Désactiver, jamais supprimer. Diwall écrit la valeur `StartupApproved`
  que le Gestionnaire des tâches utilise ; l'entrée `Run` ou le raccourci
  restent en place. L'utilisateur peut aussi réactiver depuis le
  Gestionnaire des tâches.
- Verdict inchangé pour une entrée désactivée (elle peut être réactivée
  par n'importe quel programme), comme pour les extensions désactivées. Le
  motif reste affiché ; l'état est visible dans les propriétés.
- Attribut `etat` posé seulement si Windows a enregistré un état, pour ne
  pas faire apparaître un « changement » sur toutes les entrées à la mise à
  jour de Diwall.
- HKCU par le processus normal, HKLM par le processus élevé. Le HKCU du
  processus élevé peut être celui d'un autre compte (administrateur qui
  saisit son mot de passe) : il ne reçoit jamais d'opération HKCU.
- Un plan élevé = une opération = une invite UAC.
- « Tout effacer » conserve `sauvegardes\` : sans elles, les actions ne
  pourraient plus être annulées depuis Diwall. Le dialogue le dit.
- Pas d'écriture sans dossier de données (pas de sauvegarde possible).

À vérifier sur un vrai poste :

- Format `StartupApproved` : 12 octets, premier octet pair = activée
  (`02`, parfois `06`), impair = désactivée (`03`, parfois `07`), octets 4 à
  11 = FILETIME de la désactivation. Documenté par l'observation, pas par
  Microsoft. Vérifier aussi que `StartupApproved\Run32` sous HKCU est
  bien pris en compte pour les entrées `HKCU\Software\WOW6432Node\…\Run`
  (cas rare) et que le Gestionnaire des tâches reflète l'état écrit.
- Prise en compte de la liste de blocage par Chrome, Edge et Brave sans
  redémarrage du navigateur (en principe au prochain rechargement des
  stratégies, `chrome://policy`).
- Invite UAC et code de sortie du processus élevé en conditions réelles.

Questions :

- Firefox exclu du blocage. Sa stratégie `ExtensionSettings` est un JSON
  unique (`REG_MULTI_SZ` ou `REG_SZ`) : il faudrait le fusionner sans perdre
  les réglages existants, et restaurer exactement l'ancienne valeur. Faisable
  avec la même mécanique (valeur avant/après exacte), à décider.
- Tâches planifiées : les désactiver demanderait le planificateur de
  tâches (COM ou `schtasks /Change /Disable`). Hors périmètre de cette
  version.
- Blocage en HKCU (sans élévation) : Chrome lit aussi les stratégies
  utilisateur, mais elles sont plus faciles à défaire par un logiciel
  malveillant. Choix actuel : HKLM uniquement.
- Sauvegardes orphelines : une action « Interrompue » (échec dont le
  retour arrière n'a pas abouti) reste listée et annulable ; faut-il aussi
  proposer de l'oublier sans rien écrire ?

## Site et mise à jour en ligne (VIG-83, VIG-61, VIG-71, VIG-72), 14/12/2026

- Domaine. Le site et la base sont servis par Railway sous
  `site-production-33e8e394.up.railway.app`. Cette adresse est compilée
  dans l'exe (`telechargement::URL_BASE`) : en changer impose de publier
  une nouvelle version, et les exe déjà distribués continueraient de
  l'interroger. Choisir et brancher un domaine propre au projet (question 4
  de la spec) avant la v1 publique ; garder ensuite l'ancienne adresse
  en service le temps que les anciennes versions disparaissent.
- Où héberger l'exe publiquement ? *Tranché (2026-12-15), puis
  2026-12-16 : le dépôt du code est public, sous GPL-3.0-or-later (voir
  « Licence » dans le README) ; les releases restent publiées à part.*
  Décision d'origine : le code reste privé, les releases sont publiées dans le dépôt public dédié
  `ValentinBertho/Diwall-releases` par `release.yml` (jeton à grain fin
  limité à ce dépôt, environnement `release`). Le lien « Télécharger » du
  site pointe vers `Diwall-releases/releases/latest`. `latest.json` (mise à
  jour automatique) y sera publié au même endroit le jour venu.
- Empreinte SHA-256 sur le site. Les pages portent des marqueurs
  `data-champ="version"` et `data-champ="sha256"` ; à mettre à jour à la
  main à chaque version (ou par une étape de `release.yml`, à écrire quand
  l'hébergement de l'exe sera choisi).
- Journaux de la plateforme. Caddy n'écrit aucun journal d'accès, mais
  le proxy de Railway garde ses journaux HTTP (adresse IP, chemin) pendant
  une durée fixée par Railway. Écrit dans la politique de confidentialité ;
  un CDN de fichiers statiques sans journal serait plus fidèle à l'ADR 0003.
- Proxy d'entreprise. Le client ne lit aucun réglage de proxy (ni
  variables d'environnement, ni WinHTTP/WinINet) : derrière un proxy
  obligatoire, la mise à jour échoue proprement (« site injoignable »).
  Faut-il lire la configuration de proxy du système ?
- Contestation depuis le site. *Résolu en 0.1.1* : lien direct vers le
  formulaire public de `Diwall-releases`. Texte d'origine : le site renvoie au bouton « Signaler une
  erreur » de l'application (VIG-63, chantier parallèle). Un éditeur
  d'extension qui n'utilise pas Diwall n'a pas de canal public tant que le
  dépôt est privé : adresse de contact ou formulaire public à prévoir.
- Statistiques (VIG-71, VIG-72) : décision, ne pas les implémenter.
  `CLAUDE.md` §1 (« Aucune donnée ne quitte l'ordinateur… Pas de
  télémétrie, pas de backend ») prime sur la spec §8 et §10. Même
  facultatives et anonymes, elles demanderaient un service de collecte, un
  identifiant (même aléatoire) et contrediraient le discours « Diwall ne
  parle à personne » au moment où l'utilisateur jauge sa confiance.
  Alternative sans télémétrie pour suivre l'usage : compter côté
  hébergeur, sans identifiant, les téléchargements de l'exe (compteur des
  releases) et de la base (nombre de requêtes sur
  `/reputation/v1/base.json` par jour, agrégé, si la plateforme le permet
  sans journal individuel). Cela donne un ordre de grandeur des
  utilisateurs actifs qui ont activé la mise à jour, pas de rétention à
  30/90 jours : les cibles de la spec §10 sont à reformuler en conséquence.
- `module.accesDistance` : *résolu avec le module Réglages* (traduction ajoutée). Texte d'origine : la ligne du module d'accès à distance dans
  « Détails de l'analyse » affiche la clé brute (traduction
  `module.accesDistance` absente, constat antérieur à ce chantier, visible
  sur la capture `mise-a-jour-base-*`).

## Réglages modifiés (hors spec), 16/12/2026

Module ajouté à la suite de l'analyse fonctionnelle : il n'a pas de clé
`VIG-…`. Sept contrôles en lecture seule, un élément chacun (genre
`reglageSysteme`, section « Réglages »). Points à confirmer sur un vrai
Windows avant de s'y fier :

- Certificats racine d'origine. La liste des empreintes que Windows
  place lui-même dans `HKLM\…\SystemCertificates\ROOT` (et quelques
  autorités publiques qui s'y retrouvent parfois) est tenue de mémoire dans
  `crates/reglages/src/certificats.rs`. Une empreinte manquante donne un
  faux « À vérifier » ; à relever sur plusieurs postes neufs (Windows 10 et
  11, plusieurs fabricants) puis à déplacer dans la base de réputation pour
  la tenir à jour sans nouvelle version.
- Exclusions de Windows Defender. Depuis Windows 10 1909 environ, la
  clé `Exclusions` n'est lisible qu'en administrateur : sans élévation,
  l'élément est « non évalué » et nommé sous la phrase de fin, sans la
  retirer (D14). Mesuré : refusée sur Windows 11 et Server 2025, lue sur
  Server 2022.
- État de Defender hors stratégies. Seules les stratégies
  (`SOFTWARE\Policies\Microsoft\Windows Defender`) sont lues : un antivirus
  tiers met Defender en veille légitimement, et les valeurs locales sont
  protégées par la protection anti-falsification. Lire l'état réel
  demanderait WMI (`MSFT_MpComputerStatus`), plus lourd.
- Résolveurs DNS connus. Liste embarquée (Google, Cloudflare, Quad9,
  OpenDNS, AdGuard, DNS0.eu, FDN). Les adresses privées (box, VPN
  d'entreprise) ne sont jamais signalées. Candidate, elle aussi, à la base
  de réputation.
- Fichier `hosts`. Les blocages (vers `0.0.0.0` ou la boucle locale)
  sont acceptés, sauf s'ils visent un site de sécurité (Windows Update,
  éditeurs d'antivirus) ; les redirections vers une adresse publique sont
  « À vérifier ». Les listes de blocage de télémétrie Microsoft ne sont pas
  signalées (domaines distincts de ceux des mises à jour).
- Pages imposées. Les extensions imposées par stratégie restent
  signalées par le module Extensions ; ce module ne lit que la page
  d'accueil, la nouvelle page, le moteur de recherche et les pages de
  démarrage (Chrome, Edge, Brave, Firefox). Opera et Vivaldi ne sont pas
  couverts.
- Aucune action de correction. Rétablir un réglage serait une écriture
  système hors de la liste fermée de `crates/ecriture` : le module guide
  l'utilisateur (étapes dans le volet) sans rien modifier.

## Cahier des évolutions, 16/12/2026

Le cahier des charges des évolutions (lots 1 à 3) est versionné dans
[`cahier-evolutions.md`](cahier-evolutions.md). Ses décisions et écarts y
sont tenus en fin de document : principe 2 reformulé (« Rien sans revue
explicite, tout est annulable », décision D1), nouveauté signalée dans
Changements plutôt qu'en « À vérifier », sécurité du référentiel commun,
information des salariés en mode parc, PDF par impression du HTML, mode
portable. Le schéma du rapport partageable est proposé dans
[`schema-rapport.md`](schema-rapport.md), avec ses questions ouvertes (§8).

## Refonte visuelle, 17/12/2026

Questions laissées ouvertes par la passation de design
([`design/README.md`](design/README.md)) :

- Compteur « À vérifier ». Il compte des entrées, pas des éléments :
  une même extension présente dans deux profils compte deux fois. Le
  rapport exporté garde lui aussi une carte par profil (la maquette n'en
  montrait qu'une, avec la liste des profils). Regrouper dans l'application changerait le
  sens des chiffres de la navigation et de la vue d'ensemble. Tranché le
  22/12/2026 (D9) : le bilan et le rapport regroupent les profils.
- Entrée de démarrage renommée par une mise à jour. Une tâche dont seul
  le numéro de version change dans le nom (`GoogleUpdaterTaskUser159…` →
  `160…`) apparaît comme disparue puis nouvelle. Une règle de
  rapprochement l'afficherait comme une mise à jour ; elle touche le calcul
  de l'écart (crate `historique`), pas l'affichage.
- Navigation compacte à 1180 px. Retenu tel que proposé : en dessous de
  1180 px de large, la barre latérale passe en icônes (64 px). La fenêtre
  s'ouvre désormais en 1200 × 720 (au lieu de 1040 × 720) pour garder les
  libellés au premier lancement tout en tenant sur un écran de 1366 × 768.
  À confirmer sur un écran réel en 125 et 150 %.

## Bilan et parcours guidé, 22/12/2026

- ESU de Windows 10. La date de fin (12 octobre 2027) est dans la table
  embarquée. Diwall prend la plus récente de cette table et de celle de la
  base publiée ; la publication reprend désormais la table embarquée.
- Autre administrateur ancien. Le seuil de 30 jours s'appuie sur la date
  de création du dossier du profil. Il est couvert par un test, pas vérifié
  sur un vrai PC à deux comptes.
- État de l'antivirus. Lu auprès du Centre de sécurité de Windows ; à
  vérifier sur des PC équipés d'un antivirus tiers.
- Signature. Le job `signer` de la release n'a jamais tourné.

## Langue et base, 29/12/2026

- Textes hors de l'interface. Le nom et la description de la tâche de rappel,
  le filtre des boîtes de fichiers et le message de démarrage impossible
  restent en français. Les noms d'extensions sont lus d'abord en français.
- Retraits de la boutique. La base ne contient encore aucune observation de
  retrait. Elles ne servent plus au verdict « À retirer ».

## Accès à distance et verdicts, 30/12/2026

Onze outils ajoutés d'après [LOLRMM](https://github.com/magicsword-io/LOLRMM)
(relevé du 30/12/2026), marqués `aVerifier` : aucun n'a été essayé sur un vrai
poste. Attributs laissés vides, faute de source :

- Nom affiché dans les programmes installés : aucun, sauf Atera
  (`AteraAgent`, nom de produit de son installateur).
- Nom de service : seulement Action1 (`A1Agent`) et Atera (`AteraAgent`),
  confirmés par une clé de registre. Pour MeshCentral et AnyViewer, LOLRMM
  donne le nom vu dans le journal d'événements, qui peut être le nom affiché.
- Éditeur : inconnu pour ToDesk. Pour MeshCentral, l'agent est signé par
  celui qui l'installe ; le certificat cité n'est pas celui du projet.
- NinjaOne : seul « NinjaOne LLC » est attesté comme signataire. Une version
  signée sous l'ancien nom serait dite « signée par un autre éditeur ».
- Fichiers au nom trop courant (`RCService.exe`, `vhost.exe`,
  `Remote Access.exe`…) : absents du catalogue. Le service d'AnyViewer est
  reconnu à son éditeur et à `AnyViewer.exe` dans le même dossier ; les
  programmes de SimpleHelp, à leur signataire.
- NetSupport signe aussi des logiciels pour les écoles et des messages
  d'alerte. Sa signature suffit quand même, car `client32.exe` renommé est une
  attaque connue ; un de ces logiciels serait donc pris pour NetSupport Manager.

Limites connues :

- Un outil lancé par un raccourci du dossier Démarrage ou par une tâche
  planifiée n'est pas dit « démarre avec Windows » : seuls les services et les
  clés `Run` comptent.
- Un fichier que OneDrive garde en ligne n'est pas ouvert, pour ne pas le
  télécharger. Il est reconnu à son nom, sa signature reste inconnue. Pas
  encore essayé avec un vrai OneDrive.
- Après la mise à jour de Diwall, les services tiers rangés sous `C:\Windows`
  apparaissent une fois comme nouveaux dans « Ce qui a changé ».
- Un ancien programme (jusqu'à la 0.3.0) reçoit les nouveaux outils par la
  liste signée, sans les reconnaître à leur service.
- Vérifier la signature des services de Windows allonge l'analyse. Mesuré le
  30/12/2026 sur les machines de GitHub (241 services sous `C:\Windows`),
  durée cumulée des modules Démarrage, Accès à distance et Programmes et
  services : premier passage après l'allumage de 10 à 15 s avant, de 24 à 27 s
  après ; passages suivants de 1,0 à 1,5 s avant, 3,2 s après. Ces modules
  tournent en parallèle dans l'application : l'attente réelle est plus courte,
  elle n'a pas été mesurée. L'objectif de 5 s du cahier n'était déjà pas tenu
  au premier passage.

## Raisons et clés sensibles, 31/12/2026

- Débogueur signé posé sur un outil d'accessibilité (`cmd.exe` à la place de
  `sethc.exe`) : tranché, « À vérifier » (D20). Le remplacement du fichier
  lui-même dans `System32`, sans débogueur, n'est pas contrôlé.
- Débogueurs filtrés par chemin (`UseFilter`, sous-clés numérotées) et
  `SilentProcessExit` : pas lus.
- Après la mise à jour de Diwall, une entrée `Winlogon`, IFEO ou
  `AppInit_DLLs` déjà présente apparaît une fois comme nouvelle dans « Ce qui
  a changé ».
- `AppInit_DLLs` n'a pas d'effet quand le démarrage sécurisé est actif. Diwall
  ne le vérifie pas : il dit seulement si Windows est réglé pour les charger.
- Une des 9 221 extensions de la base est signalée sans motif par sa source :
  elle garde la phrase générale (« signalée comme risquée »).

## Services, 02/01/2027

- Commande de récupération (`FailureCommand`), lancée quand un service
  s'arrête en erreur : pas lue.
- Un outil de Windows renommé, ou absent de la liste des relais, est encore
  jugé sur sa seule signature (limite de D11).
- Pilotes : toujours hors de la liste.
- Un service qui lance un script ou part du dossier temporaire est « À
  vérifier », mais sans urgence, comme au démarrage. À trancher : le passer en
  « à régler maintenant ».
