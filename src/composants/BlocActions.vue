<script setup lang="ts">
// Actions qui modifient le système, depuis le volet de détail :
// - VIG-23 « Désactiver au démarrage » (comme le Gestionnaire des tâches,
//   l'entrée n'est pas supprimée) ;
// - VIG-15 « Bloquer cette extension » (avancé, replié par défaut).
// Le bouton ne fait que demander la revue au Rust ; rien n'est écrit avant
// la confirmation dans le dialogue de revue.
import { computed, ref, watch } from "vue";
import { commands, type Element, type Revue } from "../bindings";
import { blocable, desactivable, desactivationEleve } from "../lib/actions";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ element: Element; elements: Element[]; occupe?: boolean }>();
const emit = defineEmits<{ revue: [revue: Revue] }>();

const peutDesactiver = computed(() => desactivable(props.element));
const eleve = computed(() => desactivationEleve(props.element));
const peutBloquer = computed(() => blocable(props.element, props.elements));
const desactivee = computed(() => {
  const e = props.element.attributs["etat"];
  return props.element.genre === "entreeDemarrage" && e?.type === "texte" && e.valeur === "desactivee";
});
const erreur = ref<string | null>(null);
const enCours = ref(false);
watch(
  () => props.element.cle,
  () => (erreur.value = null),
);

async function preparer(genre: "desactivation" | "blocage") {
  erreur.value = null;
  enCours.value = true;
  const r = genre === "desactivation" ? await commands.preparerDesactivation(props.element.cle) : await commands.preparerBlocage(props.element.cle);
  enCours.value = false;
  if (r.status === "ok") emit("revue", r.data);
  else erreur.value = t(`erreur.${r.error.code}`);
}
</script>

<template>
  <section v-if="peutDesactiver || desactivee" class="bloc">
    <h3>{{ t("action.titre") }}</h3>
    <p v-if="desactivee" class="secondaire">{{ t("action.dejaDesactivee") }}</p>
    <template v-else>
      <button type="button" class="principal" :disabled="occupe || enCours" @click="preparer('desactivation')">
        <Icone :nom="eleve ? 'bouclier' : 'demarrage'" />{{ t("action.desactiver") }}
      </button>
      <p class="petit secondaire note">{{ t(eleve ? "action.desactiverNoteEleve" : "action.desactiverNote") }}</p>
    </template>
    <p v-if="erreur" class="petit erreur" role="alert">{{ erreur }}</p>
  </section>

  <details v-if="peutBloquer" class="bloc repli avance">
    <summary><Icone nom="chevronDroite" class="chevron" />{{ t("action.avancees") }}</summary>
    <p class="petit secondaire note">{{ t("action.bloquerNote") }}</p>
    <button type="button" :disabled="occupe || enCours" @click="preparer('blocage')">
      <Icone nom="bouclier" />{{ t("action.bloquer") }}
    </button>
    <p v-if="erreur" class="petit erreur" role="alert">{{ erreur }}</p>
  </details>
</template>

<style scoped>
.note { margin-top: 6px; }
.erreur { margin-top: 6px; color: var(--critique); }
.avance .note { margin: 0 0 8px; }
.avance button { margin-bottom: 4px; }
</style>
