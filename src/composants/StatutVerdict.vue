<script setup lang="ts">
// Statut d'un élément : icône colorée + libellé, jamais la couleur seule.
import type { Verdict } from "../bindings";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import type { NomIcone } from "./icones/traces";

defineProps<{ verdict: Verdict }>();

const ICONES: Record<Verdict, NomIcone> = {
  aRetirer: "erreur",
  aVerifier: "attention",
  ok: "ok",
  nonEvalue: "neutre",
};
</script>

<template>
  <span :class="['statut', `statut-${verdict}`]">
    <Icone :nom="ICONES[verdict]" />
    <span class="libelle">{{ t(`verdict.${verdict}`) }}</span>
  </span>
</template>

<style scoped>
.statut { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
.statut-ok .libelle, .statut-nonEvalue .libelle { color: var(--texte); }
.statut-aVerifier .libelle, .statut-aRetirer .libelle { font-weight: 600; }
</style>
