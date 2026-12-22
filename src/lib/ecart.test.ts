import { describe, expect, it } from "vitest";
import type { Changement, Ecart, Element } from "../bindings";
import { contexte, disparus, gravite, ilYa, nouveautes, phraseChangements, texteDiff } from "./ecart";

function changement(partiel: Partial<Changement> & Pick<Changement, "cle" | "nature">): Changement {
  return {
    module: "extensions",
    genre: "extensionChromium",
    parent: null,
    libelle: partiel.cle,
    verdict: "nonEvalue",
    verdictPrecedent: null,
    attributs: [],
    incertain: false,
    ...partiel,
  };
}

function ecart(changements: Changement[]): Ecart {
  return { precedentUnixMs: 0, actuelUnixMs: 1, changements, modulesNonCompares: [] };
}

describe("phrase des changements", () => {
  const dates = { precedentUnixMs: new Date(2026, 11, 12, 9).getTime(), actuelUnixMs: new Date(2026, 11, 22, 9).getTime() };
  it("répond d'abord : ce qui a été ajouté, puis modifié et disparu", () => {
    const e = { ...ecart([
      changement({ cle: "a", nature: "ajout" }),
      changement({ cle: "p", nature: "ajout", genre: "programmeInstalle" }),
      changement({ cle: "m", nature: "modification" }),
      changement({ cle: "s", nature: "suppression" }),
    ]), ...dates };
    expect(phraseChangements(e)).toBe("Ajoutés depuis le 12 décembre : 1 extension, 1 programme installé · 1 élément modifié · 1 disparu");
    expect(phraseChangements({ ...ecart([]), ...dates })).toBe("Rien d'ajouté depuis le 12 décembre");
  });
});

describe("tri des nouveautés", () => {
  it("met les plus graves en tête, puis signalés, ajouts, modifications", () => {
    const e = ecart([
      changement({ cle: "m", nature: "modification" }),
      changement({ cle: "a", nature: "ajout" }),
      changement({ cle: "s", nature: "suppression" }),
      changement({ cle: "n", nature: "nouvellementSignale", verdict: "aVerifier" }),
      changement({ cle: "r", nature: "modification", verdict: "aRetirer" }),
    ]);
    expect(nouveautes(e).map((c) => c.cle)).toEqual(["r", "n", "a", "m"]);
  });

  it("range les disparitions certaines avant les incertaines", () => {
    const e = ecart([
      changement({ cle: "b", nature: "suppression", incertain: true }),
      changement({ cle: "c", nature: "suppression" }),
      changement({ cle: "a", nature: "ajout" }),
    ]);
    expect(disparus(e).map((c) => c.cle)).toEqual(["c", "b"]);
  });

  it("donne une gravité cohérente aux verdicts", () => {
    expect(gravite("aRetirer")).toBeGreaterThan(gravite("aVerifier"));
    expect(gravite("aVerifier")).toBeGreaterThan(gravite("ok"));
    expect(gravite("ok")).toBe(gravite("nonEvalue"));
  });
});

describe("texte d'un attribut modifié", () => {
  it("détaille les permissions gagnées et perdues", () => {
    expect(
      texteDiff({
        nom: "permissions",
        avant: { type: "ensemble", valeur: ["storage"] },
        apres: { type: "ensemble", valeur: ["cookies"] },
        ajouts: ["cookies"],
        retraits: ["storage"],
      }),
    ).toBe("Permissions : + cookies ; − storage");
  });

  it("montre l'ancienne et la nouvelle valeur, traduites", () => {
    expect(
      texteDiff({
        nom: "etat",
        avant: { type: "texte", valeur: "activee" },
        apres: { type: "texte", valeur: "desactivee" },
        ajouts: [],
        retraits: [],
      }),
    ).toBe("État : Activée → Désactivée");
    expect(
      texteDiff({ nom: "version", avant: null, apres: { type: "texte", valeur: "2" }, ajouts: [], retraits: [] }),
    ).toBe("Version : Inconnu → 2");
  });
});

describe("contexte d'un changement", () => {
  const el = (cle: string, libelle: string, parent: string | null): Element => ({
    cle,
    genre: "navigateur",
    parent,
    libelle,
    attributs: {},
    attributsSuivis: [],
    verdict: "nonEvalue",
    motifs: [],
  });
  it("remonte la chaîne des parents", () => {
    const elements = [el("n", "Chrome", null), el("p", "Personne 1", "n")];
    expect(contexte(changement({ cle: "e", nature: "ajout", parent: "p" }), elements)).toBe("Chrome › Personne 1");
    expect(contexte(changement({ cle: "e", nature: "suppression", parent: "absent" }), elements)).toBe("");
  });
  it("résiste à un cycle", () => {
    const elements = [el("a", "A", "b"), el("b", "B", "a")];
    expect(contexte(changement({ cle: "e", nature: "ajout", parent: "a" }), elements).split(" › ")).toHaveLength(10);
  });
});

describe("ancienneté de la dernière analyse", () => {
  const midi = new Date(2026, 11, 10, 12).getTime();
  it("compte en jours calendaires", () => {
    expect(ilYa(new Date(2026, 11, 10, 8).getTime(), midi)).toBe("aujourd'hui");
    expect(ilYa(new Date(2026, 11, 9, 23).getTime(), midi)).toBe("hier");
    expect(ilYa(new Date(2026, 11, 1, 12).getTime(), midi)).toBe("il y a 9 jours");
  });
});
