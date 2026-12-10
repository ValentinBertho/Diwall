<script setup lang="ts">
// Changements depuis la dernière analyse, selon l'état du suivi : écart
// (nouveautés, éventuellement limitées), première analyse, analyse non
// enregistrée, historique indisponible.
import { computed } from "vue";
import type { Element, Suivi } from "../bindings";
import { nouveautes } from "../lib/ecart";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import ListeChangements from "./ListeChangements.vue";

const props = defineProps<{ suivi: Suivi; elements: Element[]; limite?: number; selection?: string | null }>();
defineEmits<{ selectionner: [e: Element] }>();

const liste = computed(() => {
  if (props.suivi.type !== "ecart") return [];
  const n = nouveautes(props.suivi.ecart);
  return props.limite === undefined ? n : n.slice(0, props.limite);
});
</script>

<template>
  <template v-if="suivi.type === 'ecart'">
    <ListeChangements
      v-if="liste.length > 0"
      :changements="liste"
      :elements="elements"
      :selection="selection"
      :libelle="t('apercu.changements')"
      @selectionner="$emit('selectionner', $event)"
    />
    <p v-else class="message surface secondaire"><Icone nom="ok" class="ok" />{{ t("changements.aucun") }}</p>
  </template>
  <div v-else class="message surface">
    <Icone nom="info" class="info" />
    <div>
      <p>{{ t(`ecart.${suivi.type}.titre`) }}</p>
      <p class="secondaire">{{ t(`ecart.${suivi.type}.texte`) }}</p>
    </div>
  </div>
</template>

<style scoped>
.message { display: flex; align-items: flex-start; gap: 8px; padding: 12px 16px; }
.message .icone { margin-top: 2px; }
.ok { color: var(--succes); }
.info { color: var(--accent); }
</style>
