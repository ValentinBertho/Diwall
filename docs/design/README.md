# Direction visuelle

Refonte reçue de Claude Design le 17/12/2026 et appliquée à l'application
(décision D8 de `docs/cahier-evolutions.md`). Ce dossier garde la partie
écrite du dossier de conception :

- `POURQUOI.md` : les raisons de chaque choix, écran par écran ;
- `SPEC-COMPOSANTS.md` : les mesures et règles de chaque composant.

Les maquettes HTML et les captures d'origine ne sont pas versionnées :
l'une d'elles reproduisait un rapport réel. L'état de l'application est
visible dans `docs/captures/refonte/`, régénéré à partir des données
fictives de `scripts/maquette/pont.js`.

## Principes

1. La phrase avant le tableau : chaque écran commence par une réponse en
   français courant (combien, quoi faire), puis les preuves.
2. Une seule couleur forte à la fois : ambre pour « À vérifier », rouge
   réservé à « À retirer » et aux actions définitives, le reste en neutre
   et sarcelle.
3. Le technique à un clic, jamais supprimé : chemins, versions et clés dans
   des « Détails techniques » repliés.
4. Pas de bouclier géant, pas de score, pas de jauge.

## Jetons

Les jetons sont dans `src/style.css`, sous les noms du dossier de
conception (`--bg`, `--surface`, `--surface-2`, `--line`, `--text`,
`--text-2`, `--text-3`, `--accent`, `--accent-soft`, `--ok`, `--warn`,
`--crit`, `--neutral` et leurs fonds `-soft`, `--radius-*`, `--space-*`,
`--row-read`, `--row-tech`, `--nav-w`, `--pane-w`). Les anciens noms
(`--fond`, `--texte`, `--bordure`, `--attention`, `--critique`, `--rayon`…)
restent définis comme alias, pour ne pas réécrire d'un coup tous les
composants.

## Correspondance des composants

| Dossier de conception | Application |
|---|---|
| `AppTitleBar` | `src/composants/BarreTitre.vue` |
| `AppNav` | `src/composants/Navigation.vue` |
| `StatusChip` | `src/composants/StatutVerdict.vue` |
| Barre de répartition | `src/composants/BarreStatuts.vue` |
| Tableau | `src/composants/TableauElements.vue`, colonnes dans `src/lib/tableau.ts` |
| Volet de détail | `src/composants/VoletDetail.vue` et ses blocs (`BlocRetrait`, `BlocActions`, `BlocEmmener`) |
| Dialogues | `src/composants/Dialogue*.vue` |
| Bandeaux | `src/composants/Bandeau*.vue` |
| Icônes | `src/composants/icones/traces.ts` (grille de 24) |

## Repris dans un second temps

- Le rapport HTML exporté (`src/lib/exportRapport.ts`) : poste et phrase de
  bilan en tête, encart « non signé », barre de répartition et chiffres,
  une carte par élément (raison, « Que faire », valeurs relevées), non
  évalués à part avec leur raison, changements, éléments reconnus, annexe
  par module. Page statique, sans script ni `<details>` (rien ne serait
  imprimé replié).
- La note d'un élément reconnu affichée en texte simple jusqu'au clic sur
  « Modifier la note » (Échap annule).
- « Voir ce qui a été écrit » sur chaque ligne de la vue Actions, lu dans la
  sauvegarde de l'action (commande `ecritures_action`, lecture seule).

Les écarts entre la maquette et l'application sont notés dans
`docs/questions-ouvertes.md` (section « Refonte visuelle »).
