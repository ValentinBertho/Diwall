<script setup lang="ts">
// Une section (Extensions, Démarrage, Système…) : en-tête, barre de
// filtres, puis un tableau par groupe de statut (À retirer, À vérifier, OK,
// Non évalué) tant que le tri est celui par défaut ; un seul tableau trié
// sinon.
import { computed, toRef } from "vue";
import type { Element, Verdict } from "../bindings";
import { useTableau } from "../composables/useTableau";
import { t } from "../lib/i18n";
import { elementsDeSection, type IdSection, type ResumeSection } from "../lib/sections";
import { colonnes } from "../lib/tableau";
import Icone from "../composants/icones/Icone.vue";
import BarreFiltres from "../composants/BarreFiltres.vue";
import TableauElements from "../composants/TableauElements.vue";

const props = defineProps<{ section: IdSection; resume: ResumeSection | undefined; elements: Element[]; selection: string | null }>();
defineEmits<{ selectionner: [e: Element]; retour: [] }>();

const source = computed(() => elementsDeSection(props.elements, props.section));
const cols = computed(() => colonnes(props.section));
const { filtre, tri, lignes, lieux, filtreActif, reinitialiser, trierPar } = useTableau(source, cols, toRef(props, "elements"));

const ORDRE: Verdict[] = ["aRetirer", "aVerifier", "ok", "nonEvalue"];
/** Groupes de statut, dans l'ordre de gravité ; `null` si le tri est autre. */
const groupes = computed(() => {
  if (tri.value.colonne !== "statut") return null;
  const liste = tri.value.sens === "desc" ? ORDRE : [...ORDRE].reverse();
  return liste
    .map((v) => ({ verdict: v, lignes: lignes.value.filter((e) => e.verdict === v) }))
    .filter((g) => g.lignes.length > 0);
});
</script>

<template>
  <div class="vue">
    <header class="tete">
      <button type="button" class="lien retour" @click="$emit('retour')"><Icone nom="annuler" :taille="14" />{{ t("detailAnalyse.retour") }}</button>
      <h1>{{ t(`section.${section}`) }}</h1>
      <p class="secondaire">{{ t(`sectionDescription.${section}`) }}</p>
    </header>

    <BarreFiltres
      :filtre="filtre"
      :lieux="lieux"
      :affiches="lignes.length"
      :total="source.length"
      :actif="filtreActif"
      @reinitialiser="reinitialiser"
    />

    <template v-if="lignes.length > 0 && groupes">
      <section v-for="g in groupes" :key="g.verdict" class="groupe">
        <h2 class="titre-groupe">
          {{ t(`verdict.${g.verdict}`) }}<span class="compteur chiffre">{{ g.lignes.length }}</span>
        </h2>
        <TableauElements
          :lignes="g.lignes"
          :colonnes="cols"
          :elements="elements"
          :tri="tri"
          :selection="selection"
          :libelle="`${t(`section.${section}`)} · ${t(`verdict.${g.verdict}`)}`"
          @trier="trierPar"
          @selectionner="$emit('selectionner', $event)"
        />
      </section>
    </template>
    <TableauElements
      v-else-if="lignes.length > 0"
      :lignes="lignes"
      :colonnes="cols"
      :elements="elements"
      :tri="tri"
      :selection="selection"
      :libelle="t(`section.${section}`)"
      @trier="trierPar"
      @selectionner="$emit('selectionner', $event)"
    />
    <div v-else class="vide surface">
      <p class="secondaire">{{ source.length === 0 ? t("liste.vide") : t("liste.aucun") }}</p>
      <button v-if="filtreActif" type="button" @click="reinitialiser">{{ t("liste.reinitialiser") }}</button>
    </div>
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 16px; align-content: start; }
.tete h1 { font-size: 28px; line-height: 36px; margin-bottom: 4px; }
.retour { margin-bottom: 8px; }
.tete p { color: var(--text-2); }
.groupe { display: grid; gap: 8px; margin-top: 8px; }
.titre-groupe { font-family: var(--font-ui); font-size: 14px; line-height: 20px; display: flex; align-items: center; gap: 4px; }
.vide { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 16px; }
</style>
