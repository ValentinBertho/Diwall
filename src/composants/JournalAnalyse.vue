<script setup lang="ts">
// Détails de l'analyse, repliés : état de chaque module, durée,
// avertissements de lecture, base de réputation utilisée (révision, date,
// origine). Utiles au support, pas à la lecture courante. On peut y mettre à
// jour la base de réputation (VIG-61) : seul accès réseau de Diwall, à la
// demande de l'utilisateur.
import type { InfoBase, ResultatModule } from "../bindings";
import { duree } from "../lib/format";
import { existe, t } from "../lib/i18n";
import { useMiseAJourBase } from "../composables/useMiseAJourBase";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ modules: ResultatModule[]; reputation?: InfoBase }>();

const ORIGINES: Record<string, string> = {
  embarquee: "apercu.baseEmbarquee",
  locale: "apercu.baseLocale",
  aucune: "apercu.baseAucune",
};

const { enCours, message, lancer, annuler } = useMiseAJourBase();

const avertissementsBase = props.reputation?.avertissements ?? [];
const total =
  props.modules.reduce((n, m) => n + m.avertissements.length, 0) + avertissementsBase.length;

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
    <p v-if="reputation" class="base petit">
      <span class="secondaire">{{ t("apercu.base") }}</span>
      <span v-if="reputation.revision > 0" class="chiffre">
        {{ t("apercu.baseRevision", { n: reputation.revision, date: reputation.publieLe }) }}
      </span>
      <span class="secondaire">{{ t(ORIGINES[reputation.origine] ?? "apercu.baseAucune") }}</span>
    </p>
    <div class="mise-a-jour petit">
      <button type="button" :disabled="enCours" @click="lancer">
        <Icone nom="actualiser" />
        {{ enCours ? t("miseAJourBase.enCours") : t("miseAJourBase.bouton") }}
      </button>
      <button v-if="enCours" type="button" class="discret" @click="annuler">{{ t("miseAJourBase.annuler") }}</button>
      <span v-if="message" :class="['message', message.ton]" role="status">{{ t(message.cle, message.params) }}</span>
      <span v-else-if="!enCours" class="secondaire">{{ t("miseAJourBase.explication") }}</span>
    </div>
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
      <li v-for="(a, i) in avertissementsBase" :key="`base-${i}`">
        <Icone nom="info" class="info" />
        <div>
          <p>{{ texteAvertissement(a.code) }}</p>
          <p v-if="a.chemin" class="mono petit secondaire">{{ a.chemin }}</p>
        </div>
      </li>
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
.base { display: flex; flex-wrap: wrap; gap: 12px; margin: 0; padding: 8px 16px; border-bottom: 1px solid var(--bordure); }
.mise-a-jour { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; padding: 8px 16px; border-bottom: 1px solid var(--bordure); }
.message.succes { color: var(--succes); }
.message.erreur { color: var(--critique); }
.avertissements { list-style: none; margin: 0; padding: 8px 16px 12px; }
.avertissements li { display: flex; gap: 8px; padding: 6px 0; }
.info { color: var(--texte-3); margin-top: 2px; }
.mono { overflow-wrap: anywhere; }
</style>
