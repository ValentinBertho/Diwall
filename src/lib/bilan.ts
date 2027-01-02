// Ce que le bilan dit d'abord : conclusion, priorités, ajouts récents,
// éléments « À savoir ». Fonctions pures.
//
// Le verdict dit si un élément est à vérifier ; le danger dit par lequel
// commencer. Ce n'est pas une note : il ne sert qu'à l'ordre et au ton de
// la conclusion, et n'est jamais affiché.
import type { Avertissement, Element, Rapport, ResultatModule } from "../bindings";
import { gravite } from "./ecart";
import { demandeConfirmation } from "./elements";
import { estConteneur, parLibelle } from "./rapport";

/** Danger de chaque motif, du plus au moins pressant. À partir de
 * `URGENT`, le PC est exposé ou compromis maintenant. */
export const DANGER: Record<string, number> = {
  extSignalee: 100,
  // Joignable à tout moment, sans que personne ne l'ait ouvert.
  accesDistanceDemarrageAuto: 97,
  imitationWindows: 95,
  accesDistanceEditeurInattendu: 90,
  accesDistanceNonSigne: 88,
  antivirusInactif: 86,
  defenderDesactive: 85,
  hostsSecurite: 84,
  hostsRedirection: 83,
  antivirusEnPause: 82,
  accessibiliteRemplacee: 82,
  pareFeuDesactive: 80,
  // Fichier signé, présent mais rien ne dit qu'il a servi.
  accesDistancePortable: 79,
  raccourciScript: 78,
  accesDistanceSignataire: 77,
  cheminTemporaire: 76,
  accesDistanceDetecte: 74,
  chargeExtension: 73,
  scriptInterprete: 72,
  lanceAdresse: 71,
  signaturePerdue: 70,
  telechargementSignatureInvalide: 69,
  serviceSignatureInvalide: 68,
  // Lancé par Windows, le plus souvent avec tous les droits.
  serviceNonSigne: 67,
  dnsInconnu: 66,
  nomProcheWindows: 65,
  proxyActif: 64,
  extGagneTousSites: 63,
  extStrategieTousSites: 62,
  extHorsStoreTousSites: 61,
  certificatRacineAjoute: 60,
  exclusionLarge: 59,
  autreAdministrateur: 58,
  compteAdministrateurIntegreActif: 57,
  compteInviteActif: 57,
  supportExpire: 56,
  raccourciOption: 55,
  scriptProxy: 54,
  extRisquee: 53,
  extPoseeParLogiciel: 53,
  extSansRaison: 45,
  extHorsStorePermissionSensible: 52,
  extHorsStorePermissionsInconnues: 52,
  extGagnePermissionSensible: 51,
  programmeDossierExpose: 50,
  reglageImposeParExtension: 49,
  pageImposee: 48,
  strategiesNavigateurs: 47,
  reglageImposeUserJs: 46,
  nonSigneDossierUtilisateur: 45,
  nonSigneHorsProgrammes: 45,
  exclusionsDefender: 44,
  telechargementNonSigne: 44,
  finSupportJ30: 43,
  esuAVerifier: 42,
  editeurChange: 41,
  raccourciAdresse: 40,
  finSupportJ90: 39,
};
const DANGER_INCONNU = 30;
export const URGENT = 80;
/** Extension que sa source classe logiciel malveillant ou espion : le même
 * motif `extRisquee` couvre aussi une simple publicité. Juste après celles
 * qui sont « À retirer ». */
const DANGER_EXTENSION_MALVEILLANTE = 99;

function dangerMotif(e: Element, code: string): number {
  if (code === "extRisquee" && demandeConfirmation(e)) return DANGER_EXTENSION_MALVEILLANTE;
  return DANGER[code] ?? DANGER_INCONNU;
}

export function danger(e: Element): number {
  return Math.max(0, ...e.motifs.map((m) => dangerMotif(e, m.code)));
}

/** Motif qui place l'élément à son rang : c'est lui qu'on affiche. */
export function motifPrincipal(e: Element): Element["motifs"][number] | null {
  return e.motifs.reduce<Element["motifs"][number] | null>((a, m) => (a === null || dangerMotif(e, m.code) > dangerMotif(e, a.code) ? m : a), null);
}

/** À régler maintenant, par opposition à « sans urgence ». */
export function urgent(e: Element): boolean {
  return e.verdict === "aRetirer" || (e.verdict === "aVerifier" && danger(e) >= URGENT);
}

/** Même liste que `historique::approbations::est_protection` : une
 * protection ne se « reconnaît » pas, elle se corrige ou se reporte. */
const PROTECTIONS = new Set(["windows:systeme", "reglage:defender", "reglage:pareFeu"]);

export function estProtection(cle: string): boolean {
  return PROTECTIONS.has(cle);
}

/** Même logiciel dans plusieurs profils de navigateur, ou outil d'accès à
 * distance et son fichier dans Téléchargements : même identité. */
function identite(e: Element): string | null {
  if (e.genre === "outilAccesDistance" || e.genre === "fichierTelecharge") {
    const m = e.motifs.find((x) => x.code === "accesDistanceDetecte");
    return m?.source ? `accesDistance|${m.source}` : null;
  }
  const motifs = e.motifs.map((m) => m.code).join(",");
  if (e.genre === "extensionChromium" || e.genre === "extensionFirefox") {
    const id = e.attributs["id"];
    return id?.type === "texte" ? `${e.genre}|${id.valeur}|${motifs}` : null;
  }
  if (e.genre === "reglagesNavigateur" && e.motifs.length > 0) {
    return `${e.genre}|${e.motifs.map((m) => `${m.code}:${m.source ?? ""}`).join(",")}`;
  }
  return null;
}

/** Une ligne du bilan : un élément, ou le même dans plusieurs profils. */
export interface Point {
  tete: Element;
  membres: Element[];
}

/** Nombre de profils de navigateur concernés ; 1 pour tout autre élément. */
export function nombreProfils(p: Point): number {
  return p.tete.genre === "outilAccesDistance" || p.tete.genre === "fichierTelecharge" ? 1 : p.membres.length;
}

/** Regroupe en gardant l'ordre ; seuls des verdicts égaux se regroupent. */
export function grouper(liste: Element[]): Point[] {
  const points = new Map<string, Point>();
  for (const e of liste) {
    const id = identite(e);
    const cle = id === null ? e.cle : `${e.verdict}|${id}`;
    const p = points.get(cle);
    if (p) p.membres.push(e);
    else points.set(cle, { tete: e, membres: [e] });
  }
  return [...points.values()];
}

/** Clés visées par une réponse donnée sur un élément : lui et ses jumeaux
 * des autres profils. */
export function clesDuPoint(cle: string, elements: Element[]): string[] {
  const p = grouper(elements).find((x) => x.membres.some((m) => m.cle === cle));
  return p ? p.membres.map((m) => m.cle) : [cle];
}

/** Points à regarder, le plus dangereux en tête, un par logiciel. */
export function pointsDuBilan(elements: Element[]): Point[] {
  return grouper(
    elements
      .filter((e) => gravite(e.verdict) > 0)
      .sort((a, b) => gravite(b.verdict) - gravite(a.verdict) || danger(b) - danger(a) || parLibelle(a, b)),
  );
}

/** « À savoir » : rien à faire, mais Diwall dit ce qu'il a trouvé. Un
 * élément reconnu a aussi le verdict `ok` et des motifs : il est exclu. */
export function aSavoir(e: Element, approuves: ReadonlySet<string>): boolean {
  return e.verdict === "ok" && e.motifs.length > 0 && !approuves.has(e.cle);
}

/** Lectures que Windows réserve à l'administrateur : normales avec un compte
 * ordinaire, elles sont nommées sans retirer la phrase de fin. */
const REFUS: ReadonlySet<string> = new Set(["accesRefuse", "tachesReservees"]);
const EXCLUSIONS_ANTIVIRUS = /\\Windows Defender\\Exclusions/i;

/** Clé de texte de ce qui a été refusé ; `module` n'est fourni que faute de
 * nom plus précis. */
export interface Reserve {
  quoi: "taches" | "exclusions" | "module";
  module: string | null;
}

function reserve(module: string, a: Avertissement): Reserve {
  if (a.code === "tachesReservees") return { quoi: "taches", module: null };
  if (EXCLUSIONS_ANTIVIRUS.test(a.chemin ?? "")) return { quoi: "exclusions", module: null };
  return { quoi: "module", module };
}

export interface NonLus {
  modules: string[];
  partiels: string[];
  protections: Element[];
  reserves: Reserve[];
}

/** Ce que Diwall n'a pas lu. Parties non lues, parties lues en partie et
 * protections non évaluées : tant qu'il y en a, on n'annonce pas « rien
 * d'inquiétant » sans réserve. Les `reserves` ne l'interdisent pas. */
export function nonLus(rapport: Rapport): NonLus {
  const modules = rapport.modules.filter((m) => m.statut.type === "echec" || m.statut.type === "annule").map((m) => m.module);
  // Une partie dont tous les avertissements sont des refus n'est pas en panne.
  const enPanne = (m: ResultatModule) => m.avertissements.length === 0 || m.avertissements.some((a) => !REFUS.has(a.code));
  const partiels = rapport.modules.filter((m) => m.statut.type === "partiel" && enPanne(m)).map((m) => m.module);
  const reserves = new Map<string, Reserve>();
  for (const m of rapport.modules) {
    for (const a of m.avertissements.filter((x) => REFUS.has(x.code))) {
      const r = reserve(m.module, a);
      // Une partie déjà nommée comme en panne ne l'est pas deux fois.
      if (r.quoi !== "module" || !partiels.includes(m.module)) reserves.set(`${r.quoi}:${r.module}`, r);
    }
  }
  const protections = rapport.modules.flatMap((m) => m.elements).filter((e) => estProtection(e.cle) && e.verdict === "nonEvalue");
  return { modules, partiels, protections, reserves: [...reserves.values()] };
}

const LANCES: ReadonlySet<Element["genre"]> = new Set(["entreeDemarrage", "tachePlanifiee", "service"]);

/** Programme lancé avec Windows que Diwall n'a pas su juger : il est nommé
 * dans le bilan. Une entrée désactivée ou dont le fichier n'existe plus ne
 * lance rien. */
export function lanceNonEvalue(e: Element): boolean {
  if (e.verdict !== "nonEvalue" || !LANCES.has(e.genre)) return false;
  const vaut = (nom: string, valeur: string | boolean) => {
    const v = e.attributs[nom];
    return (v?.type === "texte" || v?.type === "booleen") && v.valeur === valeur;
  };
  return !vaut("etat", "desactivee") && !vaut("typeDemarrage", "desactive") && !vaut("fichierPresent", false);
}

/** Service actif qui lance quelque chose que Diwall n'a pas su identifier :
 * aucun service de Windows ne démarre ainsi. Le nommer ne suffit pas, la
 * phrase de fin ne peut pas dire de fermer Diwall. */
export function serviceOpaque(e: Element): boolean {
  return e.genre === "service" && lanceNonEvalue(e) && e.motifs.some((m) => m.code === "lancementOpaque");
}

export type Ton = "calme" | "incomplet" | "sansUrgence" | "maintenant";

/** La phrase du bilan : son ton et le nombre qu'elle annonce. */
export function conclusion(points: Point[], incomplet: boolean): { ton: Ton; n: number; autres: number } {
  const presses = points.filter((p) => urgent(p.tete)).length;
  if (presses > 0) return { ton: "maintenant", n: presses, autres: points.length - presses };
  if (points.length > 0) return { ton: "sansUrgence", n: points.length, autres: 0 };
  return { ton: incomplet ? "incomplet" : "calme", n: 0, autres: 0 };
}

export const JOURS_RECENTS = 30;
const JOUR_MS = 86_400_000;

function dateDe(e: Element): string | null {
  const v = e.attributs["dateInstallation"] ?? e.attributs["dateFichier"];
  return v?.type === "texte" && /^\d{4}-\d{2}-\d{2}$/.test(v.valeur) ? v.valeur : null;
}

/** Installés ou mis à jour dans les 30 jours avant l'analyse, les plus
 * récents d'abord : répond à « qu'est-ce qui a changé ? » dès la première
 * analyse. La date est relevée sur le PC, sans analyse précédente. */
export function ajoutsRecents(elements: Element[], analyseMs: number): { point: Point; date: string }[] {
  const jour = (ms: number) => new Date(ms).toISOString().slice(0, 10);
  const debut = jour(analyseMs - JOURS_RECENTS * JOUR_MS);
  // Un jour de marge : dates en UTC, horloge locale.
  const fin = jour(analyseMs + JOUR_MS);
  const recents = elements
    .filter((e) => !estConteneur(e, elements))
    .flatMap((e) => {
      const date = dateDe(e);
      return date !== null && date >= debut && date <= fin ? [{ e, date }] : [];
    })
    .sort((a, b) => b.date.localeCompare(a.date) || parLibelle(a.e, b.e));
  const dates = new Map(recents.map((r) => [r.e.cle, r.date]));
  return grouper(recents.map((r) => r.e)).map((point) => ({ point, date: dates.get(point.tete.cle) ?? "" }));
}
