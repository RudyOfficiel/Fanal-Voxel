#!/usr/bin/env python3
"""Prépare les images du site (site/assets) depuis les captures du dépôt.

Les captures d'origine restent dans captures/ ; le site reçoit des WebP
redimensionnés (ffmpeg, libwebp), l'icône du launcher et l'image de partage.
Usage : python3 outils/site/images.py
"""
import shutil
import subprocess
import sys
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
CAPTURES = RACINE / "captures"
SORTIE = RACINE / "site" / "assets"
DEST = SORTIE / "captures"

# (source dans captures/, nom de sortie, largeur, qualité)
IMAGES = [
    # Accueil et lumière : deux tailles pour les écrans étroits.
    ("v0.21.0-lanternes.png", "lanternes-1600.webp", 1600, 86),
    ("v0.21.0-lanternes.png", "lanternes-960.webp", 960, 84),
    ("v0.15.0-rayons.png", "rayons-1600.webp", 1600, 86),
    ("v0.15.0-rayons.png", "rayons-960.webp", 960, 84),
    # Le monde.
    ("v0.5.0-nef.png", "nef-1280.webp", 1280, 84),
    ("v0.5.0-nef.png", "nef-800.webp", 800, 82),
    ("v0.20.0-hameau-apres.png", "hameau-1280.webp", 1280, 86),
    ("v0.20.0-hameau-apres.png", "hameau-800.webp", 800, 84),
    ("v0.9.0-dessous.png", "dessous-1280.webp", 1280, 84),
    ("v0.9.0-dessous.png", "dessous-800.webp", 800, 82),
    ("v0.13.0-barque.png", "barque-1280.webp", 1280, 86),
    ("v0.13.0-barque.png", "barque-800.webp", 800, 84),
    ("v1.4.3-multijoueur.png", "multijoueur.webp", 960, 90),
    # Galerie (aussi utilisée en grand dans la visionneuse).
    ("v1.0.7-menu.png", "menu.webp", 960, 90),
    ("v1.0.7-creation.png", "creation.webp", 960, 90),
    ("v1.6.0-boussole.png", "boussole.webp", 960, 90),
    ("v1.6.0-carte.png", "carte.webp", 960, 90),
    ("v1.0.7-chargement.png", "chargement.webp", 960, 90),
    ("v1.0.7-reglages.png", "reglages.webp", 960, 90),
    ("v0.12.0-hameau-nuit.png", "hameau-nuit-1280.webp", 1280, 82),
    ("v0.19.0-gobe-lueur.png", "gobe-lueur-1280.webp", 1280, 84),
    ("v0.18.0-chant.png", "chant-1280.webp", 1280, 86),
    ("v0.20.0-hameau-avant.png", "hameau-avant-1280.webp", 1280, 86),
]


def ffmpeg(args: list[str]) -> None:
    commande = ["ffmpeg", "-hide_banner", "-loglevel", "error", "-y", *args]
    resultat = subprocess.run(commande)
    if resultat.returncode != 0:
        raise SystemExit(f"ffmpeg a échoué : {' '.join(commande)}")


def webp(source: Path, sortie: Path, largeur: int, qualite: int) -> None:
    ffmpeg([
        "-i", str(source),
        "-vf", f"scale={largeur}:-2:flags=lanczos",
        "-c:v", "libwebp",
        "-quality", str(qualite),
        "-compression_level", "6",
        "-map_metadata", "-1",
        str(sortie),
    ])


def main() -> int:
    if shutil.which("ffmpeg") is None:
        print("ffmpeg est requis pour préparer les images du site.", file=sys.stderr)
        return 2
    DEST.mkdir(parents=True, exist_ok=True)
    total = 0
    for source, nom, largeur, qualite in IMAGES:
        fichier = CAPTURES / source
        if not fichier.is_file():
            print(f"capture introuvable : {fichier}", file=sys.stderr)
            return 2
        sortie = DEST / nom
        webp(fichier, sortie, largeur, qualite)
        total += sortie.stat().st_size
    # Image de partage 1200 × 630 (recadrée au centre) et icône du launcher.
    ffmpeg([
        "-i", str(CAPTURES / "v0.21.0-lanternes.png"),
        "-vf", "scale=1200:-2:flags=lanczos,crop=1200:630",
        "-q:v", "3",
        "-map_metadata", "-1",
        str(SORTIE / "og.jpg"),
    ])
    icone = RACINE / "outils" / "paquets" / "icone.png"
    for taille in (32, 180):
        ffmpeg([
            "-i", str(icone),
            "-vf", f"scale={taille}:{taille}:flags=neighbor",
            "-map_metadata", "-1",
            str(SORTIE / f"icone-{taille}.png"),
        ])
    shutil.copyfile(icone, SORTIE / "icone.png")
    print(f"{len(IMAGES)} WebP + og.jpg + icônes : {total // 1024} Ko de WebP")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
