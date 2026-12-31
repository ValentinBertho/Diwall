"""La publication attend la CI complète, rejouée sur le commit du tag.

Contrôle le texte des workflows : la bibliothèque standard ne lit pas le YAML.
"""

import re
import unittest
from pathlib import Path

WORKFLOWS = Path(__file__).parents[2] / ".github" / "workflows"


def job(texte: str, nom: str) -> str:
    """Corps d'un job, commentaires exclus."""
    texte = "\n".join(l for l in texte.splitlines() if not l.lstrip().startswith("#"))
    trouve = re.search(rf"^  {nom}:\n((?:    .*\n|\n)+)", texte + "\n", re.M)
    assert trouve, nom
    return trouve[1]


class Publication(unittest.TestCase):
    def setUp(self):
        self.release = (WORKFLOWS / "release.yml").read_text(encoding="utf-8")

    def test_ci_rejouee_sur_le_commit_du_tag(self):
        self.assertIn("uses: ./.github/workflows/ci.yml", job(self.release, "ci"))
        ci = (WORKFLOWS / "ci.yml").read_text(encoding="utf-8")
        self.assertRegex(ci, r"(?m)^  workflow_call:")

    def test_rien_n_est_signe_ni_publie_sans_la_ci(self):
        self.assertRegex(job(self.release, "signer"), r"needs: \[.*\bci\b.*\]")
        publier = job(self.release, "publier")
        self.assertRegex(publier, r"needs: \[.*\bci\b.*\]")
        self.assertIn("&& needs.ci.result == 'success' &&", publier)
        self.assertIn("needs.publier.result == 'success'", job(self.release, "site"))


if __name__ == "__main__":
    unittest.main()
