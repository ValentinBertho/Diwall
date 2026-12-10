<script setup lang="ts">
// Panneau latéral : tout le détail technique d'un élément. Modal léger :
// Échap ou clic hors du panneau ferme, le focus est pris à l'ouverture et
// rendu au déclencheur par le parent.
import { computed, onMounted, onUnmounted, ref } from "vue";
import type { Element } from "../bindings";
import { attributsOrdonnes, libelleAttribut, motifsAffiches, texteValeur } from "../lib/elements";
import { t } from "../lib/i18n";
import { phrasesCapacites } from "../lib/permissions";
import { localisation } from "../lib/rapport";

const props = defineProps<{ element: Element; elements: Element[] }>();
const emit = defineEmits<{ fermer: [] }>();

const panneau = ref<HTMLElement | null>(null);
const fermer = ref<HTMLButtonElement | null>(null);
const estExtension = computed(() => props.element.genre === "extensionChromium" || props.element.genre === "extensionFirefox");
const capacites = computed(() => phrasesCapacites(props.element));
const ou = computed(() => localisation(props.element, props.elements));

function clavier(ev: KeyboardEvent) {
  if (ev.key === "Escape") {
    ev.preventDefault();
    emit("fermer");
    return;
  }
  // Le focus reste dans le panneau tant qu'il est ouvert.
  if (ev.key === "Tab" && panneau.value) {
    const focusables = panneau.value.querySelectorAll<HTMLElement>("button, [href], input, select, [tabindex]:not([tabindex='-1'])");
    const premier = focusables[0];
    const dernier = focusables[focusables.length - 1];
    if (!premier || !dernier) return;
    if (ev.shiftKey && document.activeElement === premier) {
      ev.preventDefault();
      dernier.focus();
    } else if (!ev.shiftKey && document.activeElement === dernier) {
      ev.preventDefault();
      premier.focus();
    }
  }
}

onMounted(() => {
  document.addEventListener("keydown", clavier);
  fermer.value?.focus();
});
onUnmounted(() => document.removeEventListener("keydown", clavier));
</script>

<template>
  <div class="voile" @click.self="emit('fermer')">
    <aside ref="panneau" class="panneau" role="dialog" aria-modal="true" aria-labelledby="titre-panneau">
      <div class="haut">
        <p class="surtitre">
          {{ t(`genre.${element.genre}`) }}
          <span aria-hidden="true">·</span>
          <span :class="['verdict', element.verdict]">{{ t(`verdict.${element.verdict}`) }}</span>
        </p>
        <button ref="fermer" type="button" class="lien" @click="emit('fermer')">{{ t("panneau.fermer") }}</button>
      </div>
      <h2 id="titre-panneau">{{ element.libelle }}</h2>
      <p v-if="ou" class="mono ou">{{ ou }}</p>

      <section v-if="element.motifs.length > 0">
        <h3 class="surtitre">{{ t("panneau.pourquoi") }}</h3>
        <div v-for="(m, k) in motifsAffiches(element)" :key="k" class="motif">
          <p>{{ m.texte }}</p>
          <ol v-if="m.etapes.length > 0">
            <li v-for="(etape, n) in m.etapes" :key="n">{{ etape }}</li>
          </ol>
        </div>
      </section>

      <section v-if="estExtension">
        <h3 class="surtitre">{{ t("panneau.peutFaire") }}</h3>
        <ul v-if="capacites.length > 0" class="capacites">
          <li v-for="(c, k) in capacites" :key="k" :class="{ large: c.large }">{{ c.texte }}</li>
        </ul>
        <p v-else class="doux">{{ t("panneau.aucuneCapacite") }}</p>
      </section>

      <section>
        <h3 class="surtitre">{{ t("panneau.caracteristiques") }}</h3>
        <dl>
          <template v-for="[nom, v] in attributsOrdonnes(element)" :key="nom">
            <dt>{{ libelleAttribut(nom) }}</dt>
            <dd :class="{ mono: v.type !== 'booleen' }">{{ texteValeur(v, nom) }}</dd>
          </template>
        </dl>
      </section>
    </aside>
  </div>
</template>

<style scoped>
.voile { position: fixed; inset: 0; background: var(--voile); z-index: 10; }
.panneau {
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  width: min(34rem, 94vw);
  overflow-y: auto;
  background: var(--papier);
  border-left: 2px solid var(--filet-fort);
  padding: 1.25rem 2rem 3rem;
  animation: entree 160ms ease-out;
}
@keyframes entree {
  from { transform: translateX(1.5rem); opacity: 0; }
}
.haut .surtitre { display: flex; gap: 0.6rem; align-items: baseline; }
.haut { display: flex; justify-content: space-between; align-items: baseline; gap: 1rem; padding-bottom: 0.8rem; border-bottom: 1px solid var(--filet-fort); }
h2 { font-size: 1.9rem; line-height: 1.1; margin-top: 1.25rem; }
.ou { font-size: 0.8rem; color: var(--encre-3); margin-top: 0.4rem; }
section { margin-top: 2rem; }
h3 { padding-bottom: 0.4rem; border-bottom: 1px solid var(--filet); margin-bottom: 0.7rem; }
.motif + .motif { margin-top: 0.8rem; }
.motif ol { margin: 0.4rem 0 0; padding-left: 1.2rem; color: var(--encre-2); font-size: 0.92rem; }
.capacites { list-style: none; padding: 0; margin: 0; }
.capacites li { padding: 0.3rem 0 0.3rem 1.2rem; position: relative; border-bottom: 1px solid var(--filet); }
.capacites li::before { content: "—"; position: absolute; left: 0; color: var(--encre-3); }
.capacites li.large { font-weight: 600; }
.capacites li.large::before { color: var(--signal); }
dl { display: grid; grid-template-columns: minmax(8rem, max-content) 1fr; gap: 0; margin: 0; font-size: 0.88rem; }
dt, dd { padding: 0.4rem 0; border-bottom: 1px solid var(--filet); }
dt { color: var(--encre-3); padding-right: 1.2rem; }
dd { margin: 0; word-break: break-word; }
dd.mono { font-size: 0.82rem; }
</style>
