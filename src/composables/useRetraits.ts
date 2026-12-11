// État partagé des retraits demandés (VIG-14) : alimenté par App.vue à partir
// de `etat()` et des résultats d'analyse, mis à jour quand l'utilisateur
// ouvre la page des extensions depuis le volet de détail.
import { ref } from "vue";
import type { RetraitDemande } from "../bindings";

const demandes = ref<RetraitDemande[]>([]);

export function useRetraits() {
  function definir(liste: RetraitDemande[]) {
    demandes.value = liste;
  }
  function ajouter(d: RetraitDemande) {
    demandes.value = [...demandes.value.filter((x) => x.cle !== d.cle), d];
  }
  return { demandes, definir, ajouter };
}
