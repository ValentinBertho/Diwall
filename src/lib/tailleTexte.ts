// Taille du texte : quatre paliers appliqués à toute la page par le back
// (zoom de la fenêtre). Ctrl + et Ctrl − passent d'un palier à l'autre,
// Ctrl 0 revient à la taille normale, comme dans un navigateur.
import type { TailleTexte } from "../bindings";

export const TAILLES: { code: TailleTexte; pourcent: number }[] = [
  { code: "normale", pourcent: 100 },
  { code: "grande", pourcent: 125 },
  { code: "tresGrande", pourcent: 150 },
  { code: "maximale", pourcent: 200 },
];

/** Taille voisine ; reste à la première ou à la dernière aux extrémités. */
export function voisine(actuelle: TailleTexte, pas: 1 | -1): TailleTexte {
  const i = TAILLES.findIndex((x) => x.code === actuelle);
  const borne = Math.min(Math.max(i + pas, 0), TAILLES.length - 1);
  return TAILLES[borne]?.code ?? "normale";
}

type Touche = Pick<KeyboardEvent, "key" | "ctrlKey" | "altKey" | "metaKey">;

/** Taille demandée au clavier ; `null` si ce n'est pas un raccourci de
 * taille. `=` : la touche « + » des claviers QWERTY sans Maj. `à` : le « 0 »
 * des claviers AZERTY sans Maj. */
export function tailleAuClavier(ev: Touche, actuelle: TailleTexte): TailleTexte | null {
  // Ctrl + Alt = AltGr : sert à écrire des caractères.
  if (!ev.ctrlKey || ev.altKey || ev.metaKey) return null;
  if (ev.key === "+" || ev.key === "=") return voisine(actuelle, 1);
  if (ev.key === "-") return voisine(actuelle, -1);
  if (ev.key === "0" || ev.key === "à") return "normale";
  return null;
}
