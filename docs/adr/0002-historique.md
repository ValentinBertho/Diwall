# ADR 0002 — Format de l'historique des analyses

- **Statut :** accepté (à valider par l'équipe)
- **Date :** 10/12/2026
- **Tickets :** VIG-50 (stocker), VIG-51 (écarts), jalon M0 « format de l'historique »

## Contexte

Diwall doit garder au moins 24 analyses (HIS-03) dans
`%LOCALAPPDATA%\Diwall\`, hors du dossier de l'exe, pour que l'historique
survive aux nouvelles versions (HIS-01), et comparer une analyse à la
précédente (HIS-02).

`CLAUDE.md` (§4) prévoit SQLite (`rusqlite`, feature `bundled`) avec
migrations `user_version`. Ce gabarit vise un cache volumineux, interrogé par
l'interface (filtres, agrégations). Ici le besoin est plus simple :

- une analyse fait de quelques dizaines à quelques centaines d'éléments ;
- on n'interroge jamais l'historique : on relit **une** analyse (la
  précédente) et on la compare en mémoire à la nouvelle ;
- la taille de l'exe est un critère produit (< 15 Mo).

## Options

| | Un fichier JSON par analyse | SQLite (`rusqlite` bundled) |
|---|---|---|
| Taille de l'exe | rien de plus (`serde_json` déjà présent ; `tempfile` pour l'écriture atomique) | ≈ +1 Mo (SQLite compilé dans l'exe) |
| Atomicité | écriture atomique fichier par fichier (temporaire + renommage) | transactions |
| Corruption | limitée à une analyse : mise de côté, les autres restent lisibles | toute la base (`quick_check`, reconstruction) |
| Évolution du format | `versionFormat` dans chaque fichier ; lecture des anciens formats par migration en mémoire | migrations de schéma |
| Requêtes | aucune (relecture d'un fichier) | SQL |
| Support | fichiers lisibles à l'œil nu | outil SQLite nécessaire |

## Décision

**Un fichier JSON par analyse**, sous
`%LOCALAPPDATA%\Diwall\historique\scan-<début en ms, 16 chiffres>.json`.
Le contenu est le `Rapport` du noyau tel quel (`versionFormat` = 1).

- Écriture atomique par la crate `store` (temporaire dans le même dossier,
  `sync_all`, renommage, réessais Windows sur verrou d'antivirus), fichiers
  en 0600 et dossiers en 0700 sous Unix.
- Fichier illisible (JSON invalide, format inconnu, plus de 32 Mo) : renommé
  `<nom>.illisible-<horodatage>`, **jamais effacé**, avis à l'utilisateur.
- Fichier d'un `versionFormat` plus récent que l'application : ignoré, ni
  réécrit ni purgé, avis à l'utilisateur.
- Conservation : 24 analyses par défaut (réglable) ; les plus anciennes sont
  supprimées après l'enregistrement d'une nouvelle.
- Analyse annulée : ni enregistrée ni comparée.
- Une fixture de format 1 (`crates/historique/tests/fixtures/`) est figée :
  toute version future doit la relire (test).

## Ce qui est stocké

Exactement ce que l'interface affiche déjà : éléments (clé technique,
libellé, attributs), verdicts, avertissements. Les chemins sont déjà masqués
(`%LOCALAPPDATA%\…`). Le libellé d'un profil peut contenir le vrai nom de la
personne : il reste sur le PC, dans un dossier lisible par elle seule, et
n'est jamais journalisé. Rien d'autre (pas de contenu de fichier, pas
d'historique de navigation).

## Conséquences

- Écart à `CLAUDE.md` §4 (SQLite), noté dans `docs/questions-ouvertes.md`.
- Si un jour il faut interroger l'historique (statistiques, recherche sur
  plusieurs mois), on pourra passer à SQLite en important les fichiers JSON ;
  le `versionFormat` le permet.
- L'approbation d'un élément (VIG-53) et les préférences seront des
  fichiers JSON à part, écrits par la même crate `store`.
