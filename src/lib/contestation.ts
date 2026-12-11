// « Signaler une erreur » (VIG-63) : quels éléments peuvent être contestés.
// Même règle que `src-tauri/src/contestation.rs` (le back refuse de toute
// façon) : verdict « À vérifier » ou « À retirer », identifiant public.
import type { Champ, Element } from "../bindings";

const GENRES = new Set(["extensionChromium", "extensionFirefox", "outilAccesDistance"]);

export function contestable(e: Element): boolean {
  const id = e.attributs["id"];
  return (e.verdict === "aVerifier" || e.verdict === "aRetirer") && GENRES.has(e.genre) && id?.type === "texte" && id.valeur.length > 0;
}

/** Clé i18n du libellé d'un champ transmis. */
export function libelleChamp(c: Champ): string {
  return `contestation.champ.${c}`;
}
