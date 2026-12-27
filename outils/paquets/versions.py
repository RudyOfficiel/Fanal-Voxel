#!/usr/bin/env python3
"""Met à jour le manifeste versions.json d'une release FANAL.

Usage :
  python3 outils/paquets/versions.py --tag v1.2.0 --version 1.2.0 \
      --zip target/paquets/Fanal-1.2.0-windows-x64.zip \
      --launcher paquets/Fanal-Launcher-Windows.exe \
      --base versions.json --sortie versions.json

Le manifeste sert au launcher pour lister les versions, afficher leurs notes
et vérifier le ZIP portable (taille et SHA-256). Il porte aussi le bloc
`launcher` (version, taille et SHA-256 de Fanal-Launcher-Windows.exe) pour que
le launcher sache s'il est à jour. Le script garde les versions déjà présentes,
remplace celle du tag courant et trie de la plus récente à la plus ancienne.
"""
import argparse
import hashlib
import json
import re
import sys
from datetime import datetime, timezone
from pathlib import Path


def section_versions(texte: str) -> dict[str, tuple[str, str]]:
    """Extrait {version: (titre, notes en texte simple)} de VERSIONS.md."""
    sections: dict[str, tuple[str, str]] = {}
    titre = None
    version = None
    lignes: list[str] = []

    def enregistrer() -> None:
        nonlocal titre, version, lignes
        if version is None:
            return
        notes = nettoyer("\n".join(lignes)).strip()
        sections[version] = (titre or f"Version {version}", notes)

    for brute in texte.splitlines():
        m = re.match(r"^##\s+(v\d+\.\d+\.\d+)\s*(?:—|-)\s*(.+?)\s*$", brute)
        if m:
            enregistrer()
            version = m.group(1)[1:]
            titre = m.group(2).strip()
            lignes = []
        elif version is not None:
            if brute.startswith("## "):
                enregistrer()
                version = None
                titre = None
                lignes = []
            else:
                lignes.append(brute)
    enregistrer()
    return sections


def nettoyer(markdown: str) -> str:
    """Retire la mise en forme Markdown pour un affichage texte dans le launcher."""
    out: list[str] = []
    for brute in markdown.splitlines():
        ligne = brute.strip()
        if not ligne:
            if out and out[-1] != "":
                out.append("")
            continue
        ligne = ligne.replace("**", "").replace("`", "")
        ligne = re.sub(r"^\s*[-*]\s+", "- ", ligne)
        ligne = re.sub(r"^\s*\d+\.\s+", "- ", ligne)
        ligne = re.sub(r"\s+", " ", ligne).strip()
        if ligne:
            out.append(ligne)
    while out and out[-1] == "":
        out.pop()
    return "\n".join(out)


def cle_version(v: str) -> tuple[int, ...]:
    nums = re.findall(r"\d+", v)
    return tuple(int(n) for n in nums) or (0,)


def main() -> int:
    p = argparse.ArgumentParser(description="Met à jour versions.json pour une release FANAL.")
    p.add_argument("--tag", required=True, help="tag Git, par exemple v1.2.0")
    p.add_argument("--version", help="numéro sans « v » (déduit du tag si absent)")
    p.add_argument("--zip", required=True, type=Path, help="ZIP portable Windows x64")
    p.add_argument("--base", type=Path, help="versions.json existant (facultatif)")
    p.add_argument("--sortie", required=True, type=Path, help="versions.json à écrire")
    p.add_argument("--depot", default="RudyOfficiel/Fanal-Voxel", help="dépôt GitHub owner/nom")
    p.add_argument("--versions-md", default="VERSIONS.md", type=Path)
    p.add_argument("--date", default=datetime.now(timezone.utc).date().isoformat())
    p.add_argument("--canal", default="stable")
    p.add_argument("--launcher", type=Path, help="Fanal-Launcher-Windows.exe publié dans la release")
    p.add_argument("--launcher-version", help="version du launcher (sinon lue dans launcher/Cargo.toml)")
    p.add_argument("--launcher-toml", type=Path, default=Path("launcher/Cargo.toml"))
    p.add_argument("--titre", help="titre forcé (sinon lu dans VERSIONS.md)")
    p.add_argument("--notes", type=Path, help="fichier texte de notes forcé")
    args = p.parse_args()

    version = (args.version or args.tag.lstrip("v")).strip()
    if not re.fullmatch(r"\d+\.\d+\.\d+", version):
        print(f"version invalide : {version}", file=sys.stderr)
        return 2
    if not args.zip.is_file():
        print(f"ZIP introuvable : {args.zip}", file=sys.stderr)
        return 2

    donnees = args.zip.read_bytes()
    sha = hashlib.sha256(donnees).hexdigest()
    nom = args.zip.name
    url = f"https://github.com/{args.depot}/releases/download/{args.tag}/{nom}"

    sections = section_versions(args.versions_md.read_text(encoding="utf-8")) if args.versions_md.is_file() else {}
    titre, notes = sections.get(version, (f"Version {version}", ""))
    if args.titre:
        titre = args.titre
    if args.notes:
        notes = nettoyer(args.notes.read_text(encoding="utf-8"))
    if not notes:
        notes = f"Nouvelle version {version} de FANAL."

    manifeste = {"schema": 1, "updated": args.date, "versions": []}
    if args.base and args.base.is_file():
        try:
            ancien = json.loads(args.base.read_text(encoding="utf-8"))
            if isinstance(ancien, dict) and isinstance(ancien.get("versions"), list):
                manifeste = ancien
                manifeste["schema"] = 1
        except (OSError, json.JSONDecodeError) as e:
            print(f"avertissement : {args.base} illisible ({e}), manifeste recréé", file=sys.stderr)
    manifeste["updated"] = args.date
    if args.launcher:
        if not args.launcher.is_file():
            print(f"launcher introuvable : {args.launcher}", file=sys.stderr)
            return 2
        lv = (args.launcher_version or "").strip()
        if not lv:
            if not args.launcher_toml.is_file():
                print(f"version du launcher introuvable : {args.launcher_toml}", file=sys.stderr)
                return 2
            m = re.search(
                r'^version\s*=\s*"([^"]+)"',
                args.launcher_toml.read_text(encoding="utf-8"),
                re.MULTILINE,
            )
            lv = m.group(1).strip() if m else ""
        if not re.fullmatch(r"\d+\.\d+\.\d+", lv):
            print(f"version du launcher invalide : {lv}", file=sys.stderr)
            return 2
        ldonnees = args.launcher.read_bytes()
        manifeste["launcher"] = {
            "version": lv,
            "file": args.launcher.name,
            "url": f"https://github.com/{args.depot}/releases/download/{args.tag}/{args.launcher.name}",
            "size": len(ldonnees),
            "sha256": hashlib.sha256(ldonnees).hexdigest(),
        }
    versions = [v for v in manifeste.get("versions", []) if v.get("version") != version]
    versions.append(
        {
            "version": version,
            "tag": args.tag,
            "date": args.date,
            "title": titre,
            "channel": args.canal,
            "notes": notes,
            "windows_x64": {
                "file": nom,
                "url": url,
                "size": len(donnees),
                "sha256": sha,
            },
        }
    )
    versions.sort(key=lambda v: cle_version(str(v.get("version", "0"))), reverse=True)
    manifeste["versions"] = versions

    args.sortie.parent.mkdir(parents=True, exist_ok=True)
    args.sortie.write_text(json.dumps(manifeste, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{args.sortie} : {len(versions)} version(s), {version} ({len(donnees)} octets, sha256 {sha[:12]}…)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
