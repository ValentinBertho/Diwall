<script setup lang="ts">
// Changements depuis l'analyse précédente, ou une autre analyse conservée
// choisie (cahier 1.4) : nouveautés et modifications
// (les plus graves en tête), éléments supprimés, modules non comparés.
import { computed, inject, ref } from "vue";
import type { Element, ResultatAnalyse, Resume } from "../bindings";
import { CLE_LECTURE_SEULE } from "../lib/approbations";
import { disparus, ilYa, nouveautes } from "../lib/ecart";
import { dateCourte } from "../lib/format";
import { t } from "../lib/i18n";
import DialogueExport from "../composants/DialogueExport.vue";
import Icone from "../composants/icones/Icone.vue";
import ListeChangements from "../composants/ListeChangements.vue";
import ResumeChangements from "../composants/ResumeChangements.vue";
import StatutVerdict from "../composants/StatutVerdict.vue";
import SelecteurReference from "../composants/SelecteurReference.vue";

const props = defineProps<{
  resultat: ResultatAnalyse;
  elements: Element[];
  historique: Resume | null;
  selection: string | null;
  conservation: number;
}>();
defineEmits<{ selectionner: [e: Element]; resultat: [r: ResultatAnalyse]; conservation: [n: number] }>();

const dialogueExport = ref(false);
/** Rapport ouvert (3.2) : ni export ni changement de référence, la
 * comparaison est celle du rapport. */
const lectureSeuleRef = inject(CLE_LECTURE_SEULE, null);
const lectureSeule = computed(() => lectureSeuleRef?.value ?? false);
const ecart = computed(() => (props.resultat.suivi.type === "ecart" ? props.resultat.suivi.ecart : null));
const nouveaux = computed(() => (ecart.value ? nouveautes(ecart.value) : []));
const partis = computed(() => (ecart.value ? disparus(ecart.value) : []));
const nbAjouts = computed(() => nouveaux.value.filter((c) => c.nature === "ajout").length);
const nbModifies = computed(() => nouveaux.value.length - nbAjouts.value);
const nbSignales = computed(() => nouveaux.value.filter((c) => c.verdict === "aVerifier" || c.verdict === "aRetirer").length);
</script>

<template>
  <div class="vue">
    <header class="tete">
      <div class="ligne-titre">
        <h1>{{ t("changements.titre") }}</h1>
        <button v-if="!lectureSeule" type="button" @click="dialogueExport = true"><Icone nom="document" />{{ t("exportRapport.bouton") }}</button>
      </div>
      <p v-if="ecart" class="secondaire">
        {{ t("changements.compare", { date: dateCourte(ecart.precedentUnixMs), quand: ilYa(ecart.precedentUnixMs, ecart.actuelUnixMs) }) }}
        <template v-if="historique && !lectureSeule"> · {{ t("changements.historique", { n: historique.nombreAnalyses }) }}</template>
      </p>
      <SelecteurReference
        v-if="!lectureSeule"
        :resultat="resultat"
        :reference="ecart?.precedentUnixMs ?? null"
        :conservation="conservation"
        @resultat="$emit('resultat', $event)"
        @conservation="$emit('conservation', $event)"
      />
    </header>

    <template v-if="ecart">
      <div class="bilan card" role="group" :aria-label="t('changements.bilan')">
        <span class="case"><Icone nom="plus" :taille="20" /><strong class="chiffre">{{ nbAjouts }}</strong>{{ t("changements.nbNouveaux", { n: nbAjouts }) }}</span>
        <span class="case"><Icone nom="modifie" :taille="20" /><strong class="chiffre">{{ nbModifies }}</strong>{{ t("changements.nbModifies", { n: nbModifies }) }}</span>
        <span class="case"><Icone nom="moins" :taille="20" /><strong class="chiffre">{{ partis.length }}</strong>{{ t("changements.nbDisparus", { n: partis.length }) }}</span>
        <span v-if="nbSignales > 0" class="case fin">
          <StatutVerdict verdict="aVerifier" :libelle="t('apercu.aVerifier', { n: nbSignales })" />
          <span class="cap">{{ t("changements.parmiNouveaux") }}</span>
        </span>
      </div>
      <section v-if="nouveaux.length > 0 || partis.length === 0" class="bloc card">
        <h2>{{ t("changements.nouveaux") }} <span class="cap chiffre">{{ nouveaux.length }}</span></h2>
        <ResumeChangements :suivi="resultat.suivi" :elements="elements" :selection="selection" @selectionner="$emit('selectionner', $event)" />
      </section>
      <section v-if="partis.length > 0" class="bloc card">
        <h2>{{ t("changements.disparus") }} <span class="cap chiffre">{{ partis.length }}</span></h2>
        <ListeChangements :changements="partis" :elements="elements" :libelle="t('changements.disparus')" />
      </section>
      <ul v-if="ecart.modulesNonCompares.length > 0 || resultat.avis.length > 0" class="notes">
        <li v-for="m in ecart.modulesNonCompares" :key="m.module">
          <Icone nom="info" />{{ t(`ecart.nonCompare.${m.raison}`, { module: t(`module.${m.module}`) }) }}
        </li>
        <li v-for="(a, i) in resultat.avis" :key="i"><Icone nom="info" />{{ t(`ecart.avis.${a.type}`) }}</li>
      </ul>
    </template>
    <ResumeChangements v-else :suivi="resultat.suivi" :elements="elements" />
    <DialogueExport v-if="dialogueExport" @fermer="dialogueExport = false" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 24px; align-content: start; }
.tete { display: grid; gap: 4px; }
.ligne-titre { display: flex; gap: 12px; align-items: center; justify-content: space-between; }
.tete h1 { font-size: 28px; line-height: 36px; }
.tete > p { color: var(--text-2); font-size: 15px; }
.tete :deep(.reference) { margin-top: 16px; }
.bilan { display: flex; flex-wrap: wrap; align-items: stretch; }
.case { display: inline-flex; align-items: center; gap: 8px; padding: 14px 20px; color: var(--text-2); }
.case + .case { border-left: 1px solid var(--line); }
.case .icone { color: var(--text-2); }
.case strong { font-size: 22px; line-height: 28px; font-weight: 600; color: var(--text); font-family: var(--font-display); }
.bloc { overflow: hidden; }
.bloc h2 { display: flex; gap: 6px; align-items: baseline; padding: 16px 20px; border-bottom: 1px solid var(--line); font-size: 16px; }
.bloc :deep(.surface) { border: 0; border-radius: 0; }
.notes { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; color: var(--text-2); font-size: 12px; }
.notes li { display: flex; gap: 8px; align-items: center; }
</style>
