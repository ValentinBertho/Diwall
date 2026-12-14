# Politique de confidentialité de Diwall

*Version applicable à Diwall 0.x. Le même texte, résumé, est affiché dans
l'application (lien « Confidentialité » en bas de la fenêtre), sans accès au
réseau.*

## En bref

Diwall analyse votre PC **localement**. Il n'envoie **rien** sur Internet :
pas de compte, pas de télémétrie, pas de statistiques d'usage, pas de rapport
de plantage, pas de vérification de mise à jour. L'éditeur de Diwall ne reçoit
aucune donnée vous concernant.

## Ce que Diwall lit

Pour répondre à « Qu'est-ce qui a changé sur mon PC, et est-ce que c'est
normal ? », Diwall lit, en lecture seule :

- la liste des navigateurs installés (Chrome, Edge, Brave, Firefox), leurs
  profils et les extensions de ces profils (nom, version, permissions,
  source, état) ;
- les programmes lancés au démarrage, les tâches planifiées et les services ;
- la version de Windows et son état de support.

Il ne lit **ni** votre historique de navigation, **ni** vos mots de passe,
**ni** vos cookies, **ni** le contenu de vos documents.

## Ce que Diwall enregistre, et où

Tout est enregistré sur votre PC, dans votre profil Windows, sous
`%LOCALAPPDATA%\Diwall\` (rien à côté de l'exe, rien dans les profils de
navigateur ; le registre n'est modifié que par les actions que vous
confirmez, voir plus bas) :

| Élément | Emplacement | Contenu | Durée |
|---|---|---|---|
| Historique des analyses | `historique\scan-<date>.json` | la liste des éléments relevés (noms, versions, emplacements, verdicts) | les 24 dernières analyses ; les plus anciennes sont supprimées automatiquement |
| Préférences | `preferences.json` | par exemple « analyser au lancement » | jusqu'à effacement |
| Retraits demandés | `retraits.json` | les extensions dont vous avez demandé le retrait, pour vérifier à l'analyse suivante qu'elles ont disparu | jusqu'à confirmation du retrait |
| Rappel mensuel | `rappel.json` | si vous l'avez activé, et l'emplacement de Diwall.exe visé par la tâche | jusqu'à désactivation ou effacement |
| Éléments approuvés | sous `%LOCALAPPDATA%\Diwall\` | les éléments que vous avez marqués comme normaux | jusqu'à effacement |
| Sauvegardes des actions | `sauvegardes\action-<id>.json` | pour chaque action confirmée (désactivation au démarrage, blocage d'extension) : la valeur de registre avant et après, et le nom de l'élément | conservées, y compris par « Tout effacer », pour pouvoir annuler l'action |
| Journal technique | `journal\diwall.log` | étapes et durées, pour le support ; aucune donnée personnelle | 1 Mo au plus, remplacé en continu |
| Données de l'interface | `webview\` | cache du moteur d'affichage de Windows (WebView2) | jusqu'à effacement |

Les emplacements relevés peuvent contenir votre nom d'utilisateur Windows
(par exemple `C:\Users\<nom>\…`) ; ils restent sur votre PC.

## Effacer vos données

- Dans l'application : menu « … » puis « Tout effacer » (supprime aussi la
  tâche de rappel mensuel, si vous l'aviez activée).
- À la main : fermer Diwall, puis supprimer le dossier
  `%LOCALAPPDATA%\Diwall` (le coller dans la barre d'adresse de
  l'Explorateur). Supprimer ensuite l'exe suffit à retirer Diwall : il ne
  s'installe pas.

## Actions sur votre PC

Diwall ne modifie rien de lui-même. Les seuls effets sont ceux que vous
déclenchez : « Ouvrir la page des extensions » lance votre navigateur sur sa
page de gestion des extensions (c'est vous qui retirez l'extension) ;
« Désactiver au démarrage » et « Bloquer cette extension » écrivent une
valeur dans le registre, après vous avoir montré exactement laquelle et
avoir obtenu votre confirmation. Ces deux actions sont annulables depuis la
vue « Actions » et n'envoient rien sur Internet.

**Rappel mensuel** (désactivé par défaut) : si vous l'activez, Diwall crée
une tâche planifiée Windows à votre nom, `\Diwall\Rappel mensuel`, qui
relance Diwall une fois par mois. Elle reste sur votre PC, s'exécute sans
droits administrateur et ne contacte aucun serveur. Elle est supprimée quand
vous désactivez le rappel ou utilisez « Tout effacer » ; vous pouvez aussi la
supprimer dans le Planificateur de tâches de Windows.

## Signaler une erreur

Si un signalement vous semble erroné, « Signaler une erreur… » ouvre dans
votre navigateur un formulaire GitHub pré-rempli. Diwall vous montre avant
l'ouverture exactement ce qui y figure : type d'élément, identifiant public
(celui de la boutique de l'extension ou de l'outil), codes des motifs,
révision de la base et version de Diwall. Ni nom, ni chemin, ni nom de
profil. Diwall n'envoie rien lui-même : c'est vous qui soumettez le
formulaire, avec votre compte GitHub, et le contenu est alors visible des
personnes qui ont accès au dépôt.

## RGPD

Aucune donnée personnelle n'est collectée ni traitée par l'éditeur : les
traitements ont lieu uniquement sur votre appareil, sous votre seul contrôle.
Il n'y a donc ni transfert, ni sous-traitant, ni durée de conservation chez
l'éditeur. Pour toute question : voir la page du projet.

## Évolutions

Des fonctions futures pourraient avoir besoin du réseau (par exemple la mise
à jour d'une base de réputation des extensions, ou la mise à jour de Diwall).
Elles seront **désactivées par défaut**, décrites ici avant leur arrivée, et
n'enverront jamais le contenu de vos analyses. Toute modification de cette
politique sera indiquée dans les notes de version.
