<script setup lang="ts">
// Vue d'ensemble : état général, une tuile par section, éléments à
// vérifier, résumé des changements, détails de l'analyse.
import { computed, inject, ref } from "vue";
import { CLE_LECTURE_SEULE } from "../lib/approbations";
import { CLE_RAPPEL } from "../lib/rappel";
import type { Element, ResultatAnalyse, Verdict } from "../bindings";
import { nouveautes } from "../lib/ecart";
import { dateCourte, duree } from "../lib/format";
import { t } from "../lib/i18n";
import { compteVerdicts, pointsAExaminer } from "../lib/rapport";
import type { IdVue, ResumeSection } from "../lib/sections";
import { colonnes } from "../lib/tableau";
import Icone from "../composants/icones/Icone.vue";
import type { NomIcone } from "../composants/icones/traces";
import BarreStatuts from "../composants/BarreStatuts.vue";
import StatutVerdict from "../composants/StatutVerdict.vue";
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
const ecartDate = computed(() => (ecart.value ? dateCourte(ecart.value.precedentUnixMs) : null));
const nbChangements = computed(() => (ecart.value ? nouveautes(ecart.value).length : 0));

/** État général : le plus grave l'emporte ; « inventaire » si rien n'est jugé. */
const etat = computed<{ classe: string; icone: NomIcone; titre: string; texte: string }>(() => {
  const c = compte.value;
  if (c.aRetirer > 0) return { classe: "critique", icone: "retirer", titre: t("apercu.etatRetirer", { n: c.aRetirer }), texte: t("apercu.sousTitreRetirer") };
  if (c.aVerifier > 0) return { classe: "attention", icone: "verif", titre: t("apercu.etatAttention", { n: c.aVerifier }), texte: t("apercu.sousTitreAttention") };
  if (c.ok > 0) return { classe: "succes", icone: "ok", titre: t("apercu.etatOk"), texte: t("apercu.sousTitreOk") };
  return { classe: "neutre", icone: "na", titre: t("apercu.etatNonEvalue"), texte: t("apercu.detailNonEvalue") };
});
const meta = computed(() =>
  t("apercu.meta", {
    date: dateCourte(props.resultat.rapport.debutUnixMs),
    duree: duree(props.resultat.rapport.dureeMs),
    elements: t("apercu.elements", { n: total.value }),
  }),
);

/** Rien à signaler : écran apaisé, qui dit qu'on peut fermer Diwall. */
const calme = computed(() => compte.value.aVerifier === 0 && compte.value.aRetirer === 0 && compte.value.ok > 0);
const rappel = inject(CLE_RAPPEL, null);

/** Statut résumé d'une section, pour sa pastille. */
function statutSection(s: ResumeSection): { verdict: Verdict; libelle: string } {
  if (s.aRetirer > 0) return { verdict: "aRetirer", libelle: String(s.attention) };
  if (s.attention > 0) return { verdict: "aVerifier", libelle: String(s.attention) };
  if (s.ok > 0) return { verdict: "ok", libelle: t("verdict.ok") };
  return { verdict: "nonEvalue", libelle: t("verdict.nonEvalue") };
}

const ICONES: Record<string, NomIcone> = { extensions: "extension", navigateurs: "navigateurs", raccourcis: "raccourcis", telechargements: "telechargements", demarrage: "demarrage", accesDistance: "accesDistance", logiciels: "logiciels", comptes: "comptes", reglages: "reglages", systeme: "systeme", autres: "autres" };
</script>

<template>
  <div v-if="calme" class="vue">
    <section class="calme">
      <span class="grand-rond" aria-hidden="true"><Icone nom="coche" :taille="32" :trait="2" /></span>
      <div class="texte-calme">
        <h1>{{ etat.titre }}</h1>
        <p>{{ nbChangements === 0 ? t("apercu.calmeSansChangement") : t("apercu.calme") }}</p>
        <p class="cap">{{ meta }}</p>
      </div>
      <button v-if="!lectureSeule" type="button" @click="dialogueExport = true"><Icone nom="document" />{{ t("exportRapport.bouton") }}</button>
    </section>

    <div class="tuiles">
      <button v-for="s in sections" :key="s.id" type="button" class="card tuile" @click="$emit('naviguer', s.id)">
        <span class="haut">
          <Icone :nom="ICONES[s.id] ?? 'autres'" :taille="20" class="ico" />
          <span class="titre-tuile">{{ t(`section.${s.id}`) }}</span>
          <Icone nom="chevronDroite" class="chevron" />
        </span>
        <span class="total chiffre">{{ t("apercu.elements", { n: s.total }) }}</span>
        <StatutVerdict v-if="s.ok > 0" verdict="ok" :libelle="t('apercu.aucunProbleme')" />
        <StatutVerdict v-else verdict="nonEvalue" :libelle="t('apercu.nonEvalues', { n: s.nonEvalue })" />
      </button>
    </div>

    <section v-if="rappel?.proposer.value" class="card revenir">
      <span class="rond-cloche" aria-hidden="true"><Icone nom="cloche" :taille="20" /></span>
      <div>
        <h2>{{ t("apercu.revenirTitre") }}</h2>
        <p>{{ t("apercu.revenirTexte") }}</p>
      </div>
      <button type="button" @click="rappel.ouvrir()">{{ t("apercu.revenirBouton") }}…</button>
    </section>

    <JournalAnalyse :modules="resultat.rapport.modules" :reputation="resultat.reputation" />
    <DialogueExport v-if="dialogueExport" @fermer="dialogueExport = false" />
  </div>

  <div v-else class="vue">
    <header :class="['tete', etat.classe]">
      <span class="pastille-etat" aria-hidden="true"><Icone :nom="etat.icone" :taille="24" /></span>
      <div>
        <h1>{{ etat.titre }}</h1>
        <p class="sous-titre">{{ etat.texte }}</p>
      </div>
    </header>

    <BarreStatuts :compte="compte" :meta="meta" />

    <div class="colonnes">
      <div class="principale">
        <section class="card carte">
          <div class="tete-carte">
            <h2>{{ t("apercu.aVerifierTitre") }}</h2>
            <span v-if="points.length > 0" class="compteur attention chiffre">{{ points.length }}</span>
            <span v-if="points.length > 0" class="cap aide">{{ t("apercu.cliquer") }}</span>
          </div>
          <TableauElements
            v-if="points.length > 0"
            :lignes="points"
            :colonnes="colonnes('apercu')"
            :elements="elements"
            :selection="selection"
            :libelle="t('apercu.aExaminer')"
            chevron
            @selectionner="$emit('selectionner', $event)"
          />
          <p v-else class="vide">
            <Icone nom="ok" :taille="20" class="ok" />{{ t("apercu.aucunAExaminer") }}
          </p>
        </section>

        <section class="card carte">
          <div class="tete-carte">
            <h2>{{ t("apercu.depuis") }}</h2>
            <span v-if="ecartDate" class="cap">{{ ecartDate }}</span>
            <button v-if="nbChangements > 0" type="button" class="lien aide" @click="$emit('naviguer', 'changements')">
              {{ t("apercu.voirChangements") }}
            </button>
          </div>
          <div class="interieur">
            <ResumeChangements
              :suivi="resultat.suivi"
              :elements="elements"
              :limite="5"
              :selection="selection"
              @selectionner="$emit('selectionner', $event)"
            />
          </div>
        </section>
      </div>

      <aside class="laterale">
        <section class="card">
          <h2 class="tete-carte">{{ t("apercu.parCategorie") }}</h2>
          <ul class="categories">
            <li v-for="s in sections" :key="s.id">
              <button type="button" class="categorie" @click="$emit('naviguer', s.id)">
                <span class="carre" aria-hidden="true"><Icone :nom="ICONES[s.id] ?? 'autres'" /></span>
                <span class="texte-categorie">
                  <span class="nom-categorie">{{ t(`section.${s.id}`) }}</span>
                  <span class="cap">{{ t("apercu.elements", { n: s.total }) }}</span>
                </span>
                <StatutVerdict v-bind="statutSection(s)" />
              </button>
            </li>
          </ul>
        </section>

        <section v-if="!lectureSeule" class="card proche">
          <h2><Icone nom="document" :taille="20" />{{ t("apercu.procheTitre") }}</h2>
          <p>{{ t("apercu.procheTexte") }}</p>
          <button type="button" @click="dialogueExport = true"><Icone nom="document" />{{ t("exportRapport.bouton") }}</button>
        </section>
      </aside>
    </div>

    <JournalAnalyse :modules="resultat.rapport.modules" :reputation="resultat.reputation" />
    <DialogueExport v-if="dialogueExport" @fermer="dialogueExport = false" />
  </div>
</template>

<style scoped>
.vue { display: grid; gap: 24px; container-type: inline-size; }
.tete { display: flex; gap: 16px; align-items: flex-start; }
.pastille-etat {
  flex: none;
  width: 48px;
  height: 48px;
  border-radius: 50%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  background: var(--neutral-soft);
  color: var(--neutral);
}
.tete.attention .pastille-etat { background: var(--warn-soft); color: var(--warn); }
.tete.critique .pastille-etat { background: var(--crit-soft); color: var(--crit); }
.tete.succes .pastille-etat { background: var(--ok-soft); color: var(--ok); }
.tete h1 { font-size: 28px; line-height: 36px; margin-bottom: 4px; }
.sous-titre { color: var(--text-2); font-size: 15px; line-height: 22px; max-width: 720px; }
.colonnes { display: grid; grid-template-columns: minmax(0, 1fr) 300px; gap: 24px; align-items: start; }
.principale, .laterale { display: grid; gap: 24px; min-width: 0; }
.carte { overflow: hidden; }
.tete-carte {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 54px;
  padding: 12px 20px;
  font-size: 16px;
}
.carte .tete-carte, .laterale .tete-carte { border-bottom: 1px solid var(--line); }
.aide { margin-left: auto; }
.carte :deep(.tableau) { border: 0; border-radius: 0; }
.interieur { padding: 0; }
.interieur :deep(.surface) { border: 0; border-radius: 0; }
.vide { display: flex; align-items: center; gap: 10px; padding: 16px 20px; color: var(--text-2); }
.vide .ok { color: var(--ok); }
.categories { list-style: none; margin: 0; padding: 0; }
.categories li + li { border-top: 1px solid var(--line); }
.categorie {
  width: 100%;
  min-height: 64px;
  padding: 12px 16px;
  border: 0;
  border-radius: 0;
  background: transparent;
  gap: 12px;
  text-align: left;
  font-weight: 400;
}
.categories li:last-child .categorie { border-radius: 0 0 var(--radius-card) var(--radius-card); }
.carre {
  flex: none;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  background: var(--accent-soft);
  color: var(--accent);
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.texte-categorie { flex: 1; display: grid; min-width: 0; }
.nom-categorie { font-weight: 600; }
.proche { padding: 20px; display: grid; gap: 12px; justify-items: start; }
.proche h2 { display: flex; align-items: center; gap: 10px; font-size: 16px; }
.proche h2 .icone { color: var(--text-2); }
.proche p { color: var(--text-2); }
.calme { display: flex; align-items: center; gap: 24px; padding: 28px; border-radius: 12px; background: var(--ok-soft); }
.grand-rond { flex: none; width: 64px; height: 64px; border-radius: 50%; background: var(--surface); color: var(--ok); display: inline-flex; align-items: center; justify-content: center; }
.texte-calme { flex: 1; display: grid; gap: 4px; }
.texte-calme h1 { font-size: 28px; line-height: 36px; }
.texte-calme p:not(.cap) { color: var(--text-2); font-size: 15px; line-height: 22px; }
.tuiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(200px, 1fr)); gap: 16px; }
.tuile { display: grid; gap: 8px; justify-items: start; height: auto; padding: 16px; text-align: left; white-space: normal; font-weight: 400; }
.tuile:hover:not(:disabled) { background: var(--hover); }
.haut { display: flex; align-items: center; gap: 10px; width: 100%; }
.ico { color: var(--accent); }
.titre-tuile { font-weight: 600; flex: 1; }
.chevron { color: var(--text-3); }
.total { font-family: var(--font-display); font-size: 24px; line-height: 32px; font-weight: 600; }
.revenir { display: flex; align-items: center; gap: 16px; padding: 20px; }
.revenir > div { flex: 1; }
.revenir h2 { font-size: 15px; line-height: 22px; }
.revenir p { color: var(--text-2); }
.rond-cloche { flex: none; width: 40px; height: 40px; border-radius: 50%; background: var(--accent-soft); color: var(--accent); display: inline-flex; align-items: center; justify-content: center; }
/* Volet ouvert ou fenêtre étroite : la colonne latérale passe dessous. */
@container (max-width: 900px) {
  .colonnes { grid-template-columns: minmax(0, 1fr); }
}
</style>
