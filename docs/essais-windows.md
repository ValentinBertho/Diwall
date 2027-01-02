# Essais à la main sous Windows

À faire avant de publier une version, sur un vrai Windows 10 et un vrai
Windows 11. Un seul essai en échec dans les parties 3 à 6 suffit pour ne pas
publier.

La CI vérifie déjà, sur des machines Windows Server en anglais : l'écriture et
l'annulation des six clés de registre, directement et par l'exe ; la lecture
en administrateur et en compte standard ; l'ouverture de l'exe et le rappel
discret. Elle ne voit ni l'écran, ni l'invite d'autorisation, ni un Windows
familial en français.

## 1. Préparer le PC

- Un PC de test ou une machine virtuelle, avec un point de restauration ou un
  instantané. Pas de PC géré par une entreprise.
- Deux comptes Windows : un administrateur, et un compte standard. Les essais
  se font dans le compte standard. Il faut connaître le mot de passe de
  l'administrateur.
- Chrome, Edge, Brave et Firefox installés, chacun ouvert une fois dans le
  compte standard. Une extension sans importance dans chacun.
- Un petit programme qui s'ouvre avec Windows, dans le compte standard.
- L'exe de la version à essayer, pris dans l'onglet Actions de GitHub (CI du
  commit), et copié dans un dossier du compte standard.

Avant de commencer, vérifier que Chrome, Edge et Brave n'affichent pas déjà
« Géré par votre organisation » : menu du navigateur, tout en bas, ou
`chrome://management`, `edge://management`, `brave://management`.

Noter : date, version de Diwall, version et build de Windows (`winver`),
version de chaque navigateur.

## 2. Ouverture et analyse, en compte standard

| Essai | Attendu | Win 10 | Win 11 |
|---|---|---|---|
| Ouvrir l'exe | La fenêtre s'affiche, sans demande d'autorisation administrateur | ☐ | ☐ |
| « Lancer l'analyse » | Elle se termine ; noter la durée | ☐ | ☐ |
| Lire le Bilan | Les tâches réservées à l'administrateur sont nommées sous le résultat ; ce n'est pas présenté comme une panne | ☐ | ☐ |
| Détail de l'analyse, Extensions | Les extensions de Chrome, Edge, Brave et Firefox sont là, avec le bon profil | ☐ | ☐ |
| Détail de l'analyse, Démarrage | Le programme qui s'ouvre avec Windows est là | ☐ | ☐ |
| Windows en thème clair puis sombre | Tout reste lisible | ☐ | ☐ |

## 3. Ne plus ouvrir un programme avec Windows

| Essai | Attendu | Win 10 | Win 11 |
|---|---|---|---|
| Détail du programme de test, « Ne plus l'ouvrir avec Windows », confirmer | Fait sans demande d'autorisation (entrée du compte) | ☐ | ☐ |
| Gestionnaire des tâches, Démarrage | Le programme est « Désactivé » | ☐ | ☐ |
| Fermer la session et la rouvrir | Le programme ne s'ouvre pas | ☐ | ☐ |
| « Mes décisions », « Annuler », confirmer | L'état devient « Annulée » | ☐ | ☐ |
| Gestionnaire des tâches, puis nouvelle session | « Activé », et le programme s'ouvre | ☐ | ☐ |
| Même essai sur une entrée commune à tous les comptes | Windows demande le mot de passe d'un administrateur ; l'écriture et l'annulation réussissent | ☐ | ☐ |

## 4. Bloquer une extension, puis annuler

À faire pour Chrome, Edge et Brave. Diwall ne propose pas ce blocage pour
Firefox.

Fermer complètement le navigateur avant chaque contrôle, y compris l'icône près
de l'horloge. Edge et Chrome peuvent rester ouverts en arrière-plan : au
besoin, `chrome://restart` ou `edge://restart`.

| Étape | Attendu | Chrome | Edge | Brave |
|---|---|---|---|---|
| 1. Détail de l'extension, Options avancées, « Bloquer cette extension » | La fenêtre annonce « Géré par votre organisation » et l'autorisation administrateur | ☐ | ☐ | ☐ |
| 2. Confirmer, puis refuser l'invite de Windows | Diwall dit que l'autorisation a été refusée ; rien dans « Mes décisions » | ☐ | ☐ | ☐ |
| 3. Recommencer et donner le mot de passe administrateur | « Appliquée » dans « Mes décisions » | ☐ | ☐ | ☐ |
| 4. Rouvrir le navigateur | L'extension est désactivée ; le menu affiche « Géré par votre organisation » | ☐ | ☐ | ☐ |
| 5. Relancer l'analyse | Diwall ne signale pas son propre blocage comme une règle suspecte | ☐ | ☐ | ☐ |
| 6. « Mes décisions », « Annuler », confirmer, mot de passe | « Annulée » | ☐ | ☐ | ☐ |
| 7. Rouvrir le navigateur | « Géré par votre organisation » a disparu, du menu et de la page `management` | ☐ | ☐ | ☐ |
| 8. Page des extensions | L'extension peut être réactivée et fonctionne | ☐ | ☐ | ☐ |

Faire la suite complète sous Windows 11, et au moins Chrome et Edge sous
Windows 10.

Si l'étape 7 échoue, ouvrir la page `policy` du navigateur (par exemple
`edge://policy`) et noter les règles affichées. Si `ExtensionInstallBlocklist`
y figure encore, c'est un défaut de Diwall. Une autre règle vient d'un autre
programme.

Deux blocages à la fois, dans Edge :

| Essai | Attendu | Win 11 |
|---|---|---|
| Bloquer deux extensions, annuler la première | La seconde reste bloquée, le message reste affiché | ☐ |
| Annuler la seconde | Le message disparaît | ☐ |

## 5. Retirer une extension

| Essai | Attendu | Chrome | Edge | Brave | Firefox |
|---|---|---|---|---|---|
| Détail de l'extension, « Ouvrir Chrome » (ou l'autre navigateur) | Le bon navigateur s'ouvre, sur le bon profil | ☐ | ☐ | ☐ | ☐ |
| « Copier l'adresse », la coller dans le navigateur | La page des extensions s'affiche | ☐ | ☐ | ☐ | ☐ |
| Suivre les étapes et supprimer l'extension | Les noms des menus sont ceux du navigateur en français | ☐ | ☐ | ☐ | ☐ |
| Dans Diwall, demander la vérification, relancer l'analyse | « Extension retirée » | ☐ | ☐ | ☐ | ☐ |

Avec plusieurs profils Firefox, Diwall n'ouvre pas forcément le bon : le volet
indique lequel choisir.

## 6. Tout effacer

| Essai | Attendu | Win 10 | Win 11 |
|---|---|---|---|
| Activer « Rappel d'analyse » | La tâche existe dans le Planificateur de tâches | ☐ | ☐ |
| Menu « Plus d'options », « Tout effacer », confirmer | L'accueil revient ; la tâche a disparu | ☐ | ☐ |
| Ouvrir `%LOCALAPPDATA%\Diwall` | Plus d'historique, de préférences ni de retraits. Restent les sauvegardes des modifications et le journal technique | ☐ | ☐ |

## 7. Autres clés de démarrage et extension signalée

Sur une machine virtuelle ou un PC de test. Dans PowerShell en administrateur :

```powershell
reg add "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\diwall-essai.exe" /v Debugger /d "C:\ProgramData\essai.exe" /f
```

| Essai | Attendu | Win 10 | Win 11 |
|---|---|---|---|
| Analyser avant la commande | Ni « Shell (Winlogon) », ni « Userinit (Winlogon) », ni « AppInit_DLLs » dans Démarrage | ☐ | ☐ |
| Copier un programme non signé en `C:\ProgramData\essai.exe`, lancer la commande, analyser | « essai.exe (diwall-essai.exe) » est « À vérifier », sans bouton « Ne plus l'ouvrir avec Windows » | ☐ | ☐ |
| Même commande avec `sethc.exe` à la place de `diwall-essai.exe` et `cmd.exe` comme programme, analyser | « cmd.exe (sethc.exe) » est « À vérifier » et en tête du bilan. Retirer cette clé aussitôt | ☐ | ☐ |
| Ouvrir une extension classée logiciel malveillant ou espion, répondre « Oui, je l'utilise » | La raison et sa source sont affichées ; une confirmation est demandée, « Annuler » ne change rien | ☐ | ☐ |

Le dernier essai demande une extension réellement signalée : ne l'installer que
dans un profil vide d'une machine de test, ou s'en passer.

Retirer la clé ensuite :

```powershell
reg delete "HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Image File Execution Options\diwall-essai.exe" /f
```

### Services piégés

Toujours sur une machine de test, en administrateur. Les deux services ne sont
jamais démarrés. Copier d'abord un programme non signé en
`C:\ProgramData\essai.dll`.

```powershell
sc.exe create diwall-essai1 binPath= 'rundll32.exe C:\ProgramData\essai.dll,Main' start= demand
sc.exe create diwall-essai2 binPath= 'cmd.exe /c net.exe help' start= demand
```

| Essai | Attendu | Win 10 | Win 11 |
|---|---|---|---|
| Analyser avant les commandes | Dans Programmes et services, aucun service au nom suivi de `_` et d'un code (`cbdhsvc_1a2b3`) | ☐ | ☐ |
| Lancer les commandes, analyser | « diwall-essai1 » est « À vérifier » ; « diwall-essai2 » est « Non évalué » | ☐ | ☐ |
| Retirer « diwall-essai1 » seulement, analyser un PC sans autre point à vérifier | Le bilan dit « Rien d'inquiétant dans ce qui a été lu » et nomme « diwall-essai2 » | ☐ | ☐ |
| Extension classée logiciel malveillant ou espion, comme plus haut | Le bilan la compte dans « à régler maintenant » et conseille de la retirer | ☐ | ☐ |

Retirer les services ensuite :

```powershell
sc.exe delete diwall-essai1
sc.exe delete diwall-essai2
```

## 8. Remettre le PC en état

- « Mes décisions » : aucune modification « Appliquée ».
- Chrome, Edge et Brave : plus de « Géré par votre organisation ».
- Supprimer l'exe et `%LOCALAPPDATA%\Diwall`.

## Résultats

| Date | Version | Windows (build) | Navigateurs | Essais en échec |
|---|---|---|---|---|
| | | | | |
