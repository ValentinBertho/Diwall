// Fonctions pures autour des éléments normalisés du rapport.
import type { Element, Valeur } from "../bindings";
import { existe, t } from "./i18n";

/** Texte affichable d'une valeur d'attribut. Une valeur codée (ex. `etat`
 * = `desactivee`) est traduite si `code.<attribut>.<valeur>` existe. */
export function texteValeur(v: Valeur, nom?: string): string {
  switch (v.type) {
    case "texte": {
      const cle = `code.${nom}.${v.valeur}`;
      return nom !== undefined && existe(cle) ? t(cle) : v.valeur;
    }
    case "booleen":
      return t(v.valeur ? "valeur.oui" : "valeur.non");
    case "entier":
      return String(v.valeur);
    case "ensemble":
      return v.valeur.length === 0
        ? t("valeur.vide")
        : v.valeur.map((x) => texteValeur({ type: "texte", valeur: x }, nom)).join(", ");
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

/** Rubrique du résumé : les extensions de toutes les familles comptent
 * ensemble. */
function rubrique(g: Element["genre"]): string {
  return g === "extensionChromium" || g === "extensionFirefox" ? "extension" : g;
}

/** Résumé « 3 navigateurs · 7 profils · 12 extensions » par rubrique. */
export function resume(elements: Pick<Element, "genre">[], separateur = " · "): string {
  const rubriques = [...new Set(elements.map((e) => rubrique(e.genre)))];
  return rubriques
    .map((r) => t(`resume.${r}`, { n: elements.filter((e) => rubrique(e.genre) === r).length }))
    .join(separateur);
}

/** Genres qui regroupent d'autres éléments : pas de verdict propre affiché
 * tant qu'il n'est pas évalué. */
const CONTENEURS = new Set<Element["genre"]>(["navigateur", "profilNavigateur", "emplacementDemarrage"]);

/** Sources utiles au diagnostic seulement (« cycleDeVie:2026-12-22 ») : elles
 * restent dans les données du rapport, pas à l'écran. */
const SOURCE_INTERNE = /^cycleDeVie:/;

/** Raison donnée par la liste publique qui signale l'extension, si elle est
 * connue de cette version. */
export function raisonSignalement(e: Pick<Element, "attributs" | "motifs">): string | null {
  const v = e.attributs["raisonSignalement"];
  if (v?.type !== "texte" || !e.motifs.some((m) => m.code === "extRisquee")) return null;
  return existe(`motif.extRisquee.raison.${v.valeur}`) ? v.valeur : null;
}

const RAISONS_GRAVES = new Set(["malveillant", "espion"]);

/** Ne plus signaler cette extension demande une confirmation : sa source la
 * classe logiciel malveillant ou espion. */
export function demandeConfirmation(e: Pick<Element, "attributs" | "motifs">): boolean {
  return RAISONS_GRAVES.has(raisonSignalement(e) ?? "");
}

/** Phrase expliquant un motif de verdict, avec sa source éventuelle
 * (« … (powershell.exe) »). Code inconnu : le code lui-même. `e` : élément
 * qui porte ce motif. */
export function texteMotif(m: Element["motifs"][number], e?: Pick<Element, "libelle" | "attributs" | "motifs">): string {
  const raison = e && m.code === "extRisquee" ? raisonSignalement(e) : null;
  if (raison && m.source) return t(`motif.extRisquee.raison.${raison}`, { source: m.source });
  const cle = `motif.${m.code}.texte`;
  const texte = existe(cle) ? t(cle) : m.code;
  return m.source && m.source !== e?.libelle && !SOURCE_INTERNE.test(m.source) ? `${texte} (${m.source})` : texte;
}

/** Nom d'un élément englobant. Un chemin du registre n'aide pas à répondre :
 * il est remplacé par ce qu'il est (liste de démarrage, ouverture de
 * session…). */
export function nomConteneur(e: Element): string {
  const nature = e.attributs["nature"];
  const cle = nature?.type === "texte" ? `localisation.${nature.valeur}` : "";
  return e.genre === "emplacementDemarrage" && existe(cle) ? t(cle) : e.libelle;
}

export function afficherVerdict(e: Element): boolean {
  return e.verdict !== "nonEvalue" || !CONTENEURS.has(e.genre);
}

/** Attributs à afficher : les suivis (ceux qui comptent entre deux scans)
 * d'abord, puis les informatifs. */
export function attributsOrdonnes(e: Element): [string, Valeur][] {
  const suivis = new Set(e.attributsSuivis);
  return Object.entries(e.attributs)
    .filter((paire): paire is [string, Valeur] => paire[1] !== undefined)
    .sort(([a], [b]) => Number(suivis.has(b)) - Number(suivis.has(a)) || a.localeCompare(b));
}

/** Motif d'un verdict prêt à afficher : une phrase et, si elles existent,
 * les étapes à suivre (`motif.<code>.etape1`, `etape2`…). Un code inconnu
 * de l'i18n s'affiche tel quel. */
export interface MotifAffiche {
  texte: string;
  etapes: string[];
}

export function motifsAffiches(e: Element): MotifAffiche[] {
  return e.motifs.map((m) => {
    // Classée malveillante ou espion : « si vous y tenez » n'a plus cours,
    // la marche à suivre est celle d'une extension dangereuse.
    const base = m.code === "extRisquee" && demandeConfirmation(e) ? "motif.extSignalee" : `motif.${m.code}`;
    const etapes: string[] = [];
    for (let i = 1; existe(`${base}.etape${i}`); i++) etapes.push(t(`${base}.etape${i}`));
    return { texte: texteMotif(m, e), etapes };
  });
}
