"""Tests de la collecte, sans réseau (faux téléchargement).

Lancement : python3 -m unittest discover -s scripts/base
"""

import json
import shutil
import tempfile
import unittest
from pathlib import Path

import collecter

A = "a" * 32
B = "b" * 32
UBO = "cjpalhdlnbpafiamejdnhcphjbkeiagm"


def depot_de_test() -> Path:
    racine = Path(tempfile.mkdtemp())
    rep = racine / "reputation"
    (rep / "preuves").mkdir(parents=True)
    (rep / "sources.json").write_text(
        json.dumps(
            [
                {"id": "koi", "nom": "Koi", "confiance": "forte", "type": "rapport"},
                {"id": "liste", "nom": "Liste", "confiance": "faible", "type": "depot-github", "depot": "x/y", "fichiers": ["data/ids.csv"]},
                {"id": "boutique", "nom": "Boutique", "confiance": "faible", "type": "boutique"},
            ]
        ),
        encoding="utf-8",
    )
    (rep / "rapports.json").write_text(
        json.dumps(
            [
                {"url": "https://ex/rapport", "source": "koi", "traite": False},
                {"url": "https://ex/panne", "source": "koi", "traite": False},
            ]
        ),
        encoding="utf-8",
    )
    (rep / "vigilance.json").write_text(json.dumps({"chromium": {UBO: "uBlock Origin"}}), encoding="utf-8")
    return racine


class FauxReseau:
    def __init__(self, pages: dict):
        self.pages = pages
        self.appels: list[str] = []

    def __call__(self, url: str):
        self.appels.append(url)
        return self.pages.get(url, (404, ""))


class Tests(unittest.TestCase):
    def setUp(self):
        self.racine = depot_de_test()

    def tearDown(self):
        shutil.rmtree(self.racine)

    def collecte(self, pages):
        return collecter.Collecte(self.racine, "2026-12-15", FauxReseau(pages), pause=0)

    def test_ids(self):
        texte = f"chrome.google.com/webstore/detail/nom/{A} et {A.upper()} puis {B}x et {'q' * 32}"
        self.assertEqual(collecter.ids_chromium(texte), [A])

    def test_rapport_puis_deduplication_et_reprise(self):
        pages = {
            "https://ex/rapport": (200, f"<li>{A}</li><li>{UBO}</li>"),
            "https://chromewebstore.google.com/detail/" + A: (404, ""),
            "https://chromewebstore.google.com/detail/" + UBO: (200, "ok"),
        }
        c = self.collecte(pages)
        c.executer()
        c.ecrire()
        lignes = (self.racine / "reputation/preuves/chromium.jsonl").read_text().splitlines()
        signaux = sorted((json.loads(l)["id"], json.loads(l)["signal"]) for l in lignes)
        self.assertEqual(signaux, [(A, "retiree-boutique"), (A, "signalement"), (UBO, "signalement")])
        rapports = json.loads((self.racine / "reputation/rapports.json").read_text())
        self.assertTrue(rapports[0]["traite"])
        self.assertFalse(rapports[1]["traite"])  # en panne : réessayé plus tard
        rendu = c.compte_rendu()
        self.assertIn("Extension très répandue citée", rendu)
        self.assertIn("inaccessible", rendu)
        self.assertIn("dépôt inaccessible", rendu)

        # Seconde collecte : rien de nouveau, le retrait n'est pas revérifié.
        reseau = FauxReseau(pages)
        c2 = collecter.Collecte(self.racine, "2026-12-22", reseau, pause=0)
        c2.executer()
        self.assertEqual(c2.preuves.ajouts, [])
        self.assertNotIn("https://chromewebstore.google.com/detail/" + A, reseau.appels)

    def test_depot_github_et_licence(self):
        pages = {
            "https://api.github.com/repos/x/y": (200, json.dumps({"default_branch": "main", "license": None})),
            "https://api.github.com/repos/x/y/git/trees/main?recursive=1": (
                200,
                json.dumps(
                    {
                        "tree": [
                            {"type": "blob", "path": "data/ids.csv", "size": 10},
                            {"type": "blob", "path": "themes.csv", "size": 10},
                            {"type": "blob", "path": "a.png", "size": 1},
                        ]
                    }
                ),
            ),
            "https://raw.githubusercontent.com/x/y/main/data/ids.csv": (200, f"id\n{B}\n"),
            "https://raw.githubusercontent.com/x/y/main/themes.csv": (200, f"id\n{A}\n"),
        }
        c = self.collecte(pages)
        c.executer()
        self.assertIn(("chromium", B, "liste", "signalement"), c.preuves.cles)
        # Seuls les fichiers listés dans sources.json sont lus.
        self.assertNotIn(("chromium", A, "liste", "signalement"), c.preuves.cles)
        self.assertTrue(any("licence aucune" in a for a in c.avertissements))

    def test_titre_page(self):
        self.assertEqual(collecter.titre_page("<html><TITLE>\n Ext  - Chrome Web Store</TITLE>"), "Ext - Chrome Web Store")
        self.assertEqual(collecter.titre_page("sans titre"), "")

    def test_diagnostic_boutique_sans_preuve(self):
        pages = {
            "https://ex/rapport": (200, f"Voir {A} et {B}."),
            "https://chromewebstore.google.com/detail/" + A: (200, "<title>Chrome Web Store</title>"),
            "https://chromewebstore.google.com/detail/" + B: (200, "<title>Outil - Chrome Web Store</title>"),
        }
        c = self.collecte(pages)
        c.executer()
        # Un titre générique est relevé, mais n'est pas (encore) une preuve de retrait.
        self.assertFalse(any(cle[3] == "retiree-boutique" for cle in c.preuves.cles))
        self.assertTrue(any("1 page(s) au titre générique sur 2" in j for j in c.journal))

    def test_licence_verifiee_sans_alerte(self):
        sources = json.loads((self.racine / "reputation" / "sources.json").read_text(encoding="utf-8"))
        sources[1]["licenceVerifiee"] = "CC-BY-4.0"
        (self.racine / "reputation" / "sources.json").write_text(json.dumps(sources), encoding="utf-8")
        pages = {
            "https://api.github.com/repos/x/y": (200, json.dumps({"default_branch": "main", "license": {"spdx_id": "NOASSERTION"}})),
            "https://api.github.com/repos/x/y/git/trees/main?recursive=1": (200, json.dumps({"tree": []})),
        }
        c = self.collecte(pages)
        c.executer()
        self.assertFalse(any("licence NOASSERTION" in a for a in c.avertissements))

    def test_une_source_qui_plante_ne_bloque_pas(self):
        def reseau(url):
            raise RuntimeError("panne")

        c = collecter.Collecte(self.racine, "2026-12-15", reseau, pause=0)
        c.executer()
        self.assertTrue(c.avertissements)


if __name__ == "__main__":
    unittest.main()
