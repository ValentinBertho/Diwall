<script setup lang="ts">
// Volet de détail (maître/détail) : raison du statut et étapes,
// autorisations en clair, propriétés copiables, changements depuis la
// dernière analyse, et « Je reconnais cet élément » (VIG-53) avec, pour un
// outil d'accès à distance, le guide « arnaque au faux support » (VIG-31),
// et « Signaler une erreur » sur un verdict issu d'une règle ou de la base
// (VIG-63). Actions sur le système (VIG-23, VIG-15) : voir BlocActions.
// Non modal : Échap le ferme, le parent rend le focus.
//
// Ordre fixe des blocs : pourquoi c'est signalé, une question (oui, non, je ne
// sais pas ; corriger ou plus tard pour une protection), que faire une fois
// « Non » choisi, faits (autorisations, depuis la
// dernière analyse), puis les blocs repliés, et « Signaler une erreur… » en
// dernier.
import { computed, inject, nextTick, ref, watch } from "vue";
import { commands, type Ecart, type Element, type Revue } from "../bindings";
import { CLE_A_SAVOIR, CLE_APPROUVES, CLE_LECTURE_SEULE, CLE_NOUVEAUX, CLE_REFERENTIEL } from "../lib/approbations";
import { clesDuPoint, estProtection } from "../lib/bilan";
import { contestable } from "../lib/contestation";
import { changementsDe, texteDiff } from "../lib/ecart";
import { attributsOrdonnes, demandeConfirmation, libelleAttribut, motifsAffiches, texteValeur } from "../lib/elements";
import { t } from "../lib/i18n";
import { phrasesCapacites } from "../lib/permissions";
import { afficherEmmener } from "../lib/emmener";
import { localisation } from "../lib/rapport";
import Icone from "./icones/Icone.vue";
import BlocActions from "./BlocActions.vue";
import BlocEmmener from "./BlocEmmener.vue";
import BlocRetrait from "./BlocRetrait.vue";
import ChampNote from "./ChampNote.vue";
import DialogueExport from "./DialogueExport.vue";
import GuideFauxSupport from "./GuideFauxSupport.vue";
import DialogueContestation from "./DialogueContestation.vue";
import StatutVerdict from "./StatutVerdict.vue";

const props = defineProps<{ element: Element; elements: Element[]; ecart: Ecart | null; occupe?: boolean }>();
const emit = defineEmits<{ fermer: []; approuver: [cle: string]; retirerApprobation: [cle: string]; revue: [revue: Revue] }>();

const approuves = inject(CLE_APPROUVES, null);
const approuve = computed(() => approuves?.value.has(props.element.cle) ?? false);
const referentiel = inject(CLE_REFERENTIEL, null);
/** Accepté par le référentiel commun (3.4) : ne se retire pas d'ici. */
const parReferentiel = computed(() => referentiel?.value.has(props.element.cle) ?? false);
const lectureSeuleRef = inject(CLE_LECTURE_SEULE, null);
/** Rapport ouvert (3.2) : rien ne vise ce PC. */
const lectureSeule = computed(() => lectureSeuleRef?.value ?? false);
const accesDistance = computed(() => props.element.genre === "outilAccesDistance");
/** Seul un élément « À vérifier » se reconnaît (un approuvé est affiché `ok`). */
const reconnaissable = computed(() => props.element.verdict === "aVerifier");
const protection = computed(() => estProtection(props.element.cle));
/** « Non » ou « Corriger » : la marche à suivre s'affiche dessous. */
const agir = ref(false);
const export_ = ref(false);
/** « Oui » sur une extension classée malveillante ou espion : une étape de
 * plus, « Annuler » en premier. */
const aConfirmer = ref(false);
const annuler = ref<HTMLButtonElement | null>(null);
const boutonOui = ref<HTMLButtonElement | null>(null);
async function repondreOui() {
  if (!demandeConfirmation(props.element)) {
    emit("approuver", props.element.cle);
    return;
  }
  aConfirmer.value = true;
  await nextTick();
  annuler.value?.focus();
}
async function abandonner() {
  aConfirmer.value = false;
  await nextTick();
  boutonOui.value?.focus();
}
const suite = ref<HTMLElement | null>(null);
async function montrerAction() {
  agir.value = true;
  await nextTick();
  suite.value?.scrollIntoView({ block: "start", behavior: "smooth" });
}
/** Tant que la question est posée, la réponse vient avant les étapes. */
const montrerSuite = computed(() => lectureSeule.value || !reconnaissable.value || agir.value);
const guide = computed(() => accesDistance.value && agir.value && !approuve.value);
/** Nombre de profils où le même logiciel est signalé. */
const nbProfils = computed(() => clesDuPoint(props.element.cle, props.elements).length);
const nouveaux = inject(CLE_NOUVEAUX, null);
const etiquette = computed(() => nouveaux?.value.get(props.element.cle) ?? null);

/** Note de l'élément reconnu (cahier 1.3), relue dans la liste. */
const note = ref<string | null>(null);
watch(
  approuve,
  async (oui) => {
    note.value = null;
    if (!oui || lectureSeule.value || parReferentiel.value) return;
    const r = await commands.listerReconnus();
    if (r.status === "ok") note.value = r.data.find((x) => x.cle === props.element.cle)?.note ?? null;
  },
  { immediate: true },
);
const contestation = ref(false);
const peutContester = computed(() => !lectureSeule.value && contestable(props.element));
const emmener = computed(() => !lectureSeule.value && afficherEmmener(props.element, approuve.value));
const estExtension = computed(() => props.element.genre === "extensionChromium" || props.element.genre === "extensionFirefox");
const capacites = computed(() => phrasesCapacites(props.element));
/** Question posée : programme, extension, compte ou réglage. */
const formeAvis = computed(() => {
  const g = props.element.genre;
  if (estExtension.value) return "extension";
  if (g === "compteWindows") return "compte";
  return g === "reglageSysteme" || g === "reglagesNavigateur" || g === "raccourciNavigateur" ? "reglage" : "programme";
});
const savoirs = inject(CLE_A_SAVOIR, null);
const savoir = computed(() => savoirs?.value.has(props.element.cle) ?? false);
const entete = computed(() => [t(`genre.${props.element.genre}`), ou.value].filter(Boolean).join(" · "));
const motifs = computed(() => motifsAffiches(props.element));
const etapesMotifs = computed(() => motifs.value.flatMap((m) => m.etapes));
const ou = computed(() => localisation(props.element, props.elements));
const changements = computed(() => changementsDe(props.element.cle, props.ecart));
const proprietes = computed(() => attributsOrdonnes(props.element).map(([nom, v]) => ({ nom, texte: texteValeur(v, nom) })));

/** Valeurs techniques (chemins, identifiants, commandes) en police mono. */
const TECHNIQUES = new Set(["id", "chemin", "commande", "cible", "programme", "arguments", "cheminTache", "hotesDeclares", "hotesAccordes", "hotesOptionnels", "permissions", "permissionsOptionnelles", "version", "build", "urlMiseAJour", "dossier", "dossierProfil", "emplacements", "services", "nomService"]);

const copie = ref<string | null>(null);
async function copier(nom: string, texte: string) {
  try {
    await navigator.clipboard.writeText(texte);
    copie.value = nom;
    setTimeout(() => (copie.value = copie.value === nom ? null : copie.value), 1500);
  } catch {
    // Presse-papiers indisponible : rien à faire, la valeur reste sélectionnable.
  }
}
</script>

<template>
  <aside class="volet" :aria-labelledby="'titre-volet'" @keydown.esc.stop="emit('fermer')">
    <header class="tete">
      <div class="titres">
        <p class="cap">{{ entete }}</p>
        <h2 id="titre-volet">{{ element.libelle }}</h2>
        <div class="statut">
          <StatutVerdict :verdict="element.verdict" :cle="element.cle" />
          <span v-if="etiquette" :class="['tag', { neutre: etiquette === 'modifie' }]">{{ t(`tableau.${etiquette}`) }}</span>
        </div>
      </div>
      <button type="button" class="discret icone-seule" :aria-label="t('detail.fermer')" :title="t('detail.fermer')" @click="emit('fermer')">
        <Icone nom="fermer" />
      </button>
    </header>

    <div class="defile">
      <!-- 1. Pourquoi c'est signalé -->
      <section v-if="motifs.length > 0" class="bloc">
        <h3>{{ t(savoir ? "detail.aSavoir" : "detail.pourquoi") }}</h3>
        <div class="raison">
          <p v-for="(m, i) in motifs" :key="i">{{ m.texte }}</p>
        </div>
      </section>

      <!-- 2. Votre avis -->
      <section v-if="approuve && lectureSeule" class="bloc approuve" role="status">
        <p><Icone nom="ok" />{{ t("approbation.approuveSurLePoste") }}</p>
      </section>
      <section v-else-if="approuve && parReferentiel" class="bloc approuve" role="status">
        <p><Icone nom="ok" />{{ t("approbation.parReferentiel") }}</p>
      </section>
      <section v-else-if="approuve" class="bloc approuve">
        <h3>{{ t("approbation.actions") }}</h3>
        <p role="status"><Icone nom="ok" />{{ t(protection ? "approbation.enAttente" : "approbation.approuve") }}</p>
        <button type="button" :disabled="occupe" @click="emit('retirerApprobation', element.cle)">
          <Icone nom="annuler" />{{ t("approbation.retirer") }}
        </button>
        <ChampNote :cle="element.cle" :note="note" @enregistree="note = $event" />
      </section>
      <section v-else-if="reconnaissable && !lectureSeule" class="bloc" aria-labelledby="titre-question">
        <h3 id="titre-question">{{ t(`avis.question.${protection ? "protection" : formeAvis}`) }}</h3>
        <div v-if="protection" class="choix">
          <button type="button" :class="['option', { active: agir }]" :aria-expanded="agir" aria-controls="suite-volet" @click="montrerAction">
            <span class="titre-option"><Icone nom="bouclierOk" class="ok" />{{ t("avis.corriger") }}</span>
            <span class="cap">{{ t("avis.corrigerAide") }}</span>
          </button>
          <button type="button" class="option" :disabled="occupe" @click="emit('approuver', element.cle)">
            <span class="titre-option"><Icone nom="cloche" class="non" />{{ t("avis.plusTard") }}</span>
            <span class="cap">{{ t("avis.plusTardAide") }}</span>
          </button>
        </div>
        <div v-else-if="aConfirmer" class="confirmation" role="group" aria-labelledby="texte-confirmation" @keydown.esc.stop="abandonner">
          <p id="texte-confirmation">{{ t("avis.confirmer.texte") }}</p>
          <div class="boutons">
            <button ref="annuler" type="button" @click="abandonner">{{ t("avis.confirmer.annuler") }}</button>
            <button type="button" :disabled="occupe" @click="emit('approuver', element.cle)">{{ t("avis.confirmer.oui") }}</button>
          </div>
        </div>
        <div v-else class="choix">
          <button ref="boutonOui" type="button" class="option large" :disabled="occupe" @click="repondreOui">
            <span class="titre-option"><Icone nom="ok" class="ok" />{{ t(`avis.oui.${formeAvis}`) }}</span>
            <span class="cap">{{ t("avis.ouiAide") }}</span>
          </button>
          <button type="button" :class="['option', { active: agir }]" :aria-expanded="agir" aria-controls="suite-volet" @click="montrerAction">
            <span class="titre-option"><Icone nom="fermer" class="non" />{{ t("avis.non") }}</span>
            <span class="cap">{{ t("avis.nonAide") }}</span>
          </button>
          <button type="button" class="option" @click="export_ = true">
            <span class="titre-option"><Icone nom="verif" class="non" />{{ t("avis.nsp") }}</span>
            <span class="cap">{{ t("avis.nspAide") }}</span>
          </button>
        </div>
        <p v-if="nbProfils > 1" class="cap groupe">{{ t("avis.groupe", { n: nbProfils }) }}</p>
      </section>

      <!-- 3. Que faire -->
      <div v-if="montrerSuite" id="suite-volet" ref="suite">
        <section v-if="guide" id="guide-arnaque" class="bloc" aria-labelledby="titre-guide">
          <div class="guide">
            <h3 id="titre-guide"><Icone nom="retirer" :taille="20" />{{ t("guide.titre") }}</h3>
            <GuideFauxSupport :outils="[element]" />
          </div>
        </section>
        <BlocActions v-if="!lectureSeule && !estExtension" :element="element" :elements="elements" :occupe="occupe" @revue="emit('revue', $event)" />
        <section v-if="etapesMotifs.length > 0 && !estExtension && !guide" class="bloc">
          <h3>{{ t("detail.commentFaire") }}</h3>
          <ol class="etapes-numerotees">
            <li v-for="(etape, n) in etapesMotifs" :key="n">{{ etape }}</li>
          </ol>
        </section>
        <BlocRetrait v-if="estExtension && !lectureSeule" :element="element" :elements="elements" />
        <BlocEmmener v-if="emmener" :element="element" :occupe="occupe" />
        <BlocActions v-if="!lectureSeule && estExtension" :element="element" :elements="elements" :occupe="occupe" @revue="emit('revue', $event)" />
      </div>

      <!-- 4. Faits -->
      <section v-if="estExtension" class="bloc">
        <h3>{{ t("detail.peutFaire") }}</h3>
        <ul v-if="capacites.length > 0" class="capacites">
          <li v-for="(c, i) in capacites" :key="i" :class="{ large: c.large }">
            <Icone :nom="c.large ? 'verif' : 'info'" />
            <span>{{ c.texte }}</span>
          </li>
        </ul>
        <p v-else class="secondaire">{{ t("detail.aucuneCapacite") }}</p>
      </section>
      <section v-if="ecart" class="bloc">
        <h3>{{ t("detail.changements") }}</h3>
        <template v-if="changements.length > 0">
          <div v-for="(c, i) in changements" :key="i" class="changement">
            <p class="nature">{{ t(`ecart.nature.${c.nature}`) }}</p>
            <ul v-if="c.attributs.length > 0" class="diffs mono">
              <li v-for="d in c.attributs" :key="d.nom">{{ texteDiff(d) }}</li>
            </ul>
          </div>
        </template>
        <p v-else class="secondaire">{{ t("detail.aucunChangement") }}</p>
      </section>

      <!-- 5. Repliés -->
      <details class="bloc repli">
        <summary><Icone nom="chevronDroite" class="chevron" />{{ t("detail.proprietes") }}</summary>
        <dl class="proprietes">
          <div v-for="p in proprietes" :key="p.nom" class="propriete">
            <dt>{{ libelleAttribut(p.nom) }}</dt>
            <dd :class="{ mono: TECHNIQUES.has(p.nom) }">
              <span class="valeur">{{ p.texte }}</span>
              <button
                type="button"
                class="discret copier"
                :aria-label="`${t('detail.copier')} : ${libelleAttribut(p.nom)}`"
                :title="copie === p.nom ? t('detail.copie') : t('detail.copier')"
                @click="copier(p.nom, p.texte)"
              >
                <Icone :nom="copie === p.nom ? 'ok' : 'copier'" :taille="14" />
              </button>
            </dd>
          </div>
        </dl>
      </details>

      <button v-if="peutContester" type="button" class="lien signaler" @click="contestation = true">
        {{ t("contestation.lien") }}…
      </button>
      <DialogueContestation v-if="contestation" :cle="element.cle" @fermer="contestation = false" />
      <DialogueExport v-if="export_" @fermer="export_ = false" />
    </div>
  </aside>
</template>

<style scoped>
.volet {
  display: flex;
  flex-direction: column;
  min-height: 0;
  height: 100%;
  background: var(--surface);
  border-left: 1px solid var(--line);
}
.tete { display: flex; align-items: flex-start; gap: 8px; padding: 20px 16px 16px 24px; border-bottom: 1px solid var(--line); }
.titres { flex: 1; min-width: 0; display: grid; gap: 2px; }
.titres h2 { font-size: 20px; line-height: 28px; overflow-wrap: anywhere; }
.titres .cap { overflow-wrap: anywhere; }
.statut { display: flex; align-items: center; gap: 8px; margin-top: 6px; flex-wrap: wrap; }
.defile { overflow-y: auto; padding: 0 24px 24px; }
.raison { padding: 12px 16px; border-radius: var(--radius-card); background: var(--surface-2); border: 1px solid var(--line); display: grid; gap: 8px; }
.choix { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.option {
  display: grid;
  align-content: start;
  justify-items: start;
  gap: 4px;
  height: auto;
  padding: 12px;
  text-align: left;
  white-space: normal;
  border-radius: var(--radius-card);
  font-weight: 400;
}
.option.large { grid-column: 1 / -1; }
.groupe { margin-top: 8px; }
.confirmation { display: grid; gap: 12px; padding: 12px 16px; border: 1px solid var(--line); border-radius: var(--radius-card); background: var(--surface-2); }
.boutons { display: flex; flex-wrap: wrap; gap: 8px; }
.option.active { border: 2px solid var(--accent); padding: 11px; background: var(--accent-soft); }
.titre-option { display: flex; align-items: center; gap: 8px; font-weight: 600; }
.titre-option .ok { color: var(--ok); }
.titre-option .non { color: var(--text-2); }
.approuve { display: grid; gap: 10px; justify-items: start; }
.approuve p { display: flex; gap: 8px; align-items: flex-start; }
.approuve p .icone { margin-top: 2px; color: var(--ok); flex: none; }
.approuve :deep(.note) { width: 100%; }
.guide { display: grid; gap: 12px; padding: 16px; border-radius: var(--radius-card); background: var(--crit-soft); }
.guide h3 { display: flex; gap: 8px; align-items: flex-start; font-size: 14px; line-height: 20px; }
.guide h3 .icone { color: var(--crit); flex: none; }
.capacites { list-style: none; margin: 0; padding: 0; }
.capacites li { display: flex; gap: 8px; align-items: flex-start; padding: 4px 0; }
.capacites li .icone { margin-top: 2px; color: var(--text-3); }
.capacites li.large .icone { color: var(--warn); }
.nature { font-weight: 600; }
.diffs { list-style: none; margin: 4px 0 0; padding: 0; color: var(--text-2); overflow-wrap: anywhere; }
.proprietes { margin: 0 0 8px; }
.propriete { display: grid; grid-template-columns: 132px 1fr; gap: 12px; padding: 6px 0; border-top: 1px solid var(--line); }
dt { color: var(--text-2); font-size: 12px; line-height: 20px; }
dd { margin: 0; display: flex; align-items: flex-start; gap: 4px; min-width: 0; }
.valeur { flex: 1; min-width: 0; overflow-wrap: anywhere; user-select: text; }
.copier { min-height: 20px; height: 20px; width: 24px; padding: 0; justify-content: center; color: var(--text-2); opacity: 0; }
.propriete:hover .copier, .copier:focus-visible { opacity: 1; }
.signaler { margin-top: 24px; font-size: 13px; }
</style>
