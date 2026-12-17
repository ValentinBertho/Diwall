<script setup lang="ts">
// Cahier 3.1 : nom donné à ce PC (repris dans les rapports et la vue
// parc) et, en mode portable, où sont rangées les données sur la clé.
import { onMounted, ref } from "vue";
import { commands, type PosteVue } from "../bindings";
import { t } from "../lib/i18n";

const props = defineProps<{ poste: PosteVue }>();
const emit = defineEmits<{ fermer: []; poste: [p: PosteVue] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const champ = ref<HTMLInputElement | null>(null);
const libelle = ref(props.poste.libelle ?? "");
const erreur = ref<string | null>(null);
const enCours = ref(false);
/** Doit rester égal à `travail::LIBELLE_MAX`. */
const MAX = 60;

async function enregistrer() {
  erreur.value = null;
  enCours.value = true;
  const r = await commands.definirLibellePoste(libelle.value.trim() || null);
  enCours.value = false;
  if (r.status === "ok") {
    emit("poste", r.data);
    dialogue.value?.close();
  } else erreur.value = t(`erreur.${r.error.code}`);
}

onMounted(() => {
  dialogue.value?.showModal();
  champ.value?.focus();
});
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-poste" @close="emit('fermer')">
    <form @submit.prevent="enregistrer">
      <h2 id="titre-poste">{{ t("poste.titre") }}</h2>
      <p>{{ t("poste.texte") }}</p>
      <label class="champ">
        <span>{{ t("poste.libelle") }}</span>
        <input ref="champ" v-model="libelle" type="text" :maxlength="MAX" :placeholder="poste.nomPc ?? ''" />
      </label>
      <p class="petit secondaire">{{ t("poste.identifiant", { id: poste.id }) }}</p>
      <template v-if="poste.portable">
        <h3>{{ t("poste.portableTitre") }}</h3>
        <p>{{ t("poste.portableTexte") }}</p>
        <p v-if="poste.dossierPortable" class="mono petit">{{ poste.dossierPortable }}</p>
      </template>
      <p v-else class="petit secondaire">{{ t("poste.portableAide") }}</p>
      <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
      <div class="boutons">
        <button type="submit" class="principal" :disabled="enCours">{{ t("poste.enregistrer") }}</button>
        <button type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("rappel.fermer") }}</button>
      </div>
    </form>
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
h3 { font-size: 14px; margin: 16px 24px 4px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
.champ { display: grid; gap: 4px; margin: 0 24px 8px; }
.champ input { width: 100%; }
.mono { font-family: var(--police-mono); overflow-wrap: anywhere; }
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
