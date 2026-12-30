import { describe, expect, it } from "vitest";
import type { Element, Rapport, Valeur } from "../bindings";
import { ajoutsRecents, aSavoir, clesDuPoint, conclusion, estProtection, motifPrincipal, nonLus, pointsDuBilan } from "./bilan";
import { el } from "./fixtures.test-utils";

const txt = (valeur: string): Valeur => ({ type: "texte", valeur });
const avec = (e: Element, ...codes: string[]): Element => ({ ...e, motifs: codes.map((code) => ({ code, source: null })) });
const signale = (cle: string, genre: Element["genre"], libelle: string, code: string, attributs = {}) =>
  avec(el(cle, genre, null, libelle, "aVerifier", attributs), code);

describe("bilan", () => {
  it("le plus dangereux d'abord, pas le premier de l'alphabet", () => {
    const l = [
      signale("a", "fichierTelecharge", "abc.exe", "telechargementNonSigne"),
      signale("reglage:pareFeu", "reglageSysteme", "pareFeu", "pareFeuDesactive"),
      signale("z", "outilAccesDistance", "Zoho", "accesDistancePortable"),
      avec(el("r", "extensionChromium", null, "zzz", "aRetirer"), "extSignalee"),
    ];
    expect(pointsDuBilan(l).map((p) => p.tete.cle)).toEqual(["r", "z", "reglage:pareFeu", "a"]);
  });

  it("la raison affichée est la plus grave, pas la première relevée", () => {
    const e = avec(el("t", "outilAccesDistance", null, "TeamViewer", "aVerifier"), "accesDistanceDetecte", "accesDistancePortable");
    expect(motifPrincipal(e)?.code).toBe("accesDistancePortable");
    expect(motifPrincipal(el("x", "service", null, "x", "ok"))).toBeNull();
  });

  it("une ligne par logiciel, pas par profil ; une réponse vaut pour tous", () => {
    const ext = (cle: string, id: string, code = "extHorsStoreTousSites") => signale(cle, "extensionChromium", "Outil", code, { id: txt(id) });
    const l = [ext("p1", "aaa"), ext("p2", "aaa"), ext("p3", "bbb"), ext("p4", "aaa", "extRisquee")];
    expect(pointsDuBilan(l).map((p) => p.membres.length).sort()).toEqual([1, 1, 2]);
    expect(clesDuPoint("p2", l)).toEqual(["p1", "p2"]);
    expect(clesDuPoint("p4", l)).toEqual(["p4"]);
    expect(clesDuPoint("absent", l)).toEqual(["absent"]);
  });

  it("conclusion : calme seulement si tout a été lu", () => {
    const urgentP = pointsDuBilan([signale("a", "reglageSysteme", "x", "antivirusInactif")]);
    const banal = pointsDuBilan([signale("b", "tachePlanifiee", "x", "nonSigneDossierUtilisateur")]);
    expect(conclusion([], false).ton).toBe("calme");
    expect(conclusion([], true).ton).toBe("incomplet");
    expect(conclusion(banal, false)).toEqual({ ton: "sansUrgence", n: 1, autres: 0 });
    expect(conclusion([...urgentP, ...banal], false)).toEqual({ ton: "maintenant", n: 1, autres: 1 });
  });

  it("non lus : modules en échec, lus en partie, et protections non évaluées", () => {
    const module = (nom: string, type: string, elements: Element[] = []) => ({ module: nom, statut: { type }, elements, avertissements: [], dureeMs: 0 });
    const r = {
      modules: [module("comptes", "echec"), module("demarrage", "partiel"), module("reglages", "complet", [el("reglage:defender", "reglageSysteme", null, "defender", "nonEvalue")])],
    } as unknown as Rapport;
    const n = nonLus(r);
    expect(n.modules).toEqual(["comptes"]);
    expect(n.partiels).toEqual(["demarrage"]);
    expect(n.protections.map((e) => e.cle)).toEqual(["reglage:defender"]);
  });

  it("à savoir : ok avec un motif, sauf s'il a été reconnu", () => {
    const e = avec(el("a", "fichierTelecharge", null, "diwall.exe", "ok"), "diwallLuiMeme");
    expect(aSavoir(e, new Set())).toBe(true);
    expect(aSavoir(e, new Set(["a"]))).toBe(false);
    expect(aSavoir(el("b", "service", null, "x", "ok"), new Set())).toBe(false);
  });

  it("ajouts des 30 derniers jours, dès la première analyse", () => {
    const p = (cle: string, date: string) => el(cle, "programmeInstalle", null, cle, "ok", { dateInstallation: txt(date) });
    const l = [p("vieux", "2026-11-01"), p("ancien", "2026-12-01"), p("hier", "2026-12-21"), p("faux", "20261221"), p("futur", "2027-05-01")];
    const r = ajoutsRecents(l, Date.UTC(2026, 11, 22, 10));
    expect(r.map((x) => x.point.tete.cle)).toEqual(["hier", "ancien"]);
  });

  it("protections : jamais reconnues pour de bon", () => {
    expect(estProtection("reglage:pareFeu")).toBe(true);
    expect(estProtection("reglage:dns")).toBe(false);
  });
});
