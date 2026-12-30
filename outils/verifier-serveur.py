#!/usr/bin/env python3
"""Vérifie que le paquet serveur `fanal` reste sans dépendance graphique ni audio réelle.

Interroge le graphe Cargo réel (`cargo tree -p fanal --locked --prefix none`), pas une
recherche textuelle dans les sources : si `wgpu`, `winit`, `cpal`, `alsa-sys`,
`fanal-render`, `png` ou `pollster` atteint `fanal` (directement ou par transitivité), le
script échoue avec le code 1. Code 0 sinon.

Usage : python3 outils/verifier-serveur.py
Prérequis : `cargo` dans le PATH (le verrou `Cargo.lock` est respecté).
"""

from __future__ import annotations

import shutil
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parents[1]
INTERDITES = ("wgpu", "winit", "cpal", "alsa-sys", "fanal-render", "png", "pollster")


def main() -> int:
    cargo = shutil.which("cargo")
    if cargo is None:
        print("ERREUR : cargo introuvable dans le PATH", file=sys.stderr)
        return 1
    res = subprocess.run(
        [cargo, "tree", "-p", "fanal", "--locked", "--prefix", "none"],
        cwd=RACINE,
        capture_output=True,
        text=True,
    )
    if res.returncode != 0:
        print("ERREUR : cargo tree a échoué :", file=sys.stderr)
        print(res.stderr.strip(), file=sys.stderr)
        return 1
    paquets: set[str] = set()
    for ligne in res.stdout.splitlines():
        ligne = ligne.strip()
        if ligne:
            paquets.add(ligne.split(" ", 1)[0])
    presentes = sorted(p for p in INTERDITES if p in paquets)
    if presentes:
        print(
            "ERREUR : le graphe de `fanal` contient des dépendances interdites : "
            + ", ".join(presentes),
            file=sys.stderr,
        )
        return 1
    print(
        f"Serveur OK : graphe de fanal sans dépendance graphique/audio réelle "
        f"({len(paquets)} paquets, interdits absents : {', '.join(INTERDITES)})."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
