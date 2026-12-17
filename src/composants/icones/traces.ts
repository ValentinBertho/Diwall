// Jeu d'icônes en trait, grille 24 × 24, trait de 1,6 px, extrémités et
// jointures arrondies (passation de design, docs/design). Une icône = le
// contenu SVG d'un <svg viewBox="0 0 24 24">. Constantes du code, jamais de
// texte venant de l'analyse : on peut les injecter telles quelles.
//
// Chaque statut a sa forme propre (cercle coché, cercle « ? », octogone,
// cercle pointillé) pour ne jamais porter le sens par la couleur seule.

import type { IdSection } from "../../lib/sections";

const ecran = '<rect x="3" y="4" width="18" height="12" rx="1.5"/><path d="M9 20h6M12 16v4"/>';
const bouclier = '<path d="M12 3l7 2.8v5.4c0 4.3-2.9 7.9-7 9.8-4.1-1.9-7-5.5-7-9.8V5.8z"/>';
const sortie = '<path d="M13.5 4.5H19.5v6M19.5 4.5l-8 8"/><path d="M17.5 14v5.5h-13v-13H10"/>';

export const TRACES = {
  // Statuts.
  ok: '<circle cx="12" cy="12" r="9"/><path d="M8 12.4l2.8 2.8L16.2 9.8"/>',
  verif: '<circle cx="12" cy="12" r="9"/><path d="M9.7 9.4a2.4 2.4 0 1 1 3.4 2.2c-.7.3-1.1.9-1.1 1.6v.3"/><path d="M12 16.6v.1"/>',
  retirer: '<path d="M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3z"/><path d="M12 7.6v5.2M12 16.3v.1"/>',
  na: '<circle cx="12" cy="12" r="9" stroke-dasharray="2.6 2.6"/><path d="M8.6 12h6.8"/>',
  info: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5.5M12 7.6v.1"/>',

  // Sections et vues.
  apercu: '<rect x="4" y="4" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1"/>',
  extension: '<path d="M5 8h3.2a2 2 0 1 1 3.6 0H15v3.2a2 2 0 1 1 0 3.6V18H5z"/>',
  demarrage: '<path d="M12 3.5v7.5"/><path d="M7 6.8a7.5 7.5 0 1 0 10 0"/>',
  accesDistance: ecran + '<path d="M11 8l4.5 1.6-2 .8-.8 2z"/>',
  systeme: ecran,
  logiciels: '<path d="M4 7.5 12 4l8 3.5v9L12 20l-8-3.5z"/><path d="M4 7.5l8 3.6 8-3.6M12 11.1V20"/>',
  reglages: '<path d="M4 7h9M17 7h3M15 5v4M4 17h3M11 17h9M9 15v4"/>',
  comptes: '<circle cx="12" cy="8.5" r="3.5"/><path d="M5 20a7 7 0 0 1 14 0"/>',
  navigateurs: '<circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3c-2.6 2.4-2.6 15.6 0 18M12 3c2.6 2.4 2.6 15.6 0 18"/>',
  raccourcis: '<path d="M5 19L19 5M10 5h9v9"/>',
  telechargements: '<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 20h14"/>',
  autres: '<path d="M5 7h14M5 12h14M5 17h14"/>',
  historique: '<path d="M4 12a8 8 0 1 0 2.4-5.7L4 8.6"/><path d="M4 4v4.6h4.6"/><path d="M12 8v4.2l2.8 1.8"/>',
  tache: '<circle cx="12" cy="12" r="9"/><path d="M12 7.5V12l3 1.8"/>',
  parc: '<rect x="2.5" y="5" width="12" height="9" rx="1.2"/><path d="M6 18h5M8.5 14v4"/><rect x="16.5" y="7" width="5" height="11" rx="1"/>',
  bouclier,
  bouclierOk: bouclier + '<path d="M9 12l2.2 2.2L15.2 10"/>',
  bouclierAlerte: bouclier + '<path d="M12 8v4.5M12 15.6v.1"/>',
  annuler: '<path d="M9 14L4.5 9.5 9 5"/><path d="M4.5 9.5H14a5.5 5.5 0 0 1 0 11h-3"/>',

  // Commandes.
  actualiser: '<path d="M19.5 12a7.5 7.5 0 1 1-2.2-5.3"/><path d="M19.5 4.5v4.6h-4.6"/>',
  options: '<path d="M6 12h.01M12 12h.01M18 12h.01" stroke-width="2.6"/>',
  document: '<path d="M14 3H6.5v18h11V6.5z"/><path d="M14 3v3.5h3.5M9.5 12.5h5M9.5 16h5"/>',
  chevronDroite: '<path d="M9.5 6l6 6-6 6"/>',
  chevronBas: '<path d="M6 9.5l6 6 6-6"/>',
  chevronHaut: '<path d="M6 14.5l6-6 6 6"/>',
  externe: sortie,
  lien: sortie,
  fermer: '<path d="M6 6l12 12M18 6L6 18"/>',
  cadenas: '<rect x="5" y="11" width="14" height="9.5" rx="2"/><path d="M8.5 11V8a3.5 3.5 0 0 1 7 0v3"/>',
  dossier: '<path d="M3.5 6.5a1.5 1.5 0 0 1 1.5-1.5h4.5l2 2.2H19a1.5 1.5 0 0 1 1.5 1.5v9.3A1.5 1.5 0 0 1 19 19.5H5A1.5 1.5 0 0 1 3.5 18z"/>',
  plus: '<path d="M12 5v14M5 12h14"/>',
  moins: '<path d="M5 12h14"/>',
  modifie: '<path d="M15.5 4.5l4 4L9 19H5v-4z"/>',
  recherche: '<circle cx="11" cy="11" r="6.5"/><path d="M16 16l4 4"/>',
  coche: '<path d="M5 12.5l4.5 4.5L19 7.5"/>',
  cloche: '<path d="M6 16.5V11a6 6 0 1 1 12 0v5.5l1.5 1.5h-15z"/><path d="M10 20.5h4"/>',
  oeil: '<path d="M2.5 12s3.5-6.5 9.5-6.5 9.5 6.5 9.5 6.5-3.5 6.5-9.5 6.5S2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>',
  cle: '<circle cx="8" cy="12" r="3.5"/><path d="M11.5 12H21M17.5 12v3M20.5 12v2.5"/>',
  copier: '<rect x="8.5" y="8.5" width="11" height="11" rx="1.5"/><path d="M5 15V5.5A1 1 0 0 1 6 4.5h9.5"/>',
  corbeille: '<path d="M4.5 7h15M9.5 7V4.5h5V7M6.5 7l1 13h9l1-13M10 11v5.5M14 11v5.5"/>',

  // Anciens noms, conservés : « attention » n'est plus un triangle (une
  // vérification est une question, pas une alerte), « erreur » est l'octogone.
  attention: '<circle cx="12" cy="12" r="9"/><path d="M9.7 9.4a2.4 2.4 0 1 1 3.4 2.2c-.7.3-1.1.9-1.1 1.6v.3"/><path d="M12 16.6v.1"/>',
  erreur: '<path d="M8.3 3h7.4L21 8.3v7.4L15.7 21H8.3L3 15.7V8.3z"/><path d="M12 7.6v5.2M12 16.3v.1"/>',
  neutre: '<circle cx="12" cy="12" r="9" stroke-dasharray="2.6 2.6"/><path d="M8.6 12h6.8"/>',
} as const;

export type NomIcone = keyof typeof TRACES;

/** Icône de chaque verdict (forme propre à chacun). */
export const ICONE_VERDICT = { ok: "ok", aVerifier: "verif", aRetirer: "retirer", nonEvalue: "na" } as const;

/** Icône de chaque section (navigation, rapport exporté). */
export const ICONE_SECTION: Record<IdSection, NomIcone> = {
  extensions: "extension",
  navigateurs: "navigateurs",
  raccourcis: "raccourcis",
  telechargements: "telechargements",
  demarrage: "demarrage",
  accesDistance: "accesDistance",
  logiciels: "logiciels",
  comptes: "comptes",
  reglages: "reglages",
  systeme: "systeme",
  autres: "autres",
};
