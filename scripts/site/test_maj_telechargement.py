"""Tests de la mise à jour de la fiche de téléchargement.

Lancement : python3 -m unittest discover -s scripts/site
"""

import json
import shutil
import tempfile
import unittest
from pathlib import Path

import maj_telechargement as maj

SHA = "a" * 64
FICHE = (
    '<dd><span data-champ="version">0.0.9</span> · bêta</dd>'
    '<dd><code data-champ="fichier">vieux.exe</code>, <span data-champ="taille">1 Mo</span></dd>'
    '<a class="bouton" data-lien="exe" href="https://example.org/vieux.exe">Télécharger</a>'
    '<dd><code data-champ="sha256">ancienne</code></dd>'
    '<p><code>Get-FileHash .\\<span data-champ="fichier">vieux.exe</span> -Algorithm SHA256</code></p>'
)


class Tests(unittest.TestCase):
    def setUp(self):
        self.racine = Path(tempfile.mkdtemp())
        (self.racine / "en").mkdir()
        for page in maj.PAGES_FICHE:
            (self.racine / page).write_text(FICHE, encoding="utf-8")
        for page in maj.PAGES_NOTES:
            (self.racine / page).write_text('<code data-champ="sha256-v1.2.3">à venir</code>', encoding="utf-8")

    def tearDown(self):
        shutil.rmtree(self.racine)

    def test_mise_a_jour_complete(self):
        problemes = maj.mettre_a_jour(self.racine, "1.2.3", "diwall-1.2.3-windows-x64.exe", 10662912, SHA)
        self.assertEqual(problemes, [])
        fr = (self.racine / "index.html").read_text(encoding="utf-8")
        en = (self.racine / "en/index.html").read_text(encoding="utf-8")
        self.assertIn('data-champ="version">1.2.3<', fr)
        self.assertEqual(fr.count("diwall-1.2.3-windows-x64.exe"), 3)
        lien = "https://github.com/ValentinBertho/Diwall-releases/releases/download/v1.2.3/diwall-1.2.3-windows-x64.exe"
        self.assertIn(f'href="{lien}"', fr)
        self.assertIn(f'href="{lien}"', en)
        self.assertIn("10,2 Mo", fr)
        self.assertIn("10.2 MB", en)
        self.assertIn(SHA, fr)
        self.assertIn(SHA, (self.racine / "versions.html").read_text(encoding="utf-8"))

    def test_derniere_version_ne_recule_pas(self):
        fichier = self.racine / "derniere-version.json"
        fichier.write_text('{ "version": "0.9.0" }\n', encoding="utf-8")
        for version, attendue in (("0.8.9", "0.9.0"), ("0.10.0", "0.10.0"), ("0.9.5", "0.10.0")):
            maj.noter_version(fichier, version)
            self.assertEqual(json.loads(fichier.read_text(encoding="utf-8")), {"version": attendue})

    def test_marqueur_absent_signale(self):
        problemes = maj.mettre_a_jour(self.racine, "2.0.0", "diwall-2.0.0-windows-x64.exe", 1, SHA)
        self.assertEqual(len(problemes), 2)
        self.assertTrue(all("sha256-v2.0.0" in p for p in problemes))

    def test_lien_absent_signale(self):
        page = self.racine / "index.html"
        page.write_text(FICHE.replace('data-lien="exe"', ""), encoding="utf-8")
        problemes = maj.mettre_a_jour(self.racine, "1.2.3", "f.exe", 1, SHA)
        self.assertEqual(problemes, ['index.html : lien data-lien="exe" absent'])

    def test_entrees_refusees(self):
        self.assertTrue(maj.mettre_a_jour(self.racine, "1.2", "f.exe", 1, SHA))
        self.assertTrue(maj.mettre_a_jour(self.racine, "1.2.3", "f.exe", 1, "zz"))
        self.assertTrue(maj.mettre_a_jour(self.racine, "1.2.3", "<b>.exe", 1, SHA))


if __name__ == "__main__":
    unittest.main()
