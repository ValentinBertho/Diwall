<script setup lang="ts">
// Aiguillage des écrans selon l'état renvoyé par `commands.etat()`.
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
  } else {
    erreur.value = t(`erreur.${r.error.code}`);
    await recharger();
  }
}

onMounted(recharger);
</script>

<template>
  <div class="page">
    <header>
      <strong>{{ t("app.nom") }}</strong>
      <span class="doux">{{ t("app.localUniquement") }}</span>
    </header>

    <main>
      <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
      <Accueil
        v-if="ecran === 'accueil'"
        :derniere-analyse-ms="etat?.historique?.derniereUnixMs ?? null"
        @analyser="analyser"
      />
      <Analyse v-else-if="ecran === 'analyse' && etat" :modules="etat.modules" />
      <Resultat v-else-if="ecran === 'resultat' && resultat" :resultat="resultat" @relancer="analyser" />
    </main>

    <footer class="doux">
      <span v-if="etat">{{ t("app.version", { v: etat.version }) }}</span>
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
.page { display: flex; flex-direction: column; min-height: 100vh; }
header, footer {
  display: flex;
  gap: 1rem;
  align-items: baseline;
  justify-content: space-between;
  padding: 0.75rem 1.5rem;
}
header { border-bottom: 1px solid var(--bordure); background: var(--surface); }
footer { border-top: 1px solid var(--bordure); font-size: 0.85rem; }
main { flex: 1; padding: 1.5rem; max-width: 980px; width: 100%; margin: 0 auto; }
.erreur { color: var(--danger); font-weight: 600; }
</style>
