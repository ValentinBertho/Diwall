import { describe, expect, it } from "vitest";
import type { Element } from "../bindings";
import { capacites, hoteLisible, phrasesCapacites } from "./permissions";

function ext(permissions: string[], hotes: string[], accordes?: string[]): Element {
  return {
    cle: "ext.chromium:p/x",
    genre: "extensionChromium",
    parent: null,
    libelle: "X",
    attributs: {
      permissions: { type: "ensemble", valeur: permissions },
      hotesDeclares: { type: "ensemble", valeur: hotes },
      ...(accordes ? { hotesAccordes: { type: "ensemble" as const, valeur: accordes } } : {}),
    },
    attributsSuivis: [],
    verdict: "ok",
    motifs: [],
  };
}

const cles = (e: Element) => capacites(e).map((c) => c.cle);

describe("permissions", () => {
  it("hôte lisible", () => {
    expect(hoteLisible("https://*.google.com/*")).toBe("google.com");
    expect(hoteLisible("*://mail.example.org:8080/x")).toBe("mail.example.org");
    expect(hoteLisible("*://*/*")).toBeNull();
    expect(hoteLisible("<all_urls>")).toBeNull();
  });

  it("tous les sites : motifs larges reconnus", () => {
    for (const m of ["<all_urls>", "*://*/*", "https://*/*", "http://*/", "*://*/page"]) {
      expect(cles(ext([], [m]))).toContain("tousLesSites");
    }
    expect(cles(ext([], ["https://docs.google.com/*"]))).not.toContain("tousLesSites");
  });

  it("sites précis : nombre et exemples triés, sans doublon", () => {
    const [c] = capacites(ext([], ["https://b.fr/*", "https://*.a.fr/*", "http://b.fr/x"]));
    expect(c).toEqual({ cle: "sitesPrecis", large: false, params: { n: 2, exemples: "a.fr, b.fr" } });
  });

  it("les hôtes accordés priment sur les hôtes déclarés", () => {
    expect(cles(ext([], ["<all_urls>"], ["https://a.fr/*"]))).toEqual(["sitesPrecis"]);
    expect(cles(ext([], ["<all_urls>"], []))).toEqual([]);
  });

  it("fichiers locaux", () => {
    expect(cles(ext([], ["file:///*"]))).toContain("fichiersLocaux");
  });

  it("permissions d'API sensibles, les autres ignorées", () => {
    expect(cles(ext(["storage", "alarms", "contextMenus"], []))).toEqual([]);
    expect(cles(ext(["proxy", "tabs", "webRequestBlocking", "nativeMessaging"], []))).toEqual([
      "proxy",
      "reseau",
      "programme",
      "onglets",
    ]);
  });

  it("phrases : capacités étendues en tête, texte traduit", () => {
    const p = phrasesCapacites(ext(["tabs", "debugger"], ["<all_urls>"]));
    expect(p.map((x) => x.large)).toEqual([true, true, false]);
    expect(p[0]?.texte).toBe("Peut lire et modifier tous les sites que vous visitez");
    expect(phrasesCapacites(ext([], ["https://a.fr/*"]))[0]?.texte).toBe("Accède à un site précis : a.fr");
  });

  it("attributs absents ou d'un autre type : aucune capacité, pas d'erreur", () => {
    const e = ext([], []);
    e.attributs = { permissions: { type: "texte", valeur: "tabs" } };
    expect(capacites(e)).toEqual([]);
  });
});
