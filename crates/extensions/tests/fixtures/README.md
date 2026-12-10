# Fixtures : faux poste Windows

Les tests ne lisent **jamais** les vrais profils de la machine. `poste/` imite
les dossiers d'un utilisateur ; les tests le copient dans un dossier
temporaire en remplaçant `{{RACINE}}` par le chemin de cette copie (chemins
absolus des extensions en mode développeur et des profils Firefox hors du
dossier standard), puis pointent `%LOCALAPPDATA%` vers `poste/LocalAppData` et
`%APPDATA%` vers `poste/AppData`. Le registre est simulé en mémoire dans le
test.

| Emplacement | Cas couvert |
|---|---|
| Chrome `Local State` | noms d'affichage ; « Profile 3 » déclaré mais dossier absent |
| Chrome `Default` | 12 entrées d'extensions, voir ci-dessous |
| Chrome `Profile 1` | même extension que `Default`, autre version : clés distinctes |
| Chrome `Profile 2` | `Preferences` illisible (c'est un dossier) |
| Chrome `Profile 9` | profil absent de `Local State` : nom technique |
| `Guest Profile`, `System Profile`, `Crashpad` | ignorés |
| Edge | `Local State` corrompu (repli sur les dossiers) ; extension du store Edge avec `from_webstore: false` |
| Brave | absent : ignoré sans avertissement |
| Firefox `profiles.ini` | profil relatif, profil absolu (`AutreDisque`), profil déclaré mais disparu, profil « Cassé » |
| Firefox `abcd1234.default-release` | `extensions.json` (voir ci-dessous) et `extension-preferences.json` |
| Firefox `firefox-travail` (`AutreDisque`) | pas d'`extensions.json` : aucune extension, aucun avertissement |
| Firefox `efgh5678.casse` | `extensions.json` tronqué : avertissement, profil conservé |
| `Programmes/Mozilla Firefox` | dossier d'installation (App Paths HKCU posé par le test) ; `distribution/policies.json` verrouille une extension |

Le test ajoute aussi au registre simulé la stratégie Firefox
`ExtensionSettings` (HKLM, JSON multiligne comme un `REG_MULTI_SZ`).

Modules du profil Firefox `abcd1234.default-release` :

| ID | Cas |
|---|---|
| `bloqueur@exemple.org` | store (AMO), active, MV2, nom en français parmi plusieurs langues, `<all_urls>` |
| `desactivee@exemple.org` | désactivée par l'utilisateur |
| `mv3@exemple.org` | MV3 : hôtes dans `requestedPermissions`, un seul accordé dans `extension-preferences.json` |
| `temporaire@exemple.org` | chargée temporairement (`app-temporary`), chemin hors du profil |
| `non-signee@exemple.org` | non signée (`signedState` 0), désactivée par Firefox |
| `imposee@entreprise.fr` | installée par stratégie (`installTelemetryInfo`) |
| `verrouillee@entreprise.fr` | imposée par `policies.json` (`Extensions.Locked`) |
| `registre@entreprise.fr` | imposée par `ExtensionSettings` du registre |
| `{8f3c2a10-…}` | ID au format GUID, déposée par un logiciel tiers (`foreignInstall`) |
| `global@exemple.org` | installée via le registre (`winreg-app-global`) |
| `bizarre@exemple.org` | champs de types inattendus : valeurs « inconnu », pas de plantage |
| `formautofill@mozilla.org`, `default-theme@mozilla.org` | modules internes de Firefox : exclus |
| `theme-sombre@…`, `fr-dicollecte@…` | thème et dictionnaire : exclus |
| (sans `id`) | entrée ignorée, un avertissement |

Extensions du profil Chrome `Default` (ID = 32 fois la même lettre) :

| ID | Cas |
|---|---|
| `a…` | store, active, MV3, `__MSG_appName__` résolu en français, ancienne version restée sur disque, hôtes accordés |
| `b…` | désactivée (`disable_reasons`) |
| `c…` | mode développeur, chemin absolu hors du profil (`Dev/`) |
| `d…` | imposée par stratégie via le registre (`ExtensionInstallForcelist`), accès à tous les sites (VIG-13 : « À vérifier ») |
| `e…` | imposée par stratégie via `location` 7 |
| `f…` | `manifest.json` corrompu |
| `g…` | déclarée dans les préférences, fichiers absents |
| `h…` | composant interne du navigateur : exclue |
| `i…` | installée par un logiciel tiers (registre), uniquement dans `Secure Preferences`, MV2 avec hôtes dans `permissions` et `content_scripts` |
| `j…` | présente sur disque seulement (deux versions, `1.10.0` > `1.9.0`) |
| `k…` | nom `__MSG_extName__` sans français : `default_locale` `de`, clé en majuscules, `messages.json` avec BOM |
| `l…` | nom `__MSG_…__` introuvable : libellé = ID |
| `m…` | entrée résiduelle des préférences : ignorée |
| `Temp/` | dossier technique : ignoré |
