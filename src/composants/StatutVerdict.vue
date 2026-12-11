<script setup lang="ts">
// Statut d'un élément : icône colorée + libellé, jamais la couleur seule.
// Un élément reconnu par l'utilisateur (VIG-53) s'affiche « Approuvé ».
import { computed, inject } from "vue";
import type { Verdict } from "../bindings";
import { CLE_APPROUVES } from "../lib/approbations";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";
import type { NomIcone } from "./icones/traces";

const props = defineProps<{ verdict: Verdict; cle?: string }>();
const approuves = inject(CLE_APPROUVES, null);
const approuve = computed(() => props.cle !== undefined && (approuves?.value.has(props.cle) ?? false));

const ICONES: Record<Verdict, NomIcone> = {
  aRetirer: "erreur",
  aVerifier: "attention",
  ok: "ok",
  nonEvalue: "neutre",
};
</script>

<template>
  <span :class="['statut', approuve ? 'statut-ok' : `statut-${verdict}`]">
    <Icone :nom="approuve ? 'ok' : ICONES[verdict]" />
    <span class="libelle">{{ approuve ? t("verdict.approuve") : t(`verdict.${verdict}`) }}</span>
  </span>
</template>

<style scoped>
.statut { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
.statut-ok .libelle, .statut-nonEvalue .libelle { color: var(--texte); }
.statut-aVerifier .libelle, .statut-aRetirer .libelle { font-weight: 600; }
</style>
