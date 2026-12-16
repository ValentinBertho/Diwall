// Lot 3 côté front, sans état : affichage d'un rapport ouvert en lecture
// seule (3.2) et synthèse du parc (3.3). La lecture et la validation des
// fichiers sont faites en Rust ; ici, on ne fait que présenter.
import type { ListeParc, PosteParc, RapportExport, ResultatAnalyse } from "../bindings";
import { CSP, STYLE, echapperHtml as e } from "./exportRapport";
import { t } from "./i18n";

/** Sans analyse depuis ce nombre de jours, un poste est signalé (3.3). */
export const JOURS_ALERTE = 30;
const JOUR_MS = 86_400_000;

/** Nom affiché d'un poste : nom donné par l'aidant, sinon nom du PC,
 * sinon début de l'identifiant. */
export function nomPoste(p: { libelle: string | null; nom: string | null; id: string }): string {
  return p.libelle ?? p.nom ?? t("parc.posteId", { id: p.id.slice(0, 8) });
}

export function sansAnalyseRecente(derniereUnixMs: number, maintenantMs: number): boolean {
  return maintenantMs - derniereUnixMs > JOURS_ALERTE * JOUR_MS;
}

/** Un rapport reçu, sous la forme d'un résultat d'analyse : mêmes écrans,
 * sans action. Les éléments reconnus sur le poste d'origine restent
 * reconnus ; rien n'est relu ni comparé sur ce PC. */
export function versResultat(r: RapportExport): ResultatAnalyse {
  return {
    rapport: r.analyse,
    suivi: r.comparaison ? { type: "ecart", ecart: r.comparaison.ecart } : { type: "premiereAnalyse" },
    avis: [],
    reputation: { revision: r.base.revision, publieLe: r.base.publieLe, origine: r.base.origine, avertissements: [] },
    retraits: { retirees: [], toujoursPresentes: [], nonVerifiees: [] },
    approuves: r.acceptes.map((a) => a.cle),
    approuvesReferentiel: [],
  };
}

/** Postes à présenter en premier : à retirer, puis à vérifier, puis sans
 * analyse récente, puis par nom. */
export function trierPostes(postes: PosteParc[], maintenantMs: number): PosteParc[] {
  const poids = (p: PosteParc) =>
    p.resume.aRetirer > 0 ? 0 : p.resume.aVerifier > 0 ? 1 : sansAnalyseRecente(p.derniereUnixMs, maintenantMs) ? 2 : 3;
  return [...postes].sort((a, b) => poids(a) - poids(b) || nomPoste(a).localeCompare(nomPoste(b)));
}

function date(unixMs: number, langue: string): string {
  return new Date(unixMs).toLocaleDateString(langue === "en" ? "en-GB" : "fr-FR", { dateStyle: "long" });
}

/** Synthèse mensuelle du parc (3.3) : page HTML statique, sans script,
 * lisible par un dirigeant non technicien ; imprimée en PDF par
 * l'utilisateur. */
export function pageSynthese(liste: ListeParc, maintenantMs: number, langue: string): string {
  const postes = trierPostes(liste.postes, maintenantMs);
  const aRetirer = postes.filter((p) => p.resume.aRetirer > 0).length;
  const aVerifier = postes.filter((p) => p.resume.aRetirer === 0 && p.resume.aVerifier > 0).length;
  const anciens = postes.filter((p) => sansAnalyseRecente(p.derniereUnixMs, maintenantMs)).length;
  const ok = postes.length - aRetirer - aVerifier;
  const chiffres = [
    [postes.length, t("parc.synthese.postes")],
    [ok, t("parc.synthese.sansAlerte")],
    [aVerifier, t("verdict.aVerifier")],
    [aRetirer, t("verdict.aRetirer")],
    [anciens, t("parc.synthese.anciens", { n: JOURS_ALERTE })],
  ]
    .map(([n, l]) => `<li><b>${e(String(n))}</b>${e(String(l))}</li>`)
    .join("");
  const lignes = postes
    .map((p) => {
      const etat =
        p.resume.aRetirer > 0
          ? t("parc.synthese.etatRetirer", { n: p.resume.aRetirer })
          : p.resume.aVerifier > 0
            ? t("parc.synthese.etatVerifier", { n: p.resume.aVerifier })
            : t("parc.synthese.etatOk");
      const vieux = sansAnalyseRecente(p.derniereUnixMs, maintenantMs) ? ` · ${t("parc.alerte", { n: JOURS_ALERTE })}` : "";
      const classe = p.resume.aRetirer > 0 ? "aRetirer" : p.resume.aVerifier > 0 ? "aVerifier" : "ok";
      return `<li class="element ${classe}"><div class="tete-el"><strong>${e(nomPoste(p))}</strong></div><div class="ou">${e(
        t("parc.synthese.derniere", { date: date(p.derniereUnixMs, langue) }) + vieux,
      )}</div><div>${e(etat)}</div></li>`;
    })
    .join("");
  const titre = t("parc.synthese.titre", { date: date(maintenantMs, langue) });
  return `<!doctype html>
<html lang="${langue === "en" ? "en" : "fr"}">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="${CSP}">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${e(titre)}</title>
<style>${STYLE}.element.ok{border-left-color:#1a7f37}</style>
</head>
<body>
<header><h1>${e(titre)}</h1><p class="discret">${e(t("parc.synthese.intro"))}</p></header>
<section><h2>${e(t("parc.synthese.resume"))}</h2><ul class="chiffres">${chiffres}</ul></section>
<section><h2>${e(t("parc.synthese.liste"))}</h2>${
    postes.length > 0 ? `<ul class="elements">${lignes}</ul>` : `<p>${e(t("parc.aucunPoste"))}</p>`
  }</section>
<footer><p>${e(t("parc.synthese.pied"))}</p><p>${e(t("exportRapport.page.nonSigne"))}</p></footer>
</body>
</html>
`;
}

/** Nom proposé pour la synthèse : `diwall-parc-AAAA-MM.html`. */
export function nomSynthese(maintenantMs: number): string {
  const d = new Date(maintenantMs);
  return `diwall-parc-${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}.html`;
}
