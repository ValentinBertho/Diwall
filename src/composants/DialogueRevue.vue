<script setup lang="ts">
// Revue d'une écriture sur le système (VIG-23, VIG-15) : ce que l'action
// change pour l'utilisateur, puis, sous « Détails techniques », exactement
// ce que Diwall va écrire (clé, valeur, ancienne → nouvelle). Il
// n'écrit qu'après confirmation. Le bouton par défaut est « Annuler ».
// Juste avant d'écrire, le Rust revérifie l'état : s'il a changé, rien
// n'est écrit et l'erreur « écart » s'affiche ici.
import { computed, onMounted, ref } from "vue";
import { commands, type Action, type Revue } from "../bindings";
import { cleTitreRevue } from "../lib/actions";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ revue: Revue }>();
const emit = defineEmits<{ fermer: []; fait: [action: Action] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const annuler = ref<HTMLButtonElement | null>(null);
const enCours = ref(false);
const erreur = ref<string | null>(null);

const titre = computed(() => t(cleTitreRevue(props.revue.genre, props.revue.annulation)));
const phrase = computed(() => (props.revue.annulation ? "revue.phrase.annulation" : props.revue.genre === "bloquerExtension" ? "revue.phrase.blocage" : "revue.phrase.desactivation"));
const confirmer = computed(() => {
  if (props.revue.annulation) return t("revue.confirmer.annulation");
  return props.revue.genre === "bloquerExtension" ? t("revue.confirmer.blocage") : t("revue.confirmer.desactivation");
});

onMounted(() => {
  dialogue.value?.showModal();
  annuler.value?.focus();
});

async function appliquer() {
  enCours.value = true;
  erreur.value = null;
  const r = await commands.appliquerRevue(props.revue.jeton);
  enCours.value = false;
  if (r.status === "ok") emit("fait", r.data);
  else erreur.value = t(`erreur.${r.error.code}`);
}

function fermer() {
  if (enCours.value) return;
  void commands.abandonnerRevue();
  dialogue.value?.close();
}
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-revue" aria-describedby="intro-revue" @cancel.prevent="fermer" @close="emit('fermer')">
    <h2 id="titre-revue">{{ titre }}</h2>
    <p id="intro-revue" class="intro">{{ t(phrase, { nom: revue.libelle }) }}</p>


    <ul v-if="revue.avertissements.length > 0 || revue.annulation" class="notes">
      <li v-for="a in revue.avertissements" :key="a" :class="{ fort: a !== 'elevation' }">
        <Icone :nom="a === 'elevation' ? 'cle' : 'info'" />
        <span>{{ t(`revue.avertissement.${a}`) }}</span>
      </li>
      <li v-if="revue.annulation">
        <Icone nom="annuler" />
        <span>{{ t("revue.noteAnnulation") }}</span>
      </li>
    </ul>

    <details class="technique">
      <summary>{{ t("revue.details") }}</summary>
    <table class="lignes">
      <caption class="visuellement-masque">{{ t("revue.legende") }}</caption>
      <tbody>
        <template v-for="(l, i) in revue.lignes" :key="i">
          <tr>
            <th scope="row">{{ t("revue.cle") }}</th>
            <td class="mono">{{ l.emplacement }}</td>
          </tr>
          <tr>
            <th scope="row">{{ t("revue.valeur") }}</th>
            <td class="mono">{{ l.nom }}</td>
          </tr>
          <tr>
            <th scope="row">{{ t("revue.avant") }}</th>
            <td :class="l.avant === null ? 'secondaire' : 'mono'">{{ l.avant ?? t("revue.absente") }}</td>
          </tr>
          <tr>
            <th scope="row">{{ t("revue.apres") }}</th>
            <td :class="l.apres === null ? 'secondaire' : 'mono'">{{ l.apres ?? t("revue.supprimee") }}</td>
          </tr>
        </template>
      </tbody>
    </table>
    </details>

    <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
    <p v-else-if="enCours" class="secondaire etat" role="status">{{ t(revue.eleve ? "revue.enCoursEleve" : "revue.enCours") }}</p>

    <div class="boutons">
      <button type="button" class="principal" :disabled="enCours" @click="appliquer">
        <Icone v-if="revue.eleve" nom="cle" />{{ confirmer }}
      </button>
      <button ref="annuler" type="button" :disabled="enCours" @click="fermer">{{ t("revue.annuler") }}</button>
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
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 8px; }
.intro { margin: 0 24px 16px; font-size: 15px; line-height: 22px; overflow-wrap: anywhere; }
.technique { margin: 0 24px 16px; color: var(--texte-2); }
.technique summary { cursor: pointer; }
.technique .lignes { margin: 8px 0 0; width: 100%; }
.lignes {
  margin: 0 24px 16px;
  width: calc(100% - 48px);
  border-collapse: collapse;
  border: 1px solid var(--bordure);
  border-radius: var(--rayon);
  background: var(--surface-2);
}
.lignes th, .lignes td { padding: 6px 10px; text-align: left; vertical-align: top; border-bottom: 1px solid var(--bordure); }
.lignes tr:last-child th, .lignes tr:last-child td { border-bottom: 0; }
.lignes th { width: 120px; font-weight: 400; color: var(--texte-2); white-space: nowrap; }
.lignes td { overflow-wrap: anywhere; }
.notes { list-style: none; margin: 0 24px 12px; padding: 0; display: grid; gap: 8px; color: var(--texte-2); }
.notes li { display: flex; gap: 8px; align-items: flex-start; }
.notes li .icone { flex: none; margin-top: 2px; }
.notes li.fort { color: var(--texte); }
.notes li.fort .icone { color: var(--text-2); }
.erreur {
  display: flex;
  gap: 8px;
  align-items: center;
  margin: 0 24px 12px;
  padding: 8px 12px;
  border-radius: var(--rayon);
  background: var(--critique-fond);
}
.erreur .icone { color: var(--critique); }
.etat { margin: 0 24px 12px; }
.boutons {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
  padding: 20px 24px;
  background: var(--surface-2);
  border-top: 1px solid var(--bordure);
}
.boutons button { min-width: 120px; justify-content: center; }
</style>
