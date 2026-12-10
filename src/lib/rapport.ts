// Lecture du rapport pour l'écran de résultat : ce qui demande attention,
// comptes par verdict, localisation lisible, inventaire filtrable.
// Générique sur les genres : un nouveau module n'a rien à ajouter ici.
import type { Element, Verdict } from "../bindings";
import { gravite } from "./ecart";

/** Genres qui ne font que regrouper (navigateur, profil) : ils servent de
 * filtres dans l'inventaire, pas de lignes. */
const CONTENEURS = new Set<Element["genre"]>(["navigateur", "profilNavigateur"]);

export function estConteneur(e: Element, elements: Element[]): boolean {
  return CONTENEURS.has(e.genre) || elements.some((x) => x.parent === e.cle);
}

function parLibelle(a: Element, b: Element): number {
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

/** Rubrique d'affichage : les extensions de toutes les familles ensemble. */
export function rubrique(g: Element["genre"]): string {
  return g === "extensionChromium" || g === "extensionFirefox" ? "extension" : g;
}

export interface Filtre {
  texte: string;
  rubrique: string | null;
  /** Clé d'un conteneur : ne garder que ses descendants. */
  origine: string | null;
}

export const FILTRE_VIDE: Filtre = { texte: "", rubrique: null, origine: null };

function normaliser(s: string): string {
  return s.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

/** Lignes de l'inventaire (éléments non conteneurs), filtrées puis triées :
 * gravité, puis libellé. */
export function lignesInventaire(elements: Element[], f: Filtre): Element[] {
  const texte = normaliser(f.texte.trim());
  return elements
    .filter((e) => !estConteneur(e, elements))
    .filter((e) => f.rubrique === null || rubrique(e.genre) === f.rubrique)
    .filter((e) => f.origine === null || ancetres(e, elements).some((a) => a.cle === f.origine))
    .filter((e) => {
      if (texte === "") return true;
      const id = e.attributs.id;
      const ou = localisation(e, elements);
      return [e.libelle, ou, id?.type === "texte" ? id.valeur : ""].some((s) => normaliser(s).includes(texte));
    })
    .sort((a, b) => gravite(b.verdict) - gravite(a.verdict) || parLibelle(a, b));
}

/** Rubriques présentes, dans l'ordre d'apparition. */
export function rubriques(elements: Element[]): string[] {
  return [...new Set(elements.filter((e) => !estConteneur(e, elements)).map((e) => rubrique(e.genre)))];
}

/** Conteneurs proposés comme origine (« Google Chrome », « Google Chrome ·
 * Anne »), dans l'ordre de l'arbre. */
export function origines(elements: Element[]): { cle: string; libelle: string; profondeur: number }[] {
  const res: { cle: string; libelle: string; profondeur: number }[] = [];
  const visiter = (parent: string | null, profondeur: number) => {
    elements
      .filter((e) => (e.parent ?? null) === parent && estConteneur(e, elements))
      .sort(parLibelle)
      .forEach((e) => {
        res.push({ cle: e.cle, libelle: e.libelle, profondeur });
        visiter(e.cle, profondeur + 1);
      });
  };
  visiter(null, 0);
  return res;
}
