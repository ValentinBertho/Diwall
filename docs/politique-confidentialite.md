# Politique de confidentialité de Diwall

*Version applicable à Diwall 0.x. Le même texte, résumé, est affiché dans
l'application (lien « Confidentialité » en bas de la fenêtre), sans accès au
réseau, et en entier sur le site de Diwall (`site/www/confidentialite.html`).*

## Résumé

Diwall analyse votre PC localement et n'envoie rien sur Internet. Il n'y a
pas de compte, et Diwall ne transmet ni statistiques d'usage ni rapports de
plantage. L'éditeur de Diwall ne reçoit aucune donnée vous concernant.

Une seule fonction utilise le réseau, et seulement si vous la
déclenchez : la mise à jour de la liste des logiciels signalés (voir plus bas).

WebView2, le composant de Windows qui affiche la fenêtre de Diwall, peut
envoyer à Microsoft des données de diagnostic, selon vos réglages de
confidentialité Windows. Diwall n'y ajoute rien. À partir de la version
0.2.0, Diwall demande à WebView2 de ne pas envoyer ses rapports de plantage :
ils restent dans le dossier `webview\` de votre PC.

## Ce que Diwall lit

Pour répondre à « Qu'est-ce qui a changé sur mon PC, et est-ce que c'est
normal ? », Diwall lit, en lecture seule :

- les navigateurs (Chrome, Edge, Brave, Firefox, leurs versions de test,
  Vivaldi, Opera), leurs profils, les extensions de ces profils (nom,
  version, permissions, source, état) et quelques réglages des profils
  (page d'accueil, moteur de recherche, sites autorisés à afficher des
  notifications) ;
- les programmes lancés au démarrage, les tâches planifiées, les
  programmes installés et les services ;
- les outils de prise en main à distance présents ;
- les comptes Windows du PC et les membres du groupe Administrateurs ;
- l'état du pare-feu, de l'antivirus, du proxy, du DNS, du fichier hosts,
  des certificats racine et des stratégies des navigateurs ;
- les raccourcis de navigateur (Bureau, menu Démarrer, barre des tâches)
  et les programmes récents du dossier Téléchargements (nom et signature,
  jamais leur adresse d'origine) ;
- la version de Windows et son état de support.

Il ne lit ni votre historique de navigation, ni vos mots de passe,
ni vos cookies, ni le contenu de vos documents.

## Ce que Diwall enregistre, et où

Tout est enregistré sur votre PC, dans votre profil Windows, sous
`%LOCALAPPDATA%\Diwall\` (rien à côté de l'exe, rien dans les profils de
navigateur ; le registre n'est modifié que par les actions que vous
confirmez, voir plus bas). En mode portable (fichier `diwall.portable` à
côté de l'exe), le même contenu est écrit sur la clé, dans
`data\postes\<identifiant du PC>\`, et rien dans votre profil :

| Élément | Emplacement | Contenu | Durée |
|---|---|---|---|
| Historique des analyses | `historique\scan-<date>.json` | la liste des éléments relevés (noms, versions, emplacements, verdicts) | les 24 dernières analyses ; les plus anciennes sont supprimées automatiquement |
| Préférences | `preferences.json` | par exemple « analyser au lancement », la langue, la taille du texte, « mettre à jour la liste des logiciels signalés » | jusqu'à effacement |
| Liste des logiciels signalés téléchargée | `reputation\base.json` | la dernière liste signée, si vous l'avez mise à jour (aucune donnée vous concernant) | jusqu'à la mise à jour suivante ou la suppression du dossier |
| Retraits demandés | `retraits.json` | les extensions dont vous avez demandé le retrait, pour vérifier à l'analyse suivante qu'elles ont disparu | jusqu'à confirmation du retrait |
| Rappel d'analyse | `rappel.json` | si vous l'avez activé, sa fréquence, l'emplacement de Diwall.exe visé par la tâche et, pour le rappel discret, la date avant laquelle il n'essaie pas de nouveau | jusqu'à désactivation ou effacement |
| Nom du poste | `poste-libelle.json` | le nom que vous avez donné au PC, s'il y en a un | jusqu'à effacement |
| Mode parc | `parc.json` | le dossier de rapports choisi, le dépôt activé ou non, l'empreinte du référentiel confirmé | jusqu'à effacement |
| Éléments approuvés | sous `%LOCALAPPDATA%\Diwall\` | les éléments que vous avez marqués comme normaux | jusqu'à effacement |
| Sauvegardes des actions | `sauvegardes\action-<id>.json` | pour chaque action confirmée (désactivation au démarrage, blocage d'extension) : la valeur de registre avant et après, et le nom de l'élément | conservées, y compris par « Tout effacer », pour pouvoir annuler l'action |
| Journal technique | `journal\diwall.log` | étapes et durées, pour le support ; aucune donnée personnelle | 1 Mo au plus, remplacé en continu |
| Données de l'interface | `webview\` | cache du moteur d'affichage de Windows (WebView2) et ses rapports de plantage éventuels | jusqu'à effacement |

Les emplacements relevés peuvent contenir votre nom d'utilisateur Windows
(par exemple `C:\Users\<nom>\…`) ; ils restent sur votre PC.

## Effacer vos données

- Dans l'application : menu « … » puis « Tout effacer » (supprime aussi la
  tâche de rappel d'analyse, si vous l'aviez activée). Jusqu'à la version
  0.3.0, `preferences.json` et `retraits.json` restent : supprimez-les à la
  main.
- À la main : fermer Diwall, puis supprimer le dossier
  `%LOCALAPPDATA%\Diwall` (le coller dans la barre d'adresse de
  l'Explorateur). Supprimer ensuite l'exe suffit à retirer Diwall : il ne
  s'installe pas.

## Actions sur votre PC

Diwall ne modifie rien de lui-même. Les seuls effets sont ceux que vous
déclenchez : « Ouvrir la page des extensions » lance votre navigateur, qui
peut n'afficher qu'un nouvel onglet : la page des extensions est dans son
menu (c'est vous qui retirez l'extension) ;
« Ne plus l'ouvrir avec Windows » et « Bloquer cette extension » écrivent
une valeur dans le registre, après vous avoir montré ce qui va changer (la
valeur exacte est sous « Détails techniques ») et avoir obtenu votre
confirmation. Ces deux actions sont annulables depuis « Mes décisions » et
n'envoient rien sur Internet.

Rappel d'analyse (désactivé par défaut, absent en mode portable) : si
vous l'activez, Diwall crée une tâche planifiée Windows à votre nom,
`\Diwall\Diwall – rappel d'analyse`, qui relance Diwall une fois par mois
ou par semaine. Avec le choix « Chaque semaine, dès que vous utilisez le
PC », la tâche se déclenche aussi à l'ouverture de session et au
déverrouillage de votre compte, dont l'identifiant technique Windows (SID)
figure dans la tâche ; Diwall se referme sans rien faire si la dernière
analyse a moins de 7 jours. Elle reste sur votre PC, s'exécute sans
droits administrateur et ne contacte aucun serveur. Elle est supprimée quand
vous désactivez le rappel ou utilisez « Tout effacer » ; vous pouvez aussi la
supprimer dans le Planificateur de tâches de Windows.

## Mode parc

Si vous choisissez un dossier de rapports et activez « Déposer le rapport
dans ce dossier après chaque analyse », Diwall y écrit après chaque analyse
le rapport de ce PC (`diwall-poste-<identifiant>.json`, remplacé à chaque
fois). Nom d'utilisateur, profils et comptes y sont masqués par défaut ; vos
notes n'y figurent jamais. Le dossier est celui que vous avez choisi
(réseau, OneDrive…) : Diwall ne contacte aucun serveur, ce sont les
personnes ayant accès au dossier qui voient les rapports. L'accueil de
Diwall le rappelle tant que le dépôt est actif. Un référentiel commun
(`diwall-referentiel.json`) n'est écrit dans ce dossier que si vous
cliquez sur « Publier mes éléments reconnus ».

Ouvrir un rapport reçu ne copie rien : le fichier est lu puis affiché.

## Signaler une erreur

Si un signalement vous semble erroné, « Signaler une erreur… » ouvre dans
votre navigateur un formulaire GitHub pré-rempli. Diwall vous montre avant
l'ouverture exactement ce qui y figure : type d'élément, identifiant public
(celui de la boutique de l'extension ou de l'outil), codes des motifs,
révision de la base et version de Diwall. Ni nom, ni chemin, ni nom de
profil. Dès l'ouverture du formulaire, votre navigateur transmet ces
informations à GitHub, avec votre adresse IP, comme pour toute page web. Le
signalement n'est publié que si vous soumettez le formulaire, avec votre
compte GitHub ; il est alors public.

## Mise à jour de la liste des logiciels signalés

La liste des logiciels signalés (extensions signalées, outils d'accès à distance,
cycle de vie de Windows) est livrée dans l'exe. Vous pouvez la mettre à jour
à la demande : bouton « Mettre à jour la liste des logiciels signalés » dans
le détail de l'analyse, ou option du même nom dans les réglages avancés du
menu « … », désactivée par défaut.

- Diwall fait alors une seule requête `GET` vers
  `https://site-production-33e8e394.up.railway.app/reputation/v1/base.json`.
  Elle ne contient aucune donnée de votre PC : ni identifiant, ni
  version de Diwall, ni résultat d'analyse, ni cookie. Seuls les en-têtes
  imposés par le protocole sont envoyés (`Host`, `User-Agent: Diwall`,
  `Accept`, `Connection`).
- Le fichier reçu n'est utilisé que si sa signature est valide et s'il
  est plus récent que la base en service ; sinon il est ignoré.
- Comme pour toute page web, l'hébergeur du site (Railway, société
  américaine) voit votre adresse IP et l'heure de la
  requête. Le site ne tient aucun journal applicatif (journal d'accès
  désactivé) ; la plateforme d'hébergement conserve ses propres journaux
  techniques de requêtes, que l'éditeur ne peut pas désactiver entièrement
  et n'exploite pas.

La liste contient aussi le numéro de la dernière version de Diwall. Votre PC
le compare à la version que vous utilisez et affiche un message si une
version plus récente existe. Votre version n'est pas envoyée, et Diwall ne
télécharge pas la nouvelle : le bouton ouvre la page du site dans votre
navigateur.

Sans cette action, Diwall ne contacte aucun serveur.

## RGPD

L'analyse a lieu uniquement sur votre appareil, sous votre seul contrôle :
l'éditeur ne collecte ni ne traite le contenu de vos analyses. La seule
donnée personnelle qui puisse lui parvenir est l'adresse IP vue par
l'hébergeur du site lors d'une mise à jour de la base que vous avez
demandée ; elle n'est ni conservée dans un journal applicatif, ni associée à
un identifiant, ni utilisée. Pour toute question : voir la page du projet.

## Statistiques

Diwall ne collecte aucune statistique d'usage, même anonyme et même
facultative : c'est un choix de conception. Diwall ne contient aucun code
d'envoi de statistiques.

## Évolutions

Une fonction future qui aurait besoin du réseau (par exemple la mise à jour
de Diwall lui-même) serait désactivée par défaut, décrite ici avant son
arrivée, et n'enverrait jamais le contenu de vos analyses. Toute
modification de cette politique est indiquée dans les notes de version.
