<script setup lang="ts">
// Avancement par module, alimenté par l'événement `progressionAnalyse`.
// Progression typographique : une ligne par module, un état en toutes
// lettres et un filet qui se remplit, pas de roue qui tourne.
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

function phase(e: EtatModule): "attente" | "enCours" | "fini" {
  return e === "attente" || e === "enCours" ? e : "fini";
}

function libelle(e: EtatModule): string {
  if (e === "attente" || e === "enCours") return t(`analyse.${e}`);
  return t(`statut.${e.type}`);
}
</script>

<template>
  <section class="analyse" aria-live="polite">
    <p class="surtitre">{{ t("analyse.sousTitre") }}</p>
    <h1>{{ t("analyse.titre") }}<span class="points" aria-hidden="true">…</span></h1>
    <p v-if="modules.length === 0" class="doux">{{ t("analyse.aucunModule") }}</p>
    <ol>
      <li v-for="(m, i) in modules" :key="m" :class="phase(avancement[m] ?? 'attente')">
        <span class="num">{{ String(i + 1).padStart(2, "0") }}</span>
        <span class="nom">{{ t(`module.${m}`) }}</span>
        <span class="etat">{{ libelle(avancement[m] ?? "attente") }}</span>
        <span class="jauge" aria-hidden="true"><span /></span>
      </li>
    </ol>
    <button type="button" @click="commands.annulerAnalyse()">{{ t("analyse.annuler") }}</button>
  </section>
</template>

<style scoped>
.analyse { padding-top: clamp(2.5rem, 9vh, 6rem); }
h1 { font-size: clamp(2.2rem, 4.5vw, 3.6rem); line-height: 1.05; margin: 1rem 0 2.5rem; }
.points { color: var(--signal); }
ol { list-style: none; padding: 0; margin: 0 0 2.5rem; }
li {
  display: grid;
  grid-template-columns: 2.6rem 1fr auto;
  align-items: baseline;
  padding: 0.9rem 0 0;
}
.num { font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); }
.nom { font-family: var(--titre); font-size: 1.3rem; }
.etat { font-family: var(--mono); font-size: 0.8rem; letter-spacing: 0.06em; text-transform: uppercase; color: var(--encre-3); }
.enCours .etat { color: var(--signal); }
.fini .etat { color: var(--encre); }
/* Le filet de chaque ligne sert de jauge : gris en attente, balayé pendant
 * l'analyse, plein une fois le module terminé. */
.jauge { grid-column: 1 / -1; height: 2px; margin-top: 0.9rem; overflow: hidden; background: var(--filet); }
.jauge span { display: block; height: 100%; width: 0; background: var(--encre); }
.enCours .jauge span { width: 35%; background: var(--signal); animation: balayage 1.4s ease-in-out infinite; }
.fini .jauge span { width: 100%; }
@keyframes balayage {
  from { transform: translateX(-100%); }
  to { transform: translateX(290%); }
}
@media (prefers-reduced-motion: reduce) {
  .enCours .jauge span { width: 100%; opacity: 0.5; }
}
</style>
