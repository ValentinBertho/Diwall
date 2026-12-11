import { describe, expect, it } from "vitest";
import type { Action, Element, Valeur } from "../bindings";
import { actionsTriees, annulable, blocable, cleTitreRevue, desactivable, desactivationEleve } from "./actions";

const el = (cle: string, genre: Element["genre"], parent: string | null = null, attributs: Record<string, Valeur> = {}): Element => ({
  cle,
  genre,
  parent,
  libelle: "x",
  attributs,
  attributsSuivis: [],
  verdict: "aVerifier",
  motifs: [],
});

const action = (id: string, date: number, etat: Action["etat"]): Action => ({
  versionFormat: 1,
  id,
  dateUnixMs: date,
  etat,
  annuleeUnixMs: null,
  plan: { genre: "desactiverDemarrage", cleElement: "demarrage:run/hkcu/x", libelle: "X", operations: [] },
});

describe("actions", () => {
  it("désactivation proposée seulement là où Windows la gère", () => {
    expect(desactivable(el("demarrage:run/hkcu/outil", "entreeDemarrage"))).toBe(true);
    expect(desactivable(el("demarrage:run/hklm32/outil", "entreeDemarrage"))).toBe(true);
    expect(desactivable(el("demarrage:dossier/commun/a.lnk", "entreeDemarrage"))).toBe(true);
    expect(desactivable(el("demarrage:runonce/hkcu/outil", "entreeDemarrage"))).toBe(false);
    expect(desactivable(el("demarrage:strategie/hklm/outil", "entreeDemarrage"))).toBe(false);
    expect(desactivable(el("demarrage:run/hkcu/@", "entreeDemarrage"))).toBe(false);
    expect(desactivable(el("demarrage:taches/x", "tachePlanifiee"))).toBe(false);
    const desactivee = el("demarrage:run/hkcu/outil", "entreeDemarrage", null, { etat: { type: "texte", valeur: "desactivee" } });
    expect(desactivable(desactivee)).toBe(false);
  });

  it("élévation pour HKLM et le dossier commun", () => {
    expect(desactivationEleve(el("demarrage:run/hklm/x", "entreeDemarrage"))).toBe(true);
    expect(desactivationEleve(el("demarrage:dossier/commun/x", "entreeDemarrage"))).toBe(true);
    expect(desactivationEleve(el("demarrage:run/hkcu32/x", "entreeDemarrage"))).toBe(false);
  });

  it("blocage : Chromium seulement", () => {
    const elements = [
      el("navigateur:edge", "navigateur"),
      el("profil:edge/Default", "profilNavigateur", "navigateur:edge"),
      el("navigateur:firefox", "navigateur"),
      el("profil:firefox/x", "profilNavigateur", "navigateur:firefox"),
    ];
    expect(blocable(el("e", "extensionChromium", "profil:edge/Default"), elements)).toBe(true);
    expect(blocable(el("e", "extensionFirefox", "profil:firefox/x"), elements)).toBe(false);
  });

  it("liste et titres", () => {
    const liste = actionsTriees([action("1-0000", 1, "appliquee"), action("2-0000", 2, "annulee")]);
    expect(liste.map((a) => a.id)).toEqual(["2-0000", "1-0000"]);
    expect(annulable(liste[0])).toBe(false);
    expect(annulable(liste[1])).toBe(true);
    expect(cleTitreRevue("bloquerExtension", false)).toBe("revue.titre.blocage");
    expect(cleTitreRevue("bloquerExtension", true)).toBe("revue.titre.annulation");
  });
});
