#!/usr/bin/env python3
"""Génère la police pixel du site (site/assets/fanal-pixel.ttf) depuis crates/fanal-client/src/font.rs.

La police reprend les glyphes du jeu : capitales de 7 px sur une cellule de
13 px, accents composés, mêmes largeurs que l'interface du launcher. Un pixel
vaut 64 unités et l'em fait 832 unités : la police est nette aux tailles
multiples de 13 px (13, 26, 39, 52, 65…).

Aucune dépendance : les tables TrueType sont écrites à la main.

Usage : python3 outils/site/police.py [--sortie site/assets/fanal-pixel.ttf]
"""
import argparse
import re
import struct
from datetime import datetime, timezone
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
SOURCE = RACINE / "crates" / "fanal-client" / "src" / "font.rs"
SORTIE = RACINE / "site" / "assets" / "fanal-pixel.ttf"

CELL_H = 13
PIXEL = 64
UPM = CELL_H * PIXEL
ASCENT = 10 * PIXEL
DESCENT = 3 * PIXEL
# 27 décembre 2026 00:00:00 UTC, en secondes depuis le 1er janvier 1904 (epoch TrueType).
HORODATAGE = 3878409600


# --------------------------------------------------------------------------
# Lecture de crates/fanal-client/src/font.rs
# --------------------------------------------------------------------------


def decoder_rust(texte: str) -> str:
    """Décode les échappements simples d'une chaîne Rust."""
    table = {"n": "\n", "t": "\t", "\\": "\\", "'": "'", '"': '"'}
    return re.sub(r"\\(.)", lambda m: table.get(m.group(1), m.group(1)), texte)


def bloc(source: str, debut: str) -> str:
    i = source.index(debut) + len(debut)
    return source[i : source.index("];", i)]


def lire_glyphes(source: str) -> dict[str, str]:
    """{caractère: dessin} pour la table G de crates/fanal-client/src/font.rs."""
    glyphes: dict[str, str] = {}
    motif = re.compile(r"\(\s*'((?:\\.|[^'\\])*)'\s*,\s*\"((?:\\.|[^\"\\])*)\"\s*,?\s*\)", re.S)
    for m in motif.finditer(bloc(source, "const G: &[(char, &str)] = &[")):
        glyphes[decoder_rust(m.group(1))] = decoder_rust(m.group(2))
    return glyphes


def lire_accents(source: str) -> dict[str, tuple[str, str]]:
    """{caractère accentué: (base, accent)} pour la table ACC de crates/fanal-client/src/font.rs."""
    accents: dict[str, tuple[str, str]] = {}
    motif = re.compile(
        r"\(\s*'((?:\\.|[^'\\])*)'\s*,\s*'((?:\\.|[^'\\])*)'\s*,\s*'((?:\\.|[^'\\])*)'\s*\)", re.S
    )
    for m in motif.finditer(bloc(source, "const ACC: &[(char, char, char)] = &[")):
        accents[decoder_rust(m.group(1))] = (decoder_rust(m.group(2)), decoder_rust(m.group(3)))
    return accents


def cellules(source: str) -> list[tuple[str, list[list[bool]]]]:
    """Grille de pixels de chaque glyphe, identique à font::glyph du jeu."""
    dessins = lire_glyphes(source)
    accents = lire_accents(source)

    def dessiner(c: str) -> list[list[bool]] | None:
        base, accent = accents.get(c, (c, None))
        lignes = dessins.get(base)
        if lignes is None:
            return None
        rangees = lignes.split("/")
        bw = max((len(r.strip()) for r in rangees), default=1)
        w = max(bw, 3) if accent is not None else bw
        pad = (w - bw) // 2
        grille = [[False] * w for _ in range(CELL_H)]
        for y, rangee in enumerate(rangees):
            for x, ch in enumerate(rangee):
                if ch == "#":
                    grille[y + 3][x + pad] = True
        if accent is not None:
            top = 0 if base.isupper() else 2
            m = (w - 1) // 2
            points = {
                "´": [(1, 0), (0, 1)],
                "`": [(-1, 0), (0, 1)],
                "^": [(0, 0), (-1, 1), (1, 1)],
                "¨": [(-1, 1), (1, 1)],
            }.get(accent, [])
            for dx, dy in points:
                grille[top + dy][max(0, min(w - 1, m + dx))] = True
            if accent == ",":
                grille[10][m] = True
                grille[11][max(0, m - 1)] = True
        return grille

    resultat: list[tuple[str, list[list[bool]]]] = [(" ", [[False] * 3 for _ in range(CELL_H)])]
    for c in list(dessins) + list(accents):
        if any(c == deja for deja, _ in resultat):
            continue
        grille = dessiner(c)
        if grille is not None:
            resultat.append((c, grille))
    return resultat


# --------------------------------------------------------------------------
# Écriture TrueType
# --------------------------------------------------------------------------


def contour(x0: float, y0: float, x1: float, y1: float) -> list[tuple[int, int]]:
    """Rectangle plein, sens horaire en y croissant (convention TrueType)."""
    return [(x0, y0), (x0, y1), (x1, y1), (x1, y0)]


def donnees_glyphe(grille: list[list[bool]]) -> tuple[bytes, int, int, tuple[int, int, int, int]]:
    """Description TrueType simple d'une grille de pixels : un contour par plage pleine."""
    w = len(grille[0]) if grille else 0
    contours: list[list[tuple[int, int]]] = []
    for y, rangee in enumerate(grille):
        x = 0
        while x < w:
            if not rangee[x]:
                x += 1
                continue
            debut = x
            while x < w and rangee[x]:
                x += 1
            haut = (ASCENT // PIXEL - y) * PIXEL
            bas = haut - PIXEL
            contours.append(
                contour(debut * PIXEL, bas, x * PIXEL, haut)
            )
    if not contours:
        return b"", 0, 0, (0, 0, 0, 0)
    points = [p for c in contours for p in c]
    xs = [p[0] for p in points]
    ys = [p[1] for p in points]
    boite = (min(xs), min(ys), max(xs), max(ys))
    out = struct.pack(">hhhhh", len(contours), *boite)
    fins: list[int] = []
    total = -1
    for c in contours:
        total += len(c)
        fins.append(total)
    out += struct.pack(f">{len(fins)}H", *fins)
    out += struct.pack(">H", 0)  # pas d'instructions
    out += bytes([0x01] * len(points))  # point sur courbe, deltas 16 bits
    prec = 0
    for x, _ in points:
        out += struct.pack(">h", x - prec)
        prec = x
    prec = 0
    for _, y in points:
        out += struct.pack(">h", y - prec)
        prec = y
    return out, len(points), len(contours), boite


def table_cmap(correspondances: dict[int, int]) -> bytes:
    """Table cmap format 4 (Unicode BMP), un segment par caractère."""
    codes = sorted(correspondances)
    segments = [(c, c, (correspondances[c] - c) & 0xFFFF) for c in codes]
    segments.append((0xFFFF, 0xFFFF, 1))
    n = len(segments)
    search = 2 * (1 << (n.bit_length() - 1))
    entry = (search // 2).bit_length() - 1
    corps = struct.pack(
        ">HHHHHHH",
        4,
        16 + 8 * n,
        0,
        2 * n,
        search,
        entry,
        2 * n - search,
    )
    corps += struct.pack(f">{n}H", *(s[1] for s in segments))
    corps += struct.pack(">H", 0)
    corps += struct.pack(f">{n}H", *(s[0] for s in segments))
    corps += struct.pack(f">{n}H", *(s[2] for s in segments))
    corps += struct.pack(f">{n}H", *([0] * n))
    return struct.pack(">HHHHI", 0, 1, 3, 1, 12) + corps


def table_name() -> bytes:
    noms = [
        (0, "FANAL, police pixel dessinée par le code du jeu"),
        (1, "Fanal Pixel"),
        (2, "Regular"),
        (3, "FanalPixel-Regular;1.000"),
        (4, "Fanal Pixel Regular"),
        (5, "Version 1.000"),
        (6, "FanalPixel-Regular"),
    ]
    enregistrements = b""
    chaines = b""
    depart = 6 + 12 * len(noms)
    for identifiant, texte in noms:
        donnees = texte.encode("utf-16-be")
        enregistrements += struct.pack(">HHHHHH", 3, 1, 0x0409, identifiant, len(donnees), depart + len(chaines))
        chaines += donnees
    return struct.pack(">HHH", 0, len(noms), depart) + enregistrements + chaines


def table_os2(avance_moyenne: int, dernier: int) -> bytes:
    return struct.pack(
        ">HhHHHhhhhhhhhhhh",
        4,
        avance_moyenne,
        400,
        5,
        0,
        650,
        600,
        0,
        75,
        650,
        600,
        0,
        350,
        50,
        300,
        0,
    ) + bytes(10) + struct.pack(
        ">IIII4sHHHhhhHHIIhhHHH",
        3,  # Latin de base + latin étendu
        0,
        0,
        0,
        b"FANA",
        0x40,  # gras ? non : style normal
        0x20,
        dernier,
        ASCENT,
        -DESCENT,
        0,
        ASCENT,
        DESCENT,
        1,
        0,
        5 * PIXEL,  # hauteur d'x
        7 * PIXEL,  # hauteur des capitales
        0,
        0x20,
        0,
    )


def table_head(boite: tuple[int, int, int, int]) -> bytes:
    return struct.pack(
        ">IIIIHHqqhhhhHHhhh",
        0x00010000,
        0x00010000,
        0,
        0x5F0F3CF5,
        0x0003,
        UPM,
        HORODATAGE,
        HORODATAGE,
        boite[0],
        boite[1],
        boite[2],
        boite[3],
        0,
        8,
        2,
        1,
        0,
    )


def table_hhea(avance_max: int, lsb_min: int, lsb_droit_min: int, extent: int, nb_glyphes: int) -> bytes:
    return struct.pack(
        ">IhhhH" + "h" * 11 + "H",
        0x00010000,
        ASCENT,
        -DESCENT,
        0,  # lineGap
        avance_max,
        lsb_min,
        lsb_droit_min,
        extent,
        1,  # caretSlopeRise
        0,  # caretSlopeRun
        0,  # caretOffset
        0,
        0,
        0,
        0,  # réservés
        0,  # metricDataFormat
        nb_glyphes,
    )


def table_maxp(nb_glyphes: int, points_max: int, contours_max: int) -> bytes:
    return struct.pack(
        ">IHHHHHHHHHHHHHH",
        0x00010000,
        nb_glyphes,
        points_max,
        contours_max,
        0,
        0,
        1,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    )


def table_post() -> bytes:
    return struct.pack(">IihhIIIII", 0x00030000, 0, -100, 50, 0, 0, 0, 0, 0)


def somme(donnees: bytes) -> int:
    bourre = donnees + b"\0" * ((4 - len(donnees) % 4) % 4)
    return sum(struct.unpack(f">{len(bourre) // 4}I", bourre)) & 0xFFFFFFFF


def assembler(tables: dict[str, bytes]) -> bytes:
    tags = sorted(tables)
    n = len(tags)
    search = 16 * (1 << (n.bit_length() - 1))
    entry = (search // 16).bit_length() - 1
    entete = struct.pack(">IHHHH", 0x00010000, n, search, entry, n * 16 - search)
    decalage = 12 + 16 * n
    repertoire = b""
    corps = b""
    positions: dict[str, int] = {}
    for tag in tags:
        donnees = tables[tag]
        positions[tag] = decalage
        repertoire += struct.pack(">4sIII", tag.encode("ascii"), somme(donnees), decalage, len(donnees))
        bourre = donnees + b"\0" * ((4 - len(donnees) % 4) % 4)
        corps += bourre
        decalage += len(bourre)
    police = bytearray(entete + repertoire + corps)
    ajustement = (0xB1B0AFBA - somme(bytes(police))) & 0xFFFFFFFF
    struct.pack_into(">I", police, positions["head"] + 8, ajustement)
    return bytes(police)


def construire(source: str) -> tuple[bytes, int, int]:
    cellules_jeu = cellules(source)

    # .notdef : cadre vide de 5 × 7 pixels.
    notdef = [[False] * 5 for _ in range(CELL_H)]
    for y in range(3, 10):
        for x in range(5):
            notdef[y][x] = x in (0, 4) or y in (3, 9)
    glyphes: list[tuple[list[list[bool]], int]] = [(notdef, 0x20)]
    for c, grille in cellules_jeu:
        glyphes.append((grille, ord(c)))

    donnees_glyf = b""
    loca: list[int] = []
    hmtx = b""
    correspondances: dict[int, int] = {}
    points_max = contours_max = 0
    boite = [10**9, 10**9, -10**9, -10**9]
    avance_max = 0
    lsb_min = 10**9
    lsb_droit_min = 10**9
    extent = -10**9
    somme_avances = 0
    for indice, (grille, code) in enumerate(glyphes):
        g, points, contours, b = donnees_glyphe(grille)
        points_max = max(points_max, points)
        contours_max = max(contours_max, contours)
        if points:
            boite = [min(boite[0], b[0]), min(boite[1], b[1]), max(boite[2], b[2]), max(boite[3], b[3])]
            lsb = b[0]
            avance = (len(grille[0]) + 1) * PIXEL
            lsb_min = min(lsb_min, lsb)
            lsb_droit_min = min(lsb_droit_min, avance - b[2])
            extent = max(extent, b[2])
        else:
            lsb = 0
            avance = (len(grille[0]) + 1) * PIXEL if grille else 4 * PIXEL
        avance_max = max(avance_max, avance)
        somme_avances += avance
        loca.append(len(donnees_glyf))
        donnees_glyf += g + b"\0" * ((4 - len(g) % 4) % 4)
        hmtx += struct.pack(">Hh", avance, lsb)
        if indice > 0:
            correspondances[code] = indice
    loca.append(len(donnees_glyf))
    nb = len(glyphes)

    tables = {
        "OS/2": table_os2(somme_avances // nb, max(correspondances)),
        "cmap": table_cmap(correspondances),
        "glyf": donnees_glyf,
        "head": table_head(tuple(boite)),
        "hhea": table_hhea(avance_max, lsb_min, lsb_droit_min, extent, nb),
        "hmtx": hmtx,
        "loca": struct.pack(f">{len(loca)}I", *loca),
        "maxp": table_maxp(nb, points_max, contours_max),
        "name": table_name(),
        "post": table_post(),
    }
    return assembler(tables), nb, max(correspondances)


def main() -> int:
    p = argparse.ArgumentParser(description="Génère la police pixel du site depuis crates/fanal-client/src/font.rs.")
    p.add_argument("--source", type=Path, default=SOURCE)
    p.add_argument("--sortie", type=Path, default=SORTIE)
    args = p.parse_args()
    police, nb, dernier = construire(args.source.read_text(encoding="utf-8"))
    args.sortie.parent.mkdir(parents=True, exist_ok=True)
    args.sortie.write_bytes(police)
    print(f"{args.sortie} : {nb} glyphes, {len(police)} octets, dernier caractère U+{dernier:04X}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
