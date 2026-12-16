# Diwall

Outil de sécurité grand public pour Windows, livré en **un seul exe portable,
sans installation ni droits administrateur**. Il répond à une question :
« Qu'est-ce qui a changé sur mon PC, et est-ce que c'est normal ? »

État : jalon **M0 (socle)** et début du **module Extensions**. L'exe liste les
navigateurs (Chrome, Edge, Brave, Firefox), tous leurs profils et leurs
extensions (Chromium et Firefox), les programmes lancés au démarrage, la
version de Windows, les logiciels d'accès à distance (AnyDesk,
TeamViewer…) et les réglages souvent détournés (protection et exclusions de
Windows Defender, proxy, DNS, fichier `hosts`, certificats racine ajoutés,
page d'accueil imposée). Il ne modifie rien sans votre accord et ne fait aucun appel
réseau, sauf à votre demande : la mise à jour de la base de réputation (un
`GET` HTTPS, désactivé par défaut), le lien vers cybermalveillance.gouv.fr du
guide « arnaque au faux support » et « Signaler une erreur » (formulaire
GitHub pré-rempli, relu avant ouverture, sans donnée personnelle : voir
[`docs/contestation.md`](docs/contestation.md)), ouverts dans votre
navigateur.

**Rappel mensuel** (désactivé par défaut, menu « … › Rappel mensuel… ») :
Diwall crée alors une tâche planifiée Windows à votre nom,
`\Diwall\Rappel mensuel`, sans droits administrateur, qui le relance une
fois par mois. Si vous déplacez l'exe, la tâche est corrigée au lancement
suivant ; « Tout effacer » la supprime.

- Spec produit : [`spec-v1-outil-securite-windows.md`](spec-v1-outil-securite-windows.md)
- Règles techniques : [`CLAUDE.md`](CLAUDE.md), choix de pile : [`docs/adr/0001-stack.md`](docs/adr/0001-stack.md)
- Suivi des critères d'acceptation : [`docs/suivi-criteres.md`](docs/suivi-criteres.md)
- Écarts et questions : [`docs/questions-ouvertes.md`](docs/questions-ouvertes.md)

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
« Exécuter quand même ».

### Ce que l'exe écrit

Sous `%LOCALAPPDATA%\Diwall\` : le journal technique (`journal\diwall.log`,
1 Mo maximum, sans donnée personnelle), l'historique des analyses
(`historique\scan-<horodatage>.json`, les 24 dernières, voir
`docs/adr/0002-historique.md`), les préférences (`preferences.json`), les
retraits d'extension demandés (`retraits.json`), les éléments que vous avez
reconnus (`approbations.json`), les sauvegardes des actions sur le système
(`sauvegardes\action-<id>.json`) et les données de la WebView. Un fichier
illisible est mis de côté (`….illisible-<horodatage>`), jamais effacé.
« Tout effacer… », dans le menu de la barre d'outils, supprime l'historique
et les approbations, mais garde les sauvegardes (sans elles, les actions ne
pourraient plus être annulées).

`docs/adr/0002-historique.md`), les éléments que vous avez reconnus
(`approbations.json`) et les données de la WebView. « Tout effacer… », dans
le menu de la barre d'outils, supprime l'historique, les approbations, `rappel.json` et la tâche de rappel mensuel. Une analyse
illisible est mise de côté (`….illisible-<horodatage>`), jamais effacée.
Les sauvegardes des actions (`sauvegardes\`) sont conservées pour pouvoir
les annuler. Rien à côté de l'exe, rien dans les profils de navigateur. Le
registre n'est modifié que par les actions que vous confirmez (ci-dessous).
La seule autre trace hors de ce dossier est la tâche planifiée du rappel
mensuel, si vous l'activez.

### Désactiver au démarrage, bloquer une extension

Deux actions modifient le système, toujours en trois temps : Diwall montre
**exactement** ce qu'il va écrire (clé, valeur, état actuel → nouvel état),
écrit seulement après confirmation, et peut tout annuler depuis la vue
**Actions**.

- **Désactiver au démarrage** (volet d'une entrée de démarrage) : comme le
  Gestionnaire des tâches, Diwall marque l'entrée désactivée
  (`…\Explorer\StartupApproved`) sans la supprimer. Entrées de votre compte :
  sans droits administrateur ; entrées communes (HKLM, dossier Démarrage
  commun) : l'invite Windows s'affiche. Non proposé pour `RunOnce`, les
  stratégies et les tâches planifiées.
- **Bloquer cette extension** (Options avancées, Chrome, Edge, Brave) :
  ajoute l'identifiant à la liste de blocage du navigateur
  (`HKLM\SOFTWARE\Policies\…\ExtensionInstallBlocklist`), au premier
  numéro libre, sans toucher aux autres valeurs. Demande les droits
  administrateur. Le navigateur affichera « Géré par votre organisation »
  tant que le blocage existe.

Garde-fous : l'état actuel est sauvegardé avant toute écriture ; juste avant
d'écrire, Diwall le relit et n'écrit rien s'il a changé depuis la revue ;
seule une liste fermée de clés peut être écrite (crate `ecriture`) ;
l'annulation remet la valeur d'origine à l'identique.

### Au lancement

S'il existe déjà une analyse, Diwall en lance une nouvelle dès l'ouverture
(annulable) et montre ce qui a changé. Au premier lancement, l'accueil
attend un clic sur « Analyser ». Préférence : menu « … » → « Analyser au
lancement ».

### Retirer une extension

Le volet de détail d'une extension propose « Ouvrir la page des extensions » :
Diwall lance le navigateur concerné sur sa page de gestion (bon profil pour
Chrome, Edge et Brave ; `about:addons` pour Firefox) et affiche les étapes.
L'analyse suivante confirme que l'extension a disparu.

### Confidentialité

Aucune donnée ne quitte le PC : voir
[`docs/politique-confidentialite.md`](docs/politique-confidentialite.md),
résumée dans l'application (lien « Confidentialité ») et publiée sur le
site. Seule connexion possible, à votre demande : la mise à jour de la
base de réputation (bouton dans « Détails de l'analyse », ou « Mettre à
jour la base au lancement » dans le menu « … », désactivé par défaut).

## Publier une version

1. Mettre `version` à jour dans `package.json` (source unique) et ajouter la
   version aux notes (`site/www/versions.html`, `site/www/en/releases.html`),
   avec le marqueur d'empreinte `<code data-champ="sha256-vX.Y.Z">à venir</code>`.
   La fiche « Télécharger » et ce marqueur sont remplis par la release
   (`scripts/site/maj_telechargement.py`).
2. Pousser un tag `vX.Y.Z` identique. `.github/workflows/release.yml`
   compile l'exe sans cache, calcule `SHA256SUMS` et publie la release dans
   le dépôt **public** [`ValentinBertho/Diwall-releases`](https://github.com/ValentinBertho/Diwall-releases)
   (le code reste privé ; une release déjà publiée n'est jamais modifiée).

   Prérequis, une fois : un jeton GitHub à grain fin (*Settings → Developer
   settings → Fine-grained tokens*) limité au seul dépôt `Diwall-releases`,
   permission **Contents : Read and write**, enregistré comme secret
   `DIWALL_RELEASES_TOKEN` de l'environnement `release` de ce dépôt
   (*Settings → Environments → release*). Le renouveler avant son expiration.
   Ajouter aussi à cet environnement le secret `RAILWAY_TOKEN` (voir
   `docs/base-reputation.md`) pour que le site soit redéployé sans
   approbation.
3. Suivre [`docs/faux-positifs-antivirus.md`](docs/faux-positifs-antivirus.md).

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
**pas** portable. La cible MSVC (`cargo-xwin`) exige de télécharger le SDK
Microsoft.

### Interface et maquette

Interface d'application Windows classique, dans l'esprit de Paramètres de
Windows 11 et de Sécurité Windows (conventions Fluent 2) :

- barre du haut : nom de l'application, état de la dernière analyse,
  bouton « Analyser » et menu d'options (test de l'accès administrateur) ;
- colonne de gauche : Vue d'ensemble, une entrée par catégorie (Extensions,
  Démarrage, Système, Autres) avec le nombre d'éléments à vérifier, et
  Changements ;
- vue d'ensemble : bandeau d'état, tuiles par catégorie, tableau des
  éléments à vérifier, résumé des changements ;
- vues de catégorie : tableau dense triable (en-têtes avec `aria-sort`),
  recherche, filtres, navigation au clavier ; volet de détail à droite
  (raison et étapes, autorisations, propriétés copiables, changements).

Aucune police embarquée : l'exe utilise les polices du système (Segoe UI
Variable pour le texte et les titres, Cascadia Mono ou Consolas pour les
valeurs techniques). Une seule couleur d'accent (sarcelle, `#0b6a73` en
clair, `#4cc2c4` en sombre), thème clair ou sombre selon Windows, icônes
SVG dessinées dans le projet (`src/composants/icones/`).

Pour voir l'interface sans Windows ni Tauri, un faux pont Tauri
(`scripts/maquette/pont.js`, données fictives) sert `dist/` et photographie
chaque écran en clair et en sombre, en 1440×900 et 1100×720 :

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

- une copie est **embarquée** dans l'exe ;
- une copie **locale** `%LOCALAPPDATA%\Diwall\reputation\base.json` est lue si
  elle existe ; elle n'est utilisée que si sa signature est valide et sa
  révision plus récente. Sinon Diwall garde la copie embarquée et l'indique
  dans « Détails de l'analyse », avec la révision et la date de la base.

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
commentaire). Sa clé privée ne va **jamais** dans le dépôt : elle n'existe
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
(`site/www/`), sans script ni ressource externe, et la base publiée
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

Puis ouvrir `http://localhost:8080`. À chaque version : mettre à jour les
champs `data-champ="version"` et `data-champ="sha256"` des pages et une
entrée dans `versions.html` / `en/releases.html`.

## Architecture

```
crates/noyau        éléments normalisés, interface des modules, orchestrateur (VIG-3)
crates/systeme      registre en lecture, dossiers connus, élévation à la demande (VIG-4)
crates/ecriture     seules écritures hors du dossier de données : liste fermée de clés, plans, revue, écart, sauvegarde, annulation (VIG-23, VIG-15)
crates/store        E/S confinées au dossier de données, écriture atomique
crates/historique   historique des analyses (JSON), écarts, approbations (VIG-50, VIG-51, VIG-53)
crates/extensions   navigateurs, profils, extensions Chromium (VIG-10, VIG-11)
crates/demarrage    clés Run/RunOnce, dossiers Démarrage, tâches planifiées, règles de suspicion (VIG-20 à 22)
crates/reputation   base de réputation signée : format, signature, copie embarquée ou locale (VIG-60)
crates/rappel       rappel mensuel : tâche planifiée de l'utilisateur, réparation si l'exe a bougé (VIG-70)
outils/publier-base outil interne : générer la clé, signer, vérifier la base (VIG-62)

crates/acces_distance  outils de prise de contrôle à distance : installés, services, copies portables (VIG-30)
crates/reglages        réglages modifiés : Defender, proxy, DNS, hosts, certificats racine, pages imposées
crates/telechargement  mise à jour en ligne de la base : un GET HTTPS, rustls, seul code réseau (VIG-61)
site                site statique et base publiée, servis par Caddy (VIG-83)
src-tauri           application Tauri : commandes, événements, journal (VIG-2)
src                 interface Vue en français (anglais tenu à jour)
```

## Mesures

Mesurées le 10/12/2026.

| Mesure | Valeur | Conditions |
|---|---|---|
| Taille de l'exe Windows (livrable) | **6,32 Mio** (6 623 232 octets) | cible `x86_64-pc-windows-msvc`, job `windows` de la CI, release (`opt-level = "s"`, LTO, symboles retirés). N'importe que des DLL du système (CRT liée statiquement, loader WebView2 statique). Cible : < 15 Mo |
| Taille de l'exe Windows (gnu, contrôle) | 4,44 Mio (4 655 104 octets) | cible `x86_64-pc-windows-gnu` depuis Linux ; non portable (dépend de `WebView2Loader.dll`) |
| Effet du module Démarrage | + 88 Kio (4 744 704 octets en gnu) | aucune nouvelle crate (parseurs `.lnk` et XML écrits à la main) ; l'exe MSVC devrait passer d'environ 6,32 à 6,4 Mio, à confirmer par la CI |
| Effet de la vérification Ed25519 | + 18,5 Kio (gnu Windows), + 19,5 Kio (Linux) | `ed25519-compact` sans fonctionnalité par défaut (`opt_size`), aucune dépendance transitive ; mesuré le 11/12/2026 sur un programme témoin avec et sans vérification, même profil release. La base embarquée ajoute 8,6 Kio |
| Effet de la mise à jour en ligne (rustls, ring) | + 0,89 Mio (5 446 656 → 6 384 128 octets en gnu) | mesuré le 14/12/2026, même profil release ; client HTTP maison, aucune autre dépendance réseau |
| Taille de l'exe Linux | 4,62 Mio | même profil release |
| Durée du scan, faux poste de test | 1 à 4 ms | 3 navigateurs, 7 profils, 13 extensions |
| Durée du scan, poste synthétique | 27 ms (600 extensions), 83 ms (3 000 extensions) | `cargo run --release -p extensions --example mesure_scan -- 5 40` puis `-- 10 100`, conteneur Linux, cache disque chaud |
| Durée du scan, vrai PC | **à mesurer** | durée affichée par l'écran de résultat. Cible : < 30 s |
