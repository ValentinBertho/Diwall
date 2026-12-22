import { describe, expect, it } from "vitest";
import type { Element, RapportExport } from "../bindings";
import { el } from "./fixtures.test-utils";
import { MARQUEUR, echapperHtml, elementsDuRapport, rendreRapportHtml } from "./exportRapport";

function rapport(elements: Element[], extra: Partial<RapportExport> = {}): RapportExport {
  return {
    schema: "diwall.rapport",
    schemaVersion: 1,
    genereLeUnixMs: 1_765_360_800_000,
    application: { nom: "Diwall", version: "0.1.2" },
    langue: "fr",
    masquage: { actif: true, categories: ["utilisateur"] },
    poste: { id: "0123456789abcdef", nom: null, libelle: null },
    base: { revision: 7, publieLe: "2026-12-01", origine: "embarquee" },
    resume: { aVerifier: 1, aRetirer: 1, nonEvalue: 0, changements: 0, modulesEnEchec: 0 },
    analyse: {
      versionFormat: 1,
      debutUnixMs: 1_765_360_800_000,
      dureeMs: 1200,
      modules: [{ module: "extensions", statut: { type: "complet" }, elements, avertissements: [], dureeMs: 10 }],
    },
    comparaison: null,
    acceptes: [],
    ...extra,
  } as RapportExport;
}

const hostile = '<script>alert("x")</script><img src=x onerror=1>';

describe("page du rapport", () => {
  const elements = [
    el("n:chrome", "navigateur", null, "Google Chrome", "nonEvalue"),
    el("p:anne", "profilNavigateur", "n:chrome", "‹profil 1›", "nonEvalue"),
    el("e:1", "extensionChromium", "p:anne", hostile, "aRetirer"),
    el("e:2", "extensionChromium", "p:anne", "Coupons", "aVerifier"),
    el("e:3", "extensionChromium", "p:anne", "Zotero", "ok"),
    el("r:1", "reglageSysteme", null, "proxy", "aVerifier"),
  ];

  it("ne contient aucun script, une CSP et un seul marqueur", () => {
    const page = rendreRapportHtml(rapport(elements));
    expect(page.toLowerCase()).not.toContain("<script");
    expect(page.startsWith("<!doctype html>")).toBe(true);
    expect(page).toContain("Content-Security-Policy");
    expect(page.split(MARQUEUR).length).toBe(2);
  });

  it("échappe les textes venant de l'analyse", () => {
    const page = rendreRapportHtml(rapport(elements));
    expect(page).not.toContain("<img");
    expect(page).toContain(echapperHtml(hostile));
    expect(page).toContain("Google Chrome · ‹profil 1›");
  });

  it("traduit les réglages et affiche le poste masqué par son identifiant court", () => {
    const page = rendreRapportHtml(rapport(elements));
    expect(page).toContain("Serveur proxy");
    expect(page).toContain("PC 01234567");
    expect(page).toContain("Masqués");
  });

  it("exclut conteneurs, éléments OK et éléments reconnus", () => {
    const r = rapport(elements, { acceptes: [{ cle: "e:2", empreinte: "x", dateUnixMs: 0, note: "pour la <box>" }] });
    expect(elementsDuRapport(r).map((e) => e.cle)).toEqual(["e:1", "r:1"]);
    const page = rendreRapportHtml(r);
    expect(page).toContain('Éléments reconnus <span class="nb">1</span>');
    expect(page).toContain("pour la &lt;box&gt;");
  });

  it("liste les changements quand une comparaison existe", () => {
    const r = rapport(elements, {
      comparaison: {
        referenceUnixMs: 1_765_000_000_000,
        epinglee: null,
        ecart: {
          precedentUnixMs: 1_765_000_000_000,
          actuelUnixMs: 1_765_360_800_000,
          modulesNonCompares: [],
          changements: [
            { module: "extensions", cle: "e:2", genre: "extensionChromium", parent: "p:anne", libelle: "Coupons", nature: "ajout", verdict: "aVerifier", verdictPrecedent: null, attributs: [], incertain: false },
          ],
        },
      },
    });
    const page = rendreRapportHtml(r);
    expect(page).toContain('Changements <span class="nb">1</span>');
    expect(page).toContain("· Nouveau");
    expect(page).not.toContain("Première analyse");
  });

  it("ouvre sur une phrase de bilan et range les non évalués à part avec leur raison", () => {
    const avecNonEvalue = [...elements, el("t:1", "tachePlanifiee", null, "Tâche inconnue", "nonEvalue")];
    const r = rapport(avecNonEvalue, { resume: { aVerifier: 2, aRetirer: 1, nonEvalue: 1, changements: 0, modulesEnEchec: 0 } });
    const page = rendreRapportHtml(r);
    expect(page).toContain("<strong>1 élément à retirer et 2 à vérifier.</strong>");
    expect(page).toContain(echapperHtml("1 élément n'a pas pu être évalué."));
    expect(page).toContain('Non évalués <span class="nb">1</span>');
    expect(page).toContain("Raison non précisée");
    // L'élément non évalué n'apparaît pas parmi les cartes à examiner.
    expect(page.split('<article class="carte">').length - 1).toBe(3);
  });

  it("s'adresse au proche et lui prépare une réponse numérotée comme les cartes", () => {
    const page = rendreRapportHtml(rapport(elements));
    expect(page).toContain("On vous demande votre avis sur ce PC");
    const reponse = /<pre class="reponse">([^]*?)<\/pre>/.exec(page)?.[1] ?? "";
    expect(reponse.split("\n")).toHaveLength(4);
    expect(reponse).toContain(`1. ${echapperHtml(hostile)} : garder / retirer`);
    expect(page).toContain(`<h4>1. ${echapperHtml(hostile)}</h4>`);
    // Boutons de Diwall : absents de cette page, donc jamais cités.
    expect(page).not.toMatch(/Je ne le reconnais pas|Je l&#39;utilise/);
    expect(rendreRapportHtml(rapport([elements[4]!]))).not.toContain('class="reponse"');
  });

  it("joint une annexe par partie avec l'état de la lecture, sans durée", () => {
    const page = rendreRapportHtml(rapport(elements));
    expect(page).toContain(echapperHtml("Annexe · déroulement de l'analyse"));
    expect(page).toContain("Extensions de navigateur");
    expect(page).toContain("Complète");
    expect(page).not.toContain("10 ms");
  });
});
