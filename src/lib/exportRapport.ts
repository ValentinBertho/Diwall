// Page HTML du rapport partageable (cahier 1.1, `docs/schema-rapport.md`).
//
// Rendu pur à partir du rapport préparé (et déjà masqué) par Rust : la page
// ne contient aucun script, une CSP interdit tout chargement, et chaque
// texte venant de l'analyse est échappé. Rust y insère ensuite les données
// JSON à la place du marqueur et refuse la page si une de ces règles n'est
// pas tenue (`rapport_export::html::assembler`).
import type { Changement, Element, RapportExport, ResultatModule, Verdict } from "../bindings";
import { ICONE_VERDICT, TRACES, type NomIcone } from "../composants/icones/traces";
import { pointsDuBilan, type Point } from "./bilan";
import { contexte, disparus, gravite, nouveautes, texteDiff } from "./ecart";
import { attributsOrdonnes, libelleAttribut, motifsAffiches, resume, texteValeur } from "./elements";
import { existe, t } from "./i18n";
import { compteVerdicts, estConteneur, localisation, parLibelle } from "./rapport";
import { libelleReglage } from "./reglages";
import { sectionDuGenre } from "./sections";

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
  return new Date(unixMs).toLocaleString(langue === "en" ? "en-GB" : "fr-FR", { dateStyle: "medium", timeStyle: "short" });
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

/** Icône SVG en ligne : tracés constants du code, jamais de l'analyse. La
 * CSP n'interdit pas le SVG en ligne, qui ne charge rien. */
function svg(nom: NomIcone, taille = 14): string {
  return `<svg class="ic" width="${taille}" height="${taille}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${TRACES[nom]}</svg>`;
}

function pastille(v: Verdict, texte = t(`verdict.${v}`)): string {
  return `<span class="chip ${e(v)}">${svg(ICONE_VERDICT[v])}${e(texte)}</span>`;
}

function libelleGenre(g: Element["genre"]): string {
  return existe(`genre.${g}`) ? t(`genre.${g}`) : g;
}

function code(s: string): string {
  return `<code>${e(s)}</code>`;
}

/** Valeurs relevées : les attributs suivis d'abord, les ensembles en
 * pastilles de code. Bornées pour garder une carte lisible. */
function valeursRelevees(x: Element): string {
  const lignes = attributsOrdonnes(x)
    .slice(0, 8)
    .map(([nom, v]) => {
      const valeur =
        v.type === "ensemble" && v.valeur.length > 0
          ? v.valeur.map((s) => code(texteValeur({ type: "texte", valeur: s }, nom))).join(" ")
          : // Valeur brute (chemin, version, identifiant) en mono ; valeur
            // traduite (« Activée », « Non signé ») en texte courant.
            (v.type === "texte" && texteValeur(v, nom) === v.valeur) || v.type === "entier"
            ? `<span class="mono">${e(texteValeur(v, nom))}</span>`
            : e(texteValeur(v, nom));
      return `<dt>${e(libelleAttribut(nom))}</dt><dd>${valeur}</dd>`;
    })
    .join("");
  return lignes ? `<dl class="releve">${lignes}</dl>` : "";
}

/** `numero` : repris dans la réponse à copier. */
function carteElement({ tete: x, membres }: Point, numero: number, tous: Element[]): string {
  const ou = membres.length > 1 ? t("apercu.dansProfils", { n: membres.length }) : localisation(x, tous);
  const motifs = motifsAffiches(x);
  const raisons = motifs.map((m) => `<p>${e(m.texte)}</p>`).join("");
  const etapes = motifs.flatMap((m) => m.etapes);
  const queFaire =
    etapes.length > 0
      ? `<p class="cap">${e(t("exportRapport.page.queFaire"))}</p><ol class="etapes">${etapes.map((s) => `<li>${e(s)}</li>`).join("")}</ol>`
      : "";
  return `<article class="carte"><div class="carte-tete"><div><h4>${numero}. ${e(libelle(x))}</h4><p class="legende">${e(
    [libelleGenre(x.genre), ou].filter(Boolean).join(" · "),
  )}</p></div>${pastille(x.verdict)}</div>${raisons}${queFaire}${valeursRelevees(x)}</article>`;
}

function titreSection(titre: string, n: number | null, aide: string): string {
  return `<div class="titre-section"><h2>${e(titre)}${n === null ? "" : ` <span class="nb">${n}</span>`}</h2><p>${e(aide)}</p></div>`;
}

/** Points à donner à l'aidant, un par logiciel, du plus au moins
 * préoccupant : même ordre et mêmes numéros que la réponse à copier. */
function pointsDuRapport(r: RapportExport): Point[] {
  return pointsDuBilan(elementsDuRapport(r));
}

function sectionElements(r: RapportExport): string {
  const tous = r.analyse.modules.flatMap((m) => m.elements);
  const points = pointsDuRapport(r);
  const titre = titreSection(t("exportRapport.page.aExaminer"), points.length, t("exportRapport.page.aExaminerAide"));
  if (points.length === 0) return `<section>${titre}<p>${e(t("apercu.aucunAExaminer"))}</p></section>`;
  return `<section>${titre}${points.map((p, i) => carteElement(p, i + 1, tous)).join("")}</section>`;
}

/** Réponse prête à copier (la page n'a pas de script : un clic sélectionne
 * tout le bloc). L'aidant n'a que cette page, pas Diwall. */
function sectionReponse(r: RapportExport): string {
  const points = pointsDuRapport(r);
  if (points.length === 0) return "";
  const lignes = [
    t("exportRapport.page.reponseEntete", { date: date(r.analyse.debutUnixMs, r.langue) }),
    ...points.map((p, i) => t("exportRapport.page.reponseLigne", { n: i + 1, nom: libelle(p.tete) })),
  ];
  return `<section>${titreSection(t("exportRapport.page.reponseTitre"), null, t("exportRapport.page.reponseAide"))}<pre class="reponse">${e(lignes.join("\n"))}</pre></section>`;
}

/** Non évalués : à part, avec leur raison, pour ne pas les mélanger aux
 * éléments à vérifier. */
function sectionNonEvalues(r: RapportExport): string {
  const liste = elementsDuRapport(r).filter((x) => x.verdict === "nonEvalue");
  if (liste.length === 0) return "";
  const lignes = liste
    .map((x) => {
      const pourquoi = motifsAffiches(x).map((m) => m.texte).join(" ; ") || t("exportRapport.page.sansRaison");
      const premier = attributsOrdonnes(x)[0];
      const releve = premier ? texteValeur(premier[1], premier[0]) : "–";
      return `<tr><td><strong>${e(libelle(x))}</strong><div class="legende">${e(t(`section.${sectionDuGenre(x.genre)}`))}</div></td><td>${e(
        pourquoi,
      )}</td><td class="mono">${e(releve)}</td></tr>`;
    })
    .join("");
  return `<section>${titreSection(t("exportRapport.page.nonEvalues"), liste.length, t("exportRapport.page.nonEvaluesAide"))}<table><thead><tr><th>${e(
    t("exportRapport.page.colElement"),
  )}</th><th>${e(t("exportRapport.page.colPourquoi"))}</th><th>${e(t("exportRapport.page.colReleve"))}</th></tr></thead><tbody>${lignes}</tbody></table></section>`;
}

const ICONE_NATURE: Record<Changement["nature"], NomIcone> = { ajout: "plus", modification: "modifie", nouvellementSignale: "verif", suppression: "moins" };

function ligneChangement(c: Changement, tous: Element[]): string {
  const diffs = c.attributs.map((d) => `<div class="mono">${e(texteDiff(d))}</div>`).join("");
  const ctx = [libelleGenre(c.genre), contexte(c, tous)].filter(Boolean).join(" · ");
  const droite =
    c.nature === "suppression"
      ? `<span class="legende">${e(t("exportRapport.page.etait", { verdict: t(`verdict.${c.verdict}`) }))}</span>`
      : pastille(c.verdict);
  return `<li class="chgt"><span class="rond">${svg(ICONE_NATURE[c.nature])}</span><div class="chgt-corps"><div><strong>${e(libelle(c))}</strong> <span class="nature">· ${e(
    t(`ecart.nature.${c.nature}`),
  )}</span></div>${ctx ? `<div class="legende">${e(ctx)}</div>` : ""}${diffs}${
    c.incertain ? `<div class="incertain">${svg("verif", 12)}${e(t("ecart.incertain"))}</div>` : ""
  }</div><div class="chgt-droite">${droite}</div></li>`;
}

function sectionChangements(r: RapportExport): string {
  const nom = t("exportRapport.page.changements");
  if (!r.comparaison) return `<section>${titreSection(nom, null, t("exportRapport.page.sansComparaison"))}</section>`;
  const tous = r.analyse.modules.flatMap((m) => m.elements);
  const ec = r.comparaison.ecart;
  const liste = [...nouveautes(ec), ...disparus(ec)];
  const aide = t("exportRapport.page.reference", { date: date(r.comparaison.referenceUnixMs, r.langue) });
  if (liste.length === 0) return `<section>${titreSection(nom, 0, aide)}<p>${e(t("changements.aucun"))}</p></section>`;
  return `<section>${titreSection(nom, liste.length, aide)}<ul class="chgts">${liste.map((c) => ligneChangement(c, tous)).join("")}</ul></section>`;
}

/** Éléments reconnus par l'utilisateur, avec leur note s'il l'a incluse. */
function sectionReconnus(r: RapportExport): string {
  if (r.acceptes.length === 0) return "";
  const parCle = new Map(r.analyse.modules.flatMap((m) => m.elements).map((x) => [x.cle, x]));
  const lignes = r.acceptes
    .map((a) => {
      const x = parCle.get(a.cle);
      const meta = [
        x ? t(`section.${sectionDuGenre(x.genre)}`) : "",
        a.dateUnixMs > 0 ? t("exportRapport.page.reconnuLe", { date: date(a.dateUnixMs, r.langue) }) : "",
        a.note ? "" : t("exportRapport.page.sansNote"),
      ].filter(Boolean);
      return `<li class="reconnu"><span class="vert">${svg("bouclierOk", 16)}</span><div><strong>${e(x ? libelle(x) : a.cle)}</strong>${
        meta.length > 0 ? ` <span class="legende">· ${e(meta.join(" · "))}</span>` : ""
      }${a.note ? `<div class="note-el">${e(a.note)}</div>` : ""}</div></li>`;
    })
    .join("");
  return `<section>${titreSection(t("exportRapport.page.reconnusTitre"), r.acceptes.length, t("exportRapport.page.reconnusAide"))}<ul class="reconnus">${lignes}</ul></section>`;
}

const LECTURE: Record<ResultatModule["statut"]["type"], Verdict> = { complet: "ok", partiel: "nonEvalue", echec: "aRetirer", annule: "nonEvalue" };

/** Annexe pour l'aidant : ce qui a été lu et ce qui ne l'a pas
 * été. Les avertissements sont résumés par leur code traduit,
 * sans chemin. */
function annexe(r: RapportExport): string {
  const lignes = r.analyse.modules
    .map((m) => {
      const codes = [...new Set(m.avertissements.map((a) => (existe(`avertissement.${a.code}`) ? t(`avertissement.${a.code}`) : t("avertissement.inconnu"))))];
      const avert =
        codes.length === 0
          ? `<span class="legende">${e(t("exportRapport.page.aucun"))}</span>`
          : e(codes.slice(0, 2).join(" ; ")) + (m.avertissements.length > 2 ? ` <span class="legende">(${m.avertissements.length})</span>` : "");
      const releve = m.elements.length > 0 ? resume(m.elements) : t("exportRapport.page.aucun");
      return `<tr><td>${e(t(`module.${m.module}`))}</td><td>${pastille(LECTURE[m.statut.type], t(`exportRapport.page.lecture.${m.statut.type}`))}</td><td>${e(
        releve,
      )}</td><td>${avert}</td></tr>`;
    })
    .join("");
  return `<section>${titreSection(t("exportRapport.page.annexe"), null, t("exportRapport.page.annexeAide"))}<table><thead><tr><th>${e(
    t("exportRapport.page.colModule"),
  )}</th><th>${e(t("exportRapport.page.colLecture"))}</th><th>${e(t("exportRapport.page.colReleve"))}</th><th>${e(
    t("exportRapport.page.colAvertissements"),
  )}</th></tr></thead><tbody>${lignes}</tbody></table><p class="legende">${e(t("exportRapport.page.donnees"))}</p></section>`;
}

/** Phrase de bilan : la gravité en gras, le reste en clair. */
function bilan(r: RapportExport): string {
  const res = r.resume;
  const fort =
    res.aRetirer > 0
      ? t("exportRapport.page.bilanRetirer", { n: res.aRetirer, v: res.aVerifier })
      : res.aVerifier > 0
        ? t("exportRapport.page.bilanVerifier", { n: res.aVerifier })
        : t("exportRapport.page.bilanOk");
  const partiels = r.analyse.modules.filter((m) => m.statut.type !== "complet").length;
  const suite = [
    res.nonEvalue > 0 ? t("exportRapport.page.bilanNonEvalues", { n: res.nonEvalue }) : "",
    partiels > 0 ? t("exportRapport.page.bilanPartiel", { n: partiels }) : "",
  ].filter(Boolean);
  return `<p class="bilan"><strong>${e(fort)}</strong>${suite.length > 0 ? ` ${e(suite.join(" "))}` : ""}</p>`;
}

function resumeChiffres(r: RapportExport): string {
  const res = r.resume;
  const tous = r.analyse.modules.flatMap((m) => m.elements);
  const ok = compteVerdicts(tous).ok;
  const segments = (
    [
      ["aRetirer", res.aRetirer],
      ["aVerifier", res.aVerifier],
      ["nonEvalue", res.nonEvalue],
      ["ok", ok],
    ] as [Verdict, number][]
  )
    .filter(([, n]) => n > 0)
    .map(([v, n]) => `<span class="seg ${v}" style="flex:${n}"></span>`)
    .join("");
  const cartes = (
    [
      ["aRetirer", "retirer", res.aRetirer, t("verdict.aRetirer")],
      ["aVerifier", "verif", res.aVerifier, t("verdict.aVerifier")],
      ["nonEvalue", "na", res.nonEvalue, t("exportRapport.page.nbNonEvalues")],
      ["neutre", "historique", res.changements, t("exportRapport.page.nbChangements")],
      ["ok", "bouclierOk", r.acceptes.length, t("exportRapport.page.nbReconnus")],
    ] as [string, NomIcone, number, string][]
  )
    .map(([cls, ic, n, l]) => `<li class="stat ${n > 0 ? cls : "zero"}"><div class="stat-n">${svg(ic)}<b>${n}</b></div><div>${e(l)}</div></li>`)
    .join("");
  const avertissements = r.analyse.modules.reduce((n, m) => n + m.avertissements.length, 0);
  return `<section><div class="titre-section"><h2>${e(t("exportRapport.page.resume"))}</h2></div>${
    segments ? `<div class="barre" role="img" aria-label="${e(t("exportRapport.page.repartition"))}">${segments}</div>` : ""
  }<ul class="stats">${cartes}</ul>${res.modulesEnEchec > 0 ? `<p>${e(t("exportRapport.page.modulesEchec", { n: res.modulesEnEchec }))}</p>` : ""}${
    avertissements > 0 ? `<p class="legende">${e(t("exportRapport.page.avertissements", { n: avertissements }))}</p>` : ""
  }</section>`;
}

export const STYLE = `
:root{color-scheme:light;--bg:#f3f3f3;--surface:#fff;--surface-2:#f8f8f8;--line:#e3e3e3;--text:#1a1a1a;--text-2:#565656;--text-3:#6b6b6b;--accent:#0b6a73;--accent-soft:#e1eff0;--ok:#0f7b0f;--ok-soft:#e6f2e6;--warn:#8a5300;--warn-soft:#fcf0da;--crit:#b42318;--crit-soft:#fce9e7;--neutral:#5a5f64;--neutral-soft:#eceef0;--mono:"Cascadia Mono",Consolas,ui-monospace,monospace}
*{box-sizing:border-box}
html{background:var(--bg)}
body{margin:32px auto;max-width:860px;padding:40px 56px;font:14px/1.5 "Segoe UI Variable Text","Segoe UI",system-ui,sans-serif;color:var(--text);background:var(--surface);box-shadow:0 2px 10px rgba(0,0,0,.08)}
h1{font-size:32px;line-height:40px;font-weight:600;margin:0 0 12px}
h2{font-size:18px;font-weight:600;margin:0}h3{font-size:13px;margin:20px 0 10px}h4{font-size:16px;font-weight:600;margin:0}
p{margin:6px 0}.mono,code{font-family:var(--mono);font-size:12.5px}
.legende{color:var(--text-3);font-size:12.5px}.cap{font-size:12px;font-weight:600;letter-spacing:.04em;text-transform:uppercase;color:var(--text-2);display:flex;align-items:center;gap:8px}
.ic{flex:none;vertical-align:-2px}
.marque{display:flex;justify-content:space-between;align-items:center;margin-bottom:24px}.marque span{display:flex;align-items:center;gap:10px;font-weight:600}
.logo{width:22px;height:22px;border-radius:6px;background:var(--accent);color:#fff;display:inline-flex;align-items:center;justify-content:center}
.bilan{font-size:16px;line-height:24px;color:var(--text-2);margin:0 0 16px}.bilan strong{color:var(--text)}
.demande{font-size:18px;line-height:26px;font-weight:600;margin:0 0 12px}
.reponse{white-space:pre-wrap;overflow-wrap:anywhere;user-select:all;-webkit-user-select:all;font-family:inherit;font-size:14px;line-height:1.7;background:var(--accent-soft);border:1px solid var(--line);border-radius:8px;padding:14px 18px;margin:0}
.meta{display:grid;grid-template-columns:repeat(4,1fr);gap:16px;border-top:1px solid var(--line);border-bottom:1px solid var(--line);padding:14px 0;margin:0}
.meta dt{color:var(--text-3);font-size:12.5px}.meta dd{margin:0}
.encart{display:flex;gap:10px;background:var(--surface-2);border:1px solid var(--line);border-radius:8px;padding:12px 14px;margin:16px 0 0;font-size:13px;color:var(--text-2)}.encart b{color:var(--text)}
section{margin-top:36px}
.titre-section{border-bottom:1px solid var(--line);padding-bottom:10px;margin-bottom:14px}.titre-section p{color:var(--text-2);margin:2px 0 0}.nb{color:var(--text-3);font-weight:400;font-size:15px}
.barre{display:flex;gap:2px;height:8px;border-radius:999px;overflow:hidden;margin:0 0 14px}.seg{display:block}.seg.aRetirer{background:var(--crit)}.seg.aVerifier{background:var(--warn)}.seg.nonEvalue{background:var(--neutral)}.seg.ok{background:var(--ok)}
.stats{display:grid;grid-template-columns:repeat(5,1fr);gap:8px;list-style:none;padding:0;margin:0 0 8px}
.stat{border:1px solid var(--line);border-radius:8px;padding:10px 12px;font-size:12.5px;color:var(--text-2)}
.stat-n{display:flex;align-items:center;gap:6px}.stat b{font-size:22px;line-height:28px;font-weight:600;font-variant-numeric:tabular-nums}
.stat.aRetirer .stat-n{color:var(--crit)}.stat.aVerifier .stat-n{color:var(--warn)}.stat.nonEvalue .stat-n,.stat.neutre .stat-n,.stat.zero .stat-n{color:var(--text-2)}.stat.ok .stat-n{color:var(--ok)}
.chip{display:inline-flex;align-items:center;gap:6px;white-space:nowrap;border-radius:999px;padding:2px 10px;font-size:12.5px;font-weight:600}
.chip.ok{background:var(--ok-soft);color:var(--ok)}.chip.aVerifier{background:var(--warn-soft);color:var(--warn)}.chip.aRetirer{background:var(--crit-soft);color:var(--crit)}.chip.nonEvalue{background:var(--neutral-soft);color:var(--neutral)}
.carte{border:1px solid var(--line);border-radius:8px;padding:16px 18px;margin:0 0 12px;break-inside:avoid}
.carte-tete{display:flex;justify-content:space-between;align-items:flex-start;gap:16px;margin-bottom:8px}
.etapes{list-style:none;counter-reset:n;padding:0;margin:6px 0 0}.etapes li{counter-increment:n;position:relative;padding-left:30px;margin:6px 0}
.etapes li::before{content:counter(n);position:absolute;left:0;top:1px;width:20px;height:20px;border-radius:50%;border:1px solid var(--line);font-size:11.5px;font-weight:600;display:flex;align-items:center;justify-content:center}
.releve{display:grid;grid-template-columns:max-content 1fr;gap:6px 16px;background:var(--surface-2);border:1px solid var(--line);border-radius:6px;padding:12px 14px;margin:12px 0 0}
.releve dt{color:var(--text-2);font-size:12.5px;font-weight:600}.releve dd{margin:0;overflow-wrap:anywhere}
.releve code{display:inline-block;background:var(--surface);border:1px solid var(--line);border-radius:4px;padding:1px 6px;margin:0 2px 4px 0}
table{width:100%;border-collapse:separate;border-spacing:0;border:1px solid var(--line);border-radius:8px;overflow:hidden;font-size:13.5px}
th{background:var(--surface-2);text-align:left;font-size:12.5px;font-weight:600;color:var(--text-2);padding:10px 16px;border-bottom:1px solid var(--line)}
td{padding:12px 16px;border-bottom:1px solid var(--line);vertical-align:middle;overflow-wrap:anywhere}tr:last-child td{border-bottom:0}tr{break-inside:avoid}
ul.chgts,ul.reconnus{list-style:none;padding:0;margin:0}
.chgt{display:flex;gap:12px;align-items:flex-start;padding:14px 0;border-bottom:1px solid var(--line);break-inside:avoid}.chgt:last-child{border-bottom:0}
.rond{flex:none;width:26px;height:26px;border-radius:50%;background:var(--neutral-soft);color:var(--text-2);display:flex;align-items:center;justify-content:center}
.chgt-corps{flex:1;min-width:0}.chgt-corps .mono{color:var(--text-2);margin-top:4px}.nature{color:var(--text-2);font-size:12.5px;font-weight:600}
.incertain{display:flex;align-items:center;gap:6px;color:var(--warn);font-size:12.5px;margin-top:4px}
.reconnu{display:flex;gap:12px;padding:10px 0;break-inside:avoid}.vert{color:var(--ok)}.note-el{color:var(--text-2);font-size:13px;margin-top:2px}
footer{display:flex;justify-content:space-between;gap:16px;margin-top:40px;padding-top:14px;border-top:1px solid var(--line);color:var(--text-3);font-size:12.5px}
@media (max-width:720px){body{margin:0;padding:24px}.meta{grid-template-columns:1fr 1fr}.stats{grid-template-columns:repeat(2,1fr)}}
@media print{html{background:none}body{margin:0;padding:0;max-width:none;box-shadow:none}h2{break-after:avoid}}
`;

/** Page complète, prête à recevoir les données JSON à la place du marqueur. */
export function rendreRapportHtml(r: RapportExport): string {
  const idCourt = r.poste.id.slice(0, 8);
  const nomPoste = r.poste.libelle ?? r.poste.nom ?? t("exportRapport.page.posteId", { id: idCourt });
  // Nom masqué : le titre « Poste 7f3a9c1e » dit déjà ce que c'est.
  const nomConnu = (r.poste.libelle ?? r.poste.nom) !== null;
  const jour = new Date(r.genereLeUnixMs).toLocaleDateString(r.langue === "en" ? "en-GB" : "fr-FR", { dateStyle: "long" });

  const entete = `<header><div class="marque"><span><span class="logo">${svg("coche", 14)}</span>${e(t("exportRapport.page.titre"))}</span><span class="legende">${e(
    `${r.application.nom} ${r.application.version}`,
  )}</span></div>${nomConnu ? `<p class="cap">${e(t("exportRapport.page.poste"))}</p>` : ""}<h1>${e(nomPoste)}</h1><p class="demande">${e(t("exportRapport.page.demande"))}</p>${bilan(r)}<dl class="meta">
<div><dt>${e(t("exportRapport.page.analyse"))}</dt><dd><strong>${e(date(r.analyse.debutUnixMs, r.langue))}</strong></dd></div>
<div><dt>${e(t("exportRapport.page.genere"))}</dt><dd>${e(date(r.genereLeUnixMs, r.langue))}</dd></div>
<div><dt>${e(t("exportRapport.page.base"))}</dt><dd><span class="mono">${e(r.base.publieLe)}</span></dd></div>
<div><dt>${e(t("exportRapport.page.noms"))}</dt><dd>${e(t(r.masquage.actif ? "exportRapport.page.masques" : "exportRapport.page.nonMasques"))}</dd></div>
</dl><p class="encart">${svg("info", 16)}<span><b>${e(t("exportRapport.page.nonSigneTitre"))}</b> ${e(t("exportRapport.page.nonSigneCourt"))} ${e(
    t("exportRapport.page.pied"),
  )}</span></p></header>`;

  const pied = `<footer><span>${e(`${t("exportRapport.page.titre")} · ${nomPoste} · ${jour}`)}</span><span>${e(
    t("exportRapport.page.posteId", { id: r.poste.id.slice(0, 16) }),
  )}</span></footer>`;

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
${sectionElements(r)}
${sectionReponse(r)}
${resumeChiffres(r)}
${sectionNonEvalues(r)}
${sectionChangements(r)}
${sectionReconnus(r)}
${annexe(r)}
${pied}
${MARQUEUR}
</body>
</html>
`;
}
