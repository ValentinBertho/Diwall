// Retrait guidé d'une extension (VIG-14) : logique pure.
// Diwall ouvre la page des extensions ; l'utilisateur retire lui-même, et
// l'analyse suivante vérifie que l'extension a disparu.
import type { Element, RetraitDemande, VerificationRetraits } from "../bindings";
import { ancetres } from "./rapport";

export type Navigateur = "chrome" | "edge" | "brave" | "firefox";

/** Navigateur d'une extension : l'ancêtre de genre « navigateur », dont la
 * clé est `navigateur:<id>`. */
export function navigateurDe(e: Element, elements: Element[]): Navigateur | null {
  if (e.genre !== "extensionChromium" && e.genre !== "extensionFirefox") return null;
  const nav = ancetres(e, elements).find((a) => a.genre === "navigateur");
  const id = nav?.cle.startsWith("navigateur:") ? nav.cle.slice("navigateur:".length) : null;
  return id === "chrome" || id === "edge" || id === "brave" || id === "firefox" ? id : null;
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
