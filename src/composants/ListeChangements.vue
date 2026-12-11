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
  nouvellementSignale: "attention",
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
        <span :class="['nature', c.nature]">
          <Icone :nom="ICONES[c.nature]" />{{ t(`ecart.nature.${c.nature}`) }}
        </span>
        <span class="quoi">
          <span class="nom">{{ c.libelle }}</span>
          <span class="petit secondaire">
            {{ t(`genre.${c.genre}`) }}<template v-if="contexte(c, elements)"> · {{ contexte(c, elements) }}</template>
            <template v-if="c.incertain"> · {{ t("ecart.incertain") }}</template>
          </span>
          <span v-for="d in c.attributs" :key="d.nom" class="diff mono">{{ texteDiff(d) }}</span>
        </span>
        <StatutVerdict v-if="c.nature !== 'suppression'" :verdict="c.verdict" :cle="c.cle" class="statut" />
      </component>
    </li>
  </ul>
</template>

<style scoped>
.liste { list-style: none; margin: 0; padding: 0; overflow: hidden; }
li + li { border-top: 1px solid var(--bordure); }
.ligne {
  display: grid;
  grid-template-columns: 128px 1fr 128px;
  gap: 12px;
  align-items: start;
  width: 100%;
  min-height: 0;
  padding: 8px 12px;
  border: none;
  border-radius: 0;
  background: transparent;
  text-align: left;
  font-weight: 400;
}
button.ligne:hover:not(:disabled) { background: var(--survol); }
li.choisie .ligne { background: var(--selection); }
button.ligne:focus-visible { outline-offset: -2px; }
.nature { display: inline-flex; align-items: center; gap: 6px; color: var(--texte-2); }
.nature.ajout :deep(.icone) { color: var(--accent); }
.nature.nouvellementSignale { color: var(--attention); font-weight: 600; }
.quoi { display: grid; min-width: 0; }
.nom { font-weight: 600; }
.diff { font-size: 12px; color: var(--texte-2); overflow-wrap: anywhere; }
.statut { justify-self: start; }
</style>
