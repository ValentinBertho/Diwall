// Liste des éléments reconnus (cahier 1.3) : logique pure.
import type { EtatReconnu, ReconnuVue } from "../bindings";
import { libelleReglage } from "./reglages";
import { sectionDuGenre } from "./sections";
import { t } from "./i18n";

/** Libellé affiché : traduit pour un réglage, sinon le libellé gardé, sinon la clé. */
export function libelleReconnu(r: ReconnuVue): string {
  const l = r.libelle ?? r.cle;
  return r.genre === "reglageSysteme" ? libelleReglage(l) : l;
}

/** Section d'origine (« Extensions », « Démarrage »…), vide si inconnue. */
export function sectionReconnu(r: ReconnuVue): string {
  return r.genre ? t(`section.${sectionDuGenre(r.genre)}`) : "";
}

export function classeEtat(e: EtatReconnu): string {
  return e === "modifie" ? "statut-aVerifier" : e === "enVigueur" ? "statut-ok" : "statut-nonEvalue";
}

/** Filtre texte simple sur libellé, section et note. */
export function filtrer(liste: ReconnuVue[], recherche: string): ReconnuVue[] {
  const q = recherche.trim().toLocaleLowerCase();
  if (!q) return liste;
  return liste.filter((r) =>
    [libelleReconnu(r), sectionReconnu(r), r.note ?? ""].some((x) => x.toLocaleLowerCase().includes(q)),
  );
}
