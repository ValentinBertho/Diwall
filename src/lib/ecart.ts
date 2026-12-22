// Fonctions pures autour de l'écart entre deux analyses (VIG-52).
import type { Changement, DiffAttribut, Ecart, Element, Nature, Verdict } from "../bindings";
import { libelleAttribut, nomConteneur, resume, texteValeur } from "./elements";
import { jourMois } from "./format";
import { t } from "./i18n";

/** Gravité d'un verdict (plus grand = plus grave). Même échelle que Rust. */
export function gravite(v: Verdict): number {
  switch (v) {
    case "aRetirer":
      return 2;
    case "aVerifier":
      return 1;
    default:
      return 0;
  }
}

/** À gravité égale : ce qui vient d'être signalé, puis les nouveautés, puis
 * les modifications. */
const ORDRE_NATURE: Record<Nature, number> = {
  nouvellementSignale: 0,
  ajout: 1,
  modification: 2,
  suppression: 3,
};

function comparerChangements(a: Changement, b: Changement): number {
  return (
    gravite(b.verdict) - gravite(a.verdict) ||
    ORDRE_NATURE[a.nature] - ORDRE_NATURE[b.nature] ||
    a.libelle.localeCompare(b.libelle, "fr", { sensitivity: "base" }) ||
    a.cle.localeCompare(b.cle)
  );
}

/** Nouveautés (tout sauf les disparitions), les plus graves en tête. */
export function nouveautes(e: Ecart): Changement[] {
  return e.changements.filter((c) => c.nature !== "suppression").sort(comparerChangements);
}

/** Éléments disparus (pour information) : les certains d'abord. */
export function disparus(e: Ecart): Changement[] {
  return e.changements
    .filter((c) => c.nature === "suppression")
    .sort((a, b) => Number(a.incertain) - Number(b.incertain) || comparerChangements(a, b));
}

/** La réponse en une phrase : « Ajoutés depuis le 12 décembre :
 * 1 extension, 1 programme installé · 2 éléments modifiés ». */
export function phraseChangements(e: Ecart): string {
  const date = jourMois(e.precedentUnixMs, e.actuelUnixMs);
  const de = (...n: Nature[]) => e.changements.filter((c) => n.includes(c.nature));
  const ajouts = de("ajout");
  const modifies = de("modification", "nouvellementSignale").length;
  const partis = de("suppression").length;
  return [
    ajouts.length > 0 ? t("changements.phrase.ajoutes", { date, liste: resume(ajouts, ", ") }) : t("changements.phrase.aucunAjout", { date }),
    ...(modifies > 0 ? [t("changements.phrase.modifies", { n: modifies })] : []),
    ...(partis > 0 ? [t("changements.phrase.disparus", { n: partis })] : []),
  ].join(" · ");
}

/** Une ligne lisible par attribut modifié : « Permissions : + cookies ;
 * − storage » pour un ensemble, « Version : 1.0 → 2.0 » sinon. */
export function texteDiff(d: DiffAttribut): string {
  const nom = libelleAttribut(d.nom);
  if (d.ajouts.length > 0 || d.retraits.length > 0) {
    const parties = [
      ...(d.ajouts.length > 0 ? [`+ ${d.ajouts.join(", ")}`] : []),
      ...(d.retraits.length > 0 ? [`− ${d.retraits.join(", ")}`] : []),
    ];
    return `${nom} : ${parties.join(" ; ")}`;
  }
  const avant = d.avant ? texteValeur(d.avant, d.nom) : t("valeur.inconnu");
  const apres = d.apres ? texteValeur(d.apres, d.nom) : t("valeur.inconnu");
  return `${nom} : ${avant} → ${apres}`;
}

/** Libellés des éléments englobants (« Google Chrome › Personne 1 »),
 * cherchés dans les éléments de l'analyse actuelle. Vide si le parent a
 * disparu lui aussi. */
export function contexte(c: Changement, elements: Element[]): string {
  const parLaCle = new Map(elements.map((e) => [e.cle, e]));
  const chaine: string[] = [];
  let parent = c.parent;
  // Garde-fou contre un cycle dans des données inattendues.
  while (parent !== null && chaine.length < 10) {
    const e = parLaCle.get(parent);
    if (!e) break;
    chaine.unshift(nomConteneur(e));
    parent = e.parent;
  }
  return chaine.join(" › ");
}

/** Changements de l'écart qui concernent un élément (par sa clé). */
export function changementsDe(cle: string, e: Ecart | null): Changement[] {
  return e ? e.changements.filter((c) => c.cle === cle) : [];
}

const JOUR_MS = 86_400_000;

/** « aujourd'hui », « hier », « il y a 3 jours » (jours calendaires locaux). */
export function ilYa(depuisMs: number, maintenantMs: number): string {
  const minuit = (ms: number) => {
    const d = new Date(ms);
    return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
  };
  const jours = Math.max(0, Math.round((minuit(maintenantMs) - minuit(depuisMs)) / JOUR_MS));
  if (jours === 0) return t("ecart.aujourdhui");
  if (jours === 1) return t("ecart.hier");
  return t("ecart.ilYaJours", { n: jours });
}
