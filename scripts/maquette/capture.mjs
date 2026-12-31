// Captures de la maquette : sert `dist/` (npm run build) avec `vite
// preview`, injecte le faux pont Tauri et photographie chaque écran en
// clair et en sombre. Usage : node scripts/maquette/capture.mjs <dossier> [echelle] [filtre]
// `filtre` : ne prendre que les plans dont le nom commence par ce texte.
//
// Segoe UI et Cascadia Mono n'existent pas hors de Windows : pour que les
// captures prises sous Linux restent proches du rendu réel, la page reçoit
// Inter et JetBrains Mono (s'ils sont installés) comme substituts. Le
// bundle, lui, ne déclare que les polices du système.
import { spawn } from "node:child_process";
import { mkdirSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");
const ici = dirname(fileURLToPath(import.meta.url));
const racine = resolve(ici, "../..");
const sortie = resolve(process.argv[2] ?? join(racine, "docs/captures/refonte"));
const echelle = Number(process.argv[3] ?? 2);
const filtre = process.argv[4] ?? "";
mkdirSync(sortie, { recursive: true });

// Port peu courant + --strictPort : on ne photographie jamais par erreur
// un autre serveur resté ouvert sur la machine.
const PORT = Number(process.env.PORT_MAQUETTE ?? 4391);
const serveur = spawn(process.execPath, [join(racine, "node_modules/vite/bin/vite.js"), "preview", "--port", String(PORT), "--strictPort"], { cwd: racine, stdio: ["ignore", "ignore", "inherit"] });
let pret = false;
serveur.on("exit", (code) => { if (!pret) { console.error(`vite preview arrêté (code ${code}) : port ${PORT} occupé ?`); process.exit(1); } });
for (let i = 0; i < 50 && !pret; i++) {
  await new Promise((r) => setTimeout(r, 200));
  pret = await fetch(`http://localhost:${PORT}/`).then((r) => r.ok, () => false);
}

const SUBSTITUTS = `:root {
  --font-ui: "Segoe UI Variable Text", "Segoe UI", Inter, system-ui, sans-serif;
  --font-display: "Segoe UI Variable Display", "Segoe UI", "Inter Display", Inter, system-ui, sans-serif;
  --font-mono: "Cascadia Mono", Consolas, "JetBrains Mono", ui-monospace, monospace;
}`;

// La page exportée porte ses propres polices (pas les variables de l'app).
const SUBSTITUTS_RAPPORT = `body { font-family: "Segoe UI Variable Text", "Segoe UI", Inter, system-ui, sans-serif; }
:root { --mono: "Cascadia Mono", Consolas, "JetBrains Mono", ui-monospace, monospace; }`;

// DIWALL_TAILLES=site : une seule taille, celle des captures du site
// (scripts/site/captures.py les convertit ensuite en WebP).
// DIWALL_TAILLES=agrandi : fenêtre d'origine (1200 × 720) avec le texte à
// 200 %. Le zoom de la fenêtre revient à une page deux fois plus petite.
// DIWALL_CONTRASTE=1 : contraste élevé de Windows, focus clavier gardé.
const CONTRASTE = process.env.DIWALL_CONTRASTE === "1";
const TAILLES = process.env.DIWALL_TAILLES === "agrandi" ? { agrandi: { width: 600, height: 360 } } : process.env.DIWALL_TAILLES === "controle" ? { large: { width: 1200, height: 720 } } : process.env.DIWALL_TAILLES === "site"
  ? { site: { width: 1280, height: 800 } }
  : { large: { width: 1440, height: 900 }, etroit: { width: 1100, height: 720 } };
const nav = (nom) => async (p) => p.locator(".navigation button", { hasText: nom }).first().click();
/** Une partie s'ouvre depuis « Détail de l'analyse ». */
const partie = (nom) => async (p) => { await nav("Détail de l'analyse")(p); await p.locator(".tuile", { hasText: nom }).first().click(); };
const option = async (p, nom, avance = false) => {
  await p.getByRole("button", { name: "Plus d'options" }).click();
  if (avance) await p.getByRole("menuitem", { name: "Réglages avancés" }).click();
  await p.getByRole("menuitem", { name: nom }).click();
};
const premiereLigne = async (p) => p.locator(".donnee").first().click();

const PLANS = [
  { nom: "accueil", scenario: "accueil" },
  { nom: "analyse", scenario: "analyse", apres: async (p) => {
    await p.evaluate(() => {
      window.__emettre("progression-analyse", { module: "versionWindows", statut: { type: "complet" } });
      window.__emettre("progression-analyse", { module: "extensions", statut: null });
    });
  } },
  { nom: "vue-ensemble", scenario: "resultat" },
  { nom: "nouvelle-version", scenario: "nouvelleVersion" },
  { nom: "extensions", scenario: "resultat", apres: async (p) => { await partie("Extensions")(p); await premiereLigne(p); } },
  { nom: "demarrage", scenario: "resultat", apres: async (p) => { await partie("Démarrage")(p); await premiereLigne(p); } },
  { nom: "systeme", scenario: "resultat", apres: async (p) => { await partie("Système")(p); await premiereLigne(p); } },
  { nom: "changements", scenario: "resultat", apres: nav("Ce qui a changé") },
  { nom: "acces-distance", scenario: "resultat", apres: async (p) => { await partie("Accès à distance")(p); await premiereLigne(p); } },
  { nom: "acces-distance-guide", scenario: "resultat", apres: async (p) => {
    await partie("Accès à distance")(p);
    await p.locator(".donnee", { hasText: "TeamViewer" }).first().click();
    await p.getByRole("button", { name: /^Non/ }).click();
    await p.locator("#guide-arnaque").scrollIntoViewIfNeeded();
  } },
  { nom: "acces-distance-approuve", scenario: "resultat", apres: async (p) => {
    await partie("Accès à distance")(p);
    await premiereLigne(p);
    await p.getByRole("button", { name: /^Oui/ }).click();
    await p.waitForSelector(".approuve");
  } },
  { nom: "tout-effacer", scenario: "resultat", apres: async (p) => {
    await option(p, /Tout effacer/);
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "rappel", scenario: "resultat", apres: async (p) => {
    await option(p, /Rappel d'analyse/);
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "rappel-discret", scenario: "discret", apres: async (p) => {
    await option(p, /Rappel d'analyse/);
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "rappel-mensuel", scenario: "mensuel" },
  { nom: "contestation", scenario: "resultat", apres: async (p) => {
    await partie("Extensions")(p);
    await p.locator(".donnee", { hasText: "Coupons Malins" }).first().click();
    await p.getByRole("button", { name: /Signaler une erreur/ }).click();
    await p.waitForSelector("dialog[open] dd");
  } },
  { nom: "revue-desactivation", scenario: "resultat", apres: async (p) => {
    await partie("Démarrage")(p);
    await p.locator(".donnee", { hasText: "SysHelper" }).first().click();
    await p.getByRole("button", { name: /^Non/ }).click();
    await p.getByRole("button", { name: "Ne plus l'ouvrir avec Windows" }).click();
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "revue-blocage", scenario: "resultat", apres: async (p) => {
    await partie("Extensions")(p);
    await p.locator(".donnee", { hasText: "Coupons Malins" }).first().click();
    await p.getByRole("button", { name: /^Non/ }).click();
    await p.getByText("Options avancées").click();
    await p.getByRole("button", { name: "Bloquer cette extension" }).click();
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "decisions", scenario: "resultat", apres: async (p) => { await nav("Mes décisions")(p); await p.waitForSelector(".liste"); } },
  { nom: "actions-ecrit", scenario: "resultat", apres: async (p) => {
    await nav("Mes décisions")(p);
    await p.getByRole("button", { name: "Voir ce qui a été écrit" }).first().click();
    await p.waitForSelector(".ecrit dl");
  } },
  { nom: "mise-a-jour-base", scenario: "resultat", apres: async (p) => {
    await nav("Détail de l'analyse")(p);
    await p.locator(".journal summary").click();
    await p.getByRole("button", { name: "Mettre à jour la liste des logiciels signalés" }).click();
    await p.waitForSelector(".mise-a-jour .message");
    await p.locator(".journal").scrollIntoViewIfNeeded();
  } },
  { nom: "menu-options", scenario: "resultat", apres: async (p) => {
    await p.getByRole("button", { name: "Plus d'options" }).click();
    await p.waitForSelector(".menu");
  } },
  { nom: "parc", scenario: "parc", apres: async (p) => {
    await option(p, /Vue parc/, true);
    await p.waitForSelector(".postes");
  } },
  { nom: "rapport-ouvert", scenario: "resultat", apres: async (p) => {
    await option(p, /Ouvrir un rapport/);
    await p.waitForSelector(".bandeau");
  } },
  { nom: "poste-portable", scenario: "portable", apres: async (p) => {
    await option(p, /Nom de ce PC/, true);
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "transparence", scenario: "transparence" },
  { nom: "aucun-probleme", scenario: "rien" },
  { nom: "detail", scenario: "resultat", apres: nav("Détail de l'analyse") },
  { nom: "retrait-extension", scenario: "resultat", apres: async (p) => {
    await p.locator(".points .donnee", { hasText: "PDF Converter Express" }).first().click();
    await p.getByRole("button", { name: /^Non/ }).click();
    await p.getByText("Ouvrir Chrome").scrollIntoViewIfNeeded();
  } },
  { nom: "extension-signalee", scenario: "signalee", apres: async (p) => {
    await partie("Extensions")(p);
    await p.locator(".donnee", { hasText: "Coupons Malins" }).first().click();
    await p.getByRole("button", { name: /^Oui/ }).click();
    await p.getByRole("button", { name: "Ne plus la signaler" }).waitFor();
  } },
  { nom: "programme-remplace", scenario: "signalee", apres: async (p) => {
    await partie("Démarrage")(p);
    await p.locator(".donnee", { hasText: "taskmgr.exe" }).first().click();
  } },
  { nom: "accessibilite-remplacee", scenario: "signalee", apres: async (p) => {
    await p.locator(".points .donnee", { hasText: "sethc.exe" }).first().click();
  } },
  { nom: "volet-question", scenario: "resultat", apres: async (p) => {
    await p.locator(".points .donnee", { hasText: "AnyDesk" }).first().click();
  } },
  { nom: "faux-support", scenario: "accueil", apres: async (p) => {
    await p.getByRole("button", { name: "Quelqu'un a pris la main sur mon PC" }).click();
    await p.waitForSelector("dialog[open]");
  } },
  { nom: "premiere-analyse", scenario: "premiere" },
  { nom: "export-rapport", scenario: "resultat", apres: async (p) => {
    await p.getByRole("button", { name: "Préparer la page" }).first().click();
    await p.waitForSelector("dialog[open]");
  } },
  // La page exportée elle-même : thème clair seul (la page impose
  // color-scheme: light), en pleine hauteur.
  { nom: "rapport-exporte", scenario: "resultat", clair: true, pleinePage: true, apres: async (p) => {
    await p.getByRole("button", { name: "Préparer la page" }).first().click();
    await p.waitForSelector("dialog[open]");
    await p.locator("dialog[open]").getByRole("button", { name: /^Enregistrer/ }).click();
    await p.waitForFunction(() => typeof window.__PAGE_RAPPORT__ === "string");
    const html = await p.evaluate(() => window.__PAGE_RAPPORT__);
    await p.setContent(html);
  } },
];

const navigateur = await chromium.launch();
let erreurs = 0;
try {
  for (const theme of ["light", "dark"]) {
    for (const [taille, vue] of Object.entries(TAILLES)) {
      for (const plan of PLANS.filter((x) => x.nom.startsWith(filtre) && (theme === "light" || !x.clair))) {
        const page = await navigateur.newPage({ viewport: vue, deviceScaleFactor: echelle, colorScheme: theme, reducedMotion: "reduce", forcedColors: CONTRASTE ? "active" : "none" });
        page.setDefaultTimeout(8000);
        page.on("pageerror", (e) => { erreurs++; console.error(`[${plan.nom}] ${e.message}`); });
        page.on("console", (m) => m.type() === "error" && console.error(`[${plan.nom}] ${m.text()}`));
        await page.addInitScript(`window.__SCENARIO__ = ${JSON.stringify(plan.scenario)};`);
        await page.addInitScript({ path: join(ici, "pont.js") });
        await page.goto(`http://localhost:${PORT}/`);
        await page.addStyleTag({ content: SUBSTITUTS });
        await page.waitForSelector(".cadre .zone > *", { timeout: 10000 });
        if (plan.apres) await plan.apres(page);
        if (plan.pleinePage) await page.addStyleTag({ content: SUBSTITUTS_RAPPORT });
        // Une capture ne doit pas montrer un focus clavier dû au clic.
        if (CONTRASTE) await page.keyboard.press("Tab");
        else await page.evaluate(() => document.activeElement instanceof HTMLElement && document.activeElement.blur());
        const deborde = await page.evaluate(() =>
          [...document.querySelectorAll("header, footer, main, aside, nav, dialog[open], .zone, .menu, .avis > *")]
            .filter((e) => e.scrollWidth > e.clientWidth + 1).map((e) => `${e.tagName.toLowerCase()}.${e.className} ${e.scrollWidth}/${e.clientWidth}`));
        if (deborde.length) console.error(`[${plan.nom}] déborde en largeur : ${deborde.join(", ")}`);
        await page.mouse.move(0, vue.height - 1);
        await page.waitForTimeout(200);
        const fichier = join(sortie, `${plan.nom}-${taille}-${theme === "light" ? "clair" : "sombre"}.png`);
        await page.screenshot({ path: fichier, fullPage: !!plan.pleinePage });
        await page.close();
        console.log(fichier);
      }
    }
  }
} finally {
  await navigateur.close();
  serveur.kill();
}
if (erreurs > 0) process.exitCode = 1;
