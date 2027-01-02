import { describe, expect, it } from "vitest";
import type { Element } from "../bindings";
import { afficherVerdict, attributsOrdonnes, demandeConfirmation, enfants, motifsAffiches, nombreDescendants, nomConteneur, resume, texteMotif, texteValeur } from "./elements";

function el(cle: string, libelle: string, parent: string | null = null): Element {
  return { cle, genre: "navigateur", parent, libelle, attributs: {}, attributsSuivis: [], verdict: "nonEvalue", motifs: [] };
}

describe("elements", () => {
  const liste = [el("n:b", "Edge"), el("n:a", "chrome"), el("p:1", "Perso", "n:a"), el("e:1", "Ext", "p:1")];

  it("arbre trié par libellé, insensible à la casse", () => {
    expect(enfants(liste, null).map((e) => e.libelle)).toEqual(["chrome", "Edge"]);
    expect(enfants(liste, "n:a").map((e) => e.cle)).toEqual(["p:1"]);
    expect(nombreDescendants(liste, "n:a")).toBe(2);
  });

  it("valeurs", () => {
    expect(texteValeur({ type: "booleen", valeur: true })).toBe("Oui");
    expect(texteValeur({ type: "ensemble", valeur: [] })).toBe("—");
    expect(texteValeur({ type: "ensemble", valeur: ["a", "b"] })).toBe("a, b");
    expect(texteValeur({ type: "inconnu" })).toBe("Inconnu");
  });

  it("valeurs codées traduites, texte libre inchangé", () => {
    expect(texteValeur({ type: "texte", valeur: "desactivee" }, "etat")).toBe("Désactivée");
    expect(texteValeur({ type: "texte", valeur: "modeDeveloppeur" }, "source")).toBe("Mode développeur");
    expect(texteValeur({ type: "texte", valeur: "desactivee" }, "version")).toBe("desactivee");
    expect(texteValeur({ type: "ensemble", valeur: ["ouvertureSession", "autre"] }, "declencheurs")).toBe(
      "Ouverture de session, autre",
    );
  });

  it("motifs traduits avec leur source", () => {
    expect(texteMotif({ code: "scriptInterprete", source: "powershell.exe" })).toBe(
      "Lance un script, une technique fréquente des logiciels malveillants (powershell.exe)",
    );
    // Un numéro de révision interne ne s'affiche pas.
    expect(texteMotif({ code: "supportExpire", source: "cycleDeVie:2026-12-22" })).not.toContain("cycleDeVie");
    expect(texteMotif({ code: "inconnu.x", source: null })).toBe("inconnu.x");
  });

  it("raison donnée par la liste publique", () => {
    const ext = (raison?: string, code = "extRisquee"): Element => ({
      ...el("ext", "Bons plans"),
      genre: "extensionChromium",
      verdict: "aVerifier",
      attributs: raison ? { raisonSignalement: { type: "texte", valeur: raison } } : {},
      motifs: [{ code, source: "Malicious Extension Sentry" }],
    });
    const texte = (e: Element) => motifsAffiches(e)[0].texte;
    expect(texte(ext("espion"))).toBe("Classée logiciel espion par Malicious Extension Sentry");
    expect(texte(ext("publicitaire"))).toBe("Classée logiciel publicitaire par Malicious Extension Sentry");
    expect(motifsAffiches(ext("espion"))[0].etapes.length).toBeGreaterThan(0);
    // Classée espion : aucune étape ne propose de la garder.
    expect(motifsAffiches(ext("espion"))[0].etapes).toEqual(["Retirez-la depuis la page des extensions du navigateur"]);
    expect(motifsAffiches(ext("publicitaire"))[0].etapes).toHaveLength(2);
    // Sans raison, ou raison d'une version future : la phrase générale.
    expect(texte(ext())).toContain("signalée comme risquée");
    expect(texte(ext("future"))).toBe(texte(ext()));
    // Ne plus signaler demande une confirmation pour les deux plus graves.
    expect(["malveillant", "espion", "publicitaire", "suspecte", "future"].map((r) => demandeConfirmation(ext(r)))).toEqual([true, true, false, false, false]);
    expect(demandeConfirmation(ext("espion", "extSansRaison"))).toBe(false);
  });

  it("emplacements du registre nommés par ce qu'ils font", () => {
    const c = (nature: string): Element => ({ ...el("e", "HKLM\\X"), genre: "emplacementDemarrage", attributs: { nature: { type: "texte", valeur: nature } } });
    expect(["registre", "winlogon", "ifeo", "appinit", "dossier"].map((n) => nomConteneur(c(n)))).toEqual([
      "Liste de démarrage de Windows",
      "Lancé à l'ouverture de session",
      "Lancé à la place d'un autre",
      "Chargé dans les autres programmes",
      "HKLM\\X",
    ]);
  });

  it("conteneurs du démarrage sans verdict propre", () => {
    expect(afficherVerdict({ ...el("emplacement:taches", "Tâches"), genre: "emplacementDemarrage" })).toBe(false);
    expect(afficherVerdict({ ...el("tache:a", "A"), genre: "tachePlanifiee" })).toBe(true);
  });

  it("pas de verdict « non évalué » sur un conteneur", () => {
    expect(afficherVerdict(el("n:x", "X"))).toBe(false);
    expect(afficherVerdict({ ...el("e:x", "X"), genre: "extensionChromium" })).toBe(true);
    expect(afficherVerdict({ ...el("n:x", "X"), verdict: "aVerifier" })).toBe(true);
  });

  it("attributs suivis en premier", () => {
    const e = { ...el("e:x", "X"), attributs: { a: { type: "inconnu" as const }, z: { type: "inconnu" as const } }, attributsSuivis: ["z"] };
    expect(attributsOrdonnes(e).map(([n]) => n)).toEqual(["z", "a"]);
  });

  it("résumé par genre", () => {
    expect(resume(liste)).toBe("4 navigateurs");
  });

  it("résumé : extensions Chromium et Firefox comptées ensemble", () => {
    const ext = (cle: string, genre: Element["genre"]): Element => ({ ...el(cle, cle), genre });
    const l = [
      { ...el("p:1", "P"), genre: "profilNavigateur" as const },
      ext("e:1", "extensionChromium"),
      ext("e:2", "extensionFirefox"),
      ext("e:3", "extensionFirefox"),
    ];
    expect(resume(l)).toBe("1 profil · 3 extensions");
    expect(texteValeur({ type: "texte", valeur: "absente" }, "signature")).toBe("Non signée");
  });

  it("motifs traduits avec leurs étapes", () => {
    const e: Element = {
      ...el("windows:systeme", "Windows 10 22H2"),
      genre: "versionWindows",
      motifs: [{ code: "esuAVerifier", source: null }, { code: "inconnuXyz", source: null }],
    };
    const [esu, brut] = motifsAffiches(e);
    expect(esu.texte).toContain("ESU");
    expect(esu.etapes).toHaveLength(4);
    expect(brut).toEqual({ texte: "inconnuXyz", etapes: [] });
    expect(texteValeur({ type: "texte", valeur: "Core" }, "edition")).toBe("Famille");
  });
});
