<script setup lang="ts">
// Barre latérale : vue d'ensemble, une entrée par section présente (avec le
// nombre d'éléments à vérifier), changements. Désactivée tant qu'aucune
// analyse n'est disponible.
import { computed } from "vue";
import { t } from "../lib/i18n";
import type { IdVue, ResumeSection } from "../lib/sections";
import Icone from "./icones/Icone.vue";
import type { NomIcone } from "./icones/traces";

/** `lectureSeule` : rapport ouvert (3.2), sans « Reconnus » ni « Actions »
 * (ils concernent ce PC). */
/** `horsVues` : un écran hors des vues (vue parc) est affiché, aucune
 * entrée n'est courante. */
const props = defineProps<{
  sections: ResumeSection[];
  vue: IdVue;
  changements: number | null;
  active: boolean;
  lectureSeule?: boolean;
  horsVues?: boolean;
}>();
const courante = computed<IdVue | null>(() => (props.horsVues ? null : props.vue));
defineEmits<{ choisir: [vue: IdVue] }>();

const ICONES: Record<IdVue, NomIcone> = {
  apercu: "apercu",
  extensions: "extension",
  navigateurs: "navigateurs",
  raccourcis: "raccourcis",
  telechargements: "telechargements",
  demarrage: "demarrage",
  accesDistance: "accesDistance",
  logiciels: "logiciels",
  comptes: "comptes",
  reglages: "reglages",
  systeme: "systeme",
  autres: "autres",
  changements: "historique",
  reconnus: "bouclierOk",
  actions: "actualiser",
};
</script>

<template>
  <nav class="navigation" :aria-label="t('vue.navigation')">
    <ul>
      <li>
        <button
          type="button"
          :class="{ courante: courante === 'apercu' }"
          :aria-current="courante === 'apercu' ? 'page' : undefined"
          :disabled="!active"
          :title="t('vue.apercu')"
          @click="$emit('choisir', 'apercu')"
        >
          <Icone :nom="ICONES.apercu" />
          <span class="libelle">{{ t("vue.apercu") }}</span>
        </button>
      </li>
      <li v-for="s in sections" :key="s.id">
        <button
          type="button"
          :class="{ courante: courante === s.id }"
          :aria-current="courante === s.id ? 'page' : undefined"
          :disabled="!active"
          :title="t(`section.${s.id}`)"
          @click="$emit('choisir', s.id)"
        >
          <Icone :nom="ICONES[s.id]" />
          <span class="libelle">{{ t(`section.${s.id}`) }}</span>
          <span v-if="active && s.attention > 0" :class="['pastille', { critique: s.aRetirer > 0 }]">
            {{ s.attention }}<span class="visuellement-masque"> {{ t("liste.statutAttention") }}</span>
          </span>
        </button>
      </li>
    </ul>
    <ul class="bas">
      <li>
        <button
          type="button"
          :class="{ courante: courante === 'changements' }"
          :aria-current="courante === 'changements' ? 'page' : undefined"
          :disabled="!active"
          :title="t('vue.changements')"
          @click="$emit('choisir', 'changements')"
        >
          <Icone :nom="ICONES.changements" />
          <span class="libelle">{{ t("vue.changements") }}</span>
          <span v-if="active && changements" class="compte chiffre">{{ changements }}</span>
        </button>
      </li>
      <li v-if="!lectureSeule">
        <button
          type="button"
          :class="{ courante: courante === 'reconnus' }"
          :aria-current="courante === 'reconnus' ? 'page' : undefined"
          :disabled="!active"
          :title="t('vue.reconnus')"
          @click="$emit('choisir', 'reconnus')"
        >
          <Icone :nom="ICONES.reconnus" />
          <span class="libelle">{{ t("vue.reconnus") }}</span>
        </button>
      </li>
      <li v-if="!lectureSeule">
        <button
          type="button"
          :class="{ courante: courante === 'actions' }"
          :aria-current="courante === 'actions' ? 'page' : undefined"
          :disabled="!active"
          :title="t('vue.actions')"
          @click="$emit('choisir', 'actions')"
        >
          <Icone :nom="ICONES.actions" />
          <span class="libelle">{{ t("vue.actions") }}</span>
        </button>
      </li>
    </ul>
  </nav>
</template>

<style scoped>
.navigation {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  padding: 8px 6px;
  overflow-y: auto;
}
ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
.bas { border-top: 1px solid var(--bordure); padding-top: 6px; }
button {
  width: 100%;
  min-height: 36px;
  border: none;
  background: transparent;
  border-radius: var(--rayon);
  padding: 0 10px;
  gap: 12px;
  position: relative;
  text-align: left;
}
button:hover:not(:disabled) { background: var(--survol); }
button:disabled { opacity: 0.45; }
button.courante { background: var(--surface); font-weight: 600; }
button.courante:hover:not(:disabled) { background: var(--surface); }
/* Repère de la page courante, comme la navigation de Windows 11. */
button.courante::before {
  content: "";
  position: absolute;
  left: 0;
  top: 10px;
  bottom: 10px;
  width: 3px;
  border-radius: 2px;
  background: var(--accent);
}
.libelle { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.pastille {
  min-width: 20px;
  height: 18px;
  padding: 0 6px;
  border-radius: 9px;
  background: var(--attention);
  color: #ffffff;
  font-size: 11px;
  font-weight: 600;
  line-height: 18px;
  text-align: center;
}
.pastille.critique { background: var(--critique); }
.compte { font-size: 12px; color: var(--texte-2); font-weight: 400; }
@media (prefers-color-scheme: dark) {
  .pastille { color: #1a1a1a; }
}
/* Fenêtre étroite : icônes seules, libellés en infobulle. */
@media (max-width: 1180px) {
  .navigation { padding: 8px 4px; }
  button { justify-content: center; padding: 0; }
  .libelle, .compte { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .pastille { position: absolute; top: 2px; right: 2px; min-width: 16px; height: 16px; line-height: 16px; padding: 0 4px; font-size: 10px; }
}
</style>
