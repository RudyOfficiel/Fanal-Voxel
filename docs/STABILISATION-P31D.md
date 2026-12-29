# Stabilisation P3.1-D — lot P3.1-E0

Date : 29 décembre 2026. Dépôt : `RudyOfficiel/Fanal-Voxel` (clone de travail local).
Branche : `freebuff/0ceeca78f8d957b64a5c1200`. HEAD : `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
Aucun commit, aucun push, aucun reset, aucun changement de branche n'a été fait.

Ce document répond à la question : **P3.1-D est-il un point de contrôle stable ?**
Il décrit aussi un découpage Git possible en lots logiques (proposition, non exécutée).

Méthode. Chaque point porte l'une des mentions suivantes : **exécuté** (commande et
code de sortie relevés), **vérifié par lecture** (fichier lu), **déduit** (conséquence
des deux précédents), **impossible** (environnement ou ressources absents).

## 1. Verdict

**Oui, P3.1-D est un point de contrôle stable** pour le périmètre vérifiable sur cette
machine Linux sans GPU :

- la crate `crates/fanal-world` compile seule et ses 13 tests passent ;
- ses dépendances directes et transitives ne contiennent ni `wgpu`, ni `winit`, ni
  `cpal`, ni `fanal` (graphe Cargo, pas seulement recherche textuelle) ;
- le workspace entier passe `fmt`, `check`, `clippy` (`-D warnings`) et les tests, avec
  et sans la fonctionnalité `robot` ;
- les sauvegardes de référence P3.1-C3 et P3.1-C4 se relisent et se resauvegardent à
  l'identique sur copie ; les originaux n'ont pas changé ;
- aucun format (protocole v2, régions, `monde.json`, identifiants) ni aucun algorithme
  n'a été touché par ce lot de stabilisation.

Réserves qui encadrent ce verdict :

- le worktree accumule **tous les lots P1 à P3.1-E1 sans aucun commit** ; une partie
  des fichiers est non suivie (49 entrées) et des fichiers suivis mélangent plusieurs
  lots (§7) ;
- `fanal` (et donc le binaire `fanal-server`) dépend toujours de `wgpu`, `winit` et
  `cpal` : c'est l'objet des lots suivants, pas un défaut de P3.1-D ;
- aucun test graphique, aucun test Windows, aucun test réseau multi-machines, aucune
  exécution de CI GitHub Actions n'a été fait ici (§5, §6) ;
- le test `fanal --bench` exige la fonctionnalité `robot` ; le binaire standard ne
  démarre pas sans serveur d'affichage (déjà constaté en P3.1-D).

## 2. Audit Git (exécuté)

Commandes : `git branch --show-current`, `git rev-parse HEAD`, `git status --porcelain=v1 -uall`,
`git diff --stat`, `git ls-tree -r --name-only HEAD src/`.

### 2.1 Résumé

| Élément | Valeur |
|---|---|
| Branche | `freebuff/0ceeca78f8d957b64a5c1200` |
| HEAD | `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5` (« Passe le jeu en v1.6.0… ») |
| Fichiers suivis modifiés (`M`) | 22 |
| Fichiers suivis supprimés (`D`) | 7 |
| Fichiers non suivis (`??`) | 49 |
| Fichiers indexés (staging) | 0 |
| Fichiers renommés détectés par Git | 0 (les déplacements apparaissent en `D` + `??`, car les fichiers cibles ne sont pas suivis) |

### 2.2 Fichiers suivis modifiés (22)

- Infrastructure, build, CI : `.github/workflows/ci.yml`, `Cargo.toml`, `Cargo.lock`,
  `docs/ARCHITECTURE.md`.
- Simulation et règles : `src/game.rs`, `src/survie.rs`, `src/items.rs`, `src/nef.rs`,
  `src/barque.rs`, `src/mobs.rs`, `src/phares.rs`, `src/optique.rs`, `src/inv.rs`.
- Client et interface : `src/app.rs`, `src/input.rs`, `src/touches.rs`, `src/ui.rs`,
  `src/tools.rs`.
- Rendu et audio : `src/render.rs`, `src/audio.rs`.
- Réseau : `src/reseau.rs`.
- Point d'entrée : `src/main.rs`.

### 2.3 Fichiers suivis supprimés (7)

`src/blocks.rs`, `src/gen.rs`, `src/mesh.rs`, `src/noise.rs`, `src/ruins.rs`,
`src/save.rs`, `src/world.rs`.

### 2.4 Fichiers non suivis (49)

- Crate protocole (14) : `crates/fanal-protocol/Cargo.toml` et les 13 fichiers de
  `crates/fanal-protocol/src/` (`bloc`, `constantes`, `conteneurs`, `entites`,
  `entrees`, `etats`, `instantanes`, `lib`, `messages`, `objets`, `panneaux`, `sons`,
  `trames`).
- Crate monde (12) : `crates/fanal-world/Cargo.toml` et les 11 fichiers de
  `crates/fanal-world/src/` (`lib` + 10 modules).
- Code `src/` (9) : `src/lib.rs`, `src/lancement.rs`, `src/session.rs`, `src/serveur.rs`,
  `src/bin/fanal_server.rs`, `src/entree_simulation.rs`, `src/stats.rs`, `src/butin.rs`,
  `src/bench.rs`.
- Tests (6) : `tests/bench_monde.rs`, `tests/monde_p31c4.rs`, `tests/protocole.rs`,
  `tests/sauvegarde_p31c3.rs`, `tests/sauvegarde_p31c4.rs`, `tests/serveur_dedie.rs`.
- Documentation (8) : `RAPPORT-MULTIJOUEUR.md`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md`,
  `docs/DEPENDANCES-MOTEUR.md`, `docs/EXTRACTION-FANAL-WORLD.md`,
  `docs/PERFORMANCES-MULTIJOUEUR.md`, `docs/PREPARATION-FANAL-WORLD.md`,
  `docs/PROTOCOLE-RESEAU.md`, `docs/SERVEUR-DEDIE.md`.

(Le total ci-dessus fait 14 + 12 + 9 + 6 + 8 = 49.)

### 2.5 Dix modules extraits contre sept fichiers supprimés

`crates/fanal-world/src/` contient **dix** modules déplacés : `blocks`, `coque`, `gen`,
`geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world` (**10 fichiers**), plus
`lib.rs` et `Cargo.toml` (12 fichiers dans la crate).

Git ne montre que **sept** suppressions suivies, car `HEAD` (`182aa75`) ne contient que
sept de ces modules dans `src/` : `blocks`, `gen`, `mesh`, `noise`, `ruins`, `save`,
`world` (vérifié avec `git ls-tree -r --name-only HEAD src/`).

Les trois autres — `coque.rs`, `geometrie.rs`, `section.rs` — ont été **créés après HEAD
au lot P3.1-C4** (voir `docs/PREPARATION-FANAL-WORLD.md`, « Nouveaux modules déclarés
dans `src/lib.rs` : `butin`, `coque`, `geometrie`, `section` »). Ils n'ont jamais été
suivis par Git. Leur déplacement vers `crates/fanal-world/src/` n'apparaît donc ni en
`D` ni en renommage : ils sont seulement présents dans `crates/fanal-world/src/`
(non suivis). Sept suppressions suivies + trois fichiers jamais suivis = dix modules.

Aucune suppression n'a été faite par ce lot P3.1-E0.

### 2.6 Attribution par lots (vérifiée par lecture des documents et des diffs)

| Lot | Fichiers principaux | Preuve |
|---|---|---|
| Infrastructure initiale (P3 : bibliothèque, lancement, binaires, robot) | `src/lib.rs`, `src/lancement.rs`, `src/main.rs` (réduit), `src/render.rs` (compteurs `instances_creees`/`moteurs_crees`), `src/audio.rs` (compteur `sorties_ouvertes`), `src/ui.rs` (`Default for Atlas`), `src/tools.rs` (`--bench`), `src/bench.rs`, `Cargo.toml` (`autobins`, `[[bin]]`, fonctionnalité `robot`), `.github/workflows/ci.yml` (workspace) | `docs/ARCHITECTURE.md` §« Bibliothèque, session hôte et serveur dédié (lot P3) » ; diffs des fichiers |
| Optimisation du différentiel P2.1 + mesures P2 | `src/game.rs` (`blocs_modifies`, tests `registre_des_blocs_modifies_*`), `src/world.rs` puis `crates/fanal-world/src/world.rs` (cache `Column.diff`, `modifications()`), `docs/PERFORMANCES-MULTIJOUEUR.md`, `RAPPORT-MULTIJOUEUR.md` | `docs/SERVEUR-DEDIE.md` l. 474 ; tests de `game.rs` |
| Serveur dédié | `src/bin/fanal_server.rs`, `src/serveur.rs`, `src/session.rs`, `src/stats.rs`, `tests/serveur_dedie.rs`, `docs/SERVEUR-DEDIE.md`, `src/bench.rs`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md`, `docs/PERFORMANCES-MULTIJOUEUR.md`, `RAPPORT-MULTIJOUEUR.md` | `docs/SERVEUR-DEDIE.md` §22 ; en-têtes des modules |
| Extraction protocole (P3.1-C1 à C3) | `crates/fanal-protocol/` (14 fichiers), `src/reseau.rs` (réexports, conversions, `RoleJeu`), `tests/protocole.rs`, `docs/PROTOCOLE-RESEAU.md`, `src/items.rs` (`Stack`), `src/survie.rs` (`Sfx`, `Furnace`), `src/nef.rs` (`NefS`), `src/inv.rs` (`items::fits` remplace la méthode de `Stack`), `Cargo.toml`/`Cargo.lock` (membre et dépendance) | `docs/ARCHITECTURE.md` §« Noyau protocole (P3.1-C1) » à « Objets, messages et états réseau (P3.1-C3) » ; diffs |
| Préparation monde (P3.1-A, B1, C4) | `src/entree_simulation.rs`, `src/butin.rs`, `src/input.rs` (`Input::commandes`), `src/touches.rs` (`libelles_commandes`), `src/phares.rs` (`butin::loot`), `src/optique.rs` (`geometrie`), `src/nef.rs`/`src/barque.rs`/`src/mobs.rs`/`src/survie.rs`/`src/game.rs`/`src/session.rs`/`src/reseau.rs` (entrées neutres et conversions), `src/coque.rs`, `src/geometrie.rs`, `src/section.rs` (déplacés depuis), `tests/monde_p31c4.rs`, `tests/sauvegarde_p31c3.rs`, `tests/sauvegarde_p31c4.rs`, `tests/bench_monde.rs`, `docs/PREPARATION-FANAL-WORLD.md` | `docs/PREPARATION-FANAL-WORLD.md` §1, §13 ; `docs/SERVEUR-DEDIE.md` §12 ; diffs |
| Extraction `fanal-world` (P3.1-D) | `crates/fanal-world/Cargo.toml` et `crates/fanal-world/src/*` (12 fichiers), suppressions de `src/{blocks,gen,mesh,noise,ruins,save,world}.rs`, `src/lib.rs` (`pub use fanal_world::…`), `src/game.rs` (`Column::modifications()`), `Cargo.toml`/`Cargo.lock` (membre et dépendance), `docs/EXTRACTION-FANAL-WORLD.md`, ajouts P3.1-D dans `docs/ARCHITECTURE.md`, `docs/DEPENDANCES-MOTEUR.md`, `docs/SERVEUR-DEDIE.md`, `docs/PERFORMANCES-MULTIJOUEUR.md`, `docs/PREPARATION-FANAL-WORLD.md`, `RAPPORT-MULTIJOUEUR.md` | `docs/EXTRACTION-FANAL-WORLD.md` §3, §4 |

### 2.7 Fichiers qui mélangent plusieurs lots

Ces fichiers rendent un découpage propre difficile sans réécriture intermédiaire :

| Fichier | Lots mélangés |
|---|---|
| `src/lib.rs` (non suivi) | P3 (déclaration de tous les modules) + P3.1-C (réexport du monde) + P3.1-D (`pub use fanal_world::…`) ; n'existe pas dans `HEAD` |
| `src/game.rs` | P2.1 (différentiel `blocs_modifies`), P3.1-A/B1 (`EntreeSimulation`, `LibellesCommandes`), P3.1-C4 (arbitrages, `butin`/`phares`), P3.1-C2 (conversions réseau), P3.1-D (`c.modifications()`) ; 19 tests de natures différentes |
| `src/reseau.rs` | P1/P2 (protocole et transport), P3.1-A (retrait de winit), P3.1-C1 à C3 (extraction vers `fanal-protocol`, réexports, conversions conservées dans `fanal`) |
| `src/session.rs` (non suivi) | P3 (orchestration de l'hôte) + P3.1-A (entrée neutre) + P3.1-C2 (`entree_vers_commandes`) |
| `src/app.rs` | P3 (extraction de `SessionHote`, écrans multijoueur), P3.1-A/B1 (`Input::commandes`, `libelles`) |
| `src/main.rs` | P3 (binaire mince) |
| `Cargo.toml` | P3 (`autobins`, `[[bin]]`, `robot`), P3.1-C1 (`fanal-protocol`), P3.1-D (`fanal-world`) |
| `Cargo.lock` | mêmes lots que `Cargo.toml` |
| `.github/workflows/ci.yml` | P3 (workspace, `cargo test --workspace`) + P3.1-C/D (membres ajoutés) |
| `docs/ARCHITECTURE.md` | P3 + P3.1-A/B1/C/D |
| `src/items.rs`, `src/survie.rs`, `src/nef.rs`, `src/inv.rs` | P3.1-C3 (types déplacés dans `fanal-protocol`) + P3.1-C4 (`butin`, `coque`, `geometrie`) selon le fichier |
| `src/nef.rs`, `src/barque.rs`, `src/mobs.rs`, `src/optique.rs`, `src/phares.rs` | préparation monde P3.1-A/B1/C4 (un seul lot fonctionnel, mais plusieurs étapes) |

## 3. Audit de `fanal-world` (exécuté + lecture)

### 3.1 Composition

`crates/fanal-world/Cargo.toml` : paquet `fanal-world` 0.1.0, édition 2021, `publish = false`,
dépendances `fanal-protocol` (chemin), `bytemuck` (derive), `flate2`, `glam` (bytemuck),
`rustc-hash` ; `[lints.clippy] too_many_arguments = "allow"` (la dérogation racine ne
s'applique pas à une autre crate).

`crates/fanal-world/src/lib.rs` : dix modules publics (`blocks`, `coque`, `gen`,
`geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world`) ; documentation de
crate sans dépendance interdite.

### 3.2 Dépendances réelles (graphe Cargo)

`cargo tree -p fanal-world --locked` (code 0) donne :

- directes : `bytemuck 1.25.2`, `fanal-protocol 0.1.0` (chemin), `flate2 1.1.11`,
  `glam 0.29.3`, `rustc-hash 2.1.5` ;
- transitives : `bytemuck_derive`, `proc-macro2`, `quote`, `syn`, `unicode-ident` ;
  `serde 1.0.230`, `serde_core`, `serde_derive`, `serde_json 1.0.157`, `itoa`, `memchr`,
  `zmij` ; `crc32fast`, `cfg-if`, `miniz_oxide`, `adler2`, `simd-adler32`.

Contrôles :

- `grep -c "wgpu\|winit\|cpal"` sur la sortie de `cargo tree` : **0** ;
- `cargo tree -p fanal-world -i wgpu` (et `winit`, `cpal`, `fanal`, `render`, `audio`,
  `items`, `nef`, `optique`) renvoie le code 101 « package ID specification … did not
  match any packages » : aucun de ces paquets n'est dans le graphe ;
- `cargo tree -p fanal -i wgpu`, `-i winit`, `-i cpal`, `-i fanal-world` : code 0
  (`fanal` dépend bien de `fanal-world` et des caisses graphiques) ;
- `cargo tree -p fanal-server` : code 101, car `fanal-server` est une cible binaire du
  paquet `fanal`, pas un paquet séparé (comportement attendu, déjà relevé en P3.1-D).

### 3.3 Réexports et accès

- `src/lib.rs` de `fanal` : `pub use fanal_world::{blocks, coque, gen, geometrie, mesh,
  noise, ruins, save, section, world};` — les chemins `fanal::blocks`, `fanal::world`…
  restent valables, y compris pour `tests/*.rs`.
- `Column::modifications(&self) -> &[(u32, State)]` est le seul élargissement public
  ajouté en P3.1-D ; `Column.diff` reste `pub(crate)`. Il est utilisé par
  `Game::blocs_modifies` (`src/game.rs`) ; aucun autre accès externe n'a été ajouté.
- Visibilités : les modules publics de `fanal-world` exposent leurs types et fonctions
  déjà `pub` dans l'ancien `fanal` ; rien n'a été rendu public « pour l'extraction »
  hors cet accesseur.
- Chemins résiduels : aucune déclaration `mod blocks;` &c. hors de
  `crates/fanal-world/src/lib.rs` (recherche dans `src/` et `crates/`). Les chemins
  internes à la crate (`crate::gen::CS`, `crate::section::…`) sont résolus dans
  `fanal-world` ; les références `fanal::world::…` des tests passent par les réexports.

### 3.4 Commandes et résultats

| Commande | Code | Résultat |
|---|---:|---|
| `cargo tree -p fanal-world --locked` | 0 | graphe ci-dessus, 0 caisse graphique |
| `cargo check -p fanal-world --locked` | 0 | — |
| `cargo test -p fanal-world --locked` | 0 | 13 réussis, 0 échec, 0 ignoré |
| `cargo clippy -p fanal-world --locked -- -D warnings` | 0 | aucun avertissement |

## 4. Validation fonctionnelle (exécutée)

Toutes les commandes ont été relancées le 29 décembre 2026 sur ce worktree, avant la
modification de P3.1-E1 (état P3.1-D seul), avec `source /tmp/cargo-env.sh`.

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | — |
| `cargo check --workspace --locked --all-targets` | 0 | — |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | — |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | 0 | — |
| `cargo clippy --workspace --locked --all-targets --features robot -- -D warnings` | 0 | — |
| `cargo test --workspace --locked` | 0 | **187 réussis, 0 échec, 5 ignorés** |
| `cargo build --release --locked --bins` | 0 | `fanal` 14 398 712 o, `fanal-server` 3 268 528 o |
| `cargo build --release --locked --features robot` | 0 | `fanal` 15 151 456 o, `fanal-server` 3 301 776 o |
| `cargo test --locked --test monde_p31c4` | 0 | 11 réussis |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1 réussi, 2 ignorés (outils manuels) |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 1 réussi, 2 ignorés (outils manuels) |
| `cargo test --locked --test protocole` | 0 | 6 réussis |
| `cargo test -p fanal-protocol --locked` | 0 | 53 réussis |
| `cargo test --locked --test serveur_dedie` | 0 | 4 réussis |
| `cargo test -p fanal-launcher --locked` | 0 | 23 réussis |

Répartition des 187 tests actifs : `fanal` (lib) 75, `fanal-world` 13, `monde_p31c4` 11,
`protocole` 6, `sauvegarde_p31c3` 1, `sauvegarde_p31c4` 1, `serveur_dedie` 4,
`fanal-launcher` 23, `fanal-protocol` 53. Tests ignorés (5) : 2 dans `sauvegarde_p31c3`,
2 dans `sauvegarde_p31c4` (outils manuels de référence), 1 dans `bench_monde` (banc
manuel release). Les cibles `fanal-server` et `main` n'ont pas de test propre (0).

### 4.1 Références de sauvegarde (exécuté)

Originaux (jamais modifiés, `sha256sum` avant et après identiques) :

- `/tmp/p31c3-reference-original` : `monde.json` `6f5a601d…`, `regions/r.0.0.fnl`
  `aa10881d…` ;
- `/tmp/p31c4-reference-original` : `monde.json` `573a07f4…`, `regions/r.-1.0.fnl`
  `dbba0d0f…`, `regions/r.0.-1.fnl` `d3e32a31…`, `regions/r.0.0.fnl` `d94b0e30…`.

Tests manuels relancés sur des **copies** (`/tmp/p31e0-c3-copie`,
`/tmp/p31e0-c4-copie`) avec `FANAL_P31C3_REF` / `FANAL_P31C4_REF` et `--ignored` :

- `reference_p31c3_relire` : code 0, « Référence P3.1-C3 relue » ;
- `reference_p31c4_relire` : code 0, « Référence P3.1-C4 relue ».

Comparaison copie/original après relecture-resauvegarde : tous les fichiers de
sauvegarde sont identiques ; seule différence, l'ajout attendu de `monde.json.bak`
(copie de secours écrite par `Game::save`, comme en P3.1-D).

### 4.2 Compatibilité réellement démontrée

- Sauvegardes : les deux références disponibles (P3.1-C3, P3.1-C4) se relisent et se
  resauvegardent sans changement d'octets (sur copies) ; les originaux sont intacts.
  Ce n'est pas une preuve pour les sauvegardes plus anciennes que P3.1-C3.
- Monde : `tests/monde_p31c4.rs` (11 tests : empreintes de génération et de maillage,
  butin, limites) vert.
- Protocole : `tests/protocole.rs` (6) et `fanal-protocol` (53) verts ; `VERSION_PROTOCOLE`
  vaut toujours 2 (vérifié par les tests et relu dans `crates/fanal-protocol/src/constantes.rs`).
- Serveur : `tests/serveur_dedie.rs` (4) vert avec de vrais clients headless en boucle locale.
- Launcher : 23 tests verts.

### 4.3 Tests non réalisés

- Tests graphiques (voir §5).
- Tests Windows (voir §6).
- Test réseau entre deux machines réelles et UPnP sur une box : impossible ici.
- Exécution réelle de GitHub Actions : non lancée (pas de push, pas de runner).
- Test `fanal --bench` : exécuté en release avec `robot` (§4.4) ; le binaire standard
  sans `DISPLAY` ne démarre pas (comportement connu).

### 4.4 Mesures de référence avant modification de P3.1-E1 (exécuté)

- `bench_monde` release, 3 exécutions : composants identiques aux 3 runs (970 quads,
  485 cut, 0 phase, 2 240 detail, 3 328 fluff, 1 240 water ; 5 820 sommets quads,
  6 808 sommets detail, 8 730 indices partagés) ; différentiel 1 024 entrées / 8 192 o ;
  contrôle `get` 208 400.
- Serveur dédié (3 créations + 3 rechargements, graine `p31c3`, rayon 4, 10 s, 0 invité,
  `--sans-upnp`) : codes 0 ; 1 199 ticks / 10 s (119,9 TPS) ; sauvegarde finale 2,8 à
  17,2 ms (arrêt total 63–78 ms) ; RSS max 66,6–69,1 Mio.
- `fanal --bench` (release robot) : code 0.

Les valeurs détaillées avant/après la petite modification de P3.1-E1 sont dans
`docs/PREPARATION-FANAL-CORE.md` §« Benchmarks » et dans le rapport de session.

## 5. Tests graphiques : impossibles sur cette machine

Constats exécutés : `DISPLAY` vide, `WAYLAND_DISPLAY` vide, `/dev/dri` absent,
`Xvfb`, `xvfb-run`, `weston` et `vulkaninfo` absents, 0 bibliothèque Vulkan trouvée par
`ldconfig -p | grep -ci vulkan`.

Conséquence : le client graphique ne peut pas être lancé ; aucun rendu, aucune image
n'a été vérifié. Les 14 points demandés restent **à réaliser sur la machine Windows de
l'utilisateur** :

1. lancer le client ;
2. créer un nouveau monde ;
3. vérifier visuellement le terrain ;
4. se déplacer ;
5. poser et casser des blocs ;
6. charger plusieurs chunks ;
7. vérifier l'eau ;
8. vérifier les ruines ;
9. vérifier les structures de néfs ;
10. ouvrir les inventaires et les coffres ;
11. sauvegarder ;
12. quitter et recharger ;
13. héberger une partie locale ;
14. rejoindre depuis un second client si possible.

Le seul programme « graphique » exécuté ici est `fanal --bench` (fonctionnalité `robot`),
qui n'initialise ni fenêtre ni `Renderer` : ce n'est pas un test graphique.

## 6. Tests Windows : impossibles sur cette machine

Machine Linux (VM partagée), aucun Windows disponible. Les builds release Linux
(std et `robot`) ont réussi ; les chemins Windows (`remplacer`, `windows_subsystem`,
boîtes d'erreur, `winit` Windows) ne sont pas exercés ici. Ils restent à vérifier sur
une machine Windows (au minimum : compilation, démarrage, sauvegarde/rechargement,
serveur console).

## 7. Proposition de découpage Git par lots (non exécutée)

Aucun commit n'est fait. Ordre proposé pour des commits locaux relus un par un ; chaque
lot doit passer `cargo fmt --check`, `cargo check --workspace --all-targets`, `cargo
clippy … -D warnings` et `cargo test --workspace` **à l'état intermédiaire**. Les
fichiers mixtes (§2.7) demandent une reconstruction manuelle (copie du fichier à l'état
du lot), pas un simple `git add`.

1. **Infrastructure initiale** — `src/lib.rs` (sans le réexport `fanal_world`), `src/lancement.rs`,
   `src/main.rs`, `src/tools.rs` (`--bench`), `src/render.rs` (compteurs), `src/audio.rs`
   (compteur), `src/ui.rs` (`Default`), `Cargo.toml` (`autobins`, `[[bin]]`, `robot`,
   sans les membres `crates/*`), `Cargo.lock` (état sans les crates), `docs/ARCHITECTURE.md`
   (sections P3 seulement), `src/bench.rs` (version sans les réexports `fanal-protocol`
   ajoutés après).
2. **Optimisation du différentiel P2.1 et mesures** — `src/world.rs` (version d'origine
   avec cache `diff`, avant déplacement), `src/game.rs` (partie `blocs_modifies` et tests
   `registre_des_blocs_modifies_*` uniquement), `docs/PERFORMANCES-MULTIJOUEUR.md` (partie
   P2.1), `RAPPORT-MULTIJOUEUR.md` (partie P2/P2.1).
3. **Serveur dédié** — `src/session.rs`, `src/serveur.rs`, `src/bin/fanal_server.rs`,
   `src/stats.rs`, `src/bench.rs` (bancs P2), `tests/serveur_dedie.rs`,
   `docs/SERVEUR-DEDIE.md`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md`,
   `docs/PERFORMANCES-MULTIJOUEUR.md` (suite), `src/app.rs` (partie extraction de
   `SessionHote`), `src/lib.rs` (modules `session`, `serveur`, `stats`, `bench`),
   `Cargo.toml` (`[[bin]] fanal-server`).
4. **Extraction protocole** — `crates/fanal-protocol/*` (14 fichiers), `src/items.rs`
   (`Stack` réexporté), `src/survie.rs` (`Sfx`, `Furnace`), `src/nef.rs` (`NefS`),
   `src/inv.rs` (`items::fits`), `src/reseau.rs` (réexports et conversions),
   `tests/protocole.rs`, `docs/PROTOCOLE-RESEAU.md`, `Cargo.toml`/`Cargo.lock` (membre
   `crates/fanal-protocol`), `src/lib.rs` (mention du noyau protocole), `src/bench.rs`
   (réexports protocole).
5. **Préparation monde** — `src/entree_simulation.rs`, `src/input.rs`, `src/touches.rs`,
   `src/butin.rs`, `src/coque.rs`, `src/geometrie.rs`, `src/section.rs`,
   `src/phares.rs`, `src/optique.rs`, `src/nef.rs`, `src/barque.rs`, `src/mobs.rs`,
   `src/survie.rs`, `src/game.rs` (partie entrées neutres et `libelles`),
   `src/session.rs` (partie entrée neutre), `src/reseau.rs` (conversions),
   `src/app.rs` (partie `Input::commandes`/libellés), `tests/monde_p31c4.rs`,
   `tests/sauvegarde_p31c3.rs`, `tests/sauvegarde_p31c4.rs`, `tests/bench_monde.rs`,
   `docs/PREPARATION-FANAL-WORLD.md`, `src/lib.rs` (modules `entree_simulation`, `butin`,
   `coque`, `geometrie`, `section`).
6. **Extraction `fanal-world`** — `crates/fanal-world/*` (12 fichiers), suppression de
   `src/{blocks,gen,mesh,noise,ruins,save,world}.rs`, `src/lib.rs` (réexport
   `fanal_world`), `src/game.rs` (`c.modifications()`), `Cargo.toml`/`Cargo.lock`
   (membre `crates/fanal-world`), `.github/workflows/ci.yml` (workspace complet),
   `docs/EXTRACTION-FANAL-WORLD.md`, ajouts P3.1-D dans les documents existants.

Difficultés réelles :

- `src/lib.rs`, `src/session.rs`, `src/app.rs`, `src/game.rs`, `src/reseau.rs`,
  `Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml` et `docs/ARCHITECTURE.md`
  contiennent des changements de plusieurs lots ; un commit par lot exige de
  reconstruire leur contenu intermédiaire (copies), pas un découpage automatique par
  hunks sans relecture ;
- les trois modules `coque`, `geometrie`, `section` n'existent pas dans `HEAD` : le lot
  « préparation monde » doit les créer, et le lot « extraction » les supprimer de `src/` ;
- le lot 1 ne compile pas seul sans ses dépendances de lots suivants si l'on prend les
  fichiers tels quels (par exemple `src/bench.rs` cite `fanal_protocol` et
  `tools.rs` appelle `bench`). Chaque commit intermédiaire doit être compilé et testé
  avant de passer au suivant.

## 8. Limites de cette stabilisation

- Aucune preuve de rendu, aucun test Windows, aucun test réseau réel.
- Les sauvegardes antérieures à P3.1-C3 ne sont pas disponibles pour test.
- Le découpage Git proposé n'a pas été exécuté ni testé commit par commit.
- Les mesures de performance varient fortement sur cette VM partagée ; aucun écart
  n'est attribué à P3.1-D ni à P3.1-E1 sans mesure répétée.
