// Page HTML du rapport partageable (cahier 1.1, `docs/schema-rapport.md`).
//
// Rendu pur à partir du rapport préparé (et déjà masqué) par Rust : la page
// ne contient aucun script, une CSP interdit tout chargement, et chaque
// texte venant de l'analyse est échappé. Rust y insère ensuite les données
// JSON à la place du marqueur et refuse la page si une de ces règles n'est
// pas tenue (`rapport_export::html::assembler`).
import type { Changement, Element, RapportExport } from "../bindings";
import { disparus, gravite, nouveautes, texteDiff } from "./ecart";
import { motifsAffiches } from "./elements";
import { t } from "./i18n";
import { estConteneur, localisation, parLibelle } from "./rapport";
import { libelleReglage } from "./reglages";
import { ORDRE_SECTIONS, sectionDuGenre } from "./sections";

/** Doit rester identique à `rapport_export::html::MARQUEUR`. */
export const MARQUEUR = "<!--DIWALL-DONNEES-->";

export const CSP = "default-src 'none'; style-src 'unsafe-inline'";

export function echapperHtml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

const e = echapperHtml;

function libelle(x: { genre: Element["genre"]; libelle: string }): string {
  return x.genre === "reglageSysteme" ? libelleReglage(x.libelle) : x.libelle;
}

function date(unixMs: number, langue: string): string {
  return new Date(unixMs).toLocaleString(langue === "en" ? "en-GB" : "fr-FR", { dateStyle: "long", timeStyle: "short" });
}

/** Éléments à faire figurer : ceux qui demandent une action ou qui n'ont
 * pas pu être évalués, hors conteneurs et hors éléments reconnus. */
export function elementsDuRapport(r: RapportExport): Element[] {
  const tous = r.analyse.modules.flatMap((m) => m.elements);
  const acceptes = new Set(r.acceptes.map((a) => a.cle));
  return tous
    .filter((x) => !estConteneur(x, tous) && !acceptes.has(x.cle) && (gravite(x.verdict) > 0 || x.verdict === "nonEvalue"))
    .sort((a, b) => gravite(b.verdict) - gravite(a.verdict) || parLibelle(a, b));
}

function ligneElement(x: Element, tous: Element[]): string {
  const ou = localisation(x, tous);
  const motifs = motifsAffiches(x)
    .map(
      (m) =>
        `<li>${e(m.texte)}${m.etapes.length > 0 ? `<ol>${m.etapes.map((s) => `<li>${e(s)}</li>`).join("")}</ol>` : ""}</li>`,
    )
    .join("");
  return `<li class="element ${e(x.verdict)}"><div class="tete-el"><span class="verdict">${e(t(`verdict.${x.verdict}`))}</span> <strong>${e(libelle(x))}</strong></div>${
    ou ? `<div class="ou">${e(ou)}</div>` : ""
  }${motifs ? `<ul class="motifs">${motifs}</ul>` : ""}</li>`;
}

function sectionElements(r: RapportExport): string {
  const tous = r.analyse.modules.flatMap((m) => m.elements);
  const liste = elementsDuRapport(r);
  if (liste.length === 0) return `<section><h2>${e(t("exportRapport.page.aExaminer"))}</h2><p>${e(t("apercu.aucunAExaminer"))}</p></section>`;
  const blocs = ORDRE_SECTIONS.map((id) => {
    const lignes = liste.filter((x) => sectionDuGenre(x.genre) === id);
    if (lignes.length === 0) return "";
    return `<h3>${e(t(`section.${id}`))}</h3><ul class="elements">${lignes.map((x) => ligneElement(x, tous)).join("")}</ul>`;
  }).join("");
  return `<section><h2>${e(t("exportRapport.page.aExaminer"))}</h2>${blocs}</section>`;
}

function ligneChangement(c: Changement): string {
  const diffs = c.attributs.map((d) => `<li>${e(texteDiff(d))}</li>`).join("");
  return `<li><span class="nature">${e(t(`ecart.nature.${c.nature}`))}</span> <strong>${e(libelle(c))}</strong> <span class="verdict-txt">· ${e(
    t(`verdict.${c.verdict}`),
  )}</span>${c.incertain ? ` <em>(${e(t("ecart.incertain"))})</em>` : ""}${diffs ? `<ul class="diffs">${diffs}</ul>` : ""}</li>`;
}

function sectionChangements(r: RapportExport): string {
  const titre = `<h2>${e(t("exportRapport.page.changements"))}</h2>`;
  if (!r.comparaison) return `<section>${titre}<p>${e(t("exportRapport.page.sansComparaison"))}</p></section>`;
  const ec = r.comparaison.ecart;
  const intro = `<p class="discret">${e(t("exportRapport.page.reference", { date: date(r.comparaison.referenceUnixMs, r.langue) }))}</p>`;
  const nv = nouveautes(ec);
  const partis = disparus(ec);
  if (nv.length === 0 && partis.length === 0) return `<section>${titre}${intro}<p>${e(t("changements.aucun"))}</p></section>`;
  return `<section>${titre}${intro}${
    nv.length > 0 ? `<h3>${e(t("changements.nouveaux"))} (${nv.length})</h3><ul class="changements">${nv.map(ligneChangement).join("")}</ul>` : ""
  }${
    partis.length > 0
      ? `<h3>${e(t("changements.disparus"))} (${partis.length})</h3><ul class="changements">${partis.map(ligneChangement).join("")}</ul>`
      : ""
  }</section>`;
}

/** Éléments reconnus par l'utilisateur, avec leur note s'il l'a incluse. */
function sectionReconnus(r: RapportExport): string {
  if (r.acceptes.length === 0) return "";
  const parCle = new Map(r.analyse.modules.flatMap((m) => m.elements).map((x) => [x.cle, x]));
  const lignes = r.acceptes
    .map((a) => {
      const x = parCle.get(a.cle);
      const nom = x ? libelle(x) : a.cle;
      return `<li><strong>${e(nom)}</strong>${a.note ? `<div class="ou">${e(a.note)}</div>` : ""}</li>`;
    })
    .join("");
  return `<section><h2>${e(t("exportRapport.page.reconnusTitre"))} (${r.acceptes.length})</h2><p class="discret">${e(
    t("exportRapport.page.reconnusAide"),
  )}</p><ul class="changements">${lignes}</ul></section>`;
}

export const STYLE = `
:root{color-scheme:light;--t:#1c1d21;--t2:#5b5f6a;--b:#dcdfe5;--s:#f5f6f8;--rouge:#b42318;--orange:#9a5b00;--gris:#5b5f6a}
*{box-sizing:border-box}
body{margin:0 auto;max-width:860px;padding:32px 24px;font:14px/1.5 system-ui,"Segoe UI",sans-serif;color:var(--t);background:#fff}
h1{font-size:24px;margin:0 0 4px}h2{font-size:18px;margin:28px 0 8px;padding-bottom:4px;border-bottom:1px solid var(--b)}h3{font-size:15px;margin:16px 0 6px}
.discret,.ou{color:var(--t2)}.ou{font-size:13px}
dl{display:grid;grid-template-columns:max-content 1fr;gap:2px 16px;margin:12px 0}dt{color:var(--t2)}dd{margin:0}
.chiffres{display:flex;flex-wrap:wrap;gap:8px;list-style:none;padding:0}
.chiffres li{border:1px solid var(--b);border-radius:6px;padding:8px 12px;background:var(--s)}.chiffres b{font-size:18px;font-variant-numeric:tabular-nums;margin-right:6px}
ul.elements,ul.changements{list-style:none;padding:0;margin:0}
.element{border:1px solid var(--b);border-left-width:4px;border-radius:6px;padding:8px 12px;margin:6px 0;break-inside:avoid}
.element.aRetirer{border-left-color:var(--rouge)}.element.aVerifier{border-left-color:var(--orange)}.element.nonEvalue{border-left-color:var(--gris)}
.verdict,.nature{font-size:12px;font-weight:600;text-transform:uppercase;letter-spacing:.02em}
.aRetirer .verdict{color:var(--rouge)}.aVerifier .verdict{color:var(--orange)}.nonEvalue .verdict{color:var(--gris)}
.motifs{margin:6px 0 0;padding-left:20px}.motifs ol{margin:4px 0;padding-left:20px;color:var(--t2)}
ul.changements>li{padding:6px 0;border-bottom:1px solid var(--b);break-inside:avoid}.verdict-txt{color:var(--t2)}.diffs{margin:4px 0 0;padding-left:20px;color:var(--t2);font-size:13px}
.note{background:var(--s);border:1px solid var(--b);border-radius:6px;padding:8px 12px}
footer{margin-top:32px;padding-top:12px;border-top:1px solid var(--b);color:var(--t2);font-size:12px}
@media print{body{padding:0;max-width:none}h2{break-after:avoid}}
`;

/** Page complète, prête à recevoir les données JSON à la place du marqueur. */
export function rendreRapportHtml(r: RapportExport): string {
  const nomPoste = r.poste.libelle ?? r.poste.nom ?? t("exportRapport.page.posteId", { id: r.poste.id.slice(0, 8) });
  const avertissements = r.analyse.modules.reduce((n, m) => n + m.avertissements.length, 0);
  const res = r.resume;
  const chiffres = [
    [res.aRetirer, t("verdict.aRetirer")],
    [res.aVerifier, t("verdict.aVerifier")],
    [res.nonEvalue, t("verdict.nonEvalue")],
    [res.changements, t("exportRapport.page.nbChangements")],
  ]
    .map(([n, l]) => `<li><b>${e(String(n))}</b>${e(String(l))}</li>`)
    .join("");

  const entete = `<header><h1>${e(t("exportRapport.page.titre"))}</h1><p class="discret">${e(nomPoste)}</p><dl>
<dt>${e(t("exportRapport.page.analyse"))}</dt><dd>${e(date(r.analyse.debutUnixMs, r.langue))}</dd>
<dt>${e(t("exportRapport.page.genere"))}</dt><dd>${e(date(r.genereLeUnixMs, r.langue))}</dd>
<dt>${e(t("exportRapport.page.application"))}</dt><dd>${e(`${r.application.nom} ${r.application.version}`)}</dd>
<dt>${e(t("exportRapport.page.base"))}</dt><dd>${e(t("exportRapport.page.revision", { n: r.base.revision, date: r.base.publieLe }))}</dd>
</dl>${r.masquage.actif ? `<p class="note">${e(t("exportRapport.page.masque"))}</p>` : ""}</header>`;

  const resume = `<section><h2>${e(t("exportRapport.page.resume"))}</h2><ul class="chiffres">${chiffres}</ul>${
    res.modulesEnEchec > 0 ? `<p>${e(t("exportRapport.page.modulesEchec", { n: res.modulesEnEchec }))}</p>` : ""
  }${avertissements > 0 ? `<p class="discret">${e(t("exportRapport.page.avertissements", { n: avertissements }))}</p>` : ""}</section>`;

  const pied = `<footer><p>${e(t("exportRapport.page.pied"))}</p><p>${e(t("exportRapport.page.nonSigne"))}</p></footer>`;

  return `<!doctype html>
<html lang="${r.langue === "en" ? "en" : "fr"}">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="${CSP}">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="generator" content="Diwall ${e(r.application.version)}">
<title>${e(t("exportRapport.page.titre"))} · ${e(nomPoste)}</title>
<style>${STYLE}</style>
</head>
<body>
${entete}
${resume}
${sectionElements(r)}
${sectionChangements(r)}
${sectionReconnus(r)}
${pied}
${MARQUEUR}
</body>
</html>
`;
}
