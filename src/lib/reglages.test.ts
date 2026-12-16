import { describe, expect, it } from "vitest";
import type { ResultatAnalyse } from "../bindings";
import { libelleReglage, localiserReglages } from "./reglages";

describe("libellés des réglages", () => {
  it("traduit un identifiant connu et garde le reste", () => {
    expect(libelleReglage("proxy")).toBe("Serveur proxy");
    expect(libelleReglage("inconnu")).toBe("inconnu");
  });

  it("localise éléments et changements du seul genre reglageSysteme", () => {
    const element = (genre: string, libelle: string) =>
      ({ cle: `x:${libelle}`, genre, parent: null, libelle, attributs: {}, attributsSuivis: [], verdict: "ok", motifs: [] }) as never;
    const r = {
      rapport: { versionFormat: 1, debutUnixMs: 0, dureeMs: 0, modules: [{ module: "reglages", statut: { type: "complet" }, elements: [element("reglageSysteme", "dns"), element("navigateur", "dns")], avertissements: [], dureeMs: 0 }] },
      suivi: { type: "ecart", ecart: { precedentUnixMs: 0, actuelUnixMs: 0, modulesNonCompares: [], changements: [{ genre: "reglageSysteme", libelle: "hosts" }] } },
    } as unknown as ResultatAnalyse;
    const l = localiserReglages(r);
    expect(l.rapport.modules[0].elements.map((e) => e.libelle)).toEqual(["Serveurs DNS", "dns"]);
    expect(l.suivi.type === "ecart" && l.suivi.ecart.changements[0].libelle).toBe("Fichier hosts");
  });
});
