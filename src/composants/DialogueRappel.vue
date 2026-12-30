<script setup lang="ts">
// VIG-70, cahier 3.5 : activation du rappel, mensuel, hebdomadaire ou discret,
// toujours à l'initiative de l'utilisateur. La phrase dit exactement ce
// que Diwall va créer.
import { onMounted, ref } from "vue";
import type { FrequenceRappel, RappelVue } from "../bindings";
import { t } from "../lib/i18n";

const props = defineProps<{ rappel: RappelVue; enCours: boolean; erreur: string | null }>();
const emit = defineEmits<{ fermer: []; definir: [actif: boolean, frequence: FrequenceRappel] }>();
const frequence = ref<FrequenceRappel>(props.rappel.frequence);
const FREQUENCES: FrequenceRappel[] = ["mensuelle", "hebdomadaire", "discrete"];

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
    <fieldset v-if="rappel.disponible" class="frequence" :disabled="enCours">
      <legend>{{ t("rappel.frequence") }}</legend>
      <label v-for="f in FREQUENCES" :key="f">
        <input v-model="frequence" type="radio" name="frequence" :value="f" />
        {{ t(`rappel.frequences.${f}`) }}
      </label>
    </fieldset>
    <ul v-if="rappel.disponible && frequence === 'discrete'" aria-live="polite">
      <li>{{ t("rappel.discret.quand") }}</li>
      <li>{{ t("rappel.discret.fenetre") }}</li>
      <li>{{ t("rappel.discret.compte") }}</li>
    </ul>
    <p class="statut" role="status">
      <strong>{{
        !rappel.disponible
          ? t(rappel.portable ? "rappel.indisponiblePortable" : "rappel.indisponible")
          : rappel.actif
            ? t(`rappel.etatActif.${rappel.frequence}`)
            : t("rappel.etatInactif")
      }}</strong>
    </p>
    <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
    <div class="boutons">
      <button
        v-if="rappel.disponible && rappel.actif && frequence !== rappel.frequence"
        type="button"
        class="principal"
        :disabled="enCours"
        @click="emit('definir', true, frequence)"
      >
        {{ t("rappel.modifier") }}
      </button>
      <button
        v-if="rappel.disponible"
        type="button"
        :class="rappel.actif ? '' : 'principal'"
        :disabled="enCours"
        @click="emit('definir', !rappel.actif, frequence)"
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
  border: 1px solid var(--line);
  border-radius: var(--radius-dialog);
  background: var(--surface);
  box-shadow: var(--shadow-dialog);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.35); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 12px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
ul { margin: 0 24px 12px; padding-left: 20px; color: var(--texte-2); }
li { padding: 2px 0; }
.frequence { margin: 0 24px 12px; padding: 8px 12px; border: 1px solid var(--bordure); border-radius: var(--rayon); display: flex; flex-direction: column; gap: 6px; }
.frequence legend { padding: 0 4px; color: var(--texte-2); }
.frequence label { display: flex; gap: 6px; align-items: center; }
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
