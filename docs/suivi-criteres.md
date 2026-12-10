# Suivi des critères d'acceptation (M0 et début de l'epic Extensions)

La spec n'est pas modifiée ; les cases sont cochées ici. Légende :
`[x]` fait et testé, `[~]` fait mais pas vérifié sur un vrai Windows, `[ ]` non fait.

## Epic VIG-E1 — Socle

**VIG-1 — Choisir la stack (ADR)**
- [ ] Prototype « hello registre + tâches planifiées » dans au moins 2 stacks : non fait, la pile est imposée par `CLAUDE.md`
- [~] Taille de l'exe et temps de démarrage mesurés : taille mesurée (6,32 Mio, exe MSVC de la CI) ; démarrage non mesuré
- [x] ADR rédigé et validé : `docs/adr/0001-stack.md`

**VIG-2 — Squelette de l'exe portable**
- [x] Un seul exe, aucun fichier à côté : exe brut, front embarqué, données sous `%LOCALAPPDATA%\Diwall` ; vérifié sur l'exe MSVC de la CI : `dumpbin /dependents` ne liste que des DLL du système (ni `vcruntime140.dll`, ni `WebView2Loader.dll`)
- [~] Démarre sans droits administrateur : manifeste `asInvoker` embarqué (vérifié dans l'exe gnu) ; lancement réel sous Windows non testé
- [x] Interface en français

**VIG-3 — Architecture modulaire des analyses**
- [x] Chaque module renvoie une liste d'éléments normalisée (id, type, attributs, verdict)
- [x] Un module en erreur n'interrompt pas les autres (erreur et panique testées)
- [x] Journal technique local pour le support (`%LOCALAPPDATA%\Diwall\journal`)

**VIG-4 — Élévation à la demande**
- [~] Demande d'élévation uniquement sur les actions qui l'exigent : mécanisme `runas` + liste fermée d'actions ; aucune action réelle branchée ; non testé sous Windows
- [x] Texte expliquant pourquoi avant l'invite Windows (dialogue « Tester l'accès administrateur »)

## Epic VIG-E2 — Module Extensions

**VIG-10 — Détecter navigateurs et profils**
- [x] Chrome, Edge, Brave, Firefox détectés
- [x] Tous les profils listés, avec leur nom d'affichage
- [x] Navigateur non installé : ignoré sans erreur

**VIG-11 — Inventorier les extensions Chromium**
- [x] ID, nom, version, permissions et hôtes lus depuis `manifest.json`
- [x] État activé ou désactivé
- [x] Source : store, mode développeur ou stratégie (+ « externe »)
- [x] Noms localisés (`__MSG_…__`) résolus

**VIG-12 — Inventorier les extensions Firefox**
- [x] Lecture de `extensions.json` pour chaque profil (fichier absent : profil sans extension, sans avertissement ; fichier corrompu : avertissement, profil conservé)
- [x] Mêmes attributs que pour Chromium : mêmes attributs suivis (version, permissions, hôtes déclarés et accordés, état, source) et mêmes informatifs, plus `signature` ; nom traduit (`locales`, puis `defaultLocale`) ; source via `installTelemetryInfo`, `sourceURI`, `location`, `signedState` et les stratégies (registre `ExtensionSettings` / `Extensions\Locked`, `distribution\policies.json`)

Tous ces critères sont vérifiés sur fixtures ; aucun n'a encore été confronté
à de vrais profils Windows.
