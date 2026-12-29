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
        self.assertEqual(rendu.count("Passera « À retirer »"), 2)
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

    def test_csv_detaille(self):
        texte = (
            "extension_id,name,reason,source,date_added\n"
            f"{A},Mauvais Outil,Malware: data theft,report,2024-03-05T10:00:00Z\n"
            "pas-un-id,X,Y,Z,2024-01-01\n"
            f"{B.upper()},  Autre   nom ,Adware,store,date inconnue\n"
        )
        lignes, entete = collecter.lignes_detaillees(texte)
        self.assertEqual(entete[0], "extension_id")
        self.assertEqual([l["id"] for l in lignes], [A, B])
        self.assertEqual(lignes[0]["motif"], "Malware: data theft")
        self.assertEqual(lignes[0]["dateSource"], "2024-03-05")
        self.assertEqual(lignes[1]["nom"], "Autre nom")
        self.assertEqual(lignes[1]["dateSource"], "")
        # Sans colonne d'identifiant reconnue : liste vide, extraction simple.
        self.assertEqual(collecter.lignes_detaillees("foo,bar\n1,2\n")[0], [])

    def test_csv_avec_marqueur_utf8(self):
        lignes, entete = collecter.lignes_detaillees(f"\ufeffextension_id,name,reason\n{A},Outil,Malware\n")
        self.assertEqual(entete[0], "extension_id")
        self.assertEqual((lignes[0]["id"], lignes[0]["motif"]), (A, "Malware"))

    def test_csv_liste_sur_une_ligne(self):
        # Format de Malicious-Extensions.csv depuis décembre 2026 : tous les
        # identifiants sur une ligne, sans en-tête.
        alphabet = "abcdefghijklmnop"
        ids = [f"{'a' * 28}{alphabet[n >> 12 & 15]}{alphabet[n >> 8 & 15]}{alphabet[n >> 4 & 15]}{alphabet[n & 15]}" for n in range(9000)]
        pages = {
            "https://api.github.com/repos/x/y": (200, json.dumps({"default_branch": "main", "license": {"spdx_id": "MIT"}})),
            "https://api.github.com/repos/x/y/git/trees/main?recursive=1": (
                200,
                json.dumps({"tree": [{"type": "blob", "path": "data/ids.csv", "size": 10}]}),
            ),
            "https://raw.githubusercontent.com/x/y/main/data/ids.csv": (200, ",".join(ids)),
        }
        c = self.collecte(pages)
        c.max_boutique = 0
        c.executer()
        self.assertEqual(len(c.preuves.ajouts), 9000)
        self.assertFalse(any("colonne" in a for a in c.avertissements))
        self.assertLess(len(c.compte_rendu()), collecter.RENDU_MAX)

    def test_compte_rendu_borne(self):
        c = self.collecte({})
        c.avertissements = ["x" * 300_000]
        rendu = c.compte_rendu()
        self.assertLess(len(rendu), 5_000)
        self.assertNotIn("Compte rendu coupé", rendu)
        c.journal = ["mot " * 200] * 500
        rendu = c.compte_rendu("verdict\n" * 10)
        self.assertLessEqual(len(rendu), collecter.RENDU_MAX)
        self.assertIn("Compte rendu coupé", rendu)
        self.assertIn("### Relecture", rendu)  # les consignes restent

    def test_preuve_existante_completee_puis_rafraichie(self):
        preuves = collecter.Preuves(self.racine / "reputation" / "preuves")
        self.assertTrue(preuves.ajouter("chromium", A, "liste", "signalement", "2026-01-01", "u"))
        # Revue 30 jours plus tard avec un motif : complétée, pas rafraîchie.
        self.assertFalse(preuves.ajouter("chromium", A, "liste", "signalement", "2026-01-31", "u", {"motif": "Adware"}))
        self.assertEqual((preuves.completees, preuves.rafraichies), (1, 0))
        ligne = preuves.lignes["chromium"][0]
        self.assertEqual(ligne["motif"], "Adware")
        self.assertNotIn("vu", ligne)
        self.assertEqual(ligne["date"], "2026-01-01")
        # Revue plus de 90 jours après : rafraîchie.
        preuves.ajouter("chromium", A, "liste", "signalement", "2026-04-15", "u", {"motif": "Adware"})
        self.assertEqual(ligne["vu"], "2026-04-15")
        # Puis pas avant 90 jours après ce rafraîchissement.
        preuves.ajouter("chromium", A, "liste", "signalement", "2026-05-15", "u")
        self.assertEqual(ligne["vu"], "2026-04-15")
        self.assertEqual(preuves.rafraichies, 1)

    def test_depot_avec_csv_detaille(self):
        sources = json.loads((self.racine / "reputation" / "sources.json").read_text(encoding="utf-8"))
        sources[1]["fichiers"] = ["detail.csv"]
        (self.racine / "reputation" / "sources.json").write_text(json.dumps(sources), encoding="utf-8")
        pages = {
            "https://api.github.com/repos/x/y": (200, json.dumps({"default_branch": "main", "license": None})),
            "https://api.github.com/repos/x/y/git/trees/main?recursive=1": (
                200,
                json.dumps({"tree": [{"type": "blob", "path": "detail.csv", "size": 10}]}),
            ),
            "https://raw.githubusercontent.com/x/y/main/detail.csv": (200, f"id,name,reason,date\n{B},Outil,Spyware,2025-01-02\n"),
        }
        c = self.collecte(pages)
        c.executer()
        ligne = next(p for p in c.preuves.lignes["chromium"] if p["id"] == B and p["source"] == "liste")
        self.assertEqual((ligne["nom"], ligne["motif"], ligne["dateSource"]), ("Outil", "Spyware", "2025-01-02"))
        self.assertTrue(any("motifs : Spyware (1)" in j for j in c.journal))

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
