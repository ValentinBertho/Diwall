"""Tests du contrôle de l'exe, sur un exe minimal fabriqué ici.

Lancement : python3 -m unittest discover -s scripts/exe
"""

import contextlib
import io
import struct
import tempfile
import unittest
from pathlib import Path

import controler

RVA = 0x1000
DEBUT = 0x400


def exe(indicateur: int, dll: list[str]) -> bytes:
    """Exe 64 bits d'une seule section : configuration, imports, noms."""
    config = bytearray(0x140)
    struct.pack_into("<H", config, controler.POSITION_INDICATEUR, indicateur)
    noms_a = len(config) + 20 * (len(dll) + 1)
    imports, noms = b"", b""
    for d in dll:
        imports += struct.pack("<5I", 0, 0, 0, RVA + noms_a + len(noms), 0)
        noms += d.encode() + b"\0"
    corps = bytes(config) + imports + b"\0" * 20 + noms
    repertoires = [(0, 0)] * 16
    repertoires[1] = (RVA + len(config), len(imports) + 20)
    repertoires[10] = (RVA, len(config))
    opt = struct.pack("<H", 0x20B).ljust(112, b"\0") + b"".join(struct.pack("<2I", *r) for r in repertoires)
    entete = b"MZ".ljust(0x3C, b"\0") + struct.pack("<I", 0x40)
    pe = b"PE\0\0" + struct.pack("<HHIIIHH", 0x8664, 1, 0, 0, 0, len(opt), 0)
    section = b".rdata\0\0" + struct.pack("<4I", len(corps), RVA, len(corps), DEBUT) + b"\0" * 16
    return (entete + pe + opt + section).ljust(DEBUT, b"\0") + corps


class Tests(unittest.TestCase):
    def test_exe_conforme(self):
        e = controler.Exe(exe(0x800, ["version.dll", "KERNEL32.dll"]))
        self.assertEqual(e.dll(), ["KERNEL32.dll", "version.dll"])
        self.assertEqual(controler.problemes(e), [])

    def test_defauts_signales(self):
        e = controler.Exe(exe(0, ["VCRUNTIME140.dll"]))
        self.assertEqual(len(controler.problemes(e)), 2)

    def test_leurres_et_code_de_sortie(self):
        with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(io.StringIO()):
            chemin, piege = Path(d) / "a.exe", Path(d) / "piege"
            piege.mkdir()
            chemin.write_bytes(exe(0x800, ["version.dll"]))
            self.assertEqual(controler.main([str(chemin), "--leurres", str(piege)]), 0)
            self.assertTrue((piege / "version.dll").exists())
            self.assertTrue((piege / "uxtheme.dll").exists())
            chemin.write_bytes(exe(0, []))
            self.assertEqual(controler.main([str(chemin)]), 1)
            chemin.write_bytes(b"MZ")
            self.assertEqual(controler.main([str(chemin)]), 1)


if __name__ == "__main__":
    unittest.main()
