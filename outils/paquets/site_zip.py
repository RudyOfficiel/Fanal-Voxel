#!/usr/bin/env python3
"""Crée l'archive du site statique (site/) jointe à une release FANAL.

L'archive contient le contenu de site/ à la racine : index.html, style.css,
site.js et assets/. Elle est publiée avec le jeu, le launcher, le ZIP portable
et versions.json, pour garder une copie du site correspondant à la release.

Usage :
  python3 outils/paquets/site_zip.py --version 1.3.0 \
      --sortie paquets/Fanal-site-1.3.0.zip
"""
import argparse
import sys
import zipfile
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
SITE = RACINE / "site"


def main() -> int:
    p = argparse.ArgumentParser(description="Archive le site statique pour une release FANAL.")
    p.add_argument("--version", required=True, help="version de la release, par exemple 1.3.0")
    p.add_argument("--sortie", required=True, type=Path, help="fichier ZIP à écrire")
    p.add_argument("--site", type=Path, default=SITE, help="dossier du site (site/ par défaut)")
    args = p.parse_args()

    if not (args.site / "index.html").is_file():
        print(f"site introuvable : {args.site / 'index.html'}", file=sys.stderr)
        return 2

    fichiers = sorted(f for f in args.site.rglob("*") if f.is_file() and f.name != ".DS_Store")
    args.sortie.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(args.sortie, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for fichier in fichiers:
            archive.write(fichier, fichier.relative_to(args.site).as_posix())

    # Contrôle : index.html présent, petites pages à la racine, aucun chemin qui sort.
    with zipfile.ZipFile(args.sortie) as archive:
        noms = archive.namelist()
        if archive.testzip() is not None:
            print("archive du site abîmée", file=sys.stderr)
            return 1
        if "index.html" not in noms or "style.css" not in noms or "site.js" not in noms:
            print("archive du site incomplète (index.html, style.css ou site.js manquant)", file=sys.stderr)
            return 1
        if any(nom.startswith(("/", "\\")) or ".." in nom.split("/") for nom in noms):
            print("chemin interdit dans l'archive du site", file=sys.stderr)
            return 1

    taille = args.sortie.stat().st_size
    print(f"{args.sortie} : {len(fichiers)} fichiers, {taille} octets (site {args.version})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
