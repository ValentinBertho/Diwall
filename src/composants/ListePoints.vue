<script setup lang="ts">
// Lignes du bilan : un logiciel par ligne, la raison en une phrase, et le
// nombre de profils concernés. Le statut n'est pas répété : l'icône et le
// titre de la liste le disent.
import type { Element } from "../bindings";
import { motifPrincipal, nombreProfils, urgent, type Point } from "../lib/bilan";
import { texteMotif } from "../lib/elements";
import { t } from "../lib/i18n";
import { localisation } from "../lib/rapport";
import { sectionDuGenre } from "../lib/sections";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ points: Point[]; elements: Element[]; selection: string | null; libelle: string; savoir?: boolean }>();
defineEmits<{ selectionner: [e: Element] }>();

function raison(e: Element): string {
  const m = motifPrincipal(e);
  return m ? texteMotif(m, e.libelle) : "";
}
function ou(p: Point): string {
  if (nombreProfils(p) > 1) return t("apercu.dansProfils", { n: nombreProfils(p) });
  return localisation(p.tete, props.elements);
}
const lieu = (p: Point) => [t(`section.${sectionDuGenre(p.tete.genre)}`), ou(p)].filter(Boolean).join(" · ");
</script>

<template>
  <ul class="points" :aria-label="libelle">
    <li v-for="p in points" :key="p.tete.cle">
      <button
        type="button"
        :class="['donnee', { choisie: p.membres.some((m) => m.cle === selection) }]"
        :data-cle="p.tete.cle"
        @click="$emit('selectionner', p.tete)"
      >
        <Icone :nom="savoir ? 'info' : urgent(p.tete) ? 'retirer' : 'verif'" :taille="20" :class="savoir ? 'neutre' : urgent(p.tete) ? 'critique' : 'attention'" />
        <span class="texte">
          <strong>{{ p.tete.libelle }}</strong>
          <span>{{ raison(p.tete) }}</span>
          <span class="cap">{{ lieu(p) }}</span>
        </span>
        <Icone nom="chevronDroite" class="chevron" />
      </button>
    </li>
  </ul>
</template>

<style scoped>
.points { list-style: none; margin: 0; padding: 0; }
li + li { border-top: 1px solid var(--line); }
.donnee {
  width: 100%;
  height: auto;
  padding: 12px 20px;
  gap: 14px;
  align-items: flex-start;
  border: 0;
  border-radius: 0;
  background: transparent;
  text-align: left;
  white-space: normal;
  font-weight: 400;
}
.donnee:hover:not(:disabled) { background: var(--hover); }
.donnee.choisie { background: var(--accent-soft); }
.donnee:focus-visible { box-shadow: inset 0 0 0 2px var(--accent); }
.texte { flex: 1; min-width: 0; display: grid; gap: 2px; overflow-wrap: anywhere; }
.donnee > .icone { flex: none; margin-top: 1px; }
.critique { color: var(--crit); }
.attention { color: var(--warn); }
.neutre { color: var(--neutral); }
.chevron { color: var(--text-3); align-self: center; }
</style>
