<script setup lang="ts">
// Avancement par module, alimenté par l'événement `progressionAnalyse` :
// une ligne par module avec son état et une barre de progression fine
// (indéterminée pendant l'analyse du module).
import { onMounted, onUnmounted, reactive } from "vue";
import { commands, events, type Statut } from "../bindings";
import { t } from "../lib/i18n";
import { sectionDuModule } from "../lib/sections";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";

const props = defineProps<{ modules: string[] }>();

type EtatModule = "attente" | "enCours" | Statut;
const avancement = reactive<Record<string, EtatModule>>(Object.fromEntries(props.modules.map((m) => [m, "attente"])));

let desabonner: (() => void) | null = null;
onMounted(async () => {
  desabonner = await events.progressionAnalyse.listen((e) => {
    avancement[e.payload.module] = e.payload.statut ?? "enCours";
  });
});
onUnmounted(() => desabonner?.());

function phase(e: EtatModule): "attente" | "enCours" | "fini" {
  return e === "attente" || e === "enCours" ? e : "fini";
}

function libelle(e: EtatModule): string {
  if (e === "attente" || e === "enCours") return t(`analyse.${e}`);
  return t(`statut.${e.type}`);
}

const ICONES: Record<string, NomIcone> = { extensions: "extension", demarrage: "demarrage", systeme: "systeme", autres: "autres" };
</script>

<template>
  <main class="analyse" aria-live="polite">
    <header>
      <h1>{{ t("analyse.titre") }}</h1>
      <p class="secondaire">{{ t("analyse.texte") }}</p>
    </header>
    <p v-if="modules.length === 0" class="secondaire">{{ t("analyse.aucunModule") }}</p>
    <ul v-else class="surface">
      <li v-for="m in modules" :key="m" :class="phase(avancement[m] ?? 'attente')">
        <Icone :nom="ICONES[sectionDuModule(m)] ?? 'autres'" :taille="20" class="ico" />
        <span class="nom">{{ t(`module.${m}`) }}</span>
        <span class="etat petit">{{ libelle(avancement[m] ?? "attente") }}</span>
        <span
          class="barre"
          role="progressbar"
          :aria-label="t(`module.${m}`)"
          :aria-valuenow="phase(avancement[m] ?? 'attente') === 'fini' ? 100 : undefined"
          aria-valuemin="0"
          aria-valuemax="100"
        ><span /></span>
      </li>
    </ul>
    <div>
      <button type="button" @click="commands.annulerAnalyse()">{{ t("analyse.annuler") }}</button>
    </div>
  </main>
</template>

<style scoped>
.analyse { overflow: auto; padding: 32px 28px; display: grid; gap: 16px; align-content: start; max-width: 720px; }
ul { list-style: none; margin: 0; padding: 4px 16px; }
li {
  display: grid;
  grid-template-columns: 20px 1fr auto;
  column-gap: 12px;
  row-gap: 8px;
  align-items: center;
  padding: 12px 0;
}
li + li { border-top: 1px solid var(--bordure); }
.ico { color: var(--accent); }
.attente .ico { color: var(--texte-3); }
.etat { color: var(--texte-2); }
.enCours .etat { color: var(--texte); font-weight: 600; }
.barre { grid-column: 2 / -1; height: 3px; border-radius: 2px; background: var(--bordure); overflow: hidden; }
.barre span { display: block; height: 100%; width: 0; background: var(--accent); border-radius: 2px; }
.enCours .barre span { width: 30%; animation: defile 1.2s ease-in-out infinite; }
.fini .barre span { width: 100%; }
@keyframes defile {
  from { transform: translateX(-100%); }
  to { transform: translateX(340%); }
}
@media (prefers-reduced-motion: reduce) {
  .enCours .barre span { width: 100%; opacity: 0.4; }
}
</style>
