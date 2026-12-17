<script setup lang="ts">
// Liste de changements entre deux analyses : nature, élément, détail des
// attributs modifiés, emplacement, statut. Une ligne dont l'élément existe
// encore ouvre son détail.
import type { Changement, Element, Nature } from "../bindings";
import { contexte, texteDiff } from "../lib/ecart";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import type { NomIcone } from "./icones/traces";
import StatutVerdict from "./StatutVerdict.vue";

const props = defineProps<{ changements: Changement[]; elements: Element[]; selection?: string | null; libelle: string }>();
const emit = defineEmits<{ selectionner: [e: Element] }>();

const ICONES: Record<Nature, NomIcone> = {
  ajout: "plus",
  modification: "modifie",
  suppression: "moins",
  nouvellementSignale: "verif",
};

function element(c: Changement): Element | undefined {
  return props.elements.find((e) => e.cle === c.cle);
}

function ouvrir(c: Changement) {
  const e = element(c);
  if (e) emit("selectionner", e);
}
</script>

<template>
  <ul class="liste surface" :aria-label="libelle">
    <li v-for="c in changements" :key="`${c.nature}-${c.cle}`" :class="{ choisie: c.cle === selection }">
      <component
        :is="element(c) ? 'button' : 'div'"
        :type="element(c) ? 'button' : undefined"
        class="ligne"
        @click="ouvrir(c)"
      >
        <span :class="['rond', c.nature]" aria-hidden="true"><Icone :nom="ICONES[c.nature]" /></span>
        <span class="quoi">
          <span class="titre-ligne">
            <span class="nom">{{ c.libelle }}</span>
            <span :class="['nature', c.nature]">{{ t(`ecart.nature.${c.nature}`) }}</span>
          </span>
          <span class="contexte">
            {{ t(`genre.${c.genre}`) }}<template v-if="contexte(c, elements)"> · {{ contexte(c, elements) }}</template>
            <template v-if="c.incertain"> · {{ t("ecart.incertain") }}</template>
          </span>
          <span v-if="c.attributs.length > 0" class="diffs">
            <span v-for="d in c.attributs" :key="d.nom" class="diff mono">{{ texteDiff(d) }}</span>
          </span>
        </span>
        <span class="droite">
          <StatutVerdict v-if="c.nature !== 'suppression'" :verdict="c.verdict" :cle="c.cle" />
          <span v-if="element(c)" class="voir" aria-hidden="true">{{ t("changements.voir") }}<Icone nom="chevronDroite" /></span>
        </span>
      </component>
    </li>
  </ul>
</template>

<style scoped>
.liste { list-style: none; margin: 0; padding: 0; overflow: hidden; }
li + li { border-top: 1px solid var(--line); }
.ligne {
  display: grid;
  grid-template-columns: 32px minmax(0, 1fr) auto;
  gap: 16px;
  align-items: start;
  width: 100%;
  min-height: 0;
  padding: 16px 20px;
  border: none;
  border-radius: 0;
  background: transparent;
  text-align: left;
  font-weight: 400;
  white-space: normal;
}
button.ligne:hover:not(:disabled) { background: var(--hover); }
li.choisie .ligne { background: var(--accent-soft); }
button.ligne:focus-visible { box-shadow: inset 0 0 0 2px var(--accent); }
.rond {
  width: 32px;
  height: 32px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--neutral-soft);
  color: var(--neutral);
}
.rond.ajout { background: var(--accent-soft); color: var(--accent); }
.rond.nouvellementSignale { background: var(--warn-soft); color: var(--warn); }
.quoi { display: grid; gap: 2px; min-width: 0; }
.titre-ligne { display: flex; align-items: baseline; gap: 8px; flex-wrap: wrap; }
.nom { font-weight: 600; }
.nature { font-size: 12px; font-weight: 600; color: var(--text-3); }
.nature.nouvellementSignale { color: var(--warn); }
.contexte { color: var(--text-2); overflow-wrap: anywhere; }
.diffs {
  display: grid;
  gap: 2px;
  margin-top: 8px;
  padding: 8px 12px;
  border-radius: var(--radius-card);
  background: var(--surface-2);
  border: 1px solid var(--line);
  max-width: 520px;
}
.diff { color: var(--text-2); overflow-wrap: anywhere; }
.droite { display: flex; align-items: center; gap: 16px; }
.voir { display: inline-flex; align-items: center; gap: 4px; color: var(--accent); font-weight: 500; }
@media (max-width: 1180px) {
  .voir { display: none; }
}
</style>
