# P3.1-E3-C1 — Stabilisation et préparation du checkpoint Git

Date : 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
Aucun `git add`, commit, push, reset, checkout destructif ni nettoyage.

## 1. État Git réel à l'ouverture

- `git status --porcelain=v1 -uall` : **7 `D`**, **26 `M`**, **58 `??`** ; index vide
  (`git diff --cached --stat` vide) ; branche et HEAD inchangés.
- `git diff --check` : code 0. `git diff --stat` : 33 fichiers suivis modifiés ou
  supprimés (26 `M` + 7 `D`, tous lots antérieurs confondus).
- Fichiers ignorés : `.apercus/` et `target/` uniquement (`git status --ignored`).
- `git diff -- crates/` : vide (les deux crates sont entièrement non suivies).

Suivis modifiés (26) : `.github/workflows/ci.yml`, `Cargo.lock`, `Cargo.toml`,
`docs/ARCHITECTURE.md`, `src/app.rs`, `src/audio.rs`, `src/barque.rs`,
`src/celeste.rs`, `src/env.rs`, `src/game.rs`, `src/input.rs`, `src/inv.rs`,
`src/items.rs`, `src/main.rs`, `src/mobs.rs`, `src/nef.rs`, `src/optique.rs`,
`src/phares.rs`, `src/player.rs`, `src/render.rs`, `src/reseau.rs`, `src/survie.rs`,
`src/tests.rs`, `src/tools.rs`, `src/touches.rs`, `src/ui.rs`.

Suivis supprimés (7) : `src/blocks.rs`, `src/gen.rs`, `src/mesh.rs`, `src/noise.rs`,
`src/ruins.rs`, `src/save.rs`, `src/world.rs` (contenu dans `crates/fanal-world`,
réexporté par `src/lib.rs`).

## 2. Inventaire et classement des fichiers non suivis

Tous les fichiers ci-dessous sont **non suivis par Git** (`??`) à l'ouverture, sauf
les trois derniers créés par E3-C2/C1 (61 entrées à la clôture). Aucun n'est ignoré.
`build` = nécessaire à `cargo build --workspace` (hors tests) ; `tests` = nécessaire
aux tests ou bancs ; le risque d'oubli vise un futur checkpoint.

| Chemin | Origine supposée | Suivi par Git | Nécessaire au build | Nécessaire aux tests | Risque d'oubli |
|---|---|---|---|---|---|
| `RAPPORT-MULTIJOUEUR.md` | rapport P3 antérieur | Non | Non | Non | moyen (doc) |
| `crates/fanal-protocol/Cargo.toml` | P3.1-C1/C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/bloc.rs` | P3.1-C1 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/constantes.rs` | P3.1-C1 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/conteneurs.rs` | P3.1-C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/entites.rs` | P3.1-C1/C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/entrees.rs` | P3.1-C2/C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/etats.rs` | P3.1-C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/instantanes.rs` | P3.1-C1 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/lib.rs` | P3.1-C1 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/messages.rs` | P3.1-C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/objets.rs` | P3.1-C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/panneaux.rs` | P3.1-C2 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/sons.rs` | P3.1-C3 | Non | Oui | Oui | élevé |
| `crates/fanal-protocol/src/trames.rs` | P3.1-C1 | Non | Oui | Oui | élevé |
| `crates/fanal-world/Cargo.toml` | P3.1-C4/D | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/blocks.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/coque.rs` | P3.1-D | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/gen.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/geometrie.rs` | P3.1-D | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/lib.rs` | P3.1-D | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/mesh.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/noise.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/ruins.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/save.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/section.rs` | P3.1-D | Non | Oui | Oui | élevé |
| `crates/fanal-world/src/world.rs` | P3.1-C4/D (déplacé) | Non | Oui | Oui | élevé |
| `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` | P3 | Non | Non | Non | moyen |
| `docs/DEPENDANCES-MOTEUR.md` | P3.1 | Non | Non | Non | moyen |
| `docs/EXTRACTION-FANAL-WORLD.md` | P3.1-D | Non | Non | Non | moyen |
| `docs/P31-E2-ETAT-NEUTRE.md` | P3.1-E2 | Non | Non | Non | moyen |
| `docs/P31-E3-AUDIT-SIMULATION-CLIENT.md` | P3.1-E3-A | Non | Non | Non | moyen |
| `docs/P31-E3-EVENEMENTS-NEUTRES.md` | P3.1-E3-B | Non | Non | Non | moyen |
| `docs/P31-E3-REFERENCE.md` | P3.1-E3 | Non | Non | Non | moyen |
| `docs/P31-PLAN-CHECKPOINT-GIT.md` | E3, réécrit E3-C1 | Non | Non | Non | moyen |
| `docs/PERFORMANCES-MULTIJOUEUR.md` | P2/P3 | Non | Non | Non | moyen |
| `docs/PREPARATION-FANAL-CORE.md` | P3.1-E1, mis à jour E3 | Non | Non | Non | moyen |
| `docs/PREPARATION-FANAL-WORLD.md` | P3.1-D | Non | Non | Non | moyen |
| `docs/PROTOCOLE-RESEAU.md` | P3.1-C | Non | Non | Non | moyen |
| `docs/SERVEUR-DEDIE.md` | P3 | Non | Non | Non | moyen |
| `docs/STABILISATION-P31D.md` | P3.1-D | Non | Non | Non | moyen |
| `src/bench.rs` | P3 (robot `--bench`) | Non | Non (Oui robot) | Oui banc `fanal --bench` | moyen |
| `src/bin/fanal_server.rs` | P3 serveur | Non | Oui | Oui (tests serveur) | élevé |
| `src/butin.rs` | P3.1-D | Non | Oui | Oui | élevé |
| `src/entree_simulation.rs` | P3.1-E1 | Non | Oui | Oui | élevé |
| `src/etat_partie.rs` | P3.1-E2 | Non | Oui | Oui | élevé |
| `src/evenements_simulation.rs` | P3.1-E3-B | Non | Oui | Oui | élevé |
| `src/lancement.rs` | P3 | Non | Oui | Oui | élevé |
| `src/lib.rs` | P3 (modules + réexports) | Non | Oui | Oui | élevé |
| `src/serveur.rs` | P3 | Non | Oui | Oui (tests serveur) | élevé |
| `src/session.rs` | P3 | Non | Oui | Oui | élevé |
| `src/stats.rs` | P3 | Non | Oui | Oui | élevé |
| `tests/bench_monde.rs` | P3.1-D | Non | Non | Oui (`--ignored`) | moyen |
| `tests/monde_p31c4.rs` | P3.1-C4 | Non | Non | Oui | élevé |
| `tests/protocole.rs` | P3.1-C | Non | Non | Oui | élevé |
| `tests/sauvegarde_p31c3.rs` | P3.1-C3 | Non | Non | Oui (réfs externes ignorées) | élevé |
| `tests/sauvegarde_p31c4.rs` | P3.1-C4 | Non | Non | Oui (réfs externes ignorées) | élevé |
| `tests/serveur_dedie.rs` | P3 | Non | Non | Oui (lance `fanal-server`) | élevé |
| `src/ambiance_simulation.rs` | **E3-C2 (nouveau)** | Non | Oui | Oui | élevé |
| `docs/P31-E3-C2-MOOD-NEUTRE.md` | **E3-C2 (nouveau)** | Non | Non | Non | moyen |
| `docs/P31-E3-C1-STABILISATION.md` | **E3-C1 (nouveau)** | Non | Non | Non | moyen |

Contrôles d'intégrité : les 12 modules déclarés par `crates/fanal-protocol/src/lib.rs`
et les 10 de `crates/fanal-world/src/lib.rs` existent tous sur disque ; tous les
modules de `src/lib.rs` existent. Aucun fichier requis n'est ignoré
(`git check-ignore` vide sur crates, docs, module). Les fixtures C3/C4 ne sont pas
dans le dépôt : les tests ordinaires créent leurs mondes temporaires ; les tests
ignorés utilisent `FANAL_P31C3_REF` / `FANAL_P31C4_REF` vers des références externes.

## 3. Validation initiale (avant toute modification)

Conditions : VM Linux headless, 4 processeurs visibles, 29 décembre 2026, 14:06:40 UTC,
`rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0 (6b5fa4792 2026-12-16)`,
`source /tmp/cargo-env.sh`. Durée totale du script : 167 s. Aucun avertissement
compilateur dans les logs. Sorties brutes : `/tmp/p31e4-avant-*.log`,
verdicts `/tmp/p31e4-avant-verdicts.txt`, Git `/tmp/p31e4-git-avant.txt`.

| Commande exacte | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | aucun écart |
| `cargo check --workspace --locked --all-targets` | 0 | OK |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --locked -p fanal-launcher --all-targets -- -D warnings` | 0 | OK |
| `cargo test --workspace --locked` | 0 | **205 réussis, 0 échec, 5 ignorés** |
| `cargo test -p fanal-world --locked` | 0 | 13 réussis |
| `cargo test -p fanal-protocol --locked` | 0 | 53 réussis |
| `cargo test -p fanal-launcher --locked` | 0 | 23 réussis |
| `cargo test --locked --test protocole` | 0 | 6 réussis |
| `cargo test --locked --test serveur_dedie` | 0 | 4 réussis |
| `cargo test --locked --test monde_p31c4` | 0 | 11 réussis |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1 réussi, 2 ignorés |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 1 réussi, 2 ignorés |
| `cargo build --workspace --locked` | 0 | build debug OK |
| `cargo build --workspace --release --locked` | 0 | binaires std mesurés |
| `cargo test --release --locked --test bench_monde -- --ignored --nocapture` (×3) | 0 | 3 runs |
| 3 créations + 3 rechargements `fanal-server` (graine 1102075109, rayon 4, 10 s, `--sans-upnp`) | 0 | 6 runs |
| `cargo build --release --locked --features robot` | 0 | binaires robot mesurés |
| `target/release/fanal --bench` | 0 | bancs complets |
| `cargo metadata --locked --format-version 1` / `cargo tree --workspace --locked` | 0 | wiki |

Réconciliation : `fanal` lib 93 + `monde_p31c4` 11 + `serveur_dedie` 4 +
`sauvegarde_p31c3` 1 + `sauvegarde_p31c4` 1 + `fanal-launcher` 23 +
`fanal-protocol` 53 + `fanal-world` 13 + `protocole` 6 = **205 actifs**. Les 5
ignorés (1 `bench_monde`, 2 C3, 2 C4) ne sont pas comptés dans les 205.

## 4. Graphe du workspace

`cargo metadata --locked` : 4 paquets (`fanal` 1.6.0, `fanal-launcher` 0.3.1,
`fanal-protocol` 0.1.0, `fanal-world` 0.1.0) ; cibles `fanal` (lib/bin),
`fanal-server` (bin), 6 tests d'intégration, script de build ; dépendances directes
de `fanal` : `fanal-protocol`, `fanal-world`, `bytemuck`, `cpal`, `flate2`, `glam`,
`png`, `pollster`, `rustc-hash`, `serde`, `serde_json`, `wgpu`, `winit`.
`cargo tree --workspace --locked` avant et après : identique (`diff -q` code 0),
lignes uniques : `fanal` 145, `fanal-world` 23, `fanal-protocol` 12,
`fanal-launcher` 137, workspace 147. `fanal-server` reste une cible du paquet `fanal`
et garde donc `wgpu 24.0.5`, `winit 0.30.13`, `cpal 0.15.3` liés à la compilation.

Reproductibilité non destructive : copie du worktree (sans `.git`, `target`,
`.apercus`) dans `/tmp/p31e4-repro`, avec `CARGO_TARGET_DIR` pointant sur le cache de
la VM : `cargo check --workspace --locked --all-targets` code 0,
`cargo test --workspace --locked` code 0 (sorties `/tmp/p31e4-repro-*.log`). Le
contenu du checkpoint candidat est donc compilable et testable hors du worktree ;
`HEAD` seul ne l'est pas (il ne contient ni les modifications ni les fichiers non
suivis).

## 5. Validation finale (après E3-C2)

Conditions : 29 décembre 2026, 14:17:01 UTC, mêmes versions ; 293 s. Logs
`/tmp/p31e4-apres-*.log`, verdicts `/tmp/p31e4-apres-verdicts.txt`. Tous les codes
sont 0 sauf `robot-base=1` (échec attendu hors GPU : « aucune carte graphique
compatible Vulkan, DirectX 12 ou Metal ») et la première commande `--ignored` des
références (code 101 : elle lance aussi l'outil `reference_p31c3_creer` sur un dossier
non vide ; le test `reference_p31c3_relire` lui-même est `ok`). Relance filtrée :
`reference_p31c3_relire` code 0, `reference_p31c4_relire` code 0.

- `cargo test --workspace --locked` : **209 réussis, 0 échec, 5 ignorés** (lib 97 =
  93 + 4 nouveaux tests ; autres cibles inchangées). `cargo test --workspace --locked
  --features robot` : 209 réussis, 0 échec, 5 ignorés. Ciblés : `--lib mood` 3,
  `--lib ambiance_simulation::` 2, `--lib evenement` 5.
- `cargo fmt --all -- --check`, checks ws/robot, clippy ws/robot/launcher
  (`-D warnings`), `cargo build --workspace --locked` : codes 0, zéro avertissement.
- `cargo metadata` et `cargo tree` après = avant (membres, paquets, cibles,
  dépendances identiques) ; `Cargo.toml`/`Cargo.lock` non modifiés par ce lot.
- Références C3/C4 : originales `/tmp/p31c3-reference-original` et
  `/tmp/p31c4-reference-original` (historiques, créées avant les extractions) ;
  hashes SHA-256 avant = après (codes 0). Copies neuves `/tmp/p31e4-c3-copie`,
  `/tmp/p31e4-c4-copie` relues et resauvegardées deux fois : seules différences avec
  les originaux, `monde.json.bak` créé par le test (`diff -rq`), aucun autre écart.
- Benchmarks, tailles et valeurs : voir `docs/P31-E3-C2-MOOD-NEUTRE.md` et le rapport
  de mission. Aucun gain de performance n'est revendiqué (lot architectural).

## 6. Limites

Pas de test graphique, audio réel, Windows, Internet multi-machines, UPnP réel ni CI
GitHub Actions dans cette VM. Les scénarios robot (`fanal --test ...`) échouent ici
faute de carte graphique compatible ; seule leur compilation est vérifiée. Les
références C3/C4 sont deux sauvegardes historiques ciblées, pas une preuve pour
toutes les sauvegardes possibles.
