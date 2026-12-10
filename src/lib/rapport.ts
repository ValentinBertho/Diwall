// Lecture du rapport : conteneurs, ascendance, localisation lisible,
// comptes par verdict. Générique sur les genres.
import type { Element, Verdict } from "../bindings";
import { gravite } from "./ecart";

/** Genres qui ne font que regrouper (navigateur, profil, emplacement de
 * démarrage) : ils servent de filtres, pas de lignes. */
const CONTENEURS = new Set<Element["genre"]>(["navigateur", "profilNavigateur", "emplacementDemarrage"]);

export function estConteneur(e: Element, elements: Element[]): boolean {
  return CONTENEURS.has(e.genre) || elements.some((x) => x.parent === e.cle);
}

export function parLibelle(a: Element, b: Element): number {
  return a.libelle.localeCompare(b.libelle, "fr", { sensitivity: "base" }) || a.cle.localeCompare(b.cle);
}

/** Éléments jugés « À retirer » ou « À vérifier », les plus graves en tête. */
export function pointsAExaminer(elements: Element[]): Element[] {
  return elements
    .filter((e) => gravite(e.verdict) > 0)
    .sort((a, b) => gravite(b.verdict) - gravite(a.verdict) || parLibelle(a, b));
}

/** Nombre d'éléments par verdict, conteneurs exclus. */
export function compteVerdicts(elements: Element[]): Record<Verdict, number> {
  const c: Record<Verdict, number> = { aRetirer: 0, aVerifier: 0, ok: 0, nonEvalue: 0 };
  for (const e of elements) if (!estConteneur(e, elements)) c[e.verdict]++;
  return c;
}

/** Ancêtres d'un élément, du plus haut au plus proche. */
export function ancetres(e: Element, elements: Element[]): Element[] {
  const parLaCle = new Map(elements.map((x) => [x.cle, x]));
  const chaine: Element[] = [];
  let parent = e.parent;
  // Garde-fou contre un cycle dans des données inattendues.
  while (parent !== null && chaine.length < 10) {
    const p = parLaCle.get(parent);
    if (!p) break;
    chaine.unshift(p);
    parent = p.parent;
  }
  return chaine;
}

/** « Google Chrome · Anne », ou chaîne vide pour un élément racine. */
export function localisation(e: Element, elements: Element[]): string {
  return ancetres(e, elements)
    .map((a) => a.libelle)
    .join(" · ");
}
