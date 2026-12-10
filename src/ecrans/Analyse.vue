<script setup lang="ts">
// Avancement par module, alimenté par l'événement `progressionAnalyse`.
import { onMounted, onUnmounted, reactive } from "vue";
import { commands, events, type Statut } from "../bindings";
import { t } from "../lib/i18n";

const props = defineProps<{ modules: string[] }>();

type EtatModule = "attente" | "enCours" | Statut;
const avancement = reactive<Record<string, EtatModule>>(
  Object.fromEntries(props.modules.map((m) => [m, "attente"])),
);

let desabonner: (() => void) | null = null;
onMounted(async () => {
  desabonner = await events.progressionAnalyse.listen((e) => {
    avancement[e.payload.module] = e.payload.statut ?? "enCours";
  });
});
onUnmounted(() => desabonner?.());

function libelle(e: EtatModule): string {
  if (e === "attente" || e === "enCours") return t(`analyse.${e}`);
  return t(`statut.${e.type}`);
}
</script>

<template>
  <section aria-live="polite">
    <h1>{{ t("analyse.titre") }}</h1>
    <p v-if="modules.length === 0" class="doux">{{ t("analyse.aucunModule") }}</p>
    <ul>
      <li v-for="m in modules" :key="m" class="carte">
        <span>{{ t(`module.${m}`) }}</span>
        <span class="doux">{{ libelle(avancement[m] ?? "attente") }}</span>
      </li>
    </ul>
    <button type="button" @click="commands.annulerAnalyse()">{{ t("analyse.annuler") }}</button>
  </section>
</template>

<style scoped>
ul { list-style: none; padding: 0; display: grid; gap: 0.5rem; }
li { display: flex; justify-content: space-between; }
</style>
