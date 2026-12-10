# Spec v1 — Outil de sécurité portable pour Windows

> **Nom de code :** Vigie (provisoire)
> **Statut :** brouillon v0.1 — 10/12/2026
> **Format :** exe unique, portable, sans installation (dans l'esprit d'AdwCleaner)

---

## 1. Contexte et objectif

### Problème
Les particuliers ne savent pas ce qui change sur leur PC entre deux moments. Or les menaces de 2026 sont précisément des **changements silencieux** :
- extensions de navigateur légitimes qui deviennent malveillantes après une mise à jour ou un rachat ;
- programmes ajoutés au démarrage par un installeur douteux ;
- outils d'accès à distance laissés par un faux support technique ;
- version de Windows qui sort du support sans que l'utilisateur le sache.

### Objectif produit
Un outil simple qui répond à une seule question : **« Qu'est-ce qui a changé sur mon PC, et est-ce que c'est normal ? »**

### Objectif business
Une **rétention forte** : l'utilisateur relance l'outil régulièrement parce que chaque scan peut lui apprendre quelque chose de nouveau.

---

## 2. Personas

| Persona | Description | Ce qu'il attend |
|---|---|---|
| **Particulier non technique** | Utilise Chrome/Edge, installe des extensions sans y penser | Un verdict clair, pas de jargon, savoir quoi faire |
| **Aidant / proche « qui s'y connaît »** | Dépanne la famille, les voisins | Un outil fiable à garder sur clé USB, un rapport lisible |
| **Technicien / TPE** | Prestataire informatique, gère quelques postes | Ligne de commande, rapport PDF, comparaison entre postes |

---

## 3. Proposition de valeur

1. **Premier scan** : un état des lieux en 30 secondes, avec 3 actions prioritaires au maximum.
2. **Scans suivants** : uniquement ce qui a changé depuis la dernière fois, avec un verdict pour chaque élément.
3. **Neutre** : aucun antivirus à vendre, pas d'upsell agressif, analyse 100 % locale.
4. **Européen** : conçu en conformité avec le RGPD, sans télémétrie par défaut.

---

## 4. Périmètre

### Dans la v1
- Inventaire et suivi des **extensions** (Chrome, Edge, Brave, Firefox ; tous les profils).
- Inventaire et suivi des **programmes au démarrage** et des **tâches planifiées**.
- Détection des **outils d'accès à distance**.
- **Version de Windows** : support en cours ou terminé, et date de fin.
- **Historique local** et écran « Ce qui a changé ».
- **Base de réputation** mise à jour en ligne, avec une copie embarquée pour fonctionner hors ligne.
- Actions guidées et réversibles.
- Rappel mensuel **optionnel**.

### Hors v1 (plus tard)
- Logiciels obsolètes ou vulnérables (v1.1).
- Mode technicien payant : ligne de commande, PDF, multi-postes (v1.2).
- Réglages IA/Recall et confidentialité Windows (v1.3, faible priorité).

### Hors périmètre (jamais)
- Nettoyage de fichiers, « boost » de performances, nettoyage du registre.
- Protection en temps réel ou service résident.
- Antivirus.

---

## 5. Principes de conception

1. **Rien ne s'installe, rien ne tourne en permanence.**
2. **Un verdict par ligne** : `OK` · `À vérifier` · `À retirer`.
3. **Chaque action est réversible** : sauvegarde avant modification, bouton « Annuler ».
4. **On n'affiche jamais un problème sans dire quoi faire.**
5. **Pas de score sur 100** : on affiche des changements et des actions.
6. **Pas d'élévation administrateur par défaut** ; on la demande seulement pour une action qui en a besoin, en expliquant pourquoi.

---

## 6. Parcours utilisateur

### 6.1 Premier lancement
1. Écran d'accueil : une phrase de promesse et le bouton **Analyser**.
2. Consentement : rappel opt-in (désactivé par défaut) et statistiques anonymes (désactivées par défaut).
3. Scan (barre de progression par module).
4. Résultat : **3 actions prioritaires au maximum**, puis l'inventaire détaillé, replié par défaut.
5. L'état est enregistré comme **référence**.

### 6.2 Lancements suivants
1. Scan automatique au lancement, ou sur un clic, au choix.
2. Écran **« Depuis votre dernière analyse (il y a N jours)… »** :
   - nouveaux éléments ;
   - éléments modifiés (version, permissions) ;
   - éléments signalés depuis par la base de réputation ;
   - éléments disparus (pour information).
3. S'il n'y a aucun changement : un message positif explicite (« Rien de nouveau, tout est comme la dernière fois »).

### 6.3 Action sur un élément
1. Clic sur l'élément : détail (ce que c'est, pourquoi c'est signalé, la source).
2. Bouton d'action : retirer, désactiver ou « je reconnais cet élément » (marqué comme approuvé).
3. Confirmation, puis exécution avec sauvegarde.
4. Lien « Annuler » disponible dans l'historique.

---

## 7. Exigences fonctionnelles

### 7.1 Module Extensions

| ID | Exigence |
|---|---|
| EXT-01 | Détecter les navigateurs installés : Chrome, Edge, Brave, Firefox (Opera et Vivaldi en option). |
| EXT-02 | Énumérer **tous les profils** de chaque navigateur. |
| EXT-03 | Pour chaque extension : ID, nom, version, permissions, hôtes autorisés, état activé ou non, source (store, mode développeur, imposée par une stratégie). |
| EXT-04 | Lire les fichiers de l'extension sur disque (`manifest.json`) pour extraire les permissions réelles. |
| EXT-05 | Croiser chaque ID avec la base de réputation (`malveillante`, `risquée`, `inconnue`, `connue saine`). |
| EXT-06 | Signaler les extensions installées hors store ou imposées par une stratégie non attendue. |
| EXT-07 | Détecter l'**augmentation de permissions** entre deux scans. |
| EXT-08 | Action « retirer » : ouvrir la page des extensions du navigateur concerné avec des instructions pas à pas (v1). |
| EXT-09 | Action avancée « bloquer » via la stratégie de liste de blocage du navigateur (admin requis ; avertir que le navigateur affichera « géré par votre organisation »). |

**Notes techniques (à valider) :**
- Chromium : `%LOCALAPPDATA%\<Éditeur>\<Navigateur>\User Data\<Profil>\Extensions\<id>\<version>\manifest.json` ; état activé/désactivé dans les fichiers `Preferences` / `Secure Preferences` du profil.
- Firefox : `%APPDATA%\Mozilla\Firefox\Profiles\<profil>\extensions.json`.
- Ne jamais modifier directement les fichiers de préférences (corruption ou réinitialisation par le navigateur).

### 7.2 Module Démarrage et tâches planifiées

| ID | Exigence |
|---|---|
| DEM-01 | Énumérer les entrées `Run` / `RunOnce` (HKCU, HKLM, chemins 32 et 64 bits) et les dossiers Démarrage. |
| DEM-02 | Énumérer les tâches planifiées non Microsoft. |
| DEM-03 | Pour chaque entrée : chemin, éditeur, signature numérique valide ou non, date d'apparition. |
| DEM-04 | Signaler : exécutable non signé dans un dossier utilisateur, chemin dans `%TEMP%`, scripts lancés par PowerShell ou `wscript`, nom qui imite un composant Windows. |
| DEM-05 | Action « désactiver » avec export préalable de l'entrée, réversible. |

### 7.3 Module Accès à distance

| ID | Exigence |
|---|---|
| RAT-01 | Détecter les outils d'accès à distance connus (programmes installés, services, exécutables portables présents dans les dossiers utilisateur). |
| RAT-02 | Indiquer s'ils sont lancés au démarrage ou installés comme service. |
| RAT-03 | Ne **jamais** les retirer automatiquement : proposer « je l'utilise » ou « je ne le reconnais pas ». |
| RAT-04 | Si l'outil n'est pas reconnu : guide « vous avez peut-être été victime d'une arnaque au faux support », avec un lien vers Cybermalveillance.gouv.fr. |

### 7.4 Module Version de Windows

| ID | Exigence |
|---|---|
| WIN-01 | Détecter l'édition, la version (`DisplayVersion`) et le build. |
| WIN-02 | Afficher la date de fin de support d'après une table embarquée et mise à jour avec la base de réputation. |
| WIN-03 | Alerter à J-90, J-30, puis à l'échéance. |
| WIN-04 | Windows 10 : afficher l'état d'inscription à l'ESU si on peut le détecter de façon fiable (**à vérifier**), sinon un guide pour le vérifier soi-même. |

### 7.5 Historique et « Ce qui a changé »

| ID | Exigence |
|---|---|
| HIS-01 | Enregistrer chaque scan dans un fichier local (`%LOCALAPPDATA%\Vigie\`), **indépendant de l'emplacement de l'exe**, pour que l'historique survive aux nouvelles versions. |
| HIS-02 | Calculer les écarts : ajouts, suppressions, modifications (version, permissions, chemin, signature). |
| HIS-03 | Garder les 24 derniers scans au minimum. |
| HIS-04 | Permettre de marquer un élément comme approuvé : il ne réapparaît plus, sauf s'il change. |
| HIS-05 | Bouton « Tout effacer » (historique et préférences). |

### 7.6 Base de réputation

| ID | Exigence |
|---|---|
| REP-01 | Fichier de données signé (signature vérifiée avant usage), téléchargé depuis un CDN. |
| REP-02 | Copie embarquée dans l'exe pour le fonctionnement hors ligne. |
| REP-03 | Contenu : extensions signalées (ID, versions concernées, source, date), noms et empreintes d'outils d'accès à distance, table des cycles de vie Windows. |
| REP-04 | Chaque signalement cite sa source (rapport public, analyse interne). |
| REP-05 | Rythme de mise à jour cible : hebdomadaire, plus des mises à jour d'urgence. |
| REP-06 | Le téléchargement de la base n'envoie **aucune** donnée sur le PC (simple requête GET). |

### 7.7 Rappels

| ID | Exigence |
|---|---|
| RAP-01 | Option (désactivée par défaut) : créer une tâche planifiée mensuelle qui affiche une notification « Il est temps de vérifier votre PC ». |
| RAP-02 | La notification ouvre l'exe s'il est toujours au même emplacement, sinon une page web de téléchargement. |
| RAP-03 | Désactivation en un clic, et suppression de la tâche si l'utilisateur efface l'historique. |

---

## 8. Confidentialité et RGPD

- **Analyse 100 % locale.** Aucune donnée sur le PC n'est envoyée.
- **Statistiques anonymes en opt-in uniquement**, limitées à : identifiant aléatoire, version de l'outil, nombre de scans, jours depuis le dernier scan, nombre d'éléments par verdict. Aucune liste d'extensions ni aucun chemin.
- Politique de confidentialité courte, en français, accessible depuis l'outil.
- Identifiant aléatoire régénéré si l'utilisateur efface l'historique.

---

## 9. Exigences non fonctionnelles

| Domaine | Exigence |
|---|---|
| Taille | Exe < 15 Mo (cible) |
| Durée de scan | < 30 s sur un PC courant |
| OS | Windows 10 22H2 et Windows 11 ; x64 en v1, ARM64 en v1.1 |
| Droits | Fonctionne sans droits administrateur ; élévation seulement sur action |
| Signature | Exe signé (certificat de signature de code) pour limiter les alertes SmartScreen et les faux positifs antivirus |
| Langues | Français en v1, anglais en v1.1 |
| Accessibilité | Navigation clavier, contrastes suffisants, textes simples |
| Robustesse | Un module en erreur ne bloque pas les autres ; message clair |

### Choix technique (ADR à rédiger)
Options pour un exe léger et autonome : **.NET avec NativeAOT**, **Rust** ou **C++**. Critères : taille, temps de démarrage, facilité d'accès au registre et au planificateur de tâches, et vitesse de développement.

---

## 10. Indicateurs

| Indicateur | Cible v1 | Mesure |
|---|---|---|
| Rétention à 30 jours (2ᵉ scan dans les 30 jours) | ≥ 25 % | Statistiques opt-in |
| Rétention à 90 jours | ≥ 15 % | Statistiques opt-in |
| Taux d'activation du rappel mensuel | ≥ 20 % | Statistiques opt-in |
| Part des scans avec au moins un changement | Suivi (pas de cible) | Statistiques opt-in |
| Faux positifs signalés | < 1 % des signalements | Formulaire « signaler une erreur » |

> Les cibles sont des hypothèses de départ, à recaler après la bêta. Les statistiques étant optionnelles, les chiffres seront biaisés vers les utilisateurs les plus engagés.

---

## 11. Risques

| Risque | Impact | Mitigation |
|---|---|---|
| Faux positifs sur des extensions légitimes | Litiges, perte de confiance | Toujours citer la source, procédure de contestation, vocabulaire prudent (« signalée par… ») |
| Base de réputation chronophage à maintenir | Rétention qui s'effondre | Automatiser la veille (rapports publics), commencer petit et sourcé |
| Faux positifs antivirus / SmartScreen sur l'exe | Abandon au téléchargement | Signature de code, soumission préventive aux éditeurs antivirus |
| Microsoft ou Google intègrent la fonction | Perte de différenciation | Rester multi-navigateurs et centré sur « ce qui a changé » |
| Retrait d'un outil d'accès à distance légitime | Utilisateur bloqué | Jamais d'action automatique (RAT-03) |
| Historique perdu (nettoyeur, réinstallation) | Plus de comparaison possible | Message clair, nouvelle référence, export/import de l'historique |

---

## 12. Questions ouvertes

1. Peut-on détecter de façon fiable l'inscription à l'ESU de Windows 10 ?
2. Quelles sources alimentent la base de réputation dès la v1 (rapports publics, flux, analyse maison) ?
3. Comment est géré le cas d'un navigateur ouvert pendant une action ?
4. Nom définitif et vérification de la disponibilité de la marque et du domaine.
5. Modèle payant du mode technicien : licence annuelle par technicien ou par poste ?
6. Faut-il une page web publique « extensions signalées », utile aussi pour le référencement ?

---

## 13. Jalons

| Jalon | Contenu | Sortie |
|---|---|---|
| **M0 — Socle** | ADR technique, squelette de l'exe, format de l'historique, signature de la base | Démo interne |
| **M1 — Alpha** | Extensions, démarrage, version de Windows, écran de résultat | Tests sur 10 PC de l'entourage |
| **M2 — Bêta privée** | Historique et « ce qui a changé », accès à distance, base en ligne, rappels | 100 à 300 testeurs |
| **M3 — v1.0 publique** | Signature de code, politique de confidentialité, site, statistiques opt-in | Lancement |

---

## 14. Backlog JIRA

> Clés fictives (`VIG-…`). Estimations en points, à recaler en équipe.

### Epic VIG-E1 — Socle de l'application

**VIG-1 — Choisir la stack (ADR)** · 3 pts
*En tant que développeuse, je veux comparer .NET NativeAOT, Rust et C++ afin de choisir une stack qui produit un exe léger et autonome.*
- [ ] Prototype « hello registre + tâches planifiées » dans au moins 2 stacks
- [ ] Taille de l'exe et temps de démarrage mesurés
- [ ] ADR rédigé et validé

**VIG-2 — Squelette de l'exe portable** · 5 pts
*En tant qu'utilisateur, je veux lancer un seul fichier sans installation afin d'analyser mon PC immédiatement.*
- [ ] Un seul exe, aucun fichier à côté
- [ ] Démarre sans droits administrateur
- [ ] Interface en français

**VIG-3 — Architecture modulaire des analyses** · 5 pts
*En tant que développeuse, je veux une interface commune aux modules afin d'en ajouter sans toucher au cœur.*
- [ ] Chaque module renvoie une liste d'éléments normalisée (id, type, attributs, verdict)
- [ ] Un module en erreur n'interrompt pas les autres
- [ ] Journal technique local pour le support

**VIG-4 — Élévation à la demande** · 3 pts
*En tant qu'utilisateur, je veux qu'on me demande les droits administrateur seulement quand c'est nécessaire, afin de garder confiance.*
- [ ] Demande d'élévation uniquement sur les actions qui l'exigent
- [ ] Texte expliquant pourquoi avant l'invite Windows

### Epic VIG-E2 — Module Extensions

**VIG-10 — Détecter navigateurs et profils** · 5 pts
*En tant qu'utilisateur, je veux que tous mes navigateurs et profils soient analysés afin de ne rien oublier.*
- [ ] Chrome, Edge, Brave, Firefox détectés
- [ ] Tous les profils listés, avec leur nom d'affichage
- [ ] Navigateur non installé : ignoré sans erreur

**VIG-11 — Inventorier les extensions Chromium** · 8 pts
- [ ] ID, nom, version, permissions et hôtes lus depuis `manifest.json`
- [ ] État activé ou désactivé
- [ ] Source : store, mode développeur ou stratégie
- [ ] Noms localisés (`__MSG_…__`) résolus

**VIG-12 — Inventorier les extensions Firefox** · 5 pts
- [ ] Lecture de `extensions.json` pour chaque profil
- [ ] Mêmes attributs que pour Chromium

**VIG-13 — Verdict à partir de la réputation et des permissions** · 5 pts
*En tant qu'utilisateur, je veux un verdict simple par extension afin de savoir quoi faire.*
- [ ] Extension signalée : `À retirer`, avec la source
- [ ] Permissions larges + hors store : `À vérifier`
- [ ] Autres cas : `OK`
- [ ] Explication en une phrase non technique

**VIG-14 — Action « retirer » guidée** · 3 pts
- [ ] Ouvre la page des extensions du bon navigateur et du bon profil
- [ ] Instructions pas à pas affichées à côté
- [ ] Vérification au scan suivant

**VIG-15 — Action « bloquer » par stratégie (avancée)** · 5 pts
- [ ] Écrit la stratégie de liste de blocage pour l'ID concerné (admin)
- [ ] Avertit de l'affichage « géré par votre organisation »
- [ ] Réversible depuis l'historique

### Epic VIG-E3 — Démarrage et tâches planifiées

**VIG-20 — Inventorier les entrées de démarrage** · 5 pts
- [ ] Clés `Run` / `RunOnce` HKCU et HKLM (32 et 64 bits), dossiers Démarrage
- [ ] Chemin, éditeur, signature numérique

**VIG-21 — Inventorier les tâches planifiées non Microsoft** · 5 pts
- [ ] Tâches listées avec leur déclencheur et leur action
- [ ] Tâches Microsoft signées exclues

**VIG-22 — Règles de suspicion** · 5 pts
- [ ] Non signé dans un dossier utilisateur ou `%TEMP%`
- [ ] Script lancé par PowerShell ou `wscript`
- [ ] Nom imitant un composant Windows
- [ ] Chaque règle a un message explicatif

**VIG-23 — Désactiver de façon réversible** · 5 pts
- [ ] Export de l'entrée avant modification
- [ ] Restauration depuis l'historique

### Epic VIG-E4 — Accès à distance

**VIG-30 — Détecter les outils d'accès à distance** · 5 pts
- [ ] Liste issue de la base de réputation
- [ ] Recherche dans les programmes installés, les services et les dossiers utilisateur
- [ ] Indique s'ils démarrent automatiquement

**VIG-31 — Parcours « je ne le reconnais pas »** · 3 pts
*En tant que victime possible d'une arnaque, je veux savoir quoi faire afin de reprendre le contrôle.*
- [ ] Aucune suppression automatique
- [ ] Guide en étapes, avec lien vers Cybermalveillance.gouv.fr
- [ ] Option « je l'utilise » qui approuve l'élément

### Epic VIG-E5 — Version de Windows

**VIG-40 — Détecter version et support** · 3 pts
- [ ] Édition, `DisplayVersion`, build
- [ ] Date de fin de support d'après la table de cycle de vie
- [ ] Alertes à J-90, J-30 et à l'échéance

**VIG-41 — Étude : état ESU de Windows 10** · 3 pts (spike)
- [ ] Méthode fiable identifiée, ou conclusion « non détectable »
- [ ] Repli : guide pour vérifier soi-même

### Epic VIG-E6 — Historique et « Ce qui a changé »

**VIG-50 — Stocker l'historique des scans** · 5 pts
- [ ] Fichier dans `%LOCALAPPDATA%\Vigie\`, versionné
- [ ] 24 scans conservés au minimum
- [ ] Historique conservé quand une nouvelle version de l'exe est lancée

**VIG-51 — Calculer les écarts** · 8 pts
- [ ] Ajouts, suppressions, modifications (version, permissions, chemin, signature)
- [ ] Éléments nouvellement signalés par la base, même s'ils n'ont pas changé

**VIG-52 — Écran « Depuis votre dernière analyse »** · 5 pts
*En tant qu'utilisateur qui revient, je veux voir uniquement les nouveautés afin de comprendre en quelques secondes.*
- [ ] Nouveautés en tête, triées par gravité
- [ ] Message explicite s'il n'y a aucun changement
- [ ] Inventaire complet accessible mais replié

**VIG-53 — Approuver un élément** · 3 pts
- [ ] « Je reconnais cet élément » : ne réapparaît plus
- [ ] Réapparaît s'il change (version, permissions)

**VIG-54 — Effacer l'historique** · 2 pts
- [ ] Supprime l'historique, les préférences et la tâche de rappel
- [ ] Confirmation avant suppression

### Epic VIG-E7 — Base de réputation

**VIG-60 — Format et signature de la base** · 5 pts
- [ ] Format documenté et versionné
- [ ] Signature vérifiée avant usage ; base invalide rejetée

**VIG-61 — Mise à jour en ligne et copie embarquée** · 3 pts
- [ ] Téléchargement simple, sans données envoyées
- [ ] Repli sur la copie embarquée hors ligne
- [ ] Date de la base affichée

**VIG-62 — Outil interne de publication** · 8 pts
- [ ] Ajout d'un signalement avec sa source
- [ ] Génération et signature du fichier
- [ ] Publication sur le CDN

**VIG-63 — Contestation d'un signalement** · 3 pts
- [ ] Formulaire public pour les éditeurs d'extensions
- [ ] Procédure de traitement documentée

### Epic VIG-E8 — Rappels et statistiques

**VIG-70 — Rappel mensuel optionnel** · 5 pts
- [ ] Désactivé par défaut
- [ ] Tâche planifiée et notification Windows
- [ ] Lien de repli si l'exe a été déplacé

**VIG-71 — Statistiques anonymes opt-in** · 5 pts
- [ ] Désactivées par défaut, consentement explicite
- [ ] Contenu limité à la liste de la section 8
- [ ] Désactivation en un clic

**VIG-72 — Tableau de bord de rétention** · 3 pts
- [ ] Rétention à 30 et 90 jours, taux d'activation du rappel

### Epic VIG-E9 — Distribution et confiance

**VIG-80 — Signature de code** · 3 pts
- [ ] Certificat obtenu, exe signé dans la chaîne de build

**VIG-81 — Prévention des faux positifs antivirus** · 3 pts
- [ ] Soumission de chaque version aux principaux éditeurs antivirus

**VIG-82 — Politique de confidentialité** · 2 pts
- [ ] Texte court en français, accessible depuis l'outil et le site

**VIG-83 — Site de téléchargement** · 5 pts
- [ ] Page de téléchargement avec empreinte SHA-256
- [ ] Notes de version
- [ ] (Option) page publique des extensions signalées
