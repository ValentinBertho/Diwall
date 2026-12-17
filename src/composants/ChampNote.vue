<script setup lang="ts">
// Cahier 1.3 : note libre d'un élément reconnu (« installé par moi pour la
// box »). Enregistrée dans le dossier de données, jamais journalisée ;
// reprise dans le rapport exporté si l'utilisateur le choisit.
//
// Affichée en texte simple jusqu'au clic sur « Modifier » (docs/design) :
// une liste de notes se lit comme du texte, pas comme un formulaire.
import { computed, nextTick, ref, watch } from "vue";
import { commands } from "../bindings";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const NOTE_MAX = 500;
const props = defineProps<{ cle: string; note: string | null; compact?: boolean }>();
const emit = defineEmits<{ enregistree: [note: string | null] }>();

const texte = ref(props.note ?? "");
const etat = ref<"repos" | "enregistree" | "erreur">("repos");
const erreur = ref("");
const edition = ref(false);
const zone = ref<HTMLTextAreaElement | null>(null);
const bouton = ref<HTMLButtonElement | null>(null);
watch(
  () => [props.cle, props.note] as const,
  ([, n]) => {
    texte.value = n ?? "";
    etat.value = "repos";
    edition.value = false;
  },
);

async function editer() {
  edition.value = true;
  etat.value = "repos";
  await nextTick();
  zone.value?.focus();
}

/** Quitte l'édition sans enregistrer et rend le focus au bouton. */
async function annuler() {
  texte.value = props.note ?? "";
  edition.value = false;
  await nextTick();
  bouton.value?.focus();
}
const modifiee = computed(() => texte.value.trim() !== (props.note ?? "").trim());
const id = computed(() => `note-${props.cle}`);

async function enregistrer() {
  const note = texte.value.trim() === "" ? null : texte.value;
  const r = await commands.definirNote(props.cle, note);
  if (r.status === "ok") {
    etat.value = "enregistree";
    edition.value = false;
    emit("enregistree", note === null ? null : note.trim());
    await nextTick();
    bouton.value?.focus();
  } else {
    etat.value = "erreur";
    erreur.value = t(`erreur.${r.error.code}`);
  }
}
</script>

<template>
  <div :class="['note', { compact }]">
    <template v-if="!edition">
      <span :class="['etiquette', { 'visuellement-masque': compact }]">{{ t("reconnus.note") }}</span>
      <p v-if="note" class="texte-note">{{ note }}</p>
      <div class="pied">
        <button ref="bouton" type="button" class="fantome" @click="editer">
          <Icone :nom="note ? 'modifie' : 'plus'" />{{ note ? t("reconnus.modifierNote") : t("reconnus.ajouterNote") }}
        </button>
        <span v-if="etat === 'enregistree'" class="petit secondaire" role="status">{{ t("reconnus.noteEnregistree") }}</span>
      </div>
    </template>
    <template v-else>
      <label :for="id" :class="{ 'visuellement-masque': compact }">{{ t("reconnus.note") }}</label>
      <textarea
        :id="id"
        ref="zone"
        v-model="texte"
        :maxlength="NOTE_MAX"
        :rows="compact ? 2 : 3"
        :placeholder="t('reconnus.notePlaceholder')"
        @input="etat = 'repos'"
        @keydown.ctrl.enter="modifiee && enregistrer()"
        @keydown.meta.enter="modifiee && enregistrer()"
        @keydown.esc.stop.prevent="annuler"
      ></textarea>
      <div class="pied">
        <button type="button" class="principal" :disabled="!modifiee" @click="enregistrer">{{ t("reconnus.enregistrerNote") }}</button>
        <button type="button" class="fantome" @click="annuler">{{ t("reconnus.annulerNote") }}</button>
        <span v-if="etat === 'erreur'" class="petit erreur" role="alert">{{ erreur }}</span>
      </div>
    </template>
  </div>
</template>

<style scoped>
.note { display: grid; gap: 6px; }
label, .etiquette { font-size: 12px; color: var(--text-2); }
.texte-note { margin: 0; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--text); }
.compact .texte-note { font-size: 13px; color: var(--text-2); }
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
.pied .fantome { padding-inline: 8px; }
.compact .pied .fantome { font-size: 13px; min-height: 28px; }
.erreur { color: var(--critique); }
</style>
