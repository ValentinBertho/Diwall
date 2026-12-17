// Tableaux de l'interface : colonnes par section, tri, filtres. Fonctions
// pures ; les textes viennent de l'i18n.
import type { Element, Verdict } from "../bindings";
import { gravite } from "./ecart";
import { motifsAffiches, texteValeur } from "./elements";
import { t } from "./i18n";
import { ancetres, localisation, parLibelle } from "./rapport";
import { sectionDuGenre, type IdSection } from "./sections";

export interface Colonne {
  id: string;
  /** Clé i18n de l'en-tête. */
  titre: string;
  /** Texte de la cellule (et clé de tri, sauf pour le statut). */
  valeur: (e: Element, elements: Element[]) => string;
  mono?: boolean;
  /** Largeur CSS de la colonne (`grid-template-columns`). */
  largeur: string;
  /** Seconde ligne, en légende, sous la valeur (colonne Nom). */
  legende?: (e: Element, elements: Element[]) => string;
}

/** Texte d'un attribut, ou chaîne vide s'il est absent. */
export function texteAttribut(e: Element, nom: string): string {
  const v = e.attributs[nom];
  return v === undefined || v.type === "inconnu" ? "" : texteValeur(v, nom);
}

// Les minimums tiennent dans 1100 px de large avec le volet de détail
// ouvert : au-delà, les colonnes « fr » se partagent la place.
const STATUT: Colonne = { id: "statut", titre: "colonne.statut", valeur: (e) => t(`verdict.${e.verdict}`), largeur: "128px" };
const NOM: Colonne = { id: "nom", titre: "colonne.nom", valeur: (e) => e.libelle, largeur: "minmax(150px, 1.6fr)" };
/** Nom + emplacement en légende (navigateur · profil) : libère une colonne. */
const NOM_OU: Colonne = { ...NOM, legende: localisation };
/** Nom + nature en légende (tâche planifiée, service…). */
const NOM_TYPE: Colonne = { ...NOM, legende: (e) => t(`genre.${e.genre}`) };
const OU: Colonne = { id: "ou", titre: "colonne.ou", valeur: localisation, largeur: "minmax(120px, 1.1fr)" };
const TYPE: Colonne = { id: "type", titre: "colonne.type", valeur: (e) => t(`genre.${e.genre}`), largeur: "92px" };

const COLONNES: Record<IdSection | "apercu", Colonne[]> = {
  extensions: [
    STATUT,
    NOM_OU,
    { id: "source", titre: "colonne.source", valeur: (e) => texteAttribut(e, "source"), largeur: "minmax(130px, 1fr)" },
    { id: "version", titre: "colonne.version", valeur: (e) => texteAttribut(e, "version"), mono: true, largeur: "104px" },
  ],
  navigateurs: [
    STATUT,
    { ...NOM, titre: "colonne.profil", largeur: "minmax(120px, 0.9fr)" },
    {
      id: "navigateur",
      titre: "colonne.navigateur",
      // Le navigateur est le plus haut ancêtre (navigateur > profil).
      valeur: (e, elements) => ancetres(e, elements)[0]?.libelle ?? "",
      largeur: "96px",
    },
    { id: "accueil", titre: "attribut.pageAccueil", valeur: (e) => texteAttribut(e, "pageAccueil"), largeur: "minmax(140px, 1.2fr)" },
    { id: "moteur", titre: "attribut.moteurRecherche", valeur: (e) => texteAttribut(e, "moteurRecherche"), largeur: "minmax(120px, 1fr)" },
  ],
  raccourcis: [
    STATUT,
    NOM,
    { id: "emplacement", titre: "colonne.emplacement", valeur: (e) => texteAttribut(e, "emplacementRaccourci"), largeur: "minmax(110px, 0.8fr)" },
    { id: "cible", titre: "attribut.cible", valeur: (e) => texteAttribut(e, "cible"), largeur: "minmax(150px, 1.4fr)" },
    { id: "arguments", titre: "attribut.arguments", valeur: (e) => texteAttribut(e, "arguments"), mono: true, largeur: "minmax(120px, 1fr)" },
  ],
  telechargements: [
    STATUT,
    NOM,
    {
      id: "editeur",
      titre: "colonne.editeur",
      valeur: (e) => texteAttribut(e, "editeur") || texteAttribut(e, "signature"),
      largeur: "minmax(120px, 1fr)",
    },
    { id: "date", titre: "attribut.dateFichier", valeur: (e) => texteAttribut(e, "dateFichier"), mono: true, largeur: "110px" },
  ],
  demarrage: [
    STATUT,
    NOM_TYPE,
    { ...OU, titre: "colonne.emplacement", largeur: "minmax(130px, 1.4fr)" },
    {
      id: "editeur",
      titre: "colonne.editeur",
      // Éditeur vérifié par la signature, sinon l'état de la signature.
      valeur: (e) => texteAttribut(e, "editeur") || texteAttribut(e, "signature"),
      largeur: "minmax(100px, 0.9fr)",
    },
  ],
  accesDistance: [
    STATUT,
    NOM,
    { id: "sources", titre: "attribut.sources", valeur: (e) => texteAttribut(e, "sources"), largeur: "minmax(150px, 1.4fr)" },
    {
      id: "editeur",
      titre: "colonne.editeur",
      valeur: (e) => texteAttribut(e, "editeur") || texteAttribut(e, "signature"),
      largeur: "minmax(110px, 1fr)",
    },
    { id: "version", titre: "colonne.version", valeur: (e) => texteAttribut(e, "version"), mono: true, largeur: "96px" },
  ],
  logiciels: [
    STATUT,
    NOM_TYPE,
    {
      id: "editeur",
      titre: "colonne.editeur",
      // Service : éditeur vérifié par la signature, sinon l'état de la
      // signature. Programme : éditeur déclaré dans le registre.
      valeur: (e) =>
        e.genre === "programmeInstalle"
          ? texteAttribut(e, "editeurDeclare")
          : texteAttribut(e, "editeur") || texteAttribut(e, "signature"),
      largeur: "minmax(110px, 1fr)",
    },
    { id: "version", titre: "colonne.version", valeur: (e) => texteAttribut(e, "version"), mono: true, largeur: "96px" },
  ],
  comptes: [
    STATUT,
    NOM,
    { id: "administrateur", titre: "attribut.administrateur", valeur: (e) => texteAttribut(e, "administrateur"), largeur: "120px" },
    { id: "actif", titre: "attribut.compteActif", valeur: (e) => texteAttribut(e, "compteActif"), largeur: "96px" },
    { id: "origine", titre: "attribut.origine", valeur: (e) => texteAttribut(e, "origine"), largeur: "minmax(110px, 1fr)" },
  ],
  reglages: [
    STATUT,
    { ...NOM, largeur: "minmax(200px, 1.6fr)" },
    { id: "constat", titre: "colonne.constat", valeur: (e) => texteAttribut(e, "constat"), largeur: "minmax(130px, 1fr)" },
  ],
  systeme: [
    STATUT,
    NOM,
    { id: "build", titre: "colonne.build", valeur: (e) => texteAttribut(e, "build"), mono: true, largeur: "128px" },
    { id: "support", titre: "colonne.support", valeur: (e) => texteAttribut(e, "etatSupport"), largeur: "minmax(140px, 1fr)" },
    { id: "fin", titre: "colonne.finSupport", valeur: (e) => texteAttribut(e, "finSupport"), mono: true, largeur: "120px" },
  ],
  autres: [STATUT, NOM_OU, TYPE],
  // Vue d'ensemble : la raison courte sous le nom, le statut à droite.
  apercu: [
    { ...NOM, titre: "colonne.elementRaison", largeur: "minmax(220px, 1fr)", legende: (e, elements) => [raisonCourte(e), localisation(e, elements)].filter(Boolean).join(" · ") },
    { id: "categorie", titre: "colonne.categorie", valeur: (e) => t(`section.${sectionDuGenre(e.genre)}`), largeur: "minmax(130px, 170px)" },
    STATUT,
  ],
};

/** Raison du signalement en une ligne : le premier motif, s'il y en a. */
export function raisonCourte(e: Element): string {
  return motifsAffiches(e)[0]?.texte ?? "";
}

export function colonnes(id: IdSection | "apercu"): Colonne[] {
  return COLONNES[id];
}

export interface Tri {
  colonne: string;
  sens: "asc" | "desc";
}

/** Tri par défaut : les plus graves en tête, puis par nom. */
export const TRI_DEFAUT: Tri = { colonne: "statut", sens: "desc" };

const collation = new Intl.Collator("fr", { sensitivity: "base", numeric: true });

export function trier(lignes: Element[], cols: Colonne[], tri: Tri, elements: Element[]): Element[] {
  const col = cols.find((c) => c.id === tri.colonne);
  const signe = tri.sens === "asc" ? 1 : -1;
  return [...lignes].sort((a, b) => {
    let r = 0;
    if (tri.colonne === "statut") r = gravite(a.verdict) - gravite(b.verdict) || rangNonEvalue(a.verdict) - rangNonEvalue(b.verdict);
    else if (col) r = collation.compare(col.valeur(a, elements), col.valeur(b, elements));
    // À égalité, toujours par nom croissant : l'ordre reste stable.
    return signe * r || parLibelle(a, b);
  });
}

/** « Non évalué » après « OK » dans le tri par statut décroissant. */
function rangNonEvalue(v: Verdict): number {
  return v === "nonEvalue" ? 0 : 1;
}

/** Bascule le tri sur une colonne : même colonne → sens inverse ; autre
 * colonne → croissant (décroissant pour le statut, les graves d'abord). */
export function basculerTri(tri: Tri, colonne: string): Tri {
  if (tri.colonne === colonne) return { colonne, sens: tri.sens === "asc" ? "desc" : "asc" };
  return { colonne, sens: colonne === "statut" ? "desc" : "asc" };
}

export type FiltreStatut = "tous" | "attention" | "ok" | "nonEvalue";

export interface Filtre {
  texte: string;
  statut: FiltreStatut;
  /** Clé d'un conteneur : ne garder que ses descendants. */
  origine: string | null;
}

export const FILTRE_VIDE: Filtre = { texte: "", statut: "tous", origine: null };

function normaliser(s: string): string {
  return s.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
}

function statutRetenu(v: Verdict, f: FiltreStatut): boolean {
  if (f === "tous") return true;
  if (f === "attention") return gravite(v) > 0;
  return v === f;
}

/** Recherche sur le nom, l'emplacement, l'identifiant et le texte des
 * colonnes, sans tenir compte des accents ni de la casse. */
export function filtrer(lignes: Element[], f: Filtre, cols: Colonne[], elements: Element[]): Element[] {
  const texte = normaliser(f.texte.trim());
  return lignes
    .filter((e) => statutRetenu(e.verdict, f.statut))
    .filter((e) => f.origine === null || ancetres(e, elements).some((a) => a.cle === f.origine))
    .filter((e) => {
      if (texte === "") return true;
      const champs = [e.libelle, localisation(e, elements), texteAttribut(e, "id"), ...cols.map((c) => c.valeur(e, elements))];
      return champs.some((s) => normaliser(s).includes(texte));
    });
}

export interface Origine {
  cle: string;
  libelle: string;
  profondeur: number;
}

/** Conteneurs des lignes, proposés comme filtre d'emplacement, dans l'ordre
 * de l'arbre (« Google Chrome », puis « Google Chrome · Anne »). */
export function origines(lignes: Element[], elements: Element[]): Origine[] {
  const vus = new Map<string, Origine>();
  for (const e of lignes) {
    const chaine = ancetres(e, elements);
    chaine.forEach((a, i) => {
      if (!vus.has(a.cle)) {
        vus.set(a.cle, { cle: a.cle, libelle: chaine.slice(0, i + 1).map((x) => x.libelle).join(" · "), profondeur: i });
      }
    });
  }
  return [...vus.values()].sort((a, b) => collation.compare(a.libelle, b.libelle));
}
