import { describe, expect, it } from "vitest";
import { elementsDeSection, resumerSections, sectionDuGenre, sectionDuModule } from "./sections";
import { el, elements } from "./fixtures.test-utils";

describe("sections", () => {
  it("genre → section, repli « autres » pour un genre inconnu", () => {
    expect(sectionDuGenre("extensionFirefox")).toBe("extensions");
    expect(sectionDuGenre("tachePlanifiee")).toBe("demarrage");
    expect(sectionDuGenre("versionWindows")).toBe("systeme");
    expect(sectionDuGenre("outilAccesDistance")).toBe("accesDistance");
    expect(sectionDuGenre("reglageSysteme")).toBe("reglages");
    expect(sectionDuGenre("programmeInstalle")).toBe("logiciels");
    expect(sectionDuGenre("service")).toBe("logiciels");
    expect(sectionDuModule("logiciels")).toBe("logiciels");
    expect(sectionDuGenre("compteWindows")).toBe("comptes");
    expect(sectionDuGenre("reglagesNavigateur")).toBe("navigateurs");
    expect(sectionDuGenre("raccourciNavigateur")).toBe("raccourcis");
    expect(sectionDuGenre("fichierTelecharge")).toBe("telechargements");
    expect(sectionDuModule("telechargements")).toBe("telechargements");
    expect(sectionDuModule("comptes")).toBe("comptes");
    expect(sectionDuModule("reglages")).toBe("reglages");
    expect(sectionDuModule("accesDistance")).toBe("accesDistance");
    expect(sectionDuGenre("nouveauGenre" as never)).toBe("autres");
    expect(sectionDuModule("demarrage")).toBe("demarrage");
    expect(sectionDuModule("moduleFutur")).toBe("autres");
  });

  it("lignes d'une section sans les conteneurs", () => {
    expect(elementsDeSection(elements, "extensions").map((e) => e.cle)).toEqual(["e:1", "e:2", "e:3", "e:4"]);
    expect(elementsDeSection(elements, "demarrage").map((e) => e.cle)).toEqual(["d:1", "d:2", "t:1"]);
  });

  it("résumé : ordre fixe, comptes par statut, sections des modules même vides", () => {
    const r = resumerSections(elements, ["extensions", "demarrage", "versionWindows"]);
    expect(r.map((s) => s.id)).toEqual(["extensions", "demarrage", "systeme", "autres"]);
    expect(r[0]).toEqual({ id: "extensions", total: 4, attention: 2, aRetirer: 1, ok: 1, nonEvalue: 1, lancesNonEvalues: 0 });
    expect(r[1]?.attention).toBe(1);
    expect(resumerSections([], ["extensions"]).map((s) => [s.id, s.total])).toEqual([["extensions", 0]]);
    // Accès à distance entre Démarrage et Système.
    expect(resumerSections([], ["versionWindows", "accesDistance", "demarrage"]).map((s) => s.id)).toEqual([
      "demarrage",
      "accesDistance",
      "systeme",
    ]);
    // Programmes et services entre Accès à distance et Réglages.
    expect(resumerSections([], ["reglages", "logiciels", "accesDistance"]).map((s) => s.id)).toEqual([
      "accesDistance",
      "logiciels",
      "reglages",
    ]);
    // Comptes Windows entre Programmes et services et Réglages.
    expect(resumerSections([], ["reglages", "comptes", "logiciels"]).map((s) => s.id)).toEqual([
      "logiciels",
      "comptes",
      "reglages",
    ]);
  });

  it("compte à part les programmes lancés avec Windows et non évalués", () => {
    const l = [el("a", "service", null, "A", "ok"), el("b", "service", null, "B", "nonEvalue")];
    const r = resumerSections(l, ["logiciels"]);
    expect(r[0]).toMatchObject({ id: "logiciels", ok: 1, nonEvalue: 1, lancesNonEvalues: 1 });
  });
});
