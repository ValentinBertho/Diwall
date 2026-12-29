// Traductions : `t("cle.sous_cle", { n: 3 })`.
// Une valeur peut être une chaîne ou un objet de pluriels
// ({ one, other, zero? }) choisi via Intl.PluralRules.
// Repli : langue courante → français → la clé elle-même.
import fr from "../locales/fr.json";
import en from "../locales/en.json";
import { ref } from "vue";

export type Langue = "fr" | "en";
type Arbre = { [cle: string]: string | Arbre };

const catalogues: Record<Langue, Arbre> = { fr, en };
// Réactive : changer de langue redessine tout l'écran, sans relancer.
const langue = ref<Langue>("fr");

export function definirLangue(l: Langue): void {
  langue.value = l;
}

export function langueCourante(): Langue {
  return langue.value;
}

/** Langue de Windows, quand rien n'est choisi : anglais sauf en français. */
export function langueSysteme(locale: string = navigator.language): Langue {
  return locale.toLowerCase().split("-")[0] === "fr" ? "fr" : "en";
}

/** Code régional pour les dates et les nombres. */
export function region(l: string = langue.value): string {
  return l === "en" ? "en-GB" : "fr-FR";
}

function chercher(arbre: Arbre, cle: string): string | Arbre | undefined {
  let noeud: string | Arbre | undefined = arbre;
  for (const morceau of cle.split(".")) {
    if (noeud === undefined || typeof noeud === "string") return undefined;
    noeud = noeud[morceau];
  }
  return noeud;
}

function estPluriel(v: Arbre): boolean {
  return typeof v.other === "string";
}

function choisir(v: string | Arbre, l: Langue, params: Record<string, string | number>): string | undefined {
  if (typeof v === "string") return v;
  if (!estPluriel(v)) return undefined;
  const n = Number(params.n ?? 0);
  if (n === 0 && typeof v.zero === "string") return v.zero;
  const forme = new Intl.PluralRules(l).select(n);
  const texte = v[forme] ?? v.other;
  return typeof texte === "string" ? texte : undefined;
}

export function existe(cle: string): boolean {
  return chercher(catalogues[langue.value], cle) !== undefined || chercher(catalogues.fr, cle) !== undefined;
}

export function t(cle: string, params: Record<string, string | number> = {}): string {
  for (const l of [langue.value, "fr"] as const) {
    const v = chercher(catalogues[l], cle);
    const texte = v === undefined ? undefined : choisir(v, l, params);
    if (texte !== undefined) {
      return texte.replace(/\{(\w+)\}/g, (tout, nom: string) =>
        nom in params ? String(params[nom]) : tout,
      );
    }
  }
  return cle;
}

/** Liste plate des clés feuilles (une clé de pluriel compte pour une). */
export function clesFeuilles(arbre: Arbre, prefixe = ""): string[] {
  return Object.entries(arbre).flatMap(([k, v]) => {
    const cle = prefixe ? `${prefixe}.${k}` : k;
    if (typeof v === "string" || estPluriel(v)) return [cle];
    return clesFeuilles(v, cle);
  });
}

export const _catalogues = catalogues;
