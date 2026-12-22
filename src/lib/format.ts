// Mise en forme des nombres, dates et durées (français par défaut).
import { ilYa } from "./ecart";
import { langueCourante, t } from "./i18n";

export function duree(ms: number): string {
  if (ms < 1000) return `${Math.round(ms)} ms`;
  const s = ms / 1000;
  return `${s.toLocaleString("fr-FR", { maximumFractionDigits: 1 })} s`;
}

export function dateHeure(unixMs: number): string {
  return new Date(unixMs).toLocaleString("fr-FR", {
    dateStyle: "long",
    timeStyle: "short",
  });
}

/** « 10 déc. 2026, 14:33 » : date courte des barres d'outils. */
export function dateCourte(unixMs: number): string {
  return new Date(unixMs).toLocaleString("fr-FR", { dateStyle: "medium", timeStyle: "short" });
}

/** « 12 décembre » (avec l'année si ce n'est pas la même que `ref`). */
export function jourMois(unixMs: number, refMs: number = unixMs): string {
  const d = new Date(unixMs);
  const memeAnnee = d.getFullYear() === new Date(refMs).getFullYear();
  return d.toLocaleDateString(langueCourante() === "en" ? "en-GB" : "fr-FR", { day: "numeric", month: "long", ...(memeAnnee ? {} : { year: "numeric" }) });
}

/** Date `AAAA-MM-JJ` relevée sur le PC, en « 12 décembre ». */
export function jourIso(iso: string, refMs: number): string {
  const [a, m, j] = iso.split("-").map(Number);
  return jourMois(new Date(a ?? 1970, (m ?? 1) - 1, j ?? 1).getTime(), refMs);
}

const MINUTE_MS = 60_000;

/** Ancienneté relative : « à l'instant », « il y a 5 min », « il y a 3 h »,
 * puis en jours calendaires (« hier », « il y a 4 jours »). */
export function depuis(depuisMs: number, maintenantMs: number): string {
  const minutes = Math.floor(Math.max(0, maintenantMs - depuisMs) / MINUTE_MS);
  if (minutes < 1) return t("temps.instant");
  if (minutes < 60) return t("temps.minutes", { n: minutes });
  if (minutes < 24 * 60) return t("temps.heures", { n: Math.floor(minutes / 60) });
  return ilYa(depuisMs, maintenantMs);
}
