// Faux pont Tauri pour la maquette : remplace `window.__TAURI_INTERNALS__`
// avant le chargement du front, renvoie un rapport réaliste selon
// `window.__SCENARIO__` (accueil, analyse, resultat, rien, premiere).
// Outil de développement : jamais dans le bundle. Données entièrement
// fictives (aucun vrai profil, registre ou disque lu).
(() => {
  const scenario = window.__SCENARIO__ || "resultat";
  // Analyse « il y a 2 min » pour la barre d'outils.
  const maintenant = Date.now() - 2 * 60_000;

  const ens = (...v) => ({ type: "ensemble", valeur: v.sort() });
  const txt = (v) => ({ type: "texte", valeur: v });
  const bool = (v) => ({ type: "booleen", valeur: v });
  const ent = (v) => ({ type: "entier", valeur: v });
  const inconnu = { type: "inconnu" };
  const SUIVIS_EXT = ["etat", "hotesAccordes", "hotesDeclares", "permissions", "source", "version"];
  /** Date AAAA-MM-JJ, `n` jours avant l'analyse. */
  const ilYa = (n) => new Date(maintenant - n * 86_400_000).toISOString().slice(0, 10);
  const rien = scenario === "rien";
  /** Extension classée espion par la liste, programme remplacé (IFEO). */
  const signalee = scenario === "signalee";

  const elements = [];
  const ajouter = (e) => elements.push({ attributsSuivis: [], verdict: "nonEvalue", motifs: [], parent: null, ...e });
  const motifs = (...codes) => codes.map((c) => (typeof c === "string" ? { code: c, source: null } : c));

  // --- Système ---------------------------------------------------------
  ajouter({
    cle: "windows:systeme", genre: "versionWindows",
    libelle: rien ? "Windows 11 Professionnel 24H2" : "Windows 10 Famille 22H2",
    attributs: rien
      ? { produit: txt("windows11"), edition: txt("Professional"), build: txt("26100.7462"), etatSupport: txt("supporte"), familleEditions: txt("grandPublic"), finSupport: txt("2026-10-13"), typeInstallation: txt("Client"), revisionTable: txt("2026-12-22") }
      : { produit: txt("windows10"), edition: txt("Core"), build: txt("19045.6456"), etatSupport: txt("expire"), familleEditions: txt("grandPublic"), finSupport: txt("2025-10-14"), finEsu: txt("2027-10-12"), typeInstallation: txt("Client"), revisionTable: txt("2026-12-22") },
    attributsSuivis: ["build", "etatSupport", "edition"],
    verdict: rien ? "ok" : "aVerifier",
    motifs: rien ? [] : motifs("esuAVerifier"),
  });

  // --- Extensions --------------------------------------------------------
  const nav = (cle, libelle, famille, dossier, n) =>
    ajouter({ cle, genre: "navigateur", libelle, attributs: { famille: txt(famille), installe: bool(true), dossier: txt(dossier), nombreProfils: ent(n) } });
  const profil = (cle, parent, libelle, dossier) =>
    ajouter({ cle, genre: "profilNavigateur", parent, libelle, attributs: { dossierProfil: txt(dossier), extensionsAnalysees: bool(true) } });
  const ext = (parent, genre, id, libelle, version, opts = {}) =>
    ajouter({
      cle: `${genre === "extensionFirefox" ? "ext.firefox" : "ext.chromium"}:${parent}/${id}`,
      genre, parent, libelle,
      attributs: {
        id: txt(id),
        version: txt(version),
        permissions: ens(...(opts.permissions || ["storage"])),
        hotesDeclares: ens(...(opts.hotes || [])),
        hotesAccordes: ens(...(opts.hotes || [])),
        etat: txt(opts.etat || "activee"),
        source: txt(opts.source || "store"),
        versionManifest: ent(opts.mv || 3),
        ...(opts.date ? { dateInstallation: txt(opts.date) } : {}),
        ...(opts.raison ? { raisonSignalement: txt(opts.raison) } : {}),
        chemin: txt(opts.chemin || `%LOCALAPPDATA%\\Google\\Chrome\\User Data\\Default\\Extensions\\${id}\\${version}_0`),
      },
      attributsSuivis: SUIVIS_EXT,
      verdict: opts.verdict || "ok",
      motifs: motifs(...(opts.motifs || [])),
    });

  nav("navigateur:chrome", "Google Chrome", "chromium", "%LOCALAPPDATA%\\Google\\Chrome\\User Data", 2);
  profil("profil:chrome/Default", "navigateur:chrome", "Maison", "Default");
  profil("profil:chrome/Profile 1", "navigateur:chrome", "Travail", "Profile 1");
  ext("profil:chrome/Default", "extensionChromium", "cjpalhdlnbpafiamejdnhcphjbkeiagm", "uBlock Origin Lite", "2025.1203.1", { permissions: ["declarativeNetRequest", "scripting", "storage"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Default", "extensionChromium", "nngceckbapebfimnlniiiahkandclblb", "Bitwarden Password Manager", "2025.11.1", { permissions: ["storage", "tabs", "contextMenus", "clipboardRead"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Default", "extensionChromium", "eimadpbcbfnmbkopoojfekhnkhdbieeh", "Dark Reader", "4.9.92", { date: ilYa(3), permissions: ["storage", "cookies"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Default", "extensionChromium", "ghbmnnjooekpmoecnnnilnnbdlolhkhi", "Google Docs hors connexion", "1.94.1", { hotes: ["https://docs.google.com/*", "https://drive.google.com/*"] });
  if (!rien) {
    ext("profil:chrome/Default", "extensionChromium", "kpbdnelgamhfojnkcemjgcjpmpbbkkld", "PDF Converter Express", "0.9.4", {
      source: "modeDeveloppeur", permissions: ["tabs", "downloads", "scripting"], hotes: ["<all_urls>"],
      chemin: "%USERPROFILE%\\Downloads\\pdf-converter-express", verdict: "aVerifier", motifs: ["extHorsStoreTousSites"],
    });
    ext("profil:chrome/Default", "extensionChromium", "obmcjlpgdkkmjfgjmdbmhfmlnalnffhe", "Coupons Malins", "3.1.0", {
      date: ilYa(8), source: "externe", permissions: ["nativeMessaging", "proxy", "storage"], hotes: ["*://*.amazon.fr/*", "*://*.cdiscount.com/*", "*://*.fnac.com/*"],
      verdict: "aVerifier", motifs: signalee ? [{ code: "extRisquee", source: "Malicious Extension Sentry" }] : ["extHorsStorePermissionSensible"],
      ...(signalee ? { source: "store", raison: "espion" } : {}),
    });
  }
  ext("profil:chrome/Profile 1", "extensionChromium", "aapbdbdomjkkjkaonfhkkikfgjllcleb", "Google Traduction", "2.0.16", { permissions: ["activeTab", "contextMenus", "storage"] });
  ext("profil:chrome/Profile 1", "extensionChromium", "kbfnbcaeplbcioakkpcpgfkobkghlhen", "Grammarly", "14.1219.0", { permissions: ["storage", "cookies", "tabs"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Profile 1", "extensionChromium", "ekhagklcjbdpajgpjgmbionohlpdbjgc", "Zotero Connector", "5.0.152", { date: ilYa(200), permissions: ["tabs", "webRequest", "cookies"], hotes: ["<all_urls>"], etat: "desactivee" });

  nav("navigateur:edge", "Microsoft Edge", "chromium", "%LOCALAPPDATA%\\Microsoft\\Edge\\User Data", 1);
  profil("profil:edge/Default", "navigateur:edge", "Profil 1", "Default");
  ext("profil:edge/Default", "extensionChromium", "jmjflgjpcpepeafmmgdpfkogkghcpiha", "Microsoft Editor", "1.4.21", { permissions: ["storage"], hotes: ["https://*.office.com/*"] });
  ext("profil:edge/Default", "extensionChromium", "odfafepnkmbhccpbejgmiehpchacaeak", "uBlock Origin", "1.62.0", { permissions: ["storage", "tabs", "webRequest"], hotes: ["<all_urls>"], mv: 2 });

  nav("navigateur:firefox", "Mozilla Firefox", "firefox", "%APPDATA%\\Mozilla\\Firefox", 1);
  profil("profil:firefox/default-release", "navigateur:firefox", "default-release", "Profiles\\x4k2m1.default-release");
  const ff = "%APPDATA%\\Mozilla\\Firefox\\Profiles\\x4k2m1.default-release\\extensions";
  ext("profil:firefox/default-release", "extensionFirefox", "uBlock0@raymondhill.net", "uBlock Origin", "1.62.0", { permissions: ["storage", "webRequest", "webRequestBlocking", "tabs"], hotes: ["<all_urls>"], mv: 2, chemin: `${ff}\\uBlock0@raymondhill.net.xpi` });
  ext("profil:firefox/default-release", "extensionFirefox", "{446900e4-71c2-419f-a6a7-df9c091e268b}", "Bitwarden Password Manager", "2025.11.1", { permissions: ["storage", "tabs", "clipboardRead"], hotes: ["<all_urls>"], chemin: `${ff}\\{446900e4-71c2-419f-a6a7-df9c091e268b}.xpi` });

  // --- Démarrage ---------------------------------------------------------
  const RUN = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
  const empl = (cle, libelle, nature, chemin) =>
    ajouter({ cle, genre: "emplacementDemarrage", libelle, attributs: { nature: txt(nature), ...(chemin ? { chemin: txt(chemin) } : {}) } });
  const entree = (parent, cle, libelle, commande, cible, signature, editeur, opts = {}) =>
    ajouter({
      cle, genre: "entreeDemarrage", parent, libelle,
      attributs: {
        commande: txt(commande), cible: cible ? txt(cible) : inconnu, signature: txt(signature),
        editeur: editeur ? txt(editeur) : inconnu, fichierPresent: bool(true), ...(opts.attributs || {}),
      },
      attributsSuivis: ["cible", "commande", "editeur", "signature"],
      verdict: opts.verdict || (signature === "valide" ? "ok" : "nonEvalue"),
      motifs: motifs(...(opts.motifs || [])),
    });
  empl("emplacement:hkcu-run", RUN, "registre");
  empl("emplacement:demarrage-utilisateur", "Dossier Démarrage (utilisateur)", "dossier", "%APPDATA%\\Microsoft\\Windows\\Start Menu\\Programs\\Startup");
  empl("emplacement:taches", "Tâches planifiées", "taches");
  entree("emplacement:hkcu-run", "demarrage:run/hkcu/onedrive", "OneDrive", "\"%LOCALAPPDATA%\\Microsoft\\OneDrive\\OneDrive.exe\" /background", "%LOCALAPPDATA%\\Microsoft\\OneDrive\\OneDrive.exe", "valide", "Microsoft Corporation");
  entree("emplacement:hkcu-run", "demarrage:run/hkcu/spotify", "Spotify", "\"%APPDATA%\\Spotify\\Spotify.exe\" --autostart --minimized", "%APPDATA%\\Spotify\\Spotify.exe", "valide", "Spotify AB");
  if (!rien) {
    entree("emplacement:hkcu-run", "demarrage:run/hkcu/syshelper", "SysHelper", "\"%APPDATA%\\SysHelper\\syshelper.exe\" -silent", "%APPDATA%\\SysHelper\\syshelper.exe", "nonSigne", null, {
      verdict: "aVerifier", motifs: ["nonSigneDossierUtilisateur"],
      attributs: { editeurDeclare: txt("SysHelper Software") },
    });
    entree("emplacement:hkcu-run", "demarrage:run/hkcu/suiviencre", "SuiviEncre", "\"%ProgramFiles%\\SuiviEncre\\encre.exe\"", "%ProgramFiles%\\SuiviEncre\\encre.exe", "nonSigne", null);
  }
  if (signalee) {
    empl("emplacement:ifeo/hklm", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options", "ifeo");
    entree("emplacement:ifeo/hklm", "demarrage:ifeo/hklm/taskmgr.exe", "tm.exe (taskmgr.exe)", "C:\\ProgramData\\Outils\\tm.exe", "%ProgramData%\\Outils\\tm.exe", "nonSigne", null, {
      verdict: "aVerifier", motifs: ["nonSigneHorsProgrammes"],
    });
    entree("emplacement:ifeo/hklm", "demarrage:ifeo/hklm/sethc.exe", "cmd.exe (sethc.exe)", "C:\\Windows\\System32\\cmd.exe", "%SystemRoot%\\System32\\cmd.exe", "valide", "Microsoft Windows", {
      verdict: "aVerifier", motifs: [{ code: "accessibiliteRemplacee", source: "sethc.exe" }],
    });
  }
  entree("emplacement:demarrage-utilisateur", "demarrage:dossier/utilisateur/notion.lnk", "Notion.lnk", "%LOCALAPPDATA%\\Programs\\Notion\\Notion.exe", "%LOCALAPPDATA%\\Programs\\Notion\\Notion.exe", "valide", "Notion Labs, Inc.");
  const tache = (cle, libelle, programme, editeur, declencheurs, auteur) =>
    ajouter({
      cle, genre: "tachePlanifiee", parent: "emplacement:taches", libelle,
      attributs: {
        commande: txt(`"${programme}"`), cible: txt(programme), signature: txt("valide"), editeur: txt(editeur),
        declencheurs: ens(...declencheurs), auteur: txt(auteur), cheminTache: txt(`\\${libelle}`),
        masquee: bool(false), privilegesEleves: bool(false), fichierPresent: bool(true),
      },
      attributsSuivis: ["cible", "commande", "declencheurs", "editeur", "signature"],
      verdict: "ok",
    });
  tache("tache:GoogleUpdaterTaskUser", "GoogleUpdaterTaskUser", "%LOCALAPPDATA%\\Google\\GoogleUpdater\\updater.exe", "Google LLC", ["ouvertureSession", "horaire"], "Google LLC");
  tache("tache:AdobeGCInvoker", "Adobe GC Invoker Utility", "%ProgramFiles(x86)%\\Common Files\\Adobe\\AdobeGCClient\\AGCInvokerUtility.exe", "Adobe Inc.", ["ouvertureSession"], "Adobe Systems Incorporated");

  // --- Accès à distance (VIG-30) ----------------------------------------
  const outil = (id, libelle, attributs, verdict, codes) =>
    ajouter({
      cle: `acces:${id}`, genre: "outilAccesDistance", libelle,
      attributs: { id: txt(id), ...attributs },
      attributsSuivis: ["demarrageAuto", "editeur", "emplacements", "signature", "sources", "version"],
      verdict,
      motifs: codes.map((c) => ({ code: c, source: libelle })),
    });
  if (!rien) {
    outil("anydesk", "AnyDesk", {
      sources: ens("programmeInstalle", "service"), version: txt("ad 9.0.5"), editeur: txt("AnyDesk Software GmbH"),
      signature: txt("valide"), emplacements: ens("%ProgramFiles(x86)%\\AnyDesk", "%ProgramFiles(x86)%\\AnyDesk\\AnyDesk.exe"),
      demarrageAuto: bool(true), editeurDeclare: txt("AnyDesk Software GmbH"), services: ens("AnyDesk"),
    }, "aVerifier", ["accesDistanceDetecte", "accesDistanceDemarrageAuto"]);
    outil("teamviewer", "TeamViewer", {
      sources: ens("portable"), version: inconnu, editeur: inconnu, signature: txt("nonSigne"),
      emplacements: ens("%USERPROFILE%\\Downloads\\TeamViewerQS_fr.exe"), demarrageAuto: bool(false),
    }, "aVerifier", ["accesDistanceDetecte", "accesDistancePortable", "accesDistanceNonSigne"]);
  }
  ajouter({
    cle: "acces:bureauADistance", genre: "outilAccesDistance", libelle: "Bureau à distance",
    attributs: { id: txt("bureauADistance"), integreWindows: bool(true), etat: txt("activee") },
    attributsSuivis: ["etat"], verdict: "ok",
  });

  // --- Rapport -----------------------------------------------------------
  const parModule = {
    versionWindows: (e) => e.genre === "versionWindows",
    extensions: (e) => ["navigateur", "profilNavigateur", "extensionChromium", "extensionFirefox"].includes(e.genre),
    demarrage: (e) => ["emplacementDemarrage", "entreeDemarrage", "tachePlanifiee"].includes(e.genre),
    accesDistance: (e) => e.genre === "outilAccesDistance",
  };
  const rapport = {
    versionFormat: 1,
    debutUnixMs: maintenant,
    dureeMs: 214,
    modules: [
      { module: "versionWindows", statut: { type: "complet" }, elements: elements.filter(parModule.versionWindows), avertissements: [], dureeMs: 1 },
      {
        module: "extensions", statut: { type: rien ? "complet" : "partiel" }, elements: elements.filter(parModule.extensions), dureeMs: 18,
        avertissements: rien ? [] : [{ code: "manifestIntrouvable", chemin: "%LOCALAPPDATA%\\Google\\Chrome\\User Data\\Profile 1\\Extensions\\hhgjkmbdkjgmhgdfgkkmldfpmgdbjnci", detail: "manifest.json absent" }],
      },
      {
        module: "demarrage", statut: { type: "partiel" }, elements: elements.filter(parModule.demarrage), dureeMs: 195,
        // Compte ordinaire : le cas le plus courant.
        avertissements: [{ code: "tachesReservees", chemin: "%SystemRoot%\\System32\\Tasks", detail: "tâches refusées à ce compte par Windows" }],
      },
      { module: "accesDistance", statut: { type: "complet" }, elements: elements.filter(parModule.accesDistance), avertissements: [], dureeMs: 41 },
    ],
  };

  const cleChrome = (id) => `ext.chromium:profil:chrome/Default/${id}`;
  const ecart = {
    precedentUnixMs: maintenant - 12 * 86_400_000,
    actuelUnixMs: maintenant,
    modulesNonCompares: [],
    changements: rien ? [] : [
      {
        module: "extensions", cle: cleChrome("obmcjlpgdkkmjfgjmdbmhfmlnalnffhe"), genre: "extensionChromium", parent: "profil:chrome/Default",
        libelle: "Coupons Malins", nature: "ajout", verdict: "aVerifier", verdictPrecedent: null, attributs: [], incertain: false,
      },
      {
        module: "demarrage", cle: "demarrage:run/hkcu/syshelper", genre: "entreeDemarrage", parent: "emplacement:hkcu-run",
        libelle: "SysHelper", nature: "ajout", verdict: "aVerifier", verdictPrecedent: null, attributs: [], incertain: false,
      },
      {
        module: "extensions", cle: cleChrome("eimadpbcbfnmbkopoojfekhnkhdbieeh"), genre: "extensionChromium", parent: "profil:chrome/Default",
        libelle: "Dark Reader", nature: "modification", verdict: "ok", verdictPrecedent: "ok", incertain: false,
        attributs: [
          { nom: "version", avant: txt("4.9.86"), apres: txt("4.9.92"), ajouts: [], retraits: [] },
          { nom: "permissions", avant: null, apres: null, ajouts: ["cookies"], retraits: [] },
        ],
      },
      {
        module: "demarrage", cle: "demarrage:run/hkcu/discord", genre: "entreeDemarrage", parent: "emplacement:hkcu-run",
        libelle: "Discord", nature: "suppression", verdict: "ok", verdictPrecedent: "ok", attributs: [], incertain: false,
      },
    ],
  };

  const suivi = scenario === "premiere" ? { type: "premiereAnalyse" } : { type: "ecart", ecart };
  const reputation = { revision: 1, publieLe: "2026-12-11", origine: "embarquee", avertissements: [] };
  const retraits = { retirees: [], toujoursPresentes: [], nonVerifiees: [] };
  const dernierResultat = { rapport, suivi, avis: [], reputation, retraits, approuves: [], approuvesReferentiel: [] };
  // Lot 3 : parc fictif (trois postes), référentiel à confirmer.
  const jour = 86_400_000;
  const resume = (aVerifier, aRetirer) => ({ aVerifier, aRetirer, nonEvalue: 0, changements: 0, modulesEnEchec: 0 });
  const parcActif = scenario === "parc" || scenario === "transparence";
  const listeParc = {
    postes: [
      { id: "0123456789abcdef", nom: null, libelle: "Accueil", derniereUnixMs: maintenant, resume: resume(1, 0), fichier: "diwall-poste-0123456789abcdef.json", versionApplication: "0.1.4", conflit: false },
      { id: "1111222233334444", nom: null, libelle: "Comptabilité", derniereUnixMs: maintenant - 3 * jour, resume: resume(0, 1), fichier: "diwall-poste-1111222233334444.json", versionApplication: "0.1.4", conflit: false },
      { id: "aaaabbbbccccdddd", nom: "PC-ATELIER", libelle: null, derniereUnixMs: maintenant - 42 * jour, resume: resume(0, 0), fichier: "diwall-poste-aaaabbbbccccdddd.json", versionApplication: "0.1.4", conflit: true },
    ],
    illisibles: ["diwall-ancien.json"],
    plusRecents: 0,
    ignores: 0,
  };
  const referentiel = {
    type: "aConfirmer",
    modifie: false,
    lu: {
      empreinte: "5f0c1e9a7b3d2c4e8f6a1b2c3d4e5f60718293a4b5c6d7e8f9a0b1c2d3e4f5a6",
      referentiel: {
        schema: "diwall.referentiel", schemaVersion: 1, creeLeUnixMs: maintenant - 5 * jour, application: "0.1.4",
        acceptes: [{ cle: "ext:chromium/aaa", empreinte: "e", libelle: "Bitwarden" }],
        accesDistanceAutorises: ["anydesk"],
      },
    },
  };
  const rapportExterne = {
    schema: "diwall.rapport", schemaVersion: 1, genereLeUnixMs: maintenant, application: { nom: "Diwall", version: "0.4.0" }, langue: "fr",
    masquage: { actif: true, categories: ["utilisateur"] }, poste: { id: "1111222233334444", nom: null, libelle: "Comptabilité" },
    base: { revision: 1, publieLe: "2026-12-11", origine: "embarquee" }, resume: resume(5, 0),
    analyse: rapport, comparaison: { referenceUnixMs: maintenant - 7 * jour, epinglee: null, ecart },
    acceptes: [{ cle: "acces:anydesk", empreinte: "e", dateUnixMs: maintenant - 12 * jour, note: "Installé par mon fils pour m'aider" }],
  };
  const etat = {
    version: "0.4.0",
    modules: ["versionWindows", "extensions", "demarrage", "accesDistance"],
    analyseEnCours: scenario === "analyse",
    dernierResultat: scenario === "accueil" || scenario === "analyse" || scenario === "transparence" ? null : dernierResultat,
    historique: scenario === "accueil" || scenario === "transparence" ? null : { nombreAnalyses: 6, derniereUnixMs: maintenant },
    estEleve: false,
    preferences: { analyseAuLancement: true, verifierBaseAuLancement: false, conservation: 24, tailleTexte: "normale", langue: window.__langue === undefined ? "fr" : window.__langue },
    retraitsDemandes: [],
    poste: { id: "0123456789abcdef", libelle: parcActif ? "Accueil" : null, nomPc: "PC-SALON", portable: scenario === "portable", dossierPortable: scenario === "portable" ? "E:\\Diwall\\data" : null },
    parc: {
      dossier: parcActif ? "\\\\serveur\\partage\\Diwall" : null,
      deposer: parcActif,
      masquer: true,
      referentielConfirme: false,
      dernierDepot: parcActif ? { dateUnixMs: maintenant, reussi: true, fichier: "diwall-poste-0123456789abcdef.json" } : null,
    },
    rappel: {
      actif: scenario === "mensuel" || scenario === "discret",
      frequence: scenario === "discret" ? "discrete" : "mensuelle",
      portable: false,
      disponible: true,
      lanceParRappel: scenario === "mensuel",
      avis: scenario === "mensuel" ? "deplacee" : null,
    },
  };

  const rappels = new Map();
  const ecouteurs = new Map();
  let suivant = 1;
  window.__TAURI_INTERNALS__ = {
    metadata: { currentWindow: { label: "main" }, currentWebview: { windowLabel: "main", label: "main" } },
    transformCallback(cb) {
      const id = suivant++;
      rappels.set(id, cb);
      return id;
    },
    unregisterCallback(id) { rappels.delete(id); },
    convertFileSrc: (p) => p,
    async invoke(cmd, args) {
      switch (cmd) {
        case "etat": return etat;
        case "analyser": return new Promise(() => {});
        case "annuler_analyse": return null;
        case "tester_elevation": return { type: "reussie" };
        case "ouvrir_page_extensions": return { navigateur: "chrome", lieu: "Google Chrome · Maison" };
        case "definir_preferences": return null;
        case "approuver":
          dernierResultat.approuves = [...new Set([...dernierResultat.approuves, args.cle])];
          return structuredClone(dernierResultat);
        case "retirer_approbation":
          dernierResultat.approuves = dernierResultat.approuves.filter((c) => c !== args.cle);
          return structuredClone(dernierResultat);
        case "tout_effacer":
          etat.dernierResultat = null;
          etat.historique = { nombreAnalyses: 0, derniereUnixMs: null };
          return null;
        case "ouvrir_lien": return null;
        case "nouvelle_version": return scenario === "nouvelleVersion" ? "0.2.1" : null;
        case "apercu_contestation": {
          const el = rapport.modules.flatMap((m) => m.elements).find((e) => e.cle === args.cle);
          const id = el?.attributs.id?.valeur ?? "";
          return {
            champs: [
              { champ: "genre", valeur: el?.genre ?? "" },
              { champ: "identifiant", valeur: id },
              { champ: "motifs", valeur: (el?.motifs ?? []).map((m) => m.code).join(", ") },
              { champ: "revision", valeur: "1" },
              { champ: "version", valeur: "0.4.0" },
            ],
            url: "https://github.com/ValentinBertho/Diwall/issues/new?template=contestation.yml",
          };
        }
        case "ouvrir_contestation": return null;
        case "definir_rappel":
          etat.rappel = { ...etat.rappel, actif: args.actif, frequence: args.frequence, avis: null };
          return structuredClone(etat.rappel);
        // Actions sur le système (VIG-23, VIG-15) : revue et liste fictives.
        case "preparer_desactivation":
          return {
            jeton: 1, genre: "desactiverDemarrage", annulation: false, libelle: "SysHelper", eleve: false, avertissements: [],
            lignes: [{
              emplacement: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
              nom: "SysHelper", avant: null, apres: "03 00 00 00 80 3E 1A 2B C4 6A DB 01",
            }],
          };
        case "preparer_blocage":
          return {
            jeton: 2, genre: "bloquerExtension", annulation: false, libelle: "Coupons Malins", eleve: true,
            avertissements: ["geree", "bloquee", "elevation"],
            lignes: [{
              emplacement: "HKLM\\SOFTWARE\\Policies\\Google\\Chrome\\ExtensionInstallBlocklist",
              nom: "1", avant: null, apres: "obmcjlpgdkkmjfgjmdbmhfmlnalnffhe",
            }],
          };
        case "preparer_annulation":
          return {
            jeton: 3, genre: "desactiverDemarrage", annulation: true, libelle: "Spotify", eleve: false, avertissements: [],
            lignes: [{
              emplacement: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
              nom: "Spotify", avant: "03 00 00 00 10 9A 44 E1 B2 69 DB 01", apres: "02 00 00 00 00 00 00 00 00 00 00 00",
            }],
          };
        case "abandonner_revue": return null;
        case "appliquer_revue": return new Promise(() => {});
        case "actions": {
          const plan = (genre, libelle) => ({ genre, cleElement: "", libelle, operations: [] });
          return [
            { versionFormat: 1, id: "a", dateUnixMs: maintenant - 3_600_000, etat: "appliquee", annuleeUnixMs: null, plan: plan("desactiverDemarrage", "Spotify") },
            { versionFormat: 1, id: "b", dateUnixMs: maintenant - 26 * 3_600_000, etat: "appliquee", annuleeUnixMs: null, plan: plan("bloquerExtension", "Coupons Malins") },
            { versionFormat: 1, id: "c", dateUnixMs: maintenant - 5 * 86_400_000, etat: "annulee", annuleeUnixMs: maintenant - 4 * 86_400_000, plan: plan("desactiverDemarrage", "Microsoft Teams") },
          ];
        }
        case "ecritures_action":
          return [{
            emplacement: "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run",
            nom: "Spotify", avant: "02 00 00 00 00 00 00 00 00 00 00 00", apres: "03 00 00 00 80 3E 1A 2B 9C 6D DB 01",
          }];
        case "mettre_a_jour_base": return { type: "miseAJour", ancienne: 1, nouvelle: 2, publieLe: "2026-12-14" };
        case "annuler_mise_a_jour_base": return null;
        case "definir_libelle_poste":
          etat.poste = { ...etat.poste, libelle: args.libelle };
          return structuredClone(etat.poste);
        case "ouvrir_rapport": return { rapport: rapportExterne, fichier: "diwall-poste-1111222233334444.json" };
        case "choisir_dossier_parc": return null;
        case "oublier_dossier_parc": return structuredClone(etat.parc);
        case "definir_depot":
          etat.parc = { ...etat.parc, deposer: args.deposer, masquer: args.masquer };
          return structuredClone(etat.parc);
        case "lister_parc": return structuredClone(listeParc);
        case "etat_referentiel": return structuredClone(referentiel);
        case "confirmer_referentiel": return { type: "confirme", lu: referentiel.lu };
        case "ignorer_referentiel": return structuredClone(referentiel);
        case "publier_referentiel": return { type: "confirme", lu: referentiel.lu };
        case "enregistrer_synthese": return "diwall-parc-2026-12.html";
        case "destination_de":
          return args.cle.startsWith("demarrage:") ? "applicationsDemarrage" : args.cle.startsWith("acces:") ? "applicationsInstallees" : null;
        case "ouvrir_destination": return "applicationsDemarrage";
        case "verifier_element": return { cle: args.cle, constat: "retire", element: null };
        case "analyses_conservees":
          return [0, 1, 2, 3, 4, 5].map((i) => ({ dateUnixMs: maintenant - i * 7 * jour, epingle: i === 4 ? "après réinstallation" : null }));
        case "comparer_avec": return new Promise(() => {});
        case "epingler_analyse":
        case "desepingler_analyse": return null;
        case "lister_reconnus":
          return [
            { cle: "acces:anydesk", libelle: "AnyDesk", genre: "outilAccesDistance", dateUnixMs: maintenant - 12 * jour, note: "Installé par mon fils pour m'aider", etat: "enVigueur", rappelLeUnixMs: null },
            { cle: "demarrage:run/hkcu/discord", libelle: "Discord", genre: "entreeDemarrage", dateUnixMs: maintenant - 30 * jour, note: null, etat: "enVigueur", rappelLeUnixMs: null },
            { cle: "reglage:pareFeu", libelle: "pareFeu", genre: "reglageSysteme", dateUnixMs: maintenant - 5 * jour, note: null, etat: "enVigueur", rappelLeUnixMs: maintenant + 25 * jour },
            { cle: cleChrome("aaaabbbbccccddddeeeeffffgggghhhh"), libelle: "Traducteur rapide", genre: "extensionChromium", dateUnixMs: maintenant - 40 * jour, note: "Pour le travail", etat: "modifie", rappelLeUnixMs: null },
            { cle: "demarrage:run/hkcu/ancien", libelle: "Ancien utilitaire", genre: "entreeDemarrage", dateUnixMs: maintenant - 90 * jour, note: null, etat: "absent", rappelLeUnixMs: null },
          ];
        case "definir_note": return null;
        case "exporter_reconnus": return null;
        case "preparer_rapport":
          {
            // Comme crates/rapport_export/src/masquage.rs : noms de profil remplacés.
            const masquer = (r) => JSON.parse(JSON.stringify(r).replaceAll('"Maison"', '"‹profil 1›"').replaceAll('"Travail"', '"‹profil 2›"').replaceAll("Chrome · Maison", "Chrome · ‹profil 1›"));
            const base = { ...rapportExterne, poste: { id: "7f3a9c1e5b2d4a60", nom: args.masquer ? null : "PC-SALON", libelle: null } };
            const rapport = args.masquer ? { ...masquer(base), masquage: { actif: true, categories: ["utilisateur", "poste", "profils"] } } : { ...base, masquage: { actif: false, categories: [] } };
            return { jeton: 1, rapport, nomFichier: "diwall-7f3a9c1e-2026-12-17.html" };
          }
        case "enregistrer_rapport":
          // Gardée pour que la capture puisse photographier la page exportée.
          window.__PAGE_RAPPORT__ = args.page;
          return "diwall-7f3a9c1e-2026-12-17.html";
        case "plugin:event|listen": {
          const l = ecouteurs.get(args.event) || [];
          l.push(args.handler);
          ecouteurs.set(args.event, l);
          return args.handler;
        }
        case "plugin:event|unlisten": return null;
        default: throw new Error(`commande inconnue : ${cmd}`);
      }
    },
  };
  window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
  window.__emettre = (event, payload) => {
    for (const id of ecouteurs.get(event) || []) rappels.get(id)?.({ event, id, payload });
  };
})();
