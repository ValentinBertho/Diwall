// Captures de la maquette : sert `dist/` (npm run build) avec `vite
// preview`, injecte le faux pont Tauri et photographie chaque écran en
// clair et en sombre. Usage : node scripts/maquette/capture.mjs <dossier> [echelle]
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
mkdirSync(sortie, { recursive: true });

const PORT = 4317;
const serveur = spawn("npx", ["vite", "preview", "--port", String(PORT), "--strictPort"], { cwd: racine, stdio: "ignore" });
await new Promise((r) => setTimeout(r, 2500));

const TAILLES = { large: { width: 1440, height: 900 }, etroit: { width: 1024, height: 700 } };
const PLANS = [
  { nom: "accueil", scenario: "accueil" },
  { nom: "analyse", scenario: "analyse", apres: async (p) => {
    await p.evaluate(() => {
      window.__emettre("progression-analyse", { module: "versionWindows", statut: { type: "complet" } });
      window.__emettre("progression-analyse", { module: "extensions", statut: null });
    });
  } },
  { nom: "resultat", scenario: "resultat" },
  { nom: "resultat-long", scenario: "resultat", hauteur: 3400, apres: async (p) => {
    await p.click(".inventaire summary");
  } },
  { nom: "panneau", scenario: "resultat", apres: async (p) => {
    await p.click(".points .detail >> nth=0");
  } },
  { nom: "rien", scenario: "rien" },
  { nom: "premiere", scenario: "premiere" },
  { nom: "non-evalue", scenario: "inventaire" },
];

const navigateur = await chromium.launch();
try {
  for (const theme of ["light", "dark"]) {
    for (const [taille, vue] of Object.entries(TAILLES)) {
      for (const plan of PLANS) {
        if (plan.hauteur && taille !== "large") continue;
        const page = await navigateur.newPage({
          viewport: { width: vue.width, height: plan.hauteur ?? vue.height },
          deviceScaleFactor: echelle,
          colorScheme: theme,
          reducedMotion: "reduce",
        });
        page.on("pageerror", (e) => console.error(`[${plan.nom}] ${e.message}`));
        page.on("console", (m) => m.type() === "error" && console.error(`[${plan.nom}] ${m.text()}`));
        await page.addInitScript(`window.__SCENARIO__ = ${JSON.stringify(plan.scenario)};`);
        await page.addInitScript({ path: join(ici, "pont.js") });
        await page.goto(`http://localhost:${PORT}/`);
        await page.waitForSelector(".colonne > *");
        await page.evaluate(() => document.fonts.ready);
        if (plan.apres) await plan.apres(page);
        await page.waitForTimeout(250);
        const fichier = join(sortie, `${plan.nom}-${taille}-${theme === "light" ? "clair" : "sombre"}.png`);
        await page.screenshot({ path: fichier });
        await page.close();
        console.log(fichier);
      }
    }
  }
} finally {
  await navigateur.close();
  serveur.kill();
}
