<script setup lang="ts">
// Cadre de l'application : barre d'outils, barre latérale, contenu, barre
// d'état. Aiguillage selon `commands.etat()` : accueil (aucune analyse),
// analyse en cours, résultat, vue parc (3.3). Un rapport ouvert (3.2)
// s'affiche à la place du résultat, en lecture seule. Pas de routeur.
import { computed, onMounted, onUnmounted, provide, ref, watch } from "vue";
import { commands, type EtatApp, type FrequenceRappel, type ResultatAnalyse, type Revue, type TailleTexte } from "./bindings";
import { useMiseAJourBase } from "./composables/useMiseAJourBase";
import { useRapportOuvert } from "./composables/useRapportOuvert";
import { useRetraits } from "./composables/useRetraits";
import { aSignaler, demandesRestantes } from "./lib/retrait";
import { analyseDemandeeParRappel, CLE_RAPPEL, messagesRappel } from "./lib/rappel";
import { CLE_A_SAVOIR, CLE_APPROUVES, CLE_LECTURE_SEULE, CLE_REFERENTIEL, appliquerApprobations, effacerPreferences, tousApprouves } from "./lib/approbations";
import { aSavoir, clesDuPoint, pointsDuBilan, urgent } from "./lib/bilan";
import { nouveautes } from "./lib/ecart";
import { localiserReglages } from "./lib/reglages";
import { depuis } from "./lib/format";
import { definirLangue, langueCourante, langueSysteme, t, type Langue } from "./lib/i18n";
import { tailleAuClavier } from "./lib/tailleTexte";
import { resumerSections, type IdVue } from "./lib/sections";
import Accueil from "./ecrans/Accueil.vue";
import Analyse from "./ecrans/Analyse.vue";
import EcranParc from "./ecrans/EcranParc.vue";
import Resultat from "./ecrans/Resultat.vue";
import BandeauRappel from "./composants/BandeauRappel.vue";
import BandeauRapportOuvert from "./composants/BandeauRapportOuvert.vue";
import BandeauVersion from "./composants/BandeauVersion.vue";
import BandeauRetraits from "./composants/BandeauRetraits.vue";
import BarreTitre from "./composants/BarreTitre.vue";
import DialogueConfidentialite from "./composants/DialogueConfidentialite.vue";
import DialogueFauxSupport from "./composants/DialogueFauxSupport.vue";
import DialogueEffacer from "./composants/DialogueEffacer.vue";
import DialogueElevation from "./composants/DialogueElevation.vue";
import DialoguePoste from "./composants/DialoguePoste.vue";
import DialogueRappel from "./composants/DialogueRappel.vue";
import DialogueRevue from "./composants/DialogueRevue.vue";
import Navigation from "./composants/Navigation.vue";
import Icone from "./composants/icones/Icone.vue";

type Ecran = "chargement" | "accueil" | "analyse" | "resultat" | "parc";

const ecran = ref<Ecran>("chargement");
const etat = ref<EtatApp | null>(null);
/** Résultat reçu du back, et sa version aux libellés traduits (suit la langue). */
const brut = ref<ResultatAnalyse | null>(null);
const resultat = computed(() => brut.value && localiserReglages(brut.value));
const erreur = ref<string | null>(null);
const dialogueElevation = ref(false);
const dialogueEffacer = ref(false);
/** Commande d'approbation ou d'effacement en cours. */
const occupe = ref(false);
const vue = ref<IdVue>("apercu");
const dialogueConfidentialite = ref(false);
/** Revue d'une écriture sur le système en attente de confirmation. */
const revue = ref<Revue | null>(null);
const versionActions = ref(0);
const bandeauRetraits = ref(false);
const dialogueRappel = ref(false);
const dialogueFauxSupport = ref(false);
const dialoguePoste = ref(false);
/** Écran à retrouver en fermant un rapport ouvert depuis la vue parc. */
const ecranAvantRapport = ref<Ecran>("resultat");
const rapportOuvert = useRapportOuvert(erreur, () => {
  if (ecran.value !== "resultat") ecranAvantRapport.value = ecran.value;
  vue.value = "apercu";
});
const lectureSeule = computed(() => rapportOuvert.ouvert.value !== null);
provide(CLE_LECTURE_SEULE, lectureSeule);
/** Ce qui est affiché : le rapport ouvert, sinon la dernière analyse. */
const affiche = computed(() => rapportOuvert.resultat.value ?? resultat.value);
const erreurRappel = ref<string | null>(null);
const bandeauRappel = ref(true);
const afficherBandeauRappel = computed(
  () => bandeauRappel.value && etat.value !== null && messagesRappel(etat.value.rappel).length > 0,
);
provide(CLE_RAPPEL, {
  proposer: computed(() => !lectureSeule.value && !!etat.value?.rappel.disponible && !etat.value.rappel.actif),
  ouvrir: () => {
    erreurRappel.value = null;
    dialogueRappel.value = true;
  },
});
const retraits = useRetraits();
const analyseAuLancement = computed(() => etat.value?.preferences.analyseAuLancement ?? true);
const baseAuLancement = computed(() => etat.value?.preferences.verifierBaseAuLancement ?? false);
const miseAJourBase = useMiseAJourBase();
const tailleTexte = computed(() => etat.value?.preferences.tailleTexte ?? "normale");
/** Version de Diwall plus récente, si la liste signée en annonce une. */
const nouvelleVersion = ref<string | null>(null);
async function chercherVersion() {
  const r = await commands.nouvelleVersion();
  if (r.status === "ok") nouvelleVersion.value = r.data;
}
// Une liste qui vient d'arriver peut annoncer une version.
watch(miseAJourBase.message, (m) => {
  if (m?.ton === "succes") void chercherVersion();
});
watch(
  () => etat.value?.preferences.langue,
  (l) => {
    definirLangue(l ?? langueSysteme());
    document.documentElement.lang = langueCourante();
  },
  { immediate: true, flush: "sync" },
);

// Horloge pour « il y a 2 min » : rafraîchie toutes les 30 s.
const maintenant = ref(Date.now());
let minuteur: ReturnType<typeof setInterval> | undefined;

// Les éléments approuvés (VIG-53) sont présentés comme vérifiés partout :
// compteurs, vue d'ensemble, sections.
// Le référentiel commun (3.4) en fait autant pour ce qu'il accepte.
const tousLesApprouves = computed(() => tousApprouves(affiche.value?.approuves ?? [], affiche.value?.approuvesReferentiel ?? []));
const elements = computed(() =>
  appliquerApprobations(affiche.value?.rapport.modules.flatMap((m) => m.elements) ?? [], tousLesApprouves.value),
);
const approuves = computed<ReadonlySet<string>>(() => new Set(tousLesApprouves.value));
provide(CLE_APPROUVES, approuves);
provide(CLE_A_SAVOIR, computed<ReadonlySet<string>>(() => new Set(elements.value.filter((e) => aSavoir(e, approuves.value)).map((e) => e.cle))));
const points = computed(() => pointsDuBilan(elements.value));
const parReferentiel = computed<ReadonlySet<string>>(() => {
  const locaux = new Set(affiche.value?.approuves ?? []);
  return new Set((affiche.value?.approuvesReferentiel ?? []).filter((c) => !locaux.has(c)));
});
provide(CLE_REFERENTIEL, parReferentiel);
const modules = computed(() => affiche.value?.rapport.modules.map((m) => m.module) ?? etat.value?.modules ?? []);
const sections = computed(() => resumerSections(elements.value, modules.value));
const changements = computed(() =>
  affiche.value?.suivi.type === "ecart" ? nouveautes(affiche.value.suivi.ecart).length : null,
);

const etatAnalyse = computed(() => {
  const r = resultat.value?.rapport;
  if (r) return t("barre.derniere", { quand: depuis(r.debutUnixMs, maintenant.value) });
  const derniere = etat.value?.historique?.derniereUnixMs;
  if (derniere) return t("accueil.derniere", { quand: depuis(derniere, maintenant.value) });
  return t("barre.aucune");
});

/** Outils d'accès à distance de ce PC, montrés par le guide du faux
 * support ; `null` tant qu'aucune analyse n'a été faite. */
const outilsDistance = computed(() => resultat.value?.rapport.modules.flatMap((m) => m.elements).filter((e) => e.genre === "outilAccesDistance") ?? null);

/** Après un changement du référentiel : état et résultat relus, écran
 * inchangé. */
async function rafraichir() {
  etat.value = await commands.etat();
  brut.value = etat.value.dernierResultat;
}

/** Une vue choisie depuis la vue parc ramène au résultat. */
function choisirVue(v: IdVue) {
  vue.value = v;
  if (ecran.value === "parc") ecran.value = "resultat";
}

function ouvrirParc() {
  rapportOuvert.fermer();
  if (ecran.value !== "analyse") ecran.value = "parc";
}

function fermerRapport() {
  rapportOuvert.fermer();
  if (ecranAvantRapport.value === "parc") ecran.value = "parc";
  else ecran.value = resultat.value ? "resultat" : "accueil";
  ecranAvantRapport.value = "resultat";
}

async function recharger() {
  etat.value = await commands.etat();
  brut.value = etat.value.dernierResultat;
  retraits.definir(etat.value.retraitsDemandes);
  if (etat.value.analyseEnCours) ecran.value = "analyse";
  else ecran.value = resultat.value ? "resultat" : "accueil";
}

/** Spec §6.2 : aux lancements suivants, l'analyse part d'elle-même (on
 * montre directement ce qui a changé). Premier lancement : écran d'accueil. */
function analyserAuLancement(e: EtatApp): boolean {
  if (analyseDemandeeParRappel(e.rappel, e.analyseEnCours, e.dernierResultat !== null)) return true;
  return e.preferences.analyseAuLancement && !e.analyseEnCours && !e.dernierResultat && (e.historique?.nombreAnalyses ?? 0) > 0;
}

async function demarrer() {
  await recharger();
  // VIG-61 : seulement si l'utilisateur l'a choisi (désactivé par défaut).
  // Avant l'analyse automatique, pour qu'elle profite d'une base plus
  // récente ; le délai est borné côté Rust (15 s).
  if (etat.value?.preferences.verifierBaseAuLancement) await miseAJourBase.lancer();
  if (etat.value && analyserAuLancement(etat.value)) await analyser();
}

async function enregistrerPreferences(preferences: EtatApp["preferences"]) {
  if (!etat.value) return;
  const r = await commands.definirPreferences(preferences);
  if (r.status === "ok") etat.value = { ...etat.value, preferences };
  else erreur.value = t(`erreur.${r.error.code}`);
}

async function basculerAnalyseAuLancement() {
  if (!etat.value) return;
  await enregistrerPreferences({ ...etat.value.preferences, analyseAuLancement: !etat.value.preferences.analyseAuLancement });
}

/** Cahier 1.4 : appliquée à l'enregistrement de la prochaine analyse. */
async function changerConservation(n: number) {
  if (!etat.value) return;
  await enregistrerPreferences({ ...etat.value.preferences, conservation: n });
}

async function changerLangue(langue: Langue) {
  if (!etat.value) return;
  await enregistrerPreferences({ ...etat.value.preferences, langue });
}

async function changerTaille(taille: TailleTexte) {
  if (!etat.value || taille === tailleTexte.value) return;
  await enregistrerPreferences({ ...etat.value.preferences, tailleTexte: taille });
}

function auClavier(ev: KeyboardEvent) {
  const taille = tailleAuClavier(ev, tailleTexte.value);
  if (taille === null) return;
  ev.preventDefault();
  void changerTaille(taille);
}

async function basculerBaseAuLancement() {
  if (!etat.value) return;
  await enregistrerPreferences({
    ...etat.value.preferences,
    verifierBaseAuLancement: !etat.value.preferences.verifierBaseAuLancement,
  });
}

async function definirRappel(actif: boolean, frequence: FrequenceRappel) {
  if (!etat.value) return;
  erreurRappel.value = null;
  occupe.value = true;
  const r = await commands.definirRappel(actif, frequence);
  occupe.value = false;
  if (r.status === "ok") etat.value = { ...etat.value, rappel: r.data };
  else erreurRappel.value = t(`erreur.${r.error.code}`);
}

/** `garderVue` : après une action, on reste sur la vue courante. */
async function analyser(garderVue = false) {
  erreur.value = null;
  // L'analyse concerne ce PC : un rapport ouvert est refermé.
  rapportOuvert.fermer();
  ecranAvantRapport.value = "resultat";
  ecran.value = "analyse";
  const r = await commands.analyser();
  if (r.status === "ok") {
    brut.value = r.data;
    retraits.definir(demandesRestantes(retraits.demandes.value, r.data.retraits));
    bandeauRetraits.value = aSignaler(r.data.retraits);
    maintenant.value = Date.now();
    if (!garderVue) vue.value = "apercu";
    ecran.value = "resultat";
    // Le dépôt dans le dossier du parc (3.3) a pu changer.
    void commands.etat().then((e) => {
      if (etat.value) etat.value = { ...etat.value, parc: e.parc };
    });
  } else {
    erreur.value = t(`erreur.${r.error.code}`);
    await recharger();
  }
}

async function changerApprobation(cle: string, approuver: boolean) {
  erreur.value = null;
  occupe.value = true;
  // Une réponse vaut pour le même logiciel dans les autres profils.
  const bruts = resultat.value?.rapport.modules.flatMap((m) => m.elements) ?? [];
  const reconnus = new Set(resultat.value?.approuves ?? []);
  for (const c of clesDuPoint(cle, bruts)) {
    if (c !== cle && reconnus.has(c) === approuver) continue;
    const r = approuver ? await commands.approuver(c) : await commands.retirerApprobation(c);
    if (r.status === "ok") brut.value = r.data;
    else {
      erreur.value = t(`erreur.${r.error.code}`);
      break;
    }
  }
  occupe.value = false;
}

/** Action appliquée ou annulée : la liste des actions et l'analyse sont
 * rafraîchies pour montrer le nouvel état. */
async function actionFaite() {
  revue.value = null;
  versionActions.value++;
  await analyser(true);
}

async function toutEffacer() {
  erreur.value = null;
  occupe.value = true;
  const r = await commands.toutEffacer();
  occupe.value = false;
  dialogueEffacer.value = false;
  if (r.status === "error") {
    erreur.value = t(`erreur.${r.error.code}`);
    return;
  }
  effacerPreferences();
  vue.value = "apercu";
  await recharger();
}

onMounted(() => {
  void demarrer();
  void chercherVersion();
  document.addEventListener("keydown", auClavier);
  minuteur = setInterval(() => (maintenant.value = Date.now()), 30_000);
});
onUnmounted(() => {
  clearInterval(minuteur);
  document.removeEventListener("keydown", auClavier);
});
</script>

<template>
  <div class="cadre">
    <BarreTitre
      :etat-analyse="etatAnalyse"
      :en-cours="ecran === 'analyse'"
      :analyse-au-lancement="analyseAuLancement"
      :base-au-lancement="baseAuLancement"
      :taille-texte="tailleTexte"
      @analyser="analyser()"
      @elevation="dialogueElevation = true"
      @basculer-analyse-au-lancement="basculerAnalyseAuLancement"
      @basculer-base-au-lancement="basculerBaseAuLancement"
      @langue="changerLangue"
      @taille="changerTaille"
      @rappel="
        erreurRappel = null;
        dialogueRappel = true;
      "
      @ouvrir-rapport="rapportOuvert.ouvrir({ type: 'choisir' })"
      @parc="ouvrirParc"
      @poste="dialoguePoste = true"
      @effacer="dialogueEffacer = true"
      @faux-support="dialogueFauxSupport = true"
    />

    <div class="corps">
      <Navigation
        :vue="vue"
        :points="points.length"
        :urgent="points.some((p) => urgent(p.tete))"
        :changements="changements"
        :active="ecran === 'resultat' || lectureSeule || (ecran === 'parc' && resultat !== null)"
        :lecture-seule="lectureSeule"
        :hors-vues="ecran === 'parc' && !lectureSeule"
        :parc="!!etat?.parc.dossier"
        @choisir="choisirVue"
        @parc="ouvrirParc"
      />
      <div class="zone">
        <div v-if="erreur || lectureSeule || nouvelleVersion || afficherBandeauRappel || (bandeauRetraits && ecran === 'resultat')" class="avis">
          <p v-if="erreur" class="erreur" role="alert"><Icone nom="erreur" />{{ erreur }}</p>
          <BandeauRapportOuvert v-if="rapportOuvert.ouvert.value" :ouvert="rapportOuvert.ouvert.value" @fermer="fermerRapport" />
          <BandeauVersion v-if="nouvelleVersion" :version="nouvelleVersion" @fermer="nouvelleVersion = null" />
          <BandeauRappel v-if="afficherBandeauRappel && etat" :rappel="etat.rappel" @fermer="bandeauRappel = false" />
          <BandeauRetraits
            v-if="bandeauRetraits && ecran === 'resultat' && resultat && !lectureSeule"
            :verification="resultat.retraits"
            @fermer="bandeauRetraits = false"
          />
        </div>
        <Resultat
          v-if="lectureSeule && affiche"
          :key="rapportOuvert.ouvert.value?.fichier"
          :resultat="affiche"
          :elements="elements"
          :sections="sections"
          :vue="vue"
          :historique="null"
          :version-actions="versionActions"
          :conservation="etat?.preferences.conservation ?? 24"
          @naviguer="vue = $event"
        />
        <Accueil
          v-else-if="ecran === 'accueil'"
          :modules="etat?.modules ?? []"
          :parc="etat?.parc ?? null"
          :derniere="etat?.historique?.derniereUnixMs ? etatAnalyse : null"
          @analyser="analyser()"
        />
        <Analyse v-else-if="ecran === 'analyse' && etat" :modules="etat.modules" />
        <EcranParc
          v-else-if="ecran === 'parc' && etat"
          :parc="etat.parc"
          :maintenant="maintenant"
          @parc="etat = { ...etat, parc: $event }"
          @ouvrir="rapportOuvert.ouvrir({ type: 'parc', fichier: $event })"
          @referentiel="rafraichir"
        />
        <Resultat
          v-else-if="ecran === 'resultat' && resultat"
          :resultat="resultat"
          :elements="elements"
          :sections="sections"
          :vue="vue"
          :historique="etat?.historique ?? null"
          :occupe="occupe"
          :version-actions="versionActions"
          :conservation="etat?.preferences.conservation ?? 24"
          @naviguer="vue = $event"
          @approuver="changerApprobation($event, true)"
          @retirer-approbation="changerApprobation($event, false)"
          @resultat="brut = $event"
          @conservation="changerConservation"
          @revue="revue = $event"
        />
      </div>
    </div>

    <footer class="etat-bas petit secondaire">
      <span class="local">
        <Icone nom="cadenas" :taille="14" />{{ t("app.local") }}
        <template v-if="etat?.poste.portable"> · {{ t("app.portable") }}</template>
        <template v-if="etat?.parc.deposer && etat.parc.dossier"> · {{ t("app.depot") }}</template>
      </span>
      <span class="droite">
        <button type="button" class="lien" @click="dialogueConfidentialite = true">{{ t("confidentialite.lien") }}</button>
        <span>{{ t("app.lectureSeule") }}<template v-if="etat"> · {{ t("app.version", { v: etat.version }) }}</template></span>
      </span>
    </footer>

    <DialogueFauxSupport v-if="dialogueFauxSupport" :outils="outilsDistance" @fermer="dialogueFauxSupport = false" />
    <DialogueConfidentialite v-if="dialogueConfidentialite" @fermer="dialogueConfidentialite = false" />
    <DialogueElevation v-if="dialogueElevation" :deja-eleve="etat?.estEleve ?? false" @fermer="dialogueElevation = false" />
    <DialogueRappel
      v-if="dialogueRappel && etat"
      :rappel="etat.rappel"
      :en-cours="occupe"
      :erreur="erreurRappel"
      @fermer="dialogueRappel = false"
      @definir="definirRappel"
    />
    <DialoguePoste
      v-if="dialoguePoste && etat"
      :poste="etat.poste"
      @fermer="dialoguePoste = false"
      @poste="etat = { ...etat, poste: $event }"
    />
    <DialogueRevue v-if="revue" :key="revue.jeton" :revue="revue" @fermer="revue = null" @fait="actionFaite" />
    <DialogueEffacer v-if="dialogueEffacer" :en-cours="occupe" @fermer="dialogueEffacer = false" @confirmer="toutEffacer" />
  </div>
</template>

<style scoped>
.cadre { height: 100%; display: grid; grid-template-rows: auto minmax(0, 1fr) auto; }
.corps { display: grid; grid-template-columns: var(--nav-w) minmax(0, 1fr); min-height: 0; }
.zone {
  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  min-height: 0;
  background: var(--bg);
}
/* Sans bandeau, l'écran est le seul enfant : il doit quand même remplir la rangée 2. */
.zone > :last-child { grid-row: 2; min-height: 0; }
.erreur {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 16px 32px 0;
  padding: 12px 16px;
  border-radius: var(--radius-card);
  background: var(--crit-soft);
  color: var(--texte);
}
.erreur .icone { color: var(--critique); }
.etat-bas {
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: 32px;
  padding: 0 16px;
  background: var(--bg);
  border-top: 1px solid var(--line);
  color: var(--text-2);
}
.local { display: inline-flex; align-items: center; gap: 6px; }
.droite { display: inline-flex; align-items: center; gap: 12px; }
.lien {
  min-height: 0;
  height: auto;
  padding: 0;
  border: 0;
  background: none;
  color: inherit;
  font: inherit;
  text-decoration: underline;
  cursor: pointer;
}
.lien:hover { color: var(--texte); }
@media (max-width: 1180px) {
  .corps { grid-template-columns: var(--nav-w-compact) minmax(0, 1fr); }
}
@media (max-width: 860px) {
  .etat-bas { height: auto; min-height: 32px; flex-wrap: wrap; padding: 4px 16px; gap: 0 12px; }
}
</style>
