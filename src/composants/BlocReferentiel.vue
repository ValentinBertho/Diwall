<script setup lang="ts">
// Cahier 3.4 : référentiel commun du dossier de rapports. Il ne s'applique
// sur ce poste qu'après une revue et une confirmation locale de son
// empreinte ; une modification du fichier le désactive. Il ne fait jamais
// passer en OK un élément « À retirer ».
import { computed, onMounted, ref } from "vue";
import { commands, type ReferentielLu, type ReferentielVue } from "../bindings";
import { dateHeure } from "../lib/format";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

const emit = defineEmits<{ change: [] }>();

const vue = ref<ReferentielVue | null>(null);
const erreur = ref<string | null>(null);
const occupe = ref(false);
/** Publication demandée : un second clic confirme le remplacement. */
const publier = ref(false);

const lu = computed<ReferentielLu | null>(() =>
  vue.value && (vue.value.type === "aConfirmer" || vue.value.type === "confirme") ? vue.value.lu : null,
);

async function charger() {
  const r = await commands.etatReferentiel();
  if (r.status === "ok") vue.value = r.data;
  else erreur.value = t(`erreur.${r.error.code}`);
}

async function agir(action: () => Promise<{ status: "ok"; data: ReferentielVue } | { status: "error"; error: { code: string } }>) {
  erreur.value = null;
  occupe.value = true;
  const r = await action();
  occupe.value = false;
  publier.value = false;
  if (r.status === "ok") {
    vue.value = r.data;
    emit("change");
  } else {
    erreur.value = t(`erreur.${r.error.code}`);
    await charger();
  }
}

const confirmer = () => lu.value && agir(() => commands.confirmerReferentiel(lu.value!.empreinte));
const ignorer = () => agir(() => commands.ignorerReferentiel());
const publierMaintenant = () => agir(() => commands.publierReferentiel());

onMounted(charger);
</script>

<template>
  <section class="card carte" aria-labelledby="titre-referentiel">
    <h2 id="titre-referentiel"><Icone nom="bouclierOk" :taille="20" />{{ t("referentiel.titre") }}</h2>
    <p class="petit secondaire">{{ t("referentiel.aide") }}</p>
    <p v-if="erreur" class="echec" role="alert">{{ erreur }}</p>

    <template v-if="vue">
      <p v-if="vue.type === 'absent'">{{ t("referentiel.absent") }}</p>
      <p v-else-if="vue.type === 'illisible'" class="echec">
        {{ vue.plusRecent ? t("referentiel.plusRecent") : t("referentiel.illisible") }}
      </p>
      <template v-else-if="lu">
        <p v-if="vue.type === 'confirme'" class="ok-texte"><Icone nom="ok" />{{ t("referentiel.confirme") }}</p>
        <p v-else-if="vue.type === 'aConfirmer' && vue.modifie" class="echec"><Icone nom="attention" />{{ t("referentiel.modifie") }}</p>
        <p v-else>{{ t("referentiel.aConfirmer") }}</p>
        <dl>
          <dt>{{ t("referentiel.creeLe") }}</dt>
          <dd>{{ dateHeure(lu.referentiel.creeLeUnixMs) }} · Diwall {{ lu.referentiel.application }}</dd>
          <dt>{{ t("referentiel.empreinte") }}</dt>
          <dd class="mono">{{ lu.empreinte.slice(0, 16) }}…</dd>
        </dl>
        <h3>{{ t("referentiel.outils", { n: lu.referentiel.accesDistanceAutorises.length }) }}</h3>
        <ul v-if="lu.referentiel.accesDistanceAutorises.length" class="liste">
          <li v-for="o in lu.referentiel.accesDistanceAutorises" :key="o" class="mono">{{ o }}</li>
        </ul>
        <h3>{{ t("referentiel.acceptes", { n: lu.referentiel.acceptes.length }) }}</h3>
        <ul v-if="lu.referentiel.acceptes.length" class="liste">
          <li v-for="a in lu.referentiel.acceptes" :key="a.cle">{{ a.libelle ?? a.cle }}</li>
        </ul>
        <p class="petit secondaire">{{ t("referentiel.garantie") }}</p>
      </template>

      <div class="boutons">
        <button v-if="vue.type === 'aConfirmer'" type="button" class="principal" :disabled="occupe" @click="confirmer">
          {{ t("referentiel.confirmer") }}
        </button>
        <button v-if="vue.type === 'confirme'" type="button" :disabled="occupe" @click="ignorer">{{ t("referentiel.ignorer") }}</button>
        <button v-if="!publier" type="button" :disabled="occupe" @click="publier = true">{{ t("referentiel.publier") }}…</button>
      </div>
      <div v-if="publier" class="publier" role="group" :aria-label="t('referentiel.publier')">
        <p>{{ t("referentiel.publierTexte") }}</p>
        <div class="boutons">
          <button type="button" class="principal" :disabled="occupe" @click="publierMaintenant">{{ t("referentiel.publierConfirmer") }}</button>
          <button type="button" :disabled="occupe" @click="publier = false">{{ t("referentiel.annuler") }}</button>
        </div>
      </div>
    </template>
  </section>
</template>

<style scoped>
.carte { padding: 20px; display: grid; gap: 10px; }
h2 { font-size: 16px; display: flex; align-items: center; gap: 10px; }
h2 .icone { color: var(--text-2); }
h3 { font-size: 13px; margin-top: 4px; }
dl { display: grid; grid-template-columns: max-content 1fr; gap: 2px 16px; margin: 0; }
dt { color: var(--texte-2); }
dd { margin: 0; }
.liste { margin: 0; padding-left: 18px; max-height: 160px; overflow: auto; }
.boutons { display: flex; gap: 8px; flex-wrap: wrap; }
.publier { border-top: 1px solid var(--bordure); padding-top: 8px; display: grid; gap: 8px; }
.echec { color: var(--critique); display: flex; gap: 6px; align-items: center; }
.ok-texte { display: flex; gap: 6px; align-items: center; }
.ok-texte .icone { color: var(--succes); }
</style>
