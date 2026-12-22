# Signature de code

Sans signature, Windows SmartScreen affiche « Windows a protégé votre
ordinateur » au premier lancement, et certains antivirus se méfient de l'exe.
La signature affiche un éditeur à la place de « Éditeur inconnu ». Elle ne
supprime pas toujours l'alerte tout de suite : SmartScreen tient aussi compte
du nombre de téléchargements.

## Choix retenu : SignPath Foundation

SignPath Foundation signe gratuitement les projets libres. L'éditeur affiché
par Windows est alors « SignPath Foundation », pas « Diwall ». Le certificat
et sa clé restent chez eux : le dépôt ne contient qu'un jeton d'accès.

Conditions principales (<https://signpath.org/terms>) : licence libre
approuvée par l'OSI, dépôt public, exe construit par la CI depuis ce dépôt,
double authentification sur GitHub et SignPath, approbation manuelle de
chaque signature de version, politique de signature publiée sur le site.

L'admission est décidée par SignPath. Leurs conditions excluent les outils
de piratage ; Diwall ne cherche ni n'exploite de faille, mais il lit la
configuration de sécurité du PC : le dire clairement dans la demande.

## Mise en place

1. Déposer la demande sur <https://signpath.org/>, avec l'adresse du
   dépôt et celle du site.
2. Une fois le projet accepté, créer dans SignPath le projet `diwall`, la
   politique `release-signing` et la configuration ci-dessous, puis relier le
   projet au dépôt GitHub.
3. Dans GitHub, *Settings → Secrets and variables → Actions* : secret
   `SIGNPATH_API_TOKEN`, variable `SIGNPATH_ORGANISATION` (identifiant de
   l'organisation). Si les noms du projet ou de la politique diffèrent,
   variables `SIGNPATH_PROJET` et `SIGNPATH_POLITIQUE`.
4. Publier la politique de signature sur le site (texte ci-dessous) et
   retirer du site et du README la mention « pas encore signé ».

```xml
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <pe-file path="diwall-*-windows-x64.exe">
      <authenticode-sign />
    </pe-file>
  </zip-file>
</artifact-configuration>
```

Dès que la variable existe, le job `signer` de `release.yml` envoie l'exe à
SignPath, attend l'approbation (deux heures au plus) et vérifie que le fichier
reçu porte une signature valide et horodatée. Si la signature échoue, la
release s'arrête : un exe non signé n'est pas publié à la place. Supprimer la
variable revient à publier sans signature.

Cette étape et la configuration ci-dessus n'ont pas encore été exécutées :
elles sont à essayer sur la première version signée.

## Politique de signature à publier (après acceptation)

> Free code signing provided by [SignPath.io](https://about.signpath.io/),
> certificate by [SignPath Foundation](https://signpath.org/).
>
> Auteur, relecteur et approbateur : Valentin Bertho.
>
> Diwall n'envoie aucune donnée. Il télécharge la liste des logiciels
> signalés seulement si l'utilisateur le demande. Voir la politique de
> confidentialité.
