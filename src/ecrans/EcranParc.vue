<script setup lang="ts">
// Cahier 3.3 et 3.6 : dossier de rapports partagé, dépôt du rapport de ce
// poste, liste des postes et synthèse imprimable ; référentiel commun
// (3.4) dans BlocReferentiel. Rien ne quitte le PC sans que l'utilisateur
// ait choisi le dossier et coché le dépôt.
import { computed, onMounted, ref } from "vue";
import { commands, type ListeParc, type ParcVue } from "../bindings";
import { dateHeure, depuis } from "../lib/format";
import { langueCourante, t } from "../lib/i18n";
import { JOURS_ALERTE, nomPoste, nomSynthese, pageSynthese, sansAnalyseRecente, trierPostes } from "../lib/parc";
import BlocReferentiel from "../composants/BlocReferentiel.vue";
import Icone from "../composants/icones/Icone.vue";

const props = defineProps<{ parc: ParcVue; maintenant: number }>();
const emit = defineEmits<{ parc: [p: ParcVue]; ouvrir: [fichier: string]; referentiel: [] }>();

const liste = ref<ListeParc | null>(null);
const chargement = ref(false);
const erreur = ref<string | null>(null);
const message = ref<string | null>(null);
const occupe = ref(false);
let jeton = 0;

const postes = computed(() => (liste.value ? trierPostes(liste.value.postes, props.maintenant) : []));

function texteErreur(code: string) {
  return t(`erreur.${code}`);
}

async function actualiser() {
  erreur.value = null;
  if (!props.parc.dossier) {
    liste.value = null;
    return;
  }
  const n = ++jeton;
  chargement.value = true;
  const r = await commands.listerParc();
  if (n !== jeton) return;
  chargement.value = false;
  if (r.status === "ok") liste.value = r.data;
  else {
    liste.value = null;
    erreur.value = texteErreur(r.error.code);
  }
}

async function choisirDossier() {
  erreur.value = null;
  occupe.value = true;
  const r = await commands.choisirDossierParc();
  occupe.value = false;
  if (r.status === "error") erreur.value = texteErreur(r.error.code);
  else if (r.data) {
    emit("parc", r.data);
    emit("referentiel");
    await actualiser();
  }
}

async function oublierDossier() {
  occupe.value = true;
  const r = await commands.oublierDossierParc();
  occupe.value = false;
  if (r.status === "ok") {
    emit("parc", r.data);
    emit("referentiel");
    liste.value = null;
  } else erreur.value = texteErreur(r.error.code);
}

async function definirDepot(deposer: boolean, masquer: boolean) {
  erreur.value = null;
  const r = await commands.definirDepot(deposer, masquer);
  if (r.status === "ok") emit("parc", r.data);
  else erreur.value = texteErreur(r.error.code);
}

async function enregistrerSynthese() {
  if (!liste.value) return;
  message.value = null;
  erreur.value = null;
  const r = await commands.enregistrerSynthese(pageSynthese(liste.value, Date.now(), langueCourante()), nomSynthese(Date.now()));
  if (r.status === "error") erreur.value = texteErreur(r.error.code);
  else if (r.data) message.value = t("parc.syntheseEnregistree", { fichier: r.data });
}

onMounted(actualiser);
</script>

<template>
  <main class="parc">
    <header>
      <h1>{{ t("parc.titre") }}</h1>
      <p class="secondaire">{{ t("parc.intro") }}</p>
    </header>
    <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
    <p v-if="message" class="message" role="status"><Icone nom="ok" />{{ message }}</p>

    <section class="surface carte">
      <h2><Icone nom="dossier" />{{ t("parc.dossierTitre") }}</h2>
      <p v-if="parc.dossier" class="mono chemin">{{ parc.dossier }}</p>
      <p v-else class="secondaire">{{ t("parc.aucunDossier") }}</p>
      <p class="petit secondaire">{{ t("parc.dossierAide") }}</p>
      <div class="boutons">
        <button type="button" :class="parc.dossier ? '' : 'principal'" :disabled="occupe" @click="choisirDossier">
          {{ parc.dossier ? t("parc.changerDossier") : t("parc.choisirDossier") }}…
        </button>
        <button v-if="parc.dossier" type="button" :disabled="occupe" @click="oublierDossier">{{ t("parc.oublierDossier") }}</button>
      </div>
    </section>

    <section v-if="parc.dossier" class="surface carte">
      <h2>{{ t("parc.posteTitre") }}</h2>
      <label class="case">
        <input type="checkbox" :checked="parc.deposer" @change="definirDepot(($event.target as HTMLInputElement).checked, parc.masquer)" />
        {{ t("parc.deposer") }}
      </label>
      <label class="case">
        <input type="checkbox" :checked="parc.masquer" @change="definirDepot(parc.deposer, ($event.target as HTMLInputElement).checked)" />
        {{ t("parc.masquer") }}
      </label>
      <p v-if="parc.dernierDepot" :class="['petit', parc.dernierDepot.reussi ? 'secondaire' : 'echec']">
        {{
          parc.dernierDepot.reussi
            ? t("parc.depotReussi", { date: dateHeure(parc.dernierDepot.dateUnixMs) })
            : t("parc.depotEchoue", { date: dateHeure(parc.dernierDepot.dateUnixMs) })
        }}
      </p>
      <div class="transparence">
        <p>{{ t("transparence.releve") }}</p>
        <p>{{ t("transparence.jamais") }}</p>
        <p class="petit secondaire">{{ t("transparence.information") }}</p>
      </div>
    </section>

    <section v-if="parc.dossier" class="surface carte">
      <div class="ligne-titre">
        <h2><Icone nom="parc" />{{ t("parc.postesTitre") }}</h2>
        <div class="boutons">
          <button type="button" :disabled="chargement" @click="actualiser"><Icone nom="actualiser" />{{ t("parc.actualiser") }}</button>
          <button type="button" :disabled="!liste || liste.postes.length === 0" @click="enregistrerSynthese">
            <Icone nom="document" />{{ t("parc.synthese.bouton") }}…
          </button>
        </div>
      </div>
      <p v-if="chargement" class="secondaire" role="status">{{ t("parc.chargement") }}</p>
      <template v-else-if="liste">
        <p v-if="postes.length === 0" class="secondaire">{{ t("parc.aucunPoste") }}</p>
        <table v-else class="postes">
          <thead>
            <tr>
              <th scope="col">{{ t("parc.colPoste") }}</th>
              <th scope="col">{{ t("parc.colDerniere") }}</th>
              <th scope="col" class="nombre">{{ t("verdict.aRetirer") }}</th>
              <th scope="col" class="nombre">{{ t("verdict.aVerifier") }}</th>
              <th scope="col"><span class="visuellement-masque">{{ t("parc.colOuvrir") }}</span></th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="p in postes" :key="p.id">
              <th scope="row">
                {{ nomPoste(p) }}
                <span v-if="p.conflit" class="badge" :title="t('parc.conflitAide')">{{ t("parc.conflit") }}</span>
              </th>
              <td>
                {{ depuis(p.derniereUnixMs, maintenant) }}
                <span v-if="sansAnalyseRecente(p.derniereUnixMs, maintenant)" class="alerte">
                  <Icone nom="attention" :taille="14" />{{ t("parc.alerte", { n: JOURS_ALERTE }) }}
                </span>
              </td>
              <td :class="['nombre', 'chiffre', { critique: p.resume.aRetirer > 0 }]">{{ p.resume.aRetirer }}</td>
              <td :class="['nombre', 'chiffre', { attention: p.resume.aVerifier > 0 }]">{{ p.resume.aVerifier }}</td>
              <td>
                <button type="button" class="discret" @click="emit('ouvrir', p.fichier)">
                  {{ t("parc.ouvrir") }}<span class="visuellement-masque"> {{ nomPoste(p) }}</span>
                </button>
              </td>
            </tr>
          </tbody>
        </table>
        <ul v-if="liste.illisibles.length || liste.plusRecents || liste.ignores" class="notes petit secondaire">
          <li v-if="liste.illisibles.length">{{ t("parc.illisibles", { n: liste.illisibles.length }) }}</li>
          <li v-if="liste.plusRecents">{{ t("parc.plusRecents", { n: liste.plusRecents }) }}</li>
          <li v-if="liste.ignores">{{ t("parc.ignores", { n: liste.ignores }) }}</li>
        </ul>
      </template>
    </section>

    <BlocReferentiel v-if="parc.dossier" @change="emit('referentiel')" />
  </main>
</template>

<style scoped>
.parc { overflow: auto; padding: 24px 28px 40px; display: grid; gap: 16px; align-content: start; max-width: 1000px; }
.carte { padding: 16px; display: grid; gap: 8px; }
h2 { font-size: 14px; display: flex; align-items: center; gap: 8px; }
.ligne-titre { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
.boutons { display: flex; gap: 8px; flex-wrap: wrap; }
.boutons button { gap: 6px; }
.chemin { overflow-wrap: anywhere; }
.case { display: flex; gap: 8px; align-items: center; }
.transparence { border-top: 1px solid var(--bordure); padding-top: 8px; display: grid; gap: 4px; }
.erreur, .message { display: flex; gap: 8px; align-items: center; padding: 8px 12px; border-radius: var(--rayon); }
.erreur { background: var(--critique-fond); }
.erreur .icone { color: var(--critique); }
.message .icone { color: var(--succes); }
.echec { color: var(--critique); }
.postes { width: 100%; border-collapse: collapse; }
.postes th, .postes td { text-align: left; padding: 6px 8px; border-bottom: 1px solid var(--bordure); vertical-align: middle; }
.postes thead th { font-weight: 600; color: var(--texte-2); font-size: 13px; }
.postes tbody th { font-weight: 600; }
.postes .nombre { text-align: right; }
.critique { color: var(--critique); font-weight: 600; }
.attention { color: var(--attention); font-weight: 600; }
.alerte { display: inline-flex; align-items: center; gap: 4px; margin-left: 8px; color: var(--attention); font-size: 13px; }
.badge { margin-left: 6px; padding: 0 6px; border-radius: 4px; border: 1px solid var(--attention); color: var(--attention); font-size: 12px; font-weight: 400; }
.notes { margin: 0; padding-left: 18px; }
</style>
