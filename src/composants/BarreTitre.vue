<script setup lang="ts">
// Barre d'outils de l'application : nom, état de la dernière analyse,
// bouton « Quelqu'un a pris la main sur mon PC » (toujours visible),
// bouton « Analyser », menu « Plus d'options » (ouvrir un rapport, vue
// parc, nom du poste, accès administrateur, analyse et mise à jour de la
// base au lancement, rappel, « Tout effacer »).
import { onMounted, onUnmounted, ref } from "vue";
import type { TailleTexte } from "../bindings";
import { langueCourante, t, type Langue } from "../lib/i18n";
import { TAILLES } from "../lib/tailleTexte";
import Icone from "./icones/Icone.vue";

defineProps<{ etatAnalyse: string; enCours: boolean; analyseAuLancement: boolean; baseAuLancement: boolean; tailleTexte: TailleTexte }>();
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
  fauxSupport: [];
  langue: [langue: Langue];
  taille: [taille: TailleTexte];
}>();

/** Chaque langue porte son propre nom : reconnaissable sans lire l'autre. */
const LANGUES: { code: Langue; nom: string }[] = [
  { code: "fr", nom: "Français" },
  { code: "en", nom: "English" },
];

const menuOuvert = ref(false);
/** Réglages rares, repliés à chaque ouverture du menu. */
const avances = ref(false);
const menu = ref<HTMLElement | null>(null);
const bouton = ref<HTMLButtonElement | null>(null);

function basculer() {
  menuOuvert.value = !menuOuvert.value;
  avances.value = false;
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

function choisirLangue(l: Langue) {
  fermer(true);
  if (l !== langueCourante()) emit("langue", l);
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
      <span class="logo" aria-hidden="true"><Icone nom="coche" :taille="14" :trait="2.4" /></span>
      <span class="nom">{{ t("app.nom") }}</span>
    </div>
    <span class="etat">{{ etatAnalyse }}</span>
    <button type="button" class="secours" :title="t('barre.fauxSupport')" @click="emit('fauxSupport')">
      <Icone nom="bouclierAlerte" />{{ t("barre.fauxSupport") }}
    </button>
    <button type="button" class="principal" :disabled="enCours" @click="emit('analyser')">
      <Icone nom="actualiser" :class="{ tourne: enCours }" />
      {{ enCours ? t("barre.analyseEnCours") : t("barre.analyser") }}
    </button>
    <div class="options">
      <button
        ref="bouton"
        type="button"
        class="discret icone-seule"
        :aria-label="t('barre.options')"
        :title="t('barre.options')"
        aria-haspopup="menu"
        :aria-expanded="menuOuvert"
        @click="basculer"
      >
        <Icone nom="options" />
      </button>
      <div v-if="menuOuvert" ref="menu" class="menu" role="menu" @keydown.esc="fermer(true)">
        <div class="groupe" role="group" :aria-labelledby="'menu-rapports'">
          <p id="menu-rapports" class="titre-groupe">{{ t("barre.groupeRapports") }}</p>
          <button type="button" role="menuitem" class="discret" @click="choisir('ouvrirRapport')">
            <Icone nom="document" />
            {{ t("barre.ouvrirRapport") }}…
          </button>
        </div>
        <div class="groupe" role="group" :aria-labelledby="'menu-lancement'">
          <p id="menu-lancement" class="titre-groupe">{{ t("barre.groupeLancement") }}</p>
          <button
            type="button"
            role="menuitemcheckbox"
            class="discret"
            :aria-checked="analyseAuLancement"
            @click="basculerAnalyseAuLancement"
          >
            <Icone nom="actualiser" />
            <span class="texte">{{ t("barre.analyseAuLancement") }}</span>
            <span :class="['interrupteur', { actif: analyseAuLancement }]" aria-hidden="true" />
          </button>
          <button type="button" role="menuitem" class="discret" @click="choisirRappel">
            <Icone nom="cloche" />
            {{ t("barre.rappel") }}…
          </button>
        </div>
        <div class="groupe" role="group" aria-labelledby="menu-taille">
          <p id="menu-taille" class="titre-groupe">{{ t("barre.groupeTaille") }}</p>
          <div class="tailles">
            <!-- Le menu reste ouvert : on essaie une taille et on compare. -->
            <button
              v-for="x in TAILLES"
              :key="x.code"
              type="button"
              role="menuitemradio"
              class="discret"
              :aria-checked="tailleTexte === x.code"
              @click="emit('taille', x.code)"
            >
              {{ t("barre.taille", { n: x.pourcent }) }}
            </button>
          </div>
          <p class="cap aide">{{ t("barre.tailleAide") }}</p>
        </div>
        <div class="groupe" role="group" aria-labelledby="menu-langue">
          <p id="menu-langue" class="titre-groupe">{{ t("barre.groupeLangue") }}</p>
          <button
            v-for="l in LANGUES"
            :key="l.code"
            type="button"
            role="menuitemradio"
            class="discret"
            :lang="l.code"
            :aria-checked="langueCourante() === l.code"
            @click="choisirLangue(l.code)"
          >
            <Icone nom="coche" :class="{ invisible: langueCourante() !== l.code }" />
            {{ l.nom }}
          </button>
        </div>
        <div class="groupe">
          <button type="button" role="menuitem" class="discret" :aria-expanded="avances" @click="avances = !avances">
            <Icone :nom="avances ? 'chevronBas' : 'chevronDroite'" />
            {{ t("barre.avances") }}
          </button>
          <template v-if="avances">
          <button type="button" role="menuitem" class="discret" :disabled="enCours" @click="choisir('parc')">
            <Icone nom="parc" />
            {{ t("barre.parc") }}
          </button>
          <button type="button" role="menuitem" class="discret" @click="choisir('poste')">
            <Icone nom="modifie" />
            {{ t("barre.poste") }}…
          </button>
          <button
            type="button"
            role="menuitemcheckbox"
            class="discret"
            :aria-checked="baseAuLancement"
            :title="t('barre.baseAuLancementAide')"
            @click="basculerBaseAuLancement"
          >
            <Icone nom="historique" />
            <span class="texte">{{ t("barre.baseAuLancement") }}</span>
            <span :class="['interrupteur', { actif: baseAuLancement }]" aria-hidden="true" />
          </button>
          <button type="button" role="menuitem" class="discret" @click="choisirElevation">
            <Icone nom="cle" />
            {{ t("barre.elevation") }}
          </button>
          </template>
          <button type="button" role="menuitem" class="discret effacer" :disabled="enCours" @click="choisirEffacer">
            <Icone nom="retirer" />
            {{ t("barre.toutEffacer") }}…
          </button>
        </div>
      </div>
    </div>
  </header>
</template>

<style scoped>
.barre {
  display: flex;
  align-items: center;
  gap: 12px;
  height: var(--titlebar-h);
  padding: 0 12px 0 16px;
  background: var(--bg);
  border-bottom: 1px solid var(--line);
}
.marque { display: flex; align-items: center; gap: 10px; margin-right: auto; }
.logo {
  width: 22px;
  height: 22px;
  border-radius: 6px;
  background: var(--accent);
  color: var(--on-accent);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.nom { font-weight: 600; font-size: 14px; }
.invisible { visibility: hidden; }
.etat { font-size: 13px; color: var(--text-3); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.tourne { animation: tourner 1s linear infinite; }
@keyframes tourner { to { transform: rotate(360deg); } }
.options { position: relative; }
.menu {
  position: absolute;
  right: 0;
  top: 38px;
  z-index: 10;
  width: 340px;
  max-height: calc(100vh - 80px);
  overflow-y: auto;
  padding: 4px;
  background: var(--surface);
  border: 1px solid var(--line);
  border-radius: var(--radius-card);
  box-shadow: var(--shadow-dialog);
}
.groupe { padding: 4px 0; }
.groupe + .groupe { border-top: 1px solid var(--line); }
.titre-groupe {
  padding: 6px 12px 4px;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.4px;
  text-transform: uppercase;
  color: var(--text-3);
}
.menu button { width: 100%; justify-content: flex-start; gap: 12px; font-weight: 400; white-space: normal; text-align: left; min-height: 36px; }
.tailles { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; padding: 0 8px; }
.menu .tailles button { justify-content: center; gap: 0; padding: 0 4px; border-color: var(--line); }
.menu .tailles button[aria-checked="true"] { border: 2px solid var(--accent); background: var(--accent-soft); font-weight: 600; }
.aide { padding: 6px 12px 4px; }
.texte { flex: 1; }
.secours { color: var(--crit); }
.effacer { color: var(--crit); }
/* Interrupteur : état oui / non lisible sans icône ambiguë. */
.interrupteur {
  flex: none;
  width: 36px;
  height: 20px;
  border-radius: var(--radius-pill);
  border: 1px solid var(--text-2);
  position: relative;
}
.interrupteur::after {
  content: "";
  position: absolute;
  top: 4px;
  left: 4px;
  width: 10px;
  height: 10px;
  border-radius: 50%;
  background: var(--text-2);
  transition: left 0.1s;
}
.interrupteur.actif { background: var(--accent); border-color: var(--accent); }
.interrupteur.actif::after { left: 20px; background: var(--on-accent); }
@media (max-width: 1000px) {
  .etat { display: none; }
}
/* Texte agrandi dans une petite fenêtre : le nom de l'application cède la
 * place aux boutons, dont le texte peut passer sur deux lignes. */
@media (max-width: 640px) {
  .barre { gap: 8px; padding: 4px 8px; height: auto; min-height: var(--titlebar-h); }
  .nom { display: none; }
  .barre > button { white-space: normal; text-align: left; line-height: 18px; padding-block: 4px; }
  .menu { width: min(340px, calc(100vw - 16px)); }
}
@media (forced-colors: active) {
  .interrupteur::after, .interrupteur.actif::after { background: CanvasText; }
  .interrupteur.actif { background: Highlight; forced-color-adjust: none; }
  .interrupteur.actif::after { background: HighlightText; }
}
</style>
