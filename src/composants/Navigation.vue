<script setup lang="ts">
// Barre latérale : bilan, ce qui a changé, détail de l'analyse, mes
// décisions. Désactivée tant qu'aucune analyse n'est disponible. « Vue
// parc » s'ajoute seulement si un dossier de parc est configuré.
import { computed } from "vue";
import { t } from "../lib/i18n";
import { estSection, type IdVue } from "../lib/sections";
import Icone from "./icones/Icone.vue";
import type { NomIcone } from "./icones/traces";

type Entree = "apercu" | "changements" | "detail" | "decisions";

/** `lectureSeule` : rapport ouvert (3.2), sans « Mes décisions » (elles
 * concernent ce PC). `horsVues` : un écran hors des vues (vue parc) est
 * affiché, aucune entrée n'est courante. */
const props = defineProps<{
  vue: IdVue;
  /** Points à regarder, et si l'un d'eux est à régler maintenant. */
  points: number;
  urgent: boolean;
  changements: number | null;
  active: boolean;
  lectureSeule?: boolean;
  horsVues?: boolean;
  parc?: boolean;
}>();
defineEmits<{ choisir: [vue: IdVue]; parc: [] }>();

const courante = computed<Entree | null>(() => (props.horsVues ? null : estSection(props.vue) ? "detail" : (props.vue as Entree)));
const ENTREES: { id: Entree; icone: NomIcone }[] = [
  { id: "apercu", icone: "apercu" },
  { id: "changements", icone: "historique" },
  { id: "detail", icone: "autres" },
  { id: "decisions", icone: "bouclier" },
];
const entrees = computed(() => ENTREES.filter((e) => !(props.lectureSeule && e.id === "decisions")));
</script>

<template>
  <nav :class="['navigation', { inactive: !active }]" :aria-label="t('vue.navigation')">
    <ul>
      <li v-for="e in entrees" :key="e.id">
        <button
          type="button"
          :class="{ courante: courante === e.id }"
          :aria-current="courante === e.id ? 'page' : undefined"
          :disabled="!active"
          :title="t(`vue.${e.id}`)"
          @click="$emit('choisir', e.id)"
        >
          <span class="ic">
            <Icone :nom="e.icone" :taille="20" />
            <span v-if="active && e.id === 'apercu' && points > 0" :class="['compteur', 'attention', { critique: urgent }]">
              {{ points }}<span class="visuellement-masque"> {{ t("liste.statutAttention") }}</span>
            </span>
            <span v-else-if="active && e.id === 'changements' && changements" class="compteur neutre chiffre">{{ changements }}</span>
          </span>
          <span class="libelle">{{ t(`vue.${e.id}`) }}</span>
        </button>
      </li>
      <li v-if="parc && !lectureSeule">
        <button type="button" :class="{ courante: horsVues }" :aria-current="horsVues ? 'page' : undefined" :title="t('barre.parc')" @click="$emit('parc')">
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
/* En contraste élevé, les fonds disparaissent : le repère reste visible. */
@media (forced-colors: active) {
  button.courante { border: 1px solid Highlight; }
  button.courante::before { background: Highlight; forced-color-adjust: none; }
}
/* Fenêtre étroite : rail d'icônes, libellés en infobulle et en aria. */
@media (max-width: 1180px) {
  .navigation { padding: 8px; align-items: center; }
  button { width: 48px; min-height: 44px; justify-content: center; padding: 0; }
  .ic { display: block; position: relative; }
  .libelle { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .compteur { position: absolute; top: -8px; right: -12px; min-width: 16px; height: 16px; padding: 0 4px; font-size: 10px; }
}
</style>
