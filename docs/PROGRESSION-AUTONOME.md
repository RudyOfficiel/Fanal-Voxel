# Journal de progression autonome — FANAL

Preuves concises des lots exécutés. Les logs complets restent hors dépôt (dans
`/tmp/fanal-mission/` de la session). Environnement de commande :

```bash
export PATH="$HOME/.cargo/bin:$PATH" \
  PKG_CONFIG_PATH="$HOME/.local/alsa-pc" \
  LD_LIBRARY_PATH="$HOME/.local/alsa/usr/lib/x86_64-linux-gnu"
```

## A0/A1 — Reprise et checkpoint F4 (30 décembre 2026)

- **État Git initial** : branche `freebuff/0ceeca78f8d957b64a5c1200`, HEAD
  `9605e8e4b3d1b398fedfc9fd95a022b47d4de4da` (P3.1-F3) ; 1 fichier modifié
  (`docs/ARCHITECTURE.md`), 1 non suivi (`docs/P31-F4-SEPARATION-CLIENT-SERVEUR.md`) ;
  index vide ; `git diff --check` code 0 ; aucun autre fichier non suivi.
- **Contenu relu** : diff `docs/ARCHITECTURE.md` (3 insertions, 2 suppressions), document F4
  (1088 lignes, 26 sections). Aucun code de production concerné.
- **Commit local** : `d693c6a` — « Documente la séparation client/serveur (P3.1-F4) »,
  2 fichiers, 1091 insertions, 2 suppressions. Aucun push.
- **Outils** : Rust 1.101.0 ; `rustfmt` 1.12.0 et `clippy` 0.1.101 installés via
  `rustup component add rustfmt clippy` (composants de la chaîne locale).

## A2 — Baseline (en cours)

- `cargo fetch --locked` : code 0 (dépendances téléchargées depuis le registre).
- `cargo check --workspace --locked --all-targets` (avec F5 déjà appliqué) :
  code 0, 18,33 s, aucun avertissement.
- Tests de référence initiaux (avant mission) : 242 actifs, 5 ignorés.

## P3.1-F5 — Compteurs neutres et imports du serveur — VALIDE

- **Objectif** : retirer `serveur.rs` des modules `audio`, `render`, `lancement`.
- **Fichiers modifiés** : `crates/fanal-core/src/compteurs.rs` (nouveau, 4 compteurs
  `AtomicU32` : `instances_creees/instance_creee`, `moteurs_crees/moteur_cree`,
  `sorties_ouvertes/sortie_ouverte`, `fenetres_creees/fenetre_creee`),
  `crates/fanal-core/src/lib.rs` (module + doc), `src/compteurs.rs` (nouveau module de
  compatibilité et réexports), `src/lib.rs` (déclaration + doc),
  `src/render.rs`, `src/audio.rs`, `src/lancement.rs` (statiques supprimées, réexports
  des anciens chemins, incréments via `crate::compteurs`), `src/serveur.rs` (imports
  `audio`/`lancement`/`render` retirés ; usage de `crate::compteurs`).
- **Texte du bilan** : inchangé (`Renderer … instance(s), … moteur(s) · audio … sortie(s) ·
  fenêtre … boucle(s)`).
- **Commandes et résultats** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo clippy --workspace --locked --all-targets -- -D warnings` : code 0.
  - `cargo test --locked -p fanal-core` : code 0, 19 passed, 0 failed.
  - `cargo test --locked --test serveur_dedie` : code 0, 4 passed, 0 failed (15,00 s).
  - `cargo test --locked --lib compteurs` : code 0, 1 passed (`compteurs::tests::…`).
- **Graphe** : `serveur.rs` n'importe plus `audio`/`render`/`lancement` (contrôle par
  lecture des imports) ; aucun autre changement de dépendance.
- **Limites** : pas de nouvelle mesure d'exécution headless dans ce lot (les tests
  `serveur_dedie` couvrent création, sauvegarde, rechargement et deux invités).
- **Commit local** : `fed59848c0d0144b4c27a0d62e609cf46050e77a` — « Neutralise les compteurs de
  diagnostic du serveur (P3.1-F5) », 8 fichiers, 136 insertions, 43 suppressions.
  Aucun push.
- **Prochain lot** : P3.1-F6.

## P3.1-F6 — Frontière de présentation de `Game` — VALIDE

- **Objectif** : sortir caméra, trame visuelle et géométrie de modèle de `game.rs`,
  `nef.rs` et `carnet.rs` vers un module de vue temporaire `src/vue.rs`.
- **Fichiers** : `src/vue.rs` (nouveau : `camera`, `frame`, `drop_geo`, `hand`,
  `held_key`, `nef_geo`, `album_preparer`, 1 test CPU), `src/game.rs` (méthodes retirées,
  import `render` retiré, `journaliser`/`part_geo`/`select_geo` `pub(crate)`),
  `src/nef.rs` (`nef_geo` retiré, import `render` retiré, `Nef.dirty` `pub(crate)`,
  imports `EInst`/`Mat4` retirés), `src/carnet.rs` (`album_preparer` retiré),
  `src/app.rs` (2 appels `vue::frame`, 1 `vue::album_preparer`), `src/tools.rs`
  (1 appel `vue::frame`), `src/lib.rs` (`pub mod vue`).
- **Comportement** : corps, formules, ordre des transferts GPU et géométries identiques ;
  aucun changement de protocole, sauvegarde, shader, contrôle ou gameplay.
- **Commandes et résultats** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo check --workspace --locked --all-targets` : code 0.
  - `cargo check --workspace --locked --all-targets --features robot` : code 0.
  - `cargo test --workspace --locked` : code 0, 245 actifs (113 lib `fanal`, 19
    `fanal-core`, 1 `meta_p31f3`, 11 `monde_p31c4`, 6 `protocole`, 1+2 ignorés C3,
    1+2 ignorés C4, 4 `serveur_dedie`, 23 launcher, 53 protocol, 13 world, 0+1 ignoré
    bench), 0 échec, 5 ignorés.
  - `cargo test --workspace --locked --features robot` : code 0, mêmes comptes.
  - `cargo clippy --workspace --locked --all-targets -- -D warnings` : code 0.
- **Graphe** : imports directs de `render` : 8 → 5 (`app`, `lancement`, `tests`,
  `tools`, `vue`) ; `game`, `nef`, `carnet`, `serveur` n'en ont plus.
- **Limites** : aucune exécution graphique (pas de GPU/écran) ; la trame visuelle n'est
  pas testable sans `Renderer` ; seul `camera` est caractérisé en CPU. Les tests
  `*_geo` existants restent verts.
- **Commit local** : `58939cce79529a0b573295465d285c910bc707bd` — « Sort la présentation
  de Game vers le module vue (P3.1-F6) », 7 fichiers, 525 insertions, 460 suppressions.
  Aucun push.
- **Prochain lot** : P3.1-G1.
