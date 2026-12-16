// Retrait guidé d'une extension (VIG-14) : logique pure.
// Diwall ouvre la page des extensions ; l'utilisateur retire lui-même, et
// l'analyse suivante vérifie que l'extension a disparu.
import type { Element, RetraitDemande, VerificationRetraits } from "../bindings";
import { ancetres } from "./rapport";

/** Navigateurs dont Diwall sait ouvrir la page des extensions. Les autres
 * (versions Beta, Dev et Canary, Vivaldi, Opera, Firefox du Store) sont
 * analysés de la même façon, mais l'utilisateur ouvre la page lui-même. */
export type NavigateurOuvrable = "chrome" | "edge" | "brave" | "firefox";
const OUVRABLES: readonly string[] = ["chrome", "edge", "brave", "firefox"];

export interface Navigateur {
  /** Identifiant technique (`chrome`, `edge-beta`, `opera`…). */
  id: string;
  /** Nom affiché, celui de l'élément « navigateur » du rapport. */
  nom: string;
  famille: "chromium" | "firefox";
  ouvrable: NavigateurOuvrable | null;
}

/** Navigateur d'une extension : l'ancêtre de genre « navigateur », dont la
 * clé est `navigateur:<id>`. */
export function navigateurDe(e: Element, elements: Element[]): Navigateur | null {
  if (e.genre !== "extensionChromium" && e.genre !== "extensionFirefox") return null;
  const nav = ancetres(e, elements).find((a) => a.genre === "navigateur");
  if (!nav?.cle.startsWith("navigateur:")) return null;
  const id = nav.cle.slice("navigateur:".length);
  if (!/^[a-z0-9-]{1,32}$/.test(id)) return null;
  return {
    id,
    nom: nav.libelle,
    famille: e.genre === "extensionFirefox" ? "firefox" : "chromium",
    ouvrable: OUVRABLES.includes(id) ? (id as NavigateurOuvrable) : null,
  };
}

/** Clés de traduction des étapes de retrait, dans l'ordre. Quand Diwall ne
 * peut pas ouvrir la page, une première étape dit comment y aller. */
export function clesEtapes(nav: Navigateur): string[] {
  const etapes = [1, 2, 3].map((n) => `retrait.etapes.${nav.famille}.${n}`);
  return nav.ouvrable ? etapes : [`retrait.etapes.${nav.famille}.ouvrir`, ...etapes];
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
