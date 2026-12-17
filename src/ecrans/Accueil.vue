<script setup lang="ts">
// Aucune analyse encore : ce que Diwall examine, ce qu'il s'interdit, et
// le bouton pour lancer la première analyse. En mode parc, ce qui est
// relevé et où le rapport est déposé (cahier 3.6).
import { computed } from "vue";
import type { ParcVue, Verdict } from "../bindings";
import { t } from "../lib/i18n";
import { ORDRE_SECTIONS, sectionDuModule } from "../lib/sections";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";
import StatutVerdict from "../composants/StatutVerdict.vue";

/** `derniere` : date lisible de la dernière analyse conservée, s'il y en a
 * une (l'accueil n'est alors plus un premier lancement). */
const props = defineProps<{ modules: string[]; parc?: ParcVue | null; derniere?: string | null }>();
defineEmits<{ analyser: [] }>();

const sections = computed(() => {
  const presentes = new Set(props.modules.map(sectionDuModule));
  return ORDRE_SECTIONS.filter((s) => presentes.has(s));
});
/** Étape 1 : la liste réelle de ce que cette version examine. */
const examine = computed(() => sections.value.map((s) => t(`section.${s}`)).join(", "));
const garanties = ["garantie1", "garantie2", "garantie3"];
const ETAPES: { icone: NomIcone; cle: string }[] = [
  { icone: "oeil", cle: "etape1" },
  { icone: "verif", cle: "etape2" },
  { icone: "bouclierOk", cle: "etape3" },
];
const EXEMPLES: { cle: string; verdict: Verdict }[] = [
  { cle: "exemple1", verdict: "ok" },
  { cle: "exemple2", verdict: "aVerifier" },
  { cle: "exemple3", verdict: "ok" },
];
</script>

<template>
  <main class="accueil">
    <div class="contenu">
      <section class="hero">
        <div class="texte-hero">
          <p class="surtitre">{{ derniere ?? t("accueil.bienvenue") }}</p>
          <h1>{{ t("accueil.titre") }}</h1>
          <p class="texte">{{ t("accueil.texte") }}</p>
          <div class="lancer">
            <button type="button" class="principal grand" @click="$emit('analyser')">
              <Icone nom="actualiser" />{{ t("accueil.analyser") }}
            </button>
            <span class="cap promesse"><Icone nom="cadenas" :taille="14" />{{ t("accueil.rienModifie") }}</span>
          </div>
        </div>
        <figure class="exemple" :aria-label="t('accueil.exemple')">
          <div class="card carte-exemple">
            <p class="tete-exemple"><span class="logo" aria-hidden="true"><Icone nom="coche" :taille="12" :trait="2.4" /></span>{{ t("accueil.exemple") }}</p>
            <ul>
              <li v-for="e in EXEMPLES" :key="e.cle">
                <span class="nom-exemple">
                  <strong>{{ t(`accueil.${e.cle}.nom`) }}</strong>
                  <span class="cap">{{ t(`accueil.${e.cle}.detail`) }}</span>
                </span>
                <StatutVerdict :verdict="e.verdict" />
              </li>
            </ul>
          </div>
        </figure>
      </section>

      <section v-if="parc?.deposer && parc.dossier" class="card bloc transparence" aria-labelledby="titre-transparence">
        <h2 id="titre-transparence"><Icone nom="parc" :taille="20" />{{ t("transparence.titre") }}</h2>
        <p>{{ t("transparence.dossier", { dossier: parc.dossier }) }}</p>
        <p>{{ t("transparence.releve") }}</p>
        <p>{{ t("transparence.jamais") }}</p>
      </section>

      <section aria-labelledby="titre-etapes">
        <h2 id="titre-etapes" class="titre-section">{{ t("accueil.commentCaMarche") }}</h2>
        <ol class="etapes">
          <li v-for="(e, i) in ETAPES" :key="e.cle" class="card etape">
            <span class="numero-ligne"><span class="numero">{{ i + 1 }}</span><Icone :nom="e.icone" class="ico" /></span>
            <h3>{{ t(`accueil.${e.cle}.titre`) }}</h3>
            <p>{{ e.cle === "etape1" && examine ? examine : t(`accueil.${e.cle}.texte`) }}</p>
          </li>
        </ol>
      </section>

      <section class="card engagements">
        <h2>{{ t("accueil.garanties") }}</h2>
        <ul>
          <li v-for="g in garanties" :key="g">
            <Icone nom="ok" :taille="20" class="ok" />
            <p>{{ t(`accueil.${g}`) }}</p>
          </li>
        </ul>
      </section>
    </div>
  </main>
</template>

<style scoped>
.accueil { overflow: auto; padding: 48px 48px 40px; }
.contenu { display: grid; gap: 40px; max-width: 1024px; }
.hero { display: grid; grid-template-columns: minmax(0, 1fr) 420px; gap: 48px; align-items: center; }
.surtitre { font-size: 12px; font-weight: 600; letter-spacing: 0.6px; text-transform: uppercase; color: var(--accent); margin-bottom: 12px; }
.hero h1 { font-size: 34px; line-height: 42px; }
.texte { color: var(--text-2); font-size: 16px; line-height: 24px; margin: 16px 0 24px; max-width: 520px; }
.lancer { display: flex; align-items: center; gap: 16px; flex-wrap: wrap; }
.promesse { display: inline-flex; align-items: center; gap: 6px; }
.exemple { margin: 0; padding: 28px 0 28px 28px; border-radius: 24px; background: var(--accent-soft); }
.carte-exemple { margin-right: -12px; box-shadow: var(--shadow-dialog); }
.tete-exemple { display: flex; align-items: center; gap: 10px; padding: 12px 16px; font-weight: 600; border-bottom: 1px solid var(--line); }
.logo { width: 20px; height: 20px; border-radius: 5px; background: var(--accent); color: var(--on-accent); display: inline-flex; align-items: center; justify-content: center; }
.carte-exemple ul { list-style: none; margin: 0; padding: 0; }
.carte-exemple li { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 16px; }
.carte-exemple li + li { border-top: 1px solid var(--line); }
.nom-exemple { display: grid; }
.nom-exemple strong { font-weight: 600; }
.titre-section { font-size: 16px; margin-bottom: 16px; }
.etapes { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; }
.etape { padding: 20px; display: grid; gap: 8px; align-content: start; }
.numero-ligne { display: flex; align-items: center; gap: 10px; margin-bottom: 4px; }
.numero { width: 26px; height: 26px; border-radius: 50%; background: var(--accent); color: var(--on-accent); font-weight: 600; font-size: 13px; display: inline-flex; align-items: center; justify-content: center; }
.ico { color: var(--accent); }
.etape h3 { font-size: 15px; line-height: 22px; }
.etape p { color: var(--text-2); }
.engagements { display: grid; grid-template-columns: 180px repeat(3, minmax(0, 1fr)); gap: 16px; align-items: start; padding: 20px 24px; }
.engagements h2 { font-size: 16px; }
.engagements ul { display: contents; list-style: none; }
.engagements li { display: flex; gap: 10px; align-items: flex-start; }
.ok { color: var(--ok); flex: none; }
.bloc { padding: 20px; }
.transparence { display: grid; gap: 6px; }
.transparence h2 { display: flex; gap: 8px; align-items: center; font-size: 16px; }
.transparence p { overflow-wrap: anywhere; }
@media (max-width: 1180px) {
  .accueil { padding: 32px; }
  .hero { grid-template-columns: minmax(0, 1fr); gap: 24px; }
  .exemple { display: none; }
  .engagements { grid-template-columns: minmax(0, 1fr); }
}
</style>
