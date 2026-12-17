<script setup lang="ts">
// VIG-14 : résultat de la vérification des retraits demandés, affiché après
// l'analyse qui suit la demande.
import type { VerificationRetraits } from "../bindings";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

defineProps<{ verification: VerificationRetraits }>();
defineEmits<{ fermer: [] }>();
</script>

<template>
  <div :class="['bandeau', { partiel: verification.toujoursPresentes.length > 0 }]" role="status">
    <ul>
      <li v-for="d in verification.retirees" :key="`r-${d.cle}`">
        <Icone nom="ok" class="ok" />
        <span>{{ t("retrait.confirme", { nom: d.libelle, lieu: d.lieu }) }}</span>
      </li>
      <li v-for="d in verification.toujoursPresentes" :key="`p-${d.cle}`">
        <Icone nom="verif" class="attention" />
        <span>{{ t("retrait.toujoursPresente", { nom: d.libelle, lieu: d.lieu }) }}</span>
      </li>
    </ul>
    <button type="button" class="discret icone-seule" :aria-label="t('detail.fermer')" :title="t('detail.fermer')" @click="$emit('fermer')">
      <Icone nom="fermer" />
    </button>
  </div>
</template>

<style scoped>
.bandeau {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin: 16px 32px 0;
  padding: 10px 8px 10px 16px;
  border-radius: var(--radius-card);
  background: var(--accent-soft);
}
.bandeau.partiel { background: var(--warn-soft); }
ul { flex: 1; list-style: none; margin: 0; padding: 0; }
li { display: flex; gap: 8px; align-items: flex-start; padding: 4px 0; }
li .icone { margin-top: 2px; }
.ok { color: var(--ok); }
.attention { color: var(--warn); }
</style>
