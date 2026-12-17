// Rappel mensuel (VIG-70) : ce que le bandeau doit dire, logique pure.
import type { InjectionKey, Ref } from "vue";
import type { RappelVue } from "../bindings";

/** Proposer le rappel depuis l'écran « rien à signaler » : `proposer` est
 * vrai quand le rappel est possible et pas encore actif. */
export const CLE_RAPPEL: InjectionKey<{ proposer: Ref<boolean>; ouvrir: () => void }> = Symbol("rappel");

/** Clés i18n des messages à afficher au lancement, dans l'ordre. */
export function messagesRappel(r: RappelVue): string[] {
  const cles: string[] = [];
  if (r.lanceParRappel) cles.push("rappel.bandeau.mensuel");
  if (r.avis) cles.push(`rappel.avis.${r.avis}`);
  return cles;
}

/** Le lancement par la tâche déclenche l'analyse, même au premier
 * lancement et même si l'analyse au lancement est désactivée : c'est
 * précisément ce que l'utilisateur a demandé en activant le rappel. */
export function analyseDemandeeParRappel(r: RappelVue, analyseEnCours: boolean, dejaAnalyse: boolean): boolean {
  return r.lanceParRappel && !analyseEnCours && !dejaAnalyse;
}
