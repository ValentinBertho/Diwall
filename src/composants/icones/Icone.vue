<script setup lang="ts">
// Icône décorative : toujours accompagnée d'un libellé lisible ailleurs.
// Le contenu SVG vient d'une constante du code (traces.ts), jamais de
// l'analyse : v-html ne reçoit aucune donnée extérieure.
import { computed } from "vue";
import { TRACES, type NomIcone } from "./traces";

const props = withDefaults(defineProps<{ nom: NomIcone; taille?: number; trait?: number }>(), { taille: 16, trait: 1.6 });
const contenu = computed(() => TRACES[props.nom]);
</script>

<template>
  <!-- eslint-disable-next-line vue/no-v-html -->
  <svg
    class="icone"
    :width="taille"
    :height="taille"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    :stroke-width="trait"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
    v-html="contenu"
  />
</template>

<style scoped>
.icone { flex: none; display: block; }
</style>
