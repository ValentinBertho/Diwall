# Base de réputation embarquée

- `charge.json` : **source** de la base, éditée à la main (format décrit
  dans `crates/reputation/src/modele.rs`).
- `base.json` : enveloppe **signée** de `charge.json`, embarquée dans l'exe
  (`include_bytes!`). Ne jamais l'éditer à la main.

Après toute modification de `charge.json` (incrémenter `revision`, mettre à
jour `publieLe`) :

```bash
cargo run -p publier-base -- signer --cle <chemin-hors-dépôt>/cle-privee.txt crates/reputation/donnees/charge.json crates/reputation/donnees/base.json
cargo run -p publier-base -- verifier crates/reputation/donnees/base.json
```

Un test (`copie_embarquee_conforme_a_sa_source`) échoue si `base.json`
n'est plus la signature exacte de `charge.json`.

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

La clé de développement qui a signé cette copie n'existe plus : avant la
première publication, générer la clé de production (`publier-base
generer-cle`), remplacer `CLES_DE_CONFIANCE` dans
`crates/reputation/src/enveloppe.rs` et re-signer.
