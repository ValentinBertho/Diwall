#!/usr/bin/env python3
"""Captures du site : convertit les PNG de la maquette en WebP pour site/www.

Usage :
    npm run build
    DIWALL_TAILLES=site node scripts/maquette/capture.mjs <dossier> 2
    python3 scripts/site/captures.py <dossier>

Chaque plan de la maquette (données fictives de scripts/maquette/pont.js)
donne une image claire et une sombre de 1600 × 1000 px. La page du rapport
exporté n'existe qu'en clair : seul son haut est gardé. Demande Pillow ;
n'est lancé qu'à la main, jamais par la publication.
"""

from __future__ import annotations

import sys
from pathlib import Path

from PIL import Image

# Plan de la maquette → nom de l'image sur le site.
PLANS = {
    "accueil": "accueil",
    "analyse": "analyse",
    "vue-ensemble": "vue-ensemble",
    "aucun-probleme": "tout-va-bien",
    "extensions": "detail-extension",
    "demarrage": "detail-demarrage",
    "systeme": "detail-systeme",
    "acces-distance-guide": "arnaque",
    "revue-desactivation": "revue-desactivation",
    "revue-blocage": "revue-blocage",
    "decisions": "decisions",
    "faux-support": "faux-support",
    "volet-question": "question",
    "detail": "detail",
    "changements": "changements",
    "export-rapport": "export",
    "rapport-ouvert": "rapport-ouvert",
    "contestation": "contestation",
    "menu-options": "menu",
    "rappel": "rappel",
    "tout-effacer": "effacer",
    "mise-a-jour-base": "mise-a-jour-base",
    "parc": "parc",
    "poste-portable": "portable",
    "transparence": "transparence",
}
LARGEUR, HAUTEUR = 1600, 1000


def enregistrer(image: Image.Image, cible: Path) -> None:
    image.convert("RGB").save(cible, "WEBP", quality=80, method=6)


def main(source: Path, cible: Path) -> int:
    cible.mkdir(parents=True, exist_ok=True)
    manquants = []
    for plan, nom in PLANS.items():
        for theme in ("clair", "sombre"):
            png = source / f"{plan}-site-{theme}.png"
            if not png.exists():
                manquants.append(png.name)
                continue
            image = Image.open(png).resize((LARGEUR, HAUTEUR), Image.LANCZOS)
            enregistrer(image, cible / f"{nom}-{theme}.webp")
    # Rapport exporté : page claire en pleine hauteur, on garde le haut.
    png = source / "rapport-exporte-site-clair.png"
    if png.exists():
        image = Image.open(png)
        l = image.width
        haut = image.crop((0, 0, l, round(l * HAUTEUR / LARGEUR)))
        enregistrer(haut.resize((LARGEUR, HAUTEUR), Image.LANCZOS), cible / "rapport-exporte-clair.webp")
    else:
        manquants.append(png.name)
    for m in manquants:
        print(f"absent : {m}", file=sys.stderr)
    return 1 if manquants else 0


if __name__ == "__main__":
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        sys.exit(2)
    racine = Path(__file__).resolve().parents[2]
    sys.exit(main(Path(sys.argv[1]), racine / "site/www/captures"))
