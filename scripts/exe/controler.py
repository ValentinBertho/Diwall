#!/usr/bin/env python3
"""Contrôle un exe Windows avant sa publication, sans l'ouvrir.

- `DependentLoadFlags` vaut 0x800 : ses DLL sont cherchées dans System32,
  jamais dans le dossier de l'exe (voir `src-tauri/build.rs`) ;
- il ne charge pas dès le départ les DLL que cette option ne protège pas ;
- il ne dépend d'aucune DLL à installer à part (Visual C++, WebView2Loader).

Affiche les DLL importées. Avec `--leurres <dossier>`, y écrit un faux
fichier du nom de chaque DLL importée et de chaque DLL de System32 : si
l'exe s'ouvre dans ce dossier, c'est qu'il ne les a pas chargées.

Lancé par `ci.yml` et `release.yml` ; bibliothèque standard seulement.
"""

from __future__ import annotations

import argparse
import os
import struct
import sys
from pathlib import Path

SYSTEM32_SEUL = 0x800
A_INSTALLER = ("vcruntime", "msvcp", "webview2loader")
# Elles renvoient à d'autres DLL (cryptbase, samcli, netutils) que Windows
# cherche dans le dossier de l'exe : à charger après `main` seulement.
A_RETARDER = ("advapi32.dll", "netapi32.dll")
# Position de DependentLoadFlags dans IMAGE_LOAD_CONFIG_DIRECTORY64.
POSITION_INDICATEUR = 78


class ExeInvalide(ValueError):
    """Fichier qui n'est pas un exe Windows 64 bits lisible."""


class Exe:
    def __init__(self, octets: bytes):
        self.o = octets
        try:
            if octets[:2] != b"MZ":
                raise ExeInvalide("en-tête MZ absent")
            pe = self._u32(0x3C)
            if octets[pe : pe + 4] != b"PE\0\0":
                raise ExeInvalide("en-tête PE absent")
            sections = self._u16(pe + 6)
            taille_opt = self._u16(pe + 20)
            opt = pe + 24
            if self._u16(opt) != 0x20B:
                raise ExeInvalide("exe 64 bits attendu")
            self.repertoires = opt + 112
            table = opt + taille_opt
            self.sections = []
            for i in range(sections):
                s = table + 40 * i
                taille_v, adresse, taille, debut = struct.unpack_from("<4I", octets, s + 8)
                self.sections.append((adresse, max(taille_v, taille), debut))
        except struct.error as e:
            raise ExeInvalide(f"fichier tronqué : {e}") from e

    def _u16(self, p: int) -> int:
        return struct.unpack_from("<H", self.o, p)[0]

    def _u32(self, p: int) -> int:
        return struct.unpack_from("<I", self.o, p)[0]

    def _position(self, rva: int) -> int:
        for adresse, taille, debut in self.sections:
            if adresse <= rva < adresse + taille:
                return debut + rva - adresse
        raise ExeInvalide(f"adresse {rva:#x} hors des sections")

    def _repertoire(self, n: int) -> int:
        return self._u32(self.repertoires + 8 * n)

    def _texte(self, rva: int) -> str:
        p = self._position(rva)
        return self.o[p : self.o.index(b"\0", p)].decode("ascii")

    def indicateur_dll(self) -> int:
        """`DependentLoadFlags` ; 0 sans répertoire de configuration."""
        rva = self._repertoire(10)
        return self._u16(self._position(rva) + POSITION_INDICATEUR) if rva else 0

    def dll(self) -> list[str]:
        """DLL importées au démarrage, triées."""
        rva = self._repertoire(1)
        noms = set()
        if rva:
            p = self._position(rva)
            while nom := self._u32(p + 12):
                noms.add(self._texte(nom))
                p += 20
        return sorted(noms, key=str.lower)


def problemes(exe: Exe) -> list[str]:
    p = []
    if exe.indicateur_dll() != SYSTEM32_SEUL:
        p.append(f"DependentLoadFlags vaut {exe.indicateur_dll():#x}, attendu {SYSTEM32_SEUL:#x}")
    p += [f"DLL à installer à part : {d}" for d in exe.dll() if d.lower().startswith(A_INSTALLER)]
    p += [f"DLL à charger plus tard (/DELAYLOAD) : {d}" for d in exe.dll() if d.lower() in A_RETARDER]
    return p


def leurres(importees: list[str], systeme: Path) -> set[str]:
    """Noms des faux fichiers, en minuscules."""
    noms = {f.name.lower() for f in systeme.glob("*.dll")} if systeme.is_dir() else set()
    return noms | {d.lower() for d in importees} | {"webview2loader.dll"}


def main(argv: list[str]) -> int:
    a = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    a.add_argument("exe", type=Path)
    a.add_argument("--leurres", type=Path)
    o = a.parse_args(argv)
    try:
        exe = Exe(o.exe.read_bytes())
        liste, defauts = exe.dll(), problemes(exe)
    except (ExeInvalide, struct.error, ValueError) as e:
        print(f"::error::{o.exe.name} illisible : {e}")
        return 1
    print("DLL importées :", ", ".join(liste))
    if o.leurres:
        noms = leurres(liste, Path(os.environ.get("SystemRoot", "C:/Windows")) / "System32")
        for d in noms:
            (o.leurres / d).write_bytes(b"leurre de test\n")
        print(f"{len(noms)} fausses DLL écrites")
    for d in defauts:
        print(f"::error::{d}")
    return 1 if defauts else 0


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
