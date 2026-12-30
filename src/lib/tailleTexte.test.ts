import { describe, expect, it } from "vitest";
import { TAILLES, tailleAuClavier, voisine } from "./tailleTexte";

const touche = (key: string, plus = {}) => ({ key, ctrlKey: true, altKey: false, metaKey: false, ...plus });

describe("taille du texte", () => {
  it("va jusqu'à 200 % et s'arrête aux extrémités", () => {
    expect(TAILLES.at(-1)?.pourcent).toBe(200);
    expect(voisine("normale", 1)).toBe("grande");
    expect(voisine("normale", -1)).toBe("normale");
    expect(voisine("maximale", 1)).toBe("maximale");
  });

  it("suit les raccourcis des navigateurs, claviers français et anglais", () => {
    expect(tailleAuClavier(touche("+"), "grande")).toBe("tresGrande");
    expect(tailleAuClavier(touche("="), "grande")).toBe("tresGrande");
    expect(tailleAuClavier(touche("-"), "grande")).toBe("normale");
    expect(tailleAuClavier(touche("0"), "maximale")).toBe("normale");
    expect(tailleAuClavier(touche("à"), "maximale")).toBe("normale");
  });

  it("ignore les autres touches et AltGr", () => {
    expect(tailleAuClavier(touche("a"), "normale")).toBeNull();
    expect(tailleAuClavier(touche("+", { ctrlKey: false }), "normale")).toBeNull();
    expect(tailleAuClavier(touche("=", { altKey: true }), "normale")).toBeNull();
  });
});
