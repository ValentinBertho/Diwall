<script setup lang="ts">
// Cahier 3.2 : un rapport reçu est affiché en lecture seule, avec ce
// bandeau permanent (poste, date, avertissement « non signé ») et un
// bouton pour revenir à ce PC.
import { computed } from "vue";
import type { RapportOuvert } from "../bindings";
import { dateHeure } from "../lib/format";
import { t } from "../lib/i18n";
import { nomPoste } from "../lib/parc";
import Icone from "./icones/Icone.vue";

const props = defineProps<{ ouvert: RapportOuvert }>();
defineEmits<{ fermer: [] }>();
const poste = computed(() => nomPoste(props.ouvert.rapport.poste));
</script>

<template>
  <div class="bandeau" role="status">
    <Icone nom="document" class="accent" />
    <div class="texte">
      <p>
        <strong>{{ t("rapportOuvert.titre", { poste, date: dateHeure(ouvert.rapport.analyse.debutUnixMs) }) }}</strong>
      </p>
      <p class="petit secondaire">
        {{ t("rapportOuvert.lectureSeule") }} · {{ t("rapportOuvert.nonSigne") }} ·
        <span class="mono">{{ ouvert.fichier }}</span>
      </p>
    </div>
    <button type="button" @click="$emit('fermer')"><Icone nom="fermer" />{{ t("rapportOuvert.fermer") }}</button>
  </div>
</template>

<style scoped>
.bandeau {
  display: flex;
  align-items: center;
  gap: 12px;
  margin: 12px 28px 0;
  padding: 10px 12px;
  border-radius: var(--rayon);
  border: 1px solid var(--accent);
  background: var(--surface);
}
.texte { flex: 1; min-width: 0; }
.mono { font-family: var(--police-mono); overflow-wrap: anywhere; }
.accent { color: var(--accent); }
button { gap: 6px; flex: none; }
</style>
