<script setup lang="ts">
// Mes décisions : ce que l'utilisateur a reconnu (cahier 1.3) et ce que
// Diwall a modifié à sa demande (VIG-23, VIG-15), sur une seule page.
import type { ResultatAnalyse, Revue } from "../bindings";
import { t } from "../lib/i18n";
import VueActions from "./VueActions.vue";
import VueReconnus from "./VueReconnus.vue";

defineProps<{ resultat: ResultatAnalyse; occupe?: boolean; versionActions: number }>();
defineEmits<{ retirerApprobation: [cle: string]; resultat: [r: ResultatAnalyse]; revue: [r: Revue] }>();
</script>

<template>
  <div class="vue">
    <header>
      <h1>{{ t("vue.decisions") }}</h1>
      <p class="secondaire">{{ t("decisions.description") }}</p>
    </header>
    <VueReconnus :resultat="resultat" :occupe="occupe" @retirer-approbation="$emit('retirerApprobation', $event)" @resultat="$emit('resultat', $event)" />
    <VueActions :version="versionActions" :occupe="occupe" @revue="$emit('revue', $event)" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 36px; align-content: start; }
h1 { font-size: 28px; line-height: 36px; margin-bottom: 4px; }
</style>
