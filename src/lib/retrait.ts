// Retrait guidé d'une extension (VIG-14) : logique pure.
// Diwall ouvre la page des extensions ; l'utilisateur retire lui-même, et
// l'analyse suivante vérifie que l'extension a disparu.
import type { Element, RetraitDemande, VerificationRetraits } from "../bindings";

export type Navigateur = "chrome" | "edge" | "brave" | "firefox";

/** Navigateur d'une extension, déduit de sa clé (`ext.chromium:edge/...`). */
export function navigateurDe(e: Element): Navigateur | null {
  if (e.genre === "extensionFirefox") return "firefox";
  if (e.genre !== "extensionChromium") return null;
  const nav = e.cle.split(":")[1]?.split("/")[0];
  return nav === "chrome" || nav === "edge" || nav === "brave" ? nav : null;
}

/** Clés de traduction des étapes de retrait, dans l'ordre. */
export function clesEtapes(nav: Navigateur): string[] {
  const famille = nav === "firefox" ? "firefox" : "chromium";
  return [1, 2, 3].map((n) => `retrait.etapes.${famille}.${n}`);
}

/** Demande de retrait en attente pour cet élément, s'il y en a une. */
export function demandeDe(cle: string, demandes: RetraitDemande[]): RetraitDemande | null {
  return demandes.find((d) => d.cle === cle) ?? null;
}

/** Y a-t-il quelque chose à afficher après une analyse ? */
export function aSignaler(v: VerificationRetraits | null | undefined): boolean {
  return !!v && (v.retirees.length > 0 || v.toujoursPresentes.length > 0);
}

/** Demandes encore en attente après une analyse : celles qui ne sont pas
 * confirmées comme retirées. */
export function demandesRestantes(demandes: RetraitDemande[], v: VerificationRetraits | null | undefined): RetraitDemande[] {
  if (!v) return demandes;
  const retirees = new Set(v.retirees.map((d) => d.cle));
  return demandes.filter((d) => !retirees.has(d.cle));
}
