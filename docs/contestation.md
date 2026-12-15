# Contestation d'un signalement (VIG-63)

Diwall peut signaler à tort une extension ou un outil d'accès à distance :
base de réputation incomplète, règle trop large, changement d'éditeur. Ce
document décrit comment un utilisateur ou un éditeur conteste un signalement,
et comment l'équipe le traite.

## Côté utilisateur

1. Dans le volet de détail d'un élément « À vérifier » ou « À retirer »
   (extension ou outil d'accès à distance), cliquer sur « Signaler une
   erreur… ».
2. Diwall affiche **exactement** ce qui sera transmis : type d'élément,
   identifiant public (ID de l'extension dans sa boutique, identifiant de
   l'outil dans la base), codes des motifs, révision de la base, version de
   Diwall. Aucun nom, chemin, nom de profil ni liste des autres extensions.
3. « Ouvrir le formulaire » ouvre dans le navigateur le modèle d'issue
   `.github/ISSUE_TEMPLATE/contestation.yml`, pré-rempli. Diwall n'envoie
   rien : la personne ajoute son explication et soumet elle-même (compte
   GitHub nécessaire).

Le formulaire est publié dans le dépôt **public**
[`ValentinBertho/Diwall-releases`](https://github.com/ValentinBertho/Diwall-releases/issues/new?template=contestation.yml)
(le dépôt du code est privé). Un éditeur d'extension peut l'ouvrir
directement, avec l'ID public de son extension ; le site y renvoie aussi.
Les tickets sont publics. La copie de référence du modèle reste
`.github/ISSUE_TEMPLATE/contestation.yml` : la garder identique à celle de
`Diwall-releases`, et y créer le label `contestation`.

## Côté équipe

**Délai indicatif** : premier retour sous 7 jours ; décision sous 30 jours.

**Tri** (étiquette `contestation`, posée par le modèle) :

1. Reproduire : retrouver l'élément dans la base (`outils/publier-base`,
   fichier source de la révision indiquée) ou la règle désignée par le code
   de motif (crates `extensions`, `acces_distance`, `demarrage`).
2. Classer :
   - **Base de réputation** (motif `reputation…`) : vérifier la source de
     l'entrée et l'état actuel de l'extension (boutique, éditeur, historique
     des versions).
   - **Règle** (permissions, source hors boutique, éditeur inattendu…) :
     vérifier si la règle s'applique comme prévu. Une règle juste mais mal
     expliquée se corrige dans le texte du motif, pas dans le verdict.

**Critères pour retirer ou adoucir un signalement de la base** :

- l'entrée reposait sur une source unique non confirmée ;
- l'extension a changé de propriétaire ou de code et la version actuelle
  n'a plus le comportement reproché (vérifié sur le code publié) ;
- l'identifiant a été confondu avec une autre extension.

Ne suffisent pas : la popularité de l'extension, une demande sans élément
vérifiable, une promesse de correction future.

**Publication** : la correction entre dans une nouvelle révision de la base
(`outils/publier-base`, révision strictement croissante, signature
Ed25519), embarquée dans la version suivante de Diwall. Le ticket est fermé
avec la révision qui contient la correction ; un refus est motivé.

**Confidentialité** : si un ticket contient une donnée personnelle (chemin
avec un nom d'utilisateur, capture d'écran), l'équipe la masque avant toute
autre réponse.
