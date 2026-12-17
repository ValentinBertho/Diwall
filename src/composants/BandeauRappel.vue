<script setup lang="ts">
// VIG-70 : bandeau sobre au lancement par la tâche mensuelle, et avis de la
// vérification de la tâche (réparée, emplacement temporaire, échec).
import { computed } from "vue";
import type { RappelVue } from "../bindings";
import { t } from "../lib/i18n";
import { messagesRappel } from "../lib/rappel";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ rappel: RappelVue }>();
defineEmits<{ fermer: [] }>();
const messages = computed(() => messagesRappel(props.rappel));
const alerte = computed(() => props.rappel.avis === "emplacementTemporaire" || props.rappel.avis === "echec");
</script>

<template>
  <div v-if="messages.length" :class="['bandeau', { partiel: alerte }]" role="status">
    <Icone :nom="alerte ? 'verif' : 'cloche'" :taille="20" :class="alerte ? 'attention' : 'accent'" />
    <ul>
      <li v-for="cle in messages" :key="cle">{{ t(cle) }}</li>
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
.bandeau > .icone { margin-top: 4px; }
ul { flex: 1; list-style: none; margin: 0; padding: 2px 0; }
li { padding: 2px 0; }
.accent { color: var(--accent); }
.attention { color: var(--warn); }
</style>
