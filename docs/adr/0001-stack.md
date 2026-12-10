# ADR 0001 — Pile technique de Diwall

- **Statut :** accepté (consigné, pas de prototype comparatif)
- **Date :** 10/12/2026
- **Ticket :** VIG-1

## Contexte

La spec v1 (§9, « Choix technique ») demande de comparer .NET NativeAOT, Rust
et C++ pour produire un exe Windows léger et autonome (< 15 Mo, démarrage
rapide, accès au registre et au planificateur de tâches).

`CLAUDE.md`, qui fait foi sur les choix techniques, fixe déjà la pile :
**Rust stable + Tauri 2 (WebView2) + Vue 3 / TypeScript**. Cet ADR consigne ce
choix et ses adaptations au produit ; il n'y a pas eu de prototype dans deux
piles (le critère correspondant de VIG-1 reste donc non coché).

## Décision

| Couche | Choix |
|---|---|
| Langage | Rust stable, version figée par `rust-toolchain.toml` |
| Fenêtre | Tauri 2, WebView2 du système |
| Interface | Vue 3 + Vite + TypeScript, bindings générés par `tauri-specta` |
| Registre | `winreg` (crate `systeme`, Windows seulement) |
| Élévation | `ShellExecuteExW` verbe `runas` via `windows-sys` (crate `systeme`) |
| Journal | `tracing` + `tauri-plugin-log` |
| Historique (VIG-50, plus tard) | SQLite `rusqlite` feature `bundled` |

Adaptations au produit (validées, voir `docs/questions-ouvertes.md`) :

1. **Distribution** : exe brut produit par `tauri build --no-bundle`
   (ressources du front embarquées dans le binaire), pas d'installeur.
   Cible unique : Windows x64. La CI teste les crates métier sous Linux.
2. **Pas de `tauri-plugin-updater`** : il ne s'applique pas à un exe brut et la
   v1 n'a pas d'appel réseau dans ce jalon.
3. **Pas de crates `secrets`, `comptes`, `<protocole>`** : pas de compte ni de
   service distant.
4. **`unsafe` autorisé uniquement dans `crates/systeme`** (appels Win32 pour
   l'élévation). Tout le reste est `unsafe_code = "forbid"`.
5. **Données** sous `%LOCALAPPDATA%\Diwall\` (identifiant Tauri `fr.diwall.app`,
   dossier WebView2 inclus) : rien n'est écrit à côté de l'exe.

## Conséquences

- (+) Binaire natif, sûreté mémoire, parseurs testables sans Windows.
- (+) Interface riche et accessible avec un coût de taille modéré.
- (−) Dépendance au **runtime WebView2** : présent sur Windows 11 et en général
  sur Windows 10 22H2, mais pas garanti (éditions LTSC, N). Si absent,
  l'exe doit l'expliquer clairement.
- (−) Compilation de l'exe Windows depuis Linux : expérimentale
  (`cargo-xwin`) ; la voie de référence est une compilation sous Windows
  (poste ou CI `windows-latest`).
