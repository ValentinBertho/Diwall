<script setup lang="ts">
// Détails de l'analyse, repliés : état de chaque module, durée,
// avertissements de lecture. Utiles au support, pas à la lecture courante.
import type { ResultatModule } from "../bindings";
import { duree } from "../lib/format";
import { existe, t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ modules: ResultatModule[] }>();

const total = props.modules.reduce((n, m) => n + m.avertissements.length, 0);

function texteAvertissement(code: string): string {
  return existe(`avertissement.${code}`) ? t(`avertissement.${code}`) : t("avertissement.inconnu");
}
</script>

<template>
  <details class="journal surface">
    <summary>
      <Icone nom="chevronDroite" class="chevron" />
      <h2>{{ t("apercu.journal") }}</h2>
      <span class="petit secondaire">{{ t("apercu.avertissements", { n: total }) }}</span>
    </summary>
    <table>
      <thead>
        <tr>
          <th scope="col">{{ t("apercu.colonneModule") }}</th>
          <th scope="col">{{ t("apercu.colonneEtat") }}</th>
          <th scope="col" class="nombre">{{ t("apercu.colonneElements") }}</th>
          <th scope="col" class="nombre">{{ t("apercu.colonneDuree") }}</th>
          <th scope="col" class="nombre">{{ t("apercu.colonneAvertissements") }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="m in modules" :key="m.module">
          <td>{{ t(`module.${m.module}`) }}</td>
          <td>{{ t(`statut.${m.statut.type}`) }}</td>
          <td class="nombre chiffre">{{ m.elements.length }}</td>
          <td class="nombre chiffre">{{ duree(m.dureeMs) }}</td>
          <td class="nombre chiffre">{{ m.avertissements.length }}</td>
        </tr>
      </tbody>
    </table>
    <ul v-if="total > 0" class="avertissements">
      <template v-for="m in modules" :key="m.module">
        <li v-for="(a, i) in m.avertissements" :key="`${m.module}-${i}`">
          <Icone nom="info" class="info" />
          <div>
            <p>{{ texteAvertissement(a.code) }}</p>
            <p v-if="a.chemin" class="mono petit secondaire">{{ a.chemin }}</p>
          </div>
        </li>
      </template>
    </ul>
  </details>
</template>

<style scoped>
.journal { overflow: hidden; }
summary { display: flex; align-items: center; gap: 10px; height: 44px; padding: 0 16px; cursor: pointer; list-style: none; }
summary::-webkit-details-marker { display: none; }
summary h2 { font-size: 14px; flex: 1; }
.chevron { color: var(--texte-2); transition: transform 120ms; }
details[open] .chevron { transform: rotate(90deg); }
table { width: 100%; border-collapse: collapse; border-top: 1px solid var(--bordure); }
th { font-size: 12px; font-weight: 600; color: var(--texte-2); text-align: left; background: var(--surface-2); }
th, td { height: 32px; padding: 0 16px; border-bottom: 1px solid var(--bordure); }
.nombre { text-align: right; }
.avertissements { list-style: none; margin: 0; padding: 8px 16px 12px; }
.avertissements li { display: flex; gap: 8px; padding: 6px 0; }
.info { color: var(--texte-3); margin-top: 2px; }
.mono { overflow-wrap: anywhere; }
</style>
