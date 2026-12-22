import { describe, expect, it } from "vitest";
import { compteVerdicts, localisation } from "./rapport";
import { el, elements } from "./fixtures.test-utils";

describe("rapport", () => {
  it("comptes par verdict sans les conteneurs (même un profil vide)", () => {
    expect(compteVerdicts(elements)).toEqual({ aRetirer: 1, aVerifier: 3, ok: 4, nonEvalue: 1 });
  });

  it("localisation lisible, vide pour une racine", () => {
    expect(localisation(elements.find((e) => e.cle === "e:1")!, elements)).toBe("Google Chrome · Anne");
    expect(localisation(elements[0]!, elements)).toBe("");
  });

  it("localisation : parent absent ou cycle sans boucle infinie", () => {
    const cycle = [el("a", "extensionChromium", "b", "A"), el("b", "profilNavigateur", "a", "B")];
    expect(localisation(cycle[0]!, cycle).split(" · ").length).toBeLessThanOrEqual(10);
    expect(localisation(el("x", "extensionChromium", "inconnu", "X"), elements)).toBe("");
  });
});
