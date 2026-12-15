# Base de réputation embarquée

- `charge.json` : charge de la base (format décrit dans
  `crates/reputation/src/modele.rs`). La section `extensions` est
  **calculée** à partir de `reputation/preuves/` (voir
  `docs/base-reputation.md`) : ne pas l'éditer à la main. `accesDistance`
  et `cycleDeVie` restent édités à la main.
- `base.json` : enveloppe **signée** de `charge.json`, embarquée dans l'exe
  (`include_bytes!`). Ne jamais l'éditer à la main.

Après toute modification de `charge.json` (incrémenter `revision`, mettre à
jour `publieLe`) :

```bash
cargo run -p publier-base -- signer --cle <chemin-hors-dépôt>/cle-privee.txt crates/reputation/donnees/charge.json crates/reputation/donnees/base.json --copie site/www/reputation/v1/base.json
cargo run -p publier-base -- verifier crates/reputation/donnees/base.json
```

Un test (`copie_embarquee_conforme_a_sa_source`) échoue si `base.json`
n'est plus la signature exacte de `charge.json`.

`--copie` écrit les mêmes octets dans la copie publiée par le site
(`site/www/reputation/v1/base.json`), que télécharge la mise à jour en
ligne (VIG-61). Un test (`copie_publiee_par_le_site_valide`) vérifie
qu'elle est valide et jamais plus ancienne que la copie embarquée. Une
base publiée entre deux versions de l'exe peut avoir une révision
supérieure : seule la copie du site est alors re-signée (`--copie` seul
n'est pas prévu : signer vers `site/www/reputation/v1/base.json`
directement).

`cycleDeVie` doit rester identique à
`crates/version_windows/src/cycle-de-vie.json` (repli embarqué du module
Version de Windows) ; un test du module le vérifie.

Règles de contenu :
- `extensions` : uniquement des signalements vérifiés, avec leur source.
  Aucune entrée n'est inventée ; la liste est vide tant qu'aucune source
  vérifiée n'a été intégrée.
- `accesDistance` : outils légitimes ; `aVerifier: true` quand un attribut
  (éditeur de signature, nom de service…) n'a pas été confirmé sur un vrai
  poste.

Signature : clé de production `49b49cc2677ca711`, dont la clé privée n'est
que dans le secret `DIWALL_CLE_BASE` de l'environnement GitHub
« publication ». La signature est faite par le workflow « Base de
réputation : publication » (voir `docs/base-reputation.md`), jamais à la
main. La clé de développement (copies antérieures) reste acceptée le temps
de la transition ; sa clé privée a été détruite.
