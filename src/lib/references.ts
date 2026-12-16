// Choix de l'analyse de référence (cahier 1.4) : logique pure.
import type { AnalyseConservee } from "../bindings";
import { dateCourte } from "./format";
import { t } from "./i18n";

export interface OptionReference {
  date: number;
  libelle: string;
  epingle: string | null;
}

/** Analyses antérieures à l'analyse affichée, épinglées d'abord, puis de
 * la plus récente à la plus ancienne. */
export function optionsReference(analyses: AnalyseConservee[], courante: number): OptionReference[] {
  const anterieures = analyses.filter((a) => a.dateUnixMs < courante).sort((a, b) => b.dateUnixMs - a.dateUnixMs);
  const precedente = anterieures[0]?.dateUnixMs;
  const options = anterieures.map((a) => {
    const date = dateCourte(a.dateUnixMs);
    const base = a.dateUnixMs === precedente ? t("reference.precedente", { date }) : date;
    return { date: a.dateUnixMs, libelle: a.epingle ? `${base} · ${a.epingle}` : base, epingle: a.epingle };
  });
  return [...options.filter((o) => o.epingle), ...options.filter((o) => !o.epingle)];
}

/** Valeurs proposées pour la conservation, avec la valeur actuelle. */
export function choixConservation(actuelle: number): number[] {
  return [...new Set([10, 24, 50, 100, actuelle])].sort((a, b) => a - b);
}
