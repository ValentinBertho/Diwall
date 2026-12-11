# Faux positifs antivirus : liste de contrôle (VIG-81)

Un exe portable, non signé, récent et qui lit le registre, les tâches
planifiées et les profils de navigateur ressemble, pour une heuristique
antivirus, à un logiciel espion. Cette liste réduit le risque d'être signalé
et dit quoi faire quand ça arrive.

## À chaque version (avant publication)

- [ ] **Métadonnées de l'exe (VERSIONINFO)** renseignées : `ProductName`,
  `FileDescription`, `CompanyName`, `LegalCopyright`, `FileVersion`,
  `ProductVersion`. Source : `src-tauri/tauri.conf.json` (`productName`,
  `version` → `package.json`, `bundle.publisher`, `bundle.copyright`), écrites
  par `tauri-build`. Vérifier dans l'exe produit : clic droit → Propriétés →
  Détails, ou `(Get-Item diwall.exe).VersionInfo | Format-List`.
- [ ] **Manifeste** `asInvoker` embarqué (pas d'invite UAC au lancement,
  `src-tauri/diwall.exe.manifest`).
- [ ] **Aucun packer** ni compresseur d'exe (UPX & co. sont fortement
  pénalisés) ; pas d'obfuscation.
- [ ] **Aucun accès réseau** dans le binaire (vérifié par `cargo deny` : aucun
  client HTTP dans l'arbre de dépendances).
- [ ] **Compilation reproductible en CI** (`.github/workflows/release.yml`),
  sans cache, à partir d'un tag ; `SHA256SUMS` publié avec l'exe.
- [ ] **Signature de code Authenticode** (certificat OV ou EV) : prévue dans
  `release.yml`, commentée tant qu'aucun certificat n'est disponible. Une
  signature EV donne une réputation SmartScreen immédiate ; OV la construit
  avec le nombre de téléchargements.
- [ ] **Analyse VirusTotal** de l'exe publié (à la main, par un humain : la
  CI n'envoie rien à un service tiers). Noter le résultat dans les notes de
  version.

## Quand un antivirus signale l'exe

1. Vérifier l'empreinte : `Get-FileHash diwall.exe -Algorithm SHA256` doit
   correspondre à `SHA256SUMS` de la release. Sinon, l'exe n'est pas le nôtre.
2. Soumettre l'exe comme faux positif à l'éditeur concerné :
   - Microsoft Defender : portail « Submit a file » de Microsoft Security
     Intelligence (catégorie « Software developer », « Incorrectly detected
     as malware ») ;
   - autres éditeurs : leurs formulaires de faux positifs (Avast/AVG,
     Bitdefender, ESET, Kaspersky, Norton…), listés par VirusTotal.
3. Joindre une description courte : outil portable, lecture seule, sans
   réseau, lien vers le dépôt et vers la release.
4. Noter le signalement et sa résolution dans les notes de version.

## Ce qu'il ne faut pas faire

- Demander aux utilisateurs de désactiver leur antivirus.
- Changer le comportement de l'exe pour « passer » une heuristique
  (obfuscation, chargement dynamique) : c'est précisément ce qui le rend
  suspect.

## Questions ouvertes

Voir `docs/questions-ouvertes.md` (« Distribution ») : éditeur affiché dans
`CompanyName`, budget de certificat de signature.
