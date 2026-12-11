import { describe, expect, it } from "vitest";
import type { Element, RetraitDemande, VerificationRetraits } from "../bindings";
import { aSignaler, clesEtapes, demandeDe, demandesRestantes, navigateurDe } from "./retrait";

const el = (cle: string, genre: Element["genre"], parent: string | null = null): Element => ({
  cle,
  genre,
  parent,
  libelle: "x",
  attributs: {},
  attributsSuivis: [],
  verdict: "ok",
  motifs: [],
});
const d = (cle: string): RetraitDemande => ({ cle, libelle: "x", lieu: "Edge · Travail", demandeUnixMs: 1 });

describe("retrait", () => {
  it("navigateur retrouvé par les ancêtres", () => {
    const elements = [
      el("navigateur:edge", "navigateur"),
      el("profil:edge/Default", "profilNavigateur", "navigateur:edge"),
      el("navigateur:opera", "navigateur"),
      el("profil:opera/Default", "profilNavigateur", "navigateur:opera"),
    ];
    const ext = el("ext.chromium:edge/Default/abc", "extensionChromium", "profil:edge/Default");
    expect(navigateurDe(ext, elements)).toBe("edge");
    expect(navigateurDe(el("x", "extensionChromium", "profil:opera/Default"), elements)).toBeNull();
    expect(navigateurDe(el("x", "extensionChromium", "absent"), elements)).toBeNull();
    expect(navigateurDe(elements[0], elements)).toBeNull();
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
