<script setup lang="ts">
// Une tuile par partie analysée : nombre d'éléments et statut résumé.
import type { Verdict } from "../bindings";
import { t } from "../lib/i18n";
import type { IdSection, ResumeSection } from "../lib/sections";
import Icone from "./icones/Icone.vue";
import { ICONE_SECTION } from "./icones/traces";
import StatutVerdict from "./StatutVerdict.vue";

defineProps<{ sections: ResumeSection[] }>();
defineEmits<{ choisir: [id: IdSection] }>();

function statut(s: ResumeSection): { verdict: Verdict; libelle: string } {
  if (s.attention > 0) return { verdict: s.aRetirer > 0 ? "aRetirer" : "aVerifier", libelle: t("apercu.aVerifier", { n: s.attention }) };
  if (s.lancesNonEvalues > 0) return { verdict: "nonEvalue", libelle: t("apercu.nonEvalues", { n: s.lancesNonEvalues }) };
  if (s.ok > 0) return { verdict: "ok", libelle: t("apercu.aucunProbleme") };
  return { verdict: "nonEvalue", libelle: t("apercu.nonEvalues", { n: s.nonEvalue }) };
}
</script>

<template>
  <div class="tuiles">
    <button v-for="s in sections" :key="s.id" type="button" class="card tuile" @click="$emit('choisir', s.id)">
      <span class="haut">
        <Icone :nom="ICONE_SECTION[s.id]" :taille="20" class="ico" />
        <span class="titre-tuile">{{ t(`section.${s.id}`) }}</span>
        <Icone nom="chevronDroite" class="chevron" />
      </span>
      <span class="cap">{{ t("apercu.elements", { n: s.total }) }}</span>
      <StatutVerdict v-bind="statut(s)" />
    </button>
  </div>
</template>

<style scoped>
.tuiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 16px; }
.tuile { display: grid; gap: 8px; justify-items: start; height: auto; padding: 16px; text-align: left; white-space: normal; font-weight: 400; }
.tuile:hover:not(:disabled) { background: var(--hover); }
.haut { display: flex; align-items: center; gap: 10px; width: 100%; }
.ico { color: var(--accent); }
.titre-tuile { font-weight: 600; flex: 1; }
.chevron { color: var(--text-3); }
</style>
