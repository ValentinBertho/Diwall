// Libellés des réglages système : le module Rust renvoie un identifiant
// stable (`defender`, `proxy`…) que l'interface traduit ici, une fois, à la
// réception du résultat (éléments et changements).
import type { Element, Genre, ResultatAnalyse } from "../bindings";
import { existe, t } from "./i18n";

const GENRE: Genre = "reglageSysteme";

/** Libellé traduit d'un réglage, ou le libellé reçu s'il n'est pas connu. */
export function libelleReglage(libelle: string): string {
  const cle = `reglage.${libelle}`;
  return existe(cle) ? t(cle) : libelle;
}

/** Libellé affiché d'un élément. Le Bureau à distance est le seul outil nommé
 * en toutes lettres par le module Rust : les autres portent leur marque. */
export function libelleAffiche(genre: Genre | null, libelle: string): string {
  if (genre === GENRE) return libelleReglage(libelle);
  return genre === "outilAccesDistance" && libelle === "Bureau à distance" ? t("reglage.bureauADistance") : libelle;
}

function localiser<T extends { genre: Genre; libelle: string }>(x: T): T {
  const libelle = libelleAffiche(x.genre, x.libelle);
  return libelle === x.libelle ? x : { ...x, libelle };
}

export function localiserReglages(r: ResultatAnalyse): ResultatAnalyse {
  const modules = r.rapport.modules.map((m) => ({ ...m, elements: m.elements.map((e: Element) => localiser(e)) }));
  const suivi =
    r.suivi.type === "ecart"
      ? { ...r.suivi, ecart: { ...r.suivi.ecart, changements: r.suivi.ecart.changements.map(localiser) } }
      : r.suivi;
  return { ...r, rapport: { ...r.rapport, modules }, suivi };
}
