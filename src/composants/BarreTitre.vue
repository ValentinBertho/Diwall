<script setup lang="ts">
// Barre d'outils de l'application : nom, état de la dernière analyse,
// bouton « Analyser », menu « Plus d'options » (ouvrir un rapport, vue
// parc, nom du poste, accès administrateur, analyse et mise à jour de la
// base au lancement, rappel, « Tout effacer »).
import { onMounted, onUnmounted, ref } from "vue";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

defineProps<{ etatAnalyse: string; enCours: boolean; analyseAuLancement: boolean; baseAuLancement: boolean }>();
const emit = defineEmits<{
  analyser: [];
  elevation: [];
  basculerAnalyseAuLancement: [];
  rappel: [];
  ouvrirRapport: [];
  parc: [];
  poste: [];
  basculerBaseAuLancement: [];
  effacer: [];
}>();

const menuOuvert = ref(false);
const menu = ref<HTMLElement | null>(null);
const bouton = ref<HTMLButtonElement | null>(null);

function basculer() {
  menuOuvert.value = !menuOuvert.value;
  if (menuOuvert.value) requestAnimationFrame(() => menu.value?.querySelector<HTMLElement>("[role=menuitem]")?.focus());
}

function fermer(rendreFocus = false) {
  menuOuvert.value = false;
  if (rendreFocus) bouton.value?.focus();
}

function choisir(action: "ouvrirRapport" | "parc" | "poste") {
  fermer();
  if (action === "ouvrirRapport") emit("ouvrirRapport");
  else if (action === "parc") emit("parc");
  else emit("poste");
}

function choisirElevation() {
  fermer();
  emit("elevation");
}

function basculerAnalyseAuLancement() {
  fermer();
  emit("basculerAnalyseAuLancement");
}

function choisirRappel() {
  fermer();
  emit("rappel");
}

function basculerBaseAuLancement() {
  fermer();
  emit("basculerBaseAuLancement");
}

function choisirEffacer() {
  fermer();
  emit("effacer");
}

function clicDehors(ev: MouseEvent) {
  if (!menuOuvert.value) return;
  const cible = ev.target as Node;
  if (!menu.value?.contains(cible) && !bouton.value?.contains(cible)) fermer();
}

onMounted(() => document.addEventListener("mousedown", clicDehors));
onUnmounted(() => document.removeEventListener("mousedown", clicDehors));
</script>

<template>
  <header class="barre">
    <div class="marque">
      <Icone nom="bouclier" :taille="20" class="logo" />
      <span class="nom">{{ t("app.nom") }}</span>
    </div>
    <span class="etat petit secondaire">{{ etatAnalyse }}</span>
    <button type="button" class="principal" :disabled="enCours" @click="emit('analyser')">
      <Icone nom="actualiser" />
      {{ enCours ? t("barre.analyseEnCours") : t("barre.analyser") }}
    </button>
    <div class="options">
      <button
        ref="bouton"
        type="button"
        class="discret carre"
        :aria-label="t('barre.options')"
        :title="t('barre.options')"
        aria-haspopup="menu"
        :aria-expanded="menuOuvert"
        @click="basculer"
      >
        <Icone nom="options" />
      </button>
      <div v-if="menuOuvert" ref="menu" class="menu" role="menu" @keydown.esc="fermer(true)">
        <button type="button" role="menuitem" class="discret" @click="choisir('ouvrirRapport')">
          <Icone nom="document" />
          {{ t("barre.ouvrirRapport") }}…
        </button>
        <button type="button" role="menuitem" class="discret" :disabled="enCours" @click="choisir('parc')">
          <Icone nom="parc" />
          {{ t("barre.parc") }}
        </button>
        <button type="button" role="menuitem" class="discret" @click="choisir('poste')">
          <Icone nom="modifie" />
          {{ t("barre.poste") }}…
        </button>
        <button type="button" role="menuitem" class="discret" @click="choisirElevation">
          <Icone nom="cle" />
          {{ t("barre.elevation") }}
        </button>
        <button
          type="button"
          role="menuitemcheckbox"
          class="discret"
          :aria-checked="analyseAuLancement"
          @click="basculerAnalyseAuLancement"
        >
          <Icone :nom="analyseAuLancement ? 'ok' : 'neutre'" />
          {{ t("barre.analyseAuLancement") }}
        </button>
        <button type="button" role="menuitem" class="discret" @click="choisirRappel">
          <Icone nom="historique" />
          {{ t("barre.rappel") }}…
        </button>
        <button
          type="button"
          role="menuitemcheckbox"
          class="discret"
          :aria-checked="baseAuLancement"
          :title="t('barre.baseAuLancementAide')"
          @click="basculerBaseAuLancement"
        >
          <Icone :nom="baseAuLancement ? 'ok' : 'neutre'" />
          {{ t("barre.baseAuLancement") }}
        </button>
        <button type="button" role="menuitem" class="discret" :disabled="enCours" @click="choisirEffacer">
          <Icone nom="corbeille" />
          {{ t("barre.toutEffacer") }}…
        </button>
      </div>
    </div>
  </header>
</template>

<style scoped>
.barre {
  display: flex;
  align-items: center;
  gap: 12px;
  height: 52px;
  padding: 0 12px 0 16px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--bordure);
}
.marque { display: flex; align-items: center; gap: 10px; margin-right: auto; }
.logo { color: var(--accent); }
.nom { font-family: var(--police-titre); font-weight: 600; font-size: 14px; }
.etat { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.carre { width: 32px; padding: 0; justify-content: center; }
.options { position: relative; }
.menu {
  position: absolute;
  right: 0;
  top: 38px;
  z-index: 10;
  min-width: 240px;
  padding: 4px;
  background: var(--surface);
  border: 1px solid var(--bordure-forte);
  border-radius: var(--rayon-surface);
}
.menu button { width: 100%; justify-content: flex-start; gap: 10px; }
</style>
