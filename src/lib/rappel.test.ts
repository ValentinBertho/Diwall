import { describe, expect, it } from "vitest";
import type { RappelVue } from "../bindings";
import { analyseDemandeeParRappel, messagesRappel } from "./rappel";

const base: RappelVue = { actif: true, frequence: "mensuelle", disponible: true, portable: false, lanceParRappel: false, avis: null };

describe("rappel mensuel", () => {
  it("rien à dire par défaut", () => {
    expect(messagesRappel(base)).toEqual([]);
  });

  it("lancement mensuel puis avis de réparation", () => {
    expect(messagesRappel({ ...base, lanceParRappel: true, avis: "deplacee" })).toEqual([
      "rappel.bandeau.mensuel",
      "rappel.avis.deplacee",
    ]);
  });

  it("analyse lancée par la tâche une seule fois", () => {
    expect(analyseDemandeeParRappel({ ...base, lanceParRappel: true }, false, false)).toBe(true);
    expect(analyseDemandeeParRappel({ ...base, lanceParRappel: true }, false, true)).toBe(false);
    expect(analyseDemandeeParRappel({ ...base, lanceParRappel: true }, true, false)).toBe(false);
    expect(analyseDemandeeParRappel(base, false, false)).toBe(false);
  });
});
