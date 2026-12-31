# Base de réputation : constitution et mise à jour

La base signée que lit Diwall (`crates/reputation/donnees/base.json`,
publiée aussi sur le site) est produite automatiquement à partir de
preuves versionnées. La seule étape humaine est la relecture d'une PR par
semaine.

Les outils d'accès à distance ont une seule source,
`crates/acces_distance/src/catalogue.json`, recopiée dans la base à la
compilation. Fusionner un ajout dans ce fichier suffit à publier une nouvelle
révision, que les versions déjà installées peuvent télécharger. Les noms de
fichiers viennent des documentations des éditeurs et de LOLRMM. Avant de
compiler une release, `liste_livree_a_jour` vérifie que la base embarquée
contient tout le catalogue.

```
lundi 05:17 UTC — workflow « Base de réputation : collecte »
  scripts/base/collecter.py : sources → reputation/preuves/*.jsonl
  publier-base compiler      : aperçu des verdicts (rien n'est signé)
  → PR « Base de réputation : collecte du AAAA-MM-JJ » avec compte rendu
        ↓ relecture, fusion
workflow « Base de réputation : publication » (environnement « publication »)
  publier-base compiler      : verdicts → charge.json (révision + 1)
  publier-base signer        : clé du secret DIWALL_CLE_BASE
  publier-base verifier, cargo test -p reputation
  → commit « Base de réputation : révision N » sur main
        ↓
Railway redéploie le site (site/www/reputation/v1/base.json) ;
la copie embarquée suit au prochain exe.
```

## Fichiers

| Fichier | Rôle | Écrit par |
|---|---|---|
| `reputation/sources.json` | sources, nom affiché, confiance (`forte`/`faible`), type | à la main |
| `reputation/rapports.json` | rapports de chercheurs à lire (URL, source) ; `traite` une fois lu | à la main (ajout), collecte (`traite`) |
| `reputation/preuves/chromium.jsonl`, `firefox.jsonl` | une ligne par observation : identifiant, source, signal, date, URL ; facultatifs : `vu` (dernière fois revue dans la source), `nom`, `motif`, `dateSource` (date du signalement selon la source) | collecte (ou à la main) |
| `reputation/derniere-version.json` | dernière version publiée de Diwall, annoncée par la liste signée | release (job `site`) |
| `reputation/exceptions.jsonl` | faux positifs reconnus (contestations acceptées) | à la main |
| `reputation/vigilance.json` | extensions très répandues : signalées en tête de PR, jamais bloquées | à la main |

## Règles de verdict (`outils/publier-base/src/compiler.rs`, testées)

- Malveillante (« À retirer ») : au moins une source forte, c'est-à-dire un
  rapport d'analyse qui nomme l'extension. Jusqu'au 29/12/2026 il fallait
  en plus un retrait observé de la boutique ou une seconde source forte :
  aucune entrée ne remplissait la condition.
- Risquée (« À vérifier ») : tout autre signalement.
- Raison (`raison`, facultatif) : celle de la source affichée, la plus grave
  si elle en donne plusieurs. Table fermée `RAISONS` : Malware
  (`malveillant`), Spyware (`espion`), Search Hijacking
  (`rechercheDetournee`), Bundling Unwanted Software (`logicielsAjoutes`),
  Adware (`publicitaire`), Potentially Unwanted Software (`indesirable`),
  Critical Vulnerability (`faille`), In store but Suspicious (`suspecte`). Un
  autre motif n'est pas publié. Le texte affiché vient de l'application,
  jamais de la source. La raison ne change pas le verdict.
- Motif sans raison (`sansRaison`) : Policy Violation, Removal reason
  Unknown, In store but not whitelisted.
- Une entrée risquée sans nouvelle observation depuis 365 jours disparaît ;
  une entrée malveillante n'expire jamais. Une preuve encore présente dans
  sa source est « revue » par la collecte (`vu`, rafraîchi au plus tous les
  90 jours) : elle n'expire donc pas tant que la source la cite.
- Date affichée (« depuis ») : la plus ancienne `dateSource` valide, sinon
  la première observation. Elle n'intervient pas dans l'expiration.
- Une ligne de `exceptions.jsonl` retire l'entrée, quelles que soient les
  preuves.
- Saine n'est jamais produit automatiquement.
- Un retrait de la boutique seul ne produit rien (la raison n'est pas
  connue).

## Sources

| Type | Ce que fait la collecte |
|---|---|
| `rapport` | lit chaque URL de `rapports.json` non traitée et en extrait les identifiants Chromium (32 lettres a–p) ; une page inaccessible est réessayée la semaine suivante |
| `depot-github` | lit uniquement les fichiers listés dans `fichiers` (`sources.json`) d'un dépôt public (API GitHub) et relève sa licence ; sans licence, la source reste en confiance faible. Sans liste, la source est ignorée : un dépôt contient souvent d'autres listes (thèmes de spam, README) qui ne sont pas des signalements. Un CSV détaillé (colonne d'identifiant reconnue : `extension_id`, `id`…) apporte aussi nom, motif et date de signalement, résumés par motif dans la PR ; sinon, extraction simple des identifiants |
| `boutique` | vérifie si chaque extension déjà signalée est encore sur le Chrome Web Store (au plus 300 par collecte, une requête par seconde) |
| `mozilla` | interroge l'API blocklist v5 de Mozilla pour les extensions Firefox déjà signalées |

### Licences et crédits

| Source | Licence | Obligation |
|---|---|---|
| Rapports et presse | faits (identifiants) cités avec leur source | lien vers le rapport dans chaque preuve |
| Malicious Extension Sentry (malext.io) | CC BY 4.0 pour les données publiées depuis le 2026-10-17 (code sous MIT) ; vérifiée à la main le 2026-12-15 (`licenceVerifiee`) | crédit « Modified from: Extension IOC data from malext.io (malicious_extension_sentry), licensed under CC BY 4.0 » avec lien vers la licence, sur la page Confidentialité du site (fr/en) et dans le README ; ne pas suggérer d'approbation, ne pas utiliser le nom ou le logo malext.io comme marque |

Une source dont la licence n'est pas reconnue par GitHub (`NOASSERTION`)
déclenche une alerte à chaque collecte tant que `licenceVerifiee` n'est pas
renseigné après lecture du fichier `LICENSE`. Si la licence d'une source
change, revoir cette table avant de fusionner sa collecte.

Ajouter un rapport : une ligne dans `rapports.json` (URL, source existante),
dans une PR. Ne pas ajouter de rapport sur une compromission de chaîne
d'approvisionnement (extension légitime piratée puis corrigée, ex. l'affaire
Cyberhaven de décembre 2024) : l'identifiant reste celui d'une extension
saine aujourd'hui, la signaler serait un faux positif. Ajouter une source : une entrée dans `sources.json` ; une
source « forte » doit publier ses identifiants avec une analyse (éditeur de
sécurité, chercheur reconnu).

## Garde-fous

- La collecte ne signe rien et n'a pas accès à la clé ; la publication ne
  s'exécute que sur `main`, dans l'environnement « publication ».
- Une source en panne produit un avertissement dans la PR, jamais un échec.
- Relecture approfondie demandée en tête de PR : extension citée par une
  source forte (elle passera « À retirer »), extension de `vigilance.json`
  citée, ou plus de 200 nouveaux signalements d'un coup.
- La révision augmente toujours ; Diwall refuse une base plus ancienne que
  la sienne.
- La signature est revérifiée avec les clés de confiance de l'application
  avant le commit : une clé inconnue fait échouer la publication.

## Mise en route (une seule fois, par le mainteneur)

1. Clé de production, sur un poste de confiance :

   ```powershell
   cd C:\GIT\Autres\Diwall; cargo run -q -p publier-base -- generer-cle $HOME\diwall-cle-base.txt
   ```

   La commande affiche la clé publique (à transmettre pour l'ajouter à
   `CLES_DE_CONFIANCE`) ; la clé privée est dans le fichier. Clé de
   production actuelle : `49b49cc2677ca711`.
2. Environnement GitHub : *Settings → Environments → New environment*
   `publication`. *Deployment branches* : `main` uniquement. Ajouter le
   secret `DIWALL_CLE_BASE` avec le contenu du fichier, puis ranger le
   fichier hors de l'ordinateur (gestionnaire de mots de passe) et le
   supprimer.
3. PR par GitHub Actions : *Settings → Actions → General → Workflow
   permissions* : cocher *Allow GitHub Actions to create and approve pull
   requests* (sinon la collecte ouvre une issue avec un lien).
4. Re-signature : automatique. Dès que la clé du secret n'est pas celle
   qui a signé la base actuelle, le workflow de publication re-signe la
   base (révision + 1). Il s'exécute à chaque fusion qui touche
   `reputation/` ou la liste des clés de confiance, ou à la main (*Run
   workflow*).
5. Premier import : *Actions → Base de réputation : collecte → Run
   workflow*, puis relire la PR.
6. Déploiement automatique du site : Railway met en attente les
   déploiements déclenchés par un commit du bot. Dans Railway : projet
   « Diwall » → *Settings → Tokens* → créer un jeton de projet pour
   l'environnement `production`, puis l'ajouter comme secret `RAILWAY_TOKEN`
   des environnements GitHub `publication` et `release` (la release met à
   jour la fiche de téléchargement du site). Le workflow demande alors le
   déploiement du commit publié ; sans ce secret, il avertit et le
   déploiement attend une approbation dans le tableau de bord.

## Limites

- `firefox.jsonl` est vide : aucune source ne donne d'extensions Firefox, et
  la collecte Mozilla ne vérifie que des extensions déjà signalées. Le site le
  dit (« Ce que Diwall ne regarde pas »).
- Les identifiants extraits d'une page peuvent inclure une extension citée
  pour une autre raison : c'est le rôle de la relecture et de
  `exceptions.jsonl`.
- Les PR ouvertes par GitHub Actions ne déclenchent pas la CI ; la
  collecte exécute elle-même ses tests et l'aperçu des verdicts.
- Réutiliser une liste tierce suppose que sa licence le permette : la
  licence relevée figure dans chaque compte rendu.
