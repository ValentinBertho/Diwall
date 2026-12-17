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
  /** Un dossier de parc est configuré : entrée « Vue parc » dans « Suivi ». */
  parc?: boolean;
}>();
const courante = computed<IdVue | null>(() => (props.horsVues ? null : props.vue));
defineEmits<{ choisir: [vue: IdVue]; parc: [] }>();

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
  reconnus: "bouclier",
  actions: "annuler",
};
</script>

<template>
  <nav :class="['navigation', { inactive: !active }]" :aria-label="t('vue.navigation')">
    <p class="lbl titre">{{ t("vue.groupeAnalyse") }}</p>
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
          <span class="ic"><Icone :nom="ICONES.apercu" :taille="20" /></span>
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
          <span class="ic">
            <Icone :nom="ICONES[s.id]" :taille="20" />
            <span v-if="active && s.attention > 0" :class="['compteur', 'attention', { critique: s.aRetirer > 0 }]">
              {{ s.attention }}<span class="visuellement-masque"> {{ t("liste.statutAttention") }}</span>
            </span>
          </span>
          <span class="libelle">{{ t(`section.${s.id}`) }}</span>
        </button>
      </li>
    </ul>
    <p class="lbl titre">{{ t("vue.groupeSuivi") }}</p>
    <ul>
      <li>
        <button
          type="button"
          :class="{ courante: courante === 'changements' }"
          :aria-current="courante === 'changements' ? 'page' : undefined"
          :disabled="!active"
          :title="t('vue.changements')"
          @click="$emit('choisir', 'changements')"
        >
          <span class="ic">
            <Icone :nom="ICONES.changements" :taille="20" />
            <span v-if="active && changements" class="compteur neutre chiffre">{{ changements }}</span>
          </span>
          <span class="libelle">{{ t("vue.changements") }}</span>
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
          <span class="ic"><Icone :nom="ICONES.reconnus" :taille="20" /></span>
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
          <span class="ic"><Icone :nom="ICONES.actions" :taille="20" /></span>
          <span class="libelle">{{ t("vue.actions") }}</span>
        </button>
      </li>
      <li v-if="parc && !lectureSeule">
        <button
          type="button"
          :class="{ courante: horsVues }"
          :aria-current="horsVues ? 'page' : undefined"
          :title="t('barre.parc')"
          @click="$emit('parc')"
        >
          <span class="ic"><Icone nom="parc" :taille="20" /></span>
          <span class="libelle">{{ t("barre.parc") }}</span>
        </button>
      </li>
    </ul>
  </nav>
</template>

<style scoped>
.navigation {
  display: flex;
  flex-direction: column;
  padding: 12px 8px;
  overflow-y: auto;
  background: var(--bg);
  border-right: 1px solid var(--line);
}
.titre { padding: 8px 12px 6px; }
.titre:not(:first-child) { margin-top: 12px; }
ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 2px; }
button {
  width: 100%;
  min-height: 36px;
  border: none;
  background: transparent;
  border-radius: var(--radius-control);
  padding: 0 10px 0 12px;
  gap: 12px;
  position: relative;
  text-align: left;
  font-weight: 400;
}
button:hover:not(:disabled) { background: var(--hover); }
/* Avant la première analyse : entrées grisées, sans compteur. */
button:disabled { opacity: 1; color: var(--text-3); }
button.courante { background: var(--surface); font-weight: 600; box-shadow: var(--shadow-item); }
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
.ic { display: contents; }
.libelle { flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.compteur { order: 2; }
.compteur.critique { background: var(--crit-soft); color: var(--crit); }
/* Fenêtre étroite : rail d'icônes, libellés en infobulle et en aria. */
@media (max-width: 1180px) {
  .navigation { padding: 8px; align-items: center; }
  .titre { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  ul + .titre { margin-top: 0; }
  ul + .titre + ul { border-top: 1px solid var(--line); margin-top: 8px; padding-top: 8px; }
  button { width: 48px; min-height: 44px; justify-content: center; padding: 0; }
  .ic { display: block; position: relative; }
  .libelle { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .compteur { position: absolute; top: -8px; right: -12px; min-width: 16px; height: 16px; padding: 0 4px; font-size: 10px; }
}
</style>
