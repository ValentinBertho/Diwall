// Actions qui modifient le système (VIG-23, VIG-15) : logique pure.
// Le front ne fait que proposer ; le plan exact, la sauvegarde et le
// contrôle d'écart sont côté Rust (crate `ecriture`).
import type { Action, Element } from "../bindings";
import { navigateurDe } from "./retrait";

/** Emplacements gérés par le Gestionnaire des tâches (`StartupApproved`) :
 * clés `Run` (64 et 32 bits, HKCU et HKLM) et dossiers Démarrage. RunOnce,
 * stratégies et tâches planifiées ne sont pas proposés. */
const SOURCES_DESACTIVABLES = ["run/hkcu/", "run/hkcu32/", "run/hklm/", "run/hklm32/", "dossier/utilisateur/", "dossier/commun/"];

/** « Désactiver au démarrage » est-il proposé pour cet élément ? */
export function desactivable(e: Element): boolean {
  if (e.genre !== "entreeDemarrage") return false;
  const chemin = e.cle.startsWith("demarrage:") ? e.cle.slice("demarrage:".length) : null;
  if (!chemin || chemin.endsWith("/@")) return false;
  if (!SOURCES_DESACTIVABLES.some((s) => chemin.startsWith(s))) return false;
  const etat = e.attributs["etat"];
  return !(etat?.type === "texte" && etat.valeur === "desactivee");
}

/** Demande-t-elle les droits administrateur (HKLM ou dossier commun) ? */
export function desactivationEleve(e: Element): boolean {
  return /^demarrage:(run\/hklm|dossier\/commun)/.test(e.cle);
}

/** « Bloquer cette extension » : Chrome, Edge et Brave (pas Firefox). */
export function blocable(e: Element, elements: Element[]): boolean {
  const nav = navigateurDe(e, elements);
  const id = nav?.ouvrable;
  return e.genre === "extensionChromium" && (id === "chrome" || id === "edge" || id === "brave");
}

/** Une action peut-elle être annulée depuis la liste ? */
export function annulable(a: Action): boolean {
  return a.etat !== "annulee";
}

/** Clé de traduction du titre d'une revue. */
export function cleTitreRevue(genre: Action["plan"]["genre"], annulation: boolean): string {
  if (annulation) return "revue.titre.annulation";
  return genre === "bloquerExtension" ? "revue.titre.blocage" : "revue.titre.desactivation";
}

/** Actions triées de la plus récente à la plus ancienne (copie). */
export function actionsTriees(actions: Action[]): Action[] {
  return [...actions].sort((a, b) => b.dateUnixMs - a.dateUnixMs || b.id.localeCompare(a.id));
}
