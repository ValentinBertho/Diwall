# ADR 0003 — Mise à jour en ligne de la base de réputation

- **Statut :** accepté le 14/12/2026 et mis en œuvre (crate `telechargement`, option à activer)
- **Date :** 11/12/2026
- **Tickets :** VIG-61 (mise à jour en ligne et copie embarquée), en lien
  avec VIG-60 (format et signature) et VIG-62 (outil de publication)

## Contexte

La base de réputation (VIG-60) est un fichier unique, signé en Ed25519 :

```json
{"enveloppe": 1, "cle": "<identifiant de clé, 8 octets en hexa>",
 "signature": "<64 octets en hexa>", "charge": "<JSON de la base, en texte>"}
```

Le message signé est `diwall-reputation-v1\n` suivi des octets UTF-8 de
`charge`. La charge porte `versionFormat`, `revision` (entier croissant) et
`publieLe` (AAAA-MM-JJ). L'exe embarque une copie (`include_bytes!`) et lit,
s'il existe, `%LOCALAPPDATA%\Diwall\reputation\base.json`. La copie locale
n'est retenue que si elle est **valide** (enveloppe, clé de confiance,
signature, format connu) et **plus récente** (`revision` strictement
supérieure à celle de la copie embarquée). Sinon : copie embarquée, avec un
avertissement si la copie locale était illisible ou refusée. Ce mécanisme
est en place et testé ; il ne manque que le téléchargement.

Contraintes produit :

- **Aucun appel réseau** dans les jalons actuels et « aucune télémétrie » ;
  la spec demande un « téléchargement simple, sans données envoyées ».
- Exe portable de moins de 15 Mo, pas d'installation, pas de service.
- Hors ligne, l'outil doit rester pleinement utilisable (copie embarquée).

## Décision proposée

### Transport

- **HTTPS vers une URL fixe**, compilée dans l'exe (constante, pas de
  réglage) : par exemple `https://<domaine du projet>/reputation/v1/base.json`
  — le domaine reste à choisir (voir questions ouvertes). Le `v1` suit
  `enveloppe` : une enveloppe 2 serait publiée à une autre URL, et les exe
  anciens continueraient de lire la v1.
- **Une seule requête `GET`**, sans en-tête ajouté hormis ce qu'impose HTTP
  (`Host`, `Accept`). `User-Agent` fixe et générique (`Diwall`), **sans
  version ni identifiant** : la version de l'exe n'apporte rien au serveur.
  Pas de cookie, pas de paramètre, pas d'en-tête conditionnel
  (`If-None-Match` avec un ETag peut servir de pisteur, et
  `If-Modified-Since` révélerait la révision déjà présente) : le fichier
  fait quelques dizaines de Ko, on le télécharge en entier.
- **Aucune donnée envoyée** : ni identifiant de poste, ni liste
  d'extensions, ni résultat d'analyse. Le serveur ne voit que l'adresse IP,
  inévitable, et doit être un hébergement statique sans journal applicatif
  (CDN de fichiers statiques).
- TLS par `rustls` avec les racines du système (`rustls-platform-verifier`),
  comme le prévoit `CLAUDE.md` §2 ; pas d'OpenSSL. Le chiffrement n'est pas
  ce qui protège l'intégrité (la signature s'en charge) : il masque aux
  intermédiaires le contenu échangé et l'URL exacte.
- Taille plafonnée à 8 Mio pendant le téléchargement (même borne que la
  lecture locale), délai global de 15 s, annulable, jamais bloquant pour
  l'analyse.

### Vérification et écriture

1. Le corps reçu passe par **exactement le même code** que la copie locale
   (`reputation::ouvrir`) : enveloppe, clé de confiance embarquée, signature,
   format.
2. **Révision monotone** : on n'accepte que `revision` strictement supérieure
   au maximum de la copie embarquée et de la copie locale actuelle. Une
   révision égale ou inférieure est ignorée (pas d'avertissement : c'est le
   cas normal « déjà à jour »). Cela empêche un retour arrière vers une base
   signée plus ancienne (attaque par rejeu).
3. Écriture **atomique** dans `reputation\base.json` (fichier temporaire dans
   le même dossier, `sync`, renommage), comme l'historique. Un échec
   d'écriture laisse la copie précédente intacte.
4. La base est relue à l'analyse suivante (elle l'est déjà à chaque analyse).

Une base refusée n'est jamais écrite sur le disque.

### Déclenchement : option à activer (recommandé) plutôt que téléchargement au lancement

| | Option à activer (*opt-in*) | Au lancement, désactivable (*opt-out*) |
|---|---|---|
| Promesse « aucun appel réseau » | tenue par défaut | rompue par défaut |
| Fraîcheur de la base | dépend de l'utilisateur | toujours à jour |
| Pare-feu, proxy d'entreprise | aucun bruit tant que l'option est éteinte | alerte possible au premier lancement d'un exe inconnu |
| Exe portable lancé sur un poste tiers (dépannage) | aucune trace réseau | une requête vers notre domaine |
| Complexité | un bouton et une préférence | une préférence et un premier lancement à expliquer |

**Recommandation : opt-in**, sous la forme d'un bouton explicite
« Mettre à jour la base de réputation » dans les détails de l'analyse (à
côté de la révision et de la date, déjà affichées), plus une case
« Vérifier à chaque lancement » décochée par défaut. Raisons : Diwall se
présente comme un outil qui ne parle à personne ; un premier lancement qui
contacte un serveur contredirait ce discours au moment précis où
l'utilisateur jauge la confiance qu'il accorde à l'outil, et un exe portable
est souvent lancé sur la machine de quelqu'un d'autre. La fraîcheur est
compensée par la copie embarquée, renouvelée à chaque version de l'exe, et
par l'affichage de la date de la base (l'utilisateur voit qu'elle vieillit).

Si l'équipe préfère l'opt-out, il faut au minimum : un écran de premier
lancement qui le dit avant toute requête, et une préférence persistée qui
coupe aussi la vérification au lancement.

### Ce qui reste hors périmètre

- Pas de mise à jour de l'exe lui-même (sujet distinct, `tauri-plugin-updater`).
- Pas de téléchargement différentiel : la base fait quelques dizaines de Ko.
- Pas de miroir ni de liste d'URL : une URL, une clé de confiance (plus la
  suivante en cas de rotation, déjà prévue par `CLES_DE_CONFIANCE`).

## Mise en œuvre (14/12/2026)

- **URL** : `https://site-production-33e8e394.up.railway.app/reputation/v1/base.json`
  (constante `telechargement::URL_BASE`). Le fichier est servi par le site
  de Diwall (`site/`, VIG-83), hébergé sur Railway : Caddy, fichiers
  statiques, **journal d'accès désactivé**, sans ETag sur la base,
  `Cache-Control: max-age=300`. La plateforme garde ses propres journaux
  HTTP (adresse IP), que nous ne pouvons pas désactiver entièrement :
  c'est écrit dans la politique de confidentialité. **Un domaine propre au
  projet est préférable avant la v1 publique** : l'URL est compilée dans
  l'exe, en changer impose une nouvelle version (questions ouvertes).
- **Client HTTP écrit à la main** (`crates/telechargement/src/http.rs`,
  ~250 lignes) sur `std::net` + `rustls` : `ureq` reste interdit par
  `cargo deny` (client généraliste : redirections, proxy, cookies,
  compression dont on ne veut pas). Requête exacte :
  `GET … HTTP/1.1`, `Host`, `User-Agent: Diwall`, `Accept: */*`,
  `Connection: close`. Réponse : `200` seulement, `Content-Length`,
  `chunked` ou jusqu'à la fermeture ; compression refusée ; redirection
  refusée. Parseur couvert par proptest.
- **TLS** : `rustls` 0.23 sans fonctionnalités par défaut (`ring`, `std`,
  `tls12`) et `rustls-platform-verifier` (magasin de certificats de
  Windows : mêmes racines et mêmes révocations que le navigateur, proxys
  d'inspection d'entreprise compris). `ring` est marqué obsolète par
  rustls 0.23.48 faute d'échange de clés post-quantique : choix assumé,
  le fichier est public et son intégrité tient à sa signature Ed25519 ;
  `aws-lc-rs` ajouterait CMake/NASM à la compilation (interdit par
  `cargo deny`, comme toute utilisation de `rustls` hors de cette crate).
- **Taille** : exe `x86_64-pc-windows-gnu` de 5 446 656 à 6 384 128 octets
  (+0,9 Mio). La cible de 15 Mo reste loin.
- **Déclenchement** : bouton « Mettre à jour la base de réputation » dans
  les détails de l'analyse (annulable) ; case « Mettre à jour la base au
  lancement » du menu « … », décochée par défaut, qui fait passer la mise à
  jour avant l'analyse automatique. Commandes `mettre_a_jour_base` et
  `annuler_mise_a_jour_base` ; aucune permission `http` côté JS.
- **Non fait** : pas de proxy explicite (un proxy d'entreprise qui impose
  `CONNECT` bloque la mise à jour : erreur « site injoignable », la copie
  embarquée reste utilisée) ; résolution DNS non interruptible (API du
  système), le délai global est revérifié juste après.

## Conséquences

- Nouvelle dépendance réseau (`rustls`, client HTTP minimal) à mesurer contre
  la cible de 15 Mo avant de l'accepter ; elle vivrait dans une crate dédiée,
  appelée seulement par `src-tauri`, pour que `reputation` reste sans réseau.
- Capability Tauri : une commande `mettre_a_jour_base` (annulable,
  avancement par événement), aucune permission `http` côté JS.
- Le critère « Repli sur la copie embarquée hors ligne » est déjà satisfait ;
  « Date de la base affichée » aussi. Seul le téléchargement reste à écrire,
  après validation de cet ADR.
- La publication (VIG-62) devient : signer avec la clé de production
  (`publier-base signer`), vérifier (`publier-base verifier`), déposer le
  fichier à l'URL fixe. La clé privée ne quitte pas la machine du mainteneur.
