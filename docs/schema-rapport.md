# Schéma du rapport partageable (cahier 1.1, consigne 3)

État : **validé le 16/12/2026 et implémenté** pour l'export (crate
`rapport_export`, commandes `preparer_rapport` et `enregistrer_rapport`,
dialogue « Exporter le rapport »). La lecture d'un rapport reçu (§7) est
écrite et testée dans la crate, mais aucun écran ne l'utilise avant le
lot 3.2. Les lots 3.2 (ouvrir un rapport externe), 3.3 (vue parc) et 3.4
(référentiel commun) en dépendent : ce document fixe le format.

## 1. Objectifs et contraintes

- Un fichier lisible par un humain **et** réouvrable par un autre Diwall.
- Aucune ressource externe, aucun script exécutable : le fichier s'ouvre
  dans n'importe quel navigateur, hors ligne.
- Aucune donnée personnelle quand le masquage est actif (défaut).
- Réutiliser les structures existantes : le `Rapport` de l'historique
  (`versionFormat` 1, depuis la v0.1), l'`Ecart` et les approbations. Une
  analyse de la v0.1 s'exporte donc sans conversion.
- Un rapport reçu est une **entrée non fiable** : il peut avoir été
  modifié, tronqué ou fabriqué.

## 2. Deux enveloppes, un seul contenu

| Enveloppe | Nom proposé | Usage |
|---|---|---|
| HTML autonome | `diwall-<poste>-<AAAA-MM-JJ>.html` | Export manuel (1.1) : lu par l'aidant, imprimable en PDF |
| JSON seul | `diwall-poste-<id>.json` | Dépôt automatique dans le dossier parc (3.3), un fichier par poste remplacé à chaque analyse (cahier, D7) |

Pour l'export HTML, `<poste>` suit le §8.1. Pour le dépôt, `<id>` est
l'identifiant complet du poste (§4.2), quel que soit le masquage.

Dans le HTML, le JSON est embarqué dans :

```html
<script type="application/json" id="diwall-rapport">{ … }</script>
```

Un `<script type="application/json">` n'est jamais exécuté. Pour qu'aucune
valeur ne puisse refermer la balise, le JSON y est écrit avec `<`, `>`, `&`,
U+2028 et U+2029 échappés (`<`, `>`, `&`, ` `,
` `). Le reste du fichier est du HTML statique et une feuille de style
(écran et impression) : pas de JavaScript, ce qui garde le fichier
inoffensif à ouvrir et permet une CSP `default-src 'none'; style-src
'unsafe-inline'` dans une balise `<meta>`.

Le PDF (cahier 1.1) s'obtient en imprimant ce HTML (imprimante « Microsoft
Print to PDF ») : voir les écarts du cahier.

## 3. Structure (schemaVersion 1)

```jsonc
{
  "schema": "diwall.rapport",          // constant : reconnaît le format
  "schemaVersion": 1,                  // entier, voir §6
  "genereLeUnixMs": 1797416520000,
  "application": { "nom": "Diwall", "version": "0.1.3" },
  "langue": "fr",                      // langue des textes du HTML

  "masquage": {
    "actif": true,
    // Ce qui a été remplacé dans tout le contenu (§5).
    "categories": ["utilisateur", "poste", "profils"]
  },

  "poste": {
    "id": "7f3a9c1e5b2d4a60",          // 16 hex, stable, non réversible (§4.2)
    "nom": null,                       // nom du PC, null si masqué
    "libelle": null                    // nom donné par l'aidant (3.1), facultatif
  },

  "base": {                            // InfoBase actuelle
    "revision": 3,
    "publieLe": "2026-12-08",
    "origine": "embarquee"
  },

  "resume": {                          // pour la vue parc, sans relire l'analyse
    "aVerifier": 3,
    "aRetirer": 0,
    "nonEvalue": 1,
    "changements": 5,
    "modulesEnEchec": 0
  },

  "analyse": { /* Rapport, format historique (versionFormat 1) */
    "versionFormat": 1,
    "debutUnixMs": 1797416500000,
    "dureeMs": 2140,
    "modules": [
      {
        "module": "reglages",
        "statut": { "type": "complet" },
        "dureeMs": 12,
        "avertissements": [],
        "elements": [
          {
            "cle": "reglage:proxy",
            "genre": "reglageSysteme",
            "parent": null,
            "libelle": "proxy",
            "attributs": {
              "constat": { "type": "texte", "valeur": "modifie" },
              "proxyActif": { "type": "booleen", "valeur": true },
              "serveurProxy": { "type": "texte", "valeur": "127.0.0.1:8080" }
            },
            "attributsSuivis": ["constat", "proxyActif", "scriptProxy", "serveurProxy"],
            "verdict": "aVerifier",
            "motifs": [{ "code": "proxyActif", "source": "127.0.0.1:8080" }]
          }
        ]
      }
    ]
  },

  "comparaison": {                     // null si aucune analyse de référence
    "referenceUnixMs": 1796811700000,
    "epinglee": { "libelle": "après réinstallation" },   // null si non épinglée (1.4)
    "ecart": { /* Ecart existant : changements, modulesNonCompares */ }
  },

  "acceptes": [                        // approbations (1.3), notes comprises
    {
      "cle": "acces:anydesk",
      "empreinte": "…",                // empreinte des attributs suivis
      "dateUnixMs": 1797000000000,
      "note": "installé pour l'assistance de la box"   // null si aucune
    }
  ]
}
```

### Règles de contenu

- Les éléments, attributs, motifs et changements gardent **leurs codes
  techniques** (`aVerifier`, `proxyActif`…). Le HTML les affiche traduits
  dans la `langue` du rapport ; un autre Diwall les retraduit dans la
  sienne. Les explications et marches à suivre ne sont donc **pas**
  dupliquées dans le JSON : elles viennent des fichiers de traduction.
- Les éléments conteneurs (navigateurs, profils, emplacements) sont inclus :
  ils donnent le « où » de chaque ligne.
- Le HTML montre les éléments « À vérifier », « À retirer » et
  « Non évalué », puis les changements. Le JSON contient **toute**
  l'analyse : la réouverture (3.2) a besoin des éléments OK pour comparer.
- `acceptes` : les notes sont du texte libre de l'utilisateur. Option à
  l'export « Inclure mes notes » (cochée par défaut) ; le masquage s'y
  applique aussi.

## 4. Identité du poste

### 4.1 Nom

`poste.nom` est le nom NetBIOS du PC (`COMPUTERNAME`), seulement si le
masquage est désactivé.

### 4.2 Identifiant stable

`poste.id` = 16 premiers caractères hexadécimaux de
`SHA-256("diwall-poste-v1" ‖ MachineGuid)`, où `MachineGuid` est lu dans
`HKLM\SOFTWARE\Microsoft\Cryptography` (lisible sans droits
administrateur).

- Stable d'une analyse à l'autre et d'une version de Diwall à l'autre ;
  présent même masqué (la vue parc en a besoin).
- Non réversible, et différent de ce que produirait un autre logiciel à
  partir du même `MachineGuid` (préfixe propre à Diwall).
- Limite connue : deux PC clonés depuis la même image sans `sysprep`
  partagent le même `MachineGuid`. La vue parc signale alors deux rapports
  du même identifiant aux noms ou contenus incompatibles au lieu de les
  fusionner.
- `MachineGuid` illisible : identifiant aléatoire tiré une fois et conservé
  dans le dossier de données.

## 5. Masquage (« Masquer le nom d'utilisateur et le nom du PC »)

Appliqué **côté Rust**, sur la structure entière, avant toute
sérialisation : le front ne reçoit jamais la version non masquée destinée à
l'export.

| Catégorie | Valeurs recherchées | Remplacées par |
|---|---|---|
| `utilisateur` | nom de session (`USERNAME`), dernier segment de `%USERPROFILE%` | `‹utilisateur›` |
| `poste` | `COMPUTERNAME` | `‹poste›` |
| `profils` | nom affiché des profils de navigateur, nom et adresse du compte connecté au profil | `‹profil 1›`, `‹profil 2›`… |
| `comptes` | nom des comptes Windows listés (hors comptes intégrés), avec et sans le domaine (`AzureAD\…`) | `‹compte 1›`, `‹compte 2›`… |

- Remplacement dans **toutes** les chaînes (libellés, attributs, sources
  de motif, chemins, notes), sans tenir compte de la casse.
- Les chemins sont déjà affichés sous la forme `%USERPROFILE%\…` : le
  masquage est une seconde barrière, pas la seule.
- Une valeur de moins de 3 caractères n'est remplacée que comme segment de
  chemin entier, pour éviter de défigurer le texte.
- Limite, écrite dans l'interface à côté de la case : un nom saisi
  librement ailleurs (nom d'une extension privée, d'un certificat, d'une
  note) peut contenir d'autres informations personnelles ; l'aperçu avant
  enregistrement permet de le vérifier.

## 6. Versions et compatibilité

- `schemaVersion` augmente quand un champ est retiré, renommé ou change de
  sens. Un champ **facultatif ajouté** ne l'augmente pas ; un lecteur
  ignore les champs inconnus.
- `analyse.versionFormat` suit la version du `Rapport` de l'historique,
  indépendamment de `schemaVersion`.
- Un Diwall qui lit un `schemaVersion` **supérieur** au sien refuse
  l'ouverture avec un message clair (« rapport créé par une version plus
  récente de Diwall »). Inférieur : migration en mémoire, jamais de
  réécriture du fichier reçu.
- Codes inconnus (module, genre, motif, attribut) : affichés bruts, élément
  rangé dans « Autres », comme aujourd'hui pour un genre inconnu.

## 7. Lecture d'un rapport reçu (3.2, 3.3)

Un rapport est traité comme une donnée hostile :

- taille maximale : 16 Mo pour le HTML, 8 Mo pour le JSON extrait ;
- extraction du seul bloc `<script type="application/json"
  id="diwall-rapport">` ; aucun autre contenu du HTML n'est interprété ;
- validation stricte des types (désérialisation serde, énumérations
  fermées) ; un rapport invalide est refusé entièrement, pas affiché à
  moitié ;
- tout texte est affiché comme texte (jamais de HTML injecté) ;
- le rapport n'est **pas authentifié** : la vue l'indique (« rapport non
  signé : son contenu peut avoir été modifié »). Une signature par poste
  demanderait une clé privée sur chaque PC ; à reconsidérer pour le
  référentiel commun (3.4), où l'enjeu est plus fort.

## 8. Décisions (16/12/2026)

1. Nom des fichiers : `<poste>` = libellé donné par l'aidant (3.1) s'il
   existe, sinon le nom du PC s'il n'est pas masqué, sinon les 8 premiers
   caractères de l'identifiant du poste.
2. Les avertissements de lecture restent dans le JSON ; le HTML n'en montre
   que le nombre.
3. « Inclure mes notes » : case cochée par défaut (lot 1.3) ; décochée,
   `note` vaut `null`. Les notes sont masquées comme le reste.
4. ~~Pas d'enveloppe JSON seule avant le lot 3.~~ Lot 3 : l'enveloppe JSON
   sert au dépôt dans le dossier parc ; la lecture accepte les deux formes.
5. `poste.libelle` : nom donné au poste (menu « Nom de ce poste… »), présent
   même masqué puisqu'il est choisi pour être partagé.

## 9. Implémentation

- Rust : une crate `rapport_export` sans dépendance à Tauri (structure,
  masquage, sérialisation, échappement, lecture et validation), testée sur
  fixtures, dont une analyse de la v0.1.
- Tauri : commande `preparer_rapport(options)` (structure masquée pour
  l'aperçu), commande `enregistrer_rapport(...)` avec la boîte de dialogue
  « Enregistrer sous » de Windows (`tauri-plugin-dialog`, sans réseau).
- Front : rendu du HTML à partir des traductions existantes (motifs,
  étapes) dans `src/lib/exportRapport.ts`. Rust refuse la page si elle ne
  commence pas par `<!doctype html>`, contient `<script`, n'a pas de CSP ou
  pas exactement un marqueur de données.
- Écart : pas d'aperçu dans l'application pour l'instant ; l'utilisateur
  ouvre le fichier enregistré dans son navigateur avant de l'envoyer.
- Identifiant de secours (si `MachineGuid` est illisible) : `poste.txt` dans
  le dossier de données, supprimé par « Tout effacer ».
