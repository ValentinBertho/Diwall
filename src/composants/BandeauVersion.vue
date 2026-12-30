<script setup lang="ts">
// Version de Diwall plus récente, connue par la liste signée que
// l'utilisateur a téléchargée. Diwall ne télécharge pas l'exe : le bouton
// ouvre la page du site dans le navigateur.
import { ref } from "vue";
import { commands } from "../bindings";
import { langueCourante, t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

defineProps<{ version: string }>();
defineEmits<{ fermer: [] }>();
const echec = ref(false);

async function ouvrir() {
  const r = await commands.ouvrirLien(langueCourante() === "en" ? "telechargerDiwallAnglais" : "telechargerDiwall");
  echec.value = r.status === "error";
}
</script>

<template>
  <div class="bandeau" role="status">
    <Icone nom="info" :taille="20" class="accent" />
    <p>
      {{ t("nouvelleVersion.texte", { v: version }) }}
      <span v-if="echec" class="echec">{{ t("nouvelleVersion.echec") }}</span>
    </p>
    <button type="button" @click="ouvrir">{{ t("nouvelleVersion.bouton") }}</button>
    <button type="button" class="discret icone-seule" :aria-label="t('detail.fermer')" :title="t('detail.fermer')" @click="$emit('fermer')">
      <Icone nom="fermer" />
    </button>
  </div>
</template>

<style scoped>
.bandeau {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 16px 32px 0;
  padding: 10px 8px 10px 16px;
  border-radius: var(--radius-card);
  background: var(--accent-soft);
}
p { flex: 1; min-width: 0; }
.accent { color: var(--accent); }
.echec { color: var(--crit); }
@media (max-width: 860px) {
  .bandeau { flex-wrap: wrap; margin: 12px 20px 0; }
  p { flex-basis: calc(100% - 80px); order: 0; }
  .icone-seule { order: 1; }
  .bandeau > button:not(.icone-seule) { order: 2; margin-left: 28px; }
}
</style>
