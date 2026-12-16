import { describe, expect, it } from "vitest";
import { choixConservation, optionsReference } from "./references";

describe("référence de comparaison", () => {
  const analyses = [
    { dateUnixMs: 5000, epingle: null },
    { dateUnixMs: 4000, epingle: null },
    { dateUnixMs: 3000, epingle: null },
    { dateUnixMs: 1000, epingle: "après réinstallation" },
  ];

  it("exclut l'analyse affichée, épinglées d'abord, précédente signalée", () => {
    const o = optionsReference(analyses, 5000);
    expect(o.map((x) => x.date)).toEqual([1000, 4000, 3000]);
    expect(o[0].libelle).toContain("après réinstallation");
    expect(o[1].libelle).toMatch(/^Analyse précédente/);
    expect(o[2].libelle).not.toMatch(/précédente/);
  });

  it("aucune option sans analyse antérieure", () => {
    expect(optionsReference(analyses, 500)).toEqual([]);
  });

  it("choix de conservation avec la valeur actuelle", () => {
    expect(choixConservation(24)).toEqual([10, 24, 50, 100]);
    expect(choixConservation(30)).toEqual([10, 24, 30, 50, 100]);
  });
});
