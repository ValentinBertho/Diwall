<script setup lang="ts">
import { computed } from "vue";
import type { ResultatAnalyse } from "../bindings";
import ArbreElements from "../composants/ArbreElements.vue";
import DepuisDerniereAnalyse from "../composants/DepuisDerniereAnalyse.vue";
import { dateHeure, duree } from "../lib/format";
import { resume } from "../lib/elements";
import { existe, t } from "../lib/i18n";

const props = defineProps<{ resultat: ResultatAnalyse }>();
const rapport = computed(() => props.resultat.rapport);
const tousLesElements = computed(() => rapport.value.modules.flatMap((m) => m.elements));
defineEmits<{ relancer: [] }>();

function texteAvertissement(code: string): string {
  return existe(`avertissement.${code}`) ? t(`avertissement.${code}`) : t("avertissement.inconnu");
}
</script>

<template>
  <section>
    <div class="entete">
      <div>
        <h1>{{ t("resultat.titre") }}</h1>
        <p class="doux">
          {{ t("resultat.realiseeLe", { date: dateHeure(rapport.debutUnixMs), duree: duree(rapport.dureeMs) }) }}
        </p>
      </div>
      <button class="principal" type="button" @click="$emit('relancer')">{{ t("resultat.relancer") }}</button>
    </div>

    <DepuisDerniereAnalyse :suivi="resultat.suivi" :avis="resultat.avis" :elements="tousLesElements" />

    <p v-if="rapport.modules.length === 0" class="doux">{{ t("analyse.aucunModule") }}</p>

    <article v-for="m in rapport.modules" :key="m.module" class="carte module">
      <h2>{{ t(`module.${m.module}`) }}</h2>
      <p class="doux">
        {{ t(`statut.${m.statut.type}`) }} ·
        {{ t("resultat.elements", { n: m.elements.length }) }} ·
        {{ t("resultat.avertissements", { n: m.avertissements.length }) }} ·
        <span class="chiffre">{{ duree(m.dureeMs) }}</span>
      </p>
      <p v-if="m.elements.length > 0" class="resume">{{ resume(m.elements) }}</p>

      <details>
        <summary>{{ t("resultat.inventaire") }}</summary>
        <ArbreElements :elements="m.elements" :parent="null" />
      </details>

      <details v-if="m.avertissements.length > 0 || m.statut.type === 'echec'">
        <summary>{{ t("resultat.detailsTechniques") }}</summary>
        <p v-if="m.statut.type === 'echec'" class="mono">{{ m.statut.code }} : {{ m.statut.detail }}</p>
        <ul class="avertissements">
          <li v-for="(a, i) in m.avertissements" :key="i">
            {{ texteAvertissement(a.code) }}
            <span v-if="a.chemin" class="mono doux">{{ a.chemin }}</span>
            <span class="mono doux"> ({{ a.detail }})</span>
          </li>
        </ul>
      </details>
    </article>
  </section>
</template>

<style scoped>
.entete { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
h1 { margin-bottom: 0; }
.module { margin-top: 1rem; }
.resume { font-weight: 600; margin: 0.25rem 0; }
h2 { font-size: 1.15rem; margin: 0; }
summary { cursor: pointer; font-weight: 600; margin-top: 0.5rem; }
.avertissements { font-size: 0.85rem; }
.avertissements .mono { display: block; word-break: break-all; }
</style>
