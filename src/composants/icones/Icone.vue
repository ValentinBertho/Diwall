<script setup lang="ts">
// Icône décorative : toujours accompagnée d'un libellé lisible ailleurs.
import { computed } from "vue";
import { TRACES, type NomIcone } from "./traces";

const props = withDefaults(defineProps<{ nom: NomIcone; taille?: number }>(), { taille: 16 });
const traces = computed(() => TRACES[props.nom]);
// Les points (« ⋯ ») ont besoin d'un trait plus épais pour se voir.
const epaisseur = computed(() => (props.nom === "options" ? 2.4 : 1.5));
</script>

<template>
  <svg
    class="icone"
    :width="taille"
    :height="taille"
    viewBox="0 0 20 20"
    fill="none"
    stroke="currentColor"
    :stroke-width="epaisseur"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
  >
    <path v-for="(d, i) in traces" :key="i" :d="d" />
  </svg>
</template>

<style scoped>
.icone { flex: none; display: block; }
</style>
