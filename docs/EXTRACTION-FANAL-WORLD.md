# Extraction de `fanal-world` — lot P3.1-D

Ce document décrit la création réelle de la crate `crates/fanal-world` et le déplacement
des responsabilités du monde voxel hors du paquet `fanal`. Il complète
[PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md) (audit et préparation du lot
P3.1-C4) et [DEPENDANCES-MOTEUR.md](DEPENDANCES-MOTEUR.md).

**Aucun commit, aucun push, aucun changement de branche.** Le protocole reste en version 2,
le format des sauvegardes, les identifiants de blocs, les règles de jeu, la génération et
le maillage ne changent pas.

**Verdict : A** (lot pleinement réussi). Les critères d'acceptation sont satisfaits : la
crate existe et compile seule (`cargo check`, `cargo test` et `cargo clippy -p fanal-world
--locked` code 0), ne dépend ni de `fanal`, ni du rendu, ni de l'audio, les dix modules
sont extraits, les tests restent verts, le protocole reste en version 2 et les références
de sauvegarde, de génération et de maillage restent compatibles. Les limites de
validation sont indiquées au §10.4 et au §11.

## 1. Synthèse

- La crate `crates/fanal-world` existe et compile seule (`cargo check -p fanal-world
  --locked --all-targets` code 0 ; `cargo test -p fanal-world --locked` 13 tests verts ;
  `cargo clippy -p fanal-world --locked --all-targets -- -D warnings` code 0). Elle est membre du workspace et
  dépendance de `fanal` (chemin `crates/fanal-world`).
- Dix modules déplacés (6 435 lignes de code + 21 lignes de `lib.rs`) : `blocks`, `coque`,
  `gen`, `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world`.
- `fanal` réexporte ces modules aux anciens chemins :
  `pub use fanal_world::{blocks, coque, gen, geometrie, mesh, noise, ruins, save, section, world};`.
  `fanal::world::World`, `fanal::blocks::id`, `fanal::mesh::build`… restent valables, avec
  la même identité de types.
- Le cycle interne `gen ↔ ruins` reste dans la même crate (classe 5, non bloquant). Aucun
  cycle n'existe entre `fanal-world` et `fanal`.
- Dépendances de `fanal-world` : `fanal-protocol` (pour `Snd`), `bytemuck`, `flate2`,
  `glam`, `rustc-hash`, bibliothèque standard. Aucune dépendance à `wgpu`, `winit`, `cpal`,
  `fanal`, ni à un module de rendu, d'audio, de jeu, de réseau ou de serveur.
- Seule visibilité élargie : `Column::modifications(&self) -> &[(u32, State)]`, accesseur
  ciblé qui remplace la lecture du champ `pub(crate) Column.diff` par `game.rs`.
  `Column.diff` reste `pub(crate)` dans `fanal-world`.
- Tests : **187 tests actifs réussis, 0 échec, 5 ignorés** (185 avant le lot + 2 tests de
  disposition de `DV` et de comptage de sommets/indices ajoutés dans `mesh`).
- Compatibilité : empreintes de génération, de maillage et de butin identiques ;
  sauvegardes de référence P3.1-C3 et P3.1-C4 relues et resauvegardées avec empreintes
  SHA-256 identiques ; nouvelles références créées après extraction identiques octet pour
  octet aux originales.
- Mesures : la VM est bruitée ; aucun gain de FPS, de TPS ou de RAM n'est revendiqué. Les
  binaires release mesurés augmentent légèrement (crate séparée, pas de LTO) : voir §10.
- Non testés ici : client graphique fenêtré, GPU, Windows, UPnP réel, vrai réseau
  multi-machines, GitHub Actions réelle.

## 2. État Git initial (D0)

- Branche : `freebuff/0ceeca78f8d957b64a5c1200`. HEAD :
  `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`. Aucune branche changée.
- Le worktree contenait déjà les lots P1 à P3.1-C4 non commités (modifications suivies et
  nouveaux fichiers : `crates/fanal-protocol`, `src/lib.rs`, `src/bin/`, `tests/`, `docs/`).
  Ils sont conservés.
- Validations initiales : `cargo fmt --all -- --check` code 0 ; `cargo test --workspace
  --locked` code 0, **185 tests actifs, 0 échec, 5 ignorés**.
- Références disponibles : `/tmp/p31c4-reference-original` et
  `/tmp/p31c3-reference-original` (avec empreintes SHA-256), copies intactes associées.
- `crates/fanal-world` n'existait pas.

## 3. Audit D0 des modules à extraire

| Module | Dépendances internes | Appelants externes (dans `fanal`) | Visibilités problématiques | Risque |
|---|---|---|---|---|
| `blocks` | `fanal-protocol` (`Snd`) | presque tous les modules ; tests | aucune (`pub` partout, `tx` avec `allow(dead_code)`) | faible |
| `noise` | aucune | `gen`, `ruins`, `mesh`, `butin`, `audio`, `env`, `hameaux`, `meteo`, `mobs`, `optique`, `textures`, `game`, `tools`, `tests` | aucune | nul |
| `geometrie` | `glam` | `mesh`, `ruins`, `optique` (réexport), `game` (réexport), tests | aucune | nul |
| `coque` | `blocks`, `glam`, `rustc-hash` | `ruins`, `nef` (réexport) | aucune | faible |
| `section` | `gen` (`CS`, `H`), `std::sync::Arc` | `world` (réexport), `save`, `mesh`, tests | aucune | faible ; dépend de `gen`, déplacé avec lui en D2 |
| `gen` | `blocks`, `noise`, `ruins` | `world`, `ruins`, `mesh`, `section`, `game`, `app`, `serveur`, `carte`, `carnet`, `meteo`, `mobs`, `leviathan`, `hameaux`, `survie`, `tools`, `tests`, `bench` | aucune (`Gen.seed` et `Gen.sans_ruines` publics) | moyen ; cycle `gen ↔ ruins` (classe 5) ; empreintes épinglées |
| `ruins` | `blocks`, `gen`, `noise`, `coque`, `geometrie` | `gen`, `game`, `app`, `harnais`, `tools`, `tests` | aucune | faible |
| `mesh` | `blocks`, `gen`, `noise`, `section`, `geometrie`, `bytemuck`, `glam` | `world`, `render`, `models`, `bench`, `tests` | aucune ; format de `DV` lié aux shaders | moyen ; empreintes épinglées |
| `save` | `section`, `flate2`, `bytemuck`, `std` | `world`, `game`, `app`, `album`, `chant`, `lancement`, `tools`, `tests` | aucune (`MAGIC`, `Region`, `read`, `decode` privés ; tests internes au module) | faible ; format strict |
| `world` | `blocks`, `gen`, `mesh`, `save`, `section`, `rustc-hash`, `std` | `game`, `app`, `render`, `player`, `serveur`, `session`, `bench`, `tools`, `tests` | **`Column.diff` est `pub(crate)` et lu par `game.rs:2356`** ; champs internes de `World` déjà privés | moyen ; fils d'ouvriers ; solution : accesseur public ciblé |

Points vérifiés : aucune dépendance graphique, audio ou réseau dans les dix modules ; seul
`blocks` utilise une autre crate du workspace (`fanal-protocol` pour `Snd`). Aucun autre
accès hors module à un élément non public (les champs privés de `World` ne l'étaient déjà
pas accessibles). `crates/fanal-protocol` reste inchangée.

## 4. Architecture avant / après

### 4.1 Avant P3.1-D (dans `src/`)

```mermaid
flowchart LR
    subgraph FANAL["fanal (paquet unique)"]
        BLOCKS[blocks] --> PROTO[fanal-protocol]
        GEN[gen] --> BLOCKS
        GEN --> NOISE[noise]
        GEN <--> RUINS[ruins]
        RUINS --> COQUE[coque]
        RUINS --> GEO[geometrie]
        SECTION[section] --> GEN
        MESH[mesh] --> BLOCKS
        MESH --> GEN
        MESH --> NOISE
        MESH --> SECTION
        MESH --> GEO
        SAVE[save] --> SECTION
        WORLD[world] --> BLOCKS
        WORLD --> GEN
        WORLD --> MESH
        WORLD --> SAVE
        WORLD --> SECTION
        GAME[game] --> WORLD
        GAME --> RUINS
        RENDER[render] --> MESH
        RENDER --> WORLD
        SERVEUR[serveur] --> GAME
    end
```

### 4.2 Après P3.1-D

```mermaid
flowchart LR
    subgraph FW["crates/fanal-world"]
        BLOCKS[blocks] --> PROTO[fanal-protocol]
        GEN[gen] --> BLOCKS
        GEN --> NOISE[noise]
        GEN <--> RUINS[ruins]
        RUINS --> COQUE[coque]
        RUINS --> GEO[geometrie]
        SECTION[section] --> GEN
        MESH[mesh] --> BLOCKS
        MESH --> GEN
        MESH --> NOISE
        MESH --> SECTION
        MESH --> GEO
        SAVE[save] --> SECTION
        WORLD[world] --> BLOCKS
        WORLD --> GEN
        WORLD --> MESH
        WORLD --> SAVE
        WORLD --> SECTION
    end
    subgraph FANAL["fanal (reste du paquet)"]
        GAME[game] --> WORLD
        GAME --> RUINS
        GAME --> BUTIN[butin]
        RENDER[render] --> MESH
        RENDER --> WORLD
        SERVEUR[serveur] --> GAME
        NEF[nef] --> COQUE
        OPTIQUE[optique] --> GEO
        PHARES[phares] --> RUINS
    end
    FW --> PROTO
```

Les flèches entre les deux groupes vont toutes de `fanal` vers `fanal-world`. Aucune
arête de `fanal-world` ne sort vers `fanal`, le rendu, l'audio, le jeu, le réseau ou le
serveur. Le seul cycle interne est `gen ↔ ruins` dans la même crate.

## 5. Étapes D1 à D5 et validations intermédiaires

| Étape | Contenu | Dépendances ajoutées | Validation (code de sortie) |
|---|---|---|---|
| D1 | Création de `crates/fanal-world` (`Cargo.toml`, `lib.rs`) ; déplacement de `blocks`, `noise`, `geometrie`, `coque` ; `fanal` réexporte ces 4 modules | `fanal-protocol`, `glam` (`bytemuck`), `rustc-hash` | fmt 0, check std/robot 0, clippy std/robot 0, `cargo test --workspace --locked` 0 (185 actifs) |
| D2 | Déplacement de `gen`, `ruins` et `section` (qui importe `gen::{CS, H}`) ; réexports | — | idem : 0 (185 actifs) |
| D3 | Déplacement de `mesh` ; ajout de 2 tests internes (`DV`, cube) ; `[lints.clippy] too_many_arguments = "allow"` repris du `Cargo.toml` racine | `bytemuck` | 1er clippy en échec (`too_many_arguments` sur `box_faces`, `flush` : la dérogation du paquet racine ne s'applique pas à une autre crate) ; corrigé par la section `lints` de `fanal-world` ; puis fmt/check/clippy 0, tests 0 (187 actifs) |
| D4 | Déplacement de `save` | `flate2` | fmt/check/clippy 0, tests 0 (187 actifs) |
| D5 | Déplacement de `world` ; ajout de `Column::modifications()` ; `game.rs` lit `c.modifications()` | — | fmt/check/clippy 0, tests 0 (187 actifs) |

L'ordre diffère de la liste indicative du lot sur un point : `section` est déplacé en D2
avec `gen` au lieu de D1, car `section.rs` importe `CS` et `H` depuis `gen`. Aucune
constante n'a été dupliquée ni déplacée.

## 6. Structure finale de la crate

```text
crates/
├── fanal-protocol/          # existante (P3.1-C1 à C3), inchangée
└── fanal-world/
    ├── Cargo.toml
    └── src/
        ├── lib.rs           # déclare les 10 modules publics
        ├── blocks.rs        # 964 lignes
        ├── coque.rs         # 142
        ├── gen.rs           # 1130
        ├── geometrie.rs     # 77 (3 tests)
        ├── mesh.rs          # 1101 (2 tests ajoutés)
        ├── noise.rs         # 159
        ├── ruins.rs         # 1264
        ├── save.rs          # 557 (7 tests)
        ├── section.rs       # 51
        └── world.rs         # 990 (1 test)
```

`crates/fanal-world/Cargo.toml` :

```toml
[package]
name = "fanal-world"
version = "0.1.0"
edition = "2021"
publish = false

[dependencies]
fanal-protocol = { path = "../fanal-protocol" }
bytemuck = { version = "1", features = ["derive"] }
flate2 = "1"
glam = { version = "0.29", features = ["bytemuck"] }
rustc-hash = "2"

[lints.clippy]
too_many_arguments = "allow"
```

Le `Cargo.toml` racine ajoute `"crates/fanal-world"` aux membres du workspace et
`fanal-world = { path = "crates/fanal-world" }` aux dépendances de `fanal`. Les versions
des autres dépendances sont inchangées.

## 7. Modules, API publique, réexports et visibilités

| Module | Éléments publics principaux | Notes |
|---|---|---|
| `blocks` | `State`, `id`, `meta`, `state`, constantes d'identifiants, `Kind`, `Tool`, `Block`, `tx`, `table`, `def`, `Flat`, `flat`, `opaque`, `emission`, `LUEURS`, `filtre`, `face_tex`, `FRONT`, `SHAPES`, `shape`, `shape_meta`, `Box6`, `rot_box`, `shape_boxes`, `boxes`, `door_box`, `wet`, `replaceable`, réexport `Snd` | identifiants et tables inchangés |
| `noise` | `hash2`, `hash3`, `unit`, `lerp`, `smooth`, `n2`, `n3`, `fbm2`, `ridge2`, `Rng` | inchangé |
| `geometrie` | `DIRECTIONS`, `normale` | 3 tests unitaires |
| `coque` | `turn_state`, `spin`, `esquisse` | inchangé |
| `section` | `SEC`, `NS`, `Sec`, `Secs`, `secs`, `li` | importe `crate::gen::{CS, H}` |
| `gen` | `CS`, `H`, `SEA`, `VOL`, `Biome`, `Surf`, `Gen`, `seed_from`, `Painter`, `tree_*`, etc. | algorithmes et ordre des tirages inchangés |
| `ruins` | `HAUT`, `first`, `phares`, `foyer`, `nom`, `Lieu`, `epaves`, `lieux`, `bare`, `chantier`, `place`, `temples`, `liste` | cache `CACHE` inchangé |
| `mesh` | `Input`, `DV`, `MeshOut`, `DIR`, `Vol`, `build`, `build_small`, `face_corners`, `FAR_TILE`, `FAR_STEP`, `FAR_N`, `far_tile` | 2 tests ajoutés : disposition mémoire de `DV` (16 octets, alignement 2, décalages 0/6/8/10/12/14/15, aller-retour `bytemuck`) ; cube `build_small` (6 quads, 24 sommets, 36 indices implicites, `dirs = [0,1,2,3,4,5,6]`, aucun détail/fluff/eau) |
| `save` | `Store` (`new`, `prendre_erreurs`, `get`, `put`, `flush`), `remplacer`, `ecrire_atomique`, `root` | format des régions inchangé ; 7 tests internes (déplacés) |
| `world` | `SKY`, `Stage`, `Column`, `Job`, `Done`, `World`, `ordre_colonnes`, `LightBox`, `World::{new_mode, desactiver_maillage, set_radius, set_sim_radius, blocs_simulation, get, loaded, light, block_light, sky_light, set, flush_edits, stream, busy, want_far, forget_far, diff_entrees, diff_octets, save_all}`, `Column::{diff_octets, modifications}` | 1 test interne (déplacé) |

Réexports côté `fanal` :

- `src/lib.rs` : `pub use fanal_world::{blocks, coque, gen, geometrie, mesh, noise, ruins,
  save, section, world};`. Les chemins `fanal::…` et `crate::…` dans `fanal` fonctionnent
  comme avant (`fanal::world::li`, `crate::blocks::*`, `crate::gen::CS`, etc.).
- Réexports existants conservés : `optique::{normale, SENS}` → `geometrie` ;
  `game::DIRS` → `geometrie::DIRECTIONS` ; `nef::{esquisse, spin, turn_state}` → `coque` ;
  `world::{li, secs, Sec, Secs, NS, SEC}` → `section` (le module `world` réexporte toujours
  `section`, désormais dans la même crate).
- `butin` reste dans `fanal` (règles de jeu, dépend de `items`) ; `phares` l'appelle
  toujours. `src/lib.rs` garde `pub mod butin;`.

Changements de visibilité et d'API :

- **Ajout** : `Column::modifications(&self) -> &[(u32, State)]` dans `fanal-world::world`.
  Elle rend le cache des modifications en lecture seule, trié par index de colonne
  (`y << 10 | z << 5 | x`), avec le bloc naturel d'origine. Seul `game.rs` l'utilise
  (`blocs_modifies`, accueil d'un invité) ; le comportement et l'ordre de sortie sont
  inchangés (test de comparaison P3.1-C3 et sauvegarde P3.1-C4).
- **Inchangé** : `Column.diff` reste `pub(crate)` (visible dans `fanal-world` seulement) ;
  les champs déjà privés de `World` et `Store` le restent ; `Job`, `Done`, `LightBox`,
  `Gen`, `Column` et leurs champs publics restent publics.
- Aucun autre élargissement de visibilité.

## 8. Dépendances et absence de dépendances interdites

`cargo tree -p fanal-world --locked` (code 0) :

```text
fanal-world v0.1.0
├── bytemuck v1.25.2
│   └── bytemuck_derive v1.12.1 (proc-macro)
├── fanal-protocol v0.1.0
│   ├── serde v1.0.230
│   └── serde_json v1.0.157
├── flate2 v1.11
│   ├── crc32fast v1.5.6
│   └── miniz_oxide v0.9.1
├── glam v0.29.3
│   └── bytemuck v1.25.2 (*)
└── rustc-hash v2.1.5
```

`cargo metadata --locked --format-version 1` (code 0) : dépendances directes de
`fanal-world` = `bytemuck`, `fanal-protocol`, `flate2`, `glam`, `rustc-hash`. `fanal`
ajoute `fanal-world` à ses dépendances directes ; `fanal-protocol` reste à `serde` et
`serde_json`.

Vérifications inverses depuis `fanal-world` (`cargo tree -p fanal-world --locked -i <nom>`) :

| Recherche | Code | Sortie | Lecture |
|---|---:|---|---|
| `-i wgpu` | 101 | `package ID specification \`wgpu\` did not match any packages` | absent du graphe de `fanal-world` |
| `-i winit` | 101 | idem | absent |
| `-i cpal` | 101 | idem | absent |
| `-i fanal` | 101 | idem | absent (la dépendance va dans l'autre sens) |
| `-i render`, `audio`, `items`, `nef`, `optique` | 101 | idem | ces noms ne sont pas des paquets Cargo : modules de `fanal`, absents de `fanal-world` |

Pour distinguer « paquet absent du graphe » d'une erreur de configuration, les mêmes
recherches depuis le paquet `fanal` donnent code 0 : `cargo tree -p fanal --locked -i wgpu`
→ `wgpu v24.0.5 └── fanal v1.6.0`, idem `winit`, `cpal`, `fanal-world`.

- `cargo tree -p fanal-server` échoue (code 101) car `fanal-server` est une **cible
  binaire** du paquet `fanal`, pas un paquet. Le paquet `fanal` dépend toujours de `wgpu`,
  `winit` et `cpal` : `fanal-server` les compile et les lie encore (sans les initialiser à
  l'exécution). Leur retrait demande la séparation de `fanal-core` puis du client/rendu.
- Audit des imports de `crates/fanal-world/src` : uniquement `std`, `glam`, `bytemuck`,
  `flate2`, `rustc_hash`, `fanal_protocol` et les modules de la crate. Aucun import de
  `wgpu`, `winit`, `cpal`, `fanal`, `render`, `audio`, `reseau`, `session`, `serveur`,
  `game`, `items`, `survie`, `nef`, `optique`, `models`, `player`, `ui`, `carnet`.

## 9. Compatibilité et non-régression

- **Génération** : empreintes FNV-1a 64 bits épinglées en P3.1-C4 (37 colonnes sur
  5 graines + 3 colonnes sans ruines) inchangées ; `tests/monde_p31c4.rs` vert (11 tests).
  Le phare `[-1791, 80, -1809]` traverse toujours deux colonnes ; l'ordre de génération
  reste indifférent.
- **Maillage** : empreintes et compteurs des sections `(0,0)` et `(1,-3)` inchangés
  (quads 970 / cut 485 / phase 0 / detail 2 240 / fluff 3 328 / water 1 240 pour `(0,0)` ;
  quads 2 257 / cut 154 / phase 14 pour `(1,-3)`), petits volumes identiques ; faces
  visibles/cachées, verre, limites de sections, coins et normales inchangés.
- **Butin** : 14 tirages identiques (test inchangé ; `butin` reste dans `fanal`).
- **Monde et différentiel P2.1** : `World::get`/`World::set`, retrait de l'entrée au retour
  à l'état naturel, limites de colonnes et de hauteur, sauvegarde/rechargement du registre
  inchangés (tests inchangés).
- **Sauvegardes** : format des régions (16×16, zlib, en-tête `FANALRG1`, écriture atomique,
  quarantaine `.corrompu`) inchangé. Outils ignorés exécutés avec les références réelles :

| Référence | Test | Code | Empreintes |
|---|---|---:|---|
| P3.1-C4 `/tmp/p31c4-reference-original` | copie relue, vérifiée, resauvegardée, relue (2 passes) | 0 | `monde.json` `573a07f4…`, `r.-1.0.fnl` `dbba0d0f…`, `r.0.-1.fnl` `d3e32a31…`, `r.0.0.fnl` `d94b0e30…` : identiques ; `.bak` identique au fichier ; original `sha256sum -c` OK |
| P3.1-C4 nouvelle référence après extraction | `reference_p31c4_creer` | 0 | 4 fichiers identiques octet pour octet à l'original |
| P3.1-C3 `/tmp/p31c3-reference-original` | copie relue, vérifiée, resauvegardée, relue (2 passes) | 0 | `monde.json` `6f5a601d…`, `r.0.0.fnl` `aa10881d…` : identiques ; original `sha256sum -c` OK |
| P3.1-C3 nouvelle référence après extraction | `reference_p31c3_creer` | 0 | 2 fichiers identiques octet pour octet à l'original |

  Limite : seules les références récentes disponibles (P3.1-C3 et P3.1-C4) sont testées.
- **Blocs** : identifiants, tables, formes, textures de face, états et `Snd` inchangés
  (fichier déplacé sans modification de contenu).
- **Protocole** : `VERSION_PROTOCOLE = 2` inchangé, aucun fichier de `fanal-protocol`
  modifié ; `tests/protocole.rs` 6 verts, `fanal-protocol` 53 verts.
- **Sauvegarde de référence / outils** : voir §12 pour les commandes.

## 10. Benchmarks avant / après

Conditions : VM Linux partagée, 4 processeurs visibles (AMD Ryzen 7 3800X), 8 Go de RAM,
profil `release`, graine `fanal`, rayon 2 pour le chargement. `bench_monde` : 3 exécutions
avant et 3 après ; `fanal --bench` : 1 exécution après (la sortie « avant » est celle du
lot P3.1-C4 sur les mêmes sources, quelques minutes plus tôt, car `--bench` exige la
fonctionnalité `robot` et le binaire standard ne l'exécute pas). Valeurs médianes des
exécutions pour P50/P95/P99/max ; les écarts sont dans le bruit de la VM.

### 10.1 `tests/bench_monde.rs` (release, 3 exécutions avant / 3 après)

| Mesure | Avant (médiane) | Après (médiane) |
|---|---:|---:|
| Génération colonne, P50 | 4 633 µs | 4 259 µs |
| Génération colonne, P95 / P99 / max | 10 492 / 21 335 / 21 335 µs | 11 632 / 15 444 / 15 444 µs |
| Maillage section (0,0), P50 | 1 857 µs | 1 569 µs |
| Maillage section (0,0), P95 / P99 / max | 4 876 / 5 690 / 5 690 µs | 1 798 / 3 371 / 3 371 µs |
| Quads / cut / phase / detail / fluff / water | 970 / 485 / 0 / 2 240 / 3 328 / 1 240 | identiques aux 3 exécutions |
| Sommets quads / detail / indices partagés | 5 820 / 6 808 / 8 730 | identiques |
| Chargement monde rayon 2 | 168,4 ms | 137,5 ms |
| `get` 1 000 blocs, P50 / P95 / P99 / max | 10,94 / 12,60 / 23,92 / 33,02 µs | 6,76 / 8,38 /25,80 / 60,73 µs |
| `set` 1 024 blocs, P50 / P95 / P99 / max | 0,14 / 0,19 / 0,29 / 11,89 µs | 0,10 / 0,13 / 0,19 / 8,42 µs |
| Différentiel après 1 024 écritures | 1 024 entrées / 8 192 o | 1 024 entrées / 8 192 o |
| Retour à l'état initial | 0 entrée, 0,121 ms | 0 entrée, 0,122 ms |
| Sauvegarde monde, P50 / P99 / max | 13,75 / 15,90 / 15,90 ms | 6,38 / 7,43 / 7,43 ms |
| Rechargement monde, P50 / max | 248,70 / 256,91 ms | 193,02 / 202,18 ms |
| RSS | 27,8 Mio | 32,3 Mio |

Détail des 3 exécutions P50 : génération avant 5 736 / 4 633 / 4 633 µs, après
4 259 / 4 106 / 4 955 µs ; maillage avant 1 908 / 1 857 / 1 748 µs, après
1 569 / 1 566 / 1 592 µs ; rechargement avant 254 / 239 / 249 ms, après 199 / 169 / 193 ms.
Contrôle de lecture : somme 208 400 identique. Les compteurs de géométrie sont inchangés.

### 10.2 `fanal --bench` (release robot, 1 exécution)

Les tableaux A à F gardent les mêmes tailles : instantané représentatif 4 joueurs
31 356 octets ; banc F 90 instantanés, 2 822 040 octets UDP, 2 822 866 octets TCP+UDP ;
`monde.json` 3 099 octets. Banc E, 1 joueur, 1 500 ticks : P50 0,007 ms avant/après, P95
0,017 → 0,016 ms, P99 0,030 → 0,026 ms, max 1,451 → 0,058 ms ; 4 joueurs : P50 0,010 ms
avant/après. Banc F : sérialisation hôte moyenne 156,8 → 118,5 µs, désérialisation invitée
239,3 → 246,1 µs. Aucun de ces écarts n'est attribuable à l'extraction (code de simulation
inchangé, VM partagée).

### 10.3 Serveur dédié (3 créations + 3 rechargements, graine `p31c3`, rayon 4, 10 s, 0 invité)

| Médiane | Création avant | Création après | Rechargement avant | Rechargement après |
|---|---:|---:|---:|---:|
| Chargement du monde | 307 ms | 284 ms | 490 ms | 279 ms |
| Démarrage complet | 318 ms | 291 ms | 492 ms | 280 ms |
| TPS | 120,0 | 120,0 | 119,6 | 120,0 |
| Sauvegarde et arrêt | 10,1 ms | 8,4 ms | 6,4 ms | 18,4 ms |
| CPU | 2,59 s | 2,40 s | 3,41 s | 2,33 s |
| RSS max | 67,8 Mio | 66,8 Mio | 67,9 Mio | 67,3 Mio |

Tous les codes de sortie sont 0. Le rechargement avant a un run lent (328 / 490 / 508 ms)
et le rechargement après un run de sauvegarde à 128,7 ms (3 runs : 128,7 / 18,4 / 6,0 ms) :
VM partagée, aucun gain ni régression revendiqué. Compteurs graphiques/audio/fenêtre/maillage
0/0/0/0 à 0, 75 à 78 colonnes chargées, 0 maillée.

### 10.4 Tailles des binaires et limites

| Binaire | Avant | Après | Écart |
|---|---:|---:|---:|
| `fanal` release standard | 14 363 360 o | 14 398 712 o | +35 352 o |
| `fanal-server` release standard | 3 224 240 o | 3 268 528 o | +44 288 o |
| `fanal` release `robot` | 15 089 736 o | 15 151 456 o | +61 720 o |
| `fanal-server` release `robot` | 3 256 176 o | 3 301 776 o | +45 600 o |

L'augmentation est mesurée, pas expliquée par une mesure isolée : le déplacement vers une
crate séparée change les unités de compilation et empêche l'optimisation entre crates
(profil release sans LTO). Aucun impact fonctionnel connu. Limites : pas de client
graphique, pas de GPU, pas de test Windows, UPnP réel ni réseau multi-machines ; CI GitHub
Actions non exécutée.

## 11. Risques et limites de l'extraction

- **Cycle `gen ↔ ruins`** conservé dans la même crate : acceptable (classe 5) ; le séparer
  demanderait deux crates et un autre lot.
- **`section` dépend de `gen`** pour `CS` et `H` : déplacé avec `gen` ; une future crate
  `fanal-core` ou un module de constantes pourrait inverser cette dépendance.
- **Réexports de modules** : `fanal::blocks`, `fanal::world`… sont des réexports de
  `fanal_world`. Les chemins d'import restent valables, mais la documentation de haut
  niveau doit indiquer que le code vit dans `crates/fanal-world/src`. `rustdoc` montre les
  deux chemins.
- **Visibilité** : `game.rs` utilise `Column::modifications()` ; `Column.diff` n'est plus
  lisible hors de `fanal-world`. Aucun autre élargissement.
- **Format figé** : `DV` (16 octets, `#[repr(C)]`), les régions zlib, les identifiants de
  blocs et les empreintes de génération sont protégés par tests ; ne pas modifier la
  représentation des sommets sans mettre à jour shaders et tests.
- **Fils d'ouvriers** : `World::drop` arrête toujours la file (`clear` + condvar) ; testé
  indirectement par les sauvegardes et le serveur ; le comportement n'a pas changé.
- **`fanal-server`** reste lié à `wgpu`, `winit` et `cpal` (paquet `fanal`) ; l'extraction
  de `fanal-world` ne change pas son niveau d'indépendance à la compilation, seulement son
  périmètre de dépendances internes.
- **Binaire** : augmentation mesurée de 35 à 62 Ko selon la variante (voir §10.4).

## 12. Tests, validations et commandes

Validations finales (toutes exécutées dans ce lot) :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | — |
| `cargo check --workspace --locked --all-targets` | 0 | — |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | — |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | 0 | — |
| `cargo clippy --workspace --locked --all-targets --features robot -- -D warnings` | 0 | — |
| `cargo test --workspace --locked` | 0 | 187 actifs, 0 échec, 5 ignorés |
| `cargo build --release --locked --bins` | 0 | tailles §10.4 |
| `cargo build --release --locked --features robot` | 0 | tailles §10.4 ; `fanal --bench` code 0 |
| `cargo test --locked --test monde_p31c4` | 0 | 11 réussis |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1 réussi, 2 ignorés |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 1 réussi, 2 ignorés |
| `cargo test --locked --test serveur_dedie` | 0 | 4 réussis |
| `cargo test --locked --test protocole` | 0 | 6 réussis |
| `cargo test --locked -p fanal-protocol` | 0 | 53 réussis |
| `cargo test --locked -p fanal-launcher` | 0 | 23 réussis |
| `reference_p31c4_relire`, `reference_p31c4_creer` (ignorés, `FANAL_P31C4_REF`) | 0 | §9 |
| `reference_p31c3_relire`, `reference_p31c3_creer` (ignorés, `FANAL_P31C3_REF`) | 0 | §9 |
| `tests/bench_monde.rs --ignored` (release, 3 fois) | 0 | §10.1 |
| `cargo check -p fanal-world --locked --all-targets` | 0 | crate seule |
| `cargo test -p fanal-world --locked` | 0 | 13 réussis |
| `cargo clippy -p fanal-world --locked --all-targets -- -D warnings` | 0 | — |
| `cargo tree -p fanal-world --locked` | 0 | §8 |
| `cargo metadata --locked --format-version 1` | 0 | §8 |
| `cargo tree -p fanal-world --locked -i wgpu` (et `winit`, `cpal`, `fanal`) | 101 | absents du graphe (§8) |
| `cargo tree -p fanal --locked -i wgpu` (et `winit`, `cpal`, `fanal-world`) | 0 | présents côté `fanal` (§8) |

Répartition des 187 tests actifs (workspace) :

| Cible | Tests actifs | Ignorés |
|---|---:|---:|
| `fanal-world` (unittests) | 13 | 0 |
| `fanal` (unittests) | 75 | 0 |
| `tests/monde_p31c4.rs` | 11 | 0 |
| `tests/protocole.rs` | 6 | 0 |
| `tests/sauvegarde_p31c3.rs` | 1 | 2 |
| `tests/sauvegarde_p31c4.rs` | 1 | 2 |
| `tests/serveur_dedie.rs` | 4 | 0 |
| `tests/bench_monde.rs` | 0 | 1 |
| `fanal-launcher` | 23 | 0 |
| `fanal-protocol` | 53 | 0 |
| **Total** | **187** | **5** |

Les 11 tests unitaires déplacés (`geometrie` 3, `save` 7, `world` 1) sont dans
`fanal-world` (13 avec les 2 tests de maillage ajoutés) ; `fanal` passe de 86 à 75 tests
unitaires. Aucun test supprimé ni affaibli.

Serveur dédié et invités headless : `tests/serveur_dedie.rs` reste à 4 tests verts ; il
lance le vrai binaire `fanal-server` sans `DISPLAY` ni `WAYLAND_DISPLAY` et utilise de
vrais clients réseau `Invite` (TCP/UDP en boucle locale, sans `Renderer`), dont deux
invités headless simultanés, la réception des instantanés, la déconnexion et le code de
sortie 0. Ces clients ne sont ni graphiques ni sur deux machines. Les 3 créations et
3 rechargements headless (`fanal-server --monde … --creer --graine p31c3 --rayon 4
--duree 10 --sans-upnp`) donnent code 0 (§10.3).

## 13. Suite proposée

1. **P3.1-E — `fanal-core`** : extraire le gameplay et la simulation qui ne dépendent ni
   du rendu ni de la fenêtre (`entree_simulation`, `butin`, `items`, `survie`, `joueur`,
   `player`, `game` sans `frame`/`camera`/`carnet`), en cassant les cycles restants
   (`game ↔ modules de gameplay`, `game ↔ reseau` via `Meta`/`RoleJeu`).
2. **P3.1-F — `fanal-render` et client** : sortir `wgpu`, `winit`, `cpal`, `render`,
   `audio`, `app`, `lancement` du paquet serveur ; `fanal-server` devient un binaire mince
   dépendant de `fanal-core` (et `fanal-world`/`fanal-protocol`) sans caisses graphiques.
3. Ensuite seulement, envisager `fanal-server` comme paquet distinct et alléger la CI.

Voir [PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md) pour l'audit antérieur et
[DEPENDANCES-MOTEUR.md](DEPENDANCES-MOTEUR.md) §12 pour la mise à jour des dépendances.
