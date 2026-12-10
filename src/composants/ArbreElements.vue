<script setup lang="ts">
// Arbre générique des éléments (navigateur → profil → extension…), replié
// par défaut. Ne connaît aucun module : les libellés viennent de l'i18n.
import { computed } from "vue";
import type { Element } from "../bindings";
import {
  afficherVerdict,
  attributsOrdonnes,
  enfants,
  libelleAttribut,
  motifsAffiches,
  nombreDescendants,
  texteValeur,
} from "../lib/elements";
import { t } from "../lib/i18n";

defineOptions({ name: "ArbreElements" });
const props = defineProps<{ elements: Element[]; parent: string | null }>();
const niveau = computed(() => enfants(props.elements, props.parent));
</script>

<template>
  <ul class="arbre">
    <li v-for="e in niveau" :key="e.cle">
      <details>
        <summary>
          <span class="genre doux">{{ t(`genre.${e.genre}`) }}</span>
          <span class="libelle">{{ e.libelle }}</span>
          <span v-if="nombreDescendants(elements, e.cle) > 0" class="doux chiffre">
            {{ nombreDescendants(elements, e.cle) }}
          </span>
          <span v-if="afficherVerdict(e)" :class="['verdict', e.verdict]">{{ t(`verdict.${e.verdict}`) }}</span>
        </summary>
        <ul v-if="e.motifs.length > 0" class="motifs">
          <li v-for="(m, i) in motifsAffiches(e)" :key="i">
            <p>{{ m.texte }}</p>
            <ol v-if="m.etapes.length > 0">
              <li v-for="(etape, n) in m.etapes" :key="n">{{ etape }}</li>
            </ol>
          </li>
        </ul>
        <dl class="attributs">
          <template v-for="[nom, v] in attributsOrdonnes(e)" :key="nom">
            <dt>{{ libelleAttribut(nom) }}</dt>
            <dd :class="{ mono: v.type !== 'booleen' }">{{ texteValeur(v, nom) }}</dd>
          </template>
        </dl>
        <ArbreElements :elements="elements" :parent="e.cle" />
      </details>
    </li>
  </ul>
</template>

<style scoped>
.arbre { list-style: none; padding-left: 1rem; margin: 0.25rem 0; }
.arbre > li { border-left: 2px solid var(--bordure); padding-left: 0.5rem; margin: 0.25rem 0; }
summary { cursor: pointer; display: flex; gap: 0.6rem; align-items: baseline; padding: 0.15rem 0; }
.genre { font-size: 0.8rem; min-width: 5.5rem; }
.libelle { font-weight: 600; flex: 1; }
.verdict { font-size: 0.8rem; border-radius: 999px; padding: 0 0.5rem; border: 1px solid currentColor; }
.verdict.ok { color: var(--ok); }
.verdict.aVerifier { color: var(--attention); }
.verdict.aRetirer { color: var(--danger); }
.verdict.nonEvalue { color: var(--neutre); }
.attributs {
  display: grid;
  grid-template-columns: max-content 1fr;
  gap: 0.15rem 1rem;
  margin: 0.25rem 0 0.5rem 1rem;
  font-size: 0.85rem;
}
.motifs { margin: 0.25rem 0 0.25rem 1rem; padding-left: 1rem; font-size: 0.9rem; }
.motifs p { margin: 0.15rem 0; }
.motifs ol { margin: 0.15rem 0 0.4rem; padding-left: 1.25rem; color: var(--texte-doux); }
dt { color: var(--texte-doux); }
dd { margin: 0; word-break: break-word; }
</style>
