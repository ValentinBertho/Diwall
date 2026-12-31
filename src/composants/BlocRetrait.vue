<script setup lang="ts">
// VIG-14 : retrait guidé. Diwall ouvre le bon navigateur sur le bon profil ;
// l'utilisateur va à la page des extensions et retire l'extension lui-même
// (on n'écrit jamais dans les préférences du navigateur) et l'analyse
// suivante vérifie qu'elle a disparu.
import { computed, ref, watch } from "vue";
import { commands, type Element } from "../bindings";
import { useRetraits } from "../composables/useRetraits";
import { dateHeure } from "../lib/format";
import { t } from "../lib/i18n";
import { localisation } from "../lib/rapport";
import { adressePage, clesEtapes, demandeDe, navigateurDe } from "../lib/retrait";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ element: Element; elements: Element[] }>();
const { demandes, ajouter } = useRetraits();

const navigateur = computed(() => navigateurDe(props.element, props.elements));
const demande = computed(() => demandeDe(props.element.cle, demandes.value));
const etat = ref<"repos" | "ouvert" | "introuvable" | "erreur" | "note">("repos");
const enCours = ref(false);
watch(
  () => props.element.cle,
  () => {
    etat.value = "repos";
    copiee.value = false;
  },
);

const adresse = computed(() => (navigateur.value ? adressePage(navigateur.value) : ""));
const copiee = ref(false);
async function copier() {
  try {
    await navigator.clipboard.writeText(adresse.value);
    copiee.value = true;
  } catch {
    // Presse-papiers indisponible : l'adresse reste sélectionnable.
  }
}

const etapes = computed(() => {
  const nav = navigateur.value;
  return nav ? clesEtapes(nav).map((c) => t(c, { nom: props.element.libelle, navigateur: nav.nom })) : [];
});

function demander() {
  ajouter({
    cle: props.element.cle,
    libelle: props.element.libelle,
    lieu: localisation(props.element, props.elements),
    demandeUnixMs: Date.now(),
  });
}

/** Navigateur que Diwall ne lance pas : on note seulement la demande, pour
 * vérifier à l'analyse suivante. */
function noter() {
  demander();
  etat.value = "note";
}

async function retirer() {
  enCours.value = true;
  const r = await commands.ouvrirPageExtensions(props.element.cle);
  enCours.value = false;
  if (r.status === "ok") etat.value = "ouvert";
  else etat.value = r.error.code === "navigateurIntrouvable" ? "introuvable" : "erreur";
  if (r.status === "ok" || r.error.code === "navigateurIntrouvable") demander();
}
</script>

<template>
  <section v-if="navigateur" class="bloc retrait">
    <h3>{{ t("retrait.titre") }}</h3>
    <p v-if="demande && etat === 'repos'" class="rappel">
      <Icone nom="verif" />
      <span>{{ t("retrait.rappel", { quand: dateHeure(demande.demandeUnixMs) }) }}</span>
    </p>
    <ol class="etapes-numerotees">
      <li v-for="(e, i) in etapes" :key="i">{{ e }}</li>
    </ol>
    <p class="adresse">
      <span>{{ t("retrait.adresse") }}</span>
      <code>{{ adresse }}</code>
      <button type="button" class="lien" @click="copier">{{ copiee ? t("detail.copie") : t("retrait.copierAdresse") }}</button>
    </p>
    <div class="boutons">
      <button v-if="navigateur.ouvrable" type="button" class="principal" :disabled="enCours" @click="retirer">
        <Icone nom="externe" />
        {{ t(`retrait.ouvrir.${navigateur.ouvrable}`) }}
      </button>
      <p class="cap">{{ t("retrait.verification") }}</p>
      <p v-if="etat === 'ouvert'" class="cap" role="status">{{ t("retrait.ouvert") }}</p>
      <p v-else-if="etat === 'introuvable'" class="cap" role="status">{{ t("retrait.introuvable") }}</p>
      <p v-else-if="etat === 'erreur'" class="cap" role="status">{{ t("retrait.erreur") }}</p>
      <p v-else-if="etat === 'note'" class="cap" role="status">{{ t("retrait.note") }}</p>
      <button type="button" :disabled="etat === 'note'" @click="noter">
        <Icone nom="coche" />
        {{ navigateur.ouvrable ? t("retrait.fait") : t("retrait.noter") }}
      </button>
    </div>
  </section>
</template>

<style scoped>
.rappel { display: flex; gap: 8px; align-items: flex-start; margin-bottom: 12px; }
.rappel .icone { margin-top: 2px; color: var(--warn); }
.adresse { display: flex; flex-wrap: wrap; gap: 4px 8px; align-items: baseline; margin-top: 12px; }
.adresse code { user-select: text; }
.boutons { display: grid; gap: 8px; justify-items: start; margin-top: 12px; }
</style>
