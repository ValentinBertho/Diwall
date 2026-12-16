<script setup lang="ts">
// Vue d'ensemble : état général, une tuile par section, éléments à
// vérifier, résumé des changements, détails de l'analyse.
import { computed, inject, ref } from "vue";
import { CLE_LECTURE_SEULE } from "../lib/approbations";
import type { Element, ResultatAnalyse } from "../bindings";
import { nouveautes } from "../lib/ecart";
import { dateCourte, duree } from "../lib/format";
import { t } from "../lib/i18n";
import { compteVerdicts, pointsAExaminer } from "../lib/rapport";
import type { IdVue, ResumeSection } from "../lib/sections";
import { colonnes } from "../lib/tableau";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";
import DialogueExport from "../composants/DialogueExport.vue";
import JournalAnalyse from "../composants/JournalAnalyse.vue";
import ResumeChangements from "../composants/ResumeChangements.vue";
import TableauElements from "../composants/TableauElements.vue";

const props = defineProps<{
  resultat: ResultatAnalyse;
  elements: Element[];
  sections: ResumeSection[];
  selection: string | null;
}>();
defineEmits<{ naviguer: [vue: IdVue]; selectionner: [e: Element] }>();

const dialogueExport = ref(false);
/** Rapport ouvert (3.2) : il s'exporte déjà, c'est un fichier. */
const lectureSeuleRef = inject(CLE_LECTURE_SEULE, null);
const lectureSeule = computed(() => lectureSeuleRef?.value ?? false);
const compte = computed(() => compteVerdicts(props.elements));
const total = computed(() => compte.value.ok + compte.value.aVerifier + compte.value.aRetirer + compte.value.nonEvalue);
const points = computed(() => pointsAExaminer(props.elements));
const ecart = computed(() => (props.resultat.suivi.type === "ecart" ? props.resultat.suivi.ecart : null));
const nbChangements = computed(() => (ecart.value ? nouveautes(ecart.value).length : 0));

/** État général : le plus grave l'emporte ; « inventaire » si rien n'est jugé. */
const etat = computed<{ classe: string; icone: NomIcone; titre: string }>(() => {
  const c = compte.value;
  if (c.aRetirer > 0) return { classe: "critique", icone: "bouclierAlerte", titre: t("apercu.etatRetirer", { n: c.aRetirer }) };
  if (c.aVerifier > 0) return { classe: "attention", icone: "bouclierAlerte", titre: t("apercu.etatAttention", { n: c.aVerifier }) };
  if (c.ok > 0) return { classe: "succes", icone: "bouclierOk", titre: t("apercu.etatOk") };
  return { classe: "neutre", icone: "bouclier", titre: t("apercu.etatNonEvalue") };
});

const ICONES: Record<string, NomIcone> = { extensions: "extension", navigateurs: "navigateurs", raccourcis: "raccourcis", telechargements: "telechargements", demarrage: "demarrage", accesDistance: "accesDistance", logiciels: "logiciels", comptes: "comptes", reglages: "reglages", systeme: "systeme", autres: "autres" };
</script>

<template>
  <div class="vue">
    <section :class="['bandeau', 'surface', etat.classe]">
      <Icone :nom="etat.icone" :taille="32" class="bouclier" />
      <div>
        <h1>{{ etat.titre }}</h1>
        <p class="secondaire">
          {{
            t("apercu.detail", {
              date: dateCourte(resultat.rapport.debutUnixMs),
              duree: duree(resultat.rapport.dureeMs),
              elements: t("apercu.elements", { n: total }),
            })
          }}
        </p>
        <p v-if="etat.classe === 'neutre'" class="secondaire">{{ t("apercu.detailNonEvalue") }}</p>
      </div>
      <button v-if="!lectureSeule" type="button" class="exporter" @click="dialogueExport = true"><Icone nom="document" />{{ t("exportRapport.bouton") }}</button>
    </section>

    <div class="tuiles">
      <button v-for="s in sections" :key="s.id" type="button" class="tuile surface" @click="$emit('naviguer', s.id)">
        <span class="haut">
          <Icone :nom="ICONES[s.id] ?? 'autres'" :taille="20" class="ico" />
          <span class="titre">{{ t(`section.${s.id}`) }}</span>
          <Icone nom="chevronDroite" class="chevron" />
        </span>
        <span class="total chiffre">{{ t("apercu.elements", { n: s.total }) }}</span>
        <span v-if="s.attention > 0" :class="['etat', s.aRetirer > 0 ? 'statut-aRetirer' : 'statut-aVerifier']">
          <Icone :nom="s.aRetirer > 0 ? 'erreur' : 'attention'" />{{ t("apercu.aVerifier", { n: s.attention }) }}
        </span>
        <span v-else-if="s.ok > 0" class="etat statut-ok"><Icone nom="ok" />{{ t("apercu.aucunProbleme") }}</span>
        <span v-else class="etat statut-nonEvalue"><Icone nom="neutre" />{{ t("apercu.nonEvalues", { n: s.nonEvalue }) }}</span>
      </button>
    </div>

    <section class="bloc">
      <h2>{{ t("apercu.aExaminer") }}</h2>
      <TableauElements
        v-if="points.length > 0"
        :lignes="points"
        :colonnes="colonnes('apercu')"
        :elements="elements"
        :selection="selection"
        :libelle="t('apercu.aExaminer')"
        @selectionner="$emit('selectionner', $event)"
      />
      <p v-else class="vide surface secondaire">
        <Icone nom="ok" class="statut-ok" />{{ t("apercu.aucunAExaminer") }}
      </p>
    </section>

    <section class="bloc">
      <div class="titre-bloc">
        <h2>{{ t("apercu.changements") }}</h2>
        <button v-if="nbChangements > 0" type="button" class="lien" @click="$emit('naviguer', 'changements')">
          {{ t("apercu.voirChangements") }}
        </button>
      </div>
      <ResumeChangements
        :suivi="resultat.suivi"
        :elements="elements"
        :limite="5"
        :selection="selection"
        @selectionner="$emit('selectionner', $event)"
      />
    </section>

    <section class="bloc">
      <JournalAnalyse :modules="resultat.rapport.modules" :reputation="resultat.reputation" />
    </section>
    <DialogueExport v-if="dialogueExport" @fermer="dialogueExport = false" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 24px; }
.bandeau { display: flex; gap: 16px; align-items: flex-start; padding: 20px; }
.bouclier { margin-top: 2px; }
.bandeau.attention .bouclier { color: var(--attention); }
.bandeau.critique .bouclier { color: var(--critique); }
.bandeau.succes .bouclier { color: var(--succes); }
.bandeau.neutre .bouclier { color: var(--texte-3); }
.bandeau h1 { margin-bottom: 2px; }
.bandeau .exporter { margin-left: auto; flex-shrink: 0; }
.tuiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 8px; }
.tuile {
  display: grid;
  gap: 4px;
  align-items: start;
  justify-items: start;
  height: auto;
  padding: 14px 16px;
  text-align: left;
}
.tuile:hover:not(:disabled) { background: var(--survol); }
.haut { display: flex; align-items: center; gap: 10px; width: 100%; margin-bottom: 6px; }
.ico { color: var(--accent); }
.titre { font-weight: 600; flex: 1; }
.chevron { color: var(--texte-3); }
.total { font-size: 20px; line-height: 28px; font-family: var(--police-titre); font-weight: 600; }
.etat { display: inline-flex; align-items: center; gap: 6px; font-size: 12px; }
.statut-ok, .statut-nonEvalue { color: var(--texte-2); }
.statut-ok :deep(.icone) { color: var(--succes); }
.bloc h2 { margin-bottom: 8px; }
.titre-bloc { display: flex; align-items: baseline; justify-content: space-between; }
.vide { display: flex; align-items: center; gap: 8px; padding: 12px 16px; }
</style>
