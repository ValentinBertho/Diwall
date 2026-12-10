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
| Firefox `profiles.ini` | profil relatif, profil absolu (`AutreDisque`), profil déclaré mais disparu |

Extensions du profil Chrome `Default` (ID = 32 fois la même lettre) :

| ID | Cas |
|---|---|
| `a…` | store, active, MV3, `__MSG_appName__` résolu en français, ancienne version restée sur disque, hôtes accordés |
| `b…` | désactivée (`disable_reasons`) |
| `c…` | mode développeur, chemin absolu hors du profil (`Dev/`) |
| `d…` | imposée par stratégie via le registre (`ExtensionInstallForcelist`) |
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
