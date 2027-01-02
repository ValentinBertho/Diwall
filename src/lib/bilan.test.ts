import { describe, expect, it } from "vitest";
import type { Element, Rapport, Valeur } from "../bindings";
import { ajoutsRecents, aSavoir, clesDuPoint, conclusion, DANGER, estProtection, lanceNonEvalue, motifPrincipal, nombreProfils, nonLus, pointsDuBilan, serviceOpaque, urgent } from "./bilan";
import { el } from "./fixtures.test-utils";
import { _catalogues } from "./i18n";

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
    expect(pointsDuBilan(l).map((p) => p.tete.cle)).toEqual(["r", "reglage:pareFeu", "z", "a"]);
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

  it("outil d'accessibilité remplacé : à régler maintenant", () => {
    const e = signale("a", "entreeDemarrage", "cmd.exe (sethc.exe)", "accessibiliteRemplacee");
    expect(conclusion(pointsDuBilan([e]), false).ton).toBe("maintenant");
  });

  it("accès à distance : en tête et urgent s'il démarre avec Windows, sans urgence s'il est seulement présent", () => {
    const outil = (cle: string, ...codes: string[]) =>
      avec(el(cle, "outilAccesDistance", null, cle, "aVerifier"), "accesDistanceDetecte", ...codes);
    const auto = outil("auto", "accesDistanceDemarrageAuto");
    const imite = signale("imite", "service", "svchost", "imitationWindows");
    const pose = outil("pose", "accesDistancePortable");
    const renomme = outil("renomme", "accesDistanceSignataire");
    expect(pointsDuBilan([pose, imite, renomme, auto]).map((p) => p.tete.cle)).toEqual(["auto", "imite", "pose", "renomme"]);
    expect([auto, imite, pose, renomme].map(urgent)).toEqual([true, true, false, false]);
    expect(conclusion(pointsDuBilan([auto]), false).ton).toBe("maintenant");
    expect(conclusion(pointsDuBilan([pose]), false).ton).toBe("sansUrgence");
    // Non signé : l'exception ne vaut pas.
    expect(urgent(outil("x", "accesDistancePortable", "accesDistanceNonSigne"))).toBe(true);
  });

  it("extension classée malveillante ou espion : à régler maintenant, une simple publicité non", () => {
    const ext = (raison: string, ...autres: string[]) =>
      avec(el(raison, "extensionChromium", null, raison, "aVerifier", { raisonSignalement: txt(raison) }), ...autres, "extRisquee");
    const l = ["publicitaire", "espion", "malveillant", "suspecte"].map((r) => ext(r));
    expect(l.map(urgent)).toEqual([false, true, true, false]);
    expect(conclusion(pointsDuBilan(l), false)).toEqual({ ton: "maintenant", n: 2, autres: 2 });
    // Devant un simple pare-feu coupé, derrière « À retirer ».
    const retirer = avec(el("r", "extensionChromium", null, "zzz", "aRetirer"), "extSignalee");
    const pareFeu = signale("pf", "reglageSysteme", "pareFeu", "pareFeuDesactive");
    expect(pointsDuBilan([pareFeu, ext("malveillant"), retirer]).map((p) => p.tete.cle)).toEqual(["r", "malveillant", "pf"]);
    // C'est ce motif qui est affiché, pas les permissions.
    expect(motifPrincipal(ext("espion", "extHorsStoreTousSites"))?.code).toBe("extRisquee");
  });

  it("chaque motif a un rang, sauf ceux qui n'alertent pas", () => {
    const INFORMATIFS = ["accesDistanceRegleEntrante", "autreAdministrateurAncien", "certificatAntivirus", "diwallLuiMeme", "lancementOpaque", "nouvelOngletParExtension"];
    const sansRang = Object.keys(_catalogues.fr.motif).filter((c) => DANGER[c] === undefined);
    expect(sansRang.sort()).toEqual(INFORMATIFS);
  });

  it("service au lancement non identifié : pas de phrase de fin sans réserve", () => {
    const s = (attributs: Record<string, Valeur> = {}, genre: Element["genre"] = "service") =>
      avec(el("s", genre, null, "s", "nonEvalue", attributs), "lancementOpaque");
    expect(serviceOpaque(s())).toBe(true);
    expect(serviceOpaque(s({ fichierPresent: { type: "inconnu" } }))).toBe(true);
    expect(serviceOpaque(s({ typeDemarrage: txt("desactive") }))).toBe(false);
    expect(serviceOpaque(s({}, "entreeDemarrage"))).toBe(false);
    expect(serviceOpaque(el("s", "service", null, "s", "nonEvalue"))).toBe(false);
  });

  it("programme signé au nom proche d'un composant de Windows : sans urgence", () => {
    expect(urgent(signale("s", "service", "service.exe", "nomProcheWindows"))).toBe(false);
  });

  it("l'outil et son fichier téléchargé : une seule ligne, une seule réponse", () => {
    const m = [{ code: "accesDistanceDetecte", source: "AnyDesk" }];
    const outil = { ...el("acces:anydesk", "outilAccesDistance", null, "AnyDesk", "aVerifier"), motifs: [...m, { code: "accesDistancePortable", source: "AnyDesk" }] };
    const fichier = { ...el("telecharge:anydesk.exe", "fichierTelecharge", null, "AnyDesk.exe", "aVerifier"), motifs: m };
    const p = pointsDuBilan([fichier, outil]);
    expect(p).toHaveLength(1);
    expect(p[0]!.tete.cle).toBe("acces:anydesk");
    expect(nombreProfils(p[0]!)).toBe(1);
    expect(clesDuPoint("telecharge:anydesk.exe", [fichier, outil])).toEqual(["telecharge:anydesk.exe", "acces:anydesk"]);
  });

  it("programmes lancés avec Windows et non évalués", () => {
    const e = (genre: Element["genre"], attributs: Record<string, Valeur> = {}) => el("x", genre, null, "x", "nonEvalue", attributs);
    for (const g of ["entreeDemarrage", "tachePlanifiee", "service"] as const) expect(lanceNonEvalue(e(g))).toBe(true);
    expect(lanceNonEvalue(e("service", { fichierPresent: { type: "booleen", valeur: true } }))).toBe(true);
    // Ne lance rien : désactivé, ou fichier disparu.
    expect(lanceNonEvalue(e("tachePlanifiee", { etat: txt("desactivee") }))).toBe(false);
    expect(lanceNonEvalue(e("service", { typeDemarrage: txt("desactive") }))).toBe(false);
    expect(lanceNonEvalue(e("entreeDemarrage", { fichierPresent: { type: "booleen", valeur: false } }))).toBe(false);
    expect(lanceNonEvalue(e("profilNavigateur"))).toBe(false);
    expect(lanceNonEvalue(el("x", "service", null, "x", "ok"))).toBe(false);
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

  it("lecture réservée à l'administrateur : nommée, sans retirer la phrase de fin", () => {
    const av = (code: string, chemin: string | null = null) => ({ code, chemin, detail: "" });
    const module = (nom: string, avertissements: object[]) => ({ module: nom, statut: { type: "partiel" }, elements: [], avertissements, dureeMs: 0 });
    const lire = (...modules: object[]) => nonLus({ modules } as unknown as Rapport);
    const exclusions = "HKLM\\SOFTWARE\\Microsoft\\Windows Defender\\Exclusions\\";
    const ordinaire = lire(
      module("demarrage", [av("tachesReservees")]),
      module("reglages", [av("accesRefuse", `${exclusions}Paths`), av("accesRefuse", `${exclusions}Processes`)]),
      module("logiciels", [av("accesRefuse", "HKLM\\SYSTEM\\X")]),
    );
    expect(ordinaire.partiels).toEqual([]);
    expect(conclusion([], ordinaire.modules.length + ordinaire.partiels.length > 0).ton).toBe("calme");
    expect(ordinaire.reserves).toEqual([
      { quoi: "taches", module: null },
      { quoi: "exclusions", module: null },
      { quoi: "module", module: "logiciels" },
    ]);
    // Une vraie panne à côté d'un refus garde la réserve ; l'un et l'autre sont dits.
    const panne = lire(module("demarrage", [av("tachesReservees"), av("registreIllisible")]), module("logiciels", [av("accesRefuse"), av("registreIllisible")]));
    expect(panne.partiels).toEqual(["demarrage", "logiciels"]);
    expect(panne.reserves).toEqual([{ quoi: "taches", module: null }]);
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
