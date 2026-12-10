import { describe, expect, it } from "vitest";
import type { Element } from "../bindings";
import { enfants, nombreDescendants, texteValeur } from "./elements";

function el(cle: string, libelle: string, parent: string | null = null): Element {
  return { cle, genre: "navigateur", parent, libelle, attributs: {}, attributsSuivis: [], verdict: "nonEvalue", motifs: [] };
}

describe("elements", () => {
  const liste = [el("n:b", "Edge"), el("n:a", "chrome"), el("p:1", "Perso", "n:a"), el("e:1", "Ext", "p:1")];

  it("arbre trié par libellé, insensible à la casse", () => {
    expect(enfants(liste, null).map((e) => e.libelle)).toEqual(["chrome", "Edge"]);
    expect(enfants(liste, "n:a").map((e) => e.cle)).toEqual(["p:1"]);
    expect(nombreDescendants(liste, "n:a")).toBe(2);
  });

  it("valeurs", () => {
    expect(texteValeur({ type: "booleen", valeur: true })).toBe("Oui");
    expect(texteValeur({ type: "ensemble", valeur: [] })).toBe("Aucune");
    expect(texteValeur({ type: "ensemble", valeur: ["a", "b"] })).toBe("a, b");
    expect(texteValeur({ type: "inconnu" })).toBe("Inconnu");
  });
});
