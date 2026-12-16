import { describe, expect, it } from "vitest";
import type { ListeParc, PosteParc, RapportExport } from "../bindings";
import { el } from "./fixtures.test-utils";
import { nomPoste, nomSynthese, pageSynthese, sansAnalyseRecente, trierPostes, versResultat } from "./parc";

const JOUR = 86_400_000;
const MAINTENANT = Date.UTC(2026, 11, 16);

function poste(id: string, extra: Partial<PosteParc> = {}): PosteParc {
  return {
    id,
    nom: null,
    libelle: null,
    derniereUnixMs: MAINTENANT - JOUR,
    resume: { aVerifier: 0, aRetirer: 0, nonEvalue: 0, changements: 0, modulesEnEchec: 0 },
    fichier: `diwall-poste-${id}.json`,
    versionApplication: "0.1.4",
    conflit: false,
    ...extra,
  };
}

describe("parc", () => {
  it("nomme un poste par son libellé, son nom ou son identifiant", () => {
    expect(nomPoste({ libelle: "Accueil", nom: "PC-1", id: "0123456789abcdef" })).toBe("Accueil");
    expect(nomPoste({ libelle: null, nom: "PC-1", id: "0123456789abcdef" })).toBe("PC-1");
    expect(nomPoste({ libelle: null, nom: null, id: "0123456789abcdef" })).toContain("01234567");
  });

  it("signale un poste sans analyse depuis plus de 30 jours", () => {
    expect(sansAnalyseRecente(MAINTENANT - 30 * JOUR, MAINTENANT)).toBe(false);
    expect(sansAnalyseRecente(MAINTENANT - 31 * JOUR, MAINTENANT)).toBe(true);
  });

  it("trie les postes par urgence", () => {
    const tries = trierPostes(
      [
        poste("a", { libelle: "Zeta" }),
        poste("b", { libelle: "Ancien", derniereUnixMs: MAINTENANT - 40 * JOUR }),
        poste("c", { libelle: "Verif", resume: { aVerifier: 2, aRetirer: 0, nonEvalue: 0, changements: 0, modulesEnEchec: 0 } }),
        poste("d", { libelle: "Retirer", resume: { aVerifier: 0, aRetirer: 1, nonEvalue: 0, changements: 0, modulesEnEchec: 0 } }),
      ],
      MAINTENANT,
    );
    expect(tries.map((p) => p.id)).toEqual(["d", "c", "b", "a"]);
  });

  it("présente un rapport reçu comme un résultat, sans action", () => {
    const x = el("ext:a", "extensionChromium", null, "Ext", "aVerifier");
    const r = {
      analyse: { versionFormat: 1, debutUnixMs: 1, dureeMs: 1, modules: [{ module: "extensions", statut: { type: "complet" }, elements: [x], avertissements: [], dureeMs: 1 }] },
      base: { revision: 3, publieLe: "2026-12-01", origine: "embarquee" },
      comparaison: null,
      acceptes: [{ cle: x.cle, empreinte: "e", dateUnixMs: 1, note: null }],
    } as unknown as RapportExport;
    const res = versResultat(r);
    expect(res.suivi).toEqual({ type: "premiereAnalyse" });
    expect(res.approuves).toEqual([x.cle]);
    expect(res.reputation.revision).toBe(3);
  });

  it("rend une synthèse statique et échappée", () => {
    const liste: ListeParc = {
      postes: [poste("0123456789abcdef", { libelle: '<script>alert("x")</script>' })],
      illisibles: [],
      plusRecents: 0,
      ignores: 0,
    };
    const page = pageSynthese(liste, MAINTENANT, "fr");
    expect(page.startsWith("<!doctype html>")).toBe(true);
    expect(page).toContain("Content-Security-Policy");
    expect(page.toLowerCase()).not.toContain("<script");
    expect(page).toContain("&lt;script&gt;");
    expect(nomSynthese(MAINTENANT)).toBe("diwall-parc-2026-12.html");
  });
});
