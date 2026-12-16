import { describe, expect, it } from "vitest";
import type { Destination } from "../bindings";
import { afficherEmmener, etapesDestination, ouvrable, tonConstat } from "./emmener";
import { el } from "./fixtures.test-utils";
import { existe } from "./i18n";

const TOUTES: Destination[] = [
  "pageExtensions",
  "parametresNavigateur",
  "proprietesRaccourci",
  "dossierTelechargements",
  "applicationsDemarrage",
  "planificateurTaches",
  "applicationsInstallees",
  "services",
  "windowsUpdate",
  "parametresAntivirus",
  "pareFeu",
  "comptes",
  "proxy",
  "connexionsReseau",
  "dossierHosts",
  "certificats",
  "etapesSeulement",
];

describe("M'y emmener", () => {
  it("n'apparaît que pour un élément signalé et non reconnu", () => {
    expect(afficherEmmener(el("a", "tachePlanifiee", null, "T", "aVerifier"), false)).toBe(true);
    expect(afficherEmmener(el("a", "tachePlanifiee", null, "T", "aRetirer"), false)).toBe(true);
    expect(afficherEmmener(el("a", "tachePlanifiee", null, "T", "aVerifier"), true)).toBe(false);
    expect(afficherEmmener(el("a", "tachePlanifiee", null, "T", "ok"), false)).toBe(false);
    expect(afficherEmmener(el("a", "tachePlanifiee", null, "T", "nonEvalue"), false)).toBe(false);
  });

  it("chaque destination ouvrable a un bouton et des étapes", () => {
    for (const d of TOUTES) {
      if (ouvrable(d)) expect(existe(`emmener.${d}.bouton`), d).toBe(true);
      if (d !== "pageExtensions") expect(etapesDestination(d).length, d).toBeGreaterThan(0);
    }
    expect(ouvrable("pageExtensions")).toBe(false);
    expect(ouvrable("etapesSeulement")).toBe(false);
    expect(ouvrable("parametresNavigateur")).toBe(false);
    expect(etapesDestination("pageExtensions")).toEqual([]);
  });

  it("ton des constats", () => {
    expect(tonConstat("retire")).toBe("succes");
    expect(tonConstat("resolu")).toBe("succes");
    expect(tonConstat("toujoursPresent")).toBe("attention");
    expect(tonConstat("modifie")).toBe("neutre");
    expect(tonConstat("nonVerifiable")).toBe("neutre");
  });
});
