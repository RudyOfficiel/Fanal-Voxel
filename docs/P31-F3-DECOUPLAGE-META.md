# P3.1-F3 — Audit et découplage sécurisé de `Meta`

Lot P3.1-F3, 30 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`. Aucun push, aucun `git reset`, aucun
`git clean`, aucune suppression massive.

Ce lot comporte deux parties :

- **F3-A (réalisée)** : checkpoint local F2, audit approfondi de `Meta`,
  caractérisation renforcée avant toute extraction, références de sauvegarde
  recréées, validations complètes, serveur headless, graphe et documentation.
- **F3-B (non réalisée)** : extraction de `Meta`, `Beast` et `Drop` vers
  `fanal-core`. L'audit démontre que la compatibilité de `Meta::default()`,
  des 52 clés JSON et de la version 1.6.0 ne peut pas être garantie sans
  décision préalable sur la version de paquet et sans nouvelles dépendances
  directes dans `fanal-core`. `Meta`, `Beast` et `Drop` restent donc dans
  `fanal::etat_partie`.

## 1. Synthèse

| Élément | Décision F3 |
|---|---|
| `Meta` | Laissé dans `fanal::etat_partie` |
| `Beast` | Laissé dans `fanal::etat_partie`, avec `Meta` |
| `Drop` | Laissé dans `fanal::etat_partie`, avec `Meta` |
| `Celeste` | Déjà dans `fanal_core::etat_partie` depuis F2 ; intégration vérifiée |
| Adaptateur JSON (`serde`, `serde_json`, `monde.json`) | Laissé dans `fanal` avec `Meta` |
| Version du monde (`CARGO_PKG_VERSION` de `fanal`) | Laissée dans `fanal` ; aucune injection ni source commune ajoutée en F3 |
| Extraction F3-B | Non réalisée |
| Code de production modifié | Aucun |
| Tests ajoutés | 5 (4 tests unitaires `etat_partie`, 1 test d'intégration `tests/meta_p31f3.rs`) |
| Tests actifs / ignorés | 242 / 5 |
| Graphe | 64 modules, 365 arêtes, 42 SCC : identique à F2 |
| Protocole | V2 inchangé |
| Serveur release headless | Création et rechargement code 0, compteurs graphiques à 0 |

Le lot F3 est donc un lot d'audit et de verrouillage de comportement, sans
changement d'architecture. C'est le résultat explicitement accepté par la
consigne lorsque la compatibilité de sauvegarde et des valeurs par défaut ne
peut pas être démontrée sans risque.

## 2. État Git et checkpoint F2

### 2.1 État initial vérifié

- Branche : `freebuff/0ceeca78f8d957b64a5c1200`.
- HEAD initial : `61a9f370eadf39d725b4adce290713da52424116` (checkpoint F1).
- F2 non commité : 7 fichiers suivis modifiés et 4 fichiers non suivis
  (`crates/fanal-core/src/env.rs`, `crates/fanal-core/src/etat_partie.rs`,
  `crates/fanal-core/src/stats_simulation.rs`,
  `docs/P31-F2-EXTENSION-FANAL-CORE.md`), index vide.
- `git diff --check` : code 0. Aucun fichier sensible, sauvegarde, journal,
  capture ou artefact de compilation parmi les 11 fichiers F2.

### 2.2 Validations pré-checkpoint F2

Exécutées avant le commit F2, codes de sortie réels :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | formatage conforme |
| `cargo check --workspace --locked --all-targets` | 0 | compile |
| `cargo test --workspace --locked` | 0 | 237 tests actifs, 0 échec, 5 ignorés |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | aucun avertissement |
| `cargo build --workspace --release --locked` | 0 | binaires release produits |
| `cargo test -p fanal-core --locked` | 0 | 18 tests passés, 0 échec |
| `cargo tree -p fanal-core --locked` | 0 | `bytemuck`, `glam`, `fanal-protocol` uniquement en direct |
| `cargo tree -p fanal-core --locked -i wgpu` | 101 | `wgpu` absent de l'arbre de `fanal-core` |

Répartition des 237 tests actifs : `fanal` lib 107, `fanal-core` 18,
`monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 (+2 ignorés),
`sauvegarde_p31c4` 1 (+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23,
`fanal-protocol` 53, `fanal-world` 13, `bench_monde` 0 (+1 ignoré).

### 2.3 Commit local F2

Index inspecté explicitement : 11 fichiers (7 modifiés, 4 ajoutés),
1 437 insertions, 580 suppressions, `git diff --cached --check` code 0.
Aucun `git add -A`. Commit créé :

```text
Étend fanal-core avec environnement, statistiques et état neutre (P3.1-F2)

SHA complet : a4d4997cb3deb30b0b3373411bc27036a0223f45
```

Après le commit : `git show --stat` confirme les 11 fichiers attendus et
`git status --short --branch` ne montre aucun fichier modifié, non suivi ou
indexé. Aucun push n'a été effectué. L'identité Git du commit reprend celle
des commits précédents (`Rudy Gimenez <rudy.gimenez.perso@gmail.com>`), passée
par `git -c user.name=… -c user.email=…` sans écrire dans la configuration.

## 3. Audit complet de `Meta`

### 3.1 Définition et rôle

`Meta` est défini dans `src/etat_partie.rs` (lignes 20 à 104 pour la structure,
106 à 164 pour `Default`). C'est l'état sauvegardé du monde et du joueur local
dans `monde.json`. Il est :

- construit par `Game::create_opts` (`src/game.rs:275`) et par de nombreux tests
  et outils ;
- modifié par `Game::save` (`src/game.rs:420-461`) à partir de l'état courant
  (`Game.meta`, joueur local, objets, coffres, fourneaux, créatures, néfs, etc.) ;
- relu par `Game::open` (`src/game.rs:291`) pour restaurer la partie et par
  `lire_meta` / `list_worlds_dans` (`src/game.rs:186-250`), y compris la
  récupération depuis `monde.json.bak` ;
- écrit et relu par `serveur.rs` (`lire_meta`, `resoudre_monde`) ;
- transporté dans le message réseau `MessageHote::Bienvenue { meta: Box<Meta>,
  … }` (`src/reseau.rs:202-208`) et reçu par `EvtInvite::Bienvenue`.

`Meta` sérialise **52 clés** via `serde` et `serde_json` en JSON lisible
(`serde_json::to_vec_pretty`) ; les régions voxel utilisent un autre format
binaire (`FANALRG1`, `fanal-world::save`). Aucune autre structure ne porte le
format `monde.json`.

### 3.2 Dépendances directes et indirectes

| Élément | Dépendance | Nature |
|---|---|---|
| Dérivations `Serialize`, `Deserialize` | `serde` avec `features = ["derive"]` | directe dans `fanal` |
| `serde_json` | sérialisation/désérialisation `monde.json`, `Bienvenue` | directe dans `fanal` |
| `FxHashSet<(i16, i16)>` (champ `vu`) | `rustc_hash` | directe dans `fanal` |
| `Stack`, `Furnace`, `NefS` | `fanal-protocol` | directe dans `fanal`, déjà dépendance directe de `fanal-core` |
| `Vec3` (champ `Drop.v`) | `glam` | directe dans `fanal`, déjà dépendance directe de `fanal-core` |
| `env::DAY` (défaut de `time`) | `fanal_core::env` depuis F2 | déjà dans `fanal-core` |
| `Drop`, `Beast`, `Celeste` | `fanal::etat_partie` (`Celeste` dans `fanal-core`) | même module ou module voisin |
| `env!("CARGO_PKG_VERSION")` | version du paquet qui définit `Meta` | dépend du paquet : `1.6.0` dans `fanal`, `0.1.0` dans `fanal-core` |
| `serde_json` au moment de `save` | `game.rs` | écriture atomique et copie `monde.json.bak` |
| `monde.json` / `monde.json.bak` | `game.rs`, `serveur.rs`, `bench.rs`, tests | chemins de sauvegarde |

Dépendances transitives de `fanal-core` aujourd'hui : `bytemuck`
(`bytemuck_derive`, `proc-macro2`, `quote`, `syn`, `unicode-ident`), `glam`,
`fanal-protocol` (`serde`, `serde_core`, `serde_derive`, `serde_json`, `itoa`,
`memchr`, `zmij`). `serde` est donc **déjà transitif** dans `fanal-core` via
`fanal-protocol`, mais n'est pas une dépendance directe ; `rustc-hash` n'y est
pas du tout. Aucun ajout n'a été fait en F3.

### 3.3 Consommateurs de `Meta`

Relevé initial (avant ajout des tests F3) : 106 occurrences de `Meta` dans
18 fichiers de production et 4 fichiers de tests d'intégration (121 occurrences
après ajout des tests F3, dont 15 dans les nouveaux tests). 17 appels à
`Meta::default()`, 40 littéraux `Meta { … }` et 188 occurrences de
`Default::default()` dans `src` et `tests` (tous types confondus) montrent que
le défaut de `Meta` est utilisé de façon large, directe ou par mise à jour de
structure (`..Default::default()`).

| Module / fichier | Rôle vis-à-vis de `Meta` |
|---|---|
| `src/etat_partie.rs` | Définition de `Meta`, `Beast`, `Drop`, `Default`, tests JSON et de compatibilité |
| `src/game.rs` | `Game.meta`, création (`create`, `create_opts`), ouverture (`open`), sauvegarde (`save`), liste et récupération (`lire_meta`, `list_worlds_dans`), synchronisation réseau entrante/sortante (`etat_reseau`, `appliquer_etat`), règles liées aux options |
| `src/joueur.rs` | `Joueur::depuis_meta` : `pos`, `yaw`, `pitch`, `inv`, `sel`, `equipped`, `hp`, `food`, `lit`, `deaths`, `creative` |
| `src/survie.rs` | Règles utilisant `pvp`, `difficile`, `paisible`, `sans_ruines`, `spawn`, `creative`, `encre` ; écrit `aubes` et `cadres` |
| `src/reseau.rs` | `MessageHote::Bienvenue { meta: Box<Meta> }`, `EvtInvite::Bienvenue`, tests JSON de `Bienvenue` (6 clés de variante, 52 clés de `Meta`) |
| `src/serveur.rs` | `lire_meta`, `resoudre_monde`, option `--pvp`, bilan ; le serveur lit le monde et écrit `monde.json` via `Game::save` |
| `src/session.rs` | Démarrage de l'hôte (`meta.pvp`, `meta.fresh = false`), envoi de `Bienvenue` |
| `src/app.rs` | Liste des mondes (`list_worlds`), création/ouverture, chargement d'un monde invité, lecture de `played`, `mort_definitive`, `pvp` et options |
| `src/inv.rs` | Règles d'inventaire selon `creative` |
| `src/mobs.rs`, `src/mobs_geo.rs`, `src/meteo.rs`, `src/mobs_geo.rs` | Lecture de `paisible`, `difficile`, `encre`, `seed`, `sans_ruines` (comportement et génération) |
| `src/phares.rs`, `src/hameaux.rs`, `src/leviathan.rs`, `src/celeste.rs`, `src/optique.rs`, `src/equerre.rs`, `src/chant.rs`, `src/carnet.rs`, `src/album.rs`, `src/carte.rs`, `src/retour.rs`, `src/barque.rs`, `src/gobe.rs`, `src/nef.rs`, `src/truelle.rs` | Champs persistants propres au gameplay (phares, hameaux, Léviathan, lanternes, optiques, équerres, carillons, carnet, cadres, barques, néfs, etc.) |
| `src/bench.rs`, `src/tools.rs`, `src/tests.rs` | Outils `robot` et scénarios ; construisent ou modifient `Meta` |
| `tests/sauvegarde_p31c3.rs`, `tests/sauvegarde_p31c4.rs`, `tests/serveur_dedie.rs` | Création/lecture de `monde.json` de référence, comparaison de sauvegardes et de versions |
| `tests/meta_p31f3.rs` (nouveau) | Création réelle, version 1.6.0, relecture, sauvegarde, `monde.json.bak` |

Aucun module ne contient de `impl` propre à `Meta` hors `Default` : seuls
`Serialize`/`Deserialize` (dérivés) et `Clone` sont implémentés. `Meta` n'est
utilisé ni par `render`, ni par `audio`, ni par `ui`, ni par `textures`, ni
par `models`, ni par `sculpt` ; il est consommé par la simulation, la
sauvegarde, le serveur et les adaptateurs réseau.

### 3.4 Références `env!("CARGO_PKG_VERSION")`

| Emplacement | Paquet | Rôle |
|---|---|---|
| `src/etat_partie.rs:120` | `fanal` | `Default for Meta` : `version = "1.6.0"` |
| `src/game.rs:461` | `fanal` | `Game::save` réécrit `meta.version` avec la version du jeu |
| `src/etat_partie.rs:265,583` | `fanal` | Tests de la version par défaut |
| `src/chargement.rs:981`, `src/app.rs:1072` | `fanal` | Titre affiché « FANAL 1.6.0 » |
| `src/serveur.rs:455` | `fanal` | Bandeau du serveur dédié |
| `launcher/src/main.rs:223,484,1145,2217,2436,2469` | `fanal-launcher` | Version du launcher (`0.3.1`), manifeste et affichage ; hors jeu |

`crates/fanal-core` n'utilise `CARGO_PKG_VERSION` nulle part. La version lue
dépend du paquet qui compile le code : elle vaut `1.6.0` dans `fanal` et
`0.1.0` dans `fanal-core`, `fanal-protocol` et `fanal-world`.

## 4. Inventaire des 52 champs de `Meta`

Conventions de lecture du tableau :

- **Défaut** = valeur de `Meta::default()`. Le signe `†` signale un champ
  portant `#[serde(default)]` : à la lecture d'un JSON ancien sans ce champ,
  serde prend le défaut du **type** du champ. Ce défaut est identique à
  `Meta::default()` pour tous les champs marqués `†`, **sauf `pvp`** :
  `Meta::default().pvp == true` mais un `pvp` absent du JSON donne `false`.
- **Sérialisation** : `conteneur` = aucun attribut `serde` sur le champ ; la
  clé JSON porte exactement le nom du champ, dans l'ordre de déclaration, et
  un champ absent à la lecture prend la valeur de `Meta::default()` grâce à
  `#[serde(default)]` placé sur la structure. `champ †` = attribut
  `#[serde(default)]` sur le champ (voir ci-dessus). Aucun champ de `Meta`
  n'utilise `rename`, `skip`, `skip_serializing`, `skip_deserializing`,
  `flatten`, `alias`, sérialiseur personnalisé ni désérialiseur personnalisé.
- **Risque** : risque pour la compatibilité si `Meta` ou ses types changent
  (format de sauvegarde, valeurs par défaut, comportement de jeu).

| # | Champ | Type | Défaut | Sérialisation | Consommateurs principaux | Risque |
|---:|---|---|---|---|---|---|
| 1 | `name` | `String` | `"Monde"` | conteneur | `game` (création, liste), `serveur`, `app`, `reseau` (test), `tests` | moyen (nom affiché et stocké) |
| 2 | `seed` | `u32` | `1` | conteneur | `game` (monde, RNG), `survie`, `meteo`, `mobs_geo`, `phares`, `serveur`, `tools`, `app` | élevé (génération du monde) |
| 3 | `creative` | `bool` | `false` | conteneur | `game` (règles, inventaire), `joueur`, `inv`, `survie`, `mobs`, `hameaux`, `nef`, `app`, `serveur` | moyen (règles de jeu) |
| 4 | `time` | `f64` | `env::DAY * 0.285` (= 342,0) | conteneur | `game` (chargement, sauvegarde, horloge) | élevé (heure du monde) |
| 5 | `pos` | `[f64; 3]` | `[0.0, 120.0, 0.0]` | conteneur | `game` (création, sauvegarde), `joueur::depuis_meta` | moyen (position du joueur) |
| 6 | `yaw` | `f32` | `0.0` | conteneur | `game`, `joueur` | moyen |
| 7 | `pitch` | `f32` | `0.0` | conteneur | `game`, `joueur` | moyen |
| 8 | `inv` | `Vec<Stack>` | `[]` | conteneur | `game` (ouverture, sauvegarde), `joueur` | élevé (`Vec<Stack>`, 36 emplacements) |
| 9 | `sel` | `usize` | `0` | conteneur | `game`, `joueur` (borne à 8) | moyen |
| 10 | `spawn` | `[f64; 3]` | `[0.0, 0.0, 0.0]` | conteneur | `game` (réapparition, joueurs), `joueur`, `survie`, `carnet`, `carte`, `phares`, `app` | moyen |
| 11 | `fresh` | `bool` | `true` | conteneur | `game` (position initiale), `session` (hôte) | moyen |
| 12 | `version` | `String` | `env!("CARGO_PKG_VERSION")` = `"1.6.0"` | conteneur | `game::save`, tests `etat_partie`, `meta_p31f3` ; écrit dans `monde.json` | élevé (version du jeu et sauvegardes) |
| 13 | `played` | `f64` | `0.0` | conteneur | `game` (temps joué), `app` (affichage) | faible |
| 14 | `hp` | `f32` | `20.0` | conteneur | `game`, `joueur` | moyen |
| 15 | `food` | `f32` | `20.0` | conteneur | `game`, `joueur` | moyen |
| 16 | `equipped` | `[Stack; 2]` | `[Stack::default(); 2]` | conteneur | `game`, `joueur` | moyen (tableau fixe de deux `Stack`) |
| 17 | `drops` | `Vec<Drop>` | `[]` | conteneur ; `Drop.v` a `#[serde(skip)]` dans `Drop` | `game` (sauvegarde, chargement), `survie`, `bench` | élevé (objets au sol, vitesse non persistée) |
| 18 | `chests` | `Vec<((i32, i32, i32), Vec<Stack>)>` | `[]` | conteneur | `game` (sauvegarde, chargement), `inv` | élevé (positions + piles) |
| 19 | `furnaces` | `Vec<((i32, i32, i32), Furnace)>` | `[]` | conteneur ; `Furnace` a `#[serde(default)]` | `game`, `inv`, `survie` | élevé (minuteries et piles) |
| 20 | `dusk_day` | `u32` | `0` | conteneur | `game` (sauvegarde, chargement) | faible |
| 21 | `deaths` | `u32` | `0` | conteneur | `game`, `joueur` | faible |
| 22 | `lit` | `bool` | `true` | conteneur | `game`, `joueur` | moyen (lampe du joueur) |
| 23 | `mobs` | `Vec<Beast>` | `[]` | conteneur | `game` (sauvegarde, chargement, réseau), `mobs` | élevé (créatures persistantes) |
| 24 | `phares` | `Vec<[i32; 3]>` | `[]` | conteneur | `game` (sauvegarde, synchronisation), `phares`, `carnet`, `meteo`, `leviathan`, `tools`, `bench` | moyen |
| 25 | `seen` | `Vec<[i32; 3]>` | `[]` | conteneur | `carnet`, `hameaux`, `phares` | moyen |
| 26 | `tips` | `u8` | `0` | conteneur | `phares`, `carnet` | faible |
| 27 | `nefs` | `Vec<NefS>` | `[]` | conteneur | `game` (sauvegarde, chargement), `nef` | élevé (géométrie complète des néfs) |
| 28 | `goals` | `u32` | `0` | conteneur | `carnet`, `game` (sauvegarde, synchronisation), `tools` | moyen |
| 29 | `flags` | `u32` | `0` | conteneur | `carnet`, `game`, `leviathan` | moyen |
| 30 | `lieux` | `Vec<([i32; 3], u8)>` | `[]` | conteneur | `carnet`, `game`, `hameaux`, `bench` | moyen |
| 31 | `vu` | `FxHashSet<(i16, i16)>` | `FxHashSet` vide (`[]` en JSON) | conteneur ; séquence de paires `[x, z]`, ordre d'itération `FxHashSet` non garanti | `carnet` (carte découverte), tests | moyen (ordre JSON variable) |
| 32 | `levi` | `[f32; 5]` | `[0.0; 5]` | conteneur | `game` (paisible, sauvegarde, synchronisation), `leviathan`, `app`, `tools` | moyen |
| 33 | `aubes` | `Vec<[i32; 3]>` | `[]` | conteneur | `survie` (pose), `game` (sauvegarde, synchronisation), `phares`, `bench` | moyen |
| 34 | `habites` | `Vec<[i32; 3]>` | `[]` | champ † | `hameaux`, `game` (sauvegarde, synchronisation), `bench` | moyen |
| 35 | `celestes` | `Vec<Celeste>` | `[]` | champ † ; `Celeste` = `([f64; 3], f64, f32)` sérialisé en triplet `[[x,y,z], heure, hauteur]` | `celeste`, `game` (sauvegarde, synchronisation), `tests` | moyen (alias déjà dans `fanal-core`) |
| 36 | `chantiers` | `Vec<([i32; 3], u32, f64)>` | `[]` | champ † | `hameaux`, `game`, `bench` | moyen |
| 37 | `troc` | `Vec<([i32; 3], u8, u8, u32, u8)>` | `[]` | champ † | `hameaux`, `game`, `bench` | moyen |
| 38 | `barques` | `Vec<([f64; 3], f32)>` | `[]` | champ † | `game` (sauvegarde, chargement), `barque` | moyen |
| 39 | `optiques` | `Vec<[i32; 3]>` | `[]` | champ † | `optique`, `game` (sauvegarde, synchronisation), `bench` | moyen |
| 40 | `equerres` | `Vec<[i32; 3]>` | `[]` | conteneur | `equerre`, `game` (sauvegarde, synchronisation), `bench` | moyen |
| 41 | `braises` | `Vec<([i32; 3], f32)>` | `[]` | conteneur | `leviathan`, `game` (sauvegarde, synchronisation) | moyen |
| 42 | `balises` | `Vec<([i32; 3], String)>` | `[]` | champ † | `carnet` (balises personnelles), `tests` | moyen (chaîne libre) |
| 43 | `cadres` | `Vec<([i32; 3], String)>` | `[]` | champ † | `album`, `survie` (retrait), `game` (sauvegarde, synchronisation), `bench` | moyen (nom de fichier photo) |
| 44 | `melodie` | `Vec<u8>` | `[]` | champ † | `chant`, `carnet` (composeur) | moyen (16 temps, 255 = silence) |
| 45 | `timbre_melodie` | `u8` | `0` | champ † | `chant`, `carnet` | faible |
| 46 | `paisible` | `bool` | `false` | champ † | `game` (retrait des créatures hostiles et du Léviathan), `mobs`, `leviathan` | élevé (option de monde, comportement) |
| 47 | `difficile` | `bool` | `false` | champ † | `survie` (faim), `mobs`, `meteo` | moyen (option de monde) |
| 48 | `encre` | `u8` | `0` | champ † | `meteo` (marée d'encre), `game` (sauvegarde) | moyen (option de monde, 0/1/2) |
| 49 | `jour_court` | `bool` | `false` | champ † | `game` (`avance_temps`), `tests` | moyen (option de monde) |
| 50 | `mort_definitive` | `bool` | `false` | champ † | `app` (mort définitive), `tests` | moyen (option de monde) |
| 51 | `sans_ruines` | `bool` | `false` | champ † | `game` (`World::new_mode`), `carnet`, `hameaux`, `phares` | moyen (option de monde) |
| 52 | `pvp` | `bool` | `true` (`false` si absent du JSON, défaut de champ †) | champ † | `survie` (dégâts entre joueurs), `game`, `session` (hôte), `serveur` (`--pvp`), tests | élevé (option serveur et défaut subtil) |

### 4.1 Nombre de champs Rust et nombre de clés JSON

`Meta` possède exactement **52 champs Rust** et produit exactement **52 clés
JSON** : aucun champ n'est ignoré, renommé ou aplati, et aucun champ n'est
synthétique. L'ordre des clés dans le JSON produit par `serde_json` est l'ordre
de déclaration du tableau ci-dessus ; l'ordre des clés à l'intérieur des
structures imbriquées (`Stack.id`, `Stack.n`, `Stack.d` ; `Furnace.s`, `burn`,
`burn_max`, `cook` ; `Beast.k`, `var`, `p`, `hp`, `tame`, `seed` ; `Drop.p`,
`s`, `age`) est celui de leurs définitions dans `fanal-protocol` ou
`fanal::etat_partie`.

### 4.2 Types sérialisés imbriqués

- **`Beast`** (`src/etat_partie.rs:166-175`) : `#[derive(Serialize, Deserialize,
  Clone)]`, aucun `#[serde(default)]` ; champs `k: u8`, `var: u8`, `p: [f64; 3]`,
  `hp: f32`, `tame: bool`, `seed: f32`. Tous les champs sont obligatoires à la
  lecture ; un champ inconnu est ignoré par serde.
- **`Drop`** (`src/etat_partie.rs:177-184`) : `#[derive(Clone, Serialize,
  Deserialize)]` ; `p: [f64; 3]`, `v: Vec3` avec `#[serde(skip)]`,
  `s: Stack`, `age: f32`. `v` n'est ni écrit ni relu ; après lecture il vaut
  `Vec3::ZERO`. Aucun `#[serde(default)]` : `p`, `s` et `age` sont obligatoires.
- **`Stack`** (`crates/fanal-protocol/src/objets.rs`) : `id: u16`, `n: u16`,
  `d: u16` avec `#[serde(default)]` ; ordre `id`, `n`, `d`.
- **`Furnace`** (`crates/fanal-protocol/src/objets.rs`) : `#[serde(default)]`
  au niveau structure ; `s: [Stack; 3]`, `burn: f32`, `burn_max: f32`,
  `cook: f32`.
- **`NefS`** (`crates/fanal-protocol/src/entites.rs`) : `#[derive(Serialize,
  Deserialize, Clone, Default)]` ; `pos`, `blocks`, `chests`, `furnaces`.
- **`Celeste`** : alias `([f64; 3], f64, f32)` défini dans
  `fanal_core::etat_partie` depuis F2, réexporté par `fanal::etat_partie`,
  `fanal::celeste` et `fanal::game` ; aucun attribut `serde` propre, le tuple
  est sérialisé comme tableau JSON de trois éléments.

## 5. Problème de version

### 5.1 Comportement observé

`env!("CARGO_PKG_VERSION")` est remplacé à la compilation par la version du
**paquet Cargo qui compile le fichier**, pas par la version du jeu ni par celle
de l'espace de travail. Les manifestes actuels déclarent :

| Paquet | Version | `env!("CARGO_PKG_VERSION")` |
|---|---:|---:|
| `fanal` (racine) | 1.6.0 | `"1.6.0"` |
| `fanal-core` | 0.1.0 | `"0.1.0"` |
| `fanal-protocol` | 0.1.0 | `"0.1.0"` |
| `fanal-world` | 0.1.0 | `"0.1.0"` |
| `fanal-launcher` | 0.3.1 | `"0.3.1"` |

Conséquences si `Meta` et son `Default` étaient déplacés tels quels dans
`fanal-core` :

- `Meta::default().version` passerait de `"1.6.0"` à `"0.1.0"` ;
- `Game::create_opts` construit `Meta { … ..Default::default() }` puis
  `Game::save` réécrit `meta.version = env!("CARGO_PKG_VERSION")` de `fanal`
  (`1.6.0`), donc un monde créé et sauvegardé par le jeu pourrait redevenir
  `1.6.0` — mais tout `Meta::default()` non suivi de `save` (réseau avant
  sauvegarde, tests, outils, `Bienvenue` d'un hôte qui n'a pas encore sauvé,
  JSON par défaut) verrait `0.1.0` ;
- le test `meta_par_defaut_json_et_cles` (dans `fanal`) compare
  `obj["version"]` à `env!("CARGO_PKG_VERSION")` de `fanal`, soit `1.6.0` : il
  échouerait si `Meta::default().version` valait `0.1.0` ;
- la règle de non-régression « ne remplace pas 1.6.0 par 0.1.0 dans les
  sauvegardes » interdit ce changement silencieux.

### 5.2 Comparaison des solutions

| Critère | A — Injection explicite (`Meta::avec_version`) | B — Défaut stable dans `fanal`, Core données neutres | C — Source de version commune | D — `Meta` reste dans `fanal` (retenu F3) |
|---|---|---|---|---|
| Compatibilité des sauvegardes | Possible si tous les constructeurs reçoivent `1.6.0`, mais aucun `..Default::default()` ne peut injecter la version sans réécriture | Possible seulement en changeant tous les sites de construction ; le trait `Default` de `Meta` ne peut pas être implémenté dans `fanal` pour un type de `fanal-core` (orphan rule) | Bonne si `fanal` et `fanal-core` partagent `1.6.0` | Totale : rien ne change |
| Valeurs par défaut | `Meta::default()` ne peut plus être le défaut actuel sans paramètre ; risque d'oublis | Risque élevé : `Default` foreign impossible ; il faudrait `meta_par_defaut(version)` et réécrire les 17 appels et 40 littéraux avec mise à jour de structure | `Meta::default()` reste `1.6.0` si `fanal-core` compile avec la version 1.6.0 | Identiques, verrouillées par les tests |
| Risque de changement de comportement | Élevé (site oublié, réseau avant sauvegarde) | Élevé (rupture de `Meta::default()`, de `..Default::default()`, des anciens chemins) | Moyen : changer la version de `fanal-core` ou adopter l'héritage workspace touche les manifestes et `Cargo.lock` | Nul |
| Facilité de maintenance | Moyenne : chaque création doit passer la version | Faible : deux sources de vérité et appels explicites partout | Bonne à long terme si le workflow de release lit la nouvelle source | Bonne à court terme ; la version reste dans `fanal` |
| Dépendances | Aucune nouvelle dépendance Cargo pour la version | Aucune pour la version, mais `Meta` dans Core demanderait `serde` et `rustc-hash` directs | Aucune dépendance Cargo, mais changement de manifestes | Aucune |
| Testabilité | Tests nombreux à adapter, couverture des oublis difficile | Difficile : le défaut n'est plus une constante unique | Bonne : un test compare `fanal` et `fanal-core` | Excellente : tests actuels et nouveaux |
| Couplage | Découple la version du type, mais impose un paramètre à tous les appelants | Déplace le couplage dans les appelants | Centralise la version, mais couple `fanal-core` au cycle de version du jeu | Assume le couplage actuel dans `fanal` |
| Complexité | Moyenne à élevée | Élevée | Moyenne, avec un impact CI | Nulle |
| Impact sur les anciens chemins | Les chemins restent, mais `Meta::default()` change de signature ou de comportement | Les anciens chemins `game::Meta`, `etat_partie::Meta` restent, mais le défaut change ou disparaît | Chemins inchangés, manifestes modifiés | Nuls |
| Impact sur les futures versions | Il faudrait mettre à jour tous les appelants à chaque version | Faible clarté | Bonne centralisation, mais le workflow `.github/workflows/paquets.yml` lit la version avec `Select-String -Path Cargo.toml -Pattern '^version = "(.*)"'` ; remplacer `version = "1.6.0"` par `version.workspace = true` casserait cette lecture sans modification du workflow | Aucun changement à faire maintenant ; décision à prendre avant une extraction future |

### 5.3 Solution C en détail

Deux variantes ont été examinées :

1. **Version explicite `1.6.0` dans `crates/fanal-core/Cargo.toml`** : cela
   ferait passer `env!("CARGO_PKG_VERSION")` de `fanal-core` à `1.6.0` sans
   toucher au code. Mais cela aligne la version de la crate interne sur la
   version commerciale du jeu, duplique `1.6.0` dans deux manifestes, modifie
   `Cargo.lock` et crée un risque de dérive à la prochaine version. Ce n'est pas
   une source commune, seulement une copie supplémentaire.
2. **Héritage `version.workspace = true` avec `[workspace.package] version =
   "1.6.0"`** : c'est une vraie source commune, mais elle imposerait de
   remplacer la ligne `version = "1.6.0"` du `Cargo.toml` racine, or
   `.github/workflows/paquets.yml` (lignes 37 et 56) lit précisément cette
   ligne par expression régulière pour nommer les paquets et versions.json.
   Il faudrait modifier le workflow CI et vérifier la publication Windows, ce
   qui dépasse le périmètre de F3 et ne peut pas être validé ici (aucune
   exécution GitHub Actions).

**Décision F3 : solution D.** `Meta` reste dans `fanal`, la version reste
`env!("CARGO_PKG_VERSION")` dans `fanal` (`1.6.0`), `Meta::default()` conserve
exactement son comportement, et aucune dépendance n'est ajoutée.

## 6. Architectures de sérialisation comparées

| Critère | Approche 1 — `Meta` + dérivations `serde` dans `fanal-core` | Approche 2 — État neutre dans `fanal-core`, adaptateurs de sérialisation dans `fanal` | Approche 3 — `Meta` reste dans `fanal` (retenue) |
|---|---|---|---|
| Dépendances directes | Ajout de `serde` (derive) et `rustc-hash` à `fanal-core` ; `fanal-protocol` et `glam` déjà présents | Aucune dans `fanal-core` ; `fanal` garde `serde`/`serde_json` et utilise `#[serde(remote)]` ou des miroirs | Inchangées : `fanal-core` garde `bytemuck`, `glam`, `fanal-protocol` |
| Dépendances transitives | `serde` est déjà transitif via `fanal-protocol` ; l'ajout direct ne change pas l'arbre transitif mais rend la dépendance explicite | Inchangées ; `serde` reste transitif via `fanal-protocol` | Inchangées |
| Impact sur `fanal-core` | Il porterait le format de sauvegarde, la version de paquet et `FxHashSet` | Il porterait les données neutres sans format ; les adaptateurs restent dans `fanal` | Aucun |
| Impact sur `fanal-world` | Aucun | Aucun | Aucun |
| Impact sur `fanal-protocol` | Aucun (dépendance déjà présente) | Aucun | Aucun |
| Risque de duplication des structures | Faible : une seule structure | Élevé : miroir de 52 champs ou `remote` à maintenir, risque d'écart entre le type et son adaptateur | Nul |
| Risque de conversion avec perte | Nul | Moyen à élevé (conversions, champs oubliés, `pvp`, `Drop.v`, `vu`) | Nul |
| Coût de maintenance | Moyen : format et version déplacés dans Core, dépendances supplémentaires | Élevé : deux définitions ou 52 attributs dupliqués à synchroniser | Faible |
| Compatibilité JSON | Possible avec dérivations identiques, à condition de conserver exactement les attributs et l'ordre | Possible avec `#[serde(remote)]`, mais chaque site d'appel doit être changé (`Game::save`, `list_worlds`, `serveur`, `MessageHote::Bienvenue`, tests) | Exacte par construction |
| Compatibilité des sauvegardes | Dépend de la version (`1.6.0` vs `0.1.0`) et des attributs recopiés | Dépend de la version et des adaptateurs | Exacte |
| Compatibilité des anciens imports | Réexports possibles, mais `Meta::default()` et `MessageHote` restent à adapter | Réexports possibles, mais `Box<Meta>` dans `MessageHote::Bienvenue` exige un attribut `with` et des conversions | Exacte |
| Justification des dépendances | `serde` direct justifié par les dérivations de `Meta`/`Beast`/`Drop` (déjà transitif via `fanal-protocol`, sans dépendance graphique) ; `rustc-hash` justifié par le champ public `vu: FxHashSet<(i16, i16)>`, dont le changement de type modifierait l'API et l'ordre JSON | Aucune nouvelle dépendance | Aucune |

**Décision F3 : approche 3.** `serde` et `rustc-hash` ne sont **pas** ajoutés
à `fanal-core` par anticipation. `fanal-core` contient indirectement `serde`
via `fanal-protocol`, ce qui est explicitement documenté ici : il n'est pas
« sans serde » dans son arbre transitif, mais il n'a ni dérivation `serde`
directe, ni `serde_json` direct, ni `rustc-hash`.

## 7. Tests de caractérisation avant extraction

Les tests ont été ajoutés après le checkpoint F2 et exécutés sur le code de
production inchangé (aucune extraction n'a eu lieu). Ils complètent les trois
tests existants de `src/etat_partie.rs` et le test d'intégration `meta_p31f3`.

### 7.1 Tests unitaires dans `src/etat_partie.rs` (8 tests dans le module)

| Test | Ce qui est verrouillé |
|---|---|
| `meta_valeurs_par_defaut_exactes` (nouveau) | Chaque valeur Rust de `Meta::default()` : `name = "Monde"`, `seed = 1`, `creative = false`, `time = DAY * 0.285`, `pos = [0, 120, 0]`, `yaw/pitch = 0`, `inv` vide, `sel = 0`, `spawn`, `fresh = true`, `version = "1.6.0"` et `env!("CARGO_PKG_VERSION")`, `played = 0`, `hp/food = 20`, `equipped = [Stack::default(); 2]`, toutes les collections vides, `levi = [0; 5]`, `lit = true`, `timbre_melodie = 0`, options `false`, `encre = 0`, `pvp = true` |
| `meta_json_ordre_des_cles_et_types` (nouveau) | Ordre exact des 52 clés dans la chaîne JSON produite (lecture séquentielle, dernière clé `pvp` suivie de `true}`), nombre de clés, type JSON de chaque clé (`string`, `number`, `bool`, `array`), `equipped` = deux `Stack` par défaut, `levi` = cinq zéros |
| `meta_champs_manquants_inconnus_et_invalides` (nouveau) | `{}` donne les défauts du conteneur sauf `pvp = false` ; retrait de chacune des 52 clés une par une (relu égal au défaut, `pvp` à `false` seulement quand `pvp` est retiré) ; champ inconnu accepté et ignoré ; refus de `null` pour `String`, `u32`, `f32`, refus de texte pour `u32`, refus de `-1` pour `u32`, refus d'un tableau trop court pour `pos`, refus d'un nombre pour `bool`, refus de texte pour `FxHashSet` |
| `drop_beast_stack_et_celeste_json_exact` (nouveau) | JSON exact de `Drop` sans `v` (`p`, `s`, `age`), `v` reconstruit à `Vec3::ZERO`, `v` présent dans le JSON ignoré y compris avec un type inattendu, champs persistants manquants refusés ; `Stack` exact `{"id":5,"n":64,"d":0}` et `d` absente = 0 ; `Beast` exact `{"k":2,"var":1,"p":[1.5,2.5,3.5],"hp":7.25,"tame":true,"seed":0.5}`, absence de champ refusée, champ inconnu ignoré ; `Celeste` sérialisé en `[[x,y,z], heure, hauteur]` dans `Meta.celestes` |
| `meta_par_defaut_json_et_cles` (existant) | 52 clés, valeurs par défaut JSON, `pvp = true`, `version`, aller-retour |
| `meta_json_ancien_et_aller_retour_complet` (existant) | Ancien JSON minimal, défaut `pvp = false` à la lecture, `Drop.v` ignoré, aller-retour complet `Stack`, `Furnace`, `Beast`, `NefS`, `Celeste`, `FxHashSet` |
| `types_neutres_et_chemins_reexportes` (existant) | Chemins `game::{Meta, OptionsMonde, Beast}`, `survie::{Drop, Open, COOK}`, `reseau::RoleJeu`, `celeste::Celeste` |
| `types_neutres_compatibles_avec_fanal_core` (existant) | Identité de type entre `fanal` et `fanal_core` pour `OptionsMonde`, `Celeste`, `Open`, `RoleJeu`, `COOK` |

Les fixtures JSON sont des chaînes ou objets `serde_json::json!` intégrés aux
tests (aucune donnée personnelle). Les comparaisons portent sur la chaîne JSON
quand l'ordre et l'absence de champ importent (`Drop`, `Beast`, `Stack`,
ordre des clés de `Meta`), et sur `serde_json::Value` pour les types, les
champs manquants et les valeurs par défaut. L'ordre des clés de `Meta` est
celui de déclaration ; l'ordre des paires de `vu` dépend de l'itération
`FxHashSet` et n'est pas figé (les tests comparent l'ensemble JSON, pas
l'ordre de `vu`).

### 7.2 Test d'intégration `tests/meta_p31f3.rs` (1 test)

`creation_reelle_version_1_6_0_relecture_et_sauvegarde` :

- crée un monde réel avec `Game::create_opts("Version P31F3", "graine-p31f3",
  false, 1, OptionsMonde::default())` dans un dossier `FANAL_MONDES` temporaire
  propre au processus de test ;
- vérifie `Meta::default`-issu `version == "1.6.0"`, `pvp == true`,
  `fresh == false` après ouverture, `seed == seed_from("graine-p31f3") &
  0x7FFF_FFFF`, nom et dossier ;
- lit `monde.json` écrit par `Game::create_opts` : 52 clés, `version = "1.6.0"`,
  `pvp = true`, `name`, `seed` ;
- relit `Meta`, rouvre le même monde avec `Game::open`, modifie `name`,
  sauvegarde, vérifie `derniere_sauvegarde_ok`, 52 clés, version toujours
  `1.6.0`, `pvp`, `seed`, `monde.json.bak` présent avec 52 clés et version
  `1.6.0` ;
- vérifie que `list_worlds()` retrouve le monde avec la version `1.6.0` ;
- relit une dernière fois `monde.json` et compare nom, graine et version.

Ce test utilise un seul `#[test]` dans son fichier : le processus de test lui
est propre et `FANAL_MONDES` n'entre pas en concurrence avec les autres
binaires de test.

### 7.3 Résultats avant extraction (code inchangé)

| Commande ciblée | Code | Passés | Échecs | Filtrés |
|---|---:|---:|---:|---:|
| `cargo test --locked --lib etat_partie::tests` | 0 | 8 | 0 | 103 |
| `cargo test --locked --test meta_p31f3` | 0 | 1 | 0 | 0 |

## 8. Décision d'extraction

| Élément | Déplacer | Laisser | Raison |
|---|---|---|---|
| `Meta` | Non | Oui, dans `fanal::etat_partie` | Version `env!("CARGO_PKG_VERSION")` dépendante du paquet (`1.6.0` vs `0.1.0`), `Default` impossible à implémenter dans `fanal` pour un type de Core, 52 clés et 17 attributs `#[serde(default)]` à préserver, `pvp` avec défaut de champ différent du défaut de structure, `Drop.v` ignoré, `vu` en `FxHashSet`, utilisation réseau `MessageHote::Bienvenue`. Extraction non sûre sans décision de version et sans changement de dépendances/CI |
| `Beast` | Non | Oui, avec `Meta` | Structure sérialisée incluse dans `Meta.mobs`, sans `#[serde(default)]`. La déplacer seule ajouterait `serde` direct à Core sans déplacer `Meta` ni réduire le couplage utile ; elle doit suivre `Meta` |
| `Drop` | Non | Oui, avec `Meta` | Structure sérialisée incluse dans `Meta.drops`, avec `#[serde(skip)]` sur `Vec3` et `Stack` de `fanal-protocol`. Mêmes raisons que `Beast` ; la déplacer seule demanderait `serde` direct et séparerait des types liés |
| `Celeste` | Déjà extrait | — | `fanal_core::etat_partie::Celeste` depuis F2, réexporté par `fanal::etat_partie`, `fanal::celeste`, `fanal::game`. Intégration vérifiée par `types_neutres_compatibles_avec_fanal_core`, `types_neutres_et_chemins_reexportes` et le JSON de `Meta.celestes` |
| Adaptateur JSON (`serde`, `serde_json`, `monde.json`) | Non | Oui, dans `fanal` | Le format de sauvegarde, la lecture `lire_meta`, l'écriture atomique et `monde.json.bak` restent dans `fanal` ; aucune duplication ni conversion avec perte |
| Version | Non | Oui, dans `fanal` | Solution D retenue ; `1.6.0` conservé dans `Meta::default()` et `Game::save`. Une source commune exigerait une décision sur les versions de crates et une mise à jour du workflow de release |

### 8.1 Pourquoi ne pas déplacer `Meta` malgré des dépendances déjà présentes

`fanal-core` dépend déjà de `fanal-protocol` (donc `Stack`, `Furnace`, `NefS`
et `serde` transitif sont disponibles) et de `glam` (`Vec3` est disponible), et
`DAY` est déjà dans `fanal_core::env`. Les seuls verrous propres à `Meta` sont
donc :

1. **la version** : `env!("CARGO_PKG_VERSION")` donnerait `0.1.0` dans Core ;
   toute solution modifie les constructeurs, les manifestes ou la CI ;
2. **`Default`** : si `Meta` quitte `fanal`, `fanal` ne peut pas implémenter
   `Default for Meta` (règle d'orphan) et ne peut pas « injecter » la version
   dans `Meta::default()` ; il faudrait changer les 17 appels, les 40 littéraux
   et les mises à jour `..Default::default()` ou accepter un défaut différent ;
3. **les dépendances directes** : `serde` (dérivations) et `rustc-hash`
   (`FxHashSet` public) deviendraient des dépendances directes de Core ;
4. **l'adaptateur réseau et de sauvegarde** : `MessageHote::Bienvenue` contient
   `Box<Meta>` et `MessageHote` reste dans `fanal` ; `Game::save` et
   `list_worlds` sérialisent/désérialisent `Meta` directement.

Aucun de ces points n'est un simple déplacement de code. Les traiter tous dans
le même lot augmenterait le risque de régression sur `monde.json` et le réseau
sans bénéfice pour le serveur headless (qui reste lié à `wgpu`/`winit`/`cpal`
tant que le client n'est pas séparé). F3 s'arrête donc après F3-A, comme la
consigne le permet explicitement.

## 9. Réexports et compatibilité des anciens chemins

Aucun réexport n'a été ajouté, supprimé ou modifié en F3. Les réexports F2
restent valables et inchangés :

| Ancien chemin | Relais actuel | Cible |
|---|---|---|
| `fanal::etat_partie::Meta` | définition directe dans `src/etat_partie.rs` | — |
| `fanal::game::Meta` | `pub use crate::etat_partie::{Beast, Meta, OptionsMonde};` | `fanal::etat_partie` |
| `fanal::game::Beast` | même réexport | `fanal::etat_partie` |
| `fanal::survie::Drop` | `pub use crate::etat_partie::{Drop, Open, COOK};` | `fanal::etat_partie` |
| `fanal::etat_partie::{Celeste, Open, OptionsMonde, RoleJeu, COOK}` | `pub use fanal_core::etat_partie::{…};` | `fanal_core::etat_partie` |
| `fanal::celeste::Celeste` | `pub use crate::etat_partie::Celeste;` | même alias via Core |
| `fanal::game::{OptionsMonde, Beast}` | réexport inchangé | même identité |
| `fanal::reseau::RoleJeu`, `fanal::survie::{Open, COOK}` | réexports inchangés | même identité |
| `fanal::env::Sky`, `fanal::render::Sky`, `fanal::stats::{StatsSim, ResumeSim}` | réexports F2 inchangés | `fanal_core::env`, `fanal_core::stats_simulation` |

`Meta`, `Beast` et `Drop` gardent leur identité et leur emplacement
`fanal::etat_partie` ; les tests d'identité existants (`types_neutres_et_chemins_reexportes`,
`types_neutres_compatibles_avec_fanal_core`) passent inchangés.

## 10. Dépendances Cargo finales

### 10.1 `fanal-core`

`crates/fanal-core/Cargo.toml` est inchangé depuis F2 (0 ligne de diff) :

```toml
[dependencies]
fanal-protocol = { path = "../fanal-protocol" }
bytemuck = { version = "1", features = ["derive"] }
glam = { version = "0.29", features = ["bytemuck"] }
```

`cargo tree -p fanal-core --locked` (code 0) :

```text
fanal-core v0.1.0 (crates/fanal-core)
├── bytemuck v1.25.2
│   └── bytemuck_derive v1.12.1 (proc-macro)
│       ├── proc-macro2 v1.0.107
│       │   └── unicode-ident v1.0.27
│       ├── quote v1.0.47
│       └── syn v3.0.10
│           ├── proc-macro2 (*)
│           ├── quote (*)
│           └── unicode-ident (*)
├── fanal-protocol v0.1.0 (crates/fanal-protocol)
│   ├── serde v1.0.230
│   │   ├── serde_core v1.0.230
│   │   └── serde_derive v1.0.230 (proc-macro)
│   │       ├── proc-macro2 (*)
│   │       ├── quote (*)
│   │       └── syn (*)
│   └── serde_json v1.0.157
│       ├── itoa v1.0.19
│       ├── memchr v2.8.4
│       ├── serde_core v1.0.230
│       └── zmij v1.0.23
└── glam v0.29.3
    └── bytemuck v1.25.2 (*)
```

- **Directes** : `bytemuck`, `fanal-protocol`, `glam`. Aucune nouvelle
  dépendance directe en F3.
- **Transitives** : `bytemuck_derive`, `proc-macro2`, `quote`, `syn`,
  `unicode-ident` ; `serde`, `serde_core`, `serde_derive`, `serde_json`,
  `itoa`, `memchr`, `zmij`.
- **`serde`** est présent dans l'arbre transitif via `fanal-protocol`
  (`cargo tree -p fanal-core --locked -i serde`, code 0 : `serde → fanal-protocol
  → fanal-core`). Il n'est **pas** une dépendance directe et aucun code de
  `fanal-core` ne l'importe.
- **`rustc-hash`** n'est ni direct ni transitif dans `fanal-core`.
- Vérifications inverses (codes 101 attendus, « package ID specification did
  not match any packages ») : `fanal`, `fanal-world`, `wgpu`, `winit`, `cpal`,
  `fanal-launcher`.
- Recherche dans `crates/fanal-core/src/*.rs` des termes `wgpu`, `winit`,
  `cpal`, `fanal_world`, `fanal::`, `render`, `fenetre`, `shader`, `Buffer`,
  `Texture` : aucune occurrence hors commentaires.
- `fanal-server` reste lié aux caisses graphiques via `fanal` :
  `cargo tree -p fanal --locked -i wgpu`, `-i winit`, `-i cpal` codes 0
  (`wgpu v24.0.5`, `winit v0.30.13`, `cpal v0.15.3` sous `fanal v1.6.0`). Le
  serveur ne les initialise pas (compteurs à 0 dans son bilan), mais les
  compile et les lie toujours.

### 10.2 Workspace

`Cargo.toml` racine et `Cargo.lock` ne sont pas modifiés par F3 (0 ligne de
diff). Les cinq paquets du workspace restent : `fanal` 1.6.0, `fanal-core`
0.1.0, `fanal-protocol` 0.1.0, `fanal-world` 0.1.0, `fanal-launcher` 0.3.1.

## 11. Fixtures et références de sauvegardes

### 11.1 Provenance

Aucune sauvegarde historique antérieure au dépôt n'est disponible dans cet
environnement. Les références C3 et C4 utilisées en F2 avaient été recréées en
F1 ; les dossiers `/tmp/p31f1-*` et `/tmp/p31f2-*` n'existent plus dans cette
session (le `/tmp` du bac à sable a été nettoyé). Les références F3 ont donc
été **recréées pendant F3, au 30 décembre 2026, à partir du code du checkpoint
F2 `a4d4997`**, avec les tests manuels ignorés prévus à cet effet :

```text
FANAL_P31C3_REF=/tmp/p31f3-0cee/c3-ref cargo test --locked --test sauvegarde_p31c3 reference_p31c3_creer -- --ignored --exact
FANAL_P31C4_REF=/tmp/p31f3-0cee/c4-ref cargo test --locked --test sauvegarde_p31c4 reference_p31c4_creer -- --ignored --exact
```

Ce ne sont **pas** des sauvegardes historiques d'une version antérieure du
jeu. Ce sont des références reproductibles du format C3/C4. Les empreintes
obtenues sont identiques à celles documentées en F2, ce qui confirme la
déterminisme de la génération et du format.

### 11.2 Empreintes complètes (SHA-256)

| Fichier | Référence F3 (recréée) | Copie après relecture F3 |
|---|---|---|
| C3 `monde.json` | `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21` | identique (`monde.json.bak` identique en plus) |
| C3 `regions/r.0.0.fnl` | `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7` | identique |
| C4 `monde.json` | `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc` | identique (`monde.json.bak` identique en plus) |
| C4 `regions/r.-1.0.fnl` | `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c` | identique |
| C4 `regions/r.0.-1.fnl` | `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925` | identique |
| C4 `regions/r.0.0.fnl` | `d6ac33f11497effc24e077b37490ad9912ccbe375e02501d68aa6955670c55e7` | identique |

Copies de travail : `/tmp/p31f3-0cee/c3-copie` et
`/tmp/p31f3-0cee/c4-copie`. Les originaux `/tmp/p31f3-0cee/c3-ref` et
`c4-ref` n'ont jamais été ouverts en écriture par le code de jeu : toutes les
relectures ont eu lieu sur les copies. `diff -rq` entre référence et copie ne
montre que l'ajout attendu de `monde.json.bak`, identique octet pour octet au
`monde.json` de référence ; aucun autre fichier ne diffère.

### 11.3 Contenu décodé et champs JSON

| Élément | C3 | C4 |
|---|---|---|
| En-tête des régions | `FANALRG1` | `FANALRG1` |
| Régions | `r.0.0.fnl` | `r.-1.0.fnl`, `r.0.-1.fnl`, `r.0.0.fnl` |
| Colonnes (coordonnées) | 1 : `(0, 0)` | 1 : `(-1, 0)` ; 1 : `(1, -3)` ; 2 : `(0, 0)` et `(1, 1)` |
| Taille décodée par colonne | 262 432 octets | 262 432 ; 327 968 ; 262 432 et 262 432 octets |
| SHA-256 du contenu décodé | identique référence/copie (`7c723410…` pour `(0,0)`) | identique référence/copie pour chaque colonne |
| `monde.json` | 6 983 octets, 52 clés | 6 994 octets, 52 clés |
| Version enregistrée | `1.6.0` | `1.6.0` |
| PvP | `true` | `true` |
| Nom / graine | `Sauvegarde P3.1-C3` / `7` | `Sauvegarde P3.1-C4` / `1560805983` |
| `Drop.v` | aucun objet au sol dans ces références | aucun objet au sol ; format `v` ignoré vérifié par les tests unitaires |

Relectures sur copies (tests ignorés, code 0 chacun, 1 test passé, 2 filtrés) :

```text
FANAL_P31C3_REF=/tmp/p31f3-0cee/c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --exact
FANAL_P31C4_REF=/tmp/p31f3-0cee/c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --exact
```

### 11.4 Monde créé avant F3 et relu après F3

Un monde `avant-f3` (graine `15031985`, rayon 4) a été créé dans
`/tmp/p31f3-0cee/mondes-avant-f3` avec le binaire release F2
(`target/release/fanal-server`, taille 3 277 304 octets) : code 0, 118 ticks,
`monde.json` de 6 382 octets, 52 clés, version `1.6.0`, `pvp = true`, nom
`avant-f3`, graine `15031985`. Le SHA-256 de ce `monde.json` avant relecture
est `0019fb18b3d512e2da47d07933a8224029e21a46e6029e0f385048a82a00098b`.

Une copie (`/tmp/p31f3-0cee/avant-f3-copie`) a été rouverte par le binaire
release F3 (`target/release/fanal-server`, même taille) : code 0, 119 ticks en
1,00 s, sauvegarde réussie. Après relecture :

- 52 clés, mêmes noms et même ordre ; `version = "1.6.0"`, `pvp = true`,
  `name = "avant-f3"`, `seed = 15031985` ;
- seuls `time`, `played` (avancement normal d'environ une seconde de
  simulation) et l'ordre interne des paires de `vu` (ensemble `FxHashSet` non
  ordonné) diffèrent ; aucun autre champ ne change ;
- aucun fichier de région n'a été créé (0 bloc modifié) ; `monde.json.bak`
  contient l'ancien `monde.json` (copie de secours normale).

Cette comparaison est une vérification de compatibilité de format entre code
F2 et code F3, pas une référence historique externe.

## 12. Compatibilité réseau et protocole

- `VERSION_PROTOCOLE = 2` est inchangé (`crates/fanal-protocol/src/constantes.rs:14`).
- `git diff HEAD -- crates/ src/reseau.rs src/game.rs src/serveur.rs src/shaders Cargo.toml Cargo.lock`
  est vide : aucun message, champ sérialisé, adaptateur réseau, conversion,
  trame, shader ou layout GPU n'a été modifié.
- `MessageHote::Bienvenue` transporte toujours `Box<Meta>` ; le test
  `reseau::tests::bienvenue_json_caracterise_sans_changer_le_format` (inclus
  dans les 111 tests `fanal` lib) vérifie 6 clés de variante, 52 clés de
  `Meta`, `pvp = true`, `proto = 2`, l'ordre du début et de la fin du JSON.
- Tests `tests/protocole.rs` : 6 passés, 0 échec.
- Tests `tests/serveur_dedie.rs` : 4 passés, 0 échec, dont deux invités
  réseau headless distincts et déconnexion de l'un.

## 13. Validation complète F3

Environnement : Linux 7.0.0-38-generic, Rust 1.101.0 (stable), `cargo` et
`rustfmt`/`clippy` du même outil. Les bibliothèques ALSA n'étant pas installées
dans l'image, la validation utilise le dossier local fourni
(`PKG_CONFIG_PATH=$HOME/.local/alsa-pc`, `LD_LIBRARY_PATH=$HOME/.local/alsa/usr/lib/x86_64-linux-gnu`)
pour la dépendance `alsa-sys` de `cpal` ; aucun fichier du dépôt n'est modifié
par cette configuration. Journal complet : `/tmp/p31f3-0cee/valid-f3.log`.

| Commande exacte | Code | Résultat | Tests | Échecs | Ignorés |
|---|---:|---|---:|---:|---:|
| `cargo fmt --all -- --check` | 0 | formatage conforme | — | — | — |
| `cargo check --workspace --locked --all-targets` | 0 | compile | — | — | — |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | compile avec `robot` | — | — | — |
| `cargo test --workspace --locked` | 0 | tous passés | 242 | 0 | 5 |
| `cargo test --workspace --locked --features robot` | 0 | tous passés | 242 | 0 | 5 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | aucun avertissement | — | — | — |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | aucun avertissement | — | — | — |
| `cargo build --workspace --locked` | 0 | binaires debug produits | — | — | — |
| `cargo build --workspace --release --locked` | 0 | binaires release produits | — | — | — |
| `cargo build --release --locked --bin fanal-server` | 0 | serveur release produit | — | — | — |
| `cargo check -p fanal-core --locked` | 0 | compile seul | — | — | — |
| `cargo test -p fanal-core --locked` | 0 | tests unitaires seuls | 18 | 0 | 0 |
| `cargo clippy -p fanal-core --all-targets --locked -- -D warnings` | 0 | aucun avertissement | — | — | — |
| `cargo tree -p fanal-core --locked` | 0 | arbre conforme | — | — | — |
| `cargo tree -p fanal-core --locked -i serde` | 0 | `serde` via `fanal-protocol` | — | — | — |
| `cargo tree -p fanal --locked -i wgpu` | 0 | `wgpu` toujours lié via `fanal` | — | — | — |

### 13.1 Répartition des 242 tests actifs (et 5 ignorés)

| Suite | Passés | Ignorés |
|---|---:|---:|
| `fanal` lib (dont 8 `etat_partie::tests`, 4 `etat_partie` de plus qu'en F2) | 111 | 0 |
| `fanal-core` lib | 18 | 0 |
| `meta_p31f3` (nouveau test d'intégration) | 1 | 0 |
| `monde_p31c4` | 11 | 0 |
| `protocole` | 6 | 0 |
| `sauvegarde_p31c3` | 1 | 2 |
| `sauvegarde_p31c4` | 1 | 2 |
| `serveur_dedie` | 4 | 0 |
| `fanal-launcher` | 23 | 0 |
| `fanal-protocol` | 53 | 0 |
| `fanal-world` | 13 | 0 |
| `bench_monde` | 0 | 1 |
| doc-tests (0 dans chaque crate) | 0 | 0 |
| **Total** | **242** | **5** |

Les mêmes totaux (242 / 5) sont obtenus avec `--features robot`. Les tests
ciblés finaux (tous code 0) : `etat_partie::tests` 8 passés (103 filtrés),
`meta_p31f3` 1 passé, `protocole` 6 passés, `serveur_dedie` 4 passés,
`reference_p31c3_relire` 1 passé (2 filtrés), `reference_p31c4_relire`
1 passé (2 filtrés).

### 13.2 Clippy, builds et `fanal-core`

Tous les codes sont 0 ; aucun avertissement Clippy dans le workspace avec et
sans `robot`, ni dans `fanal-core` seul. Les binaires debug et release sont
produits. `fanal-core` compile et passe ses 18 tests seul, sans accès à
`fanal`.

## 14. Serveur headless réel

Binaire : `target/release/fanal-server` construit par
`cargo build --workspace --release --locked` puis
`cargo build --release --locked --bin fanal-server` (code 0). Sans `DISPLAY`
ni `WAYLAND_DISPLAY`, avec `--sans-upnp`. Les tests `serveur_dedie` lancent le
vrai binaire et couvrent deux invités headless ; aucun client graphique réel
n'a été lancé.

### 14.1 Création (`f3`)

Commande : `FANAL_MONDES=/tmp/p31f3-0cee/mondes-f3 target/release/fanal-server
--monde f3 --creer --graine 15031985 --rayon 4 --duree 2 --sans-upnp --port 45111`.

- Code de sortie : 0 ; durée murale mesurée : 2 224 ms.
- Chargement : 140 ms, 80 colonnes initiales ; démarrage complet : 143 ms.
- Boucle : 239 ticks en 2,00 s, 119,5 ticks/s, 0 rattrapage abandonné
  (0 tick sauté).
- Instantanés : 59 construits (moyenne 16,8 µs, max 58 µs).
- Sauvegarde et arrêt : 66,6 ms, 1 sauvegarde (moyenne 6,3 ms).
- Réseau : 0 joueur connecté, 0 message, 0 octet TCP/UDP.
- Monde : 137 colonnes chargées, 0 colonne maillée, registre 0 position
  modifiée ; compteurs Renderer 0 instance/0 moteur, audio 0 sortie, fenêtre
  0 boucle ; protocole 2 (4 joueurs max).
- Mémoire : RSS max rapportée 64,6 Mio (initiale 28,3 Mio).
- Sauvegarde : `/tmp/p31f3-0cee/mondes-f3/f3` ; `monde.json` 6 376 octets,
  52 clés, version `1.6.0`, `pvp = true`, nom `f3`, graine `15031985` ;
  `monde.json.bak` 6 376 octets ; dossier `regions/` vide (0 bloc modifié).

### 14.2 Rechargement (`f3`)

Commande : `FANAL_MONDES=/tmp/p31f3-0cee/mondes-f3 target/release/fanal-server
--monde f3 --duree 2 --sans-upnp --port 45112`.

- Code de sortie : 0 ; durée murale mesurée : 2 246 ms.
- Chargement : 147 ms, 80 colonnes initiales ; démarrage complet : 147 ms.
- Boucle : 239 ticks en 2,00 s, 119,5 ticks/s, 0 rattrapage abandonné.
- Instantanés : 59 construits (moyenne 5,7 µs, max 16 µs).
- Sauvegarde et arrêt : 62,1 ms, 1 sauvegarde (moyenne 2,0 ms).
- Réseau : 0 joueur, 0 message, 0 octet ; monde : 577 colonnes chargées,
  0 maillée, registre 0 position modifiée ; compteurs graphiques/audio/fenêtre
  à 0 ; protocole 2.
- Mémoire : RSS max rapportée 272,6 Mio (initiale 28,8 Mio) ; CPU 4,33 s.
- Après rechargement : `monde.json` 6 376 octets, 52 clés, version `1.6.0`,
  `pvp = true`, nom `f3`, graine `15031985` ; `monde.json.bak` (6 376 octets)
  contient la sauvegarde précédente.

Le nombre de colonnes chargées et la RSS du rechargement varient par rapport
à la création (577 colonnes / 272,6 Mio contre 137 / 64,6 Mio) et par rapport
au relevé F2 : ce sont des valeurs observées sur deux essais de 2 secondes,
pas une mesure de capacité ni une comparaison de performances. Le serveur
n'est pas déclaré indépendant du rendu : `fanal-server` lie toujours `wgpu`,
`winit` et `cpal` via `fanal` (voir section 10).

### 14.3 Relance d'un monde créé avant F3

Décrit en section 11.4 : `/tmp/p31f3-0cee/avant-f3-copie` relu par le binaire
release F3, code 0, 119 ticks en 1,00 s, 348 colonnes chargées, 0 maillée,
RSS max 150,9 Mio (initiale 24,9 Mio), sauvegarde réussie, version `1.6.0`
et 52 clés conservées.

## 15. Graphe architectural avant/après

Méthode : `/tmp/p31f3-0cee/graphe_f3.py`, reconstruite pour reproduire la
méthode F2 (nœuds = `src/*.rs` et `crates/fanal-core/src/*.rs` ; arêtes =
références `crate::module` et `fanal_core::module` du code de production hors
blocs `#[cfg(test)]`, commentaires et chaînes, plus déclarations `mod x;` ;
SCC par Tarjan). Le script reproduit exactement les métriques F2 (64 modules,
365 arêtes, 42 SCC, grande SCC 22, 2 SCC cycliques, 1 cycle à deux modules
`tests`/`tools`, 7 arêtes `fanal → core`, 0 `core → fanal`) ; les imports
directs sont comptés hors déclarations `pub mod` de `src::lib` (comme F2).

Mesure « avant » : export `git archive HEAD` du checkpoint F2
(`/tmp/p31f3-0cee/avant-f3-code`) ; mesure « après » : répertoire de travail F3
(tests uniquement). `diff -u` des deux sorties : identique.

| Mesure | Avant F3 (F2) | Après F3 | Variation |
|---|---:|---:|---:|
| Modules (nœuds) | 64 | 64 | 0 |
| Arêtes | 365 | 365 | 0 |
| SCC | 42 | 42 | 0 |
| Grande SCC | 22 | 22 | 0 (mêmes 22 modules) |
| SCC cycliques | 2 (22 et `tests`/`tools` = 2) | 2 (identiques) | 0 |
| Cycles à deux modules (SCC de taille 2) | 1 (`src::tests` et `src::tools`) | 1 (identique) | 0 |
| Imports directs de `render` | 8 (`app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`) | 8 (identiques) | 0 |
| Imports directs de `game` | 30 | 30 (identiques) | 0 |
| Imports directs de `audio` | 3 (`app`, `serveur`, `tools`) | 3 (identiques) | 0 |
| Arêtes `fanal → fanal-core` | 7 | 7 (identiques) | 0 |
| Arêtes `fanal-core → fanal` | 0 | 0 | 0 |

Les 7 arêtes `fanal → fanal-core` sont inchangées :
`src::ambiance_simulation → core::ambiance_simulation`,
`src::entree_simulation → core::entree_simulation`,
`src::env → core::env`,
`src::etat_partie → core::etat_partie`,
`src::evenements_simulation → core::evenements_simulation`,
`src::geometrie_types → core::geometrie_types`,
`src::stats → core::stats_simulation`.

Grande SCC (22 modules, inchangée) : `album`, `app`, `audio`, `barque`,
`carnet`, `carte`, `chant`, `chargement`, `equerre`, `game`, `gobe`, `inv`,
`joueur`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `retour`, `session`,
`survie`, `truelle`. L'autre SCC cyclique est `{tests, tools}` (taille 2).
Aucun cycle n'a été supprimé ni créé en F3. Les dépendances entre crates sont
inchangées : `fanal` dépend de `fanal-core`, `fanal-protocol`, `fanal-world` ;
`fanal-core` dépend de `fanal-protocol`, `bytemuck`, `glam` ; aucun retour de
`fanal-core` vers `fanal`.

## 16. Taille des binaires

Mesures `stat -c %s`, même profil release, même chaîne d'outils :

| Binaire | Avant F3 (release F2) | Après F3 (release F3) | Écart |
|---|---:|---:|---:|
| `target/release/fanal` | 14 399 376 octets | 14 399 376 octets | 0 |
| `target/release/fanal-server` | 3 277 304 octets | 3 277 304 octets | 0 |

Les tailles release sont identiques, ce qui est attendu puisque seul du code
de test (exclu des binaires) et de la documentation ont changé. Les binaires
debug F3 mesurent 216 030 872 octets (`fanal`) et 175 321 088 octets
(`fanal-server`) ; les tailles debug avant F3 étaient identiques. Aucune
mesure de performance n'est revendiquée.

## 17. Validation graphique et Windows

Non réalisable dans cet environnement :

- `DISPLAY` et `WAYLAND_DISPLAY` absents ;
- `/dev/dri` absent (aucun GPU ni pilote graphique) ;
- `/dev/snd` absent (aucun périphérique audio) ;
- environnement Linux uniquement, aucune machine Windows ni exécution CI
  GitHub distante.

Aucun client graphique n'a été lancé : contrôles, ciel et transitions, menus,
statistiques en jeu et fermeture normale ne sont **pas** vérifiés par smoke
test graphique. Une compilation ne remplace pas ce test. Le serveur headless
et les tests sans GPU sont les seules exécutions réelles.

## 18. Risques et limites

- **`Meta::default().version`** dépend du paquet : le déplacer sans politique
  de version changerait `1.6.0` en `0.1.0` pour tout `Default` non suivi de
  `Game::save`. Ce risque est documenté et verrouillé par les tests, mais il
  reste entier pour une extraction future.
- **`pvp`** a un défaut de structure (`true`) différent de son défaut de champ
  à la lecture (`false`). Toute réécriture de `Meta` ou de ses attributs doit
  conserver cette dissymétrie.
- **`Drop.v`** est volontairement ignoré (`#[serde(skip)]`) : un changement de
  type ou de dérivation pourrait l'écrire ou changer sa valeur après lecture.
- **`vu`** est un `FxHashSet` : l'ordre des paires dans le JSON n'est pas
  stable ; les tests comparent les valeurs, pas l'ordre. Ne pas s'appuyer sur
  l'ordre des octets de `monde.json` pour `vu`.
- **`monde.json.bak`** est une copie de secours du dernier `monde.json`
  lisible ; `list_worlds_dans` peut restaurer le monde depuis cette copie. Ce
  comportement n'a pas été modifié en F3.
- **Sauvegardes C3/C4** : références recréées en F3 à partir du code F2, pas
  des références historiques externes. Le format binaire des régions et le
  JSON C3/C4 sont vérifiés, mais aucune sauvegarde d'une version publiée
  antérieure au dépôt n'est disponible ici.
- **Serveur** : toujours lié à `wgpu`, `winit` et `cpal` via `fanal` ; les
  compteurs graphiques à 0 ne prouvent pas une indépendance de compilation.
  Les essais de 2 secondes ne démontrent pas une capacité à 50–100 joueurs.
- **Sérialisation** : `serde` est déjà transitif dans `fanal-core` via
  `fanal-protocol` ; dire que `fanal-core` est « sans serde » serait faux sans
  préciser « sans dépendance directe ».
- **Tests non exécutés** : pas de Windows, pas de GPU réel, pas d'audio réel,
  pas de CI GitHub, pas de charge multijoueur réelle, pas de smoke test
  graphique.

## 19. Suite recommandée

1. **Décider de la politique de version avant toute extraction de `Meta`** :
   trancher entre une injection explicite documentée (avec réécriture des
   sites de construction), une source commune (avec mise à jour du workflow de
   libération `.github/workflows/paquets.yml`) ou le maintien de la version
   dans `fanal`. Ne pas déplacer `Meta` avant cette décision.
2. **Si l'extraction est décidée** : la faire en trois étapes mesurables
   (`Beast`, puis `Drop`, puis `Meta`), ajouter `serde` et `rustc-hash` directs
   à `fanal-core` avec justification, conserver les réexports et les 52 clés
   exactes, puis comparer les octets/valeurs JSON et les références C3/C4
   recréées avant/après. Les tests `meta_valeurs_par_defaut_exactes`,
   `meta_json_ordre_des_cles_et_types`,
   `meta_champs_manquants_inconnus_et_invalides`,
   `drop_beast_stack_et_celeste_json_exact` et `meta_p31f3` sont prêts pour
   cette comparaison.
3. **Sinon, poursuivre le découplage utile** : séparer `fanal-render` et le
   client pour retirer `wgpu`, `winit` et `cpal` de `fanal-server` ; garder
   `Meta`, `Game`, `World`, `StatsReseau`, `MessageHote` et la simulation hors
   de `fanal-core` tant que les cycles de la grande SCC et les `impl Game`
   dispersés ne sont pas traités.
4. **Ne pas déplacer `Meta` dans `fanal-protocol`** : le protocole ne doit pas
   dépendre du format de sauvegarde ni de `Drop`/`Beast`/`FxHashSet`.

## 20. Conclusion

F3 est un lot d'audit et de caractérisation sans extraction. Le checkpoint F2
est localement créé (`a4d4997cb3deb30b0b3373411bc27036a0223f45`) et le
répertoire de travail F3 contient uniquement des tests et cette documentation.
Les 52 champs de `Meta`, ses valeurs par défaut, sa version `1.6.0`, les
structures `Beast`, `Drop`, `Celeste`, `Stack`, les sauvegardes C3/C4, le
protocole V2 et le serveur headless sont vérifiés. La décision de ne pas
déplacer `Meta` est fondée sur un blocage démontré : la version de paquet et
`Meta::default()`, pas sur une simple préférence. La compatibilité des
sauvegardes et des valeurs par défaut est conservée ; aucune amélioration de
performance n'est revendiquée et aucune validation GPU/Windows n'est simulée.
