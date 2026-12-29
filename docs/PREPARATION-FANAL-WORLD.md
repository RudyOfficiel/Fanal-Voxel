# Préparation de `fanal-world` — lot P3.1-C4

Ce document décrit l'audit réel du monde voxel de FANAL après les lots P3 à P3.1-C3, les
préparations sûres appliquées en P3.1-C4, l'état cible de la future crate `fanal-world` et
l'ordre d'extraction recommandé. **Aucune crate n'est créée dans ce lot** : le verdict est
**B** (préparations validées, extraction proposée en P3.1-D, car l'ensemble autonome n'est
pas « très limité »).

> **Mise à jour P3.1-D** : la crate `crates/fanal-world` est créée et les dix modules sont
> extraits. Ce document reste l'audit de préparation du lot P3.1-C4 ; l'état réel après
> extraction est dans [EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md).

Méthode : lecture des fichiers `src/world.rs`, `src/gen.rs`, `src/ruins.rs`, `src/mesh.rs`,
`src/noise.rs`, `src/blocks.rs`, `src/save.rs`, `src/optique.rs`, `src/nef.rs`,
`src/phares.rs`, `src/game.rs`, `src/lib.rs`, recherche des chemins `crate::<module>` et
des `use` en production, exécution des validations et des tests.

## 1. Synthèse

- Cycles `world ↔ mesh` et `world ↔ save` **supprimés** : `Sec`, `Secs`, `li` vivent dans
  `src/section.rs` ; `mesh` et `save` n'importent plus `world`. Il reste des arêtes
  simples `world → mesh` et `world → save`.
- `mesh → optique → render` **supprimé** : `mesh` lit `geometrie::normale`.
  `optique` réexporte `normale` et `SENS` pour compatibilité ; `game::DIRS` réexporte
  `geometrie::DIRECTIONS`.
- `ruins → game`, `ruins → nef`, `ruins → items` **supprimés** : `epave` utilise
  `coque::{esquisse, spin, turn_state}` (déplacés de `nef`, réexportés par `nef`) et
  `geometrie::DIRECTIONS` ; `ruins::loot` part dans `src/butin.rs` (règles de jeu, appelé
  par `phares.rs`). `ruins` n'importe plus que `blocks`, `gen`, `noise`, plus les chemins
  `crate::coque` et `crate::geometrie`.
- Le cycle `gen ↔ ruins` **persiste**, classé 5 (non bloquant dans le groupe
  `fanal-world` : génération et structures vont dans la même crate).
- L'ensemble `blocks`, `noise`, `gen`, `ruins`, `coque`, `geometrie`, `section`, `mesh`,
  `save`, `world` est **fermé** : aucune arête vers `game`, `render`, `audio`, `reseau`,
  `winit`, `wgpu`, `cpal`, `items`, `survie`, `nef`, `optique`, `models`, `player` ni
  `phares`. Seule dépendance externe : `blocks::Snd` réexporté de `fanal-protocol`, plus
  `glam`, `bytemuck`, `flate2`, `rustc-hash` et `std`.
- Résultats de génération, de maillage et de butin **identiques** avant/après : empreintes
  FNV-1a 64 bits épinglées dans `tests/monde_p31c4.rs` (37 colonnes sur 5 graines +
  3 colonnes sans ruines, 2 maillages de sections, 2 petits volumes, 14 tirages de butin).
- Sauvegarde de référence relue, resauvegardée, relue : code 0, fichiers identiques octet
  pour octet, original intact.

## 2. Inventaire des modules (après P3.1-C4)

| Module | Responsabilité | Dépendances entrantes | Dépendances sortantes | Dépendances graphiques | Sérialisation | Destination future | Risque |
|---|---|---|---|---|---|---|---|
| `blocks` | identifiants, définitions, formes, `State`, `Snd` (réexport `fanal-protocol`) | presque tous | `fanal-protocol` (`Snd`) | aucune | `u16` des colonnes ; `Snd` via protocole | `fanal-world` (feuille) | faible |
| `noise` | bruit, `hash3`, `n3`, `unit`, `Rng` | `gen`, `ruins`, `mesh`, `butin`, etc. | aucune | aucune | aucune | `fanal-world` (feuille) | nul |
| `geometrie` (nouveau) | `DIRECTIONS`, `normale` (miroir) | `mesh`, `ruins`, `game`, `optique` (réexport) | `glam` (`IVec3`) | aucune | aucune | `fanal-world` ou `fanal-core` (partagé) | nul |
| `coque` (nouveau) | plan de néf : `turn_state`, `spin`, `esquisse` | `ruins`, `nef` (réexport) | `blocks`, `glam`, `rustc-hash` | aucune | aucune (états `State`) | `fanal-world` (géométrie/structures) | faible |
| `gen` | `Gen`, `surf`, `far`, `column`, `Painter`, biomes, grottes | `world`, `mesh`, `ruins`, `section`, `game`, etc. | `blocks`, `noise`, `ruins` (`place`, `bare`) | aucune | aucune (produit blocs + teintes) | `fanal-world` (génération) | cycle interne avec `ruins` (classe 5) |
| `ruins` | phares, caveaux, autels, épaves, temples, cache | `gen` (`place`, `bare`), `hameaux`, `carnet`, `inv`, `phares`… | `blocks`, `gen`, `noise`, `coque`, `geometrie` | aucune | aucune | `fanal-world` (structures) | faible ; `loot` sorti |
| `section` (nouveau) | `Sec`, `Secs`, `secs`, `li`, `SEC`, `NS` | `world` (réexport), `save`, `mesh` | `gen` (`CS`, `H`), `std::sync::Arc` | aucune | unité des régions (`Secs`) | `fanal-world` (colonnes) | faible (`CS`/`H` dans `gen`) |
| `save` | `Store`, régions 16×16 zlib, écriture atomique, quarantaine | `world` | `section`, `flate2`, `bytemuck`, `std` | aucune | format des régions inchangé | `fanal-world` (régions/persistance) | faible (format strict) |
| `mesh` | maillage CPU : `Input`, `MeshOut`, `DV`, `build`, `build_small`, `far_tile`, `face_corners`, `DIR`, `FAR_*` | `world` (ouvrier), `render`, `models`, `sculpt`, `bench`, tests | `blocks`, `gen::{Gen, SEA}`, `noise`, `section`, `geometrie`, `bytemuck`, `glam` | **aucune** (pas de wgpu/winit/cpal/render) | aucune (tampons CPU) | `fanal-world` (maillage CPU) | format des sommets lié aux shaders |
| `world` | `World`, `Column`, `Stage`, `Job`/`Done`, ouvriers, lumière, accès blocs, `set`, diff P2.1, journal, `save_all`, `SKY` | `game`, `app`, `render`, `serveur`, `session`, `player`, tests | `blocks`, `gen`, `mesh` (`build`, `far_tile`, `MeshOut`), `save::Store`, `section` (réexport), `rustc_hash`, `std` | aucune directement ; fournit `MeshOut` au rendu | colonnes via `Store` ; diff et journal non sérialisés | `fanal-world` (monde) | fils d'ouvriers ; `journal`/`journaliser` (données neutres à baliser) |
| `butin` (nouveau) | `loot(seed, p, kind)` : contenu des coffres anciens | `phares` | `blocks`, `items`, `noise` | aucune | aucune (piles `Stack`) | **reste dans `fanal`** (règles de jeu) | faible |
| `optique` | appareils d'optique ; réexporte `geometrie::{normale, SENS}` | `game`, `joueur`, etc. | `blocks`, `env`, `game`, `mobs`, `models`, `noise`, `player`, `render::EV`, `survie`, `glam`, `rustc-hash`, `geometrie` | oui (`render::EV`) | aucune | `fanal-core` / client | cycle gameplay/rendu |
| `nef` | physique et état des néfs ; réexporte `coque::{esquisse, spin, turn_state}` | `game`, `barque`, etc. | `blocks`, `carnet`, `coque`, `game`, `gen`, `items`, `joueur`, `mesh`, `models`, `player`, `render`, `reseau`, `sculpt`, `survie`, `fanal-protocol` | oui | `NefS` via protocole | `fanal-core` | dépend de `render`, `models`, `reseau` |
| `phares` | gameplay des phares, `fill_chest` appelle `butin::loot` | `game` | `butin`, `carnet`, `env`, `game`, `items`, `mobs`, `render`, `ruins`, `sculpt`, `survie` | oui | aucune | `fanal-core` | dépend de `render` |

## 3. Dépendances externes et symboles réellement utilisés

| Dépendance | Symbole / usage dans le périmètre monde | Verdict |
|---|---|---|
| `wgpu` | aucun dans `world`, `gen`, `ruins`, `mesh`, `noise`, `blocks`, `save`, `section`, `geometrie`, `coque` ; uniquement `render`, `lancement` | **interdit** dans `fanal-world` |
| `winit` | aucun dans le périmètre ; `app`, `carnet`, `input`, `inv`, `lancement`, `touches`, `tools`, `tests` | **interdit** |
| `cpal` | aucun dans le périmètre ; `audio` seulement | **interdit** |
| `glam` | `IVec3` (`geometrie`, `coque`, entrées de `mesh`), `Vec3` (`mesh::Emit::mirror`), `Vec3::X/Y/Z`, `Vec3::splat`, `Vec3::from` | autorisé (`IVec3`/`Vec3` purs) |
| `game` | aucun dans le périmètre ; avant C4 : `ruins` (`game::DIRS`), `mesh` via `optique` ; seul `game` utilise `world`, `gen`, `ruins` | **interdit** (supprimé du périmètre) |
| `render` | aucun dans le périmètre ; avant C4 : `mesh → optique → render::EV` ; `render` consomme `MeshOut`/`DV` et `world`/`mesh` | **interdit** (arête `mesh → optique` supprimée) |
| `audio` | aucun dans le périmètre | interdit |
| `reseau` | aucun dans le périmètre ; `world.journal` est une liste de quadruplets `(i32, i32, i32, u16)` sans type réseau | interdit ; journal à documenter comme donnée neutre |
| `items` | aucun dans le périmètre ; avant C4 : `ruins::loot` ; désormais `butin → items` (hors périmètre) | interdit |
| `survie` | aucun dans le périmètre | interdit |
| `nef` | aucun dans le périmètre ; avant C4 : `ruins → nef::{esquisse, spin, turn_state}` ; désormais `ruins → coque` | interdit |
| `optique` | aucun dans le périmètre ; avant C4 : `mesh → optique::normale` ; désormais `mesh → geometrie::normale` | interdit |
| `models`, `player` | aucun dans le périmètre | interdits |
| `fanal-protocol` | `blocks::Snd` (réexport `pub use fanal_protocol::Snd`) | autorisé (seule dépendance de crate interne) |
| `bytemuck` | `mesh::DV` (`Pod`, `Zeroable`), `save` (`bytemuck::cast_slice` des `u16` et teintes) | autorisé |
| `flate2` | `save` : `ZlibEncoder`, `ZlibDecoder`, `Compression` | autorisé |
| `rustc-hash` | `world` (`FxHashMap` des colonnes), `coque` (`FxHashMap` de l'esquisse) | autorisé |
| `std` | fils et canaux (`world`), `Arc`/`Mutex`/`Condvar` (`world`, `save`, `section`), I/O (`save`), `HashMap` (`ruins`, `save`) | autorisé |

## 4. Graphes des dépendances

### 4.1 Avant P3.1-C4 (périmètre monde et arêtes sortantes)

```mermaid
flowchart LR
    subgraph FANAL["fanal (avant P3.1-C4)"]
        GEN[gen] --> RUINS[ruins]
        RUINS --> GEN
        RUINS --> BLOCKS[blocks]
        RUINS --> NOISE[noise]
        RUINS --> GAME[game]
        RUINS --> NEF[nef]
        RUINS --> ITEMS[items]
        WORLD[world] --> GEN
        WORLD --> MESH[mesh]
        WORLD --> SAVE[save]
        WORLD --> BLOCKS
        MESH --> WORLD
        MESH --> GEN
        MESH --> NOISE
        MESH --> BLOCKS
        MESH --> OPT[optique]
        SAVE --> WORLD
        OPT --> RENDER[render]
        GEN --> NOISE
        GEN --> BLOCKS
        PHARES[phares] --> RUINS
        BLOCKS --> PROTO[fanal-protocol]
    end
```

### 4.2 Après P3.1-C4

```mermaid
flowchart LR
    subgraph FW["fanal-world (cible, non créée)"]
        BLOCKS[blocks] --> PROTO[fanal-protocol]
        NOISE[noise]
        GEN[gen] --> BLOCKS
        GEN --> NOISE
        GEN --> RUINS[ruins]
        RUINS --> GEN
        RUINS --> BLOCKS
        RUINS --> NOISE
        RUINS --> COQUE[coque]
        RUINS --> GEO[geometrie]
        COQUE --> BLOCKS
        SECTION[section] --> GEN
        SAVE[save] --> SECTION
        MESH[mesh] --> BLOCKS
        MESH --> GEN
        MESH --> NOISE
        MESH --> SECTION
        MESH --> GEO
        WORLD[world] --> BLOCKS
        WORLD --> GEN
        WORLD --> MESH
        WORLD --> SAVE
        WORLD --> SECTION
        GEO --> GLAM[glam]
    end
    subgraph REST["fanal (reste)"]
        BUTIN[butin] --> ITEMS[items]
        PHARES[phares] --> BUTIN
        PHARES --> WORLD
        NEF[nef] --> COQUE
        OPT[optique] --> GEO
        RENDER[render] --> MESH
        RENDER --> WORLD
        GAME[game] --> WORLD
        GAME --> RUINS
    end
```

Les seules arêtes entre les deux groupes sont des dépendances de `fanal` vers
`fanal-world` (flèches sortantes du groupe reste) ; aucune arête du groupe monde ne sort
vers `fanal`, le rendu, le réseau, le gameplay ou l'audio. `blocks → fanal-protocol` est la
seule arête de crate externe.

## 5. Cycles réels, classement et preuves

| # | Cycle / dépendance | Avant | Après | Classe | Preuve |
|---|---|---|---|---|---|
| 1 | `game ↔ reseau` | oui | oui | 4 | `reseau::Meta`, `assainir_conteneur`, `RoleJeu` ; hors périmètre monde |
| 2 | `game ↔ modules de gameplay` | oui | oui | 5 | `impl Game` dispersés ; groupe `fanal-core` |
| 3 | `game ↔ carnet` | oui | oui | 4 | logique/UI mêlées ; extraction client |
| 4 | `world ↔ mesh` | oui (`world → mesh::MeshOut`, `mesh → world::{li, Sec}`) | **non** : `world → mesh` seulement | 3 → résolu | `mesh.rs` importe `crate::section::{li, Sec}` ; plus aucun `crate::world` dans `mesh.rs` |
| 5 | `world ↔ save` | oui (`world → save::Store`, `save → world::{Sec, Secs}`) | **non** : `world → save` seulement | 3 → résolu | `save.rs` importe `crate::section::{Sec, Secs, NS, SEC}` ; plus aucun `crate::world` dans `save.rs` |
| 6 | `gen ↔ ruins` | oui, avec `ruins → game/nef/items` | `gen ↔ ruins` seul | 5 (non bloquant) | `gen.rs` appelle `crate::ruins::{place, bare}` ; `ruins.rs` importe `gen::{Gen, Painter, CS, SEA}` |
| 7 | `mesh → optique → render` | oui | **supprimé** | 2 → résolu | `mesh.rs:678` appelle `crate::geometrie::normale` ; `optique` réexporte `geometrie::normale` |
| 8 | `ruins → game` | oui (`game::DIRS`) | **supprimé** | 2 → résolu | `ruins.rs:340` utilise `crate::geometrie::DIRECTIONS` ; `game::DIRS` réexporte `geometrie::DIRECTIONS` |
| 9 | `ruins → nef` | oui (`nef::{esquisse, spin, turn_state}`) | **supprimé** | 2 → résolu | `ruins.rs:289-293` utilise `crate::coque` ; `nef` réexporte `coque::{esquisse, spin, turn_state}` |
| 10 | `ruins → items` | oui (`ruins::loot`) | **supprimé** | 4 → résolu par déplacement | `loot` vit dans `src/butin.rs` ; `phares.rs:26` appelle `crate::butin::loot` ; `ruins.rs` n'importe plus `items` |
| 11 | `audio ↔ mobs` | oui | oui | 4 | hors périmètre |
| 12 | simulation → présentation (`render`, `models`, `ui`) | oui | oui | 4 | hors périmètre (`game`, `mobs`, `nef`, `optique`…) |
| 13 | `serveur → render/audio/lancement` | oui (compteurs) | oui | 4 | hors périmètre |
| 14 | `world → arrive` / départs | `World` reçoit `Store`, `Gen`, `mesh` | identique, arêtes simples | 5 | ouvriers internes ; dépendances dans le même groupe cible |

Aucun cycle de classe 1 (bloquant) ne subsiste pour l'ensemble cible. La classe 5
(`gen ↔ ruins`) reste acceptable tant que les deux modules sont dans la même crate ; la
séparer en deux crates serait un autre lot.

## 6. Séparation `gen` et `ruins`

- Les **données de placement** (`ruins::place`) et l'**application au monde** se font dans
  le même appel de `Gen::column` : `gen` remplit `b`, appelle `ruins::place(self, cx, cz,
  &mut b)` puis `ruins::bare(self, x, z)` pour les arbres. La séparation complète en deux
  phases (calcul des placements puis application au monde) toucherait le cœur de la
  génération et changerait l'ordre des tirages ; elle n'a pas été faite dans ce lot
  (risque de modifier les résultats).
- Ce qui a été séparé sans changer les résultats : les **règles de butin** (`loot`,
  dépendantes de `items`) sortent de `ruins` vers `butin`, appelé par `phares::fill_chest`.
- `ruins` n'importe plus `game`, `nef` ni `items`. `epave` utilise le plan de coque neutre
  `coque` (le même `esquisse`/`spin`/`turn_state` qu'avant, déplacé tel quel de `nef`).
- Le cycle `gen ↔ ruins` est conservé à l'intérieur de la future crate `fanal-world` :
  c'est le seul point non résolu, classé non bloquant.
- Tests : `generation_identique_avant_apres`, `generation_deterministe_et_independante_de_l_ordre`,
  `structure_generee_traverse_plusieurs_colonnes` (phare `[-1791, 80, -1809]` à cheval sur
  les colonnes `(-56, -57)` et `(-57, -57)`, foyer vérifié, ordre de génération
  indifférent, comparaison avec `sans_ruines`), `butin_identique_avant_apres`.

## 7. Maillage et rendu

- **Reste dans `mesh` (CPU neutre, futur `fanal-world`)** : `Input`, `MeshOut` (quads
  fusionnés, `cut`, `phase`, `detail`, `fluff`, `water`, `dirs`, `lamps`, `sky`, `vit`),
  `DV`, `Vol`, `build`, `build_small`, `far_tile`, `face_corners`, `DIR`, `FAR_TILE`,
  `FAR_STEP`, géométrie des formes, normales, coordonnées de texture, occlusion.
- **Reste dans `render.rs` (côté rendu)** : `Renderer`, pipelines wgpu, buffers GPU
  (`upload`/`upload_far`), `VO`/`EV`/`Frame`/`Camera`, shaders, ombres, transparences.
  Aucun type wgpu n'entre dans `mesh`.
- `optique::normale` était la seule arête de `mesh` vers un module de gameplay/rendu.
  Elle est déplacée dans `src/geometrie.rs` avec `DIRECTIONS` ; `optique` réexporte
  `normale` et `SENS`, `mesh` appelle `geometrie::normale`. Tests unitaires : six
  orientations, bornes `6`, `7`, `15`, `127`, `255` ramenées à 5, six directions deux à
  deux distinctes.
- Tests de non-régression : empreintes de maillage des sections `(0,0)` et `(1,-3)` de la
  graine `fanal` (compteurs quads/cut/phase/detail/fluff/water inchangés), un cube, deux
  cubes accolés (6 quads fusionnés, aire 10), faces visibles/cachées/translucides aux
  limites de sections `±X` et `+Y`, coins des faces et orientation antihoraire.

## 8. Stabilisation de `world` et `save`

- **Accès aux blocs** : `World::get` lit `Column.blocks` ; toute écriture passe par
  `World::set(x, y, z, s)`, seul endroit qui appelle `noter_diff`, met à jour `modified`,
  `rev`, `touch`, `edits`, `journal` et contrôle les limites `0..H`.
- **Recherche des écritures directes** : aucune écriture externe dans `Column.blocks`
  n'a été trouvée dans le code de production. `game.rs` ne fait que lire `c.world.cols`
  et `c.blocks` ; `Done::Gen` initialise la colonne générée ; `save.rs` remplace la
  colonne au chargement via `World`/`Column`. Les tests d'API (`monde_lecture_ecriture_limites_et_differentiel`)
  vérifient qu'une écriture identique ne crée pas d'entrée, qu'un remplacement ou une
  modification répétée garde une seule entrée, que le retour à la valeur naturelle vide le
  registre et que les écritures hors hauteur sont ignorées.
- **Différentiel P2.1** : `Column.diff: Vec<(u32, State)>` (privé `pub(crate)`) est trié
  par index `y << 10 | z << 5 | x` et porte le bloc naturel ; `diff_entrees()` et
  `diff_octets()` l'exposent. Au chargement d'une colonne sauvegardée, il est reconstruit
  par comparaison à la génération naturelle. Test : sauvegarde de 2 colonnes modifiées,
  rechargement, registre à 2 entrées, retour à 0 après restauration.
- **Sections** : `Sec` (`Uni(u16)` / `Dense(Arc<Vec<u16>>)`), `Secs`, `secs`, `li`,
  `SEC`, `NS` déplacés dans `src/section.rs` ; `world` les réexporte. `save` et `mesh`
  importent `section`. Format des régions inchangé (16×16 colonnes, zlib, en-tête et
  ordre existants) ; écriture atomique (`ecrire_atomique`, `remplacer`) et quarantaine
  `.corrompu` inchangées.
- **Erreurs** : `Store::prendre_erreurs()` reste le canal de remontée ; les tests
  existants de `save.rs` (format strict, quarantaine, colonne retirée, bombe zlib,
  remplacement atomique) restent verts.
- **Journal** : `World.journal` (`Vec<(i32, i32, i32, u16)>`) et `journaliser` restent des
  données neutres (aucun type réseau) ; ils seront conservés dans `fanal-world` et
  consommés par `game`/`reseau` restés dans `fanal`.

## 9. Types, fonctions, réexports et visibilité

| Élément | Avant | Après | Réexport / compatibilité |
|---|---|---|---|
| `Sec`, `Secs`, `secs`, `li`, `SEC`, `NS` | `world` | `section` | `world::…` conservé par `pub use crate::section::{li, secs, Sec, Secs, NS, SEC};` |
| `normale`, `SENS` | `optique` | `geometrie` (`normale`, `DIRECTIONS`) | `optique::normale`, `optique::SENS` par `pub use` |
| `DIRS` | `game` | `geometrie::DIRECTIONS` | `game::DIRS` par `pub use` |
| `turn_state`, `spin`, `esquisse` | `nef` | `coque` | `nef::{turn_state, spin, esquisse}` par `pub use` |
| `loot` | `ruins::loot` (public) | `butin::loot` (public) | **pas de réexport dans `ruins`** : changement d'API assumé, seul appelant `phares.rs` adapté |
| `SKY` | `world` | `world` (inchangé) | — |
| `Column.diff` | `pub(crate)` | inchangé | — |

Nouveaux modules déclarés dans `src/lib.rs` : `butin`, `coque`, `geometrie`, `section`.
Aucune visibilité élargie ; `Column.diff` reste `pub(crate)` ; `Store` et `World` gardent
leurs méthodes publiques. Aucun format de bloc, ordre de sérialisation, nom de champ,
version de sauvegarde ou règle de génération n'est modifié.

## 10. Arborescence cible de `fanal-world`

```text
crates/
├── fanal-protocol/          # existante (P3.1-C1 à C3)
├── fanal-world/             # future crate (P3.1-D)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── blocks.rs        # identifiants, définitions, State ; réexport Snd
│       ├── noise.rs         # bruit, hachage, Rng
│       ├── geometry/
│       │   ├── mod.rs       # geometrie.rs : DIRECTIONS, normale
│       │   ├── coque.rs     # plan de coque (turn_state, spin, esquisse)
│       │   └── mesh.rs      # maillage CPU : Input, MeshOut, DV, build, far_tile
│       ├── column/
│       │   ├── mod.rs       # Column, Stage, SKY, World::get/set, diff P2.1
│       │   └── section.rs   # Sec, Secs, secs, li, SEC, NS
│       ├── generation/
│       │   ├── mod.rs       # Gen, surf, far, Painter, biomes, CS, H, VOL, SEA
│       │   └── structures.rs# ruins : phares, caveaux, autels, épaves, temples
│       ├── regions/
│       │   └── mod.rs       # save.rs : Store, codecs zlib, écriture atomique
│       └── persistence/
│           └── mod.rs       # World::save_all, chargement/relecture du registre
├── fanal-core/              # futur (game, joueur, player, items, survie, nef, butin, phares…)
├── fanal-server/            # éventuel (binaire mince)
└── fanal-render/            # futur éventuel (Renderer, wgpu, shaders, buffers GPU)
```

Le découpage `column/`, `generation/`, `geometry/`, `regions/` est indicatif : les
fichiers actuels peuvent d'abord être déplacés tels quels (`src/world.rs`, `gen.rs`,
`ruins.rs`, `mesh.rs`, `save.rs`, `section.rs`, `geometrie.rs`, `coque.rs`, `blocks.rs`,
`noise.rs`) avec des réexports plats, puis réorganisés.

### 10.1 Dépendances de `fanal-world`

- **Autorisées** : `fanal-protocol` (pour `Snd`), `glam` (`IVec3`, `Vec3`), `bytemuck`,
  `flate2`, `rustc-hash`, `std` (fils, canaux, `Arc`, `Mutex`, `Condvar`, I/O).
- **Interdites** : `game`, `render`, `audio`, `reseau`, `winit`, `wgpu`, `cpal`, `items`,
  `survie`, `nef`, `optique`, `models`, `player`, `phares`, `carnet`, `inv`, `ui`.
- **Types publics** : `World`, `Column`, `Stage`, `Sec`, `Secs`, `secs`, `li`, `SEC`,
  `NS`, `SKY`, `Gen`, `Painter`, `Biome`, `CS`, `H`, `VOL`, `SEA`, `seed_from`,
  `geometrie::{DIRECTIONS, normale}`, `coque::{turn_state, spin, esquisse}`, `mesh::{Input,
  MeshOut, DV, Vol, build, build_small, far_tile, face_corners, DIR, FAR_TILE, FAR_STEP}`,
  `save::{Store, ecrire_atomique, remplacer, root}`, `ruins::{phares, first, foyer, nom,
  bare, place, chantier, temples, epaves, lieux, liste}` (visibilité au moins `pub`).
- **Types privés** : `Column.diff` (`pub(crate)`), `Job`, `Done`, internes de la file
  prioritée, internes de `Store`, caches de `ruins`, champs internes de `Gen`.
- **Réexports temporaires dans `fanal`** : `pub use fanal_world::…` sous les chemins
  existants `fanal::world::*`, `fanal::gen::*`, `fanal::ruins::*`, `fanal::mesh::*`,
  `fanal::save::*`, `fanal::section::*`, `fanal::geometrie::*`, `fanal::coque::*`,
  `fanal::blocks::*`, `fanal::noise::*` (modules enveloppes ou `pub use` à plat).
- **Modules à déplacer en premier** : `geometrie`, `coque`, `blocks`, `noise`, `section`
  (avec `CS`/`H` accessibles), puis `gen` et `ruins` ensemble, `mesh`, `save`, `world`.
- **Modules conservés dans `fanal`** : `butin`, `phares`, `optique`, `nef`, `items`,
  `survie`, `game`, `render`, `reseau`, `audio`, tous les modules client.
- **Points de visibilité** : `blocks::filtre` et `gen::Painter` doivent rester accessibles
  à `world`/`ruins` (public ou `pub(crate)` dans la nouvelle crate) ; `section` dépend de
  `gen::{CS, H}` (déplacer les constantes dans `column` ou garder la dépendance interne) ;
  `mesh` dépend de `gen::{Gen, SEA}` (même crate).
- **Risques de duplication** : ne pas recopier `Snd` (réexport de `fanal-protocol`) ; ne
  pas recopier `Stack`/`Item` dans `fanal-world` (`butin` reste hors crate) ; ne pas
  redéfinir `Sec`/`Column` côté `fanal` (réexport unique) ; ne pas dupliquer `NefS`
  (déjà dans `fanal-protocol`).

## 11. Règle de décision et recommandation P3.1-D

**Verdict B.** Aucun cycle bloquant ne subsiste pour l'ensemble fermé ci-dessus ; mais
l'extraction porte sur dix modules et plus de 6 000 lignes avec des fils d'ouvriers, la
sérialisation zlib et le maillage : elle n'est pas « très limitée » et n'est donc pas
faite dans P3.1-C4. `fanal-world` n'est pas créée.

Ordre recommandé pour P3.1-D :

1. Créer `crates/fanal-world` avec `geometrie`, `coque`, `blocks`, `noise`, `section`
   (et les constantes `CS`, `H`, `VOL`, `SEA` nécessaires) ; réexports depuis `fanal`.
2. Déplacer `gen` **et** `ruins` dans la même crate (`generation` + `structures`) : le
   cycle `gen ↔ ruins` reste interne ; ne rien changer aux tirages.
3. Déplacer `mesh` (déjà sans `optique` ni `world`) puis `save` (déjà sans `world`).
4. Déplacer `world` (fils, file, diff P2.1, journal neutre, `save_all`) et brancher
   `fanal` par réexports ; `game`, `render`, `reseau`, `phares`, `nef` restent dans
   `fanal` et consomment `fanal-world`.
5. Vérifier `cargo tree -p fanal-world -i wgpu`, `-i winit`, `-i cpal`, `-i game`, `-i render`,
   `-i items`, `-i nef`, `-i optique` (code 101 attendu), les tests `tests/monde_p31c4.rs`,
   `tests/sauvegarde_p31c4.rs`, `tests/sauvegarde_p31c3.rs`, `tests/serveur_dedie.rs`,
   `tests/protocole.rs`, le banc `--bench` et `tests/bench_monde.rs`.
6. Ensuite seulement : P3.1-E `fanal-core` (extraire `entree_simulation`, `items`, `butin`,
   `player`, `survie`, `game` sans `frame`/`camera`/`carnet`/`render`), puis P3.1-F
   `fanal-render` et serveur sans caisses graphiques.

## 12. Validations et mesures du lot

- Validations §12 : `cargo fmt --all -- --check` (0), `cargo check --workspace --locked
  --all-targets` (0), idem `--features robot` (0), `cargo clippy --workspace --locked
  --all-targets -- -D warnings` (0), idem `--features robot` (0), `cargo test --workspace
  --locked` (0 : **185 tests actifs réussis, 0 échec, 5 ignorés**), `cargo build --release
  --locked --bins` (0), `cargo build --release --locked --features robot` (0).
- Tests ciblés : `fanal-protocol` 53, `tests/protocole.rs` 6, `tests/serveur_dedie.rs` 4,
  `tests/sauvegarde_p31c3.rs` 1 + 2 ignorés, `fanal-launcher` 23, `tests/monde_p31c4.rs` 11,
  `tests/bench_monde.rs` 1 ignoré (exécuté à la main en release), `fanal --bench` code 0.
- Sauvegarde de référence P3.1-C4 : monde avec blocs modifiés (8 blocs, 4 colonnes,
  coordonnées positives et négatives), coffre, fourneau, foyer de phare, plusieurs régions
  (`r.-1.0.fnl`, `r.0.-1.fnl`, `r.0.0.fnl`) ; créé avant modification, copie intacte.
  Empreintes initiales : `monde.json`
  `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`, `r.-1.0.fnl`
  `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c`, `r.0.-1.fnl`
  `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925`, `r.0.0.fnl`
  `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d`. Après le lot :
  relecture de la copie, vérification, sauvegarde, seconde relecture : code 0 et
  **empreintes identiques** ; original inchangé (`sha256sum -c` OK). Limite : une seule
  sauvegarde récente, pas toutes les anciennes versions.
- Mesures avant/après : voir le rapport de lot et `docs/PERFORMANCES-MULTIJOUEUR.md`
  (ajout P3.1-C4). La VM est bruitée ; aucun gain n'est revendiqué. Les compteurs de
  sortie (maillages, colonnes, butin) et les tailles JSON sont identiques.
- Non testé : client graphique fenêtré (pas de GPU, ni Vulkan, ni `DISPLAY`), Windows,
  UPnP réel, vrai réseau multi-machines, GitHub Actions réelle.

## 13. Suite P3.1-D (réalisée)

La crate `crates/fanal-world` est créée et les dix modules sont extraits (D1 `blocks`,
`noise`, `geometrie`, `coque` ; D2 `gen`, `ruins`, `section` ; D3 `mesh` ; D4 `save` ;
D5 `world`). `fanal` les réexporte aux anciens chemins ; `Column::modifications()` est le
seul ajout d'API publique ; le cycle `gen ↔ ruins` reste interne à la crate. Résultat :
187 tests actifs réussis, 0 échec, 5 ignorés ; références P3.1-C3 et P3.1-C4 compatibles ;
protocole v2, génération, maillage et sauvegardes inchangés. Détail complet, dépendances,
mesures et limites : [EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md).
