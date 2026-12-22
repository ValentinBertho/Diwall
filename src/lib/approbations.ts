// Éléments reconnus par l'utilisateur (VIG-53). Le calcul de ce qui reste
// approuvé (même empreinte) est fait en Rust : le front reçoit la liste des
// clés et n'en tire que l'affichage.
import type { InjectionKey, Ref } from "vue";
import type { Element } from "../bindings";

/** Ensemble des clés approuvées, fourni par `App.vue` aux composants
 * d'affichage du statut. */
export const CLE_APPROUVES: InjectionKey<Ref<ReadonlySet<string>>> = Symbol("approuves");

/** Clés acceptées par le référentiel commun du parc et non reconnues
 * localement (cahier 3.4) : elles ne se retirent pas depuis ce poste. */
export const CLE_REFERENTIEL: InjectionKey<Ref<ReadonlySet<string>>> = Symbol("referentiel");

/** Clés des éléments « À savoir » (voir `bilan.ts`) : le statut les
 * distingue d'un simple « OK ». */
export const CLE_A_SAVOIR: InjectionKey<Ref<ReadonlySet<string>>> = Symbol("aSavoir");

/** Vrai quand l'écran affiche un rapport ouvert (cahier 3.2) : aucune
 * action, aucune écriture, rien ne vise ce PC. */
/** Éléments apparus ou modifiés depuis l'analyse précédente : étiquette
 * « Nouveau » ou « Modifié » à côté du nom dans les tableaux. */
export const CLE_NOUVEAUX: InjectionKey<Ref<ReadonlyMap<string, "nouveau" | "modifie">>> = Symbol("nouveaux");

export const CLE_LECTURE_SEULE: InjectionKey<Ref<boolean>> = Symbol("lectureSeule");

/** Clés à présenter comme reconnues : localement ou par le référentiel. */
export function tousApprouves(approuves: readonly string[], referentiel: readonly string[] = []): string[] {
  return [...new Set([...approuves, ...referentiel])];
}

/** Un élément approuvé ne compte plus dans « À vérifier » : il est présenté
 * comme vérifié (`ok`) dans les compteurs, la vue d'ensemble et les
 * sections. Seul un élément « À vérifier » peut l'être ; un élément « À
 * retirer » n'est jamais masqué. */
export function appliquerApprobations(elements: Element[], approuves: readonly string[]): Element[] {
  if (approuves.length === 0) return elements;
  const ensemble = new Set(approuves);
  return elements.map((e) => (e.verdict === "aVerifier" && ensemble.has(e.cle) ? { ...e, verdict: "ok" } : e));
}

/** Préfixe des préférences visuelles du front dans `localStorage`. */
export const PREFIXE_PREFERENCES = "diwall.";

/** Efface les préférences du front (« Tout effacer », VIG-54). Sans effet
 * si `localStorage` est indisponible. */
export function effacerPreferences(stockage: Pick<Storage, "length" | "key" | "removeItem"> | undefined = globalThis.localStorage): void {
  try {
    if (!stockage) return;
    const cles: string[] = [];
    for (let i = 0; i < stockage.length; i++) {
      const c = stockage.key(i);
      if (c?.startsWith(PREFIXE_PREFERENCES)) cles.push(c);
    }
    for (const c of cles) stockage.removeItem(c);
  } catch {
    // Stockage refusé (mode privé, quota) : rien à effacer.
  }
}
