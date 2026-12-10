<script setup lang="ts">
// Couverture du rapport : la question que Diwall pose, ce qu'il examine
// (liste des modules, générique) et ce qu'il s'interdit.
import { ilYa } from "../lib/ecart";
import { t } from "../lib/i18n";

defineProps<{ modules: string[]; derniereAnalyseMs: number | null }>();
defineEmits<{ analyser: [] }>();

const garanties = ["garantie1", "garantie2", "garantie3"];
const numero = (i: number) => String(i + 1).padStart(2, "0");
</script>

<template>
  <section class="couverture">
    <p class="surtitre">{{ t("accueil.surtitre") }}</p>
    <h1>
      {{ t("accueil.titre1") }}
      <em>{{ t("accueil.titre2") }}</em>
    </h1>
    <p class="chapeau">{{ t("accueil.explication") }}</p>

    <div class="action">
      <button class="principal grand" type="button" autofocus @click="$emit('analyser')">
        {{ t("accueil.analyser") }} <span aria-hidden="true">→</span>
      </button>
      <span class="mono doux">
        {{
          derniereAnalyseMs === null
            ? t("accueil.jamais")
            : t("accueil.derniereAnalyse", { quand: ilYa(derniereAnalyseMs, Date.now()) })
        }}
      </span>
    </div>

    <div class="colonnes">
      <div>
        <h2 class="surtitre">{{ t("accueil.ceQueRegarde") }}</h2>
        <ol>
          <li v-for="(m, i) in modules" :key="m">
            <span class="num">{{ numero(i) }}</span>{{ t(`module.${m}`) }}
          </li>
        </ol>
      </div>
      <div>
        <h2 class="surtitre">{{ t("accueil.garanties") }}</h2>
        <ol>
          <li v-for="(g, i) in garanties" :key="g">
            <span class="num">{{ numero(i) }}</span>{{ t(`accueil.${g}`) }}
          </li>
        </ol>
      </div>
    </div>
  </section>
</template>

<style scoped>
.couverture { padding-top: clamp(2.5rem, 9vh, 6rem); }
h1 {
  font-size: clamp(2.4rem, 5.6vw, 4.6rem);
  line-height: 1.02;
  letter-spacing: -0.025em;
  max-width: 15ch;
  margin-top: 1.25rem;
}
h1 em { display: block; font-style: italic; font-weight: 400; color: var(--signal); }
.chapeau { font-size: 1.15rem; color: var(--encre-2); max-width: 38rem; margin-top: 1.5rem; }
.action { display: flex; align-items: center; gap: 1.5rem; flex-wrap: wrap; margin-top: 2.25rem; }
.grand { font-size: 1.05rem; padding: 0.85rem 1.6rem; }
.colonnes {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(16rem, 1fr));
  gap: 2rem 3rem;
  margin-top: 4.5rem;
  border-top: 2px solid var(--filet-fort);
  padding-top: 1rem;
}
ol { list-style: none; padding: 0; margin: 0.75rem 0 0; }
li { display: flex; gap: 1rem; padding: 0.55rem 0; border-bottom: 1px solid var(--filet); }
.num { font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); padding-top: 0.15rem; min-width: 1.6rem; }
</style>
