<script setup lang="ts">
// Tableau dense d'éléments : en-têtes triables (aria-sort), une ligne
// sélectionnable au clavier (flèches, Début, Fin, Entrée). Le focus suit
// la sélection, comme dans une liste Windows : le volet de détail se met
// à jour au fil des flèches.
import { computed, nextTick, ref } from "vue";
import type { Element } from "../bindings";
import { t } from "../lib/i18n";
import type { Colonne, Tri } from "../lib/tableau";
import Icone from "./icones/Icone.vue";
import StatutVerdict from "./StatutVerdict.vue";

const props = defineProps<{
  lignes: Element[];
  colonnes: Colonne[];
  elements: Element[];
  tri?: Tri;
  selection: string | null;
  libelle: string;
}>();
const emit = defineEmits<{ trier: [colonne: string]; selectionner: [e: Element] }>();

const corps = ref<HTMLElement | null>(null);
const gabarit = computed(() => props.colonnes.map((c) => c.largeur).join(" "));
// Ligne qui reçoit le focus par Tab : la sélection, sinon la première.
const active = computed(() =>
  props.lignes.some((e) => e.cle === props.selection) ? props.selection : (props.lignes[0]?.cle ?? null),
);

function triAria(c: Colonne): "ascending" | "descending" | "none" {
  if (!props.tri || props.tri.colonne !== c.id) return "none";
  return props.tri.sens === "asc" ? "ascending" : "descending";
}

async function deplacer(ev: KeyboardEvent, index: number) {
  const dernier = props.lignes.length - 1;
  const cibles: Record<string, number> = {
    ArrowDown: Math.min(index + 1, dernier),
    ArrowUp: Math.max(index - 1, 0),
    Home: 0,
    End: dernier,
    PageDown: Math.min(index + 10, dernier),
    PageUp: Math.max(index - 10, 0),
  };
  if (ev.key === "Enter" || ev.key === " ") {
    ev.preventDefault();
    const e = props.lignes[index];
    if (e) emit("selectionner", e);
    return;
  }
  const cible = cibles[ev.key];
  if (cible === undefined) return;
  ev.preventDefault();
  const e = props.lignes[cible];
  if (!e) return;
  emit("selectionner", e);
  await nextTick();
  corps.value?.querySelector<HTMLElement>(`[data-index="${cible}"]`)?.focus();
}
</script>

<template>
  <div class="tableau" role="grid" :aria-label="libelle" :aria-rowcount="lignes.length + 1">
    <div class="ligne entete" role="row" :style="{ gridTemplateColumns: gabarit }">
      <div v-for="c in colonnes" :key="c.id" role="columnheader" :aria-sort="tri ? triAria(c) : undefined">
        <button v-if="tri" type="button" class="tri" @click="emit('trier', c.id)">
          <span>{{ t(c.titre) }}</span>
          <Icone
            v-if="tri.colonne === c.id"
            :nom="tri.sens === 'asc' ? 'chevronHaut' : 'chevronBas'"
            :taille="12"
          />
        </button>
        <span v-else class="titre">{{ t(c.titre) }}</span>
      </div>
    </div>
    <div ref="corps" role="rowgroup">
      <div
        v-for="(e, i) in lignes"
        :key="e.cle"
        :class="['ligne', 'donnee', { choisie: e.cle === selection }]"
        role="row"
        :aria-selected="e.cle === selection"
        :data-index="i"
        :data-cle="e.cle"
        :tabindex="e.cle === active ? 0 : -1"
        :style="{ gridTemplateColumns: gabarit }"
        @click="emit('selectionner', e)"
        @keydown="deplacer($event, i)"
      >
        <div v-for="c in colonnes" :key="c.id" role="gridcell" :class="{ mono: c.mono, nom: c.id === 'nom' }">
          <StatutVerdict v-if="c.id === 'statut'" :verdict="e.verdict" :cle="e.cle" />
          <span v-else :title="c.valeur(e, elements)">{{ c.valeur(e, elements) }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.tableau {
  background: var(--surface);
  border: 1px solid var(--bordure);
  border-radius: var(--rayon-surface);
  overflow: hidden;
  min-width: 0;
}
.ligne { display: grid; align-items: center; column-gap: 12px; padding: 0 12px; }
.ligne > div { min-width: 0; display: flex; align-items: center; white-space: nowrap; }
.ligne > div > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.entete {
  height: 32px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--bordure);
  font-size: 12px;
  color: var(--texte-2);
}
.tri, .titre {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  min-height: 0;
  height: 24px;
  padding: 0 4px;
  margin-left: -4px;
  border: none;
  background: none;
  color: inherit;
  font-weight: 600;
}
.tri:hover:not(:disabled) { background: var(--survol); color: var(--texte); }
.donnee {
  height: var(--ligne);
  border-bottom: 1px solid var(--bordure);
  cursor: default;
  position: relative;
}
.donnee:last-child { border-bottom: none; }
.donnee:hover { background: var(--survol); }
.donnee.choisie { background: var(--selection); }
/* Repère de sélection à gauche, comme les listes de Windows 11. */
.donnee.choisie::before {
  content: "";
  position: absolute;
  left: 0;
  top: 8px;
  bottom: 8px;
  width: 3px;
  border-radius: 2px;
  background: var(--accent);
}
.donnee:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; }
.nom { font-weight: 600; }
.mono { font-size: 12px; color: var(--texte-2); }
</style>
