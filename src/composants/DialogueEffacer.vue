<script setup lang="ts">
// VIG-54 : confirmation de « Tout effacer ». Le bouton par défaut est
// « Annuler » ; l'effacement ne touche que le dossier de données de Diwall.
import { onMounted, ref } from "vue";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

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
    <p id="texte-effacer" class="consequence"><Icone nom="retirer" :taille="20" class="crit" />{{ t("effacer.texte") }}</p>
    <p class="encart"><Icone nom="annuler" class="accent" />{{ t("effacer.sauvegardes") }}</p>
    <p class="definitif">{{ t("effacer.irreversible") }}</p>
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
  border: 1px solid var(--line);
  border-radius: var(--radius-dialog);
  background: var(--surface);
  box-shadow: var(--shadow-dialog);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.35); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 12px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
.consequence { display: flex; gap: 10px; align-items: flex-start; color: var(--text); }
.consequence .icone { flex: none; }
.crit { color: var(--crit); }
.encart { display: flex; gap: 10px; align-items: flex-start; padding: 12px 14px; border-radius: var(--radius-card); background: var(--accent-soft); color: var(--text); font-size: 13px; }
.encart .icone { flex: none; margin-top: 2px; }
.accent { color: var(--accent); }
.definitif { color: var(--crit); font-weight: 600; }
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
</style>
