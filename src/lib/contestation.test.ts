import { describe, expect, it } from "vitest";
import type { Element } from "../bindings";
import { contestable, libelleChamp } from "./contestation";

function element(partiel: Partial<Element>): Element {
  return {
    cle: "ext.chromium:chrome/Default/abc",
    genre: "extensionChromium",
    parent: null,
    libelle: "Ext",
    attributs: { id: { type: "texte", valeur: "abcdefghijklmnopabcdefghijklmnop" } },
    attributsSuivis: [],
    verdict: "aRetirer",
    motifs: [],
    ...partiel,
  };
}

describe("contestation", () => {
  it("verdicts signalés avec identifiant public", () => {
    expect(contestable(element({}))).toBe(true);
    expect(contestable(element({ verdict: "aVerifier" }))).toBe(true);
    expect(contestable(element({ genre: "outilAccesDistance" }))).toBe(true);
  });

  it("refus : verdict OK, genre sans identifiant public, identifiant absent", () => {
    expect(contestable(element({ verdict: "ok" }))).toBe(false);
    expect(contestable(element({ verdict: "nonEvalue" }))).toBe(false);
    expect(contestable(element({ genre: "entreeDemarrage" }))).toBe(false);
    expect(contestable(element({ attributs: {} }))).toBe(false);
  });

  it("libellés des champs", () => {
    expect(libelleChamp("identifiant")).toBe("contestation.champ.identifiant");
  });
});
