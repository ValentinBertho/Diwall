<script setup lang="ts">
// VIG-70 : activation du rappel mensuel, toujours à l'initiative de
// l'utilisateur. La phrase dit exactement ce que Diwall va créer.
import { onMounted, ref } from "vue";
import type { RappelVue } from "../bindings";
import { t } from "../lib/i18n";

defineProps<{ rappel: RappelVue; enCours: boolean; erreur: string | null }>();
const emit = defineEmits<{ fermer: []; definir: [actif: boolean] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const fermer = ref<HTMLButtonElement | null>(null);

onMounted(() => {
  dialogue.value?.showModal();
  fermer.value?.focus();
});
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-rappel" aria-describedby="texte-rappel" @close="emit('fermer')">
    <h2 id="titre-rappel">{{ t("rappel.titre") }}</h2>
    <p id="texte-rappel">{{ t("rappel.texte") }}</p>
    <ul>
      <li>{{ t("rappel.sansAdmin") }}</li>
      <li>{{ t("rappel.deplacement") }}</li>
      <li>{{ t("rappel.desactivation") }}</li>
    </ul>
    <p class="statut" role="status">
      <strong>{{ !rappel.disponible ? t("rappel.indisponible") : rappel.actif ? t("rappel.etatActif") : t("rappel.etatInactif") }}</strong>
    </p>
    <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
    <div class="boutons">
      <button
        v-if="rappel.disponible"
        type="button"
        :class="rappel.actif ? '' : 'principal'"
        :disabled="enCours"
        @click="emit('definir', !rappel.actif)"
      >
        {{ rappel.actif ? t("rappel.desactiver") : t("rappel.activer") }}
      </button>
      <button ref="fermer" type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("rappel.fermer") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
dialog {
  width: min(520px, calc(100vw - 48px));
  padding: 0;
  border: 1px solid var(--bordure-forte);
  border-radius: var(--rayon-surface);
  background: var(--surface);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.3); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 12px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
ul { margin: 0 24px 12px; padding-left: 20px; color: var(--texte-2); }
li { padding: 2px 0; }
.statut strong { color: var(--texte); }
.erreur { color: var(--critique); }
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
