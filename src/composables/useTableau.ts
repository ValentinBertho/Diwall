// État d'un tableau filtrable et triable : filtre, tri, lignes visibles,
// emplacements proposés. Le calcul reste dans `lib/tableau.ts` (pur, testé).
import { computed, reactive, ref, type Ref } from "vue";
import type { Element } from "../bindings";
import { filtrer, FILTRE_VIDE, origines, trier, TRI_DEFAUT, basculerTri, type Colonne, type Filtre, type Tri } from "../lib/tableau";

export function useTableau(source: Ref<Element[]>, colonnes: Ref<Colonne[]>, elements: Ref<Element[]>) {
  const filtre = reactive<Filtre>({ ...FILTRE_VIDE });
  const tri = ref<Tri>({ ...TRI_DEFAUT });

  const lignes = computed(() =>
    trier(filtrer(source.value, filtre, colonnes.value, elements.value), colonnes.value, tri.value, elements.value),
  );
  const lieux = computed(() => origines(source.value, elements.value));
  const filtreActif = computed(() => filtre.texte.trim() !== "" || filtre.statut !== "tous" || filtre.origine !== null);

  function reinitialiser() {
    Object.assign(filtre, FILTRE_VIDE);
  }

  function trierPar(colonne: string) {
    tri.value = basculerTri(tri.value, colonne);
  }

  return { filtre, tri, lignes, lieux, filtreActif, reinitialiser, trierPar };
}
