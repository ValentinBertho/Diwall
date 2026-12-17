import { describe, expect, it } from "vitest";
import { elementsDeSection } from "./sections";
import { basculerTri, colonnes, filtrer, FILTRE_VIDE, origines, raisonCourte, texteAttribut, trier, TRI_DEFAUT, type Filtre } from "./tableau";
import { el, elements } from "./fixtures.test-utils";

const ext = elementsDeSection(elements, "extensions");
const cols = colonnes("extensions");
const cles = (l: { cle: string }[]) => l.map((e) => e.cle);

describe("tableau", () => {
  it("vue d'ensemble : nom avec la raison et l'emplacement en légende, statut à droite", () => {
    const apercu = colonnes("apercu");
    expect(apercu.map((c) => c.id)).toEqual(["nom", "categorie", "statut"]);
    const coupons = { ...elements.find((e) => e.cle === "e:2")!, motifs: [{ code: "nonSigneDossierUtilisateur", source: null }] };
    const legende = apercu[0]!.legende!(coupons, elements);
    expect(legende.startsWith(raisonCourte(coupons))).toBe(true);
    expect(legende.endsWith("Google Chrome · Anne")).toBe(true);
    // Sans motif, seule la localisation reste, sans séparateur orphelin.
    const zotero = elements.find((e) => e.cle === "e:1")!;
    expect(raisonCourte(zotero)).toBe("");
    expect(apercu[0]!.legende!(zotero, elements)).toBe("Google Chrome · Anne");
  });

  it("extensions : navigateur et profil en légende du nom, plus de colonne dédiée", () => {
    expect(cols.map((c) => c.id)).toEqual(["statut", "nom", "source", "version"]);
    const zotero = elements.find((e) => e.cle === "e:1")!;
    expect(cols[1]!.legende!(zotero, elements)).toBe("Google Chrome · Anne");
  });

  it("tri par défaut : gravité décroissante, « non évalué » après « OK », puis nom", () => {
    expect(cles(trier(ext, cols, TRI_DEFAUT, elements))).toEqual(["e:3", "e:2", "e:1", "e:4"]);
  });

  it("tri par nom (accents ignorés) et par version (ordre numérique)", () => {
    expect(cles(trier(ext, cols, { colonne: "nom", sens: "asc" }, elements))).toEqual(["e:2", "e:3", "e:4", "e:1"]);
    expect(cles(trier(ext, cols, { colonne: "version", sens: "asc" }, elements))).toEqual(["e:3", "e:4", "e:2", "e:1"]);
    expect(cles(trier(ext, cols, { colonne: "version", sens: "desc" }, elements))).toEqual(["e:1", "e:2", "e:4", "e:3"]);
  });

  it("bascule du tri : même colonne inverse, statut décroissant d'abord", () => {
    expect(basculerTri({ colonne: "nom", sens: "asc" }, "nom")).toEqual({ colonne: "nom", sens: "desc" });
    expect(basculerTri({ colonne: "nom", sens: "asc" }, "statut")).toEqual({ colonne: "statut", sens: "desc" });
    expect(basculerTri(TRI_DEFAUT, "version")).toEqual({ colonne: "version", sens: "asc" });
  });

  it("filtres : statut, emplacement, texte (accents, casse, identifiant, colonnes)", () => {
    const f = (x: Partial<Filtre>) => cles(filtrer(ext, { ...FILTRE_VIDE, ...x }, cols, elements));
    expect(f({ statut: "attention" })).toEqual(["e:2", "e:3"]);
    expect(f({ statut: "nonEvalue" })).toEqual(["e:4"]);
    expect(f({ origine: "n:firefox" })).toEqual(["e:4"]);
    expect(f({ origine: "p:anne", statut: "ok" })).toEqual(["e:1"]);
    expect(f({ texte: "elan" })).toEqual(["e:3"]);
    expect(f({ texte: "OBMC" })).toEqual(["e:2"]);
    expect(f({ texte: "boutique" })).toEqual(["e:1"]);
  });

  it("emplacements proposés : chemins complets, dans l'ordre alphabétique", () => {
    expect(origines(ext, elements).map((o) => [o.libelle, o.profondeur])).toEqual([
      ["Firefox", 0],
      ["Firefox · default", 1],
      ["Google Chrome", 0],
      ["Google Chrome · Anne", 1],
    ]);
  });

  it("colonnes du démarrage : éditeur vérifié, sinon état de la signature", () => {
    const editeur = colonnes("demarrage").find((c) => c.id === "editeur")!;
    const d = elementsDeSection(elements, "demarrage");
    expect(d.map((e) => editeur.valeur(e, elements))).toEqual(["Microsoft Corporation", "Non signé", ""]);
  });

  it("colonnes des programmes et services : éditeur déclaré du programme, éditeur vérifié du service", () => {
    const editeur = colonnes("logiciels").find((c) => c.id === "editeur")!;
    const programme = el("programme:hklm64/a", "programmeInstalle", null, "Lecteur", "nonEvalue", {
      editeurDeclare: { type: "texte", valeur: "Éditeur SA" },
    });
    const signe = el("service:a", "service", null, "Agent", "ok", {
      editeur: { type: "texte", valeur: "Éditeur SA" },
      editeurDeclare: { type: "texte", valeur: "Autre" },
    });
    // Service non signé : l'éditeur déclaré par le fichier n'est pas affiché.
    const nonSigne = el("service:b", "service", null, "B", "aVerifier", {
      signature: { type: "texte", valeur: "nonSigne" },
      editeurDeclare: { type: "texte", valeur: "Prétendu" },
    });
    const l = [programme, signe, nonSigne];
    expect(l.map((e) => editeur.valeur(e, l))).toEqual(["Éditeur SA", "Éditeur SA", "Non signé"]);
  });

  it("colonnes des comptes : administrateur, actif, origine traduite", () => {
    const c = el("compte:500", "compteWindows", null, "Administrateur", "aVerifier", {
      administrateur: { type: "booleen", valeur: true },
      compteActif: { type: "booleen", valeur: false },
      origine: { type: "texte", valeur: "local" },
    });
    expect(colonnes("comptes").map((col) => col.valeur(c, [c]))).toEqual([
      "À vérifier",
      "Administrateur",
      "Oui",
      "Non",
      "Compte local",
    ]);
  });

  it("colonnes des réglages de navigateur : navigateur parent, valeurs codées traduites", () => {
    const nav = el("navigateur:chrome", "navigateur", null, "Chrome", "nonEvalue", {});
    const profil = el("profil:chrome/Default", "profilNavigateur", "navigateur:chrome", "Personne 1", "nonEvalue", {});
    const r = el("navigation:chrome/Default", "reglagesNavigateur", "profil:chrome/Default", "Personne 1", "ok", {
      pageAccueil: { type: "texte", valeur: "nouvelOnglet" },
      moteurRecherche: { type: "texte", valeur: "Qwant (www.qwant.com)" },
    });
    const l = [nav, profil, r];
    expect(colonnes("navigateurs").map((c) => c.valeur(r, l))).toEqual([
      "OK",
      "Personne 1",
      "Chrome",
      "Page Nouvel onglet",
      "Qwant (www.qwant.com)",
    ]);
  });

  it("colonnes des raccourcis et des téléchargements", () => {
    const r = el("raccourci:bureau/chrome.lnk", "raccourciNavigateur", null, "Chrome", "aVerifier", {
      emplacementRaccourci: { type: "texte", valeur: "bureau" },
      arguments: { type: "texte", valeur: "https://pub.exemple/" },
    });
    expect(colonnes("raccourcis").map((c) => c.valeur(r, [r]))).toEqual(["À vérifier", "Chrome", "Bureau", "", "https://pub.exemple/"]);
    const f = el("telecharge:a.exe", "fichierTelecharge", null, "a.exe", "aVerifier", {
      signature: { type: "texte", valeur: "nonSigne" },
      dateFichier: { type: "texte", valeur: "2026-12-16" },
    });
    expect(colonnes("telechargements").map((c) => c.valeur(f, [f]))).toEqual(["À vérifier", "a.exe", "Non signé", "2026-12-16"]);
  });

  it("attribut absent ou inconnu : chaîne vide", () => {
    expect(texteAttribut(elements[0]!, "absent")).toBe("");
    expect(texteAttribut({ ...elements[0]!, attributs: { x: { type: "inconnu" } } }, "x")).toBe("");
  });
});
