<script setup lang="ts">
import { ilYa } from "../lib/ecart";
import { t } from "../lib/i18n";

defineProps<{ derniereAnalyseMs: number | null }>();
defineEmits<{ analyser: [] }>();
</script>

<template>
  <section class="accueil">
    <h1>{{ t("app.promesse") }}</h1>
    <p class="doux">{{ t("accueil.explication") }}</p>
    <p v-if="derniereAnalyseMs !== null" class="derniere">
      {{ t("accueil.derniereAnalyse", { quand: ilYa(derniereAnalyseMs, Date.now()) }) }}
    </p>
    <button class="principal" type="button" autofocus @click="$emit('analyser')">
      {{ t("accueil.analyser") }}
    </button>
  </section>
</template>

<style scoped>
.accueil { text-align: center; padding-top: 12vh; }
h1 { font-size: 1.6rem; font-weight: 600; max-width: 36rem; margin: 0 auto 0.5rem; }
.derniere { font-weight: 600; }
button { margin-top: 1.5rem; font-size: 1.1rem; padding: 0.7rem 2.5rem; }
</style>
