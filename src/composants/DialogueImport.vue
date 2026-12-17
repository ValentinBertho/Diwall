<script setup lang="ts">
// Cahier 1.3 : revue d'un import d'éléments reconnus avant de l'appliquer.
// Un élément importé ne masque qu'un élément « À vérifier » identique sur
// ce PC ; un élément « À retirer » reste toujours signalé.
import { onMounted, ref } from "vue";
import { commands, type ImportPrepare, type ResultatAnalyse } from "../bindings";
import { t } from "../lib/i18n";
import { libelleReconnu, sectionReconnu } from "../lib/reconnus";

const props = defineProps<{ prepare: ImportPrepare }>();
const emit = defineEmits<{ fermer: []; applique: [resultat: ResultatAnalyse | null] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const annuler = ref<HTMLButtonElement | null>(null);
const enCours = ref(false);
const erreur = ref<string | null>(null);

onMounted(() => {
  dialogue.value?.showModal();
  annuler.value?.focus();
});

async function appliquer() {
  enCours.value = true;
  erreur.value = null;
  const r = await commands.appliquerImportReconnus(props.prepare.jeton);
  enCours.value = false;
  if (r.status === "ok") {
    emit("applique", r.data.resultat);
    dialogue.value?.close();
  } else erreur.value = t(`erreur.${r.error.code}`);
}
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-import" @close="emit('fermer')">
    <h2 id="titre-import">{{ t("reconnus.import.titre") }}</h2>
    <p>{{ t("reconnus.import.texte") }}</p>
    <ul class="bilan">
      <li>{{ t("reconnus.import.nouvelles", { n: prepare.bilan.nouvelles }) }}</li>
      <li>{{ t("reconnus.import.misesAJour", { n: prepare.bilan.misesAJour }) }}</li>
      <li>{{ t("reconnus.import.identiques", { n: prepare.bilan.identiques }) }}</li>
      <li v-if="prepare.ignorees > 0">{{ t("reconnus.import.ignorees", { n: prepare.ignorees }) }}</li>
    </ul>
    <ul v-if="prepare.elements.length > 0" class="liste">
      <li v-for="e in prepare.elements" :key="e.cle">
        <strong>{{ libelleReconnu(e) }}</strong>
        <span v-if="sectionReconnu(e)" class="secondaire"> · {{ sectionReconnu(e) }}</span>
        <span v-if="e.note" class="note">{{ e.note }}</span>
      </li>
    </ul>
    <p class="petit secondaire">{{ t("reconnus.import.garantie") }}</p>
    <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
    <div class="boutons">
      <button
        type="button"
        class="principal"
        :disabled="enCours || prepare.bilan.nouvelles + prepare.bilan.misesAJour === 0"
        @click="appliquer"
      >
        {{ t("reconnus.import.confirmer") }}
      </button>
      <button ref="annuler" type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("reconnus.import.annuler") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
dialog {
  width: min(560px, calc(100vw - 48px));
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
.bilan { margin: 0 24px 12px; padding-left: 18px; }
.liste { list-style: none; margin: 0 24px 12px; padding: 8px 12px; max-height: 220px; overflow: auto; border: 1px solid var(--bordure); border-radius: var(--rayon); display: grid; gap: 6px; }
.note { display: block; color: var(--texte-2); font-size: 12px; }
.erreur { color: var(--critique); }
.boutons { display: flex; gap: 8px; justify-content: flex-end; margin-top: 12px; padding: 20px 24px; background: var(--surface-2); border-top: 1px solid var(--bordure); }
.boutons button { min-width: 120px; justify-content: center; }
</style>
