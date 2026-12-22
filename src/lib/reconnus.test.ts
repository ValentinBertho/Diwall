import { describe, expect, it } from "vitest";
import type { ReconnuVue } from "../bindings";
import { classeEtat, filtrer, libelleReconnu, sectionReconnu } from "./reconnus";

const r = (cle: string, extra: Partial<ReconnuVue> = {}): ReconnuVue => ({
  cle,
  libelle: null,
  genre: null,
  dateUnixMs: 0,
  note: null,
  etat: "enVigueur",
  rappelLeUnixMs: null,
  ...extra,
});

describe("éléments reconnus", () => {
  it("libellé : réglage traduit, libellé gardé, sinon la clé", () => {
    expect(libelleReconnu(r("reglage:proxy", { libelle: "proxy", genre: "reglageSysteme" }))).toBe("Serveur proxy");
    expect(libelleReconnu(r("tache:x", { libelle: "Sauvegarde" }))).toBe("Sauvegarde");
    expect(libelleReconnu(r("tache:x"))).toBe("tache:x");
  });

  it("section d'origine", () => {
    expect(sectionReconnu(r("a", { genre: "tachePlanifiee" }))).toBe("Démarrage");
    expect(sectionReconnu(r("a"))).toBe("");
  });

  it("filtre sur libellé, section et note", () => {
    const liste = [r("a", { libelle: "AnyDesk", genre: "outilAccesDistance" }), r("b", { libelle: "Zoom", note: "pour la box" })];
    expect(filtrer(liste, "")).toHaveLength(2);
    expect(filtrer(liste, "any").map((x) => x.cle)).toEqual(["a"]);
    expect(filtrer(liste, "BOX").map((x) => x.cle)).toEqual(["b"]);
    expect(filtrer(liste, "accès").map((x) => x.cle)).toEqual(["a"]);
  });

  it("classe d'état", () => {
    expect(classeEtat("modifie")).toBe("statut-aVerifier");
    expect(classeEtat("enVigueur")).toBe("statut-ok");
    expect(classeEtat("absent")).toBe("statut-nonEvalue");
  });
});
