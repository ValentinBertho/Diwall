<script setup lang="ts">
// Résultat d'une analyse : la vue choisie dans la barre latérale et, à
// droite, le volet de détail de l'élément sélectionné (maître/détail).
import { computed, nextTick, provide, ref, watch } from "vue";
import { CLE_NOUVEAUX } from "../lib/approbations";
import type { Element, ResultatAnalyse, Resume, Revue } from "../bindings";
import { estSection, type IdVue, type ResumeSection } from "../lib/sections";
import VoletDetail from "../composants/VoletDetail.vue";
import VueChangements from "../vues/VueChangements.vue";
import VueDecisions from "../vues/VueDecisions.vue";
import VueDetail from "../vues/VueDetail.vue";
import VueEnsemble from "../vues/VueEnsemble.vue";
import VueSection from "../vues/VueSection.vue";

const props = defineProps<{
  resultat: ResultatAnalyse;
  elements: Element[];
  sections: ResumeSection[];
  vue: IdVue;
  historique: Resume | null;
  occupe?: boolean;
  /** Change après chaque action : recharge la liste des actions. */
  versionActions: number;
  /** Nombre d'analyses conservées (cahier 1.4). */
  conservation: number;
}>();
defineEmits<{
  naviguer: [vue: IdVue];
  approuver: [cle: string];
  retirerApprobation: [cle: string];
  revue: [revue: Revue];
  resultat: [r: ResultatAnalyse];
  conservation: [n: number];
}>();

const contenu = ref<HTMLElement | null>(null);
const selection = ref<string | null>(null);
const element = computed(() => props.elements.find((e) => e.cle === selection.value) ?? null);
const ecart = computed(() => (props.resultat.suivi.type === "ecart" ? props.resultat.suivi.ecart : null));
const nouveaux = computed(() => {
  const m = new Map<string, "nouveau" | "modifie">();
  for (const c of ecart.value?.changements ?? []) {
    if (c.nature === "ajout") m.set(c.cle, "nouveau");
    else if (c.nature === "modification") m.set(c.cle, "modifie");
  }
  return m;
});
provide(CLE_NOUVEAUX, nouveaux);
const section = computed(() => (estSection(props.vue) ? props.vue : null));

watch(
  () => props.vue,
  () => {
    selection.value = null;
    contenu.value?.scrollTo({ top: 0 });
  },
);

function selectionner(e: Element) {
  selection.value = e.cle;
}

async function fermer() {
  const cle = selection.value;
  selection.value = null;
  await nextTick();
  // Le focus revient sur la ligne d'origine, si elle est encore affichée.
  const ligne = [...(contenu.value?.querySelectorAll<HTMLElement>("[data-cle]") ?? [])].find((n) => n.dataset.cle === cle);
  ligne?.focus();
}
</script>

<template>
  <div :class="['resultat', { avecVolet: element }]" @keydown.esc="element && fermer()">
    <main ref="contenu" class="contenu">
      <VueEnsemble
        v-if="vue === 'apercu'"
        :resultat="resultat"
        :elements="elements"
        :selection="selection"
        @naviguer="$emit('naviguer', $event)"
        @selectionner="selectionner"
      />
      <VueChangements
        v-else-if="vue === 'changements'"
        :resultat="resultat"
        :elements="elements"
        :historique="historique"
        :selection="selection"
        :conservation="conservation"
        @selectionner="selectionner"
        @resultat="$emit('resultat', $event)"
        @conservation="$emit('conservation', $event)"
      />
      <VueDetail v-else-if="vue === 'detail'" :resultat="resultat" :elements="elements" :sections="sections" @naviguer="$emit('naviguer', $event)" />
      <VueDecisions
        v-else-if="vue === 'decisions'"
        :resultat="resultat"
        :occupe="occupe"
        :version-actions="versionActions"
        @retirer-approbation="$emit('retirerApprobation', $event)"
        @resultat="$emit('resultat', $event)"
        @revue="$emit('revue', $event)"
      />
      <VueSection
        v-else-if="section"
        :key="section"
        :section="section"
        :resume="sections.find((s) => s.id === section)"
        :elements="elements"
        :selection="selection"
        @selectionner="selectionner"
        @retour="$emit('naviguer', 'detail')"
      />
    </main>
    <VoletDetail
      v-if="element"
      :key="element.cle"
      :element="element"
      :elements="elements"
      :ecart="ecart"
      :occupe="occupe"
      @fermer="fermer"
      @approuver="$emit('approuver', $event)"
      @retirer-approbation="$emit('retirerApprobation', $event)"
      @revue="$emit('revue', $event)"
    />
  </div>
</template>

<style scoped>
.resultat { display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); min-height: 0; height: 100%; }
.resultat.avecVolet { grid-template-columns: minmax(0, 1fr) var(--pane-w); }
.contenu { overflow: auto; padding: 28px 32px 40px; min-width: 0; }
@media (max-width: 1180px) {
  .resultat.avecVolet { grid-template-columns: minmax(0, 1fr) 380px; }
  .contenu { padding: 20px 20px 32px; }
}
/* Texte agrandi ou petite fenêtre : le volet couvre la liste, qui revient en
 * le fermant. */
@media (max-width: 860px) {
  .resultat.avecVolet { grid-template-columns: minmax(0, 1fr); }
  .avecVolet .contenu { display: none; }
}
</style>
