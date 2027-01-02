<script setup lang="ts">
// Bilan, dans l'ordre où on le lit : la conclusion en une phrase, trois
// priorités au plus, ce qui a changé, demander à un proche, puis le reste
// replié. L'inventaire complet est dans « Détail de l'analyse ».
import { computed, inject, ref } from "vue";
import type { Element, ResultatAnalyse } from "../bindings";
import { CLE_APPROUVES, CLE_LECTURE_SEULE } from "../lib/approbations";
import { aSavoir, conclusion, grouper, lanceNonEvalue, nonLus, pointsDuBilan, serviceOpaque, type Ton } from "../lib/bilan";
import { nouveautes, phraseChangements } from "../lib/ecart";
import { dateCourte } from "../lib/format";
import { t } from "../lib/i18n";
import { CLE_RAPPEL } from "../lib/rappel";
import { compteVerdicts } from "../lib/rapport";
import type { IdVue } from "../lib/sections";
import AjoutsRecents from "../composants/AjoutsRecents.vue";
import DialogueExport from "../composants/DialogueExport.vue";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";
import ListePoints from "../composants/ListePoints.vue";
import ResumeChangements from "../composants/ResumeChangements.vue";

const PRIORITES = 3;
/** Au-delà, la suite est dans le détail de l'analyse. */
const NOMS_MAX = 5;

const props = defineProps<{ resultat: ResultatAnalyse; elements: Element[]; selection: string | null }>();
defineEmits<{ naviguer: [vue: IdVue]; selectionner: [e: Element] }>();

const dialogueExport = ref(false);
/** Rapport ouvert (3.2) : il s'exporte déjà, c'est un fichier. */
const lectureSeuleRef = inject(CLE_LECTURE_SEULE, null);
const lectureSeule = computed(() => lectureSeuleRef?.value ?? false);
const approuves = inject(CLE_APPROUVES, null);
const rappel = inject(CLE_RAPPEL, null);

const points = computed(() => pointsDuBilan(props.elements));
const savoir = computed(() => {
  const reconnus = approuves?.value ?? new Set<string>();
  return grouper(props.elements.filter((e) => aSavoir(e, reconnus)));
});
const nonLu = computed(() => nonLus(props.resultat.rapport));
const partiels = computed(() => nonLu.value.partiels.map((m) => t(`module.${m}`)));
const reserves = computed(() =>
  nonLu.value.reserves.map((r) => t(`apercu.reserve.${r.quoi}`, { nom: r.module ? t(`module.${r.module}`) : "" })).join(". "),
);
const nonJuges = computed(() => props.elements.filter(lanceNonEvalue));
const nomsNonJuges = computed(() => {
  const noms = nonJuges.value.map((e) => e.libelle);
  const reste = noms.length - NOMS_MAX;
  return reste > 0 ? t("apercu.nomsEtAutres", { noms: noms.slice(0, NOMS_MAX).join(", "), n: reste }) : noms.join(", ");
});
const manques = computed(() => {
  const n = nonLu.value;
  return [...n.modules.map((m) => t(`module.${m}`)), ...n.protections.map((e) => e.libelle)];
});
const bilan = computed(() => conclusion(points.value, manques.value.length + partiels.value.length > 0 || props.elements.some(serviceOpaque)));
const ALLURE: Record<Ton, { classe: string; icone: NomIcone }> = {
  calme: { classe: "succes", icone: "coche" },
  incomplet: { classe: "neutre", icone: "info" },
  sansUrgence: { classe: "attention", icone: "verif" },
  maintenant: { classe: "critique", icone: "retirer" },
};
const sousTitre = computed(() => {
  const b = bilan.value;
  if (b.ton === "incomplet") return "";
  const phrase = t(`apercu.sousConclusion.${b.ton}`);
  return b.autres > 0 ? `${phrase} (${t("apercu.autres", { n: b.autres })})` : phrase;
});
const meta = computed(() => {
  const c = compteVerdicts(props.elements);
  return t("apercu.meta", {
    date: dateCourte(props.resultat.rapport.debutUnixMs),
    elements: t("apercu.elements", { n: c.ok + c.aVerifier + c.aRetirer + c.nonEvalue }),
  });
});
const ecart = computed(() => (props.resultat.suivi.type === "ecart" ? props.resultat.suivi.ecart : null));
const nbChangements = computed(() => (ecart.value ? nouveautes(ecart.value).length : 0));
</script>

<template>
  <div class="vue">
    <header :class="['tete', ALLURE[bilan.ton].classe]">
      <span class="pastille-etat" aria-hidden="true"><Icone :nom="ALLURE[bilan.ton].icone" :taille="24" /></span>
      <div>
        <h1>{{ t(`apercu.conclusion.${bilan.ton}`, { n: bilan.n }) }}</h1>
        <p v-if="sousTitre" class="sous-titre">{{ sousTitre }}</p>
        <p v-if="manques.length > 0" class="sous-titre">{{ t("apercu.nonLu", { n: manques.length, noms: manques.join(", ") }) }}</p>
        <p v-if="partiels.length > 0" class="sous-titre">
          {{ t("apercu.luEnPartie", { n: partiels.length, noms: partiels.join(", ") }) }}
          <button type="button" class="lien" @click="$emit('naviguer', 'detail')">{{ t("apercu.voirLu") }}</button>
        </p>
        <p v-if="reserves" class="sous-titre">{{ reserves }}</p>
        <p v-if="nonJuges.length > 0" class="sous-titre">
          {{ t("apercu.lancesNonEvalues", { n: nonJuges.length, noms: nomsNonJuges }) }}
          <button type="button" class="lien" @click="$emit('naviguer', 'detail')">{{ t("apercu.voirNonEvalues") }}</button>
        </p>
        <p class="cap">{{ meta }}</p>
      </div>
    </header>

    <section v-if="points.length > 0" class="card carte" aria-labelledby="titre-priorites">
      <h2 id="titre-priorites" class="tete-carte">{{ t("apercu.aFaire") }}</h2>
      <ListePoints
        class="priorites"
        :points="points.slice(0, PRIORITES)"
        :elements="elements"
        :selection="selection"
        :libelle="t('apercu.aFaire')"
        @selectionner="$emit('selectionner', $event)"
      />
      <details v-if="points.length > PRIORITES" class="suite">
        <summary><Icone nom="chevronDroite" class="chevron" />{{ t("apercu.voirAutres", { n: points.length - PRIORITES }) }}</summary>
        <ListePoints
          :points="points.slice(PRIORITES)"
          :elements="elements"
          :selection="selection"
          :libelle="t('apercu.voirAutres', { n: points.length - PRIORITES })"
          @selectionner="$emit('selectionner', $event)"
        />
      </details>
    </section>

    <section class="card carte" aria-labelledby="titre-changements">
      <div class="tete-carte">
        <h2 id="titre-changements">{{ t("apercu.changements") }}</h2>
        <button type="button" class="lien droite" @click="$emit('naviguer', 'changements')">{{ t("apercu.voirChangements") }}</button>
      </div>
      <template v-if="ecart">
        <p class="phrase">{{ phraseChangements(ecart) }}</p>
        <ResumeChangements
          v-if="nbChangements > 0"
          :suivi="resultat.suivi"
          :elements="elements"
          :limite="3"
          :selection="selection"
          @selectionner="$emit('selectionner', $event)"
        />
      </template>
      <AjoutsRecents
        v-else
        :elements="elements"
        :analyse-ms="resultat.rapport.debutUnixMs"
        :limite="3"
        :selection="selection"
        @selectionner="$emit('selectionner', $event)"
      />
    </section>

    <section v-if="!lectureSeule" class="card proche">
      <Icone nom="document" :taille="24" />
      <div>
        <h2>{{ t("apercu.procheTitre") }}</h2>
        <p>{{ t("apercu.procheTexte") }}</p>
      </div>
      <button type="button" @click="dialogueExport = true">{{ t("apercu.procheBouton") }}</button>
    </section>

    <section v-if="points.length === 0 && rappel?.proposer.value" class="card proche">
      <Icone nom="cloche" :taille="24" />
      <div>
        <h2>{{ t("apercu.revenirTitre") }}</h2>
        <p>{{ t("apercu.revenirTexte") }}</p>
      </div>
      <button type="button" @click="rappel.ouvrir()">{{ t("apercu.revenirBouton") }}…</button>
    </section>

    <details v-if="savoir.length > 0" class="card carte suite savoir">
      <summary>
        <Icone nom="chevronDroite" class="chevron" />
        <h2>{{ t("apercu.aSavoir") }}</h2>
        <span class="compteur neutre chiffre">{{ savoir.length }}</span>
        <span class="cap droite">{{ t("apercu.aSavoirAide") }}</span>
      </summary>
      <ListePoints :points="savoir" :elements="elements" :selection="selection" :libelle="t('apercu.aSavoir')" savoir @selectionner="$emit('selectionner', $event)" />
    </details>

    <button type="button" class="lien tout" @click="$emit('naviguer', 'detail')">{{ t("apercu.reste") }}</button>
    <DialogueExport v-if="dialogueExport" @fermer="dialogueExport = false" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 20px; max-width: 960px; }
.tete { display: flex; gap: 16px; align-items: flex-start; padding: 20px; border-radius: 12px; background: var(--neutral-soft); }
.tete.succes { background: var(--ok-soft); }
.tete.attention { background: var(--warn-soft); }
.tete.critique { background: var(--crit-soft); }
.pastille-etat {
  flex: none;
  width: 48px;
  height: 48px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--surface);
  color: var(--neutral);
}
.succes .pastille-etat { color: var(--ok); }
.attention .pastille-etat { color: var(--warn); }
.critique .pastille-etat { color: var(--crit); }
.tete > div { display: grid; gap: 4px; }
.tete h1 { font-size: 26px; line-height: 34px; }
.sous-titre { font-size: 15px; line-height: 22px; }
.carte { overflow: hidden; }
.tete-carte { display: flex; align-items: center; gap: 8px; min-height: 46px; padding: 8px 20px; border-bottom: 1px solid var(--line); }
h2 { font-size: 16px; }
.droite { margin-left: auto; }
.carte :deep(.surface) { border: 0; border-radius: 0; }
.phrase { padding: 12px 20px; font-weight: 600; }
.phrase + * { border-top: 1px solid var(--line); }
.suite summary { display: flex; align-items: center; gap: 8px; min-height: 44px; padding: 0 20px; cursor: pointer; list-style: none; }
.suite summary::-webkit-details-marker { display: none; }
.suite[open] > summary { border-bottom: 1px solid var(--line); }
.suite[open] > summary .chevron { transform: rotate(90deg); }
.priorites + .suite { border-top: 1px solid var(--line); }
.proche { display: flex; align-items: center; gap: 16px; padding: 16px 20px; }
.proche > div { flex: 1; }
.proche > .icone { flex: none; color: var(--accent); }
.proche p { color: var(--text-2); }
.proche button { flex: none; }
.tout { justify-self: start; }
</style>
