<script setup lang="ts">
// VIG-54 : confirmation de « Tout effacer ». Le bouton par défaut est
// « Annuler » ; l'effacement ne touche que le dossier de données de Diwall.
import { onMounted, ref } from "vue";
import { t } from "../lib/i18n";

defineProps<{ enCours: boolean }>();
const emit = defineEmits<{ fermer: []; confirmer: [] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const annuler = ref<HTMLButtonElement | null>(null);

onMounted(() => {
  dialogue.value?.showModal();
  annuler.value?.focus();
});
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-effacer" aria-describedby="texte-effacer" @close="emit('fermer')">
    <h2 id="titre-effacer">{{ t("effacer.titre") }}</h2>
    <p id="texte-effacer">{{ t("effacer.texte") }}</p>
    <p>{{ t("effacer.sauvegardes") }}</p>
    <p><strong>{{ t("effacer.irreversible") }}</strong></p>
    <p v-if="enCours" role="status">{{ t("effacer.enCours") }}</p>
    <div class="boutons">
      <button type="button" class="danger" :disabled="enCours" @click="emit('confirmer')">{{ t("effacer.confirmer") }}</button>
      <button ref="annuler" type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("effacer.annuler") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
dialog {
  width: min(480px, calc(100vw - 48px));
  padding: 0;
  border: 1px solid var(--bordure-forte);
  border-radius: var(--rayon-surface);
  background: var(--surface);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.3); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 12px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
p strong { color: var(--texte); }
.boutons {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
  margin-top: 12px;
  padding: 20px 24px;
  background: var(--surface-2);
  border-top: 1px solid var(--bordure);
}
.boutons button { min-width: 120px; justify-content: center; }
.danger { background: var(--critique); border-color: var(--critique); color: #fff; }
.danger:hover:not(:disabled) { filter: brightness(1.08); }
</style>
