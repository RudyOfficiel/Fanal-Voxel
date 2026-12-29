# P3.1-E4-C — Neutralisation des types géométriques `EV`, `EInst` et `UV`

Lot P3.1-E4-C, 29 décembre 2026. Aucune crate `fanal-core` n'est créée ; aucun commit,
aucun push, aucun `git add`, aucun reset, aucun clean, aucune suppression.

## 1. État initial

- Branche : `freebuff/0ceeca78f8d957b64a5c1200`.
- HEAD : `e17bd301c97c06fb5cddd37db1a49856f8892913` (`docs: record P3.1 checkpoint SHA and validation`).
- Index vide ; `git diff --check` code 0.
- Travail présent avant E4-C :
  - suivis modifiés : `docs/ARCHITECTURE.md`, `src/audio.rs`, `src/lib.rs`, `src/meteo.rs`, `src/tools.rs` (E4 et E3-C3) ;
  - non suivis : `docs/P31-E3-C3-DEPENDANCES-NEUTRES.md`, `docs/P31-E4-DEPENDANCES-SIMULATION-RENDU.md`, `src/meteo_geo.rs` ;
  - 21 fichiers suivis modifiés au total après E4-C, 5 fichiers non suivis au total (dont 2 documents et 1 module de ce lot).
- `git diff --stat` initial : 5 fichiers suivis, 316 insertions, 112 suppressions (E3-C3 + E4).
- Tests de référence avant E4-C : **219 actifs, 0 échec, 5 ignorés** (`cargo test --workspace --locked`, code 0, log `/tmp/p31e4c-0cee/test-initial.log`).
- Les changements E3-C3 et E4 sont conservés intégralement ; `render.rs`, `Cargo.toml`, `Cargo.lock`, `crates/`, `tests/`, les shaders et les sauvegardes n'avaient pas été modifiés par E4.

## 2. Audit de `EV`, `EInst` et `UV`

Les trois types étaient définis dans `src/render.rs` (lignes 47–70 à l'état initial) et n'avaient ni `impl`, ni méthode, ni constructeur associé, ni constante, ni fonction de conversion. Aucun shader, pipeline ou ressource GPU n'est référencé dans leur définition.

| Type | Champs (ordre inchangé) | Traits | Dépendances | Visibilité | Consommateurs | Risque |
|---|---|---|---|---|---|---|
| `EV` | `p:[f32;3]`, `n:[i8;4]`, `uv:[f32;2]`, `col:[u8;4]`, `tex:u32` | `Clone, Copy, Pod, Zeroable, Default, Debug` | `bytemuck` uniquement | `pub struct`, champs `pub` | `render`, `game`, `models`, `sculpt`, `meteo_geo`, `truelle`, `equerre`, `celeste`, `chant`, `optique`, `nef`, `app` | faible : format de sommet, layout vérifié |
| `EInst` | `m:[[f32;4];3]`, `light:[f32;4]`, `tint:[f32;4]` | `Clone, Copy, Pod, Zeroable` | `bytemuck` uniquement | `pub struct`, champs `pub` | `render`, `game`, `mobs`, `barque`, `nef`, `leviathan`, `phares` | faible : format d'instance, stride 80 vérifié |
| `UV` | `p:[f32;2]`, `uv:[f32;2]`, `c:[f32;4]` | `Clone, Copy, Pod, Zeroable` | `bytemuck` uniquement | `pub struct`, champs `pub` | `render`, `ui` | faible : format de sommet d'interface, stride 32 vérifié |

Vérifications de neutralité effectuées par lecture et `rg` :

- aucun `use wgpu`, `winit`, `cpal`, `Renderer`, `Frame`, `Camera`, `World`, `Game`, `textures`, shader ou ressource GPU dans les définitions ou méthodes associées (il n'y a aucune méthode) ;
- `EV`, `EInst` et `UV` ne sont que des agrégats `#[repr(C)]` de tableaux et d'entiers/flottants, avec `Pod`/`Zeroable` fournis par `bytemuck` ;
- les layouts `VertexBufferLayout`, `VertexAttribute`, `array_stride`, `step_mode` et les shaders restent dans `render.rs` et `src/shaders/` ; ils ne sont pas déplacés ;
- `Globals`, `Camera`, `Frame`, `Model` et `Renderer` restent dans `render.rs` : ils portent le format uniforme, la caméra, la composition d'image, les modèles GPU et l'adaptateur wgpu.

## 3. Structures mémoire et layouts GPU

| Type | Taille | Alignement | Offsets des champs | Stride / usage | Attributs wgpu | Shader |
|---|---:|---:|---|---|---|---|
| `EV` | 32 octets | 4 | `p=0`, `n=12`, `uv=16`, `col=24`, `tex=28` | `size_of::<EV>()` = 32 ; `VertexStepMode::Vertex` | 0 `Float32x3`, 1 `Snorm8x4`, 2 `Float32x2`, 3 `Unorm8x4`, 4 `Uint32` | `scene.wgsl` `EI` locations 0–9 ; `entsh.wgsl` locations 0, 5, 6, 7 |
| `EInst` | 80 octets | 4 | `m=0`, `light=48`, `tint=64` | 80 ; `VertexStepMode::Instance` ; `inst_b` = 80 × 8192 octets | 5 `Float32x4`, 6 `Float32x4`, 7 `Float32x4`, 8 `Float32x4`, 9 `Float32x4` | `scene.wgsl` `EI` locations 5–9 ; `entsh.wgsl` locations 5–7 |
| `UV` | 32 octets | 4 | `p=0`, `uv=8`, `c=16` | 32 ; `VertexStepMode::Vertex` ; `ui_buf` = 32 × 6 × 16000 octets | 0 `Float32x2`, 1 `Float32x2`, 2 `Float32x4` | `ui.wgsl` `vs` locations 0–2 |

Aucun `#[repr(C)]`, ordre de champs, type de champ, dérivation ou attribut n'a changé. Aucun `unsafe` n'a été ajouté, ni dans le code ni dans les tests. Aucune sérialisation (`serde`) n'existe pour ces types ; ils ne sont utilisés que comme données de sommets/instances et par `bytemuck::bytes_of` / `bytemuck::cast_slice`.

## 4. Décision concernant `UV`

**Cas A — `UV` est totalement neutre.** `UV` est déplacé avec `EV` et `EInst`.

Justification : sa définition ne contient que `[f32;2]` et `[f32;4]`, sans méthode ni type de renderer. Ses seuls consommateurs sont `render.rs` (champ `Frame::ui`, upload `bytemuck::cast_slice`, layout `uiv`) et `ui.rs`, qui ne fait que construire les six sommets d'un quad et ne référence ni `Renderer`, ni ressource GPU, ni shader. Son rôle de mapping de texture (atlas `ATLAS`, coordonnées `u / ATLAS`) est une convention de données calculée dans `ui.rs` ; le sampler et la texture restent entièrement dans `render.rs`. Le déplacement ne duplique aucune logique et conserve le layout `ui.wgsl`.

## 5. Consommateurs et migration des imports

| Module | Types utilisés | Import avant | Import après | Autres dépendances `render` restantes | Migration sûre |
|---|---|---|---|---|---|
| `render.rs` | `EV`, `EInst`, `UV` | définitions locales | `pub use crate::geometrie_types::{EInst, EV, UV};` | tout l'adaptateur wgpu (`Renderer`, `Frame`, `Camera`, `Model`, pipelines, buffers) | oui : types réexportés, code interne inchangé |
| `game.rs` | `EInst`, `EV` | `render::{Camera, EInst, Frame, Renderer, EV}` | `geometrie_types::{EInst, EV}` + `render::{Camera, Frame, Renderer}` | `Camera`, `Frame`, `Renderer` | partielle : types migrés, renderer conservé |
| `models.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `sculpt.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `meteo_geo.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune directement ; chemin indirect via `game` | oui |
| `mobs.rs` | `EInst` | `render::EInst` | `geometrie_types::EInst` | aucune directement ; `rigs` reçus en paramètre | oui |
| `nef.rs` | `EInst`, `EV` | `render::{EInst, Renderer, EV}` | `geometrie_types::{EInst, EV}` + `render::Renderer` | `Renderer` (dans `nef_geo`) | partielle : types migrés, renderer conservé |
| `optique.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `celeste.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `chant.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `equerre.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `truelle.rs` | `EV` | `render::EV` | `geometrie_types::EV` | aucune | oui |
| `barque.rs` | `EInst` | `render::EInst` | `geometrie_types::EInst` | aucune | oui |
| `leviathan.rs` | `EInst` | `render::EInst` | `geometrie_types::EInst` | aucune | oui |
| `phares.rs` | `EInst` | `render::EInst` | `geometrie_types::EInst` | aucune | oui |
| `ui.rs` | `UV` | `render::UV` | `geometrie_types::UV` | aucune | oui |
| `app.rs` | `EV` | `render::{Frame, Renderer}` + `crate::render::EV` inline | `geometrie_types::EV` + `render::{Frame, Renderer}` | `Frame`, `Renderer`, `reduire`, `load_png`, `save_png` | partielle : un type migré, client conservé |
| `carnet.rs`, `tests.rs`, `tools.rs`, `lancement.rs`, `serveur.rs` | aucun des trois | imports `render` existants | inchangés | `Renderer`, `load_png`, `save_png`, compteurs, etc. | sans objet |

Analyse par consommateur : les 13 modules `models`, `sculpt`, `meteo_geo`, `mobs`, `optique`, `celeste`, `chant`, `equerre`, `truelle`, `barque`, `leviathan`, `phares`, `ui` n'importent plus directement `render` ; ils importent seulement un type neutre. `game`, `nef` et `app` gardent des dépendances de composition (`Frame`, `Renderer`, `Camera`). Aucun accès aux règles, au monde, au RNG ou à la simulation n'a été modifié dans ces modules.

## 6. Tests de caractérisation

Quatre tests écrits dans `render.rs` **avant** déplacement, puis déplacés dans `geometrie_types::tests` :

1. `types_geometriques_pod_zeroable_et_valeurs_nulles` : bornes de traits `Pod + Zeroable + Copy + Clone`, `Zeroable::zeroed()`, champs nuls, `EV::default()`, octets nuls de `bytes_of`.
2. `types_geometriques_taille_alignement_et_offsets` : `size_of`/`align_of` (`EV` 32/4, `EInst` 80/4, `UV` 32/4) et `std::mem::offset_of!` des champs ; ce test verrouille l'ordre et le layout GPU sans `unsafe`.
3. `types_geometriques_valeurs_et_conversions_bytemuck` : valeurs non nulles, conservation des champs, `bytes_of`, `from_bytes` et `cast_slice` (32, 80, 32 octets ; pointeur d'origine inchangé).
4. `anciens_chemins_render_et_identite_de_type` : `crate::render::{EV, EInst, UV}` et `crate::geometrie_types::{EV, EInst, UV}` désignent bien les mêmes types ; test de compilation des anciens chemins publics.

Résultats :

| Moment | Commande | Code | Résultat |
|---|---|---:|---|
| Avant extraction (tests dans `render.rs`) | `cargo test --locked --lib render::tests -- --nocapture` | 0 | **4 passés, 0 échec**, 107 filtrés |
| Après extraction (tests dans `geometrie_types.rs`) | `cargo test --locked --lib geometrie_types::tests -- --nocapture` | 0 | **4 passés, 0 échec**, 107 filtrés |
| Météo | `cargo test --locked --lib meteo::tests -- --nocapture` | 0 | 2 passés, 109 filtrés |
| Géométrie météo | `cargo test --locked --lib meteo_geo::tests -- --nocapture` | 0 | 5 passés, 106 filtrés |
| Événements | `cargo test --locked --lib evenement -- --nocapture` | 0 | 5 passés, 106 filtrés |
| Ambiance | `cargo test --locked --lib mood -- --nocapture` | 0 | 3 passés, 108 filtrés |
| Monde | `cargo test --locked --test monde_p31c4` | 0 | 11 passés |
| Protocole | `cargo test --locked --test protocole` | 0 | 6 passés |
| Serveur dédié | `cargo test --locked --test serveur_dedie` | 0 | 4 passés |

Correction de test avant extraction : `cast_slice` demandait une annotation de type de sortie (`&[u8]`) dans deux assertions ; seule la ligne de test a été corrigée, sans toucher au code de production. `models` et `sculpt` n'ont pas de test dédié portant leur nom ; ils sont compilés et exercés par la suite complète et les tests de géométrie, ce qui est vérifié par compilation et tests automatiques, sans test unitaire propre supplémentaire.

Les 5 tests de `meteo_geo` de E4 et les 2 tests de `meteo` de E3-C3 sont restés actifs et passent.

## 7. Extraction mécanique réalisée

1. Création de `src/geometrie_types.rs` avec les trois définitions copiées à l'identique (attributs, dérivations, champs, ordre, visibilité) et les quatre tests.
2. `src/render.rs` : suppression des définitions, ajout de
   `pub use crate::geometrie_types::{EInst, EV, UV};` ; `Frame`, `Model`, `Arena`, `Renderer`, tous les layouts et shaders inchangés.
3. `src/lib.rs` : ajout de `pub mod geometrie_types;` entre `game` et `gobe`.
4. Migration des imports directs dans les 16 modules consommateurs (tableau §5) ; `game`, `nef` et `app` séparent les types neutres des imports `render` restants.
5. `cargo fmt --all` a réordonné les blocs `use` des modules migrés (aucun changement de code exécuté) ; `cargo fmt --all -- --check` final code 0.
6. Aucun calcul de géométrie, aucune règle, aucun shader, aucune texture, aucun layout, aucune sauvegarde et aucun protocole n'a été modifié.

## 8. Compatibilité des anciens chemins, layouts et shaders

- **Anciens chemins** : `fanal::render::EV`, `fanal::render::EInst`, `fanal::render::UV`, `Frame::{ents, view_ents, parts, ui}`, `Renderer::{add_model, set_model}`, `Model::verts`, `Game::{part_geo, select_geo, drop_geo, hand, inst}` restent compatibles. Le test §6 vérifie l'identité des types et les usages existants compilent.
- **Layouts** : offsets, tailles, alignements et strides sont inchangés (tableau §3). Les tests vérifient les offsets et tailles ; `render.rs` n'a pas modifié `ev_attr`, `ei_attr`, `ui_attr`, `uiv`, `ei`, `VertexBufferLayout` ni les constantes de buffers.
- **Shaders** : `src/shaders/scene.wgsl`, `entsh.wgsl`, `ui.wgsl` et les autres shaders sont inchangés (aucun diff dans `src/shaders/`). Aucun pipeline, aucun format d'attribut et aucune étape de rendu n'ont été modifiés.
- **Bytemuck** : `bytemuck::bytes_of`, `from_bytes` et `cast_slice` restent valides ; aucune copie ni conversion supplémentaire n'a été ajoutée. Le code de rendu continue d'envoyer directement les tranches `EV`, `EInst`, `UV` aux buffers GPU.
- **Non vérifié** : le rendu réel à l'écran (aucun affichage/GPU dans l'environnement).

## 9. Dépendances avant/après

| Module | Dépendances directes avant | Dépendances directes après |
|---|---|---|
| `geometrie_types` | inexistant | `bytemuck` |
| `render` | `blocks`, `env`, `gen`, `mesh`, `textures`, `world`, + types locaux | mêmes + `geometrie_types` (réexport) |
| `models` | `blocks`, `mesh`, `render`, `textures` | `blocks`, `geometrie_types`, `mesh`, `textures` |
| `sculpt` | `mesh`, `models`, `noise`, `render` | `geometrie_types`, `mesh`, `models`, `noise` |
| `meteo_geo` | `env`, `game`, `gen`, `meteo`, `models`, `noise`, `render` | `env`, `game`, `gen`, `geometrie_types`, `meteo`, `models`, `noise` |
| `mobs` | `ambiance_simulation`, `blocks`, `entree_simulation`, `env`, `game`, `gen`, `gobe`, `items`, `models`, `noise`, `player`, `render`, `reseau`, `sculpt`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `nef` | `blocks`, `carnet`, `coque`, `entree_simulation`, `game`, `gen`, `items`, `joueur`, `mesh`, `models`, `player`, `render`, `reseau`, `sculpt`, `survie` | mêmes avec `geometrie_types`, et `render` conservé pour `Renderer` |
| `barque` | `blocks`, `carnet`, `entree_simulation`, `game`, `items`, `player`, `render`, `reseau`, `sculpt`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `leviathan` | `blocks`, `carnet`, `env`, `game`, `gen`, `items`, `mobs`, `player`, `render`, `reseau`, `sculpt`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `phares` | `blocks`, `butin`, `carnet`, `env`, `game`, `items`, `mobs`, `render`, `ruins`, `sculpt`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `optique` | `blocks`, `env`, `evenements_simulation`, `game`, `geometrie`, `mobs`, `models`, `noise`, `player`, `render`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `celeste` | `blocks`, `env`, `etat_partie`, `game`, `mobs`, `models`, `render`, `ruins`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `chant` | `blocks`, `carnet`, `game`, `mobs`, `models`, `render`, `save`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `equerre` | `blocks`, `carnet`, `game`, `items`, `models`, `nef`, `render` | mêmes sans `render`, avec `geometrie_types` |
| `truelle` | `blocks`, `game`, `gen`, `items`, `models`, `player`, `render`, `survie` | mêmes sans `render`, avec `geometrie_types` |
| `ui` | `font`, `render` | `font`, `geometrie_types` |
| `game`, `app` | imports `render` groupés | `geometrie_types` ajouté ; `render` conservé |
| `meteo` | `blocks`, `env`, `game`, `gen`, `mobs`, `noise`, `survie` (inchangé E4) | inchangé |

`geometrie_types` n'importe ni `fanal-world`, ni `fanal-protocol`, ni `glam`, ni `serde`, ni `wgpu`, ni `winit`, ni `cpal`. Aucune dépendance Cargo n'a été ajoutée ou retirée ; `bytemuck` était déjà une dépendance de `fanal`.

## 10. Analyse des cycles

Mesure par script d'imports de production (même méthode que E4, blocs `#[cfg(test)]` et commentaires retirés ; le log est `/tmp/p31e4c-0cee/graphe-apres.log`, la référence avant est `/tmp/p31e4-0cee/graphe.log` du lot E4, état code inchangé avant E4-C).

| Mesure | Avant E4-C | Après E4-C |
|---|---:|---:|
| Modules | 53 | **54** (`geometrie_types` ajouté) |
| Arêtes d'imports | 373 | **377** |
| SCC | 31 | **32** |
| Grande SCC | 22 modules | **22 modules, mêmes membres** |
| Cycles à deux nœuds | 15 | **15, mêmes paires** |
| Modules important directement `render` | 21 | **8** |

Détail des arêtes :

- **Suppression d'un import de type** : `EV`/`EInst`/`UV` ne sont plus importés depuis `render` dans 13 modules (`models`, `sculpt`, `meteo_geo`, `mobs`, `optique`, `celeste`, `chant`, `equerre`, `truelle`, `barque`, `leviathan`, `phares`, `ui`) ; `game`, `nef` et `app` séparent aussi ces types de leur import `render`.
- **Arêtes vers `render` réellement supprimées** : 13 (celles de ces 13 modules). Les imports directs de `render` restent dans 8 modules : `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`.
- **Nouvelles arêtes** : 17 vers `geometrie_types` (les 16 consommateurs + `render` qui réexporte). Bilan : 373 + 17 − 13 = **377**.
- **Suppression d'un cycle** : **aucune**. La grande SCC garde exactement les 22 mêmes membres (`album, app, audio, barque, carnet, carte, chant, chargement, equerre, game, gobe, inv, joueur, leviathan, meteo, mobs, nef, optique, retour, session, survie, truelle`) ; les 15 cycles à deux nœuds sont identiques. `render` reste hors de la grande SCC ; `geometrie_types` est un nouveau nœud sans arête sortante (SCC singleton), donc +1 SCC sans changement de cycle.
- **Joignabilité** : `models`, `sculpt` et `ui` ne peuvent plus atteindre `render` (`false`) ; `meteo_geo`, `mobs`, `barque`, `leviathan`, `phares`, `optique`, `celeste`, `chant`, `equerre`, `truelle` gardent un chemin indirect vers `render` via `game` ; `nef`, `game` et `app` gardent un import direct. `render → geometrie_types` est vrai, `geometrie_types → render` est faux.
- **Indépendance Cargo** : aucune. Aucune crate n'est créée, aucun manifeste n'est modifié ; `fanal-server` dépend toujours du paquet `fanal` qui lie `wgpu`, `winit` et `cpal`.
- **Déplacement de types** : oui pour `EV`, `EInst`, `UV` (données neutres) ; aucun déplacement de `Game`, des créatures, de `Frame`, `Camera`, `Renderer`, `Globals` ou `Model`.

## 11. Préparation de `fanal-core` après E4-C

Classement : **1** extractible immédiatement ; **2** après adaptation mineure ; **3** après découpage de `Game` ; **4** destiné à `fanal-render` (ou géométrie cliente) ; **5** à conserver temporairement dans `fanal`.

| Module | `fanal-world` | `fanal-protocol` | `glam` / `serde` / `bytemuck` | Dépend de `render` (direct/indirect) | Dépend de `Game` | Effets de bord | Tests | Adaptation restante | Classe |
|---|---|---|---|---|---|---|---|---|---|
| `entree_simulation` | non | non | non | non | non | aucun | 5 | aucune | **1** |
| `ambiance_simulation` | non | non | non | non | non | aucun | 2 | aucune | **1** |
| `geometrie_types` | non | non | `bytemuck` | non (réexporté par `render`) | non | aucun | 4 | aucune ; dépendance `bytemuck` ; garder les réexports `render` | **1** |
| `evenements_simulation` | non | oui (`Sfx`) | `glam` (`DVec3`) | non | non | aucun | 2 | aucune, sauf si le cœur refuse `fanal-protocol` | **1** (avec `fanal-protocol` + `glam`) |
| `env` | oui (`noise::{lerp,smooth}`) | non | `glam` (`Vec3`) | non | non | aucun | 1 | importer `fanal_world::noise` ; garder `render::Sky` | **2** |
| `player` | oui (`blocks`, `world::World`) | non | `glam` | non | non | physique sur `Player`/`World` fournis | 2 | importer les réexports `fanal-world` sans passer par `crate` | **2** |
| `items` | oui (`blocks`) | oui (`Stack` réexporté) | non | non | non | aucun | 2 | séparer le réexport `Stack` ; `blocks` via `fanal-world` | **2** |
| `butin` | oui (`blocks`, `noise`) | via `items` | non | non | non | RNG local | 0 | après `items` ; conserver `loot` public | **2** (après `items`) |
| `etat_partie` | non | oui (`Furnace`, `NefS`, `Stack`) | `glam`, `serde`, `rustc-hash` | non | non (tests seulement) | sérialisation | 3 | après `env` ; figer le format `monde.json` ; réexports | **2** |
| `stats` | non | oui (`InstantaneIgnore`) | non | non | non | horloge/atomics | 4 | scinder `StatsSim` (cœur) et `StatsReseau` (adaptateur réseau) | **2** (après scission) |
| `meteo` | oui (`blocks`, `gen`, `noise`) | non (via `survie::Sfx`) | `glam` | non directement ; indirect via `game` | oui (`impl Game`, `mobs::hostile`, `survie::Sfx`) | RNG, état/cache, sons, particules via `Game` | 2 (+5 dans `meteo_geo`) | extraire `Meteo`/règles hors `impl Game` ; événements neutres ; cache `top` | **3** |

Hors des 11 modules demandés : `render`, `audio`, `ui`, `app`, `models`, `sculpt`, `meteo_geo` et les adaptateurs clients restent classe **4** (`geometrie_types` reste classe **1** ci-dessus) ; `survie`, `mobs`, `nef`, `barque`, `joueur`, `gobe` et `Game` restent classe **5** tant que `Game` et la géométrie ne sont pas découpés. `meteo_geo` dépend maintenant de `geometrie_types::EV` et non plus directement de `render`, mais reste une géométrie cliente dépendant de `Game`.

### 11.1 Premier contenu minimal proposé pour `fanal-core`

Ne pas créer la crate dans ce lot. Pour un premier `fanal-core` minimal, sans `Game`, sans `wgpu`/`winit`/`cpal`, sans `fanal-world` :

- modules : `entree_simulation`, `ambiance_simulation`, `geometrie_types`, `evenements_simulation` ;
- dépendances Cargo : `bytemuck` (pour `geometrie_types`), `glam` et `fanal-protocol` (pour `evenements_simulation`) ; aucune dépendance vers `render`, `audio`, `ui`, `fanal-world` ou le client ;
- réexports dans `fanal` : conserver `fanal::render::{EV, EInst, UV}`, `fanal::render::Sky`, `fanal::ambiance_simulation::Mood`, `fanal::evenements_simulation::*` et les chemins actuels ;
- deuxième vague, après adaptation : `env`, `player`, `items`, `butin`, `stats::StatsSim`, `etat_partie` (dépendances `fanal-world`, `fanal-protocol`, `glam`, `serde`, `rustc-hash` selon la table) ;
- troisième vague : `meteo` et les règles seulement après découpage de `Game` et des effets ; `fanal-render`/client et le serveur séparé viendront après.

## 12. Validation complète

Commandes exécutées avec `source /tmp/cargo-env.sh` (logs dans `/tmp/p31e4c-0cee/`) :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | OK (après réordonnancement `cargo fmt --all` des imports migrés) |
| `cargo check --workspace --locked --all-targets` | 0 | OK |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | OK, aucun avertissement |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | OK, aucun avertissement |
| `cargo test --workspace --locked` | 0 | **223 passés, 0 échec, 5 ignorés** |
| `cargo test --workspace --locked --features robot` | 0 | **223 passés, 0 échec, 5 ignorés** |
| `cargo build --workspace --locked` | 0 | OK |
| `cargo build --workspace --release --locked` | 0 | OK (`fanal` 14 399 936 octets, `fanal-server` 3 271 768 octets) |

Réconciliation finale (sans et avec `robot`) :

- `fanal` lib : **111** (107 avant E4-C + 4 tests de types) ;
- `monde_p31c4` : 11 ; `protocole` : 6 ; `sauvegarde_p31c3` : 1 actif + 2 ignorés ; `sauvegarde_p31c4` : 1 actif + 2 ignorés ; `serveur_dedie` : 4 ;
- `fanal-launcher` : 23 ; `fanal-protocol` : 53 ; `fanal-world` : 13 ;
- total actif : 111 + 11 + 6 + 1 + 1 + 4 + 23 + 53 + 13 = **223** ;
- ignorés : 1 (`bench_monde`) + 2 (C3) + 2 (C4) = **5**.

Aucun échec de compilation ou de test n'est resté ; la seule correction en cours de lot a été l'annotation de type de test `cast_slice` avant l'extraction, puis `cargo fmt --all` pour l'ordre des imports. Aucune correction du code de production n'a été nécessaire.

## 13. Protocole, sauvegardes et serveur

- **Protocole** : `VERSION_PROTOCOLE: u16 = 2` (`crates/fanal-protocol/src/constantes.rs:14`) ; aucun diff dans `crates/`, `Cargo.toml`, `Cargo.lock`, `tests/`, `src/reseau.rs`, `src/serveur.rs`, `src/session.rs`, `src/survie.rs` ; `src/game.rs` n'a qu'un changement d'import ; tests `protocole` 6 passés. Vérifié par lecture, diff Git et test automatique.
- **Sauvegardes C3/C4** : copies neuves `/tmp/p31e4c-0cee-c3-copie` et `/tmp/p31e4c-0cee-c4-copie` depuis les originaux `/tmp/p31c3-reference-original` et `/tmp/p31c4-reference-original`. `reference_p31c3_relire` et `reference_p31c4_relire` : 1 passés chacun, 0 échec, 2 filtrés (code 0). Empreintes des originaux avant/après identiques (`diff` code 0) ; chaque copie diffère de l'original uniquement par l'ajout de `monde.json.bak`. C3 : `monde.json` `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21`, région `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7`. C4 : `monde.json` `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`, régions `dbba0d0f…2563c`, `d3e32a31…c925`, `d94b0e30…849d`. Deux références ne valident pas universellement toutes les sauvegardes historiques.
- **Serveur release headless** : création `--monde e4c --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 44921` code 0 ; rechargement `--monde e4c --duree 2 --sans-upnp --port 44922` code 0. Les deux bilans affichent 239 ticks, 0 colonne maillée, `Renderer 0 instance(s), 0 moteur(s) · audio 0 sortie(s) · fenêtre 0 boucle(s)`, protocole 2, monde sauvegardé. Testé en exécution réelle. `tests/serveur_dedie.rs` : 4 passés (invités headless locaux).
- **Dépendances Cargo restantes** : `cargo tree -p fanal --depth 1` montre toujours `wgpu 24.0.5`, `winit 0.30.13`, `cpal 0.15.3` comme dépendances directes du paquet `fanal` ; `cargo tree -p fanal -i wgpu`, `-i winit` et `-i cpal` donnent chacun `fanal` comme seul parent. `fanal-server` est un binaire du même paquet et reste donc lié à ces caisses. **Le serveur n'est pas indépendant de wgpu/winit/cpal** ; la sortie `Renderer 0` ne prouve qu'une non-initialisation à l'exécution.

## 14. Limites et éléments non vérifiés

- **Graphique** : `DISPLAY` vide, `WAYLAND_DISPLAY` vide, aucun GPU testable ; aucun lancement du client, aucune vérification visuelle des blocs, de la météo, des créatures, des modèles, des instances ou des shaders. Une compilation et des tests de données ne valident pas le rendu réel. **Non vérifié.**
- **Audio** : `/dev/snd` absent ; aucun test de sortie ou d'écoute réelle. Les tests audio existants passent automatiquement, sans périphérique réel. **Non vérifié en exécution réelle.**
- **Windows** : non testé (Linux uniquement). **CI réelle** : non exécutée. **Internet/UPnP/charge 50–100 joueurs** : non testés.
- **Performances** : aucune optimisation demandée, aucun benchmark comparatif, aucune mesure de FPS, aucun gain revendiqué. Aucune copie, allocation ou conversion supplémentaire n'a été introduite dans le code de production : les types ont seulement changé de module et les appels `bytemuck::cast_slice` / `bytes_of` sont inchangés. Les tests ajoutent leurs propres allocations de test.

## 15. État Git final, fichiers et prochaine étape

- Aucun commit, aucun push, aucun `git add`, aucun reset, aucun clean, aucune suppression. HEAD toujours `e17bd301c97c06fb5cddd37db1a49856f8892913` ; branche `freebuff/0ceeca78f8d957b64a5c1200` ; index vide.
- Modifiés par E4-C (en plus des fichiers E3-C3/E4 conservés) : `src/geometrie_types.rs` (nouveau), `src/lib.rs`, `src/render.rs`, `src/game.rs`, `src/app.rs`, `src/models.rs`, `src/sculpt.rs`, `src/meteo_geo.rs` (import seulement), `src/mobs.rs`, `src/nef.rs`, `src/optique.rs`, `src/celeste.rs`, `src/chant.rs`, `src/equerre.rs`, `src/truelle.rs`, `src/barque.rs`, `src/leviathan.rs`, `src/phares.rs`, `src/ui.rs`, `docs/ARCHITECTURE.md`, ce document. Les modifications E3-C3 (`audio.rs`, `tools.rs`, `meteo.rs`, doc C3) et E4 (`meteo_geo.rs` hors import, doc E4, `meteo.rs`, `ARCHITECTURE.md`) restent présentes.
- Prochaine étape recommandée : lot E4-D de séparation de la géométrie restante des modules simulateurs (`mobs::{mob_geo,raies,pose}`, `nef::{mesh,avatars}` et séparation de `nef_geo` en adaptateur `Renderer`, puis `*_geo` restants), sans déplacer `Game` ; puis première vague `fanal-core` limitée à `entree_simulation`, `ambiance_simulation`, `geometrie_types` et `evenements_simulation`, avec réexports et vérification `cargo tree` qu'aucune dépendance graphique n'entre dans le cœur. Ne pas prétendre que `fanal-server` est autonome avant la séparation de `fanal-render`.
