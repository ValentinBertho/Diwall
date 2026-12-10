<script setup lang="ts">
// Aiguillage des écrans selon l'état renvoyé par `commands.etat()`.
// Mise en page : bandeau et pied fixes, seul le contenu défile (l'en-tête
// ne peut plus glisser sous la barre de titre de la fenêtre).
import { onMounted, ref } from "vue";
import { commands, type EtatApp, type ResultatAnalyse } from "./bindings";
import { t } from "./lib/i18n";
import Accueil from "./ecrans/Accueil.vue";
import Analyse from "./ecrans/Analyse.vue";
import Resultat from "./ecrans/Resultat.vue";
import DialogueElevation from "./composants/DialogueElevation.vue";

type Ecran = "chargement" | "accueil" | "analyse" | "resultat";

const ecran = ref<Ecran>("chargement");
const etat = ref<EtatApp | null>(null);
const resultat = ref<ResultatAnalyse | null>(null);
const erreur = ref<string | null>(null);
const dialogueElevation = ref(false);
const contenu = ref<HTMLElement | null>(null);

async function recharger() {
  etat.value = await commands.etat();
  resultat.value = etat.value.dernierResultat;
  if (etat.value.analyseEnCours) ecran.value = "analyse";
  else ecran.value = resultat.value ? "resultat" : "accueil";
}

async function analyser() {
  erreur.value = null;
  ecran.value = "analyse";
  const r = await commands.analyser();
  if (r.status === "ok") {
    resultat.value = r.data;
    ecran.value = "resultat";
    contenu.value?.scrollTo({ top: 0 });
  } else {
    erreur.value = t(`erreur.${r.error.code}`);
    await recharger();
  }
}

onMounted(recharger);
</script>

<template>
  <div class="coquille">
    <header class="bandeau">
      <div class="marque">
        <span class="nom">{{ t("app.nom") }}</span>
        <span class="surtitre">{{ t("app.sousTitre") }}</span>
      </div>
      <span class="surtitre">{{ t("app.localCourt") }}</span>
    </header>

    <main ref="contenu" class="contenu">
      <div class="colonne">
        <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
        <Accueil
          v-if="ecran === 'accueil'"
          :modules="etat?.modules ?? []"
          :derniere-analyse-ms="etat?.historique?.derniereUnixMs ?? null"
          @analyser="analyser"
        />
        <Analyse v-else-if="ecran === 'analyse' && etat" :modules="etat.modules" />
        <Resultat v-else-if="ecran === 'resultat' && resultat" :resultat="resultat" @relancer="analyser" />
      </div>
    </main>

    <footer class="pied">
      <span v-if="etat" class="mono">{{ t("app.version", { v: etat.version }) }}</span>
      <button class="lien" type="button" @click="dialogueElevation = true">{{ t("elevation.lien") }}</button>
    </footer>

    <DialogueElevation
      v-if="dialogueElevation"
      :deja-eleve="etat?.estEleve ?? false"
      @fermer="dialogueElevation = false"
    />
  </div>
</template>

<style scoped>
.coquille { height: 100%; display: grid; grid-template-rows: auto 1fr auto; }
.bandeau, .pied {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 1rem;
  padding: 0.7rem var(--marge);
}
.bandeau { border-bottom: 1px solid var(--filet-fort); }
.marque { display: flex; align-items: baseline; gap: 0.9rem; }
.nom { font-family: var(--titre); font-weight: 600; font-size: 1.25rem; letter-spacing: -0.01em; }
.contenu { overflow-y: auto; overscroll-behavior: contain; }
.colonne { max-width: var(--colonne); margin: 0 auto; padding: 0 var(--marge) 5rem; }
.pied { border-top: 1px solid var(--filet); font-size: 0.8rem; color: var(--encre-3); }
.erreur { margin-top: 1.5rem; padding: 0.6rem 0.9rem; border-left: 3px solid var(--signal); color: var(--signal); font-weight: 600; }
</style>
