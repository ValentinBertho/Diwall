<script setup lang="ts">
// VIG-14 : retrait guidé. Diwall ouvre la page des extensions du bon
// navigateur et du bon profil ; l'utilisateur retire l'extension lui-même
// (on n'écrit jamais dans les préférences du navigateur) et l'analyse
// suivante vérifie qu'elle a disparu.
import { computed, ref, watch } from "vue";
import { commands, type Element } from "../bindings";
import { useRetraits } from "../composables/useRetraits";
import { dateHeure } from "../lib/format";
import { t } from "../lib/i18n";
import { localisation } from "../lib/rapport";
import { clesEtapes, demandeDe, navigateurDe } from "../lib/retrait";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ element: Element; elements: Element[] }>();
const { demandes, ajouter } = useRetraits();

const navigateur = computed(() => navigateurDe(props.element, props.elements));
const demande = computed(() => demandeDe(props.element.cle, demandes.value));
const etat = ref<"repos" | "ouvert" | "introuvable" | "erreur" | "note">("repos");
const enCours = ref(false);
watch(
  () => props.element.cle,
  () => (etat.value = "repos"),
);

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
      <Icone nom="info" />
      <span>{{ t("retrait.rappel", { quand: dateHeure(demande.demandeUnixMs) }) }}</span>
    </p>
    <button v-if="navigateur.ouvrable" type="button" :disabled="enCours" @click="retirer">
      <Icone nom="externe" />
      {{ t(`retrait.ouvrir.${navigateur.ouvrable}`) }}
    </button>
    <button v-else type="button" :disabled="etat === 'note'" @click="noter">
      <Icone nom="ok" />
      {{ t("retrait.noter") }}
    </button>
    <p v-if="etat === 'ouvert'" class="petit secondaire" role="status">{{ t("retrait.ouvert") }}</p>
    <p v-else-if="etat === 'introuvable'" class="petit secondaire" role="status">{{ t("retrait.introuvable") }}</p>
    <p v-else-if="etat === 'erreur'" class="petit secondaire" role="status">{{ t("retrait.erreur") }}</p>
    <p v-else-if="etat === 'note'" class="petit secondaire" role="status">{{ t("retrait.note") }}</p>
    <ol class="etapes">
      <li v-for="(e, i) in etapes" :key="i">{{ e }}</li>
    </ol>
    <p class="petit secondaire">{{ t("retrait.verification") }}</p>
  </section>
</template>

<style scoped>
.bloc { padding-top: 16px; }
.bloc h3 { font-size: 12px; line-height: 16px; color: var(--texte-2); margin-bottom: 8px; }
.rappel { display: flex; gap: 8px; align-items: flex-start; margin-bottom: 8px; }
.rappel .icone { margin-top: 2px; color: var(--attention); }
.etapes { margin: 8px 0; padding-left: 18px; color: var(--texte-2); }
.etapes li + li { margin-top: 4px; }
</style>
