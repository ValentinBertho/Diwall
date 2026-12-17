<script setup lang="ts">
// Actions faites par Diwall sur le système (VIG-23, VIG-15), avec leur
// sauvegarde. « Annuler » propose la revue du retour à l'état exact
// d'avant l'action.
import { computed, onMounted, ref, watch } from "vue";
import { commands, type Action, type Revue, type Verdict } from "../bindings";
import { actionsTriees, annulable } from "../lib/actions";
import { dateHeure } from "../lib/format";
import { langueCourante, t } from "../lib/i18n";
import type { NomIcone } from "../composants/icones/traces";
import StatutVerdict from "../composants/StatutVerdict.vue";
import Icone from "../composants/icones/Icone.vue";

const props = defineProps<{ version: number; occupe?: boolean }>();
const emit = defineEmits<{ revue: [revue: Revue] }>();

const actions = ref<Action[] | null>(null);
const erreur = ref<string | null>(null);
const liste = computed(() => actionsTriees(actions.value ?? []));
const enCours = computed(() => liste.value.filter((a) => a.etat === "appliquee").length);
const VERDICT: Record<Action["etat"], Verdict> = { appliquee: "ok", annulee: "nonEvalue", preparee: "aVerifier" };
const ICONE: Record<Action["plan"]["genre"], NomIcone> = { desactiverDemarrage: "demarrage", bloquerExtension: "extension" };
const jour = (ms: number) => new Date(ms).toLocaleDateString(langueCourante(), { day: "numeric", month: "short" });
const heure = (ms: number) => new Date(ms).toLocaleTimeString(langueCourante(), { hour: "2-digit", minute: "2-digit" });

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
      <p>{{ t("actions.description") }}</p>
    </header>
    <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
    <div v-if="enCours > 0" class="bandeau">
      <Icone nom="annuler" :taille="20" />
      <div>
        <p class="titre-bandeau">{{ t("actions.enCours", { n: enCours }) }}</p>
        <p>{{ t("actions.bandeau") }}</p>
      </div>
    </div>
    <p v-if="actions && liste.length === 0" class="vide secondaire">{{ t("actions.aucune") }}</p>
    <ul v-else-if="actions" class="card liste" :aria-label="t('actions.titre')">
      <li v-for="a in liste" :key="a.id" :class="{ annulee: a.etat === 'annulee' }">
        <span class="quand chiffre">
          <strong>{{ jour(a.dateUnixMs) }}</strong>
          <span class="cap">{{ heure(a.dateUnixMs) }}</span>
        </span>
        <span class="carre" aria-hidden="true"><Icone :nom="ICONE[a.plan.genre]" /></span>
        <span class="quoi">
          <span><strong class="libelle">{{ a.plan.libelle }}</strong> · {{ t(`actions.genre.${a.plan.genre}`) }}</span>
        </span>
        <span class="etat">
          <StatutVerdict :verdict="VERDICT[a.etat]" :libelle="t(`actions.etat.${a.etat}`)" />
          <span v-if="a.annuleeUnixMs" class="cap">{{ dateHeure(a.annuleeUnixMs) }}</span>
          <button v-if="annulable(a)" type="button" :disabled="occupe" @click="annuler(a)">
            <Icone nom="annuler" />{{ t("actions.annuler") }}<span class="visuellement-masque"> : {{ a.plan.libelle }}</span>
          </button>
        </span>
      </li>
    </ul>
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 20px; align-content: start; }
.tete { display: grid; gap: 4px; }
.tete h1 { font-size: 28px; line-height: 36px; }
.tete p { color: var(--text-2); font-size: 15px; line-height: 22px; }
.vide { padding: 24px 0; }
.bandeau { display: flex; gap: 12px; align-items: flex-start; padding: 14px 18px; border-radius: var(--radius-card); background: var(--accent-soft); }
.bandeau .icone { color: var(--accent); flex: none; margin-top: 2px; }
.titre-bandeau { font-weight: 600; }
.liste { list-style: none; margin: 0; padding: 0; overflow: hidden; }
.liste li { display: grid; grid-template-columns: 88px 36px minmax(0, 1fr) auto; gap: 16px; align-items: center; padding: 14px 20px; }
.liste li + li { border-top: 1px solid var(--line); }
.quand { display: grid; }
.carre { width: 36px; height: 36px; border-radius: 6px; background: var(--accent-soft); color: var(--accent); display: inline-flex; align-items: center; justify-content: center; }
.annulee .carre { opacity: 0.5; }
.quoi { display: grid; gap: 2px; min-width: 0; }
.libelle { overflow-wrap: anywhere; font-weight: 600; }
.etat { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; justify-content: flex-end; }
.erreur { display: flex; gap: 8px; align-items: center; padding: 12px 16px; border-radius: var(--radius-card); background: var(--crit-soft); }
.erreur .icone { color: var(--crit); }
</style>
