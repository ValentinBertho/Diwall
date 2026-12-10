<script setup lang="ts">
// « Depuis votre dernière analyse » (VIG-52) : nouveautés en tête, triées
// par gravité ; disparitions repliées, pour information.
import { computed } from "vue";
import type { Avis, Changement, Element, Suivi } from "../bindings";
import { contexte, disparus, ilYa, nouveautes, texteDiff } from "../lib/ecart";
import { afficherVerdict } from "../lib/elements";
import { t } from "../lib/i18n";

const props = defineProps<{ suivi: Suivi; avis: Avis[]; elements: Element[] }>();

const ecart = computed(() => (props.suivi.type === "ecart" ? props.suivi.ecart : null));
const liste = computed(() => (ecart.value ? nouveautes(ecart.value) : []));
const partis = computed(() => (ecart.value ? disparus(ecart.value) : []));

function afficherVerdictDe(c: Changement): boolean {
  return afficherVerdict({ ...c, attributs: {}, attributsSuivis: [], motifs: [] });
}
</script>

<template>
  <section class="carte depuis" aria-labelledby="titre-depuis">
    <template v-if="suivi.type === 'ecart' && ecart">
      <h2 id="titre-depuis">{{ t("ecart.titre", { quand: ilYa(ecart.precedentUnixMs, ecart.actuelUnixMs) }) }}</h2>

      <p v-if="liste.length === 0" class="rien">{{ t("ecart.rienDeNouveau") }}</p>
      <p v-else class="doux">{{ t("ecart.nombre", { n: liste.length }) }}</p>

      <ul v-if="liste.length > 0" class="changements">
        <li v-for="c in liste" :key="c.cle">
          <div class="ligne">
            <span :class="['nature', c.nature]">{{ t(`ecart.nature.${c.nature}`) }}</span>
            <span class="genre doux">{{ t(`genre.${c.genre}`) }}</span>
            <span class="libelle">{{ c.libelle }}</span>
            <span v-if="afficherVerdictDe(c)" :class="['verdict', c.verdict]">{{ t(`verdict.${c.verdict}`) }}</span>
          </div>
          <p v-if="contexte(c, elements)" class="doux petit">{{ contexte(c, elements) }}</p>
          <ul v-if="c.attributs.length > 0" class="diffs">
            <li v-for="d in c.attributs" :key="d.nom" class="mono">{{ texteDiff(d) }}</li>
          </ul>
        </li>
      </ul>

      <details v-if="partis.length > 0">
        <summary>{{ t("ecart.disparus", { n: partis.length }) }}</summary>
        <ul class="changements">
          <li v-for="c in partis" :key="c.cle">
            <div class="ligne">
              <span class="genre doux">{{ t(`genre.${c.genre}`) }}</span>
              <span class="libelle">{{ c.libelle }}</span>
              <span v-if="c.incertain" class="doux petit">{{ t("ecart.incertain") }}</span>
            </div>
          </li>
        </ul>
      </details>

      <p v-for="m in ecart.modulesNonCompares" :key="m.module" class="doux petit">
        {{ t(`ecart.nonCompare.${m.raison}`, { module: t(`module.${m.module}`) }) }}
      </p>
    </template>

    <template v-else>
      <h2 id="titre-depuis">{{ t(`ecart.${suivi.type}.titre`) }}</h2>
      <p class="doux">{{ t(`ecart.${suivi.type}.texte`) }}</p>
    </template>

    <ul v-if="avis.length > 0" class="avis doux petit">
      <li v-for="(a, i) in avis" :key="i">{{ t(`ecart.avis.${a.type}`) }}</li>
    </ul>
  </section>
</template>

<style scoped>
.depuis { margin-top: 1rem; }
h2 { font-size: 1.15rem; margin: 0 0 0.25rem; }
.rien { font-weight: 600; color: var(--ok); }
.changements { list-style: none; padding: 0; margin: 0.5rem 0; }
.changements > li { border-left: 3px solid var(--bordure); padding: 0.25rem 0 0.25rem 0.6rem; margin: 0.35rem 0; }
.ligne { display: flex; gap: 0.6rem; align-items: baseline; flex-wrap: wrap; }
.libelle { font-weight: 600; flex: 1; }
.genre, .petit { font-size: 0.8rem; }
.petit { margin: 0.1rem 0; }
.nature { font-size: 0.75rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.03em; min-width: 5.5rem; }
.nature.ajout { color: var(--accent); }
.nature.modification { color: var(--attention); }
.nature.nouvellementSignale { color: var(--danger); }
.diffs { margin: 0.2rem 0 0 1rem; padding: 0; font-size: 0.85rem; list-style: none; word-break: break-word; }
summary { cursor: pointer; font-weight: 600; margin-top: 0.5rem; }
.avis { margin-top: 0.75rem; }
</style>
