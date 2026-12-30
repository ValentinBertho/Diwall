<script setup lang="ts">
// Dialogue ouvert par le bouton permanent de la barre de titre : le guide,
// sans avoir à trouver l'élément responsable.
import { onMounted, ref } from "vue";
import type { Element } from "../bindings";
import { t } from "../lib/i18n";
import GuideFauxSupport from "./GuideFauxSupport.vue";
import Icone from "./icones/Icone.vue";

defineProps<{ outils: Element[] | null }>();
const emit = defineEmits<{ fermer: [] }>();
const dialogue = ref<HTMLDialogElement | null>(null);
const titre = ref<HTMLElement | null>(null);
onMounted(() => {
  dialogue.value?.showModal();
  // Le guide se lit depuis le début : pas de saut au premier bouton.
  titre.value?.focus();
});
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-faux-support" @close="emit('fermer')">
    <div class="defile">
      <h2 id="titre-faux-support" ref="titre" tabindex="-1"><Icone nom="bouclierAlerte" :taille="24" />{{ t("guide.titre") }}</h2>
      <GuideFauxSupport :outils="outils" />
    </div>
    <div class="boutons">
      <button type="button" @click="dialogue?.close()">{{ t("guide.fermer") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
dialog {
  width: min(620px, calc(100vw - 48px));
  max-height: calc(100vh - 32px);
  padding: 0;
  border: 1px solid var(--line);
  border-radius: var(--radius-dialog);
  background: var(--surface);
  box-shadow: var(--shadow-dialog);
  color: var(--texte);
  overflow: hidden;
}
dialog[open] { display: flex; flex-direction: column; }
dialog::backdrop { background: rgb(0 0 0 / 0.35); }
.defile { overflow-y: auto; padding: 24px; }
h2 { display: flex; align-items: center; gap: 10px; font-size: 20px; line-height: 28px; margin-bottom: 8px; outline: 2px solid transparent; }
h2 .icone { color: var(--crit); flex: none; }
.boutons { display: flex; justify-content: flex-end; padding: 14px 24px; background: var(--surface-2); border-top: 1px solid var(--line); }
.boutons button { min-width: 120px; justify-content: center; }
</style>
