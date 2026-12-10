// Permissions et hôtes d'une extension traduits en capacités lisibles
// (« Peut lire et modifier tous les sites »). Fonctions pures : la liste des
// capacités ne dépend que des attributs, le texte vient de l'i18n.
import type { Element, Valeur } from "../bindings";
import { t } from "./i18n";

export interface Capacite {
  /** Clé i18n sous `capacite.` */
  cle: string;
  /** Capacité étendue (tous les sites, trafic réseau…) : mise en avant. */
  large: boolean;
  /** Paramètres du texte (nombre de sites, exemples). */
  params?: Record<string, string | number>;
}

/** Motifs d'hôte qui couvrent tous les sites web. */
const TOUS_LES_SITES = new Set(["<all_urls>", "*://*/*", "http://*/*", "https://*/*", "*://*/", "http://*/", "https://*/"]);

/** Permissions d'API retenues, de la plus sensible à la moins sensible.
 * Les autres (stockage, alarmes, menus…) ne disent rien d'utile à un
 * non-spécialiste et ne sont pas listées. */
const API: { cle: string; permissions: string[]; large: boolean }[] = [
  { cle: "debogueur", permissions: ["debugger"], large: true },
  { cle: "proxy", permissions: ["proxy"], large: true },
  { cle: "reseau", permissions: ["webRequest", "webRequestBlocking", "declarativeNetRequest", "declarativeNetRequestWithHostAccess", "declarativeNetRequestFeedback"], large: true },
  { cle: "programme", permissions: ["nativeMessaging"], large: true },
  { cle: "extensions", permissions: ["management"], large: true },
  { cle: "cookies", permissions: ["cookies"], large: false },
  { cle: "historique", permissions: ["history", "topSites", "sessions"], large: false },
  { cle: "navigation", permissions: ["webNavigation"], large: false },
  { cle: "onglets", permissions: ["tabs", "activeTab"], large: false },
  { cle: "capture", permissions: ["desktopCapture", "tabCapture", "pageCapture"], large: false },
  { cle: "pressePapiers", permissions: ["clipboardRead"], large: false },
  { cle: "telechargements", permissions: ["downloads"], large: false },
  { cle: "favoris", permissions: ["bookmarks"], large: false },
  { cle: "position", permissions: ["geolocation"], large: false },
  { cle: "reglages", permissions: ["privacy", "contentSettings", "browsingData"], large: false },
];

function ensemble(v: Valeur | undefined): string[] {
  return v?.type === "ensemble" ? v.valeur : [];
}

/** Nom d'hôte lisible d'un motif (`https://*.google.com/*` → `google.com`),
 * ou null s'il n'en a pas. */
export function hoteLisible(motif: string): string | null {
  const m = /^[a-z*]+:\/\/([^/]*)/i.exec(motif);
  if (!m?.[1]) return null;
  const hote = m[1].replace(/^\*\./, "").replace(/:\d+$/, "");
  return hote && hote !== "*" ? hote : null;
}

/** Hôtes effectifs : accordés s'ils sont connus, sinon déclarés. */
function hotes(e: Element): string[] {
  const accordes = e.attributs.hotesAccordes;
  return accordes?.type === "ensemble" ? accordes.valeur : ensemble(e.attributs.hotesDeclares);
}

export function capacites(e: Element): Capacite[] {
  const res: Capacite[] = [];
  const h = hotes(e);
  // `*://*/chemin` couvre aussi tous les sites, quel que soit le chemin.
  const tous = h.some((m) => TOUS_LES_SITES.has(m) || /^[a-z*]+:\/\/\*\//i.test(m));
  if (tous) res.push({ cle: "tousLesSites", large: true });
  if (h.some((m) => m.startsWith("file://"))) res.push({ cle: "fichiersLocaux", large: true });
  if (!tous) {
    const precis = [...new Set(h.map(hoteLisible).filter((x): x is string => x !== null))].sort();
    if (precis.length > 0) {
      res.push({
        cle: "sitesPrecis",
        large: false,
        params: { n: precis.length, exemples: precis.slice(0, 3).join(", ") },
      });
    }
  }
  const p = new Set(ensemble(e.attributs.permissions));
  for (const a of API) {
    if (a.permissions.some((x) => p.has(x))) res.push({ cle: a.cle, large: a.large });
  }
  return res;
}

/** Phrases prêtes à afficher, les capacités étendues en tête. */
export function phrasesCapacites(e: Element): { texte: string; large: boolean }[] {
  return capacites(e)
    .sort((a, b) => Number(b.large) - Number(a.large))
    .map((c) => ({ texte: t(`capacite.${c.cle}`, c.params ?? {}), large: c.large }));
}
