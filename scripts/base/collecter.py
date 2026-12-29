#!/usr/bin/env python3
"""Collecte des preuves de la base de réputation (exécutée dans GitHub Actions).

Ce script n'est jamais livré avec Diwall : l'application ne fait aucun accès
réseau pour sa base, hormis la mise à jour optionnelle de la base signée.

Rôle : ajouter des lignes à `reputation/preuves/*.jsonl` à partir des
sources de `reputation/sources.json`, et écrire un compte rendu Markdown
pour la PR de relecture. Il ne décide d'aucun verdict : les règles sont
dans `outils/publier-base/src/compiler.rs`.

Garde-fous :
- une source en panne produit un avertissement, jamais un échec ;
- une preuve n'est ajoutée qu'une fois (famille, id, source, signal) ;
  revue dans sa source, elle est « rafraîchie » (champ `vu`) au plus tous les
  `RAFRAICHIR_JOURS`, pour qu'une entrée toujours signalée n'expire pas ;
- les extensions de `reputation/vigilance.json` et les gros lots sont
  signalés en tête du compte rendu ;
- bibliothèque standard uniquement.
"""

from __future__ import annotations

import argparse
import csv
import io
import datetime as dt
import json
import os
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Callable, Iterable

AGENT = "Diwall-collecte"
TAILLE_MAX = 10 * 1024 * 1024
SEUIL_GROS_LOT = 200
ID_CHROMIUM = re.compile(r"(?<![a-z])([a-p]{32})(?![a-z])")
EXTENSIONS_FICHIERS = (".json", ".csv", ".txt", ".md", ".tsv")
MAX_FICHIERS_DEPOT = 60
# GitHub refuse un corps de PR ou d'issue de plus de 65 536 caractères. La
# marge laisse la place au texte que le workflow ajoute devant.
RENDU_MAX = 60_000
# Une ligne du compte rendu cite parfois du texte venu d'une source : bornée,
# pour qu'un fichier au format inattendu ne remplisse pas tout le compte rendu.
LIGNE_MAX = 600
# Une preuve revue dans sa source n'est rafraîchie qu'au-delà de ce délai :
# assez souvent pour rester loin de l'expiration (365 jours, compiler.rs),
# assez rarement pour ne pas réécrire des milliers de lignes chaque semaine.
RAFRAICHIR_JOURS = 90
# Colonnes reconnues dans un CSV détaillé (noms normalisés : minuscules,
# sans espaces ni tirets bas). La première trouvée l'emporte.
COLONNES = {
    "id": ("extensionid", "id", "extension"),
    "nom": ("name", "extensionname", "nom"),
    "motif": ("reason", "category", "type", "motif"),
    "dateSource": ("date", "dateadded", "added", "detected", "datedetected", "reported"),
}

# (statut HTTP ou None, corps en texte)
Telecharger = Callable[[str], "tuple[int | None, str]"]


def telecharger(url: str) -> "tuple[int | None, str]":
    """GET simple, borné en taille ; renvoie (statut, texte) sans lever."""
    entetes = {"User-Agent": AGENT, "Accept": "*/*"}
    jeton = os.environ.get("GITHUB_TOKEN")
    if jeton and urllib.parse.urlparse(url).hostname == "api.github.com":
        entetes["Authorization"] = f"Bearer {jeton}"
    requete = urllib.request.Request(url, headers=entetes)
    try:
        with urllib.request.urlopen(requete, timeout=25) as r:
            corps = r.read(TAILLE_MAX + 1)
            if len(corps) > TAILLE_MAX:
                return r.status, ""
            return r.status, corps.decode("utf-8", errors="replace")
    except urllib.error.HTTPError as e:
        return e.code, ""
    except (urllib.error.URLError, TimeoutError, OSError):
        return None, ""


TITRES_GENERIQUES = {"", "Chrome Web Store", "Chrome Web Store - Google"}


def abreger(texte: str, maximum: int = LIGNE_MAX) -> str:
    """Texte d'une seule ligne, coupé au-delà de `maximum` caractères."""
    texte = " ".join(texte.split())
    return texte if len(texte) <= maximum else texte[: maximum - 2].rstrip() + " …"


def titre_page(html: str) -> str:
    """Titre d'une page HTML, espaces normalisés ; vide si absent."""
    m = re.search(r"<title[^>]*>(.*?)</title>", html, re.I | re.S)
    return " ".join(m.group(1).split()) if m else ""


def ecart_jours(avant: str, apres: str) -> int:
    """Jours entre deux dates AAAA-MM-JJ ; 0 si l'une est illisible."""
    try:
        return (dt.date.fromisoformat(apres) - dt.date.fromisoformat(avant)).days
    except ValueError:
        return 0


def date_iso(texte: str) -> str:
    """Date AAAA-MM-JJ au début d'un texte (« 2025-07-08 », « 2025-07-08T… »), sinon vide."""
    m = re.match(r"\s*(\d{4}-\d{2}-\d{2})", texte or "")
    if not m:
        return ""
    try:
        return dt.date.fromisoformat(m.group(1)).isoformat()
    except ValueError:
        return ""


def lignes_detaillees(contenu: str) -> "tuple[list[dict], list[str]]":
    """Lit un CSV détaillé : (lignes {id, nom, motif, dateSource}, en-tête).

    Liste vide si aucune colonne d'identifiant n'est reconnue : l'appelant
    revient alors à l'extraction simple des identifiants. L'en-tête est vide
    si le fichier n'en a pas (simple liste d'identifiants).
    """
    # Marqueur UTF-8 (BOM) en tête : collé au premier nom de colonne, il
    # empêchait de le reconnaître.
    contenu = contenu.removeprefix("\ufeff")
    if ids_chromium(contenu.partition("\n")[0]):
        return [], []
    lecteur = csv.DictReader(io.StringIO(contenu))
    entete = [c or "" for c in (lecteur.fieldnames or [])]
    normal = {re.sub(r"[\s_\-]", "", c.lower()): c for c in entete}
    colonnes = {}
    for champ, candidats in COLONNES.items():
        for c in candidats:
            if c in normal:
                colonnes[champ] = normal[c]
                break
    if "id" not in colonnes:
        return [], entete
    lignes = []
    for ligne in lecteur:
        id_ = (ligne.get(colonnes["id"]) or "").strip().lower()
        if not re.fullmatch(r"[a-p]{32}", id_):
            continue
        infos = {}
        for champ in ("nom", "motif"):
            if champ in colonnes:
                infos[champ] = " ".join((ligne.get(colonnes[champ]) or "").split())[:200]
        if "dateSource" in colonnes:
            infos["dateSource"] = date_iso(ligne.get(colonnes["dateSource"]) or "")
        lignes.append({"id": id_, **infos})
    return lignes, entete


def ids_chromium(texte: str) -> list[str]:
    """Identifiants Chromium (32 lettres a–p) dans un texte, sans doublon."""
    vus: dict[str, None] = {}
    for m in ID_CHROMIUM.finditer(texte.lower()):
        vus.setdefault(m.group(1), None)
    return list(vus)


class Preuves:
    """Fichiers JSONL des preuves, avec déduplication."""

    def __init__(self, dossier: Path) -> None:
        self.dossier = dossier
        self.lignes: dict[str, list[dict]] = {}
        self.cles: set[tuple[str, str, str, str]] = set()
        self.ajouts: list[dict] = []
        self.rafraichies = 0
        self.completees = 0
        self._idx: dict | None = None
        for famille in ("chromium", "firefox"):
            chemin = dossier / f"{famille}.jsonl"
            lignes = []
            if chemin.exists():
                for l in chemin.read_text(encoding="utf-8").splitlines():
                    if l.strip():
                        p = json.loads(l)
                        lignes.append(p)
                        self.cles.add(self._cle(p))
            self.lignes[famille] = lignes

    @staticmethod
    def _cle(p: dict) -> tuple[str, str, str, str]:
        return (p["famille"], p["id"], p["source"], p["signal"])

    def ajouter(
        self, famille: str, id_: str, source: str, signal: str, date: str, url: str, infos: dict | None = None
    ) -> bool:
        """Ajoute une preuve ; renvoie False si elle existait déjà.

        `infos` (nom, motif, dateSource) est informatif : il complète une
        preuve existante sans en changer l'identité. Une preuve existante
        revue est rafraîchie (`vu`) si sa dernière observation date de plus
        de RAFRAICHIR_JOURS.
        """
        infos = {k: v for k, v in (infos or {}).items() if v}
        p = {"famille": famille, "id": id_, "source": source, "signal": signal, "date": date, "url": url, **infos}
        cle = self._cle(p)
        if cle in self.cles:
            existante = self._index().get(cle)
            if existante is not None:
                change = False
                for k, v in infos.items():
                    if existante.get(k) != v:
                        existante[k] = v
                        change = True
                derniere = max(existante["date"], existante.get("vu", ""))
                if ecart_jours(derniere, date) >= RAFRAICHIR_JOURS:
                    existante["vu"] = date
                    self.rafraichies += 1
                elif change:
                    self.completees += 1
            return False
        self.cles.add(cle)
        self.lignes[famille].append(p)
        self.ajouts.append(p)
        self._idx = None
        return True

    def _index(self) -> dict:
        if self._idx is None:
            self._idx = {self._cle(p): p for lignes in self.lignes.values() for p in lignes}
        return self._idx

    def ids(self, famille: str) -> list[str]:
        return list(dict.fromkeys(p["id"] for p in self.lignes[famille]))

    def a_signal(self, famille: str, id_: str, signal: str) -> bool:
        return any(p["id"] == id_ and p["signal"] == signal for p in self.lignes[famille])

    def ecrire(self) -> None:
        for famille, lignes in self.lignes.items():
            texte = "".join(json.dumps(p, ensure_ascii=False, sort_keys=True) + "\n" for p in lignes)
            (self.dossier / f"{famille}.jsonl").write_text(texte, encoding="utf-8")


class Collecte:
    def __init__(self, racine: Path, date: str, get: Telecharger, pause: float = 1.0, max_boutique: int = 300):
        self.racine = racine
        self.date = date
        self.get = get
        self.pause = pause
        self.max_boutique = max_boutique
        rep = racine / "reputation"
        self.sources = {s["id"]: s for s in json.loads((rep / "sources.json").read_text(encoding="utf-8"))}
        self.chemin_rapports = rep / "rapports.json"
        self.rapports = json.loads(self.chemin_rapports.read_text(encoding="utf-8"))
        self.vigilance = json.loads((rep / "vigilance.json").read_text(encoding="utf-8")).get("chromium", {})
        self.preuves = Preuves(rep / "preuves")
        self.journal: list[str] = []
        self.avertissements: list[str] = []

    # --- sources -----------------------------------------------------------

    def rapports_chercheurs(self) -> None:
        for r in self.rapports:
            if r.get("traite"):
                continue
            if r["source"] not in self.sources:
                self.avertissements.append(f"rapport {r['url']} : source inconnue `{r['source']}`")
                continue
            statut, texte = self.get(r["url"])
            if statut != 200 or not texte:
                self.avertissements.append(f"rapport {r['url']} : inaccessible (HTTP {statut}), réessayé la prochaine fois")
                continue
            ids = ids_chromium(texte)
            n = sum(self.preuves.ajouter("chromium", i, r["source"], "signalement", self.date, r["url"]) for i in ids)
            r["traite"] = True
            r["traiteLe"] = self.date
            r["identifiants"] = len(ids)
            self.journal.append(f"rapport {r['url']} : {len(ids)} identifiant(s), {n} nouvelle(s) preuve(s)")

    def depot_github(self, source: dict) -> None:
        depot = source["depot"]
        statut, texte = self.get(f"https://api.github.com/repos/{depot}")
        if statut != 200:
            self.avertissements.append(f"{source['nom']} ({depot}) : dépôt inaccessible (HTTP {statut})")
            return
        meta = json.loads(texte)
        licence = (meta.get("license") or {}).get("spdx_id") or "aucune"
        branche = meta.get("default_branch", "main")
        statut, texte = self.get(f"https://api.github.com/repos/{depot}/git/trees/{urllib.parse.quote(branche)}?recursive=1")
        if statut != 200:
            self.avertissements.append(f"{source['nom']} : arborescence inaccessible (HTTP {statut})")
            return
        # Liste blanche obligatoire : un dépôt mélange souvent la liste utile
        # avec d'autres fichiers (README, thèmes de spam…) dont les
        # identifiants ne sont pas des signalements de logiciel malveillant.
        voulus = set(source.get("fichiers") or [])
        if not voulus:
            self.avertissements.append(f"{source['nom']} : aucun fichier listé dans sources.json (« fichiers »), source ignorée")
            return
        fichiers = [
            e["path"]
            for e in json.loads(texte).get("tree", [])
            if e.get("type") == "blob"
            and e["path"] in voulus
            and e["path"].lower().endswith(EXTENSIONS_FICHIERS)
            and e.get("size", 0) <= TAILLE_MAX
        ][:MAX_FICHIERS_DEPOT]
        for absent in sorted(voulus - set(fichiers)):
            self.avertissements.append(f"{source['nom']} : fichier « {absent} » introuvable ou trop gros, à vérifier")
        total = nouveaux = 0
        for chemin in fichiers:
            brut = f"https://raw.githubusercontent.com/{depot}/{urllib.parse.quote(branche)}/{urllib.parse.quote(chemin)}"
            statut, contenu = self.get(brut)
            if statut != 200:
                continue
            page = f"https://github.com/{depot}/blob/{branche}/{chemin}"
            detail, entete = lignes_detaillees(contenu) if chemin.lower().endswith(".csv") else ([], [])
            if detail:
                motifs: dict[str, int] = {}
                for d in detail:
                    total += 1
                    infos = {k: d.get(k, "") for k in ("nom", "motif", "dateSource")}
                    nouveaux += self.preuves.ajouter("chromium", d["id"], source["id"], "signalement", self.date, page, infos)
                    motif = d.get("motif") or "(sans motif)"
                    motifs[motif] = motifs.get(motif, 0) + 1
                principaux = sorted(motifs.items(), key=lambda x: (-x[1], x[0]))[:15]
                self.journal.append(
                    f"{source['nom']} — {chemin} : colonnes {', '.join(entete)} ; motifs : "
                    + ", ".join(f"{m} ({n})" for m, n in principaux)
                )
            else:
                if entete:
                    self.avertissements.append(
                        f"{source['nom']} — {chemin} : aucune colonne d'identifiant reconnue ({abreger(', '.join(entete), 200)}), extraction simple"
                    )
                for i in ids_chromium(contenu):
                    total += 1
                    nouveaux += self.preuves.ajouter("chromium", i, source["id"], "signalement", self.date, page)
            time.sleep(self.pause / 4)
        self.journal.append(
            f"{source['nom']} ({depot}, licence : {licence}) : {len(fichiers)} fichier(s), {total} identifiant(s), {nouveaux} nouvelle(s) preuve(s)"
        )
        # GitHub ne reconnaît pas les licences de données mixtes (ex. CC BY
        # pour les données, MIT pour le code) : `licenceVerifiee` note une
        # vérification manuelle du fichier LICENSE et fait taire l'alerte.
        if licence in ("aucune", "NOASSERTION") and not source.get("licenceVerifiee"):
            self.avertissements.append(
                f"{source['nom']} : licence {licence} — source gardée en confiance faible (verdict « risquée » au plus)"
            )

    def boutique_chrome(self, source: dict) -> None:
        candidats = [i for i in self.preuves.ids("chromium") if not self.preuves.a_signal("chromium", i, "retiree-boutique")]
        retirees = presentes = indetermines = 0
        titres: dict[str, int] = {}
        for i in candidats[: self.max_boutique]:
            url = f"https://chromewebstore.google.com/detail/{i}"
            statut, _corps = self.get(url)
            if statut == 404:
                retirees += self.preuves.ajouter("chromium", i, source["id"], "retiree-boutique", self.date, url)
            elif statut == 200:
                presentes += 1
                # La boutique répond peut-être 200 même pour une fiche retirée :
                # on relève le titre pour trouver un critère fiable avant de
                # s'en servir comme preuve.
                titre = titre_page(_corps)
                titres[titre] = titres.get(titre, 0) + 1
            else:
                indetermines += 1
            time.sleep(self.pause)
        self.journal.append(
            f"Chrome Web Store : {min(len(candidats), self.max_boutique)} vérifiée(s) sur {len(candidats)} ; "
            f"{retirees} retirée(s), {presentes} encore présente(s), {indetermines} indéterminée(s)"
        )
        generiques = sum(n for t, n in titres.items() if t in TITRES_GENERIQUES)
        if presentes:
            self.journal.append(
                f"Chrome Web Store (diagnostic) : {generiques} page(s) au titre générique sur {presentes} réponse(s) 200"
                " (fiche retirée probable, non comptée comme preuve)"
            )
        if indetermines and not (retirees or presentes):
            self.avertissements.append("Chrome Web Store : aucune réponse exploitable (format de la boutique changé ?)")

    def mozilla(self, source: dict) -> None:
        bloquees = 0
        ids = self.preuves.ids("firefox")
        for guid in ids:
            url = f"https://addons.mozilla.org/api/v5/blocklist/block/{urllib.parse.quote(guid, safe='')}/"
            statut, _ = self.get(url)
            if statut == 200:
                bloquees += self.preuves.ajouter("firefox", guid, source["id"], "signalement", self.date, url)
            time.sleep(self.pause)
        self.journal.append(f"Mozilla : {len(ids)} extension(s) Firefox vérifiée(s), {bloquees} nouvellement bloquée(s)")

    def executer(self) -> None:
        etapes: Iterable[tuple[str, Callable[[], None]]] = [("rapports", self.rapports_chercheurs)]
        for s in self.sources.values():
            if not s.get("actif", True):
                continue
            t = s.get("type")
            if t == "depot-github":
                etapes = [*etapes, (s["id"], lambda s=s: self.depot_github(s))]
        for s in self.sources.values():
            if s.get("actif", True) and s.get("type") == "boutique":
                etapes = [*etapes, (s["id"], lambda s=s: self.boutique_chrome(s))]
            if s.get("actif", True) and s.get("type") == "mozilla":
                etapes = [*etapes, (s["id"], lambda s=s: self.mozilla(s))]
        for nom, etape in etapes:
            try:
                etape()
            except Exception as e:  # une source ne fait jamais échouer la collecte
                self.avertissements.append(f"{nom} : erreur inattendue ({type(e).__name__})")

    def ecrire(self) -> None:
        self.preuves.ecrire()
        self.chemin_rapports.write_text(json.dumps(self.rapports, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    # --- compte rendu --------------------------------------------------------

    def compte_rendu(self, verdicts: str = "") -> str:
        ajouts = self.preuves.ajouts
        signalements = [p for p in ajouts if p["signal"] == "signalement"]
        lignes = [f"## Collecte du {self.date}", ""]
        alertes = []
        vus = sorted({p["id"] for p in signalements if p["id"] in self.vigilance})
        for i in vus:
            alertes.append(f"- **Extension très répandue citée** : {self.vigilance[i]} (`{i}`) — vérifier la preuve avant de fusionner")
        # Une source forte suffit pour « À retirer » : chaque identifiant se relit.
        for p in [p for p in signalements if self.sources.get(p["source"], {}).get("confiance") == "forte"][:50]:
            nom = abreger(p.get("nom") or "nom inconnu")
            alertes.append(f"- **Passera « À retirer »** : {nom} (`{p['id']}`), [preuve]({p['url']})")
        if len(signalements) > SEUIL_GROS_LOT:
            alertes.append(f"- **Gros lot** : {len(signalements)} nouveaux signalements (seuil {SEUIL_GROS_LOT})")
        if alertes:
            lignes += ["### ⚠ Relecture approfondie", "", *alertes, ""]
        lignes += ["### Sources", "", *[f"- {abreger(j)}" for j in self.journal], ""]
        if self.preuves.rafraichies or self.preuves.completees:
            lignes += [
                f"Preuves existantes revues dans leur source : {self.preuves.rafraichies} rafraîchie(s) "
                f"(plus de {RAFRAICHIR_JOURS} jours), {self.preuves.completees} complétée(s) (nom, motif, date).",
                "",
            ]
        if self.avertissements:
            lignes += ["### Avertissements", "", *[f"- {abreger(a)}" for a in self.avertissements], ""]
        if verdicts:
            lignes += ["### Base qui serait publiée", "", "```", verdicts.strip(), "```", ""]
        if signalements:
            lignes += ["### Nouveaux signalements", "", "| Identifiant | Source | Preuve |", "|---|---|---|"]
            for p in signalements[:150]:
                nom = self.sources.get(p["source"], {}).get("nom", p["source"])
                lignes.append(f"| `{p['id']}` | {nom} | [lien]({p['url']}) |")
            if len(signalements) > 150:
                lignes.append(f"| … | {len(signalements) - 150} de plus | |")
            lignes.append("")
        relecture = [
            "### Relecture",
            "",
            "- Ouvrir quelques preuves, surtout pour les sources nouvelles et les extensions très répandues.",
            "- Un identifiant cité à tort : ajouter une ligne à `reputation/exceptions.jsonl` dans cette PR.",
            "- La fusion déclenche la signature et la publication (workflow « Base de réputation : publication »).",
        ]
        fin = "\n".join(relecture) + "\n"
        rendu = "\n".join([*lignes, fin])
        if len(rendu) > RENDU_MAX:
            # Coupé à une fin de ligne ; les consignes de relecture restent.
            note = "\n\n**Compte rendu coupé** : trop long pour GitHub. Le détail est dans les fichiers modifiés.\n\n"
            debut = "\n".join(lignes)[: RENDU_MAX - len(note) - len(fin)]
            rendu = debut.rpartition("\n")[0] + note + fin
        return rendu


def main(argv: list[str]) -> int:
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("--racine", type=Path, default=Path(__file__).resolve().parents[2])
    a.add_argument("--date", default=dt.date.today().isoformat())
    a.add_argument("--compte-rendu", type=Path, required=True)
    a.add_argument("--verdicts", type=Path, help="sortie de `publier-base compiler`, ajoutée au compte rendu")
    a.add_argument("--max-boutique", type=int, default=300)
    a.add_argument("--rendu-seul", action="store_true", help="ne collecte pas : réécrit seulement le compte rendu")
    args = a.parse_args(argv)
    c = Collecte(args.racine, args.date, telecharger, max_boutique=args.max_boutique)
    etat = args.compte_rendu.with_suffix(".etat.json")
    if args.rendu_seul:
        e = json.loads(etat.read_text(encoding="utf-8"))
        c.journal, c.avertissements, c.preuves.ajouts = e["journal"], e["avertissements"], e["ajouts"]
        c.preuves.rafraichies, c.preuves.completees = e.get("rafraichies", 0), e.get("completees", 0)
    else:
        c.executer()
        c.ecrire()
        etat.write_text(
            json.dumps(
                {
                    "journal": c.journal,
                    "avertissements": c.avertissements,
                    "ajouts": c.preuves.ajouts,
                    "rafraichies": c.preuves.rafraichies,
                    "completees": c.preuves.completees,
                },
                ensure_ascii=False,
            ),
            encoding="utf-8",
        )
    verdicts = args.verdicts.read_text(encoding="utf-8") if args.verdicts and args.verdicts.exists() else ""
    args.compte_rendu.write_text(c.compte_rendu(verdicts), encoding="utf-8")
    print(f"{len(c.preuves.ajouts)} nouvelle(s) preuve(s), {len(c.avertissements)} avertissement(s)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
