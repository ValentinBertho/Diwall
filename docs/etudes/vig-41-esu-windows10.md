# VIG-41 — Étude : état d'inscription ESU de Windows 10

Statut : **conclu, détection non retenue pour la v1**, repli « guide » livré.
Date : 10/12/2026. Rien n'a pu être essayé sur un vrai poste Windows 10 : tout
ce qui suit est à confirmer sur une machine réelle avant d'aller plus loin.

## Question

Spec, WIN-04 : « Windows 10 : afficher l'état d'inscription à l'ESU si on peut
le détecter de façon fiable (**à vérifier**), sinon un guide pour le vérifier
soi-même. »

## Rappel du contexte (faits établis)

- Le support de Windows 10 22H2 (toutes éditions hors LTSC) s'est terminé le
  **14/10/2025**.
- Microsoft propose des mises à jour de sécurité étendues (ESU) :
  - **grand public** : une année, jusqu'au **13/10/2026**, avec une
    inscription depuis Windows Update (Paramètres) ;
  - **organisations** : jusqu'à trois années, achetées par licence en volume
    ou par abonnement. La fin de la troisième année figure dans la table au
    **10/10/2028**, une date à vérifier.
- L'ESU ne concerne que Windows 10 **22H2**. Il faut aussi des mises à jour
  préalables récentes.

À la date de cette étude, l'ESU grand public est déjà terminé. La question ne
se pose donc plus que pour les postes d'organisations. Diwall vise surtout les
particuliers, ce qui réduit fortement l'intérêt d'une détection.

## Méthodes envisageables

| # | Méthode | Droits | Fiabilité attendue | Coût pour Diwall |
|---|---|---|---|---|
| 1 | Licences ESU dans WMI `SoftwareLicensingProduct` (`Name`/`Description` contenant « ESU », `LicenseStatus = 1`, `PartialProductKey` non nul) : c'est ce qu'affiche `slmgr /dlv` | utilisateur standard *à vérifier* | **bonne pour les ESU organisations** activés par clé MAK (méthode documentée pour vérifier l'activation) ; **inconnue pour l'ESU grand public** (licence liée au compte, pas nécessairement visible là) | requête WMI : COM depuis Rust (crate `wmi` ou appels `windows` directs), soit plusieurs centaines de Ko et du code `unsafe` ; ou lancer `cscript slmgr.vbs`, à éviter (processus externe, sortie localisée) |
| 2 | Clés de registre de l'assistant d'inscription grand public (état stocké par Windows Update / l'expérience « Enroll now ») | utilisateur | **inconnue** : emplacement et format non documentés, susceptibles de changer d'une mise à jour à l'autre | lecture registre, déjà disponible |
| 3 | Présence de mises à jour de sécurité **postérieures au 14/10/2025** (UBR de 19045 supérieur à celui du dernier correctif hors ESU) | utilisateur | **indirecte mais robuste** : si le poste a reçu un correctif cumulatif publié après la fin du support, il est couvert par l'ESU (ou l'était) | lecture de `UBR`, déjà faite par VIG-40 ; il faut tenir dans la table l'UBR du dernier correctif publié avant la fin de support. Ce numéro est **à vérifier** et n'est pas encore dans la table |
| 4 | Journal des mises à jour (`Get-HotFix`, base Windows Update) | utilisateur | bonne en principe, mais lourde (COM Windows Update Agent) | trop coûteux pour le gain |

## Conclusion

- **Aucune méthode n'est à la fois documentée, fiable pour le grand public et
  légère.** On ne peut pas affirmer « votre PC est inscrit à l'ESU » sans
  risque de se tromper. Selon la spec, il faut donc afficher un **guide**.
- Repli livré (VIG-40/41) : sur Windows 10 22H2 hors support, tant que la date
  de fin d'ESU applicable n'est pas passée (grand public : 13/10/2026 ;
  Entreprise/Éducation : 10/10/2028), l'élément porte le motif `esuAVerifier`.
  Le guide affiché, traduit en fr et en en, explique comment vérifier dans
  Paramètres > Windows Update. Aucun lien n'est ouvert automatiquement et
  aucun appel réseau n'est fait.
- Piste recommandée si l'on veut aller plus loin : **méthode 3**. Elle ne
  coûte presque rien puisque `UBR` est déjà lu. Il faudrait ajouter à la table
  de cycle de vie (format 2) l'UBR du dernier correctif de Windows 10 22H2
  publié avant la fin du support, puis la valider sur deux postes réels, l'un
  inscrit à l'ESU et l'autre non.
- La méthode 1 est à réserver au cas où un public « petites entreprises »
  deviendrait prioritaire. Elle doit d'abord passer par une mesure de la taille
  ajoutée à l'exe.

## Limites du repli actuel

- Une édition Professionnel inscrite à l'ESU **organisations** est traitée
  comme grand public (fin 13/10/2026). Après cette date, le guide ESU n'est
  plus proposé, alors que le poste peut encore être couvert. Le verdict reste
  « À vérifier », ce qui est prudent. La question est notée dans
  `docs/questions-ouvertes.md`.
- Le texte du guide décrit l'interface de Windows Update de mémoire (mention
  de l'inscription aux mises à jour de sécurité étendues). Il est **à vérifier
  sur un vrai poste** et à ajuster au mot près.
