<script setup lang="ts">
// Première analyse (ou comparaison impossible) : ce qui a été installé ou
// mis à jour ces 30 derniers jours, d'après les dates relevées sur le PC.
import { computed } from "vue";
import type { Element } from "../bindings";
import { ajoutsRecents } from "../lib/bilan";
import { jourIso } from "../lib/format";
import { t } from "../lib/i18n";
import StatutVerdict from "./StatutVerdict.vue";

const props = defineProps<{ elements: Element[]; analyseMs: number; limite?: number; selection?: string | null }>();
defineEmits<{ selectionner: [e: Element] }>();
const tous = computed(() => ajoutsRecents(props.elements, props.analyseMs));
const visibles = computed(() => tous.value.slice(0, props.limite ?? tous.value.length));
</script>

<template>
  <div class="recents">
    <p class="intro">{{ tous.length > 0 ? t("recents.titre") : t("recents.aucun") }}</p>
    <ul v-if="tous.length > 0" :aria-label="t('recents.titre')">
      <li v-for="r in visibles" :key="r.point.tete.cle">
        <button type="button" :class="{ choisie: r.point.tete.cle === selection }" :data-cle="r.point.tete.cle" @click="$emit('selectionner', r.point.tete)">
          <span class="texte">
            <strong>{{ r.point.tete.libelle }}</strong>
            <span class="cap">{{ t(`genre.${r.point.tete.genre}`) }} · {{ jourIso(r.date, analyseMs) }}</span>
          </span>
          <StatutVerdict :verdict="r.point.tete.verdict" :cle="r.point.tete.cle" />
        </button>
      </li>
    </ul>
    <p class="cap note">
      <template v-if="visibles.length < tous.length">{{ t("recents.tronque", { n: tous.length - visibles.length }) }} · </template>{{ t("recents.premiere") }}
    </p>
  </div>
</template>

<style scoped>
.intro { padding: 12px 20px 4px; color: var(--text-2); }
ul { list-style: none; margin: 0; padding: 0; }
li + li { border-top: 1px solid var(--line); }
li button { width: 100%; height: auto; padding: 8px 20px; gap: 12px; border: 0; border-radius: 0; background: transparent; text-align: left; white-space: normal; font-weight: 400; }
li button:hover:not(:disabled) { background: var(--hover); }
li button.choisie { background: var(--accent-soft); }
.texte { flex: 1; min-width: 0; display: grid; overflow-wrap: anywhere; }
.note { padding: 8px 20px 14px; }
</style>
