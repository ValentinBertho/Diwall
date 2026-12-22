<script setup lang="ts">
// Cahier 1.1 : export du rapport partageable. Rust prépare le rapport
// (masqué ou non), le front en fait une page HTML sans script, puis Rust
// vérifie la page, y joint les données et l'enregistre là où l'utilisateur
// le choisit. Rien n'est envoyé : c'est l'utilisateur qui transmet le
// fichier.
import { onMounted, ref } from "vue";
import { commands } from "../bindings";
import { rendreRapportHtml } from "../lib/exportRapport";
import { langueCourante, t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const emit = defineEmits<{ fermer: [] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const masquer = ref(true);
const inclureNotes = ref(true);
const enCours = ref(false);
const resultat = ref<{ type: "fait"; nom: string } | { type: "annule" } | { type: "erreur"; texte: string } | null>(null);

onMounted(() => dialogue.value?.showModal());

async function enregistrer(): Promise<void> {
  enCours.value = true;
  resultat.value = null;
  try {
    const prep = await commands.preparerRapport(masquer.value, inclureNotes.value, langueCourante());
    if (prep.status === "error") {
      resultat.value = { type: "erreur", texte: t(`erreur.${prep.error.code}`) };
      return;
    }
    const page = rendreRapportHtml(prep.data.rapport);
    const r = await commands.enregistrerRapport(prep.data.jeton, page);
    if (r.status === "error") resultat.value = { type: "erreur", texte: t(`erreur.${r.error.code}`) };
    else resultat.value = r.data === null ? { type: "annule" } : { type: "fait", nom: r.data };
  } finally {
    enCours.value = false;
  }
}
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-export" aria-describedby="texte-export" @close="emit('fermer')">
    <h2 id="titre-export">{{ t("exportRapport.titre") }}</h2>
    <p id="texte-export">{{ t("exportRapport.texte") }}</p>
    <div class="options">
      <label class="case">
        <input v-model="masquer" type="checkbox" :disabled="enCours" />
        <span>
          {{ t("exportRapport.masquer") }}
          <span class="aide">{{ t("exportRapport.masquerAide") }}</span>
        </span>
      </label>
      <label class="case">
        <input v-model="inclureNotes" type="checkbox" :disabled="enCours" />
        <span>
          {{ t("exportRapport.notes") }}
          <span class="aide">{{ t("exportRapport.notesAide") }}</span>
        </span>
      </label>
    </div>
    <p v-if="enCours" role="status">{{ t("exportRapport.enCours") }}</p>
    <p v-else-if="resultat?.type === 'fait'" role="status" class="statut-ok">{{ t("exportRapport.fait", { nom: resultat.nom }) }}</p>
    <p v-if="resultat?.type === 'fait'" class="suite">{{ t("exportRapport.suite") }}</p>
    <p v-else-if="resultat?.type === 'annule'" role="status">{{ t("exportRapport.annule") }}</p>
    <p v-else-if="resultat?.type === 'erreur'" role="alert" class="erreur">{{ resultat.texte }}</p>
    <div class="boutons">
      <button type="button" class="principal" :disabled="enCours" @click="enregistrer"><Icone nom="document" />{{ t("exportRapport.enregistrer") }}…</button>
      <button type="button" :disabled="enCours" @click="dialogue?.close()">
        {{ resultat?.type === "fait" ? t("exportRapport.fermer") : t("exportRapport.annuler") }}
      </button>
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
.options { margin: 4px 24px 16px; padding: 14px 16px; border: 1px solid var(--line); border-radius: var(--radius-card); display: grid; gap: 14px; }
.case { display: flex; gap: 10px; align-items: flex-start; cursor: pointer; font-weight: 600; }
.case input { accent-color: var(--accent); }
.case input { margin-top: 3px; }
.aide { display: block; color: var(--text-2); font-size: 12px; line-height: 16px; font-weight: 400; margin-top: 2px; }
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
.suite { color: var(--texte); }
</style>
