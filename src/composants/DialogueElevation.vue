<script setup lang="ts">
// VIG-4 : l'explication est affichée AVANT l'invite UAC de Windows, qui ne
// part que sur « Continuer ».
import { onMounted, ref } from "vue";
import { commands, type ResultatElevation } from "../bindings";
import { t } from "../lib/i18n";

const props = defineProps<{ dejaEleve: boolean }>();
const emit = defineEmits<{ fermer: [] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const enCours = ref(false);
const resultat = ref<ResultatElevation | null>(null);

onMounted(() => dialogue.value?.showModal());

async function continuer() {
  enCours.value = true;
  resultat.value = await commands.testerElevation();
  enCours.value = false;
}

function message(r: ResultatElevation): string {
  if (r.type === "echec") return t("elevation.echec", { detail: r.detail });
  return t(`elevation.${r.type}`);
}
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-elevation" @close="emit('fermer')">
    <h2 id="titre-elevation">{{ t("elevation.titre") }}</h2>
    <p>{{ t("elevation.pourquoi") }}</p>
    <p v-if="props.dejaEleve">{{ t("elevation.dejaEleve") }}</p>
    <p v-else-if="!resultat">{{ t("elevation.test") }}</p>
    <p v-if="enCours" role="status">{{ t("elevation.enCours") }}</p>
    <p v-if="resultat" role="status"><strong>{{ message(resultat) }}</strong></p>
    <div class="boutons">
      <button
        v-if="!resultat && !props.dejaEleve"
        class="principal"
        type="button"
        :disabled="enCours"
        @click="continuer"
      >
        {{ t("elevation.continuer") }}
      </button>
      <button type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("elevation.fermer") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
/* Boîte de dialogue Windows 11 : contenu sur la surface, rangée de
 * boutons sur un pied légèrement plus sombre. */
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
