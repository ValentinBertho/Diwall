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
      <section v-if="nouveaux.length > 0 || partis.length === 0" class="bloc">
        <h2>{{ t("changements.nouveaux") }} <span class="secondaire chiffre">{{ nouveaux.length }}</span></h2>
        <ResumeChangements :suivi="resultat.suivi" :elements="elements" :selection="selection" @selectionner="$emit('selectionner', $event)" />
      </section>
      <section v-if="partis.length > 0" class="bloc">
        <h2>{{ t("changements.disparus") }} <span class="secondaire chiffre">{{ partis.length }}</span></h2>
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
.vue { display: grid; gap: 20px; align-content: start; }
.ligne-titre { display: flex; gap: 12px; align-items: center; justify-content: space-between; }
.bloc h2 { margin-bottom: 8px; display: flex; gap: 8px; align-items: baseline; }
.bloc h2 .secondaire { font-weight: 400; font-size: 14px; }
.notes { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; color: var(--texte-2); font-size: 12px; }
.notes li { display: flex; gap: 8px; align-items: center; }
</style>
