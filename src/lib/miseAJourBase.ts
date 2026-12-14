// Mise à jour de la base de réputation (VIG-61) : texte à afficher selon le
// résultat de `commands.mettreAJourBase()`. Module pur, testé par Vitest.
import type { ErreurCommande, ResultatMiseAJour } from "../bindings";

export type Ton = "succes" | "neutre" | "erreur";

export interface Message {
  cle: string;
  params?: Record<string, string | number>;
  ton: Ton;
}

/** Codes d'erreur propres à la mise à jour ; les autres passent par
 * `erreur.<code>` comme partout dans l'interface. */
const ERREURS = new Set(["reseau", "delai", "certificat", "baseRefusee", "annulee", "miseAJourEnCours"]);

export function messageMiseAJour(r: { status: "ok"; data: ResultatMiseAJour } | { status: "error"; error: ErreurCommande }): Message {
  if (r.status === "error") {
    const code = r.error.code;
    return {
      cle: ERREURS.has(code) ? `miseAJourBase.erreur.${code}` : `erreur.${code}`,
      ton: code === "annulee" ? "neutre" : "erreur",
    };
  }
  const d = r.data;
  if (d.type === "dejaAJour") return { cle: "miseAJourBase.dejaAJour", params: { n: d.revision }, ton: "neutre" };
  return { cle: "miseAJourBase.miseAJour", params: { n: d.nouvelle, date: d.publieLe }, ton: "succes" };
}
