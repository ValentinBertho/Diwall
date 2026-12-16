// Jeu d'icônes maison, grille 20 × 20, trait de 1,5 px, extrémités
// arrondies. Une icône = une liste de tracés SVG. Pas de dépendance
// externe : quelques dizaines de tracés suffisent.

const cercle = "M10 17a7 7 0 1 0 0-14 7 7 0 0 0 0 14Z";
const bouclier = "M10 2.6 4 4.9v4.6c0 3.8 2.5 6.6 6 7.9 3.5-1.3 6-4.1 6-7.9V4.9L10 2.6Z";

export const TRACES = {
  bouclier: [bouclier],
  bouclierOk: [bouclier, "M7.4 10.1l1.9 1.9 3.4-3.6"],
  bouclierAlerte: [bouclier, "M10 6.6v4", "M10 13.3v.05"],
  attention: ["M10 3.3 2.7 16.3h14.6L10 3.3Z", "M10 8.2v3.6", "M10 14.1v.05"],
  erreur: [cercle, "M7.6 7.6l4.8 4.8", "M12.4 7.6l-4.8 4.8"],
  ok: [cercle, "M7.1 10.2l2 2 3.8-4"],
  info: [cercle, "M10 9.2v4.3", "M10 6.7v.05"],
  neutre: [cercle, "M7.2 10h5.6"],
  apercu: ["M3.5 3.5h5v5h-5z", "M11.5 3.5h5v5h-5z", "M3.5 11.5h5v5h-5z", "M11.5 11.5h5v5h-5z"],
  extension: ["M4.5 6h3a2 2 0 1 1 4 0h3v3a2 2 0 1 1 0 4v3h-10z"],
  demarrage: ["M10 3v6.2", "M6.3 5.4a6 6 0 1 0 7.4 0"],
  tache: [cercle, "M10 6.4V10l2.4 1.5"],
  accesDistance: ["M3.5 4h9a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Z", "M5.5 15h5", "M8 12v3", "M12.5 12.5l4.5 1.8-1.9.7-.7 1.9z"],
  lien: ["M11.5 3.5h5v5", "M16.5 3.5 9.5 10.5", "M14 11.5v4a1 1 0 0 1-1 1H4.5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h4"],
  corbeille: ["M3.5 6h13", "M8 6V4h4v2", "M5.2 6l.8 10.5h8l.8-10.5", "M8.5 9v4.5", "M11.5 9v4.5"],
  systeme: ["M4 4h12a1 1 0 0 1 1 1v8a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1Z", "M7.5 16.6h5", "M10 14v2.6"],
  historique: ["M3.6 10a6.4 6.4 0 1 0 1.9-4.5", "M3.4 3.4v2.8h2.8", "M10 6.8V10l2.2 1.4"],
  logiciels: ["M3.5 6.5 10 3.5l6.5 3v7L10 16.5l-6.5-3z", "M3.5 6.5 10 9.6l6.5-3.1", "M10 9.6v6.9"],
  navigateurs: [cercle, "M3 10h14", "M10 3c-2.2 2-2.2 12 0 14", "M10 3c2.2 2 2.2 12 0 14"],
  raccourcis: ["M4 16 16 4", "M9 4h7v7"],
  telechargements: ["M10 3.5v9", "M6.3 8.8 10 12.5l3.7-3.7", "M4 16.5h12"],
  comptes: ["M10 9.5a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z", "M4.5 16.5a5.5 5.5 0 0 1 11 0"],
  reglages: ["M4 6h7", "M15 6h1", "M13 4.5v3", "M4 14h2", "M10 14h6", "M8 12.5v3"],
  autres: ["M4 5.5h12", "M4 10h12", "M4 14.5h12"],
  recherche: ["M8.6 14.2a5.6 5.6 0 1 0 0-11.2 5.6 5.6 0 0 0 0 11.2Z", "M12.7 12.7 17 17"],
  fermer: ["M5.5 5.5l9 9", "M14.5 5.5l-9 9"],
  chevronDroite: ["M8 5l5 5-5 5"],
  chevronBas: ["M5.5 8l4.5 4.5L14.5 8"],
  chevronHaut: ["M5.5 12 10 7.5l4.5 4.5"],
  copier: ["M7.5 7.5h8a1 1 0 0 1 1 1v7.5a1 1 0 0 1-1 1h-8a1 1 0 0 1-1-1V8.5a1 1 0 0 1 1-1Z", "M4 12.5V4a1 1 0 0 1 1-1h8"],
  plus: ["M10 4.5v11", "M4.5 10h11"],
  moins: ["M4.5 10h11"],
  modifie: ["M12.4 4.6l3 3L7.3 15.7H4.3v-3z"],
  options: ["M5 10h.01", "M10 10h.01", "M15 10h.01"],
  actualiser: ["M16.2 10a6.2 6.2 0 1 1-1.8-4.4", "M16.4 3.4v3h-3"],
  cle: ["M7 12.8a3.6 3.6 0 1 1 0-7.2 3.6 3.6 0 0 1 0 7.2Z", "M10.4 9.2h6.1v2.3", "M14 9.2v2"],
  externe: ["M11.5 3.5h5v5", "M16.5 3.5 9.5 10.5", "M14.5 11.5v4a1 1 0 0 1-1 1h-9a1 1 0 0 1-1-1v-9a1 1 0 0 1 1-1h4"],
  document: ["M5.5 3h6l3 3v11h-9z", "M11.5 3v3h3", "M7.8 10h4.4", "M7.8 13h4.4"],
  dossier: ["M3 5.5h5l1.5 1.8H17v8.7H3z"],
  parc: ["M2.5 4h9v6.5h-9z", "M5 13h4", "M7 10.5V13", "M13.5 7.5h4V14h-4z", "M14.8 16h1.4"],
} as const;

export type NomIcone = keyof typeof TRACES;
