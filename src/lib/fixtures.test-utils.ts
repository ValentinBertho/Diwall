// Petit rapport fictif partagé par les tests de `lib/`.
import type { Element, Valeur } from "../bindings";

export function el(
  cle: string,
  genre: Element["genre"],
  parent: string | null,
  libelle: string,
  verdict: Element["verdict"] = "ok",
  attributs: Record<string, Valeur> = {},
): Element {
  return { cle, genre, parent, libelle, attributs, attributsSuivis: [], verdict, motifs: [] };
}

const txt = (valeur: string): Valeur => ({ type: "texte", valeur });

export const elements: Element[] = [
  el("windows:systeme", "versionWindows", null, "Windows 10", "aVerifier", { build: txt("19045.6456") }),
  el("n:chrome", "navigateur", null, "Google Chrome", "nonEvalue"),
  el("p:anne", "profilNavigateur", "n:chrome", "Anne", "nonEvalue"),
  el("p:vide", "profilNavigateur", "n:chrome", "Vide", "nonEvalue"),
  el("e:1", "extensionChromium", "p:anne", "Zotero", "ok", { version: txt("5.0.10"), source: txt("store") }),
  el("e:2", "extensionChromium", "p:anne", "Coupons", "aVerifier", { id: txt("obmcjlpg"), version: txt("5.0.9"), source: txt("externe") }),
  el("e:3", "extensionChromium", "p:anne", "Élan", "aRetirer", { version: txt("1.2") }),
  el("n:firefox", "navigateur", null, "Firefox", "nonEvalue"),
  el("p:ff", "profilNavigateur", "n:firefox", "default", "nonEvalue"),
  el("e:4", "extensionFirefox", "p:ff", "uBlock", "nonEvalue", { version: txt("1.62.0") }),
  el("emp:run", "emplacementDemarrage", null, "HKCU\\Run", "nonEvalue"),
  el("d:1", "entreeDemarrage", "emp:run", "OneDrive", "ok", { editeur: txt("Microsoft Corporation") }),
  el("d:2", "entreeDemarrage", "emp:run", "updater", "aVerifier", { signature: txt("nonSigne") }),
  el("t:1", "tachePlanifiee", null, "Sauvegarde", "ok"),
  el("x:1", "avertissementInconnu" as Element["genre"], null, "Inconnu", "ok"),
];
