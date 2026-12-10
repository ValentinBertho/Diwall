<script setup lang="ts">
// « Depuis votre dernière analyse » (VIG-52) : nouveautés en tête, triées
// par gravité ; disparitions repliées, pour information.
import { computed } from "vue";
import type { Avis, Changement, Element, Suivi } from "../bindings";
import { contexte, disparus, ilYa, nouveautes, texteDiff } from "../lib/ecart";
import { afficherVerdict } from "../lib/elements";
import { t } from "../lib/i18n";

const props = defineProps<{ suivi: Suivi; avis: Avis[]; elements: Element[]; numero: string }>();

const ecart = computed(() => (props.suivi.type === "ecart" ? props.suivi.ecart : null));
const liste = computed(() => (ecart.value ? nouveautes(ecart.value) : []));
const partis = computed(() => (ecart.value ? disparus(ecart.value) : []));

function afficherVerdictDe(c: Changement): boolean {
  return afficherVerdict({ ...c, attributs: {}, attributsSuivis: [], motifs: [] });
}
</script>

<template>
  <section class="section" aria-labelledby="titre-depuis">
    <header>
      <span class="numero">{{ numero }}</span>
      <h2 id="titre-depuis">{{ t("resultat.depuis") }}</h2>
      <span v-if="ecart" class="compte">{{ ilYa(ecart.precedentUnixMs, ecart.actuelUnixMs) }}</span>
    </header>

    <template v-if="suivi.type === 'ecart' && ecart">
      <p v-if="liste.length === 0" class="rien">{{ t("ecart.rienDeNouveau") }}</p>

      <ul v-else class="changements">
        <li v-for="c in liste" :key="c.cle">
          <span :class="['nature', c.nature]">{{ t(`ecart.nature.${c.nature}`) }}</span>
          <div>
            <p class="ligne">
              <span class="libelle">{{ c.libelle }}</span>
              <span class="doux genre">{{ t(`genre.${c.genre}`) }}</span>
            </p>
            <p v-if="contexte(c, elements)" class="mono doux petit">{{ contexte(c, elements) }}</p>
            <ul v-if="c.attributs.length > 0" class="diffs">
              <li v-for="d in c.attributs" :key="d.nom" class="mono">{{ texteDiff(d) }}</li>
            </ul>
          </div>
          <span v-if="afficherVerdictDe(c)" :class="['verdict', c.verdict]">{{ t(`verdict.${c.verdict}`) }}</span>
        </li>
      </ul>

      <details v-if="partis.length > 0" class="partis">
        <summary>{{ t("ecart.disparus", { n: partis.length }) }}</summary>
        <ul>
          <li v-for="c in partis" :key="c.cle">
            <span class="libelle">{{ c.libelle }}</span>
            <span class="doux genre">{{ t(`genre.${c.genre}`) }}</span>
            <span v-if="c.incertain" class="doux petit">{{ t("ecart.incertain") }}</span>
          </li>
        </ul>
      </details>

      <p v-for="m in ecart.modulesNonCompares" :key="m.module" class="doux petit note">
        {{ t(`ecart.nonCompare.${m.raison}`, { module: t(`module.${m.module}`) }) }}
      </p>
    </template>

    <template v-else>
      <p class="rien">{{ t(`ecart.${suivi.type}.titre`) }}</p>
      <p class="doux">{{ t(`ecart.${suivi.type}.texte`) }}</p>
    </template>

    <ul v-if="avis.length > 0" class="avis doux petit">
      <li v-for="(a, i) in avis" :key="i">{{ t(`ecart.avis.${a.type}`) }}</li>
    </ul>
  </section>
</template>

<style scoped>
.rien { font-family: var(--titre); font-style: italic; font-size: 1.35rem; color: var(--encre-2); }
.rien + .doux { margin-top: 0.4rem; }
.changements { list-style: none; padding: 0; margin: 0; }
.changements > li {
  display: grid;
  grid-template-columns: 7.5rem 1fr auto;
  gap: 1rem;
  align-items: baseline;
  padding: 0.85rem 0;
  border-bottom: 1px solid var(--filet);
}
.changements > li:first-child { padding-top: 0.2rem; }
.nature { font-family: var(--mono); font-size: 0.72rem; font-weight: 500; letter-spacing: 0.08em; text-transform: uppercase; }
.nature.ajout { color: var(--encre); }
.nature.modification { color: var(--encre-2); }
.nature.nouvellementSignale { color: var(--signal); }
.ligne { display: flex; gap: 0.8rem; align-items: baseline; flex-wrap: wrap; }
.libelle { font-weight: 600; }
.genre, .petit { font-size: 0.8rem; }
.diffs { list-style: none; margin: 0.35rem 0 0; padding: 0; font-size: 0.8rem; color: var(--encre-2); word-break: break-word; }
.partis { margin-top: 1rem; }
.partis summary { cursor: pointer; font-size: 0.9rem; color: var(--encre-2); }
.partis ul { list-style: none; padding: 0; margin: 0.5rem 0 0; }
.partis li { display: flex; gap: 0.8rem; align-items: baseline; padding: 0.35rem 0; border-bottom: 1px solid var(--filet); }
.note { margin-top: 0.75rem; }
.avis { margin: 1rem 0 0; padding-left: 1.2rem; }
@media (max-width: 40rem) {
  .changements > li { grid-template-columns: 1fr auto; }
  .nature { grid-column: 1 / -1; }
}
</style>
