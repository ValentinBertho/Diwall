// Mise en forme des nombres et durées (français par défaut).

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
