<script setup lang="ts">
// Inventaire complet, replié par défaut (VIG-52) : une liste filtrable
// plutôt qu'un arbre. Les conteneurs (navigateur, profil) deviennent des
// filtres ; un clic sur une ligne ouvre le panneau de détail.
import { computed, reactive } from "vue";
import type { Element } from "../bindings";
import { existe, t } from "../lib/i18n";
import { FILTRE_VIDE, lignesInventaire, localisation, origines, rubriques, type Filtre } from "../lib/rapport";

const props = defineProps<{ elements: Element[]; numero: string }>();
defineEmits<{ ouvrir: [e: Element, declencheur: HTMLElement] }>();

const filtre = reactive<Filtre>({ ...FILTRE_VIDE });
const lignes = computed(() => lignesInventaire(props.elements, filtre));
const total = computed(() => lignesInventaire(props.elements, FILTRE_VIDE).length);
const types = computed(() => rubriques(props.elements));
const lieux = computed(() => origines(props.elements));

function libelleRubrique(r: string): string {
  const cle = `inventaire.rubriques.${r}`;
  return existe(cle) ? t(cle) : existe(`genre.${r}`) ? t(`genre.${r}`) : r;
}

function version(e: Element): string {
  const v = e.attributs.version;
  return v?.type === "texte" ? v.valeur : "";
}
</script>

<template>
  <details class="section inventaire">
    <summary>
      <span class="numero">{{ numero }}</span>
      <h2>{{ t("inventaire.titre") }}</h2>
      <span class="compte">{{ total }}</span>
      <span class="bascule" aria-hidden="true" />
    </summary>

    <div class="filtres">
      <label class="recherche">
        <span class="visuellement-masque">{{ t("inventaire.recherche") }}</span>
        <input v-model="filtre.texte" type="search" :placeholder="t('inventaire.recherche')" />
      </label>
      <div class="types" role="group" :aria-label="t('inventaire.rubrique')">
        <button type="button" :aria-pressed="filtre.rubrique === null" @click="filtre.rubrique = null">
          {{ t("inventaire.tout") }}
        </button>
        <button
          v-for="r in types"
          :key="r"
          type="button"
          :aria-pressed="filtre.rubrique === r"
          @click="filtre.rubrique = r"
        >
          {{ libelleRubrique(r) }}
        </button>
      </div>
      <label v-if="lieux.length > 0" class="lieu">
        <span class="surtitre">{{ t("inventaire.origine") }}</span>
        <select v-model="filtre.origine">
          <option :value="null">{{ t("inventaire.partout") }}</option>
          <option v-for="o in lieux" :key="o.cle" :value="o.cle">
            {{ " ".repeat(o.profondeur) + o.libelle }}
          </option>
        </select>
      </label>
    </div>

    <table v-if="lignes.length > 0">
      <thead>
        <tr>
          <th scope="col">{{ t("inventaire.colonneElement") }}</th>
          <th scope="col">{{ t("inventaire.colonneOu") }}</th>
          <th scope="col" class="droite">{{ t("inventaire.colonneVerdict") }}</th>
        </tr>
      </thead>
      <tbody>
        <tr v-for="e in lignes" :key="e.cle">
          <td>
            <button type="button" class="ligne" @click="$emit('ouvrir', e, $event.currentTarget as HTMLElement)">
              <span class="libelle">{{ e.libelle }}</span>
              <span class="mono doux version">{{ version(e) }}</span>
            </button>
          </td>
          <td class="mono doux ou">{{ localisation(e, elements) || t(`genre.${e.genre}`) }}</td>
          <td class="droite"><span :class="['verdict', e.verdict]">{{ t(`verdict.${e.verdict}`) }}</span></td>
        </tr>
      </tbody>
    </table>
    <p v-else class="doux vide">{{ t("inventaire.aucun") }}</p>
  </details>
</template>

<style scoped>
summary { display: flex; align-items: baseline; gap: 1rem; cursor: pointer; list-style: none; }
summary::-webkit-details-marker { display: none; }
summary .numero { font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); min-width: 2.2rem; }
summary h2 { font-size: 1.6rem; line-height: 1.15; }
summary .compte { margin-left: auto; font-family: var(--mono); font-size: 0.8rem; color: var(--encre-3); }
.bascule { width: 0.7rem; height: 0.7rem; border-right: 2px solid var(--encre); border-bottom: 2px solid var(--encre); transform: rotate(45deg) translateY(-0.2rem); }
details[open] .bascule { transform: rotate(-135deg) translate(-0.1rem, -0.1rem); }

.filtres { display: flex; flex-wrap: wrap; gap: 1rem 2rem; align-items: end; margin: 1.5rem 0 1rem; }
.recherche { flex: 1 1 18rem; }
input[type="search"] {
  width: 100%;
  background: none;
  border: none;
  border-bottom: 1px solid var(--filet-fort);
  padding: 0.45rem 0;
  font-size: 1rem;
}
input[type="search"]:focus-visible { outline: none; border-bottom: 2px solid var(--focus); }
.types { display: flex; }
.types button { font-weight: 400; font-size: 0.85rem; padding: 0.35rem 0.8rem; margin-left: -1px; }
.types button[aria-pressed="true"] { background: var(--encre); color: var(--papier); }
.lieu { display: grid; gap: 0.2rem; }
select { background: var(--papier); border: 1px solid var(--filet-fort); border-radius: 0; padding: 0.35rem 0.5rem; font-size: 0.9rem; }

table { width: 100%; border-collapse: collapse; }
th {
  text-align: left;
  font-family: var(--mono);
  font-size: 0.72rem;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--encre-3);
  padding: 0.4rem 0;
  border-bottom: 1px solid var(--filet-fort);
}
td { padding: 0; border-bottom: 1px solid var(--filet); vertical-align: baseline; }
tbody tr:hover { background: var(--papier-2); }
.ligne {
  border: none;
  width: 100%;
  text-align: left;
  font-weight: 400;
  padding: 0.6rem 0.5rem 0.6rem 0;
  display: flex;
  gap: 0.8rem;
  align-items: baseline;
}
.ligne:hover:not(:disabled) { background: none; }
.libelle { font-weight: 600; }
.version { font-size: 0.8rem; }
.ou { font-size: 0.8rem; padding-right: 1rem; }
.droite { text-align: right; }
.vide { padding: 1rem 0; }
</style>
