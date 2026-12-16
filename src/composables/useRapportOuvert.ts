// Cahier 3.2 : rapport reçu ouvert en lecture seule, par le menu, par
// glisser-déposer (événement `FichierDepose` : le chemin reste côté Rust)
// ou depuis la vue parc. Le résultat affiché est dérivé du rapport ; rien
// n'est relu sur ce PC.
import { computed, onMounted, onUnmounted, ref, type Ref } from "vue";
import { commands, events, type RapportOuvert, type SourceRapport } from "../bindings";
import { t } from "../lib/i18n";
import { versResultat } from "../lib/parc";
import { localiserReglages } from "../lib/reglages";

export function useRapportOuvert(erreur: Ref<string | null>, apresOuverture: () => void) {
  const ouvert = ref<RapportOuvert | null>(null);
  const resultat = computed(() => (ouvert.value ? localiserReglages(versResultat(ouvert.value.rapport)) : null));
  let jeton = 0;

  async function ouvrir(source: SourceRapport) {
    erreur.value = null;
    const n = ++jeton;
    const r = await commands.ouvrirRapport(source);
    if (n !== jeton) return;
    if (r.status === "error") erreur.value = t(`erreur.${r.error.code}`);
    else if (r.data) {
      ouvert.value = r.data;
      apresOuverture();
    }
  }

  function fermer() {
    jeton++;
    ouvert.value = null;
  }

  let desabonner: (() => void) | undefined;
  onMounted(async () => {
    desabonner = await events.fichierDepose.listen(() => void ouvrir({ type: "depose" }));
  });
  onUnmounted(() => desabonner?.());

  return { ouvert, resultat, ouvrir, fermer };
}
