<script setup lang="ts">
// Notes techniques : état de chaque module et difficultés de lecture.
// Repliées : utiles au support, pas à la lecture du rapport.
import type { ResultatModule } from "../bindings";
import { duree } from "../lib/format";
import { existe, t } from "../lib/i18n";

defineProps<{ modules: ResultatModule[]; numero: string }>();

function texteAvertissement(code: string): string {
  return existe(`avertissement.${code}`) ? t(`avertissement.${code}`) : t("avertissement.inconnu");
}
</script>

<template>
  <details class="section notes">
    <summary>
      <span class="numero">{{ numero }}</span>
      <h2>{{ t("resultat.notes") }}</h2>
      <span class="compte">{{ modules.reduce((n, m) => n + m.avertissements.length, 0) }}</span>
    </summary>
    <p v-if="modules.length === 0" class="doux">{{ t("analyse.aucunModule") }}</p>
    <div v-for="m in modules" :key="m.module" class="module">
      <p class="tete">
        <span class="nom">{{ t(`module.${m.module}`) }}</span>
        <span class="mono doux">
          {{ t(`statut.${m.statut.type}`) }} · {{ t("resultat.elements", { n: m.elements.length }) }} ·
          {{ duree(m.dureeMs) }}
        </span>
      </p>
      <p v-if="m.statut.type === 'echec'" class="mono petit">{{ m.statut.code }} : {{ m.statut.detail }}</p>
      <ul v-if="m.avertissements.length > 0">
        <li v-for="(a, i) in m.avertissements" :key="i">
          {{ texteAvertissement(a.code) }}
          <span v-if="a.chemin" class="mono doux petit bloc">{{ a.chemin }}</span>
          <span class="mono doux petit bloc">{{ a.detail }}</span>
        </li>
      </ul>
      <p v-else class="doux petit">{{ t("resultat.aucuneNote") }}</p>
    </div>
  </details>
</template>

<style scoped>
summary { display: flex; align-items: baseline; gap: 1rem; cursor: pointer; list-style: none; }
summary::-webkit-details-marker { display: none; }
summary .numero { font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); min-width: 2.2rem; }
summary h2 { font-size: 1.6rem; line-height: 1.15; }
summary .compte { margin-left: auto; font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); }
.module { padding: 0.9rem 0; border-bottom: 1px solid var(--filet); }
.module:first-of-type { margin-top: 1rem; }
.tete { display: flex; justify-content: space-between; gap: 1rem; flex-wrap: wrap; }
.nom { font-weight: 600; }
.petit { font-size: 0.8rem; }
.bloc { display: block; word-break: break-all; }
ul { margin: 0.5rem 0 0; padding-left: 1.2rem; font-size: 0.9rem; }
li { padding: 0.2rem 0; }
</style>
