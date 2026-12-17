<script setup lang="ts">
// VIG-63 : « Voici ce qui sera transmis ». Le contenu vient du back (liste
// fermée de champs publics) ; le formulaire ne s'ouvre qu'après relecture.
import { onMounted, ref } from "vue";
import { commands, type Contestation } from "../bindings";
import { libelleChamp } from "../lib/contestation";
import { t } from "../lib/i18n";

const props = defineProps<{ cle: string }>();
const emit = defineEmits<{ fermer: [] }>();

const dialogue = ref<HTMLDialogElement | null>(null);
const annuler = ref<HTMLButtonElement | null>(null);
const contenu = ref<Contestation | null>(null);
const erreur = ref<string | null>(null);
const enCours = ref(false);

onMounted(async () => {
  dialogue.value?.showModal();
  annuler.value?.focus();
  const r = await commands.apercuContestation(props.cle);
  if (r.status === "ok") contenu.value = r.data;
  else erreur.value = t(`erreur.${r.error.code}`);
});

async function ouvrir() {
  enCours.value = true;
  const r = await commands.ouvrirContestation(props.cle);
  enCours.value = false;
  if (r.status === "ok") dialogue.value?.close();
  else erreur.value = t(`erreur.${r.error.code}`);
}
</script>

<template>
  <dialog ref="dialogue" aria-labelledby="titre-contestation" aria-describedby="texte-contestation" @close="emit('fermer')">
    <h2 id="titre-contestation">{{ t("contestation.titre") }}</h2>
    <p id="texte-contestation">{{ t("contestation.texte") }}</p>
    <dl v-if="contenu" class="champs">
      <template v-for="c in contenu.champs" :key="c.champ">
        <dt>{{ t(libelleChamp(c.champ)) }}</dt>
        <dd class="mono">{{ c.valeur || "—" }}</dd>
      </template>
    </dl>
    <p class="petit">{{ t("contestation.rienDautre") }}</p>
    <p class="petit">{{ t("contestation.github") }}</p>
    <p v-if="erreur" class="erreur" role="alert">{{ erreur }}</p>
    <div class="boutons">
      <button type="button" class="principal" :disabled="!contenu || enCours" @click="ouvrir">{{ t("contestation.ouvrir") }}</button>
      <button ref="annuler" type="button" :disabled="enCours" @click="dialogue?.close()">{{ t("contestation.annuler") }}</button>
    </div>
  </dialog>
</template>

<style scoped>
dialog {
  width: min(520px, calc(100vw - 48px));
  padding: 0;
  border: 1px solid var(--line);
  border-radius: var(--radius-dialog);
  background: var(--surface);
  box-shadow: var(--shadow-dialog);
  color: var(--texte);
}
dialog::backdrop { background: rgb(0 0 0 / 0.35); }
h2 { font-size: 20px; line-height: 28px; padding: 24px 24px 12px; }
p { margin: 0 24px 12px; color: var(--texte-2); }
.champs {
  display: grid;
  grid-template-columns: max-content minmax(0, 1fr);
  gap: 6px 16px;
  margin: 0 24px 16px;
  padding: 12px 16px;
  border: 1px solid var(--bordure);
  border-radius: var(--rayon);
  background: var(--surface-2);
}
dt { color: var(--texte-2); }
dd { margin: 0; overflow-wrap: anywhere; }
.erreur { color: var(--critique); }
.boutons {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
  margin-top: 12px;
  padding: 20px 24px;
  background: var(--surface-2);
  border-top: 1px solid var(--bordure);
}
.boutons button { min-width: 120px; justify-content: center; }
</style>
