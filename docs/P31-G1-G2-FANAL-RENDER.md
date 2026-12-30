# P3.1-G1/G2 — Préparation et extraction de `fanal-render`

Lot exécuté après F4/F5/F6. État Git de départ : `2f2157f` (plan maître), branche
`freebuff/0ceeca78f8d957b64a5c1200`. Aucun push.

## 1. Inventaire G1 (état avant extraction)

Fichiers candidats et dépendances réelles, relevées dans le code :

| Fichier | Lignes | Dépendances internes réelles | Dépendances externes |
|---|---:|---|---|
| `src/render.rs` | 2 452 | `blocks::tx`, `gen::CS`, `mesh::{MeshOut, DV, FAR_N, FAR_TILE}`, `world::NS` (tous `fanal-world`) ; `geometrie_types::{EInst, EV, UV}`, `env::Sky`, `compteurs` (tous `fanal-core`) ; `textures::{build, Mips, N}` | `wgpu 24`, `glam`, `bytemuck`, `rustc-hash`, `png`, `pollster`, `std` |
| `src/textures.rs` | 2 307 | `blocks::tx`, `noise::{hash2, unit}` (tous `fanal-world`) | `std` uniquement |
| `src/shaders/*.wgsl` | 8 fichiers | aucun | embarqués par `include_str!` dans `render.rs` |

- Aucun test `#[cfg(test)]` dans `render.rs` ni `textures.rs` avant G3.
- `render.rs` n'importe rien d'autre de `fanal` que ce tableau ne couvre ; les seules
  références `crate::` étaient les imports ci-dessus, les réexports `EInst`/`EV`/`UV`/
  `Sky`/compteurs et les appels aux compteurs/textures.
- `models`, `sculpt`, `*_geo` et `vue` ne sont pas extraits en G2 : ils dépendent de
  `Game` et de modules de simulation. Ils restent dans `fanal` pour l'instant.
- `render.rs` utilise `cfg!(feature = "robot")` pour `FANAL_TRACE` : la crate
  `fanal-render` reçoit sa propre feature `robot`, activée par `fanal/robot`, pour
  conserver le même comportement dans les essais automatiques.

## 2. Décision G2

- Créer `crates/fanal-render` (membre du workspace, version `0.1.0`, `publish = false`)
  avec `render` (moteur wgpu, PNG, compteurs réexportés) et `textures` (synthèse CPU).
- Déplacer les 8 shaders WGSL **sans modifier leur contenu** (empreintes SHA-256
  comparées avant/après : identiques).
- Adapter uniquement les chemins d'import (`crate::…` → `fanal_core::…` /
  `fanal_world::…`) ; aucune formule, aucun pipeline, aucun layout, aucune constante GPU
  n'est modifié.
- Laisser dans `fanal` deux modules de compatibilité `src/render.rs` et
  `src/textures.rs` qui réexportent `fanal_render::render::*` et
  `fanal_render::textures::*` : les chemins `fanal::render::…` et `fanal::textures::…`
  restent valables, avec la même identité de types.
- `fanal-render` reprend le réglage Clippy `too_many_arguments = "allow"` du paquet
  racine (fonctions de rendu et de texture à nombreux paramètres liés).

## 3. Changements réalisés

- `Cargo.toml` racine : membre `crates/fanal-render`, dépendance de chemin
  `fanal-render`, feature `robot = ["fanal-render/robot"]`.
- `Cargo.lock` : ajout du paquet `fanal-render` et de sa dépendance dans `fanal`
  (aucune autre variation).
- `crates/fanal-render/Cargo.toml` : `fanal-core`, `fanal-world`, `wgpu 24`, `glam`,
  `bytemuck`, `png 0.17`, `pollster 0.4`, `rustc-hash 2` ; ni `fanal`, ni `winit`, ni
  `cpal`.
- `crates/fanal-render/src/{lib.rs, render.rs, textures.rs, shaders/*.wgsl}`.
- `src/render.rs`, `src/textures.rs` : réexports de compatibilité.

## 4. Validations exécutées

| Commande | Résultat |
|---|---|
| `cargo fmt --all -- --check` | code 0 |
| `cargo check -p fanal-render --locked` | code 0, aucun avertissement |
| `cargo check --workspace --locked --all-targets` | code 0, aucun avertissement |
| `cargo check --workspace --locked --all-targets --features robot` | code 0, aucun avertissement |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | code 0 |
| `cargo clippy --workspace --locked --all-targets --features robot -- -D warnings` | code 0 |
| `cargo test --workspace --locked` | 245 actifs, 0 échec, 5 ignorés |
| `cargo test --workspace --locked --features robot` | 245 actifs, 0 échec, 5 ignorés |
| `cargo test -p fanal-render --locked` | 0 test (aucun test dans la crate avant G3) |
| `cargo tree -p fanal-render --locked` | `fanal-core`, `fanal-world`, `wgpu`, `png`, `pollster`… ; 0 `winit`, 0 `cpal`, 0 `alsa-sys`, 0 `fanal` |
| `cargo tree -p fanal --locked --depth 1` | `fanal` dépend de `fanal-render` (plus `wgpu`, `winit`, `cpal` en direct) |
| SHA-256 des 8 shaders avant/après déplacement | identiques |

## 5. Limites et non-vérifié

- **Aucun rendu réel** : pas de GPU ni d'affichage ; la compilation et les tests CPU ne
  valident ni les pipelines, ni les shaders exécutés, ni l'image produite.
- `fanal-server` reste lié à `wgpu`, `winit` et `cpal` : `fanal` dépend toujours
  directement de ces caisses pour `app`/`lancement`/`tests`/`tools`/`vue`, et de
  `fanal-render`. L'indépendance du serveur viendra en P3.2-A après H2.
- La préparation de trame (`src/vue.rs`) et `models`/`sculpt`/`*_geo` restent dans
  `fanal` ; leur déplacement éventuel dépend de H2 (client) car ils lisent `Game`.
- Tests CPU propres à `fanal-render` : aucun à la fin de G2 ; à ajouter en G3.
