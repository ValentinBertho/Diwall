<script setup lang="ts">
// Une section (Extensions, Démarrage, Système…) : en-tête, barre de
// filtres, tableau dense triable.
import { computed, toRef } from "vue";
import type { Element } from "../bindings";
import { useTableau } from "../composables/useTableau";
import { t } from "../lib/i18n";
import { elementsDeSection, type IdSection, type ResumeSection } from "../lib/sections";
import { colonnes } from "../lib/tableau";
import BarreFiltres from "../composants/BarreFiltres.vue";
import TableauElements from "../composants/TableauElements.vue";

const props = defineProps<{ section: IdSection; resume: ResumeSection | undefined; elements: Element[]; selection: string | null }>();
defineEmits<{ selectionner: [e: Element] }>();

const source = computed(() => elementsDeSection(props.elements, props.section));
const cols = computed(() => colonnes(props.section));
const { filtre, tri, lignes, lieux, filtreActif, reinitialiser, trierPar } = useTableau(source, cols, toRef(props, "elements"));
</script>

<template>
  <div class="vue">
    <header class="tete">
      <h1>{{ t(`section.${section}`) }}</h1>
      <p class="secondaire">{{ t(`sectionDescription.${section}`) }}</p>
    </header>

    <BarreFiltres
      :filtre="filtre"
      :lieux="lieux"
      :affiches="lignes.length"
      :total="source.length"
      :actif="filtreActif"
      @reinitialiser="reinitialiser"
    />

    <TableauElements
      v-if="lignes.length > 0"
      :lignes="lignes"
      :colonnes="cols"
      :elements="elements"
      :tri="tri"
      :selection="selection"
      :libelle="t(`section.${section}`)"
      @trier="trierPar"
      @selectionner="$emit('selectionner', $event)"
    />
    <div v-else class="vide surface">
      <p class="secondaire">{{ source.length === 0 ? t("liste.vide") : t("liste.aucun") }}</p>
      <button v-if="filtreActif" type="button" @click="reinitialiser">{{ t("liste.reinitialiser") }}</button>
    </div>
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 12px; align-content: start; }
.tete { margin-bottom: 4px; }
.vide { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 16px; }
</style>
