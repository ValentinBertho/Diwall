<script setup lang="ts">
// Répartition des statuts : barre segmentée proportionnelle aux effectifs,
// légende dessous (forme + chiffre + mot). Elle remplace tout score : on
// montre des comptes, pas une note.
import { computed } from "vue";
import type { Verdict } from "../bindings";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import { ICONE_VERDICT } from "./icones/traces";

const props = defineProps<{ compte: Record<Verdict, number>; meta?: string }>();
const ORDRE: Verdict[] = ["ok", "aVerifier", "aRetirer", "nonEvalue"];
const segments = computed(() => ORDRE.filter((v) => props.compte[v] > 0).map((v) => ({ v, n: props.compte[v] })));
const resume = computed(() => ORDRE.map((v) => t(`statuts.${v}`, { n: props.compte[v] })).join(", "));
</script>

<template>
  <div class="statuts">
    <div class="barre" role="img" :aria-label="resume">
      <span v-for="s in segments" :key="s.v" :class="['segment', s.v]" :style="{ flexGrow: s.n }" />
    </div>
    <div class="legende">
      <span v-for="v in ORDRE" :key="v" :class="['entree', v]">
        <Icone :nom="ICONE_VERDICT[v]" :taille="14" :trait="1.8" />
        <strong class="chiffre">{{ compte[v] }}</strong>
        <span>{{ t(`statuts.mot.${v}`) }}</span>
      </span>
      <span v-if="meta" class="meta">{{ meta }}</span>
    </div>
  </div>
</template>

<style scoped>
.statuts { display: grid; gap: 8px; }
.barre { display: flex; gap: 2px; height: 8px; border-radius: var(--radius-pill); overflow: hidden; background: var(--neutral-soft); }
.segment { flex-basis: 0; min-width: 4px; }
.segment.ok { background: var(--ok); }
.segment.aVerifier { background: var(--warn); }
.segment.aRetirer { background: var(--crit); }
.segment.nonEvalue { background: var(--neutral); }
.legende { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 20px; font-size: 12px; color: var(--text-2); }
.entree { display: inline-flex; align-items: center; gap: 6px; }
.entree strong { color: var(--text); font-weight: 600; }
.entree.ok .icone { color: var(--ok); }
.entree.aVerifier .icone { color: var(--warn); }
.entree.aRetirer .icone { color: var(--crit); }
.entree.nonEvalue .icone { color: var(--neutral); }
.meta { margin-left: auto; }
</style>
