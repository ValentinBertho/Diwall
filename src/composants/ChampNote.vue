<script setup lang="ts">
// Cahier 1.3 : note libre d'un élément reconnu (« installé par moi pour la
// box »). Enregistrée dans le dossier de données, jamais journalisée ;
// reprise dans le rapport exporté si l'utilisateur le choisit.
import { computed, ref, watch } from "vue";
import { commands } from "../bindings";
import { t } from "../lib/i18n";

const NOTE_MAX = 500;
const props = defineProps<{ cle: string; note: string | null; compact?: boolean }>();
const emit = defineEmits<{ enregistree: [note: string | null] }>();

const texte = ref(props.note ?? "");
const etat = ref<"repos" | "enregistree" | "erreur">("repos");
const erreur = ref("");
watch(
  () => [props.cle, props.note] as const,
  ([, n]) => {
    texte.value = n ?? "";
    etat.value = "repos";
  },
);
const modifiee = computed(() => texte.value.trim() !== (props.note ?? "").trim());
const id = computed(() => `note-${props.cle}`);

async function enregistrer() {
  const note = texte.value.trim() === "" ? null : texte.value;
  const r = await commands.definirNote(props.cle, note);
  if (r.status === "ok") {
    etat.value = "enregistree";
    emit("enregistree", note === null ? null : note.trim());
  } else {
    etat.value = "erreur";
    erreur.value = t(`erreur.${r.error.code}`);
  }
}
</script>

<template>
  <div :class="['note', { compact }]">
    <label :for="id" :class="{ 'visuellement-masque': compact }">{{ t("reconnus.note") }}</label>
    <textarea
      :id="id"
      v-model="texte"
      :maxlength="NOTE_MAX"
      :rows="compact ? 1 : 2"
      :placeholder="t('reconnus.notePlaceholder')"
      @input="etat = 'repos'"
      @keydown.ctrl.enter="modifiee && enregistrer()"
      @keydown.meta.enter="modifiee && enregistrer()"
    ></textarea>
    <div class="pied">
      <button type="button" :disabled="!modifiee" @click="enregistrer">{{ t("reconnus.enregistrerNote") }}</button>
      <span v-if="etat === 'enregistree'" class="petit secondaire" role="status">{{ t("reconnus.noteEnregistree") }}</span>
      <span v-else-if="etat === 'erreur'" class="petit erreur" role="alert">{{ erreur }}</span>
    </div>
  </div>
</template>

<style scoped>
.note { display: grid; gap: 6px; }
label { font-size: 12px; color: var(--texte-2); }
textarea {
  width: 100%;
  resize: vertical;
  font: inherit;
  padding: 6px 8px;
  border: 1px solid var(--bordure-forte);
  border-radius: var(--rayon);
  background: var(--surface);
  color: var(--texte);
}
.pied { display: flex; gap: 8px; align-items: center; }
.compact .pied button { min-height: 28px; }
.erreur { color: var(--critique); }
</style>
