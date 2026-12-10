import { describe, expect, it } from "vitest";
import type { Element } from "../bindings";
import {
  compteVerdicts,
  FILTRE_VIDE,
  lignesInventaire,
  localisation,
  origines,
  pointsAExaminer,
  rubriques,
} from "./rapport";

function el(cle: string, genre: Element["genre"], parent: string | null, libelle: string, verdict: Element["verdict"] = "ok", id?: string): Element {
  return {
    cle,
    genre,
    parent,
    libelle,
    attributs: id ? { id: { type: "texte", valeur: id } } : {},
    attributsSuivis: [],
    verdict,
    motifs: [],
  };
}

const elements: Element[] = [
  el("windows:systeme", "versionWindows", null, "Windows 10", "aVerifier"),
  el("n:chrome", "navigateur", null, "Google Chrome", "nonEvalue"),
  el("p:anne", "profilNavigateur", "n:chrome", "Anne", "nonEvalue"),
  el("p:vide", "profilNavigateur", "n:chrome", "Vide", "nonEvalue"),
  el("e:1", "extensionChromium", "p:anne", "Zotero"),
  el("e:2", "extensionChromium", "p:anne", "Coupons", "aVerifier", "obmcjlpg"),
  el("e:3", "extensionChromium", "p:anne", "Élan", "aRetirer"),
  el("n:firefox", "navigateur", null, "Firefox", "nonEvalue"),
  el("p:ff", "profilNavigateur", "n:firefox", "default", "nonEvalue"),
  el("e:4", "extensionFirefox", "p:ff", "uBlock", "nonEvalue"),
];

describe("rapport", () => {
  it("points à examiner : les plus graves en tête, puis par libellé", () => {
    expect(pointsAExaminer(elements).map((e) => e.cle)).toEqual(["e:3", "e:2", "windows:systeme"]);
  });

  it("comptes par verdict sans les conteneurs (même un profil vide)", () => {
    expect(compteVerdicts(elements)).toEqual({ aRetirer: 1, aVerifier: 2, ok: 1, nonEvalue: 1 });
  });

  it("localisation lisible, vide pour une racine", () => {
    expect(localisation(elements[4]!, elements)).toBe("Google Chrome · Anne");
    expect(localisation(elements[0]!, elements)).toBe("");
  });

  it("localisation : parent absent ou cycle sans boucle infinie", () => {
    const cycle = [el("a", "extensionChromium", "b", "A"), el("b", "profilNavigateur", "a", "B")];
    expect(localisation(cycle[0]!, cycle).split(" · ").length).toBeLessThanOrEqual(10);
    expect(localisation(el("x", "extensionChromium", "inconnu", "X"), elements)).toBe("");
  });

  it("inventaire : lignes sans conteneurs, triées par gravité", () => {
    expect(lignesInventaire(elements, FILTRE_VIDE).map((e) => e.cle)).toEqual(["e:3", "e:2", "windows:systeme", "e:4", "e:1"]);
  });

  it("inventaire : filtres rubrique, origine et texte (accents et identifiant)", () => {
    const f = (x: Partial<typeof FILTRE_VIDE>) => lignesInventaire(elements, { ...FILTRE_VIDE, ...x }).map((e) => e.cle);
    expect(f({ rubrique: "extension" })).toEqual(["e:3", "e:2", "e:4", "e:1"]);
    expect(f({ rubrique: "versionWindows" })).toEqual(["windows:systeme"]);
    expect(f({ origine: "n:firefox" })).toEqual(["e:4"]);
    expect(f({ origine: "p:anne" })).toEqual(["e:3", "e:2", "e:1"]);
    expect(f({ texte: "elan" })).toEqual(["e:3"]);
    expect(f({ texte: "OBMC" })).toEqual(["e:2"]);
    expect(f({ texte: "anne" })).toEqual(["e:3", "e:2", "e:1"]);
  });

  it("rubriques et origines", () => {
    expect(rubriques(elements)).toEqual(["versionWindows", "extension"]);
    expect(origines(elements).map((o) => [o.libelle, o.profondeur])).toEqual([
      ["Firefox", 0],
      ["default", 1],
      ["Google Chrome", 0],
      ["Anne", 1],
      ["Vide", 1],
    ]);
  });
});
