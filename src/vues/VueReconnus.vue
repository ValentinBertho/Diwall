<script setup lang="ts">
// Cahier 1.3 : éléments reconnus par l'utilisateur, avec leur note, leur
// état par rapport à la dernière analyse (en vigueur, a changé, absent),
// l'annulation, et l'export / import de la liste en JSON.
import { computed, onMounted, ref, watch } from "vue";
import { commands, type ImportPrepare, type ReconnuVue, type ResultatAnalyse, type Verdict } from "../bindings";
import { dateCourte, jourMois } from "../lib/format";
import { t } from "../lib/i18n";
import { filtrer, libelleReconnu, sectionReconnu } from "../lib/reconnus";
import StatutVerdict from "../composants/StatutVerdict.vue";
import ChampNote from "../composants/ChampNote.vue";
import DialogueImport from "../composants/DialogueImport.vue";
import Icone from "../composants/icones/Icone.vue";

const props = defineProps<{ resultat: ResultatAnalyse; occupe?: boolean }>();
const emit = defineEmits<{ retirerApprobation: [cle: string]; resultat: [r: ResultatAnalyse] }>();

const liste = ref<ReconnuVue[] | null>(null);
const recherche = ref("");
const message = ref<{ texte: string; erreur: boolean } | null>(null);
const importPrepare = ref<ImportPrepare | null>(null);
/** Pastille de l'état d'une reconnaissance (forme d'un statut). */
const VERDICT_ETAT: Record<ReconnuVue["etat"], Verdict> = { enVigueur: "ok", modifie: "aVerifier", echu: "aVerifier", absent: "nonEvalue", sansAnalyse: "nonEvalue" };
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
        <h2>{{ t("reconnus.titre") }}</h2>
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
      <div class="outils-liste">
        <label class="recherche">
          <span class="visuellement-masque">{{ t("reconnus.rechercher") }}</span>
          <Icone nom="recherche" class="loupe" />
          <input v-model="recherche" type="search" :placeholder="t('reconnus.rechercher')" />
        </label>
        <span class="cap chiffre">{{ t("apercu.elements", { n: liste.length }) }}</span>
      </div>
      <table v-if="affichee.length > 0" class="reconnus">
        <thead>
          <tr>
            <th scope="col">{{ t("reconnus.colElement") }}</th>
            <th scope="col">{{ t("reconnus.colDate") }}</th>
            <th scope="col">{{ t("reconnus.note") }}</th>
            <th scope="col">{{ t("reconnus.colEtat") }}</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="r in affichee" :key="r.cle">
            <th scope="row">
              <span class="libelle">{{ libelleReconnu(r) }}</span>
              <span v-if="sectionReconnu(r)" class="cap">{{ sectionReconnu(r) }}</span>
            </th>
            <td class="chiffre date">{{ dateCourte(r.dateUnixMs) }}</td>
            <td class="note">
              <ChampNote :cle="r.cle" :note="r.note" compact @enregistree="noteEnregistree(r.cle, $event)" />
              <p v-if="r.etat === 'modifie'" class="change"><Icone nom="verif" />{{ t("reconnus.modifieAide") }}</p>
            </td>
            <td>
              <div class="etat-cellule">
                <StatutVerdict :verdict="VERDICT_ETAT[r.etat]" :libelle="t(r.rappelLeUnixMs !== null && r.etat === 'enVigueur' ? 'reconnus.enAttente' : `reconnus.etat.${r.etat}`)" />
                <span v-if="r.rappelLeUnixMs !== null && r.etat === 'enVigueur'" class="cap">{{ t("reconnus.rappelLe", { date: jourMois(r.rappelLeUnixMs) }) }}</span>
                <button type="button" class="fantome" :disabled="occupe" @click="emit('retirerApprobation', r.cle)">
                  {{ t("reconnus.annuler") }}<span class="visuellement-masque"> : {{ libelleReconnu(r) }}</span>
                </button>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
      <p v-if="affichee.length === 0" class="vide secondaire">{{ t("reconnus.aucunResultat") }}</p>
    </template>

    <DialogueImport v-if="importPrepare" :key="importPrepare.jeton" :prepare="importPrepare" @fermer="importPrepare = null" @applique="importApplique" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 20px; align-content: start; }
.tete { display: grid; gap: 4px; }
.tete h2 { font-size: 20px; line-height: 28px; }
.tete > p { color: var(--text-2); font-size: 15px; line-height: 22px; max-width: 760px; }
.ligne-titre { display: flex; gap: 12px; align-items: center; justify-content: space-between; flex-wrap: wrap; }
.outils { display: flex; gap: 8px; }
.vide { padding: 24px 0; }
.outils-liste { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.recherche { position: relative; display: block; flex: 1 1 200px; max-width: 300px; }
.recherche input { width: 100%; padding-left: 32px; }
.loupe { position: absolute; left: 10px; top: 8px; color: var(--text-2); pointer-events: none; }
.reconnus { width: 100%; border-collapse: separate; border-spacing: 0; overflow: hidden; border-radius: var(--radius-card); background: var(--surface); border: 1px solid var(--line); }
.reconnus th, .reconnus td { text-align: left; padding: 12px 16px; border-bottom: 1px solid var(--line); vertical-align: middle; }
.reconnus tbody tr:last-child > * { border-bottom: 0; }
.reconnus thead th { height: var(--row-tech); padding-top: 0; padding-bottom: 0; font-size: 12px; font-weight: 600; color: var(--text-2); background: var(--surface-2); }
.reconnus tbody th { font-weight: 600; }
.reconnus tbody th > span { display: block; }
.reconnus tbody th .cap { font-weight: 400; }
.libelle { overflow-wrap: anywhere; }
.date { white-space: nowrap; }
.note { min-width: 220px; }
.change { display: flex; gap: 8px; align-items: flex-start; margin-top: 8px; padding: 8px 12px; border-radius: var(--radius-card); background: var(--warn-soft); font-size: 13px; }
.change .icone { flex: none; margin-top: 2px; color: var(--warn); }
.etat-cellule { display: grid; gap: 6px; justify-items: start; }
.etat-cellule .fantome { padding: 0; min-height: 24px; }
.message { display: flex; gap: 8px; align-items: center; padding: 12px 16px; border-radius: var(--radius-card); background: var(--ok-soft); }
.message .icone { color: var(--ok); }
.message.erreur { background: var(--crit-soft); }
.message.erreur .icone { color: var(--crit); }
/* Texte agrandi : une décision sur plusieurs lignes au lieu de quatre
 * colonnes. Les en-têtes restent lus par les lecteurs d'écran. */
@media (max-width: 860px) {
  .reconnus thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .reconnus, .reconnus tbody { display: block; }
  .reconnus tbody tr { display: grid; gap: 6px; padding: 12px 16px; border-bottom: 1px solid var(--line); }
  .reconnus tbody tr:last-child { border-bottom: 0; }
  .reconnus tbody tr > * { padding: 0; border: 0; }
}
</style>
