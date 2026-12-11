import { describe, expect, it } from "vitest";
import type { Element, RetraitDemande, VerificationRetraits } from "../bindings";
import { aSignaler, clesEtapes, demandeDe, demandesRestantes, navigateurDe } from "./retrait";

const el = (cle: string, genre: Element["genre"]): Element => ({
  cle,
  genre,
  parent: null,
  libelle: "x",
  attributs: {},
  attributsSuivis: [],
  verdict: "ok",
  motifs: [],
});
const d = (cle: string): RetraitDemande => ({ cle, libelle: "x", lieu: "Edge · Travail", demandeUnixMs: 1 });

describe("retrait", () => {
  it("navigateur déduit de la clé", () => {
    expect(navigateurDe(el("ext.chromium:edge/Default/abc", "extensionChromium"))).toBe("edge");
    expect(navigateurDe(el("ext.chromium:brave/Default/abc", "extensionChromium"))).toBe("brave");
    expect(navigateurDe(el("ext.firefox:firefox/p/u@b", "extensionFirefox"))).toBe("firefox");
    expect(navigateurDe(el("ext.chromium:inconnu/x/y", "extensionChromium"))).toBeNull();
    expect(navigateurDe(el("navigateur:chrome", "navigateur"))).toBeNull();
  });

  it("étapes par famille", () => {
    expect(clesEtapes("edge")[0]).toBe("retrait.etapes.chromium.1");
    expect(clesEtapes("firefox")).toHaveLength(3);
  });

  it("demandes en attente et vérification", () => {
    const demandes = [d("a"), d("b")];
    expect(demandeDe("b", demandes)?.cle).toBe("b");
    expect(demandeDe("c", demandes)).toBeNull();
    const v: VerificationRetraits = { retirees: [d("a")], toujoursPresentes: [d("b")], nonVerifiees: [] };
    expect(aSignaler(v)).toBe(true);
    expect(aSignaler({ retirees: [], toujoursPresentes: [], nonVerifiees: [d("a")] })).toBe(false);
    expect(aSignaler(null)).toBe(false);
    expect(demandesRestantes(demandes, v).map((x) => x.cle)).toEqual(["b"]);
    expect(demandesRestantes(demandes, null)).toHaveLength(2);
  });
});
