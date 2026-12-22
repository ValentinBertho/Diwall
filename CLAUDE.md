# CLAUDE.md — gabarit d'application de bureau locale (Rust + Tauri 2 + Vue)

> Gabarit tiré de l'architecture de **Purgatorius** (Go + Wails), transposé
> en Rust + Tauri 2. On garde les concepts qui ont fait leurs preuves et on
> corrige les faiblesses relevées dans `choix-techniques.md`. À copier à la
> racine d'un nouveau projet, puis remplacer `<app>` (nom en minuscules),
> `<App>` (nom affiché), `<identifiant>` (ex. `org.exemple.app`) et
> `<protocole>` (client du service distant). Les parties propres au domaine
> sont à réécrire ; le reste est la règle commune.

## 1. Ce qu'est le projet

Une application de bureau **locale, sans serveur tiers**, distribuée par
système (macOS universel, Windows x64/ARM64, Linux x64/ARM64). Elle se
connecte à un service distant (`<service>`) pour en lire les données, les met
en cache localement, les présente dans une interface riche, et n'effectue sur
le service distant qu'un **petit nombre d'actions d'écriture explicites,
vérifiées et réversibles**.

Principes non négociables :

- **Aucune donnée ne quitte l'ordinateur** en dehors des échanges avec le
  service visé. Pas de télémétrie, pas de backend.
- **Lecture seule par défaut** vis-à-vis du service distant. Toute écriture
  est isolée dans un module dédié (`ecriture.rs`) et passe par une étape de
  revue côté utilisateur.
- **Les secrets vont dans le coffre du système**, jamais dans un fichier de
  config, un journal ou un message d'erreur.
- **On ne stocke que le nécessaire** (métadonnées, pas les contenus).
- **Toute opération longue est annulable et reprend où elle s'est arrêtée.**
- **Le front n'a que les permissions dont il a besoin** (capabilities Tauri
  minimales).

## 2. Pile technique

| Couche | Choix | Raison |
|---|---|---|
| Langage back | Rust stable (version figée dans `rust-toolchain.toml`) | sûreté mémoire, erreurs typées, binaire natif |
| Fenêtre | Tauri 2 (WebView du système) | binaire léger, commandes/événements typés, modèle de permissions |
| Asynchrone | `tokio` (runtime de Tauri, `tauri::async_runtime`) | E/S réseau, annulation par `CancellationToken` (`tokio-util`) |
| Front | Vue 3 (`<script setup>`) + Vite + **TypeScript** | contrats Rust↔TS vérifiés à la compilation |
| Bindings | `tauri-specta` (+ `specta`) | génère `bindings.ts` (commandes, événements, types) |
| Base locale | SQLite via `rusqlite` (feature `bundled`) | SQLite embarqué, pas de dépendance système, API synchrone simple |
| Migrations | `rusqlite_migration` (ou `user_version` maison) | migrations incrémentales **dès la v1** |
| Secrets | crate `keyring` v3 (`apple-native`, `windows-native`, `sync-secret-service`) + repli fichier 0600 sous Linux | voir §6 |
| Réseau | `tokio-rustls` + `rustls-platform-verifier` (ou `webpki-roots`) | TLS sans OpenSSL, compilation croisée simple |
| Erreurs | `thiserror` (bibliothèques), jamais `anyhow` à la frontière des commandes | codes d'erreur stables pour le front |
| Journal | `tracing` + `tauri-plugin-log` (fichier + rotation) | journal lisible hors console |
| Fenêtre persistante | `tauri-plugin-window-state` | remplace le code maison de positionnement |
| Mises à jour | `tauri-plugin-updater` (signature minisign) | absent de Purgatorius, à prévoir dès le départ |
| Dessin intensif | Canvas 2D + `d3-hierarchy` (calcul seul) | performances sur des milliers de blocs |
| Polices | `@fontsource` embarquées | aucun appel réseau au rendu |

Dépendances : **le moins possible**. Avant d'en ajouter une, vérifier que la
bibliothèque standard ou quelques dizaines de lignes ne suffisent pas. Toute
nouvelle crate passe `cargo deny check` (licences, avis de sécurité,
doublons). Pas de plugin Tauri « fourre-tout » (`fs`, `shell`, `http`) si une
commande Rust ciblée suffit.

## 3. Arborescence (workspace Cargo)

```
Cargo.toml               # [workspace] : membres, versions communes ([workspace.dependencies]), lints communs
rust-toolchain.toml      # version de Rust figée + composants (clippy, rustfmt) + cibles
deny.toml                # politique cargo-deny
package.json             # front (Vite, Vue, TS, Vitest) ; version de l'app = source unique
crates/                  # cœur métier : AUCUNE dépendance à tauri
  store/                 #   E/S fichiers génériques, confinées au dossier de données
  comptes/               #   registre JSON (travail/comptes.json), sans secret
  secrets/               #   coffre OS + repli, modules #[cfg(target_os = ...)]
  cache/                 #   SQLite : schéma, migrations, requêtes, agrégations
  <protocole>/           #   client du service distant (lecture) + src/ecriture.rs
    src/test_serveur.rs  #   faux serveur en mémoire (feature "test-serveur" ou #[cfg(test)])
  synchro/               #   orchestration lecture distante → cache, action d'écriture
src-tauri/               # crate de l'application : SEULE couche qui connaît Tauri
  Cargo.toml
  tauri.conf.json        # identifiant, fenêtre, CSP, bundle, updater
  capabilities/
    default.json         # permissions accordées à la fenêtre principale (minimales)
  icons/
  build.rs               # tauri_build::build()
  src/
    main.rs              # fn main() { <app>_lib::run() }
    lib.rs               # Builder : plugins, état géré, commandes, événements, export des bindings
    etat.rs              # struct Etat (géré par Tauri) + sessions par compte
    erreur.rs            # ErreurCommande { code, detail } sérialisable
    commandes/           # un fichier par groupe de commandes (comptes, synchro, carte...)
    evenements.rs        # événements typés (tauri-specta)
src/                     # front
  main.ts, App.vue       # App.vue = aiguillage des écrans (pas de vue-router)
  bindings.ts            # GÉNÉRÉ par tauri-specta, versionné, ne pas éditer à la main
  ecrans/                # un composant par écran plein
  composants/            # composants réutilisables
  composables/           # logique d'écran extraite (useNavigation, useSelection...)
  lib/                   # modules purs : format, couleurs, i18n, clavier, disposition...
  locales/               # fr.json, en.json
  style.css              # jetons CSS, thème clair/sombre via prefers-color-scheme
scripts/                 # ci-local.sh (act), utilitaires
.github/workflows/       # ci.yml (matrice 5 cibles), release.yml (sur tag vX.Y.Z)
```

Règles de dépendance entre crates (pas de cycle, sens unique) :

```
src-tauri  →  synchro  →  <protocole>, cache
src-tauri  →  comptes, secrets, cache, store
cache, comptes, secrets  →  store
store  →  (std + tempfile uniquement)
```

`src-tauri` est la seule crate qui dépend de `tauri`. Tout le reste se teste
avec `cargo test` sans fenêtre ni WebView (et donc sans WebKitGTK en CI pour
ces crates).

## 4. Données locales

Dossier racine : `app.path().app_local_data_dir()` (créé en 0700), soit :

- macOS : `~/Library/Application Support/<identifiant>`
- Windows : `%LOCALAPPDATA%\<identifiant>` (pas le profil itinérant)
- Linux : `$XDG_DATA_HOME/<identifiant>` sinon `~/.local/share/<identifiant>`

Le chemin est résolu **une fois** dans `src-tauri` puis **injecté** dans les
crates (`Store::new(racine)`). Aucune variable globale : les tests passent un
`tempfile::TempDir` et peuvent tourner en parallèle.

Deux sous-arbres à la sémantique distincte :

- `cache/` : **re-dérivable** depuis le service. Peut être effacé et recréé
  sans perte (fichier corrompu → on recrée et on resynchronise).
- `travail/` : **travail de l'utilisateur**, jamais effacé silencieusement.
  Fichier illisible → mis de côté sous `<nom>.illisible-<horodatage>` et
  l'utilisateur est averti (événement + getter, car l'avis peut survenir
  avant que le front n'écoute).

Par entité (compte…) : `cache/comptes/<id>/…` et `travail/comptes/<id>/…`, où
`<id>` = 12 premiers caractères hexa du SHA-256 (`sha2`) de l'identifiant
normalisé (déterministe, jamais d'adresse en clair dans un nom de fichier).

Règles d'E/S (crate `store`) :

- Chemins **relatifs** typés (`CheminRelatif`), toujours confinés : refuser
  `Component::ParentDir`, `RootDir`, `Prefix` et le chemin vide. Les
  identifiants venant du front passent par là.
- Écriture **atomique** : `NamedTempFile::new_in(dossier)` → `write_all` →
  `sync_all` → `persist` → `sync_all` du dossier (hors Windows). Permissions
  0600 (`#[cfg(unix)]`).
- Sous Windows, réessayer `rename`/`remove_file` sur
  `ERROR_SHARING_VIOLATION` / `ERROR_LOCK_VIOLATION` / `ERROR_ACCESS_DENIED`
  (antivirus, indexeur), 10 essais espacés de 100 ms.
- Un fichier présent mais indécodable n'est **jamais réécrit** (on perdrait
  les autres entrées).

SQLite (`rusqlite`, feature `bundled`) :

- Une base par entité. Données utilisateur (`travail/`) dans une base
  séparée rattachée par `ATTACH DATABASE ... AS travail` à l'ouverture de
  chaque connexion.
- Pragmas à l'ouverture : `journal_mode=WAL`, `synchronous=NORMAL`,
  `busy_timeout=5000`, `foreign_keys=ON`. Transactions d'écriture en
  `TransactionBehavior::Immediate`.
- Connexions distinctes pour la synchro (écriture) et l'IHM (lecture) ; WAL
  permet de lire pendant l'écriture. `rusqlite::Connection` n'est pas `Sync` :
  la garder derrière un `Mutex` et l'utiliser dans
  `tauri::async_runtime::spawn_blocking`, jamais dans une tâche async.
- **Migrations incrémentales pour les deux bases dès la v1**
  (`PRAGMA user_version`). On n'édite jamais une migration publiée. Base plus
  récente que l'appli : cache → recréé ; base `travail` → refus d'ouverture
  avec erreur claire (jamais d'effacement).
- `PRAGMA quick_check` sur la petite base `travail` à l'ouverture.
- Aucune saisie du front ne va telle quelle dans le SQL : colonnes/axes en
  **`enum` Rust** désérialisé depuis le front (la liste blanche est le type
  lui-même), valeurs en paramètres, lots de ≤ 500 paramètres.

## 5. Back-end : la crate `src-tauri`

- **Commandes** : `#[tauri::command] #[specta::specta]`, `async` quand elles
  font de l'E/S, nommées comme des actions (`lancer_synchro`,
  `mettre_a_la_corbeille`, `etat`). Elles restent **minces** : validation,
  appel d'une crate métier, conversion d'erreur.
- **Types exposés** : structs dédiées `#[derive(Serialize, Deserialize,
  specta::Type)]` avec `#[serde(rename_all = "camelCase")]` (`CompteVue`,
  `EtatApp`). **Jamais de secret** dans une vue.
- **Erreurs** : chaque crate a son `enum Erreur` (`thiserror`). À la
  frontière, conversion en `ErreurCommande { code: CodeErreur, detail: String
  }` sérialisable, avec un `enum CodeErreur` stable (`Ecart`,
  `Numerotation`, `Authentification`…) ; le texte affiché est traduit côté
  front. Aucun `unwrap()`/`expect()` hors tests et hors invariants prouvés.
- **Opérations longues** : `tauri::async_runtime::spawn`, avancement poussé
  par **événements typés** (`tauri-specta` `Event`) : `SynchroProgression`,
  `SynchroTerminee`, `CorbeilleFin`… Annulation par `CancellationToken`.
- **État** : `app.manage(Etat)`. `Etat` contient un registre
  `Mutex<HashMap<IdCompte, Arc<SessionCompte>>>` ; chaque `SessionCompte`
  porte son propre verrou, sa connexion de lecture, l'opération en cours
  (jeton d'annulation + dernier avancement) et un drapeau « suppression en
  cours ». On évite ainsi l'objet-dieu à quatre maps de Purgatorius.
- Ne **jamais** tenir un `std::sync::Mutex` à travers un `.await` (clippy
  `await_holding_lock`). Revérifier l'état sous verrou après toute étape
  longue faite hors verrou.
- Toute opération en cours expose une commande de lecture
  (`corbeille_en_cours(id)`) pour qu'un écran recréé retrouve l'avancement.
- Fermeture : sur `RunEvent::ExitRequested`, annuler les jetons ; la reprise
  au lancement suivant doit être naturelle.
- Points d'injection pour les tests : traits (`trait Connecteur`, `trait
  Coffre`, `trait Emetteur`) passés aux crates, implémentations réelles
  branchées dans `lib.rs`.

Journal : `tauri-plugin-log` vers le dossier de logs de l'app, rotation
(`RotationStrategy::KeepOne`, 1 Mo). On y écrit identifiants techniques,
étapes, chiffres ; **jamais** mot de passe, adresse de correspondant ni
contenu utilisateur. Les types contenant un secret implémentent `Debug` à la
main (ou utilisent `secrecy::SecretString`) pour qu'un `{:?}` ne le fuie pas.

Fenêtre : `tauri-plugin-window-state` (taille, position, maximisée). Fenêtre
créée `visible: false` puis affichée une fois l'état restauré. Variable
`<APP>_THEME=clair|sombre` lue au démarrage pour forcer le thème
(`WebviewWindow::set_theme`) en test.

## 6. Sécurité Tauri

- **Capabilities minimales** (`src-tauri/capabilities/default.json`) : la
  fenêtre principale n'a que `core:default`, les événements, et les
  commandes de l'application. Pas de `fs`, `shell` ou `http` côté JS.
- **CSP stricte** dans `tauri.conf.json` (`default-src 'self'`, pas de
  `unsafe-eval`, `connect-src ipc: http://ipc.localhost`). Aucune ressource
  distante dans le front.
- Les liens externes (aide, page de création de mot de passe) s'ouvrent via
  une commande Rust qui vérifie une **liste blanche d'URL** avant
  `tauri-plugin-opener`.
- Toute entrée venant du front est traitée comme non fiable : identifiants
  validés (format hexa à 12 caractères), chemins confinés, énumérations
  fermées.

## 7. Secrets

- API de la crate : `ecrire(&cle, &SecretString)`, `lire(&cle) ->
  Result<SecretString, ErreurSecret>` avec `ErreurSecret::Absent` distinct de
  `ErreurSecret::CoffreIndisponible`, `supprimer(&cle)`. `Cle { id, adresse
  }`.
- `keyring` v3 avec backends natifs : Trousseau via l'API Security
  (`apple-native`, élément propriété de l'appli), Gestionnaire
  d'identification (`windows-native`), Secret Service (`sync-secret-service`
  + `crypto-rust`).
- Linux sans Secret Service : repli fichier 0600 dans `travail/`, **signalé à
  l'IHM** (`etat().coffre_repli`). Le fichier de repli, s'il existe, est lu en
  premier ; une écriture réussie dans le coffre le supprime.
- Distinguer **« absent »** de **« coffre indisponible »** : on ne redemande
  pas un mot de passe parce que le coffre est verrouillé.
- Logique de repli derrière un `trait Coffre`, testée partout avec un faux
  coffre en mémoire. Les tests n'utilisent **jamais** le vrai coffre.

## 8. Client du service distant

- Si aucune crate ne gère les extensions nécessaires, écrire un **client
  minimal** sur `tokio` + `tokio-rustls`, non concurrent (une commande à la
  fois, `&mut self`), générique sur `AsyncRead + AsyncWrite` pour être branché
  sur un `tokio::io::duplex` en test. Délais via `tokio::time::timeout`,
  annulation via `select!` sur le `CancellationToken`.
- Parseur de réponses **sans panique** sur entrée arbitraire et couvert par
  du fuzzing (`cargo fuzz`, cible dans `fuzz/`) ou `proptest`.
- Séparer strictement la lecture de l'écriture (`ecriture.rs`). La lecture
  n'a aucun effet de bord côté serveur (ex. IMAP : `EXAMINE` + `BODY.PEEK`).
- Identifier les objets distants par un identifiant **stable** (ex.
  `X-GM-MSGID`) et non par un numéro de session ; vérifier la validité de la
  numérotation avant toute écriture.
- Écriture par lots ; chaque lot appliqué est **immédiatement** reflété en
  local (interruption = état cohérent). Lot refusé : rejouer une fois après
  pause, puis couper en deux jusqu'à l'élément seul ; si rien ne passe,
  arrêter.
- Avant une écriture : vérifier que ce qui part est exactement ce que
  l'utilisateur a vu (sinon `CodeErreur::Ecart`, rien n'est envoyé).
- Synchro incrémentale : ne lire que ce qui manque (du plus récent au plus
  ancien), rattraper les modifications par compteur de changements
  (CONDSTORE ou équivalent), vider/recréer si la numérotation a changé.
- Un **faux serveur** en mémoire, avec pannes simulables (coupure après N
  lots, réponses parasites, lenteur, refus de mot de passe) et journal des
  commandes reçues.

## 9. Front-end

- TypeScript strict (`"strict": true`), vérifié par `vue-tsc --noEmit`.
- `App.vue` aiguille les écrans selon l'état renvoyé par `commands.etat()` ;
  pas de routeur. Recharger l'état après chaque action structurante.
- Appels back **uniquement via `bindings.ts`** (`commands.xxx`,
  `events.xxx.listen`), jamais `invoke('nom')` à la main. Désabonner les
  écouteurs (`unlisten`) dans `onUnmounted`.
- Réponses asynchrones obsolètes : compteur `jeton` incrémenté à chaque
  requête, réponse ignorée si `n !== jeton`.
- Ce qui part d'un élément affiché (action, détail) s'appuie sur le
  **contexte avec lequel il a été chargé**, pas sur l'état courant des filtres.
- Un écran au-delà de ~300 lignes : extraire la logique en composables.
- Rendu lourd en Canvas, **doublé d'une liste de boutons visuellement
  masquée** pour le clavier et les lecteurs d'écran. Respecter
  `devicePixelRatio`.
- Préférences purement visuelles : `localStorage` dans un `try/catch`. Tout
  le reste est persisté côté Rust.
- i18n : `locales/fr.json` et `locales/en.json`, fonction `t('cle', { n })`
  avec pluriels via `Intl.PluralRules` ; repli sur le français puis sur la
  clé. Un test vérifie que les deux fichiers ont les mêmes clés.
- Styles : jetons CSS dans `:root` + `@media (prefers-color-scheme: dark)`.
  Chiffres en police mono. Pas de framework CSS.
- Raccourcis : centraliser la détection Cmd/Ctrl par OS (`lib/clavier.ts`,
  OS fourni par `@tauri-apps/plugin-os` ou par `etat()`).

## 10. Conventions de code

- **Langue** : identifiants, commentaires, messages de commit et textes en
  français (décider dès le départ et s'y tenir). Identifiants Rust en ASCII
  (`snake_case`, sans accents) ; **commentaires avec accents**.
- Chaque crate commence par un `//!` qui explique son rôle, ses invariants et
  ce qu'elle ne fait PAS. Les commentaires expliquent **pourquoi**.
- `cargo fmt` et `cargo clippy --all-targets -- -D warnings` obligatoires.
  Lints de workspace : `unsafe_code = "forbid"` (hors crate `secrets` si
  besoin), `clippy::unwrap_used = "warn"`.
- Code spécifique OS : `#[cfg(target_os = "...")]` dans des modules dédiés,
  avec la logique commune testable sans `cfg`.
- Fonctions dépendantes de l'environnement : dépendances en paramètres
  (`dossier_base(os, getenv, home)`) pour tester tous les cas partout.
- Constantes ajustables par les tests (taille de lot, pause de rejeu) : champs
  d'une struct `Reglages` avec `Default`, pas de `static mut`.
- Textes d'interface : pas de point final sur libellés courts, pas de point
  d'exclamation.
- Commits et PR : aucune mention d'outil d'IA. Pas de ligne
  `Co-Authored-By`, `Claude-Session` ni « Generated with Claude Code » dans
  les messages de commit et les descriptions de PR.

## 11. Tests

- `cargo test --workspace` passe sur les 3 OS. Les crates de `crates/` ne
  nécessitent ni WebKit ni fenêtre.
- **Aucun test n'écrit dans les vraies données ni dans le vrai coffre** :
  racine en `TempDir`, coffre en mémoire, tous injectés.
- Tests de bout en bout du back via le faux serveur (`#[tokio::test]`) :
  synchro interrompue puis reprise, numérotation changée, lot refusé,
  suppression pendant une synchro…
- Tests sur données réelles : `#[ignore]` + variable d'env, lancés avec
  `cargo test -- --ignored`, jamais en CI, n'affichant que des durées et des
  comptes.
- Front : **Vitest** sur les modules purs de `lib/` (disposition, format,
  axes, i18n) et les composables.
- `bindings.ts` régénéré par un test (`export_bindings`) ; la CI échoue si le
  fichier versionné diffère (`git diff --exit-code`).

## 12. Commandes

```bash
npm ci                                       # dépendances front
npm run tauri dev                            # dev avec rechargement à chaud
npm run tauri build                          # build de la plateforme courante
npm run tauri build -- --target universal-apple-darwin   # macOS Intel + Apple Silicon
npm run tauri build -- --target aarch64-pc-windows-msvc  # Windows ARM64 (depuis x64)
cargo test --workspace                       # tests Rust
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all --check
cargo deny check
npm run test                                 # Vitest
npm run typecheck                            # vue-tsc --noEmit
scripts/ci-local.sh                          # rejoue le job Linux de la CI avec act
```

Prérequis : Rust (via `rust-toolchain.toml`), Node 22+, `@tauri-apps/cli` v2
en devDependency (pas d'installation globale). Linux : `build-essential
pkg-config libwebkit2gtk-4.1-dev libxdo-dev libssl-dev
libayatana-appindicator3-dev librsvg2-dev`. macOS : outils Xcode. Windows :
Build Tools MSVC + WebView2 (présent sur Windows 10/11).

## 13. CI et release

- `ci.yml` : sur push/PR `main`. Un job rapide Linux : fmt, clippy, deny,
  tests des crates, `vue-tsc`, Vitest, contrôle de `bindings.ts`. Puis
  matrice de build : linux-amd64, linux-arm64 (Ubuntu 22.04), macOS
  universel, windows-amd64, windows-arm64 (croisé, tests non rejoués). Cache
  `Swatinem/rust-cache` autorisé en CI.
- `release.yml` : sur tag `vX.Y.Z` strict. Jobs de compilation en
  `contents: read`, **sans cache** ; un seul job final en `contents: write`
  qui n'exécute aucun code du projet : télécharge les paquets, calcule
  `SHA256SUMS`, crée la release (brouillon complété puis publié ; une release
  déjà publiée n'est jamais modifiée), publie `latest.json` pour l'updater.
- Paquets : `.dmg` (macOS), installateur NSIS `.exe` (Windows), `.AppImage`
  et `.deb` (Linux).
- Version : **source unique** dans `package.json` ; `tauri.conf.json`
  (`"version": "../package.json"`) et les `Cargo.toml` (`version.workspace`)
  sont alignés par la CI depuis le tag.
- Updater : clé privée minisign dans un secret du dépôt, utilisée seulement
  par le job de signature ; clé publique dans `tauri.conf.json`.
- Signature de code : prévoir les secrets (certificat Apple Developer ID +
  notarisation, certificat Authenticode) même si on démarre sans ; sans eux,
  documenter dans le README la levée de Gatekeeper/SmartScreen.
- Actions épinglées par **SHA de commit** (version en commentaire),
  `persist-credentials: false`, permissions minimales.
- Dependabot mensuel (`cargo`, `npm`, `github-actions`) : mineures groupées
  par écosystème, majeures à part.

## 14. Avant de terminer une tâche

1. `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test --workspace`,
   `npm run typecheck` et `npm run test` passent.
2. Si une commande, un événement ou un type exposé a changé : régénérer
   `src/bindings.ts` et le committer.
3. Si une commande nouvelle est exposée : l'ajouter aux capabilities,
   rien de plus large.
4. Nouveaux textes ajoutés en **fr et en**.
5. Changement de schéma : **nouvelle migration**, jamais de modification
   d'une migration existante ; test d'ouverture d'une base de la version
   précédente.
6. Aucune donnée personnelle, aucun secret dans les journaux, erreurs ou
   `Debug`.
7. Toute nouvelle écriture distante : revue utilisateur, vérification
   d'identité des objets, lots, reprise, test avec le faux serveur.
8. Le README (installation, paquets non signés, compilation) reste à jour.
