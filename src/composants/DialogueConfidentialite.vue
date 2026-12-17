<script setup lang="ts">
// VIG-82 : politique de confidentialité, intégrée à l'application (aucune
// page distante). Texte complet dans docs/politique-confidentialite.md.
import { onMounted, ref } from "vue";
import { t } from "../lib/i18n";

const emit = defineEmits<{ fermer: [] }>();
const dialogue = ref<HTMLDialogElement | null>(null);
onMounted(() => dialogue.value?.showModal());

const SECTIONS = ["envoi", "stockage", "duree", "effacer", "rgpd", "avenir"] as const;
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-confidentialite" @close="emit('fermer')">
    <h2 id="titre-confidentialite">{{ t("confidentialite.titre") }}</h2>
    <section v-for="s in SECTIONS" :key="s">
      <h3>{{ t(`confidentialite.${s}.titre`) }}</h3>
      <p>{{ t(`confidentialite.${s}.texte`) }}</p>
    </section>
    <div class="actions">
      <button type="button" class="principal" @click="dialogue?.close()">{{ t("confidentialite.fermer") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
/* Même grammaire que la boîte de dialogue d'élévation (Windows 11). */
dialog {
  width: min(560px, calc(100vw - 48px));
  max-height: min(80vh, 720px);
  padding: 0;
  border: 1px solid var(--line);
  border-radius: var(--radius-dialog);
  background: var(--surface);
  box-shadow: var(--shadow-dialog);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.35); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 4px; }
section { padding: 0 24px; }
h3 { font-size: 14px; margin: 14px 0 4px; }
p { margin: 0; color: var(--texte-2); }
.actions {
  display: flex;
  justify-content: flex-end;
  margin-top: 20px;
  padding: 20px 24px;
  background: var(--surface-2);
  border-top: 1px solid var(--bordure);
}
.actions button { min-width: 120px; justify-content: center; }
</style>
