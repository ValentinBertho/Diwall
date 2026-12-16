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
    expect(navigateurDe(ext, elements)).toEqual({ id: "edge", nom: "x", famille: "chromium", ouvrable: "edge" });
    // Opera est analysé, mais Diwall n'ouvre pas sa page des extensions.
    expect(navigateurDe(el("x", "extensionChromium", "profil:opera/Default"), elements)).toEqual({
      id: "opera",
      nom: "x",
      famille: "chromium",
      ouvrable: null,
    });
    expect(navigateurDe(el("x", "extensionChromium", "absent"), elements)).toBeNull();
    expect(navigateurDe(elements[0], elements)).toBeNull();
  });

  it("étapes par famille", () => {
    const nav = (id: string, famille: "chromium" | "firefox", ouvrable: "edge" | "firefox" | null) => ({ id, nom: id, famille, ouvrable });
    expect(clesEtapes(nav("edge", "chromium", "edge"))[0]).toBe("retrait.etapes.chromium.1");
    expect(clesEtapes(nav("firefox", "firefox", "firefox"))).toHaveLength(3);
    expect(clesEtapes(nav("firefox-store", "firefox", null))).toEqual([
      "retrait.etapes.firefox.ouvrir",
      "retrait.etapes.firefox.1",
      "retrait.etapes.firefox.2",
      "retrait.etapes.firefox.3",
    ]);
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
