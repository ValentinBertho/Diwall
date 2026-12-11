<script setup lang="ts">
// Actions faites par Diwall sur le système (VIG-23, VIG-15), avec leur
// sauvegarde. « Annuler » propose la revue du retour à l'état exact
// d'avant l'action.
import { computed, onMounted, ref, watch } from "vue";
import { commands, type Action, type Revue } from "../bindings";
import { actionsTriees, annulable } from "../lib/actions";
import { dateHeure } from "../lib/format";
import { t } from "../lib/i18n";
import Icone from "../composants/icones/Icone.vue";

const props = defineProps<{ version: number; occupe?: boolean }>();
const emit = defineEmits<{ revue: [revue: Revue] }>();

const actions = ref<Action[] | null>(null);
const erreur = ref<string | null>(null);
const liste = computed(() => actionsTriees(actions.value ?? []));

async function charger() {
  actions.value = await commands.actions();
}
onMounted(charger);
watch(() => props.version, charger);

async function annuler(a: Action) {
  erreur.value = null;
  const r = await commands.preparerAnnulation(a.id);
  if (r.status === "ok") emit("revue", r.data);
  else erreur.value = t(`erreur.${r.error.code}`);
}
</script>

<template>
  <div class="vue">
    <header class="tete">
      <h1>{{ t("actions.titre") }}</h1>
      <p class="secondaire">{{ t("actions.description") }}</p>
    </header>
    <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
    <p v-if="actions && liste.length === 0" class="vide secondaire">{{ t("actions.aucune") }}</p>
    <table v-else-if="actions" class="tableau">
      <thead>
        <tr>
          <th scope="col">{{ t("actions.colonne.date") }}</th>
          <th scope="col">{{ t("actions.colonne.action") }}</th>
          <th scope="col">{{ t("actions.colonne.element") }}</th>
          <th scope="col">{{ t("actions.colonne.etat") }}</th>
          <th scope="col"><span class="visuellement-masque">{{ t("actions.colonne.commandes") }}</span></th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="a in liste" :key="a.id">
          <td class="chiffre">{{ dateHeure(a.dateUnixMs) }}</td>
          <td>{{ t(`actions.genre.${a.plan.genre}`) }}</td>
          <td class="libelle">{{ a.plan.libelle }}</td>
          <td>
            <span :class="['etat', a.etat]">{{ t(`actions.etat.${a.etat}`) }}</span>
            <span v-if="a.annuleeUnixMs" class="petit secondaire"> · {{ dateHeure(a.annuleeUnixMs) }}</span>
          </td>
          <td class="commandes">
            <button v-if="annulable(a)" type="button" :disabled="occupe" @click="annuler(a)">
              <Icone nom="actualiser" />{{ t("actions.annuler") }}
            </button>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 16px; align-content: start; }
.vide { padding: 24px 0; }
.tableau { width: 100%; border-collapse: collapse; background: var(--surface); border: 1px solid var(--bordure); border-radius: var(--rayon-surface); }
.tableau th { text-align: left; font-weight: 400; font-size: 12px; color: var(--texte-2); padding: 8px 12px; border-bottom: 1px solid var(--bordure); }
.tableau td { padding: 8px 12px; border-bottom: 1px solid var(--bordure); vertical-align: middle; }
.tableau tr:last-child td { border-bottom: 0; }
.libelle { overflow-wrap: anywhere; }
.commandes { text-align: right; white-space: nowrap; }
.etat { font-weight: 600; }
.etat.annulee { font-weight: 400; color: var(--texte-2); }
.etat.preparee { color: var(--attention); }
.erreur { display: flex; gap: 8px; align-items: center; padding: 8px 12px; border-radius: var(--rayon); background: var(--critique-fond); }
.erreur .icone { color: var(--critique); }
</style>
