#!/usr/bin/env python3
"""Met à jour la fiche de téléchargement du site après une release.

Remplace le contenu des éléments marqués `data-champ="…"` des pages du site :

- `version`, `fichier`, `taille`, `sha256` : fiche « Télécharger » (fr/en) ;
- `sha256-vX.Y.Z` : empreinte de la version dans les notes de version.

Les liens marqués `data-lien="exe"` pointent directement vers le fichier de
la release : leur adresse est remplacée aussi.

Écrit aussi le numéro dans `reputation/derniere-version.json`, que la
publication de la liste signée recopie : c'est par elle que les anciennes
versions de Diwall annoncent la nouvelle. Le numéro ne recule jamais.

Dans les pages, le script ne touche qu'au texte entre la balise marquée et la balise
suivante ; il n'ajoute ni ne retire aucun marqueur. Un marqueur attendu mais
absent est signalé (code de sortie 1) pour qu'une release ne laisse jamais
une ancienne empreinte affichée en silence.

Lancé par `.github/workflows/release.yml` (job `site`) ; bibliothèque
standard seulement.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

PAGES_FICHE = ("index.html", "en/index.html")
DEPOT_RELEASES = "https://github.com/ValentinBertho/Diwall-releases/releases/download"
PAGES_NOTES = ("versions.html", "en/releases.html")


def taille_lisible(octets: int, anglais: bool) -> str:
    """Taille en Mo (1 Mo = 1 048 576 octets), une décimale."""
    texte = f"{octets / 1048576:.1f}"
    return f"{texte} MB" if anglais else f"{texte.replace('.', ',')} Mo"


def remplacer(html: str, champ: str, valeur: str) -> tuple[str, int]:
    """Remplace le texte de chaque élément `data-champ="champ"`."""
    motif = re.compile(r'(data-champ="' + re.escape(champ) + r'"[^>]*>)[^<]*(<)')
    return motif.subn(lambda m: m.group(1) + valeur + m.group(2), html)


def remplacer_lien(html: str, adresse: str) -> tuple[str, int]:
    """Remplace l'adresse de chaque lien `data-lien="exe" href="…"`."""
    return re.subn(r'(data-lien="exe" href=")[^"]*(")', lambda m: m.group(1) + adresse + m.group(2), html)


def mettre_a_jour(racine: Path, version: str, fichier: str, octets: int, sha256: str) -> list[str]:
    """Met à jour les pages ; renvoie la liste des problèmes (vide si tout va bien)."""
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        return [f"version invalide : {version}"]
    if not re.fullmatch(r"[0-9a-f]{64}", sha256):
        return ["empreinte SHA-256 invalide"]
    if not re.fullmatch(r"[A-Za-z0-9._-]+", fichier):
        return [f"nom de fichier invalide : {fichier}"]
    problemes = []
    for page in PAGES_FICHE + PAGES_NOTES:
        chemin = racine / page
        html = chemin.read_text(encoding="utf-8")
        anglais = page.startswith("en/")
        if page in PAGES_FICHE:
            champs = {
                "version": version,
                "fichier": fichier,
                "taille": taille_lisible(octets, anglais),
                "sha256": sha256,
            }
        else:
            champs = {f"sha256-v{version}": sha256}
        for champ, valeur in champs.items():
            html, n = remplacer(html, champ, valeur)
            if n == 0:
                problemes.append(f"{page} : marqueur data-champ=\"{champ}\" absent")
        if page in PAGES_FICHE:
            html, n = remplacer_lien(html, f"{DEPOT_RELEASES}/v{version}/{fichier}")
            if n == 0:
                problemes.append(f"{page} : lien data-lien=\"exe\" absent")
        chemin.write_text(html, encoding="utf-8")
    return problemes


def noter_version(chemin: Path, version: str) -> None:
    """Dernière version publiée, sauf si une plus récente est déjà notée."""

    def nombres(v: str) -> tuple[int, ...]:
        return tuple(int(n) for n in v.split("."))

    actuelle = json.loads(chemin.read_text(encoding="utf-8"))["version"]
    if nombres(version) > nombres(actuelle):
        chemin.write_text(f'{{ "version": "{version}" }}\n', encoding="utf-8")


def main(argv: list[str]) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--racine", type=Path, default=Path("site/www"))
    p.add_argument("--derniere-version", type=Path, default=Path("reputation/derniere-version.json"))
    p.add_argument("--version", required=True)
    p.add_argument("--fichier", required=True)
    p.add_argument("--octets", type=int, required=True)
    p.add_argument("--sha256", required=True)
    a = p.parse_args(argv)
    problemes = mettre_a_jour(a.racine, a.version, a.fichier, a.octets, a.sha256.lower())
    for x in problemes:
        print(f"::error::{x}")
    if not problemes:
        noter_version(a.derniere_version, a.version)
    return 1 if problemes else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
