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

Tous ces critères sont vérifiés sur fixtures ; aucun n'a encore été confronté
à de vrais profils Windows.

## Epic VIG-E3 — Démarrage et tâches planifiées

**VIG-20 — Inventorier les entrées de démarrage**
- [~] Clés `Run` / `RunOnce` HKCU et HKLM (32 et 64 bits), dossiers Démarrage : les deux ruches, vues `WOW6432Node` comprises, plus la clé `Run` des stratégies d'Explorer ; dossiers Démarrage utilisateur et commun ; raccourcis `.lnk` résolus (parseur maison). Testé sur poste fictif, pas sur un vrai Windows
- [~] Chemin, éditeur, signature numérique : fichier réellement lancé (y compris la DLL chargée par `rundll32` et le script lancé par PowerShell ou Windows Script Host), signature `WinVerifyTrust` intégrée ou par catalogue, sans réseau ; éditeur = signataire, sinon `CompanyName` affiché comme « déclaré ». L'implémentation Windows compile (cibles gnu et MSVC) mais n'a jamais été exécutée

**VIG-21 — Inventorier les tâches planifiées non Microsoft**
- [~] Tâches listées avec leur déclencheur et leur action : lecture des fichiers XML de `%SystemRoot%\System32\Tasks` (UTF-16), actions `Exec` et `ComHandler` (DLL retrouvée dans le registre, HKCU prioritaire). Sans droits administrateur, une partie des fichiers est illisible : ils sont comptés et signalés par un seul avertissement
- [~] Tâches Microsoft signées exclues : tâche sous `\Microsoft\` **et** tous ses fichiers signés par Microsoft ; une tâche rangée sous `\Microsoft\` mais pas signée Microsoft reste affichée

**VIG-22 — Règles de suspicion**
- [x] Non signé dans un dossier utilisateur ou `%TEMP%` : deux règles (`nonSigneDossierUtilisateur`, `cheminTemporaire`, cette dernière même pour un programme signé, voir questions ouvertes)
- [x] Script lancé par PowerShell ou `wscript` : aussi `pwsh`, `cscript`, `mshta`, et les fichiers de script déposés tels quels
- [x] Nom imitant un composant Windows : nom exact hors du dossier de Windows, ou nom à une lettre près (chiffres pris pour des lettres compris)
- [x] Chaque règle a un message explicatif (fr et en, affiché sous l'élément)

Verdict : `À vérifier` dès qu'une règle se déclenche, `OK` si tout est signé
sans motif, `Non évalué` sinon ; jamais `À retirer` sans base de réputation.
