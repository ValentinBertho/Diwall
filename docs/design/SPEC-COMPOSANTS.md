# Composants : spécification

Valeurs en px à l'échelle 100 %. Les jetons sont dans `src/styles/tokens.css`, les classes de départ dans `src/styles/components.css`. Référence visuelle : `captures/02-composants.png`.

## 1. Barre de titre (`AppTitleBar`)
- Hauteur 48, fond `--bg` (même fond que la fenêtre, effet Mica), bordure basse `--line`.
- Gauche : logo 22 (carré `--accent`, rayon 6, coche `--on-accent`), puis « Diwall » en 600. Le bouclier disparaît.
- Droite : état de l'analyse en légende 13 (`--text-3`) : « Dernière analyse : il y a 2 min » ou « Aucune analyse ». Puis le bouton principal « Analyser » (icône `refresh`) et un bouton icône « … » (36 × 32, `aria-label="Plus d'options"`).
- Pendant l'analyse : le bouton devient « Analyse en cours », désactivé, et l'icône tourne (arrêtée si `prefers-reduced-motion`).

## 2. Navigation (`AppNav`)
- Largeur 248, padding 12 / 8, fond `--bg`, bordure droite `--line`.
- Deux groupes titrés (`.lbl`, 12 / 600) : « Ce qui a été analysé » (Vue d'ensemble, Extensions, Démarrage, Accès à distance, Système, puis Programmes et services, Réglages, Comptes Windows) et « Suivi » (Changements, Éléments reconnus, Actions, plus Vue parc si un dossier de parc est configuré).
- Item : hauteur 36, rayon 4, icône 20 + libellé. Actif : fond `--surface`, ombre `0 1px 2px rgba(0,0,0,.06)`, texte 600, repère `--accent` de 3 × 16 à gauche. `aria-current="page"`.
- Compteur : pastille `--warn-soft` / `--warn`, 20 de haut, 12 / 600, avec un `aria-label` du type « 2 à vérifier ». Le compteur de Changements est neutre (`--text-3`).
- Avant la première analyse, les items sont en `--text-3`, sans compteur.
- Sous 1180 px : rail de 64, items de 48 × 44 avec seulement l'icône, infobulle et `aria-label`. Le compteur devient une pastille de 16 en haut à droite de l'icône.

## 3. Badge de statut (`StatusChip`)
- Props : `status: 'ok' | 'aVerifier' | 'aRetirer' | 'nonEvalue'`, `label?` (pour remplacer le libellé, par exemple « 2 à vérifier » ou « Reconnu »).
- 24 de haut, padding 0 10 0 6, rayon 999, icône 16 (trait 1.8), texte 13 / 600, `white-space: nowrap`.
- Couleurs : fond `--{x}-soft`, texte et icône `--{x}` (voir le tableau du README).
- Étiquettes de fait (pas des statuts) : `.tag` 20 de haut, rayon 4, 12 / 600 : « Nouveau » (accent doux), « Modifié » (neutre), « doublon » (contour ambre).

## 4. Tuile de section (`SectionTile`)
- Variante ligne (colonne « Par catégorie » de la Vue d'ensemble) : padding 12 / 16, icône dans un carré 32 (`--accent-soft`, rayon 6), nom en 600 + « 13 éléments » en légende, `StatusChip` à droite. Toute la ligne est un lien.
- Variante tuile (état « rien à signaler ») : carte, padding 16, icône + nom + chevron, chiffre en 24 / 600, puis `StatusChip`.

## 5. Tableau (`DataTable`)
- `<table>` natif, `border-collapse: separate`, rayon 8, bordure `--line`, en-tête 36 sur `--surface-2` (12 / 600 `--text-2`).
- Cellules : padding 10 / 16, filet bas `--line`, rien sous la dernière ligne.
- Colonne Nom : nom en 600, puis une seconde ligne en légende (navigateur · profil, catégorie…). C'est ce qui libère la colonne Source, qui ne doit plus être tronquée.
- Versions, chiffres et chemins en `--font-mono` 12,5.
- Un tableau par groupe de statut (« À vérifier », puis « OK », etc.), chacun sous un titre 14 / 600 avec son effectif.
- Ligne sélectionnée : fond `--accent-soft` + `aria-selected`. Navigation au clavier : flèches haut et bas, Entrée ouvre le volet.

## 6. Volet de détail (`DetailPane`)
- Largeur 440, fond `--surface`, bordure gauche `--line`. Il défile seul, avec l'en-tête fixe.
- En-tête : légende « Extension · Google Chrome · Anne », nom en 20 / 600, `StatusChip` + étiquettes, bouton de fermeture (Échap ferme le volet et rend le focus à la ligne).
- Ordre fixe des blocs, espacés de 24 :
  1. **Pourquoi c'est signalé** : texte sur fond `--surface-2`, rayon 8. Pas de bordure colorée.
  2. **Votre avis** : deux grands boutons côte à côte (titre + une ligne d'explication). Le choix actif a une bordure accent de 2 px. Pour l'accès à distance : « Je l'utilise » / « Je ne le reconnais pas ».
  3. **Comment faire** : étapes numérotées, un seul bouton principal (ouvrir la page Windows ou celle du navigateur), une légende de suivi, puis « J'ai fait la manipulation » en bouton secondaire.
  4. **Faits** : autorisations, « Depuis la dernière analyse ».
  5. **Repliés** : action avancée (bloquer, désactiver), Détails techniques (chemins, clés, identifiants en mono, avec un bouton Copier), historique.
  - En dernier, le lien « Signaler une erreur… ».
- Cas de l'arnaque au faux support (« Je ne le reconnais pas » sur un accès à distance) : le bloc 3 est remplacé par le guide en 6 étapes, sur fond `--crit-soft` avec l'icône `retirer`. C'est le seul usage du rouge dans le volet.

## 7. Dialogue (`AppDialog`)
- Largeur 480 à 500, rayon 12, ombre `0 16px 40px rgba(0,0,0,.18)`. `<dialog>` modal, focus piégé, Échap annule.
- Corps : padding 24, titre 20 / 600, phrase de conséquence en `--text-2`, garanties en liste avec icônes, encart sarcelle « réversible » (icône `undo`), détail technique repliable « Ce que Diwall va écrire » (mono, Copier).
- Pied : fond `--surface-2`, bordure haute, boutons alignés à droite. L'action principale est à gauche d'« Annuler », largeur minimale 120.
- Seul « Tout effacer » utilise un bouton rouge (`--crit`).

## 8. Bandeau d'information (`InfoBanner`)
- Padding 12 / 16, rayon 8, icône 20 + titre 600 + texte `--text-2`, avec une action à droite en option.
- Variantes : `info` (`--accent-soft`), `lecture` (rapport ouvert : fond `--surface` et bordure `--accent`), `partiel` (`--warn-soft`, icône `verif`), `arnaque` (`--crit-soft`, icône `retirer`, uniquement dans le guide).
- Au plus deux bandeaux empilés.

## Boutons
- `.btn` : 32 de haut, rayon 4, bordure `--line-strong`. `.btn-p` : fond `--accent`, texte `--on-accent`, 600. `.btn-g` : bouton fantôme, texte `--accent`. `.btn-l` : 40 de haut, 15 px (action principale de l'accueil).
- Un seul `.btn-p` par zone (écran, volet, dialogue).

## Répartition de statuts (`StatusBar`)
- Barre de 8 de haut, rayon 999, segments séparés de 2 px, proportionnels aux effectifs (OK, À vérifier, À retirer, Non évalué). `role="img"` et `aria-label` qui donne les chiffres.
- Légende dessous : icône + chiffre en gras + mot, et la date d'analyse alignée à droite.
- Elle remplace tout score ou pourcentage.
