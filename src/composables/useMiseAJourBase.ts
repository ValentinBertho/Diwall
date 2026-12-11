// État partagé de la mise à jour de la base de réputation (VIG-61) : lancée
// par le bouton des détails de l'analyse, ou au démarrage si l'utilisateur
// l'a choisi (App.vue). Le dernier message reste affiché jusqu'à la suivante.
import { ref } from "vue";
import { commands } from "../bindings";
import { messageMiseAJour, type Message } from "../lib/miseAJourBase";

const enCours = ref(false);
const message = ref<Message | null>(null);
let jeton = 0;

export function useMiseAJourBase() {
  async function lancer(): Promise<boolean> {
    if (enCours.value) return false;
    const n = ++jeton;
    enCours.value = true;
    message.value = null;
    const r = await commands.mettreAJourBase();
    if (n !== jeton) return false;
    enCours.value = false;
    message.value = messageMiseAJour(r);
    return r.status === "ok" && r.data.type === "miseAJour";
  }
  async function annuler() {
    await commands.annulerMiseAJourBase();
  }
  return { enCours, message, lancer, annuler };
}
