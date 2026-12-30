#!/usr/bin/env python3
"""Vérifie le site statique (site/) sans navigateur ni dépendance.

Contrôles :
- fichiers obligatoires présents (page, style, script, police, icônes, partage) ;
- toutes les ressources locales citées par index.html et style.css existent ;
- ancres internes valides et identifiants uniques ;
- sections attendues présentes (#jeu, #lumiere, #monde, #galerie, #launcher, #faq) ;
- FAQ : au moins six questions dépliables (details.faq__item) ;
- bouton « Installer le launcher » : lien vers la dernière release GitHub ;
- aucune police, feuille de style ou script externe (le site reste autonome) ;
- la police pixel correspond toujours à crates/fanal-client/src/font.rs (relancer outils/site/police.py).

Usage : python3 outils/site/verifier.py
"""
import re
import sys
from html.parser import HTMLParser
from pathlib import Path

RACINE = Path(__file__).resolve().parents[2]
SITE = RACINE / "site"
LIEN_LAUNCHER = "https://github.com/RudyOfficiel/Fanal-Voxel/releases/latest/download/Fanal-Launcher-Windows.exe"
SECTIONS = ("jeu", "lumiere", "monde", "galerie", "launcher", "faq")
QUESTIONS_FAQ_MIN = 6
OBLIGATOIRES = (
    "index.html",
    "style.css",
    "site.js",
    "assets/fanal-pixel.ttf",
    "assets/icone.png",
    "assets/icone-32.png",
    "assets/icone-180.png",
    "assets/og.jpg",
)


class Page(HTMLParser):
    """Relève les identifiants, les références et les attributs utiles de la page."""

    def __init__(self) -> None:
        super().__init__(convert_charrefs=True)
        self.ids: list[str] = []
        self.references: list[tuple[str, str]] = []
        self.ancres: list[str] = []
        self.liens_launcher: list[str] = []
        self.images_galerie: list[str] = []
        self.externes_bloquants: list[str] = []
        self.styles_inline: list[str] = []
        self.csp: list[str] = []
        self.boutons_galerie = 0
        self.questions_faq = 0

    def handle_starttag(self, tag: str, attrs: list[tuple[str, str | None]]) -> None:
        a = {cle: (valeur or "") for cle, valeur in attrs}
        if "id" in a:
            self.ids.append(a["id"])
        if tag == "a" and "data-lien-launcher" in a:
            self.liens_launcher.append(a.get("href", ""))
            self.references.append((tag, a.get("href", "")))
        elif tag == "a" and "href" in a:
            href = a["href"]
            if href.startswith("#"):
                self.ancres.append(href[1:])
            else:
                self.references.append((tag, href))
        if "data-image" in a:
            self.images_galerie.append(a["data-image"])
            self.boutons_galerie += 1
        if tag == "details" and "faq__item" in a.get("class", "").split():
            self.questions_faq += 1
        if a.get("style", "").strip():
            self.styles_inline.append(f"<{tag}> {a['style']}")
        if tag == "meta" and a.get("http-equiv", "").lower() == "content-security-policy":
            self.csp.append(a.get("content", ""))
        for attribut in ("src", "poster"):
            if attribut in a and a[attribut]:
                self.references.append((tag, a[attribut]))
        for attribut in ("srcset", "imagesrcset"):
            if attribut in a and a[attribut]:
                for morceau in a[attribut].split(","):
                    url = morceau.strip().split(" ")[0]
                    if url:
                        self.references.append((tag, url))
        if (
            tag == "link"
            and a.get("rel", "") in ("stylesheet", "preload", "prefetch", "icon", "apple-touch-icon", "modulepreload")
            and a.get("href", "").startswith(("http://", "https://"))
        ):
            self.externes_bloquants.append(f"<link> {a.get('rel', '')} {a['href']}")
        if tag == "script" and a.get("src", "").startswith(("http://", "https://")):
            self.externes_bloquants.append(f"<script> {a['src']}")


def local(ref: str) -> str:
    """Chemin local sans fragment ni requête, ou chaîne vide pour une URL externe."""
    if ref.startswith(("http://", "https://", "//", "mailto:", "tel:", "data:", "#")):
        return ""
    ref = ref.split("#", 1)[0].split("?", 1)[0]
    return ref


def main() -> int:
    erreurs: list[str] = []

    for relatif in OBLIGATOIRES:
        if not (SITE / relatif).is_file():
            erreurs.append(f"fichier obligatoire manquant : site/{relatif}")

    page_html = SITE / "index.html"
    if not page_html.is_file():
        print("\n".join(erreurs), file=sys.stderr)
        return 1
    html = page_html.read_text(encoding="utf-8")
    page = Page()
    page.feed(html)

    doublons = sorted({i for i in page.ids if page.ids.count(i) > 1})
    if doublons:
        erreurs.append(f"identifiants en double : {', '.join(doublons)}")
    for section in SECTIONS:
        if section not in page.ids:
            erreurs.append(f"section manquante : #{section}")

    for cible in page.ancres:
        if cible and cible not in page.ids:
            erreurs.append(f"ancre sans cible : #{cible}")

    for balise, ref in page.references:
        chemin = local(ref)
        if chemin and not (SITE / chemin).is_file():
            erreurs.append(f"ressource locale introuvable ({balise}) : {ref}")

    if not page.liens_launcher:
        erreurs.append("aucun bouton « Installer le launcher » (data-lien-launcher)")
    for href in page.liens_launcher:
        if href != LIEN_LAUNCHER:
            erreurs.append(f"lien du launcher inattendu : {href}")
    if LIEN_LAUNCHER not in html:
        erreurs.append("lien vers la dernière release du launcher absent du HTML statique")

    if page.boutons_galerie == 0:
        erreurs.append("galerie vide (aucun bouton data-image)")
    if len(set(page.images_galerie)) != page.boutons_galerie:
        erreurs.append("images de galerie en double")
    for image in page.images_galerie:
        if not (SITE / image).is_file():
            erreurs.append(f"image de galerie introuvable : {image}")

    if page.questions_faq < QUESTIONS_FAQ_MIN:
        erreurs.append(
            f"FAQ incomplète : {page.questions_faq} question(s) au lieu de {QUESTIONS_FAQ_MIN}"
        )

    if page.externes_bloquants:
        erreurs.extend(f"ressource externe interdite : {x}" for x in page.externes_bloquants)
    if not page.csp:
        erreurs.append("meta Content-Security-Policy absente")
    else:
        csp = page.csp[0]
        for directive in (
            "default-src 'self'",
            "script-src 'self'",
            "style-src 'self'",
            "connect-src 'self' https://api.github.com",
            "object-src 'none'",
        ):
            if directive not in csp:
                erreurs.append(f"CSP incomplète : {directive} manquant")
    if page.styles_inline:
        erreurs.extend(
            f"attribut style inline interdit par la CSP : {x}" for x in page.styles_inline
        )

    feuille = SITE / "style.css"
    if feuille.is_file():
        css = feuille.read_text(encoding="utf-8")
        if re.search(r"@import\s", css):
            erreurs.append("style.css contient un @import externe")
        for ref in re.findall(r"url\(\s*['\"]?([^'\")]+)['\"]?\s*\)", css):
            if ref.startswith("data:"):
                continue
            chemin = local(ref)
            if chemin and not (SITE / chemin).is_file():
                erreurs.append(f"ressource CSS introuvable : {ref}")
        if re.search(r"url\(\s*['\"]?https?://", css):
            erreurs.append("style.css charge une ressource externe")

    script = SITE / "site.js"
    if script.is_file():
        js = script.read_text(encoding="utf-8")
        if "releases/latest/download" not in html:
            erreurs.append("la page ne prévoit pas le repli releases/latest/download")
        if "api.github.com/repos/" not in js or "releases/latest" not in js:
            erreurs.append("site.js n'interroge pas la dernière release GitHub")
        if "lienRelease" not in js or "browser_download_url" not in js:
            erreurs.append("site.js ne vérifie pas l'adresse GitHub des fichiers de release")
        if "prefers-reduced-motion" not in js:
            erreurs.append("site.js ne respecte pas prefers-reduced-motion")

    # La police pixel doit rester le reflet exact de crates/fanal-client/src/font.rs.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    try:
        import police  # type: ignore
        source = (RACINE / "crates" / "fanal-client" / "src" / "font.rs").read_text(
            encoding="utf-8"
        )
        attendu, nb_glyphes, _ = police.construire(source)
        police_site = SITE / "assets" / "fanal-pixel.ttf"
        if not police_site.is_file() or police_site.read_bytes() != attendu:
            erreurs.append(
                "site/assets/fanal-pixel.ttf ne correspond plus à crates/fanal-client/src/font.rs : relancer python3 outils/site/police.py"
            )
    except Exception as erreur:  # noqa: BLE001 - le message suffit pour corriger
        erreurs.append(f"vérification de la police impossible : {erreur}")

    if erreurs:
        print(f"Site : {len(erreurs)} erreur(s)", file=sys.stderr)
        for e in erreurs:
            print(f"  - {e}", file=sys.stderr)
        return 1

    taille = sum(f.stat().st_size for f in SITE.rglob("*") if f.is_file())
    print(
        f"Site OK : {len(page.liens_launcher)} boutons vers la dernière release, "
        f"{page.boutons_galerie} images de galerie, {page.questions_faq} questions FAQ, "
        f"police à jour ({nb_glyphes} glyphes), "
        f"{taille / 1024:.0f} Ko."
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
