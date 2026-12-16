<script setup lang="ts">
// Cahier 1.3 : éléments reconnus par l'utilisateur, avec leur note, leur
// état par rapport à la dernière analyse (en vigueur, a changé, absent),
// l'annulation, et l'export / import de la liste en JSON.
import { computed, onMounted, ref, watch } from "vue";
import { commands, type ImportPrepare, type ReconnuVue, type ResultatAnalyse } from "../bindings";
import { dateCourte } from "../lib/format";
import { t } from "../lib/i18n";
import { classeEtat, filtrer, libelleReconnu, sectionReconnu } from "../lib/reconnus";
import ChampNote from "../composants/ChampNote.vue";
import DialogueImport from "../composants/DialogueImport.vue";
import Icone from "../composants/icones/Icone.vue";

const props = defineProps<{ resultat: ResultatAnalyse; occupe?: boolean }>();
const emit = defineEmits<{ retirerApprobation: [cle: string]; resultat: [r: ResultatAnalyse] }>();

const liste = ref<ReconnuVue[] | null>(null);
const recherche = ref("");
const message = ref<{ texte: string; erreur: boolean } | null>(null);
const importPrepare = ref<ImportPrepare | null>(null);
const affichee = computed(() => filtrer(liste.value ?? [], recherche.value));
let jeton = 0;

async function charger() {
  const n = ++jeton;
  const r = await commands.listerReconnus();
  if (n !== jeton) return;
  if (r.status === "ok") liste.value = r.data;
  else message.value = { texte: t(`erreur.${r.error.code}`), erreur: true };
}
onMounted(charger);
// Approbation ajoutée ou retirée ailleurs (volet, import) : liste à jour.
watch(() => props.resultat.approuves, charger);

async function exporter() {
  message.value = null;
  const r = await commands.exporterReconnus();
  if (r.status === "error") message.value = { texte: t(`erreur.${r.error.code}`), erreur: true };
  else if (r.data) message.value = { texte: t("reconnus.exporte", { nom: r.data }), erreur: false };
}

async function importer() {
  message.value = null;
  const r = await commands.preparerImportReconnus();
  if (r.status === "error") message.value = { texte: t(`erreur.${r.error.code}`), erreur: true };
  else importPrepare.value = r.data;
}

function importApplique(r: ResultatAnalyse | null) {
  message.value = { texte: t("reconnus.importe"), erreur: false };
  if (r) emit("resultat", r);
  charger();
}

function noteEnregistree(cle: string, note: string | null) {
  if (liste.value) liste.value = liste.value.map((x) => (x.cle === cle ? { ...x, note } : x));
}
</script>

<template>
  <div class="vue">
    <header class="tete">
      <div class="ligne-titre">
        <h1>{{ t("reconnus.titre") }}</h1>
        <div class="outils">
          <button type="button" :disabled="!liste || liste.length === 0" @click="exporter">
            <Icone nom="document" />{{ t("reconnus.exporter") }}
          </button>
          <button type="button" :disabled="occupe" @click="importer"><Icone nom="plus" />{{ t("reconnus.importer") }}</button>
        </div>
      </div>
      <p class="secondaire">{{ t("reconnus.description") }}</p>
    </header>

    <p v-if="message" :class="['message', { erreur: message.erreur }]" :role="message.erreur ? 'alert' : 'status'">
      <Icone :nom="message.erreur ? 'erreur' : 'ok'" />{{ message.texte }}
    </p>

    <p v-if="liste && liste.length === 0" class="vide secondaire">{{ t("reconnus.aucun") }}</p>
    <template v-else-if="liste">
      <label class="recherche">
        <span class="visuellement-masque">{{ t("reconnus.rechercher") }}</span>
        <Icone nom="recherche" />
        <input v-model="recherche" type="search" :placeholder="t('reconnus.rechercher')" />
      </label>
      <ul class="liste">
        <li v-for="r in affichee" :key="r.cle" class="carte surface">
          <div class="tete-carte">
            <div>
              <strong class="libelle">{{ libelleReconnu(r) }}</strong>
              <span class="petit secondaire">
                <template v-if="sectionReconnu(r)">{{ sectionReconnu(r) }} · </template>
                {{ t("reconnus.depuis", { date: dateCourte(r.dateUnixMs) }) }}
              </span>
            </div>
            <span :class="['etat', classeEtat(r.etat)]">{{ t(`reconnus.etat.${r.etat}`) }}</span>
            <button type="button" :disabled="occupe" @click="emit('retirerApprobation', r.cle)">{{ t("reconnus.annuler") }}</button>
          </div>
          <p v-if="r.etat === 'modifie'" class="petit secondaire">{{ t("reconnus.modifieAide") }}</p>
          <ChampNote :cle="r.cle" :note="r.note" compact @enregistree="noteEnregistree(r.cle, $event)" />
        </li>
      </ul>
      <p v-if="affichee.length === 0" class="vide secondaire">{{ t("reconnus.aucunResultat") }}</p>
    </template>

    <DialogueImport v-if="importPrepare" :key="importPrepare.jeton" :prepare="importPrepare" @fermer="importPrepare = null" @applique="importApplique" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 16px; align-content: start; }
.ligne-titre { display: flex; gap: 12px; align-items: center; justify-content: space-between; flex-wrap: wrap; }
.outils { display: flex; gap: 8px; }
.vide { padding: 24px 0; }
.recherche { display: flex; gap: 8px; align-items: center; max-width: 360px; }
.recherche input { flex: 1; font: inherit; padding: 6px 8px; border: 1px solid var(--bordure-forte); border-radius: var(--rayon); background: var(--surface); color: var(--texte); }
.liste { list-style: none; margin: 0; padding: 0; display: grid; gap: 8px; }
.carte { padding: 12px 14px; display: grid; gap: 8px; }
.tete-carte { display: grid; grid-template-columns: minmax(0, 1fr) auto auto; gap: 12px; align-items: center; }
.tete-carte > div { display: grid; gap: 2px; }
.libelle { overflow-wrap: anywhere; }
.etat { font-size: 12px; font-weight: 600; white-space: nowrap; }
.message { display: flex; gap: 8px; align-items: center; padding: 8px 12px; border-radius: var(--rayon); background: var(--surface-2); }
.message.erreur { background: var(--critique-fond); }
.message.erreur .icone { color: var(--critique); }
</style>
