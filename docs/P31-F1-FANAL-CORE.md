# P3.1-F1 — Checkpoint Git et création du cœur indépendant `fanal-core`

Lot P3.1-F1, 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`. Checkpoint local
`c230945052658163f6c280a1685946d9b1ea8378` (aucun push). Aucune suppression de
fichier, aucun `git reset`, aucun `git clean`.

## 1. Périmètre exact de `fanal-core`

`crates/fanal-core` est la première bibliothèque centrale de FANAL. Elle contient
exactement quatre modules neutres, déplacés sans changement d'algorithme ni de
comportement :

| Module | Contenu | Dépendances Rust | Dépendances Cargo |
|---|---|---|---|
| `entree_simulation` | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` | aucune (prélude `std` seul) | aucune |
| `ambiance_simulation` | `Mood` (14 `f32`) | aucune | aucune |
| `evenements_simulation` | `EvenementSon`, `EvenementSimulation` | `fanal_protocol::Sfx`, `glam::DVec3` | `fanal-protocol`, `glam` |
| `geometrie_types` | `EV`, `EInst`, `UV` (`#[repr(C)]`, `Pod`, `Zeroable`) | `bytemuck::{Pod, Zeroable}` | `bytemuck` |

La crate ne dépend ni de `fanal`, ni de `fanal-world`, ni de `wgpu`, ni de
`winit`, ni de `cpal`, ni du client, ni du serveur, ni du renderer. `Game`,
`World`, `mobs`, `mobs_geo`, `nef`, `nef_geo`, `meteo`, `joueur`, `player`,
`survie`, `items`, `stats`, `render`, `audio`, `app` et `serveur` ne sont pas
déplacés.

## 2. Structure créée

```
crates/fanal-core/
├── Cargo.toml
└── src/
    ├── lib.rs                    (18 lignes)
    ├── ambiance_simulation.rs    (84 lignes)
    ├── entree_simulation.rs      (291 lignes)
    ├── evenements_simulation.rs  (97 lignes)
    └── geometrie_types.rs        (149 lignes)
```

`crates/fanal-core/src/lib.rs` déclare les quatre modules publics et rappelle
les dépendances autorisées. `Cargo.toml` :

```toml
[package]
name = "fanal-core"
version = "0.1.0"
edition = "2021"
description = "Cœur neutre de FANAL : entrées, ambiance, événements et types géométriques de simulation"
license = "MIT"
authors = ["Rudy Gimenez <rudy.gimenez.perso@gmail.com>"]
repository = "https://github.com/RudyOfficiel/Fanal-Voxel"
publish = false

[dependencies]
fanal-protocol = { path = "../fanal-protocol" }
bytemuck = { version = "1", features = ["derive"] }
glam = { version = "0.29", features = ["bytemuck"] }
```

`Cargo.toml` racine ajoute `crates/fanal-core` aux membres du workspace et
`fanal-core = { path = "crates/fanal-core" }` aux dépendances de `fanal`.
`Cargo.lock` gagne 10 lignes (entrée `fanal-core` et arête `fanal → fanal-core`) ;
aucune version externe n'est ajoutée ou changée.

## 3. Audit des quatre modules (avant déplacement)

Lecture intégrale des quatre fichiers de `src/`, recherche des consommateurs et
vérification du graphe. Aucun des quatre modules ne cite `Game`, `World`,
`Renderer`, `Frame`, `Camera`, `wgpu`, `winit`, `cpal`, un shader ou un layout
GPU dans son code de production.

| Module | Types / fonctions publics | Tests initiaux | Consommateurs dans `fanal` (hors test d'intégration) | Anciens chemins |
|---|---|---:|---|---|
| `entree_simulation` | `EntreeSimulation` (`tenue`, `case_valide`), `CommandeJeu`, `LibellesCommandes` (`new`, `libelle`, `indication`, `Default`) | 5 | `barque`, `bench`, `game`, `input`, `mobs`, `nef`, `reseau`, `session`, `touches` ; `tests/protocole.rs` | `fanal::entree_simulation::…` |
| `ambiance_simulation` | `Mood` (`Clone, Copy, Default, Debug`) | 2 | `app`, `audio` (réexport `pub use`), `game`, `mobs`, `tools` | `fanal::ambiance_simulation::Mood`, `fanal::audio::Mood` |
| `geometrie_types` | `EV` (32 o), `EInst` (80 o), `UV` (32 o) | 4 (dont 1 lié à `render`) | `app`, `barque`, `celeste`, `chant`, `equerre`, `game`, `leviathan`, `meteo_geo`, `mobs_geo`, `models`, `nef`, `nef_geo`, `optique`, `phares`, `render` (réexport), `sculpt`, `truelle`, `ui` | `fanal::geometrie_types::…`, `fanal::render::{EV,EInst,UV}` |
| `evenements_simulation` | `EvenementSon`, `EvenementSimulation` (`son`, `comme_son`) | 2 | `game`, `optique`, `survie` | `fanal::evenements_simulation::…` |

Dépendances indirectes : `fanal-protocol` n'apporte que `serde` et `serde_json` ;
`bytemuck` n'apporte que sa macro dérivée (`bytemuck_derive`, `proc-macro2`,
`quote`, `syn`) ; `glam` n'apporte que `bytemuck`. Aucun de ces modules n'émet
d'arête sortante vers un autre module de `fanal` : ils ne peuvent pas créer de
cycle et n'appartiennent à aucun cycle avant le lot. Le test
`geometrie_types::tests::anciens_chemins_render_et_identite_de_type` est le seul
test des quatre modules qui dépend de `fanal` (`crate::render` et
`crate::geometrie_types`) ; il reste dans `fanal`.

## 4. Décision de déplacement

Les quatre modules sont déplacés dans `fanal-core`, car leur indépendance est
confirmée par lecture et par l'arbre Cargo. Le code de production est copié à
l'identique (mêmes champs, ordre, dérivations, signatures, formules et textes).
Douze tests suivent les modules ; le test des anciens chemins reste dans `fanal`.
Aucun autre module n'est déplacé. Aucun algorithme, message réseau, format de
sauvegarde, shader ou layout GPU n'est modifié.

## 5. Réexports de compatibilité

Les fichiers `src/entree_simulation.rs`, `src/ambiance_simulation.rs`,
`src/geometrie_types.rs` et `src/evenements_simulation.rs` deviennent des modules
de compatibilité à réexports explicites :

| Ancien chemin | Réexport | Cible |
|---|---|---|
| `fanal::entree_simulation::{EntreeSimulation, CommandeJeu, LibellesCommandes}` | `src/entree_simulation.rs` | `fanal_core::entree_simulation::…` |
| `fanal::ambiance_simulation::Mood` | `src/ambiance_simulation.rs` | `fanal_core::ambiance_simulation::Mood` |
| `fanal::audio::Mood` | `src/audio.rs` (inchangé, `pub use crate::ambiance_simulation::Mood`) | même type |
| `fanal::geometrie_types::{EV, EInst, UV}` | `src/geometrie_types.rs` | `fanal_core::geometrie_types::…` |
| `fanal::render::{EV, EInst, UV}` | `src/render.rs` (inchangé, `pub use crate::geometrie_types::{EInst, EV, UV}`) | même type |
| `fanal::evenements_simulation::{EvenementSon, EvenementSimulation}` | `src/evenements_simulation.rs` | `fanal_core::evenements_simulation::…` |

Les modules `src/lib.rs` restent déclarés tels quels ; les consommateurs internes
(`crate::geometrie_types::…`, `crate::entree_simulation::…`, etc.) et les
adaptateurs existants ne changent pas. L'identité de type est vérifiée par les
tests de compatibilité : un `EV` de `fanal::render`, de `fanal::geometrie_types`
et de `fanal_core::geometrie_types` est le même type.

## 6. Tests déplacés et ajoutés

Douze tests sont déplacés dans `fanal-core` (mêmes corps et mêmes attentes) :

- `entree_simulation` (5) : `entree_par_defaut_est_neutre`,
  `tenue_garde_l_etat_tenu_et_efface_les_impulsions`, `case_valide_borne_les_cases`,
  `commande_jeu_et_libelles_par_defaut_sans_client`,
  `libelles_personnalises_et_libelle_absent` ;
- `ambiance_simulation` (2) : `mood_par_defaut_est_nul`,
  `champs_conserves_copie_et_debug` ;
- `evenements_simulation` (2) : `evenement_son_conserve_identifiant_position_et_volume`,
  `file_evenements_conserve_ordre_et_se_vide_au_take` ;
- `geometrie_types` (3) : `types_geometriques_pod_zeroable_et_valeurs_nulles`,
  `types_geometriques_taille_alignement_et_offsets`,
  `types_geometriques_valeurs_et_conversions_bytemuck`.

Reste dans `fanal` : `geometrie_types::tests::anciens_chemins_render_et_identite_de_type`.
Quatre tests de compatibilité sont ajoutés dans les modules `src/*.rs` de `fanal` :

- `entrees_et_libelles_compatibles_avec_fanal_core` ;
- `mood_compatible_avec_fanal_core_et_audio` ;
- `evenements_compatibles_avec_fanal_core` ;
- `types_geometriques_compatibles_avec_fanal_core`.

Ils vérifient l'identité de type entre les chemins `fanal`, `fanal::render`,
`fanal::audio` et `fanal_core`, ainsi que des valeurs de base (entrée par défaut,
`tenue`, `case_valide`, libellé `L`, `Mood::default`, événement sonore, `UV` nul).
Aucun résultat attendu existant n'est modifié.

| Suite | Avant F1 | Après F1 |
|---|---:|---:|
| `fanal` lib | 116 | 108 (`-13` déplacés, `+1` conservé, `+4` compat) |
| `fanal-core` lib | 0 | 12 |
| `monde_p31c4` | 11 | 11 |
| `protocole` | 6 | 6 |
| `sauvegarde_p31c3` | 1 (+2 ignorés) | 1 (+2 ignorés) |
| `sauvegarde_p31c4` | 1 (+2 ignorés) | 1 (+2 ignorés) |
| `serveur_dedie` | 4 | 4 |
| `fanal-launcher` | 23 | 23 |
| `fanal-protocol` | 53 | 53 |
| `fanal-world` | 13 | 13 |
| `bench_monde` | 0 (+1 ignoré) | 0 (+1 ignoré) |
| **Total actifs / ignorés** | **228 / 5** | **232 / 5** |

## 7. Checkpoint local

Avant le lot, `git status --short` montre 21 fichiers suivis modifiés et 8 fichiers
non suivis, tous liés aux lots E3-C3, E4-A/B, E4-C et E4-D ; `git diff --check`
est à 0 ; aucun fichier nécessaire n'est ignoré (seul `.apercus/` l'est).
Les neuf validations d'avant checkpoint sont à 0 (fmt, check workspace et robot,
clippy workspace et robot, test workspace et robot, build debug et release) avec
228 tests actifs, 0 échec, 5 ignorés.

Le checkpoint local `c230945052658163f6c280a1685946d9b1ea8378` regroupe 29 fichiers
(21 modifiés, 8 ajoutés, 3 478 insertions, 768 suppressions) : les 21 fichiers
modifiés depuis E3-C3/E4, les 4 documents E3-C3/E4 et les 4 modules
`src/geometrie_types.rs`, `src/meteo_geo.rs`, `src/mobs_geo.rs`, `src/nef_geo.rs`.
Aucun fichier temporaire, monde, secret, journal, capture ou artefact de
compilation n'est inclus. Aucun push n'est effectué.

## 8. Dépendances Cargo et indépendance

`cargo tree -p fanal-core --locked` (code 0) contient uniquement : `fanal-core`,
`bytemuck` (`bytemuck_derive`, `proc-macro2`, `quote`, `syn`, `unicode-ident`),
`fanal-protocol` (`serde`, `serde_core`, `serde_derive`, `serde_json`, `itoa`,
`memchr`, `zmij`) et `glam`. Vérifications inverses
`cargo tree -p fanal-core --locked -i <dep>` : code 101 (aucun paquet trouvé)
pour `wgpu`, `winit`, `cpal`, `fanal`, `fanal-world` et `fanal-launcher`.

| Vérification indépendante | Code | Résultat |
|---|---:|---|
| `cargo tree -p fanal-core --locked` | 0 | arbre sans dépendance interdite |
| `cargo check -p fanal-core --locked` | 0 | compile seul |
| `cargo test -p fanal-core --locked` | 0 | 12 passés, 0 échec |
| `cargo clippy -p fanal-core --all-targets --locked -- -D warnings` | 0 | aucun avertissement |

`fanal` déclare toujours `wgpu` 24.0.5, `winit` 0.30.13 et `cpal` 0.15.3 ;
`fanal-server` reste une cible binaire du paquet `fanal` et les compile et les lie
toujours (sans les initialiser). Le serveur n'est donc pas déclaré indépendant du
rendu.

## 9. Validation complète du workspace

Tous les codes ci-dessous proviennent de l'exécution après les modifications F1
(`/tmp/p31f1-0cee/final-valid.log`) :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | formatage conforme |
| `cargo check --workspace --locked --all-targets` | 0 | compile |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | compile avec `robot` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | aucun avertissement |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | aucun avertissement |
| `cargo test --workspace --locked` | 0 | 232 actifs, 0 échec, 5 ignorés |
| `cargo test --workspace --locked --features robot` | 0 | 232 actifs, 0 échec, 5 ignorés |
| `cargo build --workspace --locked` | 0 | binaires debug produits |
| `cargo build --workspace --release --locked` | 0 | binaires release produits |

Tests ciblés supplémentaires (tous code 0) : `protocole` 6 passés ;
`sauvegarde_p31c3` 1 passé, 2 ignorés ; `sauvegarde_p31c4` 1 passé, 2 ignorés ;
`serveur_dedie` 4 passés ; `fanal-core` 12 passés.

## 10. Protocole V2, sauvegardes et serveur headless

- **Protocole V2** : aucun fichier de `crates/fanal-protocol`, `src/reseau.rs`,
  `src/shaders/` ni `tests/` n'est modifié depuis le checkpoint
  (`git diff --stat c230945 -- …` vide). `VERSION_PROTOCOLE = 2` est inchangé,
  les messages réseau et les tests `protocole` (6) passent.
- **Sauvegardes C3/C4** : les références `/tmp` ayant été effacées avec
  l'environnement de la session, elles sont recréées depuis le code du checkpoint
  `c230945` dans `/tmp/p31f1-0cee/source-avant`, puis copiées et relues par le code
  F1. `reference_p31c3_creer` et `reference_p31c4_creer` : code 0 ;
  `reference_p31c3_relire` et `reference_p31c4_relire` sur les copies : code 0.
  Les originaux gardent leurs empreintes avant/après :
  - C3 : `monde.json` `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21`,
    `r.0.0.fnl` `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7` ;
  - C4 : `monde.json` `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`,
    `r.-1.0.fnl` `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c`,
    `r.0.-1.fnl` `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925`,
    `r.0.0.fnl` `d6ac33f11497effc24e077b37490ad9912ccbe375e02501d68aa6955670c55e7`.
  Le contenu décodé des régions des copies est identique aux références
  (`FANALRG1`, 1, 1 et 2 colonnes ; mêmes octets après relecture).
- **Serveur release headless** (`target/release/fanal-server`, sans `DISPLAY` ni
  `WAYLAND_DISPLAY`) :
  - création (`--monde f1 --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 44941`,
    code 0) : 235 ticks, 137 colonnes chargées, 0 colonne maillée, compteurs
    Renderer/audio/fenêtre à 0, protocole 2, monde sauvegardé ;
  - rechargement (`--monde f1 --duree 2 --sans-upnp --port 44942`, code 0) :
    239 ticks, 212 colonnes chargées, 0 colonne maillée, compteurs graphiques à 0,
    protocole 2, monde sauvegardé.

## 11. Graphe architectural avant/après

Méthode (`/tmp/p31f1-0cee/graphe.py`) : nœuds = fichiers `src/*.rs` de `fanal`
et, après F1, fichiers `crates/fanal-core/src/*.rs` ; arêtes = références
`crate::module` de production (blocs `#[cfg(test)] mod …` exclus), déclarations
`mod`/`pub mod`, et références `fanal_core::module`. SCC calculées par Tarjan.

| Mesure | Avant F1 | Après F1 |
|---|---:|---:|
| Modules (nœuds) | 56 | 61 (56 `fanal` + 5 `fanal-core`) |
| Arêtes | 351 | 359 (+4 `mod` de `fanal-core/src/lib.rs`, +4 compat `fanal → fanal-core`) |
| SCC | 34 | 39 |
| Grande SCC | 22 | 22 (mêmes 22 modules) |
| SCC cycliques | 2 (22 et `tests`/`tools` = 2) | 2 (identiques) |
| Imports directs de `render` | 8 (`app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`) | 8 (identiques) |
| Arêtes `fanal → fanal-core` | 0 | 4 (modules de compatibilité) |
| Arêtes `fanal-core → fanal` | 0 | 0 |

Graphe des crates : avant, `fanal → fanal-protocol`, `fanal → fanal-world`,
`fanal-world → fanal-protocol` ; après, `fanal → fanal-core`,
`fanal-core → fanal-protocol` s'ajoutent. `fanal-core` est une feuille pour le
reste du jeu (hors `fanal-protocol`) et aucune arête ne revient vers `fanal`.
Aucun cycle n'est supprimé (les quatre modules étaient sans arête sortante et
hors cycle) et aucun cycle n'est créé.

## 12. Responsabilités restantes et prochaines extractions

`fanal-core` porte désormais les entrées neutres, l'ambiance `Mood`, les
événements de simulation et les types géométriques CPU. Restent dans `fanal` :
`Game` et sa simulation, `World` (crate `fanal-world`), `joueur`/`player`,
`mobs`/`mobs_geo`, `nef`/`nef_geo`, `meteo`/`meteo_geo`, `survie`, `items`,
`stats`, `render`, `audio`, `app`, le réseau et le serveur. `fanal-server` reste
lié aux caisses graphiques via le paquet `fanal`.

Prochaines étapes possibles, sans les exécuter ici :

1. déplacer `etat_partie` (après découplage de `Meta`), `env` (`Sky`, cycle
   jour/nuit) et `stats::StatsSim` dans `fanal-core` ;
2. découpler `Game`/`World` et les adaptateurs de rendu avant de déplacer
   `mobs_geo`/`nef_geo` ou d'autres `*_geo` ;
3. séparer les adaptateurs réseau et audio, puis créer `fanal-render` et
   `fanal-client` afin que `fanal-server` ne lie plus `wgpu`, `winit` et `cpal`.

## 13. Limites de vérification

- Vérifié par lecture : audit des quatre modules, réexports, absence de
  référence interdite dans `fanal-core`, absence de modification du protocole,
  des shaders, des layouts GPU, des sauvegardes et des tests protégés.
- Vérifié par compilation : `fanal-core` seul, workspace avec et sans `robot`,
  exemples et tests compilés, clippy sans avertissement.
- Vérifié par test automatique : 232 tests actifs du workspace, tests
  `fanal-core` (12), tests de compatibilité (4 + 1 conservé), protocole (6),
  sauvegardes C3/C4 (1 chacun + relecture des références), serveur dédié (4).
- Vérifié en exécution réelle : serveur release headless en création et
  rechargement, avec compteurs graphiques à 0 ; copies de références C3/C4 relues
  par le code F1.
- Non vérifié : rendu graphique réel et client graphique (`DISPLAY` et
  `WAYLAND_DISPLAY` absents, pas de GPU), audio réel (`/dev/snd` absent), Windows,
  CI distante, réseau réel/Internet/UPnP, charge 50–100 joueurs, FPS et
  performances. Les références C3/C4 ont été recréées depuis le checkpoint dans
  cette session, car les références `/tmp` antérieures n'étaient plus présentes.
