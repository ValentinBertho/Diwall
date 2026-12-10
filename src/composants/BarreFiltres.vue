<script setup lang="ts">
// Barre d'outils au-dessus d'un tableau : recherche, statut, emplacement,
// nombre de lignes affichées.
import type { Filtre, Origine } from "../lib/tableau";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

defineProps<{ filtre: Filtre; lieux: Origine[]; affiches: number; total: number; actif: boolean }>();
defineEmits<{ reinitialiser: [] }>();

const STATUTS = [
  ["tous", "liste.statutTous"],
  ["attention", "liste.statutAttention"],
  ["ok", "liste.statutOk"],
  ["nonEvalue", "liste.statutNonEvalue"],
] as const;
</script>

<template>
  <div class="barre" role="toolbar" :aria-label="t('liste.recherche')">
    <label class="recherche">
      <Icone nom="recherche" class="loupe" />
      <span class="visuellement-masque">{{ t("liste.recherche") }}</span>
      <input v-model="filtre.texte" type="search" :placeholder="t('liste.recherche')" />
    </label>
    <label>
      <span class="visuellement-masque">{{ t("liste.statut") }}</span>
      <select v-model="filtre.statut">
        <option v-for="[v, cle] in STATUTS" :key="v" :value="v">{{ t(cle) }}</option>
      </select>
    </label>
    <label v-if="lieux.length > 1">
      <span class="visuellement-masque">{{ t("liste.emplacement") }}</span>
      <select v-model="filtre.origine" class="lieu">
        <option :value="null">{{ t("liste.emplacementTous") }}</option>
        <option v-for="l in lieux" :key="l.cle" :value="l.cle">{{ l.libelle }}</option>
      </select>
    </label>
    <button v-if="actif" type="button" class="discret" @click="$emit('reinitialiser')">
      {{ t("liste.reinitialiser") }}
    </button>
    <span class="compte secondaire chiffre" aria-live="polite">
      {{ actif ? t("liste.sur", { n: affiches, total }) : t("liste.resultats", { n: total }) }}
    </span>
  </div>
</template>

<style scoped>
.barre { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.recherche { position: relative; display: block; flex: 1 1 200px; max-width: 300px; }
.recherche input { width: 100%; padding-left: 32px; }
select { width: auto; max-width: 220px; }
.loupe { position: absolute; left: 10px; top: 8px; color: var(--texte-2); pointer-events: none; }
.lieu { max-width: 240px; text-overflow: ellipsis; }
.compte { margin-left: auto; font-size: 12px; }
</style>
