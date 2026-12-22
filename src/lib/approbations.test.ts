import { describe, expect, it } from "vitest";
import { appliquerApprobations, effacerPreferences } from "./approbations";
import { pointsDuBilan } from "./bilan";
import { compteVerdicts } from "./rapport";
import { resumerSections } from "./sections";
import { el, elements } from "./fixtures.test-utils";

describe("approbations", () => {
  const outil = el("acces:anydesk", "outilAccesDistance", null, "AnyDesk", "aVerifier");
  const tous = [...elements, outil];

  it("un élément approuvé ne compte plus dans « À vérifier »", () => {
    const avant = resumerSections(tous, ["accesDistance"]).find((s) => s.id === "accesDistance");
    expect(avant).toMatchObject({ total: 1, attention: 1, ok: 0 });

    const vus = appliquerApprobations(tous, ["acces:anydesk"]);
    const apres = resumerSections(vus, ["accesDistance"]).find((s) => s.id === "accesDistance");
    expect(apres).toMatchObject({ total: 1, attention: 0, ok: 1 });
    expect(compteVerdicts(vus).aVerifier).toBe(compteVerdicts(tous).aVerifier - 1);
    expect(pointsDuBilan(vus).map((p) => p.tete.cle)).not.toContain("acces:anydesk");
    // Toujours visible dans sa section.
    expect(vus.some((e) => e.cle === "acces:anydesk")).toBe(true);
  });

  it("un élément à retirer n'est jamais masqué, une clé inconnue est sans effet", () => {
    const retirer = el("x:1", "entreeDemarrage", null, "x", "aRetirer");
    const vus = appliquerApprobations([retirer, outil], ["x:1", "inconnue"]);
    expect(vus.map((e) => e.verdict)).toEqual(["aRetirer", "aVerifier"]);
    expect(appliquerApprobations(tous, [])).toBe(tous);
  });

  it("effacer les préférences : seulement les clés de Diwall", () => {
    const donnees = new Map([
      ["diwall.colonnes", "1"],
      ["diwall.tri", "2"],
      ["autre", "3"],
    ]);
    const stockage = {
      get length() {
        return donnees.size;
      },
      key: (i: number) => [...donnees.keys()][i] ?? null,
      removeItem: (c: string) => void donnees.delete(c),
    };
    effacerPreferences(stockage);
    expect([...donnees.keys()]).toEqual(["autre"]);
    expect(() => effacerPreferences(undefined)).not.toThrow();
    const refus = { length: 1, key: () => { throw new Error("refus"); }, removeItem: () => {} };
    expect(() => effacerPreferences(refus)).not.toThrow();
  });
});
