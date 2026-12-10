// Faux pont Tauri pour la maquette : remplace `window.__TAURI_INTERNALS__`
// avant le chargement du front, renvoie un rapport réaliste selon
// `window.__SCENARIO__`. Outil de développement : jamais dans le bundle.
// Données entièrement fictives (aucun vrai profil lu).
(() => {
  const scenario = window.__SCENARIO__ || "resultat";
  const maintenant = Date.UTC(2026, 11, 10, 13, 33, 0);

  const ens = (...v) => ({ type: "ensemble", valeur: v.sort() });
  const txt = (v) => ({ type: "texte", valeur: v });
  const bool = (v) => ({ type: "booleen", valeur: v });
  const ent = (v) => ({ type: "entier", valeur: v });
  const SUIVIS_EXT = ["etat", "hotesAccordes", "hotesDeclares", "permissions", "source", "version"];

  const elements = [];
  const nav = (cle, libelle, famille, dossier, n) =>
    elements.push({
      cle, genre: "navigateur", parent: null, libelle,
      attributs: { famille: txt(famille), installe: bool(true), dossier: txt(dossier), nombreProfils: ent(n) },
      attributsSuivis: [], verdict: "nonEvalue", motifs: [],
    });
  const profil = (cle, parent, libelle, dossier) =>
    elements.push({
      cle, genre: "profilNavigateur", parent, libelle,
      attributs: { dossierProfil: txt(dossier), extensionsAnalysees: bool(true) },
      attributsSuivis: [], verdict: "nonEvalue", motifs: [],
    });
  const ext = (parent, genre, id, libelle, version, opts = {}) =>
    elements.push({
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
        chemin: txt(`%LOCALAPPDATA%\\Google\\Chrome\\User Data\\Default\\Extensions\\${id}\\${version}_0`),
      },
      attributsSuivis: SUIVIS_EXT,
      verdict: opts.verdict || "ok",
      motifs: (opts.motifs || []).map((code) => ({ code, source: null })),
    });

  elements.push({
    cle: "windows:systeme", genre: "versionWindows", parent: null, libelle: "Windows 10 Famille 22H2",
    attributs: {
      produit: txt("windows10"), edition: txt("Core"), build: txt("19045.6456"), etatSupport: txt("expire"),
      familleEditions: txt("grandPublic"), finSupport: txt("2025-10-14"), finEsu: txt("2026-10-13"),
      typeInstallation: txt("Client"), revisionTable: txt("2026-11-01"),
    },
    attributsSuivis: ["build", "etatSupport", "edition"],
    verdict: "aVerifier", motifs: [{ code: "supportExpire", source: null }],
  });

  const tout = scenario !== "rien";
  nav("navigateur:chrome", "Google Chrome", "chromium", "%LOCALAPPDATA%\\Google\\Chrome\\User Data", 2);
  profil("profil:chrome/Default", "navigateur:chrome", "Anne", "Default");
  profil("profil:chrome/Profile 1", "navigateur:chrome", "Travail", "Profile 1");
  ext("profil:chrome/Default", "extensionChromium", "cjpalhdlnbpafiamejdnhcphjbkeiagm", "uBlock Origin", "1.62.0", { permissions: ["storage", "tabs", "webNavigation", "webRequest", "webRequestBlocking"], hotes: ["<all_urls>"], mv: 2 });
  ext("profil:chrome/Default", "extensionChromium", "nngceckbapebfimnlniiiahkandclblb", "Bitwarden Password Manager", "2025.11.1", { permissions: ["storage", "tabs", "contextMenus", "clipboardRead"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Default", "extensionChromium", "eimadpbcbfnmbkopoojfekhnkhdbieeh", "Dark Reader", "4.9.92", { permissions: ["storage", "cookies"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Default", "extensionChromium", "ghbmnnjooekpmoecnnnilnnbdlolhkhi", "Google Docs hors connexion", "1.94.1", { hotes: ["https://docs.google.com/*", "https://drive.google.com/*"] });
  if (tout) {
    ext("profil:chrome/Default", "extensionChromium", "kpbdnelgamhfojnkcemjgcjpmpbbkkld", "Convertisseur PDF Express", "0.9.4", {
      source: "modeDeveloppeur", permissions: ["tabs", "downloads", "scripting"], hotes: ["<all_urls>"],
      verdict: "aVerifier", motifs: ["extHorsStoreTousSites"],
    });
    ext("profil:chrome/Default", "extensionChromium", "obmcjlpgdkkmjfgjmdbmhfmlnalnffhe", "Coupons Malins", "3.1.0", {
      source: "externe", permissions: ["nativeMessaging", "proxy", "storage"], hotes: ["*://*.amazon.fr/*", "*://*.cdiscount.com/*", "*://*.fnac.com/*"],
      verdict: "aVerifier", motifs: ["extHorsStorePermissionSensible"],
    });
  }
  ext("profil:chrome/Profile 1", "extensionChromium", "aapbdbdomjkkjkaonfhkkikfgjllcleb", "Google Traduction", "2.0.16", { permissions: ["activeTab", "contextMenus", "storage"] });
  ext("profil:chrome/Profile 1", "extensionChromium", "kbfnbcaeplbcioakkpcpgfkobkghlhen", "Grammarly", "14.1219.0", { permissions: ["storage", "cookies", "tabs"], hotes: ["<all_urls>"] });
  ext("profil:chrome/Profile 1", "extensionChromium", "ekhagklcjbdpajgpjgmbionohlpdbjgc", "Zotero Connector", "5.0.152", { permissions: ["tabs", "webRequest", "cookies"], hotes: ["<all_urls>"], etat: "desactivee" });

  nav("navigateur:edge", "Microsoft Edge", "chromium", "%LOCALAPPDATA%\\Microsoft\\Edge\\User Data", 1);
  profil("profil:edge/Default", "navigateur:edge", "Profil 1", "Default");
  ext("profil:edge/Default", "extensionChromium", "jmjflgjpcpepeafmmgdpfkogkghcpiha", "Microsoft Editor", "1.4.21", { permissions: ["storage"], hotes: ["https://*.office.com/*"] });
  ext("profil:edge/Default", "extensionChromium", "odfafepnkmbhccpbejgmiehpchacaeak", "uBlock Origin", "1.62.0", { permissions: ["storage", "tabs", "webRequest"], hotes: ["<all_urls>"], mv: 2 });

  nav("navigateur:firefox", "Mozilla Firefox", "firefox", "%APPDATA%\\Mozilla\\Firefox", 2);
  profil("profil:firefox/default-release", "navigateur:firefox", "default-release", "Profiles\\x4k2m1.default-release");
  profil("profil:firefox/ancien", "navigateur:firefox", "Ancien profil", "Profiles\\9fq0lz.default");
  ext("profil:firefox/default-release", "extensionFirefox", "uBlock0@raymondhill.net", "uBlock Origin", "1.62.0", { permissions: ["storage", "webRequest", "webRequestBlocking", "tabs"], hotes: ["<all_urls>"], mv: 2 });
  ext("profil:firefox/default-release", "extensionFirefox", "{446900e4-71c2-419f-a6a7-df9c091e268b}", "Bitwarden Password Manager", "2025.11.1", { permissions: ["storage", "tabs", "clipboardRead"], hotes: ["<all_urls>"] });

  if (scenario === "inventaire") {
    for (const e of elements) Object.assign(e, { verdict: "nonEvalue", motifs: [] });
  }
  if (scenario === "rien") {
    const w = elements.find((e) => e.genre === "versionWindows");
    Object.assign(w, { libelle: "Windows 11 Professionnel 24H2", verdict: "ok", motifs: [] });
    w.attributs.produit = txt("windows11");
    w.attributs.etatSupport = txt("supporte");
    w.attributs.finSupport = txt("2026-10-13");
  }

  const rapport = {
    versionFormat: 1,
    debutUnixMs: maintenant,
    dureeMs: 18,
    modules: [
      { module: "versionWindows", statut: { type: "complet" }, elements: elements.filter((e) => e.genre === "versionWindows"), avertissements: [], dureeMs: 1 },
      {
        module: "extensions", statut: { type: "partiel" }, elements: elements.filter((e) => e.genre !== "versionWindows"), dureeMs: 17,
        avertissements: [{ code: "manifestIntrouvable", chemin: "%LOCALAPPDATA%\\Google\\Chrome\\User Data\\Profile 1\\Extensions\\hhgjkmbdkjgmhgdfgkkmldfpmgdbjnci", detail: "manifest.json absent" }],
      },
    ],
  };

  const cleChrome = (id) => `ext.chromium:profil:chrome/Default/${id}`;
  const ecart = {
    precedentUnixMs: maintenant - 12 * 86_400_000,
    actuelUnixMs: maintenant,
    modulesNonCompares: [],
    changements: scenario === "rien" ? [] : [
      {
        module: "extensions", cle: cleChrome("obmcjlpgdkkmjfgjmdbmhfmlnalnffhe"), genre: "extensionChromium", parent: "profil:chrome/Default",
        libelle: "Coupons Malins", nature: "ajout", verdict: "aVerifier", verdictPrecedent: null, attributs: [], incertain: false,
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
        module: "extensions", cle: cleChrome("bmnlcjabgnpnenekpadlanbbkooimhnj"), genre: "extensionChromium", parent: "profil:chrome/Default",
        libelle: "Honey", nature: "suppression", verdict: "ok", verdictPrecedent: "ok", attributs: [], incertain: false,
      },
    ],
  };

  const suivi =
    scenario === "premiere" || scenario === "inventaire" ? { type: "premiereAnalyse" } : { type: "ecart", ecart };

  const dernierResultat = { rapport, suivi, avis: [] };
  const etat = {
    version: "0.2.0",
    modules: ["versionWindows", "extensions"],
    analyseEnCours: scenario === "analyse",
    dernierResultat: scenario === "accueil" || scenario === "analyse" ? null : dernierResultat,
    historique: scenario === "accueil" ? { nombreAnalyses: 3, derniereUnixMs: Date.now() - 12 * 86_400_000 } : null,
    estEleve: false,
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
