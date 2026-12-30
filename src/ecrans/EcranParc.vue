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
import StatutVerdict from "../composants/StatutVerdict.vue";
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
/** Chiffres clés du parc, en tête d'écran. */
const chiffres = computed(() => ({
  total: postes.value.length,
  aRetirer: postes.value.filter((p) => p.resume.aRetirer > 0).length,
  aVerifier: postes.value.filter((p) => p.resume.aRetirer === 0 && p.resume.aVerifier > 0).length,
  anciens: postes.value.filter((p) => sansAnalyseRecente(p.derniereUnixMs, props.maintenant)).length,
}));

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
    <header class="tete">
      <div>
        <h1>{{ t("parc.titre") }}</h1>
        <p class="intro">{{ t("parc.intro") }}</p>
      </div>
      <div v-if="parc.dossier" class="boutons">
        <button type="button" :disabled="chargement" @click="actualiser"><Icone nom="actualiser" />{{ t("parc.actualiser") }}</button>
        <button type="button" :disabled="!liste || liste.postes.length === 0" @click="enregistrerSynthese">
          <Icone nom="document" />{{ t("parc.synthese.bouton") }}…
        </button>
      </div>
    </header>
    <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
    <p v-if="message" class="message" role="status"><Icone nom="ok" />{{ message }}</p>

    <section class="card dossier">
      <Icone nom="dossier" :taille="20" class="ico-dossier" />
      <div class="texte-dossier">
        <p class="ligne-dossier">
          <span class="lbl">{{ t("parc.dossierTitre") }}</span>
          <span v-if="parc.dossier" class="mono chemin">{{ parc.dossier }}</span>
          <span v-else class="secondaire">{{ t("parc.aucunDossier") }}</span>
        </p>
        <p class="cap">{{ t("parc.dossierAide") }}</p>
      </div>
      <div class="boutons">
        <button type="button" :class="parc.dossier ? 'fantome' : 'principal'" :disabled="occupe" @click="choisirDossier">
          {{ parc.dossier ? t("parc.changerDossier") : t("parc.choisirDossier") }}…
        </button>
        <button v-if="parc.dossier" type="button" class="fantome" :disabled="occupe" @click="oublierDossier">{{ t("parc.oublierDossier") }}</button>
      </div>
    </section>

    <div v-if="parc.dossier && liste && postes.length > 0" class="chiffres">
      <div class="card chiffre-cle">
        <strong class="chiffre">{{ chiffres.total }}</strong>
        <span>{{ t("parc.chiffreTotal", { n: chiffres.total }) }}</span>
      </div>
      <div class="card chiffre-cle">
        <StatutVerdict verdict="aRetirer" :libelle="String(chiffres.aRetirer)" />
        <span>{{ t("parc.chiffreRetirer", { n: chiffres.aRetirer }) }}</span>
      </div>
      <div class="card chiffre-cle">
        <StatutVerdict verdict="aVerifier" :libelle="String(chiffres.aVerifier)" />
        <span>{{ t("parc.chiffreVerifier", { n: chiffres.aVerifier }) }}</span>
      </div>
      <div class="card chiffre-cle">
        <StatutVerdict verdict="nonEvalue" :libelle="String(chiffres.anciens)" />
        <span>{{ t("parc.chiffreAnciens", { n: chiffres.anciens, jours: JOURS_ALERTE }) }}</span>
      </div>
    </div>

    <div v-if="parc.dossier" class="colonnes">
      <section class="liste-postes">
        <h2 class="titre-section">{{ t("parc.postesTitre") }} <span class="cap">{{ t("parc.triUrgence") }}</span></h2>
        <p v-if="chargement" class="secondaire" role="status">{{ t("parc.chargement") }}</p>
        <template v-else-if="liste">
          <p v-if="postes.length === 0" class="card vide secondaire">{{ t("parc.aucunPoste") }}</p>
          <table v-else class="postes">
            <thead>
              <tr>
                <th scope="col">{{ t("parc.colPoste") }}</th>
                <th scope="col">{{ t("parc.colDerniere") }}</th>
                <th scope="col">{{ t("parc.colBilan") }}</th>
                <th scope="col"><span class="visuellement-masque">{{ t("parc.colOuvrir") }}</span></th>
              </tr>
            </thead>
            <tbody>
              <tr v-for="p in postes" :key="p.id">
                <th scope="row">
                  <span class="nom-poste">
                    <Icone nom="systeme" class="ico-poste" />{{ nomPoste(p) }}
                    <span v-if="p.conflit" class="tag contour" :title="t('parc.conflitAide')">{{ t("parc.conflit") }}</span>
                  </span>
                </th>
                <td>
                  {{ depuis(p.derniereUnixMs, maintenant) }}
                  <span v-if="sansAnalyseRecente(p.derniereUnixMs, maintenant)" class="alerte">
                    <Icone nom="verif" :taille="14" />{{ t("parc.alerte", { n: JOURS_ALERTE }) }}
                  </span>
                </td>
                <td>
                  <StatutVerdict v-if="p.resume.aRetirer > 0" verdict="aRetirer" :libelle="t('statuts.aRetirer', { n: p.resume.aRetirer })" />
                  <StatutVerdict v-else-if="p.resume.aVerifier > 0" verdict="aVerifier" :libelle="t('statuts.aVerifier', { n: p.resume.aVerifier })" />
                  <StatutVerdict v-else verdict="ok" />
                </td>
                <td class="ouvrir">
                  <button type="button" @click="emit('ouvrir', p.fichier)">
                    {{ t("parc.ouvrir") }}<span class="visuellement-masque"> {{ nomPoste(p) }}</span>
                  </button>
                </td>
              </tr>
            </tbody>
          </table>
          <ul v-if="liste.illisibles.length || liste.plusRecents || liste.ignores" class="notes cap">
            <li v-if="liste.illisibles.length"><Icone nom="info" :taille="14" />{{ t("parc.illisibles", { n: liste.illisibles.length }) }}</li>
            <li v-if="liste.plusRecents"><Icone nom="info" :taille="14" />{{ t("parc.plusRecents", { n: liste.plusRecents }) }}</li>
            <li v-if="liste.ignores"><Icone nom="info" :taille="14" />{{ t("parc.ignores", { n: liste.ignores }) }}</li>
          </ul>
        </template>
      </section>

      <aside class="laterale">
        <section class="card carte">
          <h2><Icone nom="systeme" :taille="20" />{{ t("parc.posteTitre") }}</h2>
          <label class="case">
            <input type="checkbox" :checked="parc.deposer" @change="definirDepot(($event.target as HTMLInputElement).checked, parc.masquer)" />
            {{ t("parc.deposer") }}
          </label>
          <label class="case">
            <input type="checkbox" :checked="parc.masquer" @change="definirDepot(parc.deposer, ($event.target as HTMLInputElement).checked)" />
            {{ t("parc.masquer") }}
          </label>
          <p v-if="parc.dernierDepot" :class="['cap', { echec: !parc.dernierDepot.reussi }]">
            {{
              parc.dernierDepot.reussi
                ? t("parc.depotReussi", { date: dateHeure(parc.dernierDepot.dateUnixMs) })
                : t("parc.depotEchoue", { date: dateHeure(parc.dernierDepot.dateUnixMs) })
            }}
          </p>
          <div class="transparence">
            <p>{{ t("transparence.releve") }}</p>
            <p>{{ t("transparence.jamais") }}</p>
            <p class="cap">{{ t("transparence.information") }}</p>
          </div>
        </section>
        <BlocReferentiel @change="emit('referentiel')" />
      </aside>
    </div>
  </main>
</template>

<style scoped>
.parc { overflow: auto; padding: 28px 32px 40px; display: grid; gap: 24px; align-content: start; container-type: inline-size; }
.tete { display: flex; justify-content: space-between; align-items: flex-start; gap: 24px; }
.tete h1 { font-size: 28px; line-height: 36px; margin-bottom: 4px; }
.intro { color: var(--text-2); font-size: 15px; line-height: 22px; max-width: 760px; }
.boutons { display: flex; gap: 8px; flex-wrap: wrap; flex: none; }
.dossier { display: flex; align-items: center; gap: 12px; padding: 14px 20px; }
.ico-dossier { color: var(--text-2); flex: none; }
.texte-dossier { flex: 1; min-width: 0; display: grid; gap: 2px; }
.ligne-dossier { display: flex; gap: 12px; align-items: baseline; flex-wrap: wrap; }
.chemin { overflow-wrap: anywhere; }
.chiffres { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px; }
.chiffre-cle { padding: 16px; display: grid; gap: 8px; justify-items: start; align-content: start; color: var(--text-2); }
.chiffre-cle strong { font-family: var(--font-display); font-size: 24px; line-height: 24px; font-weight: 600; color: var(--text); }
.colonnes { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 24px; align-items: start; }
.laterale { display: grid; gap: 24px; }
.titre-section { font-size: 16px; margin-bottom: 12px; display: flex; gap: 6px; align-items: baseline; }
.vide { padding: 16px 20px; }
.carte { padding: 20px; display: grid; gap: 12px; }
.carte h2 { font-size: 16px; display: flex; align-items: center; gap: 10px; }
.carte h2 .icone { color: var(--text-2); }
.case { display: flex; gap: 10px; align-items: flex-start; }
.case input { margin-top: 3px; accent-color: var(--accent); }
.transparence { border-top: 1px solid var(--line); padding-top: 12px; display: grid; gap: 6px; color: var(--text-2); }
.erreur, .message { display: flex; gap: 8px; align-items: center; padding: 12px 16px; border-radius: var(--radius-card); }
.erreur { background: var(--crit-soft); }
.erreur .icone { color: var(--crit); }
.message { background: var(--ok-soft); }
.message .icone { color: var(--ok); }
.echec { color: var(--crit); }
.postes { width: 100%; border-collapse: separate; border-spacing: 0; overflow: hidden; border-radius: var(--radius-card); background: var(--surface); border: 1px solid var(--line); }
.postes th, .postes td { text-align: left; padding: 10px 16px; border-bottom: 1px solid var(--line); vertical-align: middle; }
.postes tbody tr:last-child > * { border-bottom: 0; }
.postes thead th { height: var(--row-tech); padding-top: 0; padding-bottom: 0; font-weight: 600; color: var(--text-2); font-size: 12px; background: var(--surface-2); }
.postes tbody th { font-weight: 600; }
.nom-poste { display: inline-flex; align-items: center; gap: 10px; }
.ico-poste { color: var(--text-2); }
.ouvrir { text-align: right; }
.alerte { display: flex; align-items: center; gap: 4px; color: var(--warn); font-size: 13px; }
.notes { list-style: none; margin: 8px 0 0; padding: 0; display: grid; gap: 4px; }
.notes li { display: flex; gap: 6px; align-items: center; }
@container (max-width: 900px) {
  .colonnes { grid-template-columns: minmax(0, 1fr); }
  .chiffres { grid-template-columns: repeat(2, minmax(0, 1fr)); }
}
/* Texte agrandi : les boutons passent sous le texte, chaque poste sur
 * plusieurs lignes. */
@container (max-width: 640px) {
  .tete, .dossier { flex-wrap: wrap; }
  .tete > div:first-child { flex: 1 1 100%; }
  .texte-dossier { flex: 1 1 calc(100% - 32px); }
  .postes thead { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  .postes, .postes tbody { display: block; }
  .postes tbody tr { display: grid; justify-items: start; gap: 6px; padding: 12px 16px; border-bottom: 1px solid var(--line); }
  .postes tbody tr:last-child { border-bottom: 0; }
  .postes tbody tr > * { padding: 0; border: 0; }
}
</style>
