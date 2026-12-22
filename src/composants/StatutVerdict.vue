<script setup lang="ts">
// Pastille de statut : forme + mot + couleur, jamais la couleur seule.
// Un élément reconnu par l'utilisateur (VIG-53) s'affiche « Reconnu » ;
// un élément OK dont Diwall a quelque chose à dire, « À savoir ».
// `libelle` remplace le mot (« 2 à vérifier »), la forme reste celle du statut.
import { computed, inject } from "vue";
import type { Verdict } from "../bindings";
import { CLE_A_SAVOIR, CLE_APPROUVES } from "../lib/approbations";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import { ICONE_VERDICT } from "./icones/traces";

const props = defineProps<{ verdict: Verdict; cle?: string; libelle?: string }>();
const approuves = inject(CLE_APPROUVES, null);
const approuve = computed(() => props.cle !== undefined && (approuves?.value.has(props.cle) ?? false));
const savoirs = inject(CLE_A_SAVOIR, null);
const savoir = computed(() => props.cle !== undefined && props.verdict === "ok" && (savoirs?.value.has(props.cle) ?? false));
const effectif = computed<Verdict>(() => (approuve.value ? "ok" : props.verdict));
const texte = computed(() => props.libelle ?? (approuve.value ? t("verdict.approuve") : savoir.value ? t("verdict.aSavoir") : t(`verdict.${props.verdict}`)));
</script>

<template>
  <span :class="['chip', savoir ? 'chip-nonEvalue' : `chip-${effectif}`]">
    <Icone :nom="savoir ? 'info' : ICONE_VERDICT[effectif]" :trait="1.8" />
    <span>{{ texte }}</span>
  </span>
</template>

<style scoped>
.chip {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 24px;
  padding: 0 10px 0 6px;
  border-radius: var(--radius-pill);
  font-size: 13px;
  line-height: 16px;
  font-weight: 600;
  white-space: nowrap;
}
.chip-ok { background: var(--ok-soft); color: var(--ok); }
.chip-aVerifier { background: var(--warn-soft); color: var(--warn); }
.chip-aRetirer { background: var(--crit-soft); color: var(--crit); }
.chip-nonEvalue { background: var(--neutral-soft); color: var(--neutral); }
</style>
