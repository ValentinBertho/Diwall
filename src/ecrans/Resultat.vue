<script setup lang="ts">
// Rapport : verdict d'abord, puis ce qui demande attention, ce qui a
// changé, l'inventaire replié et les notes techniques. Le détail d'un
// élément s'ouvre dans un panneau latéral.
import { computed, nextTick, ref } from "vue";
import type { Element, ResultatAnalyse } from "../bindings";
import DepuisDerniereAnalyse from "../composants/DepuisDerniereAnalyse.vue";
import EnTeteVerdict from "../composants/EnTeteVerdict.vue";
import Inventaire from "../composants/Inventaire.vue";
import NotesTechniques from "../composants/NotesTechniques.vue";
import PanneauDetail from "../composants/PanneauDetail.vue";
import PointsAExaminer from "../composants/PointsAExaminer.vue";
import { compteVerdicts, pointsAExaminer } from "../lib/rapport";

const props = defineProps<{ resultat: ResultatAnalyse }>();
defineEmits<{ relancer: [] }>();

const rapport = computed(() => props.resultat.rapport);
const elements = computed(() => rapport.value.modules.flatMap((m) => m.elements));
const points = computed(() => pointsAExaminer(elements.value));
// Au moins un élément jugé : sinon « rien à examiner » serait trompeur.
const evalue = computed(() => {
  const c = compteVerdicts(elements.value);
  return c.ok + c.aVerifier + c.aRetirer > 0;
});

const selection = ref<Element | null>(null);
let declencheur: HTMLElement | null = null;

function ouvrir(e: Element, depuis: HTMLElement) {
  declencheur = depuis;
  selection.value = e;
}

async function fermer() {
  selection.value = null;
  await nextTick();
  declencheur?.focus();
}
</script>

<template>
  <article>
    <EnTeteVerdict :rapport="rapport" :elements="elements" @relancer="$emit('relancer')" />
    <PointsAExaminer numero="01" :points="points" :elements="elements" :evalue="evalue" @ouvrir="ouvrir" />
    <DepuisDerniereAnalyse numero="02" :suivi="resultat.suivi" :avis="resultat.avis" :elements="elements" />
    <Inventaire numero="03" :elements="elements" @ouvrir="ouvrir" />
    <NotesTechniques numero="04" :modules="rapport.modules" />
    <PanneauDetail v-if="selection" :element="selection" :elements="elements" @fermer="fermer" />
  </article>
</template>
