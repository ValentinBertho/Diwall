<script setup lang="ts">
// Volet de détail (maître/détail) : raison du statut et étapes,
// autorisations en clair, propriétés copiables, changements depuis la
// dernière analyse, et « Je reconnais cet élément » (VIG-53) avec, pour un
// outil d'accès à distance, le guide « arnaque au faux support » (VIG-31),
// et « Signaler une erreur » sur un verdict issu d'une règle ou de la base
// (VIG-63). Actions sur le système (VIG-23, VIG-15) : voir BlocActions.
// Non modal : Échap le ferme, le parent rend le focus.
import { computed, inject, ref, watch } from "vue";
import { commands, type Ecart, type Element, type Revue } from "../bindings";
import { CLE_APPROUVES, CLE_LECTURE_SEULE, CLE_REFERENTIEL } from "../lib/approbations";
import { contestable } from "../lib/contestation";
import { changementsDe, texteDiff } from "../lib/ecart";
import { attributsOrdonnes, libelleAttribut, motifsAffiches, texteValeur } from "../lib/elements";
import { t } from "../lib/i18n";
import { phrasesCapacites } from "../lib/permissions";
import { afficherEmmener } from "../lib/emmener";
import { localisation } from "../lib/rapport";
import Icone from "./icones/Icone.vue";
import BlocActions from "./BlocActions.vue";
import BlocEmmener from "./BlocEmmener.vue";
import BlocRetrait from "./BlocRetrait.vue";
import ChampNote from "./ChampNote.vue";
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
const guide = ref(false);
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
const ETAPES_GUIDE = [1, 2, 3, 4, 5, 6];

async function ouvrirCybermalveillance() {
  // Seule ouverture réseau de Diwall, à la demande ; l'URL est fixée en Rust.
  await commands.ouvrirLien("cybermalveillance");
}

const emmener = computed(() => !lectureSeule.value && afficherEmmener(props.element, approuve.value));
const estExtension = computed(() => props.element.genre === "extensionChromium" || props.element.genre === "extensionFirefox");
const capacites = computed(() => phrasesCapacites(props.element));
const motifs = computed(() => motifsAffiches(props.element));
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
        <p class="genre petit secondaire">{{ t(`genre.${element.genre}`) }}</p>
        <h2 id="titre-volet">{{ element.libelle }}</h2>
        <p v-if="ou" class="petit secondaire">{{ ou }}</p>
      </div>
      <button type="button" class="discret fermer" :aria-label="t('detail.fermer')" :title="t('detail.fermer')" @click="emit('fermer')">
        <Icone nom="fermer" />
      </button>
    </header>

    <div class="defile">
      <div class="statut">
        <StatutVerdict :verdict="element.verdict" :cle="element.cle" />
      </div>

      <section v-if="motifs.length > 0" :class="['bloc', 'raison', `raison-${element.verdict}`]">
        <h3>{{ t("detail.pourquoi") }}</h3>
        <div v-for="(m, i) in motifs" :key="i" class="motif">
          <p>{{ m.texte }}</p>
          <ol v-if="m.etapes.length > 0">
            <li v-for="(etape, n) in m.etapes" :key="n">{{ etape }}</li>
          </ol>
        </div>
        <button v-if="peutContester" type="button" class="discret signaler petit" @click="contestation = true">
          <Icone nom="externe" />{{ t("contestation.lien") }}…
        </button>
      </section>
      <DialogueContestation v-if="contestation" :cle="element.cle" @fermer="contestation = false" />

      <section v-if="approuve && lectureSeule" class="bloc approuve" role="status">
        <p><Icone nom="ok" />{{ t("approbation.approuveSurLePoste") }}</p>
      </section>
      <section v-else-if="approuve && parReferentiel" class="bloc approuve" role="status">
        <p><Icone nom="ok" />{{ t("approbation.parReferentiel") }}</p>
      </section>
      <section v-else-if="approuve" class="bloc approuve" role="status">
        <p><Icone nom="ok" />{{ t("approbation.approuve") }}</p>
        <button type="button" :disabled="occupe" @click="emit('retirerApprobation', element.cle)">{{ t("approbation.retirer") }}</button>
        <ChampNote :cle="element.cle" :note="note" @enregistree="note = $event" />
      </section>
      <section v-else-if="reconnaissable && !lectureSeule" class="bloc">
        <h3>{{ t("approbation.actions") }}</h3>
        <div class="actions">
          <template v-if="accesDistance">
            <button type="button" :disabled="occupe" @click="emit('approuver', element.cle)">
              <Icone nom="ok" />{{ t("approbation.utilise") }}
            </button>
            <button type="button" :aria-expanded="guide" aria-controls="guide-arnaque" @click="guide = !guide">
              <Icone nom="attention" />{{ t("approbation.inconnu") }}
            </button>
          </template>
          <button v-else type="button" :disabled="occupe" @click="emit('approuver', element.cle)">
            <Icone nom="ok" />{{ t("approbation.reconnaitre") }}
          </button>
        </div>
      </section>

      <section v-if="guide && accesDistance && !approuve" id="guide-arnaque" class="bloc guide" aria-labelledby="titre-guide">
        <h3 id="titre-guide">{{ t("guide.titre") }}</h3>
        <p>{{ t("guide.intro") }}</p>
        <ol>
          <li v-for="n in ETAPES_GUIDE" :key="n">{{ t(`guide.etape${n}`) }}</li>
        </ol>
        <button type="button" class="principal" @click="ouvrirCybermalveillance">
          <Icone nom="lien" />{{ t("guide.lien") }}
        </button>
        <p class="petit secondaire">{{ t("guide.lienNote") }}</p>
      </section>

      <section v-if="estExtension" class="bloc">
        <h3>{{ t("detail.peutFaire") }}</h3>
        <ul v-if="capacites.length > 0" class="capacites">
          <li v-for="(c, i) in capacites" :key="i" :class="{ large: c.large }">
            <Icone :nom="c.large ? 'attention' : 'info'" />
            <span>{{ c.texte }}</span>
          </li>
        </ul>
        <p v-else class="secondaire">{{ t("detail.aucuneCapacite") }}</p>
      </section>

      <BlocEmmener v-if="emmener && !estExtension" :element="element" :occupe="occupe" />
      <BlocActions v-if="!estExtension && !lectureSeule" :element="element" :elements="elements" :occupe="occupe" @revue="emit('revue', $event)" />

      <BlocRetrait v-if="estExtension && !lectureSeule" :element="element" :elements="elements" />
      <BlocEmmener v-if="emmener && estExtension" :element="element" :occupe="occupe" />
      <BlocActions v-if="estExtension && !lectureSeule" :element="element" :elements="elements" :occupe="occupe" @revue="emit('revue', $event)" />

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

      <section class="bloc">
        <h3>{{ t("detail.proprietes") }}</h3>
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
      </section>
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
  border-left: 1px solid var(--bordure);
}
.tete { display: flex; align-items: flex-start; gap: 8px; padding: 16px 16px 12px 20px; border-bottom: 1px solid var(--bordure); }
.titres { flex: 1; min-width: 0; }
.titres h2 { font-size: 20px; line-height: 28px; overflow-wrap: anywhere; }
.titres p { overflow-wrap: anywhere; }
.genre { margin-bottom: 2px; }
.fermer { width: 32px; padding: 0; justify-content: center; }
.defile { overflow-y: auto; padding: 12px 20px 24px; }
.statut { padding: 4px 0 4px; }
.bloc { padding-top: 16px; }
.bloc h3 { font-size: 12px; line-height: 16px; color: var(--texte-2); margin-bottom: 8px; }
.raison {
  margin-top: 12px;
  padding: 10px 12px 12px 14px;
  border-radius: var(--rayon);
  border: 1px solid var(--bordure);
  background: var(--surface-2);
}
/* Un simple filet de couleur à gauche, comme les InfoBar de Windows 11 :
   l'explication reste lisible sans transformer le volet en alerte. */
.raison-aVerifier { border-left: 3px solid var(--attention); }
.raison-aRetirer { border-left: 3px solid var(--critique); }
.raison h3 { color: var(--texte); }
.motif + .motif { margin-top: 10px; }
.motif ol { margin: 8px 0 0; padding-left: 18px; color: var(--texte-2); }
.motif li + li { margin-top: 4px; }
.actions { display: flex; flex-wrap: wrap; gap: 8px; }
.actions button, .guide button, .approuve button { gap: 8px; }
.approuve p { display: flex; gap: 8px; align-items: flex-start; margin-bottom: 8px; }
.approuve p .icone { margin-top: 2px; color: var(--succes); flex: none; }
.guide {
  margin-top: 16px;
  padding: 12px 14px 14px;
  border: 1px solid var(--bordure);
  border-left: 3px solid var(--critique);
  border-radius: var(--rayon);
  background: var(--surface-2);
}
.guide h3 { color: var(--texte); font-size: 14px; line-height: 20px; }
.guide ol { margin: 8px 0 12px; padding-left: 18px; }
.guide li + li { margin-top: 6px; }
.guide .petit { margin-top: 6px; }
.capacites { list-style: none; margin: 0; padding: 0; }
.capacites li { display: flex; gap: 8px; align-items: flex-start; padding: 4px 0; }
.capacites li .icone { margin-top: 2px; color: var(--texte-3); }
.capacites li.large .icone { color: var(--attention); }
.nature { font-weight: 600; }
.diffs { list-style: none; margin: 4px 0 0; padding: 0; font-size: 12px; color: var(--texte-2); overflow-wrap: anywhere; }
.proprietes { margin: 0; border-top: 1px solid var(--bordure); }
.propriete { display: grid; grid-template-columns: 132px 1fr; gap: 12px; padding: 6px 0; border-bottom: 1px solid var(--bordure); }
dt { color: var(--texte-2); font-size: 12px; line-height: 20px; }
dd { margin: 0; display: flex; align-items: flex-start; gap: 4px; min-width: 0; }
dd.mono { font-size: 12px; }
.valeur { flex: 1; min-width: 0; overflow-wrap: anywhere; user-select: text; }
.copier { min-height: 20px; height: 20px; width: 24px; padding: 0; justify-content: center; color: var(--texte-2); opacity: 0; }
.propriete:hover .copier, .copier:focus-visible { opacity: 1; }
.signaler { margin-top: 4px; gap: 6px; }
</style>
