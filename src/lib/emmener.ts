// « M'y emmener » et vérification ciblée (cahier 1.2) : logique pure.
// La destination est choisie en Rust (liste fermée) ; ici, seulement ce
// qu'on en affiche.
import type { Constat, Destination, Element } from "../bindings";
import { existe, t } from "./i18n";

/** Bloc proposé pour un élément signalé, pas encore reconnu. */
export function afficherEmmener(e: Element, approuve: boolean): boolean {
  return !approuve && (e.verdict === "aVerifier" || e.verdict === "aRetirer");
}

/** Un écran s'ouvre-t-il depuis ce bloc ? Les pages d'extensions passent
 * par le retrait guidé, au-dessus ; Windows n'ouvre pas les paramètres d'un
 * navigateur. */
export function ouvrable(d: Destination): boolean {
  return !["pageExtensions", "parametresNavigateur", "proprietesRaccourci", "dossierTelechargements", "etapesSeulement"].includes(d);
}

/** Chemin pas à pas vers l'écran (`emmener.<d>.etapeN`). */
export function etapesDestination(d: Destination): string[] {
  const etapes: string[] = [];
  for (let i = 1; existe(`emmener.${d}.etape${i}`); i++) etapes.push(t(`emmener.${d}.etape${i}`));
  return etapes;
}

/** Classe d'affichage d'un constat. */
export function tonConstat(c: Constat): "succes" | "attention" | "neutre" {
  if (c === "retire" || c === "resolu") return "succes";
  if (c === "toujoursPresent") return "attention";
  return "neutre";
}
