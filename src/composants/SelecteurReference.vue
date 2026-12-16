<script setup lang="ts">
// Cahier 1.4 : comparer à n'importe quelle analyse conservée, épingler une
// référence (« après réinstallation ») et régler le nombre d'analyses
// conservées. Les dates sont celles renvoyées par Rust, jamais saisies.
import { computed, onMounted, ref, watch } from "vue";
import { commands, type AnalyseConservee, type ResultatAnalyse } from "../bindings";
import { t } from "../lib/i18n";
import { choixConservation, optionsReference } from "../lib/references";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ resultat: ResultatAnalyse; reference: number | null; conservation: number }>();
const emit = defineEmits<{ resultat: [r: ResultatAnalyse]; conservation: [n: number] }>();

const analyses = ref<AnalyseConservee[]>([]);
const erreur = ref<string | null>(null);
const enCours = ref(false);
const saisie = ref<string | null>(null);

async function charger() {
  const r = await commands.analysesConservees();
  if (r.status === "ok") analyses.value = r.data;
}
onMounted(charger);
watch(() => props.resultat.rapport.debutUnixMs, charger);

const options = computed(() => optionsReference(analyses.value, props.resultat.rapport.debutUnixMs));
const epingleCourante = computed(() => analyses.value.find((a) => a.dateUnixMs === props.reference)?.epingle ?? null);

async function choisir(ev: Event) {
  const date = Number((ev.target as HTMLSelectElement).value);
  if (!Number.isFinite(date) || date === props.reference) return;
  enCours.value = true;
  erreur.value = null;
  const r = await commands.comparerAvec(date);
  enCours.value = false;
  if (r.status === "ok") emit("resultat", r.data);
  else erreur.value = t(`erreur.${r.error.code}`);
}

async function epingler() {
  if (props.reference === null || saisie.value === null) return;
  erreur.value = null;
  const r = await commands.epinglerAnalyse(props.reference, saisie.value);
  if (r.status === "ok") {
    analyses.value = r.data;
    saisie.value = null;
  } else erreur.value = t(`erreur.${r.error.code}`);
}

async function desepingler() {
  if (props.reference === null) return;
  erreur.value = null;
  const r = await commands.desepinglerAnalyse(props.reference);
  if (r.status === "ok") analyses.value = r.data;
  else erreur.value = t(`erreur.${r.error.code}`);
}
</script>

<template>
  <div class="reference">
    <label v-if="options.length > 0" class="champ">
      <span>{{ t("reference.comparerA") }}</span>
      <select :value="reference ?? ''" :disabled="enCours" @change="choisir">
        <option v-if="reference !== null && !options.some((o) => o.date === reference)" :value="reference" disabled>—</option>
        <option v-for="o in options" :key="o.date" :value="o.date">{{ o.libelle }}</option>
      </select>
    </label>

    <template v-if="reference !== null">
      <span v-if="epingleCourante" class="epingle">
        <Icone nom="bouclierOk" />{{ t("reference.epinglee", { libelle: epingleCourante }) }}
        <button type="button" class="lien" @click="desepingler">{{ t("reference.desepingler") }}</button>
      </span>
      <form v-else-if="saisie !== null" class="saisie" @submit.prevent="epingler">
        <label class="visuellement-masque" for="libelle-epingle">{{ t("reference.libelle") }}</label>
        <input id="libelle-epingle" v-model="saisie" maxlength="60" :placeholder="t('reference.exemple')" />
        <button type="submit" :disabled="saisie.trim() === ''">{{ t("reference.enregistrer") }}</button>
        <button type="button" class="discret" @click="saisie = null">{{ t("reference.annuler") }}</button>
      </form>
      <button v-else type="button" class="lien" @click="saisie = ''">{{ t("reference.epingler") }}</button>
    </template>

    <label class="champ conservation">
      <span>{{ t("reference.conservation") }}</span>
      <select :value="conservation" @change="emit('conservation', Number(($event.target as HTMLSelectElement).value))">
        <option v-for="n in choixConservation(conservation)" :key="n" :value="n">{{ n }}</option>
      </select>
    </label>
    <p class="petit secondaire aide">{{ t("reference.aide") }}</p>
    <p v-if="erreur" class="petit erreur" role="alert">{{ erreur }}</p>
  </div>
</template>

<style scoped>
.reference { display: flex; flex-wrap: wrap; gap: 8px 16px; align-items: center; }
.champ { display: flex; gap: 8px; align-items: center; }
.champ span { color: var(--texte-2); font-size: 12px; }
select, input { font: inherit; padding: 4px 8px; border: 1px solid var(--bordure-forte); border-radius: var(--rayon); background: var(--surface); color: var(--texte); }
.epingle { display: flex; gap: 6px; align-items: center; }
.epingle .icone { color: var(--succes); }
.saisie { display: flex; gap: 6px; align-items: center; }
.conservation { margin-left: auto; }
.aide { flex-basis: 100%; margin: 0; }
.erreur { color: var(--critique); flex-basis: 100%; margin: 0; }
</style>
