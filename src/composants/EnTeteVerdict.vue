<script setup lang="ts">
// Le verdict d'abord : une phrase en grand, puis le relevé chiffré.
import { computed } from "vue";
import type { Element, Rapport, Verdict } from "../bindings";
import { resume } from "../lib/elements";
import { dateHeure, duree } from "../lib/format";
import { t } from "../lib/i18n";
import { compteVerdicts } from "../lib/rapport";

const props = defineProps<{ rapport: Rapport; elements: Element[] }>();
defineEmits<{ relancer: [] }>();

const comptes = computed(() => compteVerdicts(props.elements));
const ordre: Verdict[] = ["aRetirer", "aVerifier", "ok", "nonEvalue"];

const ton = computed<"grave" | "alerte" | "calme" | "neutre">(() => {
  const c = comptes.value;
  if (c.aRetirer > 0) return "grave";
  if (c.aVerifier > 0) return "alerte";
  return c.ok > 0 ? "calme" : "neutre";
});

const titre = computed(() => {
  const c = comptes.value;
  switch (ton.value) {
    case "grave":
      return t("resultat.titreRetirer", { n: c.aRetirer });
    case "alerte":
      return t("resultat.titrePoints", { n: c.aVerifier });
    case "calme":
      return t("resultat.titreRien");
    default:
      return t("resultat.titreNonEvalue");
  }
});
</script>

<template>
  <header :class="['tete', ton]">
    <div class="ligne-haut">
      <p class="surtitre">
        {{ t("resultat.surtitre", { date: dateHeure(rapport.debutUnixMs) }) }}
        <span aria-hidden="true">·</span>
        {{ t("resultat.duree", { duree: duree(rapport.dureeMs) }) }}
      </p>
      <button type="button" @click="$emit('relancer')">{{ t("resultat.relancer") }}</button>
    </div>

    <h1>
      <span class="marque" aria-hidden="true" />{{ titre }}
      <em>{{ t("resultat.surCePc") }}</em>
    </h1>
    <p class="chapeau">
      {{ ton === "neutre" ? t("resultat.chapeauNonEvalue") : resume(elements) }}
    </p>
    <p v-if="ton === 'neutre'" class="chapeau mono petit">{{ resume(elements) }}</p>

    <dl class="comptes">
      <div v-for="v in ordre" :key="v" :class="[v, { zero: comptes[v] === 0 }]">
        <dt>{{ t(`resultat.compte.${v}`) }}</dt>
        <dd>{{ comptes[v] }}</dd>
      </div>
    </dl>
  </header>
</template>

<style scoped>
.tete { padding-top: clamp(2rem, 6vh, 4rem); }
.ligne-haut { display: flex; justify-content: space-between; align-items: center; gap: 1rem; flex-wrap: wrap; }
h1 {
  font-size: clamp(2.6rem, 6.2vw, 5.2rem);
  line-height: 1;
  letter-spacing: -0.03em;
  margin-top: 1.75rem;
  max-width: 16ch;
}
h1 em { font-style: italic; font-weight: 400; color: var(--encre-3); }
.marque {
  display: inline-block;
  width: 0.42em;
  height: 0.42em;
  margin-right: 0.28em;
  vertical-align: 0.12em;
  background: var(--encre);
}
.alerte .marque { background: var(--signal); }
.grave .marque { background: var(--grave); }
.calme .marque { background: var(--calme); }
.neutre .marque { background: none; border: 2px solid var(--encre-3); }
.chapeau { font-size: 1.1rem; color: var(--encre-2); margin-top: 1.25rem; max-width: 44rem; }
.petit { font-size: 0.85rem; margin-top: 0.4rem; color: var(--encre-3); }

.comptes {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  margin: 2.5rem 0 0;
  border-top: 1px solid var(--filet-fort);
  border-bottom: 1px solid var(--filet-fort);
}
.comptes > div { padding: 0.8rem 1rem 0.9rem; border-left: 1px solid var(--filet); }
.comptes > div:first-child { border-left: none; padding-left: 0; }
dt { font-family: var(--mono); font-size: 0.72rem; letter-spacing: 0.08em; text-transform: uppercase; color: var(--encre-3); }
dd {
  margin: 0.2rem 0 0;
  font-family: var(--mono);
  font-variant-numeric: tabular-nums;
  font-size: clamp(1.8rem, 3.2vw, 2.6rem);
  font-weight: 500;
  line-height: 1.1;
}
.zero dd { color: var(--encre-3); }
.aVerifier:not(.zero) dd { color: var(--signal); }
.aRetirer:not(.zero) dd { color: var(--grave); }
@media (max-width: 40rem) {
  .comptes { grid-template-columns: repeat(2, 1fr); }
  .comptes > div:nth-child(3) { border-left: none; padding-left: 0; }
}
</style>
