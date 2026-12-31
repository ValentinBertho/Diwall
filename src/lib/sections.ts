// Rangement des éléments du rapport en sections de navigation
// (Extensions, Démarrage, Système…). Générique : un genre inconnu de cette
// table tombe dans « Autres », un nouveau module apparaît donc sans code
// dédié dans l'interface.
import type { Element, Genre } from "../bindings";
import { lanceNonEvalue } from "./bilan";
import { estConteneur } from "./rapport";

export type IdSection = "extensions" | "navigateurs" | "raccourcis" | "telechargements" | "demarrage" | "accesDistance" | "logiciels" | "comptes" | "reglages" | "systeme" | "autres";
/** Vues : bilan, changements, détail de l'analyse (et ses sections),
 * décisions (éléments reconnus et modifications faites par Diwall). La
 * barre latérale n'a que les quatre premières. */
export type IdVue = "apercu" | "changements" | "detail" | "decisions" | IdSection;

const HORS_SECTION: ReadonlySet<string> = new Set(["apercu", "changements", "detail", "decisions"]);
export function estSection(v: IdVue): v is IdSection {
  return !HORS_SECTION.has(v);
}

export const ORDRE_SECTIONS: IdSection[] = ["extensions", "navigateurs", "raccourcis", "demarrage", "accesDistance", "logiciels", "telechargements", "comptes", "reglages", "systeme", "autres"];

const PAR_GENRE: Partial<Record<Genre, IdSection>> = {
  extensionChromium: "extensions",
  extensionFirefox: "extensions",
  reglagesNavigateur: "navigateurs",
  raccourciNavigateur: "raccourcis",
  fichierTelecharge: "telechargements",
  entreeDemarrage: "demarrage",
  tachePlanifiee: "demarrage",
  outilAccesDistance: "accesDistance",
  reglageSysteme: "reglages",
  programmeInstalle: "logiciels",
  service: "logiciels",
  compteWindows: "comptes",
  versionWindows: "systeme",
};

const PAR_MODULE: Record<string, IdSection> = {
  extensions: "extensions",
  demarrage: "demarrage",
  accesDistance: "accesDistance",
  logiciels: "logiciels",
  comptes: "comptes",
  raccourcis: "raccourcis",
  telechargements: "telechargements",
  reglages: "reglages",
  versionWindows: "systeme",
};

export function sectionDuGenre(g: Genre): IdSection {
  return PAR_GENRE[g] ?? "autres";
}

export function sectionDuModule(m: string): IdSection {
  return PAR_MODULE[m] ?? "autres";
}

/** Éléments affichés en lignes dans une section (les conteneurs —
 * navigateurs, profils, emplacements — servent de filtres, pas de lignes). */
export function elementsDeSection(elements: Element[], id: IdSection): Element[] {
  return elements.filter((e) => !estConteneur(e, elements) && sectionDuGenre(e.genre) === id);
}

export interface ResumeSection {
  id: IdSection;
  total: number;
  /** « À vérifier » et « À retirer » confondus. */
  attention: number;
  aRetirer: number;
  ok: number;
  nonEvalue: number;
  /** Lancés avec Windows sans avoir pu être jugés : la section ne peut pas
   * annoncer « Aucun problème ». */
  lancesNonEvalues: number;
}

/** Sections à proposer : celles des modules exécutés, plus celles où des
 * éléments sont rangés, dans l'ordre fixe. */
export function resumerSections(elements: Element[], modules: string[]): ResumeSection[] {
  const presentes = new Set<IdSection>(modules.map(sectionDuModule));
  for (const e of elements) if (!estConteneur(e, elements)) presentes.add(sectionDuGenre(e.genre));
  return ORDRE_SECTIONS.filter((id) => presentes.has(id)).map((id) => {
    const lignes = elementsDeSection(elements, id);
    const n = (v: Element["verdict"]) => lignes.filter((e) => e.verdict === v).length;
    return {
      id,
      total: lignes.length,
      attention: n("aVerifier") + n("aRetirer"),
      aRetirer: n("aRetirer"),
      ok: n("ok"),
      nonEvalue: n("nonEvalue"),
      lancesNonEvalues: lignes.filter(lanceNonEvalue).length,
    };
  });
}
