// Fonctions pures autour des éléments normalisés du rapport.
import type { Element, Valeur } from "../bindings";
import { existe, t } from "./i18n";

/** Texte affichable d'une valeur d'attribut. */
export function texteValeur(v: Valeur): string {
  switch (v.type) {
    case "texte":
      return v.valeur;
    case "booleen":
      return t(v.valeur ? "valeur.oui" : "valeur.non");
    case "entier":
      return String(v.valeur);
    case "ensemble":
      return v.valeur.length === 0 ? t("valeur.vide") : v.valeur.join(", ");
    case "inconnu":
      return t("valeur.inconnu");
  }
}

/** Libellé traduit d'un attribut, ou son nom technique s'il n'est pas traduit. */
export function libelleAttribut(nom: string): string {
  const cle = `attribut.${nom}`;
  return existe(cle) ? t(cle) : nom;
}

/** Enfants directs de `parent` (null = racines), triés par libellé. */
export function enfants(elements: Element[], parent: string | null): Element[] {
  return elements
    .filter((e) => (e.parent ?? null) === parent)
    .sort((a, b) => a.libelle.localeCompare(b.libelle, "fr", { sensitivity: "base" }));
}

/** Nombre total de descendants (tous niveaux). */
export function nombreDescendants(elements: Element[], cle: string): number {
  return enfants(elements, cle).reduce((n, e) => n + 1 + nombreDescendants(elements, e.cle), 0);
}
