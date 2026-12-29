# Dépendances du moteur FANAL et préparation des crates (mise à jour P3.1-C4)

Ce document décrit l'état **réel** du code après les lots P3, P3.1-A, P3.1-B1, P3.1-C1,
P3.1-C2, P3.1-C3 et P3.1-C4, puis propose un ordre d'extraction pour les futures crates.
Le détail de l'audit du monde et de la préparation de `fanal-world` est dans
[PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md). Les faits
observés (sections 1 à 5 et 8 à 10) sont séparés des propositions (section 6, dont le
point 1 est réalisé en P3.1-C1 à C3).

Méthode : lecture des `use`, recherche des chemins `crate::<module>` dans le code de
production (sections `#[cfg(test)]` exclues), lecture des appels réels. Depuis P3.1-C1, le
workspace Cargo contient le paquet racine `fanal` (deux binaires `fanal` et `fanal-server`,
une bibliothèque `src/lib.rs`, fonctionnalité `robot` vide), `launcher` (`fanal-launcher`)
et `crates/fanal-protocol` (noyau réseau autonome : constantes, blocs, objets, sons, entrées,
panneaux, entités, conteneurs, états, messages, instantanés, trames ; dépendance de chemin
de `fanal`).

## 1. Vue d'ensemble

- **Paquet principal** : `wgpu 24`, `winit 0.30`, `cpal 0.15`, `glam`, `bytemuck`, `png`,
  `pollster`, `serde`, `serde_json`, `flate2`, `rustc-hash` sont des dépendances de
  `fanal`, plus `fanal-protocol` (chemin). `cargo tree -p fanal -i winit` (idem `wgpu`,
  `cpal`) donne toujours `winit v0.30.13 └── fanal v1.6.0` : ces caisses restent liées.
- **`fanal-protocol` (P3.1-C1 à C3)** : crate `crates/fanal-protocol`, dépendances `serde`
  (derive) et `serde_json` uniquement (versions verrouillées `1.0.230` et `1.0.157`). Elle
  contient `VERSION_PROTOCOLE = 2`, `PORT_DEFAUT`, `MAX_JOUEURS`, `BlocReseau`, `Stack`,
  `Furnace`, `Snd`, `Sfx`, `NefS`, `EntreeJoueur` (avec `effacer_impulsions`, `tenue`,
  `fusionner`), `EntreeUdp`, `PanneauReseau`, `MobReseau`, `NefReseau`, `BarqueReseau`,
  `LeviReseau`, `DardReseau`, `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`,
  `EtatJoueur`, `EtatReseau`, `MessageInvite`, `InstantaneIgnore`, `classer_instantane`,
  `instantane_plus_recent`, `trame`, `extraire_trame`. Aucun lien avec `fanal`, ni winit,
  ni wgpu, ni cpal, ni glam, ni sockets. Conversions et validations restent dans `fanal`
  (`reseau.rs`, `items.rs`, `survie.rs`).
- **`main.rs` et `src/bin/fanal_server.rs`** n'importent aucune caisse externe : le
  premier appelle `fanal::lancer()`, le second `fanal::serveur::executer(&args)`.
- **Modules sans aucun type winit** : `game`, `nef`, `barque`, `mobs`, `session`,
  `serveur`, `entree_simulation`, `reseau`, `upnp`, `stats`, `world`, `save`, `blocks`,
  `gen`, `noise`, `items`, `joueur`, `player`, `survie`, `gobe`, `leviathan`, `hameaux`,
  `ruins`, `meteo`, `celeste`, `phares`, `optique`, `chant`, `retour`, `equerre`,
  `truelle`, `album`, `env`, `mesh`, `sculpt`.
- **Modules client qui importent winit** (touches, fenêtre, menus ou robot) :
  `app`, `carnet`, `input`, `inv`, `lancement`, `touches`, `tools` et `tests` (robot).
  `credits.rs` cite « winit », « wgpu » et « cpal » dans des chaînes affichées, sans les
  importer. `main.rs`, `reseau.rs`, `session.rs`, `serveur.rs` et `lib.rs` ne citent
  « winit » que dans des commentaires.
- **Modules qui importent wgpu** : `render.rs` (et `lancement.rs`). **Qui importent
  cpal** : `audio.rs`. `serveur.rs` ne les importe pas, mais appelle `render`,
  `audio` et `lancement` pour lire les compteurs d'initialisation du bilan.
- **Réseau** : `std::net` + `serde_json` uniquement ; `reseau.rs` n'importe ni winit, ni
  wgpu, ni cpal.
- **Sauvegarde** : `save.rs` (`flate2`) écrit les régions ; `monde.json` est sérialisé par
  `serde_json` dans `game.rs` et `serveur.rs`/`session.rs`. Aucun format n'a changé.

## 2. Inventaire des modules (code de production)

Classification : **C** = indispensable au client, **G** = gameplay à abstraire ou
déplacer, **R** = rendu, **A** = audio, **N** = réseau, **S** = simulation, **W** =
monde/sauvegarde, **D** = dépendance indirecte, **I** = inutilisée ou à vérifier.

| Module | Dépendances internes (production) | Caisses externes | Rôle | Classe / action proposée |
|---|---|---|---|---|
| `blocks` | `fanal-protocol` | aucune | identifiants et définitions de blocs ; réexporte `Snd` | W / feuille de `fanal-world` |
| `noise` | aucune | aucune | bruit et hachage | W / feuille de `fanal-world` |
| `geometrie` (C4) | aucune | `glam` | `DIRECTIONS`, `normale` (miroir) | W / `fanal-world` ou partagé avec `fanal-core` |
| `coque` (C4) | `blocks` | `glam`, `rustc_hash` | plan de néf : `turn_state`, `spin`, `esquisse` | W / `fanal-world` (géométrie/structures) |
| `gen` | `blocks`, `noise`, `ruins` | aucune | génération des colonnes, biomes | W / `fanal-world` ; cycle `gen` ↔ `ruins` interne à la crate (classe 5) |
| `ruins` | `blocks`, `gen`, `noise` (+ chemins `coque`, `geometrie`) | aucune | phares, caveaux, autels, épaves, temples | W / `fanal-world` (structures) ; `loot` sorti vers `butin` |
| `butin` (C4) | `blocks`, `items`, `noise` | aucune | `loot` des coffres anciens | G / reste dans `fanal` (règles de jeu) |
| `world` | `blocks`, `gen`, `mesh`, `save`, `section` | `rustc_hash` | colonnes, lumière, chargement, journal, diff | W / `fanal-world` |
| `section` (C4) | `gen` | aucune | `Sec`, `Secs`, `secs`, `li`, `SEC`, `NS` | W / `fanal-world` (colonnes) |
| `mesh` | `blocks`, `gen`, `noise`, `section`, `geometrie` | `bytemuck`, `glam` | maillages CPU (sections, objets lointains) | W / aucun wgpu, aucun lien vers `optique` ou `world` |
| `save` | `section` | `bytemuck`, `flate2` | `Store`, régions zlib, écriture atomique | W / `fanal-world` |
| `textures` | `blocks`, `noise` | aucune | pixels d'atlas générés | C / `fanal-client` (aucun type GPU) |
| `env` | `noise`, `render::Sky` | `glam` | heure, météo, constantes d'ambiance | S / `Sky` à sortir de `render` |
| `items` | `blocks`, `fanal-protocol` | aucune | objets, recettes, noms ; réexporte `Stack` ; `fits` et `assainir_pile` restent ici | G / `fanal-core` (dépend de `blocks`) |
| `player` | `blocks`, `world` | `glam` | physique, collisions, raycast | S / `fanal-core` (dépend de `world`) |
| `stats` | aucune | aucune | `StatsSim`, `StatsReseau`, `InstantaneIgnore` | D / partagé simulation + protocole |
| `entree_simulation` | aucune | aucune | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` | G / `fanal-core` (feuille sans dépendance) |
| `touches` | `entree_simulation` | `serde`, `winit` | touches réassignables, libellés, traduction clavier | C / `fanal-client` |
| `input` | `entree_simulation` | `winit` | `Input` client et `Input::commandes()` | C / `fanal-client` |
| `game` | `barque`, `blocks`, `carnet`, `celeste`, `entree_simulation`, `env`, `gen`, `gobe`, `items`, `joueur`, `leviathan`, `meteo`, `mobs`, `models`, `nef`, `noise`, `optique`, `player`, `render`, `reseau`, `ruins`, `save`, `sculpt`, `stats`, `survie`, `world` | `glam`, `rustc_hash`, `serde`, `serde_json` | règles, interactions, `camera()`/`frame()`, adaptation réseau | S / à scinder : `frame`/`camera` → client, adaptation réseau → couche réseau |
| `joueur` | `blocks`, `chant`, `game`, `items`, `optique`, `player`, `retour`, `survie`, `truelle` | `glam` | état d'un joueur, sac, équipement | S / `fanal-core` |
| `survie` | `blocks`, `env`, `game`, `gen`, `items`, `noise`, `player`, `fanal-protocol` | `glam`, `serde` | faim, dégâts, `COOK`, `Open`, `furnaces_step` ; réexporte `Sfx`, `Furnace` | S / `fanal-core` |
| `mobs` | `audio`, `blocks`, `entree_simulation`, `env`, `game`, `gen`, `gobe`, `items`, `models`, `noise`, `player`, `render`, `reseau`, `sculpt`, `survie` | `glam` | créatures, combat, animation | S / dépend de `audio::Mood`, `render::EInst`, `models`, `reseau` |
| `nef` | `blocks`, `carnet`, `entree_simulation`, `game`, `gen`, `items`, `joueur`, `mesh`, `models`, `player`, `render`, `reseau`, `sculpt`, `survie`, `fanal-protocol` | `glam`, `rustc_hash` | néfs (physique, `load`/`store`), réexporte `NefS` et `coque::{esquisse, spin, turn_state}` | S / dépend de `carnet`, `render`, `models`, `reseau::RoleJeu` |
| `barque` | `blocks`, `carnet`, `entree_simulation`, `game`, `items`, `player`, `render`, `reseau`, `sculpt`, `survie` | `glam` | barques, rame | S / `render::EInst`, `carnet` |
| `gobe` | `blocks`, `game`, `items`, `mobs`, `player`, `survie` | `glam` | gobe-lueur | S / `fanal-core` |
| `leviathan` | `blocks`, `carnet`, `env`, `game`, `gen`, `items`, `mobs`, `player`, `render`, `reseau`, `sculpt`, `survie` | `glam` | Léviathan, lumières, dards | S / `carnet`, `render::EInst`, `reseau` |
| `hameaux` | `blocks`, `env`, `game`, `gen`, `inv`, `items`, `mobs`, `noise`, `player`, `ruins`, `survie`, `ui` | `glam` | progression des hameaux, troc | S / dépend de `ui` (constantes d'affichage) |
| `meteo` | `blocks`, `env`, `game`, `gen`, `mobs`, `models`, `noise`, `render`, `survie` | `glam` | ciel, pluie, neige | S / `models`, `render` |
| `celeste` | `blocks`, `env`, `game`, `mobs`, `models`, `render`, `ruins`, `survie` | `glam` | lanternes célestes | S / `models`, `render::EV` |
| `phares` | `butin`, `blocks`, `carnet`, `env`, `game`, `items`, `mobs`, `render`, `ruins`, `sculpt`, `survie` | `glam` | phares, conseils ; appelle `butin::loot` | S / `carnet`, `render::EInst` |
| `optique` | `blocks`, `env`, `game`, `mobs`, `models`, `noise`, `player`, `render`, `survie` | `glam`, `rustc_hash` | appareils d'optique | S / `render::EV` ; réexporte `geometrie::{normale, SENS}` |
| `chant` | `blocks`, `carnet`, `game`, `mobs`, `models`, `render`, `save`, `survie` | `glam`, `rustc_hash` | carillons et mélodies | S / `carnet`, `render::EV`, `save` |
| `retour` | `blocks`, `equerre`, `game`, `items`, `survie` | `glam` | annulation de pose | S / dépend de `equerre` |
| `equerre` | `blocks`, `carnet`, `game`, `items`, `models`, `nef`, `render` | `glam` | outil équerre | S / `carnet`, `models`, `render::EV`, `nef` |
| `truelle` | `blocks`, `game`, `gen`, `items`, `models`, `player`, `render`, `survie` | `glam` | outil truelle | S / `models`, `render::EV` |
| `album` | `blocks`, `game`, `items`, `player`, `save`, `survie` | `glam` | photos encadrées | S / `fanal-core` (le mot « png » n'est qu'une extension testée) |
| `sculpt` | `mesh`, `models`, `noise`, `render` | `glam` | formes sculptées, géométrie | S+R / dépend de `render` ; candidat client |
| `carnet` | `album`, `blocks`, `chant`, `env`, `font`, `game`, `gen`, `gobe`, `input`, `inv`, `items`, `render`, `ruins`, `survie`, `ui` | `winit` | carnet, carte, album, UI associée | C / `render::Renderer`, `ui`, `input` ; logique de jeu mêlée |
| `inv` | `app`, `blocks`, `game`, `input`, `items`, `ruins`, `survie`, `touches`, `ui` | `glam`, `rustc_hash`, `winit` | écran sac et fabrication | C / `fanal-client` |
| `upnp` | aucune | aucune | ouverture de port UPnP | N / à garder hors du cœur ; avec le transport |
| `reseau` | `entree_simulation`, `game::Meta`, `items::assainir_pile`, `survie::Open`, `stats`, `upnp`, `fanal-protocol` | `glam`, `serde`, `serde_json` | `MessageHote`, `Bonjour`, `RoleJeu`, validation (`assainir_conteneur`, `assainir_entree`), fonctions libres de conversion, transport TCP/UDP, hôte/invité, découverte ; réexporte les types réseau de `fanal-protocol` | N / à scinder : `MessageHote`/`Meta`, transport, adaptation |
| `session` | `entree_simulation`, `game`, `nef`, `reseau` | `serde_json` | orchestration de l'hôte (`SessionHote`) | N / sans dépendance client |
| `app` | `audio`, `blocks`, `carnet`, `carte`, `chargement`, `credits`, `env`, `font`, `game`, `gen`, `input`, `inv`, `items`, `leviathan`, `models`, `player`, `render`, `reseau`, `ruins`, `save`, `sculpt`, `session`, `survie`, `textures`, `touches`, `ui` | `glam`, `serde`, `serde_json`, `winit` | menus, réglages, écrans, `App::tick` | C / `fanal-client` |
| `render` | `blocks`, `gen`, `mesh`, `textures`, `world` | `bytemuck`, `glam`, `png`, `pollster`, `rustc_hash`, `wgpu` | `Renderer` wgpu, `Frame`, `Camera`, `EInst`, `EV`, `Sky`, `UV` | R / `fanal-render` (client) |
| `audio` | `blocks`, `chant`, `mobs`, `noise`, `survie` | `cpal`, `glam`, `rustc_hash` | sortie audio, `Mood` | A / `fanal-client` ; cycle avec `mobs` (`Mood`) |
| `ui` | `font`, `render` | aucune | primitives d'interface, `ATLAS` | C / `fanal-client` ; utilisé par `carnet`, `inv`, `hameaux` |
| `font` | aucune | aucune | police bitmap | C / `fanal-client` |
| `models` | `blocks`, `mesh`, `render`, `textures` | `glam` | modèles de créatures et d'objets, `EV` | C / partagé avec la simulation ; à séparer des données de rendu |
| `carte` | `env`, `game`, `gen`, `ui` | aucune | carte du monde | C / `fanal-client` |
| `chargement` | `app`, `ui` | aucune | écran de chargement | C / `fanal-client` |
| `credits` | aucune | aucune (chaînes : Rust, wgpu, winit, cpal, serde, flate2, png) | écran de crédits | C / `fanal-client` |
| `lancement` | `app`, `game`, `input`, `items`, `render`, `save`, `tools` (robot), `touches` | `png`, `wgpu`, `winit` | boucle winit, fenêtre, GPU | C / `fanal-client` |
| `tools` | `app`, `audio`, `barque`, `bench`, `blocks`, `carnet`, `chargement`, `env`, `game`, `gen`, `hameaux`, `input`, `items`, `leviathan`, `mobs`, `render`, `ruins`, `survie`, `tests`, `ui` | `glam`, `winit` | outils `robot` (captures, scénarios) | I (outils) / `robot` uniquement |
| `bench` | `blocks`, `entree_simulation`, `game`, `gen`, `items`, `mobs`, `player`, `reseau`, `stats`, `survie` | `glam`, `serde_json` (`png` n'est qu'un nom de fichier dans une chaîne) | bancs P2 sans GPU | I (outils) / `robot` |
| `tests` | robot (tous les modules client et jeu) | `glam`, `winit` | scénarios `robot` | I (tests) / `robot` |
| `lib` | déclare les modules, réexporte `lancer` | aucune | bibliothèque commune | — |
| `main` | appelle `fanal::lancer()` | aucune | binaire client | — |
| `bin/fanal_server` | appelle `fanal::serveur::executer` | aucune | binaire serveur | — |

Notes de lecture :

- `game.rs` contient encore `camera()`, `frame()`, `drop_geo()` et `hand()` qui prennent
  `Renderer`/`Camera`/`Frame` et produisent `EInst`/`EV` : la simulation et la
  construction de l'image partagent le même fichier.
- `game.rs` contient aussi l'adaptation réseau (`update_invite`, `etat_reseau`,
  `appliquer_etat`, `appliquer_etat_local`, `recevoir_bloc`), qui utilise les types de
  `reseau.rs` ; `reseau.rs` importe en retour `game::Meta` : cycle `game` ↔ `reseau`.
- `reseau.rs` contient encore, dans un même fichier : `MessageHote`, `Bonjour`, `RoleJeu`,
  `assainir_conteneur`, `assainir_entree`, les fonctions libres de conversion
  (`entree_depuis_commandes`, `entree_vers_commandes`, `panneau_depuis_open`,
  `panneau_vers_open`), la découverte, le transport (`Hote`, `Invite`, fils TCP/UDP) et
  importe `game::Meta`. Depuis P3.1-C3, `Stack`, `Furnace`, `Snd`, `Sfx`, `NefS`,
  `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`, `EtatJoueur`, `EtatReseau` et
  `MessageInvite` vivent dans `fanal-protocol` et sont réexportés par `items`, `survie`,
  `blocks`, `nef` et `reseau` ; `reseau.rs` n'importe plus `nef`.
- `serveur.rs` importe `audio`, `render` et `lancement` uniquement pour lire
  `audio::sorties_ouvertes()`, `render::instances_creees()`,
  `render::moteurs_crees()` et `lancement::fenetres_creees()` dans le bilan.
- `mesh.rs` n'importe ni `wgpu`, ni `winit`, ni `cpal`. Depuis P3.1-C4, il utilise
  `bytemuck`, `glam`, `section::{li, Sec}`, `blocks`, `gen`, `noise` et
  `geometrie::normale` : il n'importe plus `world` ni `optique`.
- `touches.rs` est la seule couche qui connaît les `KeyCode` pour la configuration
  clavier ; `input.rs` les connaît pour `Input::commandes()`. `game`, `nef`, `mobs` et
  `barque` n'importent plus winit depuis P3.1-B1.

## 3. Dépendances graphiques et audio restantes

| Caisse | Modules qui l'utilisent réellement | Effet sur le serveur dédié |
|---|---|---|
| `winit` | `app` (`KeyCode` menus), `carnet` (`KeyCode`), `input` (`Input`), `inv` (`KeyCode`), `lancement` (boucle, fenêtre), `touches` (`KeyCode`, `Key`, `NamedKey`), `tools` et `tests` (`robot`) | compilée et liée via la bibliothèque ; jamais initialisée (`fenêtre 0 boucle(s)`) |
| `wgpu` | `render`, `lancement` | compilée et liée (`nm` : symboles `wgpu::`) ; jamais initialisée (`Renderer 0 instance(s)`) |
| `cpal` | `audio` | compilée et liée ; jamais initialisée (`audio 0 sortie(s)`) |
| `png` | `render`, `lancement`, `tools` (captures) | compilée ; aucune capture côté serveur |
| `bytemuck`, `pollster`, `rustc_hash` | `render`, `mesh`, `save`, `world`, `audio`, etc. | sans effet graphique |

`cargo tree -p fanal -i winit` (idem `wgpu`, `cpal`) montre toujours la dépendance
directe du paquet `fanal`. Les deux binaires partagent la même bibliothèque : tant que
les modules client restent dans `fanal`, `fanal-server` ne peut pas s'en séparer.

## 4. Graphe des dépendances de production

Le graphe montre les arêtes principales (le tableau de la section 2 donne la liste
complète). Les cycles entre modules d'un même futur groupe (par exemple `game` ↔ `mobs`
par les blocs `impl Game`) ne gênent pas une crate unique, mais bloquent une séparation
en crates distinctes. Les sous-sections 4.1 et 4.2 isolent le changement de P3.1-C2.

```mermaid
flowchart TD
    subgraph Client
        APP[app] --> RENDER[render]
        APP --> UI[ui]
        APP --> CARNET[carnet]
        APP --> INPUT[input]
        APP --> TOUCHES[touches]
        APP --> SESSION[session]
        APP --> GAME[game]
        APP --> RESEAU[reseau]
        LANC[lancement] --> APP
        LANC --> RENDER
        LANC --> INPUT
        LANC --> TOUCHES
        INPUT --> ENTREE[entree_simulation]
        TOUCHES --> ENTREE
        RENDER --> WORLD[world]
        RENDER --> MESH[mesh]
        RENDER --> TEXTURES[textures]
        UI --> RENDER
        CARNET --> RENDER
        CARNET --> UI
        CARNET --> GAME
        CARNET --> TOUCHES
        CARNET --> INPUT
        INV[inv] --> APP
        INV --> GAME
        INV --> INPUT
        INV --> TOUCHES
        INV --> UI
        SESSION --> GAME
        SESSION --> RESEAU
        SESSION --> ENTREE
        SESSION --> NEF[nef]
    end
    subgraph Simulation
        GAME --> WORLD
        GAME --> REPRESENT[représentation<br/>render, models, carnet, sculpt]
        GAME --> RESEAU
        GAME --> PROTO
        ITEMS[items] --> PROTO
        GAME --> MOBS[mobs]
        GAME --> NEF
        GAME --> BARQUE[barque]
        GAME --> SURVIE[survie]
        GAME --> ENV[env]
        GAME --> OPTIQUE[optique]
        GAME --> STATS[stats]
        GAME --> ENTREE
        MOBS --> AUDIO[audio]
        MOBS --> REPRESENT
        MOBS --> RESEAU
        NEF --> RESEAU
        NEF --> PROTO
        NEF --> REPRESENT
        BARQUE --> REPRESENT
        SURVIE --> GAME
        SURVIE --> PROTO
        SURVIE --> ENV
        ENV --> RENDER
        HAMEAUX[hameaux] --> GAME
        HAMEAUX --> UI
        OPTIQUE --> REPRESENT
        CHANT[chant] --> CARNET
        CHANT --> REPRESENT
        LEVI[leviathan] --> GAME
        LEVI --> REPRESENT
        LEVI --> RESEAU
    end
    subgraph Monde
        BLOCKS[blocks] --> PROTO
        WORLD --> MESH
        WORLD --> SAVE[save]
        WORLD --> GEN[gen]
        MESH --> WORLD
        MESH --> OPTIQUE
        SAVE --> WORLD
        GEN --> RUINS[ruins]
        RUINS --> GEN
        RUINS --> GAME
        MESH --> BYTEMUCK[(bytemuck)]
        RENDER --> WGPU[(wgpu)]
        AUDIO --> CPAL[(cpal)]
        INPUT --> WINIT[(winit)]
        TOUCHES --> WINIT
        APP --> WINIT
        CARNET --> WINIT
        INV --> WINIT
    end
    subgraph Réseau
        RESEAU --> GAME
        RESEAU --> SURVIE
        RESEAU --> STATS
        RESEAU --> UPNP[upnp]
        RESEAU --> ENTREE
        RESEAU --> PROTO[fanal-protocol<br/>noyau réseau : constantes, blocs,<br/>objets, sons, entrées, panneaux,<br/>entités, conteneurs, états, messages,<br/>instantanés, trames]
        PROTO --> SERDE2[(serde, serde_json)]
        STATS --> PROTO
        SERVEUR[serveur] --> SESSION
        SERVEUR --> RENDER
        SERVEUR --> AUDIO
        SERVEUR --> LANC
    end
    AUDIO --> MOBS
```

### 4.1 Avant P3.1-C2 (types primitifs et conversions dans `reseau.rs`)

```mermaid
flowchart TD
    subgraph Avant[Avant P3.1-C2]
        G1[game, app, bench, session] --> R1[reseau.rs<br/>EntreeJoueur, EntreeUdp, PanneauReseau,<br/>MobReseau, NefReseau, BarqueReseau,<br/>LeviReseau, DardReseau<br/>conversions depuis/vers<br/>validation et transport]
        R1 --> P1[fanal-protocol C1<br/>constantes, BlocReseau,<br/>instantanés, trames]
        R1 --> E1[entree_simulation::EntreeSimulation]
        R1 --> S1[survie::Open, glam::IVec3]
        R1 --> M1[game::Meta, items::Stack,<br/>nef::NefS, survie::Sfx/Furnace,<br/>stats, upnp]
        P1 --> SERDE1[(serde, serde_json)]
    end
```

### 4.2 Après P3.1-C2 (types primitifs dans `fanal-protocol`)

```mermaid
flowchart TD
    subgraph Apres[Après P3.1-C2]
        G2[game, app, bench, session] --> R2[reseau.rs<br/>messages complexes restants,<br/>assainissement, transport,<br/>4 fonctions libres de conversion]
        G2 --> P2[fanal-protocol C1+C2<br/>constantes, BlocReseau, EntreeJoueur,<br/>EntreeUdp, PanneauReseau,<br/>MobReseau, NefReseau, BarqueReseau,<br/>LeviReseau, DardReseau,<br/>instantanés, trames]
        R2 --> P2
        R2 --> E2[entree_simulation::EntreeSimulation]
        R2 --> S2[survie::Open, glam::IVec3]
        R2 --> M2[game::Meta, items::Stack,<br/>nef::NefS, survie::Sfx/Furnace,<br/>stats, upnp]
        P2 --> SERDE2[(serde, serde_json)]
        P2 -. aucun lien .-> X2[fanal, glam, winit, wgpu, cpal,<br/>sockets, UPnP, simulation]
    end
```

### 4.3 Avant P3.1-C3 (types et messages dans `fanal`)

```mermaid
flowchart TD
    subgraph Avant[Avant P3.1-C3]
        G3[game, app, bench, session] --> R3[reseau.rs<br/>ConteneurReseau, EtatLocalInvite, DropReseau,<br/>EtatJoueur, EtatReseau, MessageInvite,<br/>MessageHote, Bonjour, RoleJeu, assainir()]
        G3 --> T3[items::Stack + fits<br/>survie::Furnace, Sfx, COOK, Open<br/>blocks::Snd<br/>nef::NefS + Nef]
        R3 --> P3[fanal-protocol C1+C2<br/>constantes, BlocReseau, entrées,<br/>panneaux, entités, instantanés, trames]
        R3 --> T3
        R3 --> M3[game::Meta, glam::IVec3,<br/>entree_simulation, stats, upnp]
        G3 --> P3
        P3 --> SERDE3[(serde, serde_json)]
    end
```

### 4.4 Après P3.1-C3 (objets et messages dans `fanal-protocol`)

```mermaid
flowchart TD
    subgraph Apres[Après P3.1-C3]
        G4[game, app, bench, session] --> R4[reseau.rs<br/>MessageHote, Bonjour, RoleJeu,<br/>assainir_conteneur, assainir_entree,<br/>conversions libres, transport]
        G4 --> P4[fanal-protocol C1+C2+C3<br/>constantes, BlocReseau, Stack, Furnace,<br/>Snd, Sfx, NefS, entrées, panneaux,<br/>entités, conteneurs, états, MessageInvite,<br/>instantanés, trames]
        R4 --> P4
        R4 --> M4[game::Meta, items::assainir_pile,<br/>survie::Open et COOK, stats, upnp]
        R4 --> E4[entree_simulation, survie::Open,<br/>glam::IVec3]
        G4 --> P4
        I4[items] --> P4
        S4[survie] --> P4
        B4[blocks] --> P4
        N4[nef] --> P4
        N4 --> R4
        P4 --> SERDE4[(serde, serde_json)]
        P4 -. aucun lien .-> X4[fanal, glam, winit, wgpu, cpal,<br/>sockets, UPnP, simulation, audio]
    end
```

### 4.5 Après P3.1-C4 (périmètre monde sans cycle de rendu)

```mermaid
flowchart TD
    subgraph FW5[fanal-world cible, non créée]
        B5[blocks] --> P5[(fanal-protocol : Snd)]
        G5[gen] --> B5
        G5 --> N5[noise]
        G5 --> R5[ruins]
        R5 --> G5
        R5 --> B5
        R5 --> N5
        R5 --> C5[coque]
        R5 --> GEO5[geometrie]
        C5 --> B5
        S5[section] --> G5
        M5[mesh] --> S5
        M5 --> GEO5
        M5 --> G5
        M5 --> B5
        M5 --> N5
        SV5[save] --> S5
        W5[world] --> M5
        W5 --> SV5
        W5 --> G5
        W5 --> B5
        W5 --> S5
    end
    subgraph REST5[fanal]
        PH5[phares] --> BU5[butin] --> IT5[items]
        PH5 --> W5
        NE5[nef] --> C5
        OP5[optique] --> GEO5
        RE5[render] --> M5
        RE5 --> W5
    end
    FW5 -. aucune arête sortante vers game, render, audio, reseau,<br/>items, survie, nef, optique, models, player, wgpu, winit, cpal .-> X5[interdits]
```

## 5. Cycles réels identifiés

1. **`game` ↔ `reseau`** : `reseau.rs` importe encore `game::Meta`, `items`
   (`assainir_pile`), `survie` (`Open`, `COOK`), `stats` et `upnp` ; `game.rs` importe
   les messages réexportés par `reseau.rs`, `RoleJeu`, et appelle
   `reseau::assainir_conteneur`. Depuis P3.1-C3, les données et messages réseau
   (`Stack`, `Furnace`, `Snd`, `Sfx`, `NefS`, `ConteneurReseau`, `EtatLocalInvite`,
   `DropReseau`, `EtatJoueur`, `EtatReseau`, `MessageInvite`) vivent dans
   `fanal-protocol` : ils ne créent aucune arête vers `reseau`, `game` ou `nef`.
   `reseau.rs` n'importe plus `nef` (`NefS` vient du protocole) : le cycle
   `reseau` ↔ `nef` est supprimé. Le cycle `game` ↔ `reseau` reste pour `Meta`,
   `assainir_conteneur`, `RoleJeu`, le transport et les conversions
   (`EntreeSimulation`, `Open`, `glam::IVec3`).
2. **`game` ↔ modules de gameplay** (`mobs`, `nef`, `barque`, `survie`, `joueur`,
   `chant`, `phares`, `leviathan`, `ruins`, `gobe`, `equerre`, `retour`, `truelle`,
   `meteo`, `celeste`, `optique`, `carnet`) : chaque module ajoute des `impl Game` et
   `game.rs` appelle leurs types. Sans problème dans une crate unique, à garder dans
   `fanal-core` ensemble.
3. **`game` ↔ `carnet`** : `carnet` est à la fois logique de jeu (livre, carte, album) et
   interface (`Renderer`, `ui`, `input`) ; `game.rs` appelle `carnet`, `carnet` appelle
   `game`. À scinder lors de l'extraction client.
4. **`world` ↔ `mesh`** : **supprimé en P3.1-C4** (classe 3 → résolu). `mesh.rs`
   importe `section::{li, Sec}` et non plus `world` ; il reste une arête simple
   `world → mesh::MeshOut` (et `mesh::build`, `mesh::far_tile` dans les ouvriers).
5. **`world` ↔ `save`** : **supprimé en P3.1-C4** (classe 3 → résolu). `save.rs`
   importe `section::{Sec, Secs, NS, SEC}` et non plus `world` ; il reste une arête
   simple `world → save::Store`.
6. **`gen` ↔ `ruins`** : reste après P3.1-C4 (classe 5, non bloquant). `gen.rs`
   appelle `crate::ruins::{place, bare}` et `ruins.rs` importe `gen::{Gen, Painter,
   CS, SEA}` ; `ruins` n'importe plus `game`, `nef`, `items` ni `mobs` (`coque`,
   `geometrie`, `butin`). Les deux modules vont dans la même crate `fanal-world`.
7. **`mesh` → `optique`** : **supprimé en P3.1-C4** (classe 2 → résolu). `mesh.rs`
   appelle `geometrie::normale` ; `optique` réexporte `geometrie::{normale, SENS}` et
   `mesh` n'importe plus `optique` ni `render`.
8. **`audio` ↔ `mobs`** : `audio.rs` utilise `mobs::*` (sons des créatures) ; `mobs.rs`
   appelle `audio::Mood`. À casser en sortant `Mood` et les types de sons dans une couche
   neutre.
9. **Simulation → présentation** : `game`, `mobs`, `nef`, `barque`, `leviathan`,
   `phares`, `meteo`, `optique`, `celeste`, `chant`, `truelle`, `equerre`, `model`,
   `sculpt` et `carnet` référencent `render::{EInst, EV, Sky, Camera, Frame, Renderer}`,
   `models` ou `ui` ; `hameaux` importe `ui::*`. Ces dépendances sont l'obstacle
   principal à `fanal-core` sans rendu.
10. **`serveur` → client** : `serveur.rs` importe `render`, `audio`, `lancement` pour
    les compteurs du bilan. Aucun cycle, mais un binaire serveur ne peut pas s'en
    passer tant que les compteurs ne sont pas neutres.
11. **Pas de cycle** : `stats` est autonome (réseau et simulation l'utilisent) ;
    `entree_simulation` est une feuille ; `session` n'importe aucun module client ;
    `upnp` est autonome ; `nef` → `reseau::RoleJeu` est une arête simple (depuis
    P3.1-C3, `reseau` n'importe plus `nef` : `NefS` vient de `fanal-protocol`).

## 6. Proposition de futures crates (P3.1-C1/C2 réalisées pour le noyau protocole)

Ordre recommandé, du plus bas au plus haut (mise à jour P3.1-C4 : l'étape 1 est réalisée
et l'étape 2 est préparée ; la crate n'est pas encore créée, voir §6.3 et §11) :

1. **`fanal-protocol`** (P3.1-C1 à C3, fait) : constantes, blocs, objets, sons, entrées,
   panneaux, entités, conteneurs, états et `MessageInvite` déplacés ; restent hors crate
   `MessageHote`/`Meta`/`RoleJeu`, le transport et les validations.
2. **`fanal-world`** (préparé en P3.1-C4, création proposée en P3.1-D) : `blocks`, `noise`,
   `geometrie`, `coque`, `section`, `gen` + `ruins` dans la même crate, `mesh` (sans
   `optique` ni `world`), `save` (sans `world`), `world`, registre des blocs modifiés,
   lumière, génération, sérialisation des régions. `butin`, `phares`, `optique`, `nef`,
   `items`, `survie`, `game`, `render`, `reseau` restent dans `fanal`.
3. **`fanal-core`** (P3.1-E proposé) : `game` (sans `frame`/`camera`/adaptation réseau),
   `joueur`, `player`, `mobs`, `survie`, `items`, `inv` (logique), `nef`, `barque`,
   `gobe`, `leviathan`, `hameaux`, `meteo`, `celeste`, `phares`, `optique`, `chant`,
   `retour`, `equerre`, `truelle`, `album`, `ruins` (partie jeu), `entree_simulation`,
   `stats` (simulation), `session` (orchestration hôte, déjà sans client), plus les types
   neutres `Sky`, `EInst`, `EV`, `Mood`.
4. **`fanal-client`** (P3.1-C5) : `app`, `input`, `touches`, `render`, `audio`, `ui`,
   `font`, `textures`, `models`, `sculpt`, `carte`, `chargement`, `credits`, `lancement`,
   `carnet`, `inv` (interface), `album` (interface photo), `tools`, `tests`, `bench`
   (sous fonctionnalité `robot`).
5. **`fanal-server`** (P3.1-D) : binaire mince dépendant de `fanal-core`,
   `fanal-protocol` et, si besoin, `fanal-session` ; compteurs neutres dans le cœur.

### 6.1 `fanal-protocol` — état réel de `reseau.rs`

`reseau.rs` mélange aujourd'hui quatre responsabilités (état après P3.1-C3) :

- **messages restants** : `MessageHote` (`Meta`, `BlocReseau`, `NefS`, `EtatReseau`),
  `Bonjour` (privé, transport TCP), `RoleJeu` (non sérialisé) ; tous les autres types
  réseau (`BlocReseau`, `Stack`, `Furnace`, `Snd`, `Sfx`, `NefS`, `EntreeJoueur`,
  `EntreeUdp`, `PanneauReseau`, entités, `ConteneurReseau`, `EtatLocalInvite`,
  `DropReseau`, `EtatJoueur`, `EtatReseau`, `MessageInvite`), les constantes,
  `trame`/`extraire_trame` et le filtrage sont dans `fanal-protocol` et réexportés ;
- **validation** : `assainir_conteneur`, `assainir_entree`, `assainir_pile`,
  `items::fits`, `max_stack`, `COOK` (règles de jeu, listes d'objets et bornes) ;
- **transport et découverte** : `Hote`, `Invite`, `chercher_hotes`,
  `normaliser_adresse`, `ip_locale` ;
- **adaptation et statistiques** : fonctions libres `entree_depuis_commandes`,
  `entree_vers_commandes` (`EntreeSimulation`), `panneau_depuis_open`, `panneau_vers_open`
  (`Open`, `glam::IVec3`), appels `upnp::{ouvrir, fermer}`, compteurs `StatsReseau` et
  `InstantaneIgnore` (dans `stats.rs`).

`MessageHote` reste dans `fanal` parce que `Bienvenue` contient `Meta` (champs de jeu et
de sauvegarde, `Drop` avec `glam::Vec3` ignoré par serde) : le déplacer forcerait `Meta`
et `glam` dans le protocole. Tous les types candidats de P3.1-C3 ont pu être déplacés
directement, sans DTO distinct ni copie.

### 6.2 Options pour P3.1-C1

| Option | Contenu | Dépendances | Risques | Effet tests / sauvegardes / client / serveur |
|---|---|---|---|---|
| A. Messages sérialisables seuls | types de messages | `fanal-core` actuel : `Meta`, `Stack`, `Open`, `Furnace`, `Sfx`, `NefS` → cycle avec `game` | impossible proprement sans déplacer ces types ou changer les messages | tests réseau à réécrire ; sauvegardes et protocole inchangés si les types sont déplacés tels quels ; client/serveur à adapter |
| B. Messages + versions + sérialisation | A + constantes + `trame`/`extraire_trame` | mêmes dépendances que A | mêmes blocages que A | impact plus large, réversible seulement si réexports |
| C. B + transport TCP/UDP | ajoute `Hote`, `Invite`, découverte, UPnP | dépend aussi de `upnp`, `stats::StatsReseau`, `InstantaneIgnore` | très large ; mélange protocole et threads ; tests de réseau à déplacer | fort impact client et serveur ; sauvegardes inchangées |
| D. Noyau autonome d'abord | petite crate sans dépendance de gameplay, puis élargissement | aucune dépendance interne au départ | peu de valeur fonctionnelle immédiate, mais extraction sûre et réversible | tests déplacés avec réexports ; aucun changement de protocole, sauvegarde, client ni serveur |

**Recommandation : option D (réalisée en P3.1-C1).** P3.1-C1 crée `fanal-protocol` avec
seulement le noyau sans dépendance de gameplay, puis `reseau.rs` le réexporte (aucun
changement de chemin pour les appelants) :

- constantes `VERSION_PROTOCOLE = 2`, `PORT_DEFAUT`, `MAX_JOUEURS` ;
- `BlocReseau` (primitives), `classer_instantane` / `InstantaneIgnore` (filtre de ticks) ;
- fonctions de trame TCP `trame` / `extraire_trame` (avec `serde`/`serde_json`) et leurs
  tests ;
- éventuellement `RoleJeu` si l'on accepte qu'il soit partagé par le protocole et le jeu
  (sinon il reste dans le cœur).

P3.1-C2 a poursuivi cette option D sans déplacer `EntreeSimulation` : `EntreeJoueur`
(sans ses conversions), `EntreeUdp`, `PanneauReseau` (sans ses conversions) et les
entités primitives sont dans `fanal-protocol`. P3.1-C3 a terminé les candidats
sérialisables (`Stack`, `Furnace`, `Snd`, `Sfx`, `NefS`) et déplacé les messages qui ne
dépendent plus que du protocole (`ConteneurReseau`, `EtatLocalInvite`, `DropReseau`,
`EtatJoueur`, `EtatReseau`, `MessageInvite`), en laissant `assainir_conteneur`,
`items::fits`, `assainir_pile` et les conversions dans `fanal`. `Meta`/`MessageHote`
restent hors protocole. Prochaine étape recommandée : P3.1-C4 (§6.3) pour préparer
`fanal-world` ; voir aussi [PROTOCOLE-RESEAU.md](PROTOCOLE-RESEAU.md) §13.

### 6.3 `fanal-world` — état réel après P3.1-C4

- Ensemble fermé : `blocks`, `noise`, `geometrie`, `coque`, `section`, `gen`, `ruins`,
  `mesh`, `save`, `world` : aucun `wgpu`, `winit`, `cpal`, `game`, `render`, `audio`,
  `reseau`, `items`, `survie`, `nef`, `optique`, `models`, `player` ni `phares`.
- Dépendances externes autorisées : `fanal-protocol` (`Snd` seul), `glam`, `bytemuck`,
  `flate2`, `rustc-hash`, `std` (fils, canaux, `Arc`, `Mutex`, `Condvar`, I/O).
- Cycles internes : `gen` ↔ `ruins` (classe 5, même crate) ; `world → mesh` et
  `world → save` sont des arêtes simples depuis P3.1-C4.
- `mesh` est déjà sans `optique` ni `world` ; `save` est déjà sans `world` ; `ruins` est
  déjà sans `game`, `nef`, `items` ; `mesh → optique::normale` est remplacé par
  `geometrie::normale`.
- `butin` (`loot`) et `phares` restent dans `fanal` : la génération du monde ne contient
  plus de règles d'objets. `mesh.rs` produit toujours des tampons CPU (`MeshOut`, `DV`,
  `FAR_*`) consommés par `render.rs` ; les buffers GPU restent dans `render.rs`.
- Blocage restant : aucun bloquant identifié ; la création de la crate reste un lot à
  part entière (dix modules, fils d'ouvriers, format de régions, maillage) — détail et
  ordre dans [PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md).

### 6.4 `fanal-core` — état réel

- `entree_simulation` est une feuille sans dépendance : bon premier candidat.
- `session` ne dépend que de `game`, `nef`, `reseau`, `entree_simulation` et
  `serde_json` : compatible avec un cœur + protocole, sans client.
- `player` → `world` ; `items` → `blocks` ; `survie` → `game`, `env`, `gen`, etc. ;
  `joueur` → `game`, `survie`, `nef`, etc.
- À sortir de `game` avant l'extraction : `camera()`, `frame()`, `drop_geo()` et `hand()`
  (types `render`/`models`), et l'adaptation réseau (`etat_reseau`, `appliquer_etat`,
  `appliquer_etat_local`, `recevoir_bloc`, `update_invite`) qui utilise les messages.
- Dépendances de présentation à neutraliser : `render::{EInst, EV, Sky}` utilisés par
  `game`, `mobs`, `nef`, `barque`, `leviathan`, `phares`, `meteo`, `optique`, `celeste`,
  `chant`, `truelle`, `equerre`, `models`, `sculpt` ; `audio::Mood` utilisé par `mobs` et
  `audio` → `mobs` ; `ui` utilisé par `hameaux` et `carnet` ; `carnet` utilisé par `game`,
  `nef`, `barque`, `leviathan`, `phares`, `equerre`, `chant`.
- `nef` → `reseau::RoleJeu` (réexporté de `reseau.rs`) et `reseau` →
  `game`/`survie`/`items`/`nef` : le protocole et le cœur devront être séparés par des
  types de données bas ou par un module d'adaptation hors du cœur.

### 6.5 `fanal-client` — état réel

- `app`, `input`, `touches`, `render`, `audio`, `ui`, `font`, `textures`, `models`,
  `sculpt`, `carte`, `chargement`, `credits`, `lancement`, `carnet`, `inv` et `robot`
  (`tools`, `tests`, `bench`) forment la couche client.
- `input.rs` et `touches.rs` restent les seuls adaptateurs de touches physiques ;
  `touches::libelles_commandes()` fournit les libellés configurés à `Game.libelles`.
- `carnet` et `inv` mélangent logique de jeu et interfaces ; `hameaux` (simulation)
  importe `ui` ; `models` et `sculpt` mêlent géométrie et `render::EV`. Ces points
  devront être scindés avant que `fanal-core` ne se passe de `fanal-client`.
- `serveur.rs` devra remplacer les compteurs `render`, `audio`, `lancement` par des
  compteurs neutres (par exemple dans `stats.rs`) pour que le binaire serveur ne dépende
  plus de `fanal-client`.

### 6.6 Critères de validation d'une extraction

Pour chaque crate extraite :

1. `cargo fmt --all -- --check`, `cargo check --locked --all-targets`, clippy avec et
   sans `robot` : code 0.
2. `cargo test --locked` (tous les tests unitaires et d'intégration) : code 0 ; aucun test
   supprimé sans justification.
3. `cargo tree -p <crate> -i winit` (idem `wgpu`, `cpal`) vide pour les crates qui ne
   sont pas la couche client.
4. `fanal-server --aide` code 0 ; un cycle serveur sans `DISPLAY` : compteurs
   `Renderer`/audio/fenêtre/maillage à 0, sauvegarde et rechargement OK.
5. `VERSION_PROTOCOLE = 2` inchangé ; anciens `monde.json` et régions relus ; tests
   réseau, sauvegarde en échec (code 1) et deux invités headless verts.
6. `fanal --bench` (avec `robot`) code 0 ; aucun gain revendiqué sans scénarios répétés.

## 7. Risques et limites de cette cartographie

- L'inventaire est statique (recherche de chemins) : il ne remplace pas une analyse de
  flux. Les blocs `impl Game` répartis dans de nombreux modules rendent les cycles
  visibles seulement à l'échelle du graphe complet.
- `#[cfg(feature = "robot")]` ajoute `tools`, `tests` et `bench` : leurs dépendances ne
  concernent pas le jeu livré ni le serveur.
- Le retrait complet de `wgpu`, `winit` et `cpal` du binaire serveur n'est pas fait par
  P3.1-B1 : `Cargo.toml`, `Cargo.lock` et `cargo tree` sont inchangés.
- Aucun type `wgpu`, `winit` ou `cpal` n'est utilisé par `game`, `nef`, `mobs`, `barque`,
  `session`, `serveur` ou `entree_simulation` ; il reste des dépendances de présentation
  (`render`, `models`, `carnet`, `ui`, `audio::Mood`) à traiter dans les lots suivants.

## 8. Mise à jour après P3.1-C1 (faits)

- **Crate créée** : `crates/fanal-protocol` (workspace, édition 2021, version `0.1.0`),
  dépendances `serde` (derive) et `serde_json` seulement. `fanal` en dépend par chemin.
  Fichiers : `lib.rs`, `constantes.rs`, `bloc.rs`, `instantanes.rs`, `trames.rs`.
- **Éléments sortis de `reseau.rs` / `stats.rs`** : `VERSION_PROTOCOLE` (2),
  `PORT_DEFAUT` (7777), `MAX_JOUEURS` (4), `BlocReseau`, `InstantaneIgnore`,
  `classer_instantane`, `instantane_plus_recent`, `trame`, `extraire_trame` (limite
  16 Mio, en-tête `u32` LE + JSON). Aucun changement de format ni de logique.
- **Réexports** : `reseau.rs` réexporte `BlocReseau`, `MAX_JOUEURS`, `PORT_DEFAUT`,
  `VERSION_PROTOCOLE` (`pub`), `classer_instantane` (`pub(crate)`) et
  `instantane_plus_recent` (`pub(crate)`, sous `robot` seulement pour `bench.rs`) ;
  `stats.rs` réexporte `InstantaneIgnore` (`pub`). `trame` et `extraire_trame` sont
  importés en privé dans `reseau.rs`.
- **Non déplacés** : `RoleJeu` (rôle de partie non sérialisé, reporté à P3.1-C2/C4), les
  messages complexes (`EntreeJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, etc.),
  le transport TCP/UDP, la découverte, l'adaptation, les statistiques et UPnP.
- **Graphe Cargo** : `cargo tree -p fanal-protocol --locked` ne montre que `serde`,
  `serde_json` et leurs dépendances transitives ; `-i winit`, `-i wgpu`, `-i cpal`
  renvoient le code 101 (`did not match any packages`), attendu. `cargo tree -p fanal`
  passe de 322 à 325 lignes (ajout de `fanal-protocol` et de son sous-arbre).
- **Tests** : `fanal-protocol` 15 tests (constantes 1, `BlocReseau` 3, instantanés 4,
  trames 7) ; `fanal` 84 tests unitaires (dont `reseau::tests` 15, contre 17 : deux tests
  de filtrage déplacés) ; `tests/protocole.rs` 2 tests d'intégration ; `serveur_dedie` 3 ;
  `fanal-launcher` 23. Tous verts.
- **Serveur** : `fanal-server` dépend toujours de `fanal` (donc `winit`, `wgpu`, `cpal`
  restent liés). Scénarios headless rayon 4 (création + rechargement) : compteurs
  graphiques, audio, fenêtre et maillage à 0 ; sauvegarde et rechargement OK.
- **Suite** : voir [PROTOCOLE-RESEAU.md](PROTOCOLE-RESEAU.md) §12 pour la proposition
  précise de P3.1-C2 (messages primitifs et conversions hors protocole).

## 9. Mise à jour après P3.1-C2 (faits)

- **Fichiers créés dans `fanal-protocol`** : `src/entrees.rs` (`EntreeJoueur`, `EntreeUdp`),
  `src/panneaux.rs` (`PanneauReseau`), `src/entites.rs` (`MobReseau`, `NefReseau`,
  `BarqueReseau`, `LeviReseau`, `DardReseau`) ; `lib.rs` déclare les modules et réexporte
  les types à plat. Aucune dépendance ajoutée : toujours `serde` + `serde_json`.
- **Types déplacés** : `EntreeJoueur` avec `effacer_impulsions`, `tenue`, `fusionner`
  (méthodes autonomes) ; `EntreeUdp` (champs privés conservés, API `new`, `id`, `seq`,
  `entree`, `into_entree`) ; `PanneauReseau` (enum seul) ; les cinq entités réseau.
  Champs, types, attributs `serde`, valeurs par défaut et dérivations inchangés ;
  `VERSION_PROTOCOLE = 2`.
- **Conversions hors protocole** : `entree_depuis_commandes`, `entree_vers_commandes`,
  `panneau_depuis_open`, `panneau_vers_open` sont des fonctions libres publiques dans
  `src/reseau.rs` ; elles utilisent `EntreeSimulation`, `Open` et `glam::IVec3` restés
  dans `fanal`. `assainir_entree` et `assainir_pile` restent dans `reseau.rs`.
- **Visibilités et réexports** : champs de `EntreeJoueur` toujours publics ; champs
  d'`EntreeUdp` privés lus par accesseurs (serveur TCP/UDP et `Invite` adaptés) ;
  `reseau.rs` réexporte publiquement les 12 noms déplacés ou déjà présents
  (`BarqueReseau`, `BlocReseau`, `DardReseau`, `EntreeJoueur`, `EntreeUdp`, `LeviReseau`,
  `MAX_JOUEURS`, `MobReseau`, `NefReseau`, `PORT_DEFAUT`, `PanneauReseau`,
  `VERSION_PROTOCOLE`). `game.rs`, `app.rs`, `mobs.rs`, `nef.rs`, `barque.rs`,
  `leviathan.rs`, `bench.rs` et les tests gardent leurs imports par `crate::reseau::…`.
- **Messages laissés dans `fanal`** : `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`,
  `EtatJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, `Bonjour`, `RoleJeu`, avec
  leurs dépendances `Stack`, `Open`, `Furnace`, `Sfx`, `NefS`, `Meta`, `Snd` et `glam`.
- **Graphe Cargo** : `cargo tree -p fanal-protocol --locked` reste à 17 lignes (12 paquets
  uniques, `serde`, `serde_json` et transitives) ; `-i fanal`, `-i glam`, `-i winit`,
  `-i wgpu`, `-i cpal` renvoient le code 101 (`did not match any packages`).
- **Cycles** : `game` ↔ `reseau` réduit (types primitifs hors cycle) mais résiduel pour
  `Meta`, `Stack`, `Furnace`, `Open`, `Sfx`, `NefS`, `EtatReseau`/`MessageHote`/`MessageInvite`,
  le transport et les conversions. Aucun nouveau cycle introduit ; `fanal-protocol` ne
  pointe vers aucun module de `fanal`.
- **Tests** : `fanal-protocol` 28 tests (dont 6 `entrees`, 2 `panneaux`, 5 `entites`) ;
  `fanal` 83 tests unitaires (dont `reseau::tests` 14 et `tests_entree_simulation` 2) ;
  `tests/protocole.rs` 4 ; `tests/serveur_dedie.rs` 3 ; `fanal-launcher` 23. Total 141,
  tous verts avec `cargo test --workspace --locked`, feature `robot` vérifiée par
  `cargo check` et `cargo clippy` (codes 0).
- **CI** : `.github/workflows/ci.yml` passe à `cargo fmt --all -- --check`,
  `cargo check --workspace --locked --all-targets` (avec et sans `robot`),
  `cargo clippy --workspace --locked --all-targets -- -D warnings` (avec et sans `robot`),
  `cargo test --workspace --locked` sous Linux et `cargo test --workspace --locked --release`
  sous Windows ; les étapes launcher, fumée robot et vérification du site sont conservées.
- **Serveur headless** : création (`--creer`, graine `p31c2`, rayon 4, 10 s) et
  rechargement (10 s) code 0, 1199 ticks, 137 colonnes, 0 maillée, compteurs
  graphiques/audio/fenêtre à 0 ; relecture d'une copie de la sauvegarde antérieure
  (`/tmp/p31c2-avant` copiée, original intact) code 0. VM chargée (pics de charge) :
  P50 62 µs en création, 63 µs en rechargement ; aucun gain ni régression revendiqué.
- **Benchmarks et tailles** : `--bench` (release, `robot`) code 0 sur 31 s, mais chiffres
  du banc E plus bruités qu'avant (P50 0,009 ms contre 0,007 ms à 1 joueur, max 5,067 ms
  contre 0,040 ms) : conditions non comparables (charge de la VM, cache incrémental),
  aucune conclusion de performance. Tailles release standard : `fanal` 14 352 720 octets
  (+9 136), `fanal-server` 3 214 392 (−20 632) ; avec `robot` : 15 109 696 et 3 257 472.
  Temps de compilation release mesurés (53,6 s standard, 57,9 s robot) non comparables à
  ceux de C1 (3,6 s et 5,9 s) car ils incluent une recompilation complète du paquet après
  changement de source et de fonctionnalité.
- **Non testé ici** : client graphique fenêtré, Windows, UPnP réel, vrai réseau
  multi-machines.

## 10. Mise à jour après P3.1-C3 (faits)

- **Fichiers créés dans `fanal-protocol`** : `src/objets.rs` (`Stack`, `Furnace`),
  `src/sons.rs` (`Snd`, `Sfx`), `src/conteneurs.rs` (`ConteneurReseau`),
  `src/etats.rs` (`EtatLocalInvite`, `DropReseau`, `EtatJoueur`, `EtatReseau`),
  `src/messages.rs` (`MessageInvite`) ; `src/entites.rs` reçoit `NefS`. `lib.rs` déclare
  les modules et réexporte tout à plat. Aucune dépendance ajoutée (`serde` et
  `serde_json` seulement).
- **Types déplacés** : les 5 types de base (`Stack`, `Furnace`, `Snd`, `Sfx`, `NefS`) et
  les 6 messages (`ConteneurReseau`, `EtatLocalInvite`, `DropReseau`, `EtatJoueur`,
  `EtatReseau`, `MessageInvite`). Champs, types, ordre JSON, attributs `serde`, valeurs par
  défaut et dérivations inchangés ; `VERSION_PROTOCOLE = 2`. Aucun DTO séparé.
- **Primitives et validation** : `Stack::new`, `empty`, `take` suivent `Stack` ;
  `Stack::fits` devient `items::fits(&Stack, &Stack)` (appelants `items.rs`, `inv.rs`
  adaptés) ; `ConteneurReseau::assainir` devient `reseau::assainir_conteneur(&ConteneurReseau)`
  (appelants `game.rs` et 7 tests `reseau.rs` adaptés). `assainir_entree`,
  `assainir_pile`, `max_stack`, `COOK`, `furnaces_step`, `Nef::load`/`store`, physique des
  néfs et recettes restent dans `fanal`. `audio.rs` garde `Snd::mat`/`code` et la lecture.
- **Réexports** : `reseau.rs` réexporte publiquement les 6 nouveaux messages en plus des
  12 noms précédents (18 noms) ; `items.rs`, `survie.rs`, `blocks.rs`, `nef.rs`
  réexportent leurs types. `reseau.rs` importe `NefS` du protocole et n'importe plus
  `nef` ; il importe encore `game::Meta`, `items::assainir_pile`, `survie::Open` et `COOK`, `entree_simulation`, `glam::IVec3`.
- **Graphe Cargo** : `cargo tree -p fanal-protocol --locked` reste à 17 lignes (12 paquets
  uniques) ; `-i winit`, `-i wgpu`, `-i cpal`, `-i glam`, `-i fanal` renvoient le code 101
  (`did not match any packages`).
- **Cycles** : `reseau` ↔ `nef` supprimé (`nef` → `reseau::RoleJeu` reste une arête
  simple) ; `game` ↔ `reseau` persiste via `Meta`, `assainir_conteneur`, `RoleJeu`, le
  transport et les conversions (`EntreeSimulation`, `Open`, `glam::IVec3`). Aucun cycle
  interne dans `fanal-protocol` ; aucun nouveau cycle dans `fanal`.
- **Sauvegarde de référence** : monde créé avant modification avec blocs modifiés,
  inventaire/équipement, coffre de 27 cases, fourneau en cours, néf avec coffre et
  fourneau ; sauvegarde `/tmp/p31c3-reference-original` et copie intacte. Empreintes
  avant : `monde.json` `6f5a601d…`, `regions/r.0.0.fnl` `aa10881d…`. Après le lot, relecture
  de la copie, vérification de chaque donnée, seconde sauvegarde et seconde relecture :
  code 0, empreintes finales identiques, original inchangé (`sha256sum -c` OK).
- **Tests** : `fanal-protocol` 53 tests (+25), `fanal` 83 tests unitaires (inchangé),
  `tests/protocole.rs` 6 (+2), `tests/sauvegarde_p31c3.rs` 1 (+2 ignorés), `serveur_dedie`
  4 (+1 : copie antérieure et inventaire d'invité), `fanal-launcher` 23. Total **170**
  tests réussis, 0 échec. Échecs transitoires corrigés : `Default` supposé sur
  `EtatLocalInvite`, formes JSON unitaires acceptées par Serde, variante `Fourneau`
  mal écrite dans un JSON de test.
- **Serveur headless** : en plus des tests, 3 créations et 3 rechargements (graine
  `p31c3`, rayon 4, 10 s, 0 invité) code 0, 137 colonnes, 0 maillée, compteurs
  graphiques/audio/fenêtre 0/0/0. Médianes création : 1199 ticks, 119,9 TPS, 0 sauté,
  moy 96,8 µs, P50 64, P95 152, P99 1007, max 4079 µs, 299 instantanés, sauvegarde/arrêt
  68,4 ms, RSS 67,3 Mio, CPU 2,68 s, chargement 296 ms, démarrage 306 ms. Médianes
  rechargement : 1197 ticks, 119,6 TPS, 2 ticks sautés, moy 99,9 µs, P50 71, P95 150,
  P99 1066, max 6273 µs, 299 instantanés, sauvegarde/arrêt 72,0 ms, RSS 67,4 Mio, CPU
  2,80 s, chargement 310 ms, démarrage 311 ms. Avant (une mesure) : création moy 74,2 µs,
  P50 60, P99 237 µs ; rechargement moy 72,0 µs, P50 64, P99 168 µs. La VM a connu des
  pics de charge (un rechargement après mesure à max 35 640 µs, P99 1541 µs) : ces
  chiffres ne démontrent aucun gain ni aucune régression de performance.
- **Benchmarks et tailles** : `--bench` (release, `robot`) code 0 sur 24 s. Banc A
  représentatif 4 joueurs : 31 356 octets, moy 114,1 µs, P50 66,9, P95 87,4, P99 2093,8,
  max 2344,8 µs (avant : 31 356 octets, moy 81,2, P50 64,9, P99 544,6 µs). Banc B même
  profil : moy 152,2 µs, P50 126,7 (avant : 159,8, P50 125,2). Banc F : 90 instantanés,
  31 356 octets chacun, 2 822 040 octets UDP et 2 822 866 octets TCP+UDP, identiques à
  l'avant ; sérialisation hôte moy 218,3 µs, désérialisation invitée moy 438,6 µs (avant
  105,8 et 192,1 µs, mesure unique et VM plus chargée). Tailles JSON identiques sur tous
  les profils des bancs A et D. Tailles release standard : `fanal` 14 364 984 octets
  (avant 14 352 720, +12 264), `fanal-server` 3 219 120 (avant 3 214 392, +4 728) ; avec
  `robot` : 15 104 112 (avant 15 109 696, −5 584) et 3 261 656 (avant 3 257 472, +4 184).
  Temps de compilation observés : release standard 34 s puis 17 s en incrémental, `robot`
  30 s puis 21 s (avant : 1 min 12 s pour le premier build standard sans cache, 38 s pour
  `robot`) : non comparables, le cache et la charge de la VM diffèrent. Aucune optimisation
  n'est revendiquée.
- **Non testé ici** : client graphique fenêtré, Windows, UPnP réel, vrai réseau
  multi-machines. Aucun commit, aucun push, aucun changement de branche.

## 11. Mise à jour après P3.1-C4 (faits)

- **Fichiers créés dans `fanal`** : `src/geometrie.rs` (`DIRECTIONS`, `normale`, 3 tests),
  `src/section.rs` (`Sec`, `Secs`, `secs`, `li`, `SEC`, `NS`), `src/coque.rs`
  (`turn_state`, `spin`, `esquisse`), `src/butin.rs` (`loot`). `tests/monde_p31c4.rs`
  (11 tests), `tests/sauvegarde_p31c4.rs` (1 test + 2 outils ignorés),
  `tests/bench_monde.rs` (1 outil ignoré), `docs/PREPARATION-FANAL-WORLD.md`.
- **Déplacements** : `Sec`/`Secs`/`secs`/`li`/`SEC`/`NS` de `world` vers `section`
  (réexportés par `world`) ; `normale`/`SENS` de `optique` vers `geometrie` (réexportés
  par `optique`) ; `DIRS` de `game` vers `geometrie::DIRECTIONS` (réexporté par `game`) ;
  `turn_state`/`spin`/`esquisse` de `nef` vers `coque` (réexportés par `nef`) ; `loot`
  de `ruins` vers `butin` (sans réexport dans `ruins`, appelant `phares.rs` adapté).
- **Cycles** : `world` ↔ `mesh` et `world` ↔ `save` supprimés (`mesh` et `save`
  importent `section`) ; `mesh → optique → render` supprimé (`geometrie::normale`) ;
  `ruins → game`, `ruins → nef`, `ruins → items` supprimés ; `gen` ↔ `ruins` persiste
  (classe 5, même future crate). Aucun nouveau cycle.
- **Compatibilité** : génération (37 colonnes sur 5 graines + 3 sans ruines), maillage
  (2 sections, 2 petits volumes) et butin (14 tirages) identiques aux empreintes relevées
  avant le lot ; sauvegarde de référence multi-régions relue, resauvegardée puis relue
  avec empreintes SHA-256 finales identiques et original inchangé ; format des régions,
  blocs, protocole v2 et règles de jeu inchangés.
- **Tests** : `fanal` 86 (+3), `tests/monde_p31c4.rs` 11, `tests/protocole.rs` 6,
  `tests/sauvegarde_p31c3.rs` 1 (+2 ignorés), `tests/sauvegarde_p31c4.rs` 1 (+2 ignorés),
  `tests/serveur_dedie.rs` 4, `fanal-launcher` 23, `fanal-protocol` 53 : total **185**
  tests actifs réussis, 0 échec, 5 ignorés. `tests/bench_monde.rs` : 1 ignoré, exécuté à la
  main en release (3 fois, code 0). `fanal --bench` : code 0.
- **Serveur headless** : en plus de `tests/serveur_dedie.rs` (dont deux invités `Invite`
  réseau réels en boucle locale, instantanés et déconnexion, sans `DISPLAY`), 3 créations
  et 3 rechargements (graine `p31c3`, rayon 4, 10 s, 0 invité) code 0, 137 colonnes,
  0 maillée, compteurs graphiques/audio/fenêtre 0/0/0. Médianes après — création :
  chargement 269 ms, démarrage 278 ms, 119,9 TPS, sauvegarde 5,2 ms, RSS 68,5 Mio, CPU
  2,10 s ; rechargement : chargement 274 ms, démarrage 275 ms, 119,6 TPS, sauvegarde
  4,9 ms, RSS 68,0 Mio, CPU 2,29 s. Avant (mêmes paramètres) : création chargement 278 ms,
  démarrage 286 ms, 118,4 TPS, sauvegarde 6,7 ms, RSS 68,3 Mio, CPU 2,68 s ; rechargement
  chargement 280 ms, démarrage 281 ms, 119,9 TPS, sauvegarde 6,7 ms, RSS 66,5 Mio, CPU
  2,28 s. La VM est bruitée ; aucun gain ni régression revendiqué.
- **Benchmarks et tailles** : `bench_monde` après (3 exécutions, release) — génération
  P50 4 218 / 4 622 / 4 220 µs (avant 4 188), maillage P50 1 561 / 1 628 / 1 531 µs
  (avant 1 593), compteurs quads=970, cut=485, detail=2 240, fluff=3 328, water=1 240
  identiques, chargement rayon 2 132 / 230 / 117 ms (avant 157), `get` P50 6,68 / 10,92 /
  10,02 µs (avant 10,92), `set` P50 0,10 / 0,14 / 0,13 µs (avant 0,14), diff 1 024
  entrées / 8 192 octets, retour initial 0, sauvegarde P50 9,03 / 6,46 / 5,57 ms (avant
  17,67), rechargement P50 228 / 189 / 180 ms (avant 242), RSS 32,5 / 27,4 / 29,5 Mio
  (avant 29,3). Même ordre de grandeur ; la dispersion de la VM ne permet pas d'attribuer
  de gain. `fanal --bench` : tableaux et tailles JSON identiques (banc F : 90 instantanés,
  31 356 octets, 2 822 040 octets UDP) ; banc E 1 joueur P50 0,007 ms avant/après,
  P95 0,021 → 0,017 ms, P99 0,058 → 0,030 ms (max 57,2 → 1,5 ms) ; 4 joueurs P50 0,010
  avant/après. Tailles release standard : `fanal` 14 363 360 octets (avant 14 364 984,
  −1 624), `fanal-server` 3 224 240 (avant 3 219 120, +5 120) ; avec `robot` :
  15 089 736 (avant 15 104 112, −14 376) et 3 256 176 (avant 3 261 656, −5 480).
- **Non testé ici** : client graphique fenêtré, Windows, UPnP réel, vrai réseau
  multi-machines, GitHub Actions réelle. Aucun commit, aucun push, aucun changement de
  branche.

## 12. Mise à jour après P3.1-D (faits)

- **Crate `fanal-world` créée** : `crates/fanal-world` est membre du workspace et
  dépendance de chemin de `fanal`. Elle contient `blocks`, `coque`, `gen`, `geometrie`,
  `mesh`, `noise`, `ruins`, `save`, `section`, `world` (10 modules, 6 435 lignes + `lib.rs`).
  `src/lib.rs` de `fanal` les réexporte : `pub use fanal_world::{blocks, coque, gen,
  geometrie, mesh, noise, ruins, save, section, world};`. Les chemins `fanal::world::…`
  (et `crate::world::…` dans `fanal`) restent valables, avec identité de types.
- **Dépendances directes de `fanal-world`** : `fanal-protocol` (réexport `Snd`), `bytemuck`,
  `flate2`, `glam`, `rustc-hash` ; `std`. `cargo tree -p fanal-world --locked` code 0.
  Aucune dépendance à `wgpu`, `winit`, `cpal`, `fanal`, ni à un module de rendu, d'audio,
  de jeu, de réseau ou de serveur. `cargo tree -p fanal-world --locked -i wgpu` (idem
  `winit`, `cpal`, `fanal`, `render`, `audio`, `items`, `nef`, `optique`) : code 101
  « package ID specification … did not match any packages » ; les mêmes recherches depuis
  `fanal` (`-p fanal -i wgpu`, etc.) donnent code 0, ce qui distingue l'absence du graphe
  d'une erreur de configuration.
- **`fanal-server`** : cible binaire du paquet `fanal` (pas un paquet ; `cargo tree -p
  fanal-server` code 101). `fanal` dépend toujours de `wgpu`, `winit`, `cpal` ; le serveur
  les compile et les lie encore, sans les initialiser à l'exécution.
- **Graphe** : le cycle `gen ↔ ruins` est interne à `fanal-world` (classe 5). Aucune arête
  de `fanal-world` vers `fanal`. Les cycles restants (`game ↔ modules de gameplay`,
  `game ↔ reseau`, `game ↔ carnet`, `audio ↔ mobs`) sont hors périmètre, pour `fanal-core`
  et `fanal-render`.
- **Visibilité** : ajout de `Column::modifications(&self) -> &[(u32, State)]` (lecture du
  cache des modifications pour `game.rs`/`blocs_modifies`) ; `Column.diff` reste
  `pub(crate)`. Aucun autre élargissement. Réexports conservés : `optique::{normale, SENS}`,
  `game::DIRS`, `nef::{esquisse, spin, turn_state}`, `world::{li, secs, Sec, Secs, NS, SEC}`.
- **Fichiers** : `crates/fanal-world/{Cargo.toml,src/lib.rs,src/{blocks,coque,gen,geometrie,
  mesh,noise,ruins,save,section,world}.rs}` ; `Cargo.toml` racine (membre + dépendance) ;
  `Cargo.lock` (paquet `fanal-world`) ; `src/lib.rs` (réexports, doc) ; `src/game.rs`
  (`c.modifications()`) ; `crates/fanal-world/src/{mesh.rs (2 tests ajoutés), world.rs
  (accesseur)}` ; `tests/`, `fanal-protocol`, `launcher` inchangés.
- **Compatibilité et tests** : `tests/monde_p31c4.rs` 11 verts (empreintes génération,
  maillage, butin identiques), `tests/protocole.rs` 6, `tests/sauvegarde_p31c3.rs` 1 (+2
  ignorés), `tests/sauvegarde_p31c4.rs` 1 (+2 ignorés), `tests/serveur_dedie.rs` 4
  (deux invités `Invite` réseau headless), `fanal-launcher` 23, `fanal-protocol` 53,
  `fanal-world` 13 (11 déplacés + 2 ajoutés), `fanal` 75 : **187 tests actifs, 0 échec,
  5 ignorés**. Outils de référence exécutés : copies P3.1-C3 et P3.1-C4 relues et
  resauvegardées avec empreintes SHA-256 identiques, nouvelles références identiques aux
  originales, originaux intacts.
- **Mesures** : `bench_monde` ×3 avant/après, `fanal --bench` (robot) et serveur headless
  3 créations + 3 rechargements (codes 0). Compteurs et tailles JSON identiques (instantané
  31 356 o, banc F 2 822 040 o UDP, `monde.json` 3 099 o). VM bruitée : aucun gain ni
  régression revendiqué. Binaires release standard : `fanal` 14 398 712 o (avant
  14 363 360), `fanal-server` 3 268 528 o (avant 3 224 240) ; `robot` : 15 151 456 o
  (avant 15 089 736) et 3 301 776 o (avant 3 256 176). Détail :
  [EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md).
- **Non testé ici** : client graphique fenêtré, GPU, Windows, UPnP réel, vrai réseau
  multi-machines, GitHub Actions réelle. Aucun commit, aucun push, aucun changement de
  branche.

## 13. Suite

`fanal-core` (P3.1-E) puis `fanal-render`/client (P3.1-F), pour retirer `wgpu`, `winit` et
`cpal` de la compilation du serveur. Voir
[EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md) §13.
