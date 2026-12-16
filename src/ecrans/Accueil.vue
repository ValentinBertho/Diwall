<script setup lang="ts">
// Aucune analyse encore : ce que Diwall examine, ce qu'il s'interdit, et
// le bouton pour lancer la première analyse. En mode parc, ce qui est
// relevé et où le rapport est déposé (cahier 3.6).
import { computed } from "vue";
import type { ParcVue } from "../bindings";
import { t } from "../lib/i18n";
import { ORDRE_SECTIONS, sectionDuModule } from "../lib/sections";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";

const props = defineProps<{ modules: string[]; parc?: ParcVue | null }>();
defineEmits<{ analyser: [] }>();

const sections = computed(() => {
  const presentes = new Set(props.modules.map(sectionDuModule));
  return ORDRE_SECTIONS.filter((s) => presentes.has(s));
});
const ICONES: Record<string, NomIcone> = { extensions: "extension", demarrage: "demarrage", systeme: "systeme", autres: "autres" };
const garanties = ["garantie1", "garantie2", "garantie3"];
</script>

<template>
  <main class="accueil">
    <section class="intro">
      <Icone nom="bouclier" :taille="40" class="bouclier" />
      <div>
        <h1>{{ t("accueil.titre") }}</h1>
        <p class="secondaire texte">{{ t("accueil.texte") }}</p>
        <button type="button" class="principal" @click="$emit('analyser')">
          <Icone nom="actualiser" />{{ t("accueil.analyser") }}
        </button>
      </div>
    </section>

    <section v-if="parc?.deposer && parc.dossier" class="surface carte transparence" aria-labelledby="titre-transparence">
      <h2 id="titre-transparence"><Icone nom="parc" />{{ t("transparence.titre") }}</h2>
      <p>{{ t("transparence.dossier", { dossier: parc.dossier }) }}</p>
      <p>{{ t("transparence.releve") }}</p>
      <p>{{ t("transparence.jamais") }}</p>
    </section>

    <div class="colonnes">
      <section class="surface carte">
        <h2>{{ t("accueil.examine") }}</h2>
        <ul>
          <li v-for="s in sections" :key="s">
            <Icone :nom="ICONES[s] ?? 'autres'" :taille="20" class="ico" />
            <div>
              <p class="nom">{{ t(`section.${s}`) }}</p>
              <p class="petit secondaire">{{ t(`sectionDescription.${s}`) }}</p>
            </div>
          </li>
        </ul>
      </section>
      <section class="surface carte">
        <h2>{{ t("accueil.garanties") }}</h2>
        <ul>
          <li v-for="g in garanties" :key="g">
            <Icone nom="ok" class="ok" />
            <p>{{ t(`accueil.${g}`) }}</p>
          </li>
        </ul>
      </section>
    </div>
  </main>
</template>

<style scoped>
.accueil { overflow: auto; padding: 32px 28px; display: grid; gap: 24px; align-content: start; max-width: 960px; }
.intro { display: flex; gap: 20px; align-items: flex-start; }
.bouclier { color: var(--accent); margin-top: 4px; }
.texte { max-width: 560px; margin: 4px 0 16px; }
.colonnes { display: grid; grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); gap: 12px; }
.carte { padding: 16px; }
.carte h2 { font-size: 14px; margin-bottom: 8px; }
ul { list-style: none; margin: 0; padding: 0; }
li { display: flex; gap: 12px; align-items: flex-start; padding: 8px 0; }
li + li { border-top: 1px solid var(--bordure); }
.ico { color: var(--accent); }
.ok { color: var(--succes); margin-top: 2px; }
.nom { font-weight: 600; }
.transparence { display: grid; gap: 6px; }
.transparence h2 { display: flex; gap: 8px; align-items: center; margin-bottom: 0; }
.transparence p { overflow-wrap: anywhere; }
</style>
