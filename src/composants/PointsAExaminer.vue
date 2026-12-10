<script setup lang="ts">
// « À examiner » : les éléments jugés À retirer / À vérifier, numérotés,
// avec la raison en clair et les étapes proposées.
import type { Element } from "../bindings";
import { motifsAffiches } from "../lib/elements";
import { t } from "../lib/i18n";
import { phrasesCapacites } from "../lib/permissions";
import { localisation } from "../lib/rapport";

defineProps<{ points: Element[]; elements: Element[]; numero: string; evalue: boolean }>();
defineEmits<{ ouvrir: [e: Element, declencheur: HTMLElement] }>();

const num = (i: number) => String(i + 1).padStart(2, "0");
const larges = (e: Element) => phrasesCapacites(e).filter((c) => c.large);
</script>

<template>
  <section class="section" aria-labelledby="titre-points">
    <header>
      <span class="numero">{{ numero }}</span>
      <h2 id="titre-points">{{ t("resultat.points") }}</h2>
      <span class="compte">{{ points.length }}</span>
    </header>

    <p v-if="points.length === 0" class="rien">{{ t(evalue ? "resultat.aucunPoint" : "resultat.pointsNonEvalues") }}</p>

    <ol v-else class="points">
      <li v-for="(e, i) in points" :key="e.cle">
        <span class="num">{{ num(i) }}</span>
        <div class="corps">
          <p class="meta">
            <span :class="['verdict', e.verdict]">{{ t(`verdict.${e.verdict}`) }}</span>
            <span class="doux">{{ t(`genre.${e.genre}`) }}</span>
          </p>
          <h3>{{ e.libelle }}</h3>
          <p v-if="localisation(e, elements)" class="ou mono">{{ localisation(e, elements) }}</p>
          <div v-for="(m, k) in motifsAffiches(e)" :key="k" class="motif">
            <p>{{ m.texte }}</p>
            <ol v-if="m.etapes.length > 0" class="etapes">
              <li v-for="(etape, n) in m.etapes" :key="n">{{ etape }}</li>
            </ol>
          </div>
          <ul v-if="larges(e).length > 0" class="capacites">
            <li v-for="(c, k) in larges(e)" :key="k">{{ c.texte }}</li>
          </ul>
        </div>
        <button class="lien detail" type="button" @click="$emit('ouvrir', e, $event.currentTarget as HTMLElement)">
          {{ t("resultat.detail") }} <span aria-hidden="true">→</span>
        </button>
      </li>
    </ol>
  </section>
</template>

<style scoped>
.rien { font-family: var(--titre); font-style: italic; font-size: 1.35rem; color: var(--encre-2); }
.points { list-style: none; padding: 0; margin: 0; }
.points > li {
  display: grid;
  grid-template-columns: 3rem 1fr auto;
  gap: 0 1.5rem;
  padding: 1.4rem 0 1.5rem;
  border-bottom: 1px solid var(--filet);
}
.points > li:first-child { padding-top: 0.4rem; }
.num { font-family: var(--titre); font-size: 2rem; line-height: 1; color: var(--signal); font-variant-numeric: lining-nums; }
.meta { display: flex; gap: 0.9rem; align-items: baseline; font-size: 0.8rem; }
h3 { font-size: 1.45rem; line-height: 1.2; margin-top: 0.3rem; }
.ou { font-size: 0.8rem; color: var(--encre-3); margin-top: 0.25rem; }
.motif { margin-top: 0.8rem; max-width: 46rem; }
.motif > p { font-size: 1.02rem; }
.etapes { margin: 0.5rem 0 0; padding-left: 1.2rem; color: var(--encre-2); font-size: 0.92rem; }
.etapes li { padding: 0.12rem 0; }
.etapes li::marker { font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); }
.capacites { list-style: none; padding: 0; margin: 0.8rem 0 0; font-size: 0.92rem; }
.capacites li { padding-left: 1.2rem; position: relative; }
.capacites li::before { content: "—"; position: absolute; left: 0; color: var(--signal); }
.detail { align-self: start; white-space: nowrap; margin-top: 1.6rem; }
@media (max-width: 40rem) {
  .points > li { grid-template-columns: 2.2rem 1fr; }
  .detail { grid-column: 2; margin-top: 0.8rem; justify-self: start; }
}
</style>
