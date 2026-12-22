<script setup lang="ts">
// Détail de l'analyse : l'inventaire complet par partie, et ce qui a été
// lu ou non.
import { computed } from "vue";
import type { Element, ResultatAnalyse } from "../bindings";
import { t } from "../lib/i18n";
import { compteVerdicts } from "../lib/rapport";
import type { IdSection, ResumeSection } from "../lib/sections";
import BarreStatuts from "../composants/BarreStatuts.vue";
import JournalAnalyse from "../composants/JournalAnalyse.vue";
import TuilesSections from "../composants/TuilesSections.vue";

const props = defineProps<{ resultat: ResultatAnalyse; elements: Element[]; sections: ResumeSection[] }>();
defineEmits<{ naviguer: [id: IdSection] }>();
const compte = computed(() => compteVerdicts(props.elements));
</script>

<template>
  <div class="vue">
    <header>
      <h1>{{ t("vue.detail") }}</h1>
      <p class="secondaire">{{ t("detailAnalyse.description") }}</p>
    </header>
    <BarreStatuts :compte="compte" />
    <TuilesSections :sections="sections" @choisir="$emit('naviguer', $event)" />
    <JournalAnalyse :modules="resultat.rapport.modules" :reputation="resultat.reputation" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 24px; align-content: start; }
h1 { font-size: 28px; line-height: 36px; margin-bottom: 4px; }
</style>
