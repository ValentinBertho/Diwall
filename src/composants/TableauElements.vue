<script setup lang="ts">
// Tableau dense d'éléments : en-têtes triables (aria-sort), une ligne
// sélectionnable au clavier (flèches, Début, Fin, Entrée). Le focus suit
// la sélection, comme dans une liste Windows : le volet de détail se met
// à jour au fil des flèches.
import { computed, inject, nextTick, ref } from "vue";
import type { Element } from "../bindings";
import { CLE_NOUVEAUX } from "../lib/approbations";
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
  /** Chevron en fin de ligne : la ligne ouvre un détail (vue d'ensemble). */
  chevron?: boolean;
}>();
const nouveaux = inject(CLE_NOUVEAUX, null);
const emit = defineEmits<{ trier: [colonne: string]; selectionner: [e: Element] }>();

const corps = ref<HTMLElement | null>(null);
const gabarit = computed(() => [...props.colonnes.map((c) => c.largeur), ...(props.chevron ? ["20px"] : [])].join(" "));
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
      <div v-if="chevron" aria-hidden="true" />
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
        <div v-for="c in colonnes" :key="c.id" role="gridcell" :class="{ mono: c.mono, nom: c.id === 'nom', double: c.legende }">
          <StatutVerdict v-if="c.id === 'statut'" :verdict="e.verdict" :cle="e.cle" />
          <template v-else-if="c.legende">
            <span class="principal-ligne">
              <span class="valeur" :title="c.valeur(e, elements)">{{ c.valeur(e, elements) }}</span>
              <span v-if="c.id === 'nom' && nouveaux?.get(e.cle)" :class="['tag', { neutre: nouveaux.get(e.cle) === 'modifie' }]">
                {{ t(`tableau.${nouveaux.get(e.cle)}`) }}
              </span>
            </span>
            <span v-if="c.legende(e, elements)" class="cap legende">{{ c.legende(e, elements) }}</span>
          </template>
          <span v-else :title="c.valeur(e, elements)">{{ c.valeur(e, elements) }}</span>
        </div>
        <div v-if="chevron" class="chevron" aria-hidden="true"><Icone nom="chevronDroite" /></div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.tableau {
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  overflow: hidden;
  min-width: 0;
}
.ligne { display: grid; align-items: center; column-gap: 16px; padding: 0 16px; }
.ligne > div { min-width: 0; display: flex; align-items: center; white-space: nowrap; }
.ligne > div > span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.entete {
  height: var(--row-tech);
  background: var(--surface-2);
  border-bottom: 1px solid var(--line);
  font-size: 12px;
  color: var(--text-2);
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
.tri:hover:not(:disabled) { background: var(--hover); color: var(--text); }
.donnee {
  min-height: var(--row-read);
  padding-top: 10px;
  padding-bottom: 10px;
  border-bottom: 1px solid var(--line);
  cursor: default;
}
.donnee:last-child { border-bottom: none; }
.donnee:hover { background: var(--hover); }
.donnee.choisie { background: var(--accent-soft); }
.donnee:focus-visible { outline: 2px solid var(--accent); outline-offset: -2px; box-shadow: none; }
.nom { font-weight: 600; }
.double { flex-direction: column; align-items: flex-start !important; white-space: normal !important; }
.principal-ligne { display: flex; align-items: center; gap: 8px; min-width: 0; max-width: 100%; }
.valeur { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.legende { font-weight: 400; color: var(--text-2); overflow: hidden; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; }
.mono { font-size: 12.5px; color: var(--text); }
.chevron { color: var(--text-3); justify-content: flex-end; }
</style>
