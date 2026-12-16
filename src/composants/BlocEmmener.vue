<script setup lang="ts">
// Cahier 1.2 : « M'y emmener » ouvre l'écran Windows où agir, avec le
// chemin pas à pas (affiché dans tous les cas, et seul recours si l'écran
// ne s'ouvre pas). « J'ai fait la manipulation » relit le seul module de
// l'élément et dit ce qui a changé. Diwall ne modifie rien ici.
import { computed, ref, watch } from "vue";
import { commands, type Destination, type Element, type VerificationElement } from "../bindings";
import { etapesDestination, ouvrable, tonConstat } from "../lib/emmener";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ element: Element; occupe?: boolean }>();

const destination = ref<Destination | null>(null);
const ouverture = ref<"repos" | "ouvert" | "echec">("repos");
const verification = ref<VerificationElement | null>(null);
const erreur = ref<string | null>(null);
const enCours = ref(false);
let jeton = 0;

watch(
  () => props.element.cle,
  async (cle) => {
    const n = ++jeton;
    destination.value = null;
    ouverture.value = "repos";
    verification.value = null;
    erreur.value = null;
    const r = await commands.destinationDe(cle);
    if (n === jeton && r.status === "ok") destination.value = r.data;
  },
  { immediate: true },
);

const etapes = computed(() => (destination.value ? etapesDestination(destination.value) : []));

async function ouvrir() {
  const n = jeton;
  erreur.value = null;
  const r = await commands.ouvrirDestination(props.element.cle);
  if (n !== jeton) return;
  if (r.status === "ok") ouverture.value = "ouvert";
  else if (r.error.code === "ouvertureImpossible") ouverture.value = "echec";
  else erreur.value = t(`erreur.${r.error.code}`);
}

async function verifier() {
  const n = jeton;
  enCours.value = true;
  erreur.value = null;
  try {
    const r = await commands.verifierElement(props.element.cle);
    if (n !== jeton) return;
    if (r.status === "ok") verification.value = r.data;
    else erreur.value = t(`erreur.${r.error.code}`);
  } finally {
    enCours.value = false;
  }
}
</script>

<template>
  <section v-if="destination" class="bloc emmener">
    <h3>{{ destination === "pageExtensions" ? t("emmener.titreVerification") : t("emmener.titre") }}</h3>
    <button v-if="ouvrable(destination)" type="button" @click="ouvrir">
      <Icone nom="externe" />{{ t(`emmener.${destination}.bouton`) }}
    </button>
    <p v-if="ouverture === 'ouvert'" class="petit secondaire" role="status">{{ t("emmener.ouvert") }}</p>
    <p v-else-if="ouverture === 'echec'" class="petit secondaire" role="status">{{ t("emmener.echec") }}</p>
    <ol v-if="etapes.length > 0" class="etapes">
      <li v-for="(e, i) in etapes" :key="i">{{ e }}</li>
    </ol>
    <button type="button" :disabled="enCours || occupe" @click="verifier">
      <Icone nom="actualiser" />{{ enCours ? t("emmener.verificationEnCours") : t("emmener.fait") }}
    </button>
    <p v-if="verification" :class="['constat', tonConstat(verification.constat)]" role="status">
      <Icone :nom="tonConstat(verification.constat) === 'succes' ? 'ok' : tonConstat(verification.constat) === 'attention' ? 'attention' : 'info'" />
      <span>{{ t(`emmener.constat.${verification.constat}`) }}</span>
    </p>
    <p v-if="verification" class="petit secondaire">{{ t("emmener.miseAJour") }}</p>
    <p v-if="erreur" class="petit erreur" role="alert">{{ erreur }}</p>
  </section>
</template>

<style scoped>
.bloc { padding-top: 16px; display: grid; gap: 8px; justify-items: start; }
.bloc h3 { font-size: 12px; line-height: 16px; color: var(--texte-2); }
.etapes { margin: 0; padding-left: 18px; color: var(--texte-2); }
.etapes li + li { margin-top: 4px; }
.constat { display: flex; gap: 8px; align-items: flex-start; }
.constat .icone { margin-top: 2px; }
.constat.succes .icone { color: var(--succes); }
.constat.attention .icone { color: var(--attention); }
.erreur { color: var(--critique); }
</style>
