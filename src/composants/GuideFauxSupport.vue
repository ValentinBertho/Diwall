<script setup lang="ts">
// Guide « quelqu'un a pris la main sur mon PC » (VIG-31) : les gestes dans
// l'ordre où ils protègent. L'argent et les comptes d'abord ; puis les
// preuves et l'analyse avant la désinstallation, qui efface les traces.
import { commands, type Element, type LienExterne } from "../bindings";
import { t } from "../lib/i18n";
import Icone from "./icones/Icone.vue";

/** `outils` : outils d'accès à distance trouvés ; `null` sans analyse. */
defineProps<{ outils: Element[] | null }>();

const ETAPES = [1, 2, 3, 4, 5, 6, 7];
// L'adresse est fixée en Rust (liste fermée) ; ouverte à la demande.
const ouvrir = (lien: LienExterne) => void commands.ouvrirLien(lien);
</script>

<template>
  <div class="guide">
    <p>{{ t("guide.intro") }}</p>
    <ol class="etapes-numerotees">
      <li v-for="n in ETAPES" :key="n">
        <div>
        <strong>{{ t(`guide.etape${n}`) }}</strong>
        <span class="aide">{{ t(`guide.aide${n}`) }}</span>
        <template v-if="n === 5">
          <p v-if="outils === null" class="aide">{{ t("guide.sansAnalyse") }}</p>
          <p v-else-if="outils.length === 0" class="aide">{{ t("guide.rienTrouve") }}</p>
          <p v-else class="aide">
            {{ t("guide.trouves", { n: outils.length }) }} <b>{{ outils.map((o) => o.libelle).join(", ") }}</b>
          </p>
        </template>
        <button v-if="n === 6" type="button" @click="ouvrir('applicationsInstallees')"><Icone nom="logiciels" />{{ t("guide.desinstaller") }}</button>
        <button v-if="n === 7" type="button" @click="ouvrir('dix7Cyber')"><Icone nom="externe" />{{ t("guide.lien") }}</button>
        </div>
      </li>
    </ol>
    <p class="cap">{{ t("guide.lienNote") }}</p>
  </div>
</template>

<style scoped>
.guide { display: grid; gap: 12px; }
.etapes-numerotees > li { padding-bottom: 6px; }
.etapes-numerotees > li::before { border-color: var(--crit); color: var(--crit); }
.aide { display: block; color: var(--text-2); }
.guide button { margin-top: 8px; }
</style>
