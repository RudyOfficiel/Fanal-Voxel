# P3.1-E3 — Référence initiale (avant modification)

Date : 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`. Ce document fige l'état et les mesures relevés
**avant** la première modification du lot P3.1-E3-A/B. Aucun commit ni push n'a été
fait ; le worktree n'a pas été nettoyé.

## 1. État Git initial

- Branche : `freebuff/0ceeca78f8d957b64a5c1200` (inchangée).
- `git rev-parse HEAD` : `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
- Index : **vide** (`git diff --cached --stat` vide).
- `git status --porcelain=v1 -uall` : **7 `D`**, **25 `M`**, **53 `??`**.
- `git diff --stat` (fichiers suivis, tous lots antérieurs confondus) :
  `32 files changed, 2742 insertions(+), 8029 deletions(-)`.

### Fichiers suivis modifiés (`M`, 25)

`.github/workflows/ci.yml`, `Cargo.lock`, `Cargo.toml`, `docs/ARCHITECTURE.md`,
`src/app.rs`, `src/audio.rs`, `src/barque.rs`, `src/celeste.rs`, `src/env.rs`,
`src/game.rs`, `src/input.rs`, `src/inv.rs`, `src/items.rs`, `src/main.rs`,
`src/mobs.rs`, `src/nef.rs`, `src/optique.rs`, `src/phares.rs`, `src/player.rs`,
`src/render.rs`, `src/reseau.rs`, `src/survie.rs`, `src/tools.rs`, `src/touches.rs`,
`src/ui.rs`.

### Suppressions suivies (`D`, 7) — déplacements vers `crates/fanal-world`

`src/blocks.rs`, `src/gen.rs`, `src/mesh.rs`, `src/noise.rs`, `src/ruins.rs`,
`src/save.rs`, `src/world.rs`. Ces modules vivent désormais dans `crates/fanal-world`
(non suivi, lot P3.1-D) et sont réexportés par `src/lib.rs`.

### Fichiers non suivis (`??`, 53)

- Racine : `RAPPORT-MULTIJOUEUR.md`.
- `crates/fanal-protocol/` (14 fichiers, P3.1-C1 à C3) : `Cargo.toml` et 13 modules
  `bloc`, `constantes`, `conteneurs`, `entites`, `entrees`, `etats`, `lib`, `messages`,
  `objets`, `panneaux`, `sons`, `trames`.
- `crates/fanal-world/` (12 fichiers, P3.1-D) : `Cargo.toml` et 11 modules `blocks`,
  `coque`, `gen`, `geometrie`, `lib`, `mesh`, `noise`, `ruins`, `save`, `section`,
  `world`.
- `src/` (10 fichiers) : `bench.rs`, `bin/fanal_server.rs`, `butin.rs`,
  `entree_simulation.rs`, `etat_partie.rs`, `lancement.rs`, `lib.rs`, `serveur.rs`,
  `session.rs`, `stats.rs`.
- `tests/` (6 fichiers) : `bench_monde.rs`, `monde_p31c4.rs`, `protocole.rs`,
  `sauvegarde_p31c3.rs`, `sauvegarde_p31c4.rs`, `serveur_dedie.rs`.
- `docs/` (10 fichiers) : `AUDIT-ARCHITECTURE-MULTIJOUEUR.md`, `DEPENDANCES-MOTEUR.md`,
  `EXTRACTION-FANAL-WORLD.md`, `P31-E2-ETAT-NEUTRE.md`, `PERFORMANCES-MULTIJOUEUR.md`,
  `PREPARATION-FANAL-CORE.md`, `PREPARATION-FANAL-WORLD.md`, `PROTOCOLE-RESEAU.md`,
  `SERVEUR-DEDIE.md`, `STABILISATION-P31D.md`.

### Origine des modifications

- **Lots antérieurs (P3.1-A à E2)** : les 7 suppressions, les 25 `M`, les 49 premiers
  `??` (protocol, world, 9 modules `src` avant E2, 6 tests, 8 documents) et les
  2 documents P3.1-E1.
- **P3.1-E2** : ajout de `src/etat_partie.rs` et `docs/P31-E2-ETAT-NEUTRE.md` ;
  modifications de `src/game.rs`, `src/survie.rs`, `src/reseau.rs`, `src/celeste.rs`,
  `src/items.rs`, `src/player.rs`, `src/mobs.rs`, `src/lib.rs`,
  `docs/ARCHITECTURE.md`, `docs/PREPARATION-FANAL-CORE.md`.
- **P3.1-E3** : aucune modification au moment de cette référence.

### Fichiers dangereux à oublier dans un futur commit

- Les deux crates entières `crates/fanal-protocol/` et `crates/fanal-world/` (non
  suivies : un `git add -u` ne les prendrait pas).
- Les 7 suppressions `src/*.rs` (un commit qui les oublie casse les réexports ou laisse
  d'anciens doublons).
- `src/lib.rs` (câblage des modules et réexports), `Cargo.toml`, `Cargo.lock`.
- `src/{bench,bin/fanal_server,butin,entree_simulation,etat_partie,lancement,serveur,session,stats}.rs`.
- Les 6 tests d'intégration et tous les documents `docs/*.md`.
- Vérifié : `git check-ignore` ne classe ni `crates/`, ni `src/evenements_simulation.rs`,
  ni `docs/` dans les fichiers ignorés. `.gitignore` ignore seulement `/target`,
  `/saves`, `/mondes`, `/fanal-v*`, `*.log`, `.claude/`, `Fanal.ancien*.exe`, `.apercus/`,
  `__pycache__/`.

## 2. Crates et dépendances

- Workspace : paquet racine `fanal` 1.6.0 (lib + binaires `fanal`, `fanal-server`,
  fonctionnalité `robot = []`), membres `launcher` (`fanal-launcher`),
  `crates/fanal-protocol`, `crates/fanal-world`.
- Outils : `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)`.
- Dépendances principales résolues (`--locked`) : `wgpu 24.0.5`, `winit 0.30.13`,
  `cpal 0.15.3`, `serde 1.0.230`, `serde_json 1.0.157`, `glam 0.29.3`,
  `bytemuck 1.25.2`, `flate2 1.1.11`, `rustc-hash 2.1.5` (deux versions résolues,
  1.1.0 et 2.1.5, selon les crates).
- `cargo tree --locked --prefix none` (lignes uniques triées, avant) :
  `fanal` 177, `fanal-world` 27, `fanal-protocol` 14, `fanal-launcher` 164.
  `fanal-server` est une cible binaire du paquet `fanal` (pas un paquet distinct) :
  `cargo tree -p fanal-server` ne s'applique pas ; le graphe de `fanal` contient
  `wgpu`, `winit` et `cpal`.
- `crates/fanal-world` et `crates/fanal-protocol` : non modifiés par E3.

## 3. Validation de référence (exécutée avant toute modification)

Environnement : VM Linux partagée, 4 processeurs visibles, sans `DISPLAY`, sans
`WAYLAND_DISPLAY`, sans `/dev/dri`, sans Xvfb/Vulkan. Les commandes `robot` du
workspace sont adaptées à l'organisation réelle : `--all-targets` et
`--features robot` (comme la CI). `clippy-launcher` est exécuté séparément.

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | aucun écart |
| `cargo check --workspace --locked --all-targets` | 0 | aucun avertissement |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | aucun avertissement |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --workspace --locked --all-targets --features robot -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --locked -p fanal-launcher --all-targets -- -D warnings` | 0 | 0 avertissement |
| `cargo test --workspace --locked` | 0 | **200 actifs réussis, 0 échec, 5 ignorés** |
| `cargo test -p fanal-world --locked` | 0 | 13 réussis |
| `cargo test -p fanal-protocol --locked` | 0 | 53 réussis |
| `cargo test -p fanal-launcher --locked` | 0 | 23 réussis |
| `cargo test --locked --test protocole` | 0 | 6 réussis |
| `cargo test --locked --test serveur_dedie` | 0 | 4 réussis |
| `cargo test --locked --test monde_p31c4` | 0 | 11 réussis |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1 réussi, 2 ignorés |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 1 réussi, 2 ignorés |

- Durée totale du script de référence : **79 s**.
- Répartition `cargo test --workspace --locked` : lib `fanal` 88, `bench_monde` 0
  (+1 ignoré), `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 (+2 ignorés),
  `sauvegarde_p31c4` 1 (+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23,
  `fanal-protocol` 53, `fanal-world` 13 ; binaires `fanal` et `fanal-server` : 0 test.
- Aucun échec ni avertissement avant modification.
- Limites de la VM : tests graphiques, Windows, réseau multi-machines/UPnP réel et CI
  GitHub Actions réelle **impossibles** ici. Les mesures headless ne sont pas des FPS.

## 4. Références de sauvegarde conservées avant le lot

- `/tmp/p31c3-reference-original` et `/tmp/p31c4-reference-original` : copies de
  référence, intactes. Empreintes SHA-256 avant E3 :
  - C3 : `monde.json` `6f5a601d…`, `regions/r.0.0.fnl` `aa10881d…` ;
  - C4 : `monde.json` `573a07f4…`, `regions/r.0.-1.fnl` `d3e32a31…`,
    `regions/r.0.0.fnl` `d94b0e30…`, `regions/r.-1.0.fnl` `dbba0d0f…`.
- Mesures de référence avant E3 (3 exécutions P3.1-E2, même VM, release, mêmes
  paramètres) : logs `/tmp/p31e2-bench-monde-{1,2,3}.log`,
  `/tmp/p31e2-serveur-{creation,rechargement}-{1,2,3}.log`, `/tmp/p31e2-bench-fanal.txt`,
  tailles `/tmp/p31e2-tailles-{std,robot}.txt`.
