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
