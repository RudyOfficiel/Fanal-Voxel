# P3.1-F4 — Audit de la séparation client/serveur

**Statut** : audit et documentation uniquement. Aucun code de production, aucun manifeste, aucun shader, aucun protocole et aucune sauvegarde modifiés. Aucun commit F4, aucun push.

## Légende des statuts d'affirmation

Chaque affirmation du document est qualifiée par l'un des marqueurs suivants :

- **[État actuel]** : constaté dans le code ou par une commande exécutée pendant F4.
- **[Architecture cible]** : proposition documentaire, non implémentée.
- **[Hypothèse]** : raisonnement non vérifié par une exécution.
- **[Décision]** : choix d'orientation recommandé pour la suite, sans effet immédiat sur le code.
- **[Non vérifié]** : point impossible à valider dans l'environnement de F4 (GPU réel, audio réel, Windows, client graphique).

## 1. Contexte

**[État actuel]** Le dépôt est sur la branche `freebuff/0ceeca78f8d957b64a5c1200`. Le HEAD est le checkpoint local F3 `9605e8e4b3d1b398fedfc9fd95a022b47d4de4da` (« Caractérise et sécurise les métadonnées des mondes (P3.1-F3) »), créé pendant F4 après validation complète. Le HEAD précédent était F2 `a4d4997cb3deb30b0b3373411bc27036a0223f45`.

**[État actuel]** Les lots précédents ont livré : protocole réseau V2 (`fanal-protocol`, `VERSION_PROTOCOLE = 2`), serveur dédié headless (`fanal-server`), extraction `fanal-world`, création puis extension de `fanal-core` (entrées, ambiance, événements, géométrie CPU, `env`/`Sky`, `stats_simulation`, état de partie neutre), audit et protection de `Meta`/`Beast`/`Drop` (F3).

**[État actuel]** Cette étape F4 comporte deux parties : F4-A, stabiliser F3 et créer le checkpoint local ; F4-B, auditer pourquoi `fanal-server` compile encore `wgpu`, `winit` et `cpal` et définir un plan d'extraction réaliste. Aucune extraction de production n'a été faite en F4.

**[État actuel]** La question centrale de F4-B est : pourquoi la compilation de `fanal-server` nécessite-t-elle encore `wgpu`, `winit` et `cpal`, alors que son exécution n'utilise ni GPU, ni fenêtre, ni audio ? La réponse détaillée fait l'objet des sections 3, 4 et 13 à 15.

## 2. État Git

### 2.1 Audit initial (avant checkpoint F3)

**[État actuel]** Commandes exécutées avant tout commit :

- Branche : `freebuff/0ceeca78f8d957b64a5c1200`.
- HEAD : `a4d4997cb3deb30b0b3373411bc27036a0223f45` (F2).
- Fichiers suivis modifiés (2) : `docs/ARCHITECTURE.md`, `src/etat_partie.rs`.
- Fichiers non suivis (2) : `docs/P31-F3-DECOUPLAGE-META.md`, `tests/meta_p31f3.rs`.
- Index : vide (`git diff --cached --stat` et `--check` sans sortie).
- `git diff --check` : code 0, aucune erreur d'espacement.
- Aucun conflit, aucun fichier sensible, aucun binaire ajouté, aucun répertoire de compilation suivi (`target/` et `.apercus/` ignorés ; les PNG de `captures/` sont des fichiers suivis préexistants).

### 2.2 Checkpoint local F3

**[État actuel]** Après validation, les quatre fichiers F3 ont été indexés explicitement (pas de `git add .`), l'index contrôlé, puis le commit local créé :

- SHA : `9605e8e4b3d1b398fedfc9fd95a022b47d4de4da`.
- Message : `Caractérise et sécurise les métadonnées des mondes (P3.1-F3)`.
- Contenu : 4 fichiers (2 modifications : `docs/ARCHITECTURE.md`, `src/etat_partie.rs` ; 2 ajouts : `docs/P31-F3-DECOUPLAGE-META.md`, `tests/meta_p31f3.rs`), 1 335 insertions, 2 suppressions.
- Auteur : `Rudy Gimenez <rudy.gimenez.perso@gmail.com>`.
- Arbre de travail propre immédiatement après le commit. Aucun push.

### 2.3 État après checkpoint

**[État actuel]** `git status --short --branch` indique seulement la branche, sans modification. `git ls-files --others --exclude-standard` est vide. `git log` montre `9605e8e` (F3), `a4d4997` (F2), `61a9f37` (F1), `c230945` (E4), `e17bd30` (docs). Ce document F4 est le seul fichier créé après le checkpoint ; il n'est pas commité (voir section 25).

## 3. État architectural réel

### 3.1 Organisation en paquets

**[État actuel]** Workspace Cargo avec cinq paquets :

| Paquet | Rôle réel | Dépendances directes | Version |
|---|---|---|---|
| `fanal` (`Cargo.toml` racine) | Simulation, jeu, client graphique, réseau, serveur ; deux binaires `fanal` et `fanal-server` | `fanal-core`, `fanal-protocol`, `fanal-world`, `wgpu 24`, `winit 0.30` (feature `serde`), `glam`, `bytemuck`, `pollster 0.4`, `png 0.17`, `cpal 0.15`, `serde`, `serde_json`, `flate2 1`, `rustc-hash 2` | `1.6.0` |
| `fanal-core` (`crates/fanal-core`) | Types neutres : entrées, ambiance, événements, géométrie CPU, `env`/`Sky`, `stats_simulation`, état de partie neutre | `bytemuck`, `glam`, `fanal-protocol` | `0.1.0` |
| `fanal-world` (`crates/fanal-world`) | Blocs, génération, maillage, sauvegarde des régions, bruit, ruines | `fanal-protocol`, `bytemuck`, `flate2`, `glam`, `rustc-hash` | `0.1.0` |
| `fanal-protocol` (`crates/fanal-protocol`) | Constantes et types réseau V2, objets, sons, entrées, messages | `serde`, `serde_json` | `0.1.0` |
| `fanal-launcher` | Lanceur séparé (hors arbre de `fanal`) | `wgpu`, `winit` propres | `0.3.1` |

**[État actuel]** `fanal-server` n'est **pas** un paquet Cargo : c'est une cible `[[bin]]` du paquet `fanal` (`Cargo.toml:19-21`). Toute commande `cargo tree -p fanal-server` échoue donc (code 101 : `package ID specification 'fanal-server' did not match any packages`). Les requêtes ont été faites avec `-p fanal`, le paquet qui porte les deux binaires.

**[État actuel]** Le graphe Cargo entre paquets est : `fanal → fanal-core`, `fanal → fanal-protocol`, `fanal → fanal-world`, `fanal-core → fanal-protocol`, `fanal-world → fanal-protocol`. Aucun retour vers `fanal`. `fanal-launcher` est un paquet workspace séparé et n'entre pas dans l'arbre de `fanal`.

### 3.2 Ce que fait réellement le serveur

**[État actuel]** `src/bin/fanal_server.rs` appelle `fanal::serveur::executer(&args)`. `serveur.rs` analyse les options, résout ou crée le monde, désactive le maillage (`World::desactiver_maillage()`), démarre `SessionHote`, boucle sur une horloge monotone (120 ticks/s, pas fixe 1/120 s, instantanés 30 Hz) et sauvegarde à l'arrêt. Il n'initialise ni `Renderer`, ni fenêtre, ni sortie audio, ni maillage. Les compteurs affichés dans le bilan restent à 0.

**[État actuel]** Pour afficher ces quatre compteurs, `serveur.rs` importe pourtant `audio` (ligne 9), `lancement` (ligne 11) et `render` (ligne 13) et appelle `render::instances_creees()`, `render::moteurs_crees()`, `audio::sorties_ouvertes()`, `lancement::fenetres_creees()` (lignes 635-638). Ces imports ne coûtent aucun appel à l'exécution, mais ils entrent dans le graphe de modules du serveur.

### 3.3 Pourquoi les dépendances graphiques restent compilées : cause réelle en trois niveaux

**[État actuel]** La cause n'est pas « le serveur dépend de `fanal` » mais la conjonction de trois faits :

1. **Niveau manifeste** : `wgpu`, `winit`, `cpal`, `png`, `pollster` sont des dépendances **obligatoires et non optionnelles** du paquet `fanal`, qui produit à la fois `fanal` (client) et `fanal-server`. Cargo compile et lie toutes les dépendances obligatoires du paquet pour chacune de ses cibles binaires. Il n'existe aucune feature `client`, `render`, `audio` ou `server` (seule feature : `robot = []`).
2. **Niveau module/type** : le code partagé (`game.rs`, `nef.rs`, `carnet.rs`, `serveur.rs`) importe directement `render` (`use crate::render::{Camera, Frame, Renderer};` dans `game.rs:13`) ou des symboles GPU/fenêtre ; une séparation par simples features Cargo casserait donc la compilation des modules communs tant que ces imports existent.
3. **Niveau administratif** : `alsa-sys` (via `alsa` via `cpal`) exige la bibliothèque système ALSA **à la compilation**, même si le binaire n'ouvre aucune sortie audio. Dans l'environnement de F4, ALSA n'est pas installée sur le système : une ALSA locale (`~/.local/alsa-pc`, `~/.local/alsa`) est obligatoire pour compiler `alsa-sys`. Le serveur ne peut donc pas être compilé sur une machine sans en-têtes ALSA.

**[État actuel]** Conséquence mesurée : le binaire `target/release/fanal-server` (3 277 304 octets) ne dépend dynamiquement que de `linux-vdso`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2` (`ldd` et `readelf -d`), mais contient bien du code mort de `wgpu`, `winit`, `cpal`, `alsa`, `wayland`/`x11rb`/`xkbcommon` et `naga` (section 4.4). Les caisses sont **compilées et liées statiquement** dans le binaire sans être exécutées.

## 4. Dépendances Cargo

### 4.1 Arbres (commandes réelles)

**[État actuel]** `cargo tree -p fanal --locked` : 178 paquets uniques. `cargo tree -p fanal-core --locked` : 20. `cargo tree -p fanal-world --locked` : 27. `cargo tree -p fanal-protocol --locked` : 14. `cargo tree -p fanal --locked -i wgpu`, `-i winit`, `-i cpal`, `-i alsa-sys` donnent chacun une chaîne unique se terminant par `fanal` (`alsa-sys → alsa → cpal → fanal`). `cargo tree -p fanal-core --locked -i wgpu` (idem `winit`, `cpal`, `png`, `pollster`) : code 101, aucun paquet correspondant.

**[État actuel]** Versions résolues (extrait) : `wgpu 24.0.5`, `winit 0.30.13`, `cpal 0.15.3`, `alsa-sys 0.3.1`, `alsa 0.9.1`, `pollster 0.4.0`, `png 0.17.16`, `flate2 1.1.11`, `serde 1.0.230`, `serde_json 1.0.157`, `rustc-hash 2.1.5`, `bytemuck 1.25.2`, `glam 0.29.3`.

### 4.2 Manifestes et features

**[État actuel]** Aucune dépendance optionnelle, aucune dépendance `dev-dependencies`, aucune dépendance `target-specific`, aucune `build-dependencies` dans les manifestes du workspace. Les manifests ne déclarent qu'une feature : `robot = []` (racine). `build.rs` ne sert qu'à l'icône Windows. `fanal-launcher` est un paquet séparé avec ses propres `wgpu`/`winit`, hors arbre `fanal`.

**[État actuel]** Point annexe : `flate2` est déclaré en dépendance directe de `fanal` mais n'est utilisé que par `fanal-world` (`crates/fanal-world/src/save.rs`) ; `png` utilise `flate2` transitivement. La dépendance directe `flate2` de la racine est donc redondante (dette secondaire).

### 4.3 Tableau des dépendances

**[État actuel]** Tableau construit à partir de `cargo tree`, `cargo metadata` et de la lecture du code (`src/`, `crates/`). La colonne « Serveur nécessaire » distingue le besoin à l'exécution du besoin à la compilation actuelle.

| Bibliothèque | Paquet | Module(s) | Symbole(s) | Nature | Serveur nécessaire | Destination possible | Risque |
|---|---|---|---|---|---|---|---|
| `wgpu` | `fanal` | `render.rs`, `lancement.rs` ; `serveur.rs` (compteur) | `Renderer` (432 occurrences), `Frame`, `Camera`, `Model`, `Globals`, `Surface`, `Instance`, `SurfaceConfig` | GPU | Non à l'exécution ; Oui à la compilation aujourd'hui | `fanal-render` (puis `fanal-client`) | Moyen : `game` et `nef`/`carnet` importent `Renderer`/`Frame`/`Camera` |
| `winit` | `fanal` | `lancement.rs`, `input.rs`, `touches.rs`, `app.rs`, `inv.rs`, `carnet.rs` ; `tests.rs`, `tools.rs` (robot) ; `serveur.rs` (compteur via `lancement`) | `Window`, `EventLoop`, `ApplicationHandler`, `PhysicalKey`, `KeyCode`, `Key`, `NamedKey`, `CursorGrabMode`, `Fullscreen` | Fenêtre / entrées | Non | `fanal-client` | Faible côté serveur (aucun type winit dans la simulation) ; moyen côté client (`touches::Lien` sérialise `Key`/`KeyCode`) |
| `cpal` | `fanal` | `audio.rs` ; `serveur.rs` (compteur) | `Audio` (`_stream: Option<cpal::Stream>`), `Audio::open` (`default_host`, `build_output_stream`) | Audio (lecture) | Non | `fanal-client` | Faible : la simulation produit des événements logiques sans `cpal` ; ALSA requis à la compilation |
| `alsa-sys` | transitif via `cpal` | — | — | Système (audio) | Non | transitif `fanal-client` | Bloquant pour compiler sans ALSA système |
| `png` | `fanal` | `render.rs` (`save_png`, `reduire`, `load_png`), `app.rs` (captures/album) | encodage/décodage PNG CPU | Capture d'image | Non | `fanal-render` ou `fanal-client` | Faible : bibliothèque CPU pure |
| `pollster` | `fanal` | `render.rs`, `lancement.rs` | blocage sur futures wgpu | GPU | Non | `fanal-render` | Faible |
| `flate2` | `fanal` (direct, redondant) + `fanal-world` | `crates/fanal-world/src/save.rs` | compression zlib des régions | Sauvegarde | Oui (via `fanal-world`) | `fanal-world` uniquement | Faible |
| `serde`, `serde_json` | `fanal`, `fanal-protocol`, `fanal-world` | sauvegarde, réseau, `Meta` | `Serialize`/`Deserialize` | Sérialisation | Oui | partagé légitime | Faible |
| `glam` | `fanal`, `fanal-core`, `fanal-world` | simulation, géométrie | `Vec3`, `DVec3`, `Mat4`, `IVec3` | Mathématiques | Oui | partagé légitime | Faible |
| `bytemuck` | `fanal`, `fanal-core`, `fanal-world` | géométrie, blocs | `Pod`, `Zeroable` | Mémoire GPU/CPU | Oui (types neutres) | partagé légitime | Faible |
| `rustc-hash` | `fanal`, `fanal-world` | `Meta`, monde | `FxHashMap` | Hachage | Oui | partagé légitime | Faible |
| `fanal-core`, `fanal-world`, `fanal-protocol` | chemin | — | — | Noyaux neutres | Oui | partagé légitime | Faible |
| `robot` (feature) | `fanal` | `bench.rs`, `tests.rs`, `tools.rs` | bancs et outils | Tests uniquement | Non | reste dans `fanal` ou paquet d'outils | Faible |

### 4.4 Preuves de liaison du binaire serveur

**[État actuel]** Sur `target/release/fanal-server` :

- `ldd` : uniquement `linux-vdso.so.1`, `libgcc_s.so.1`, `libm.so.6`, `libc.so.6`, `ld-linux-x86-64.so.2`. `readelf -d` (NEEDED) : mêmes bibliothèques. Aucune dépendance dynamique à `libasound`, X11 ou Wayland.
- `strings` : occurrences de `wgpu_core` (4), `wgpu_hal` (4), `wgpu_types` (4), `winit` (24), `cpal` (14), `alsa` (6), `wayland` (36), `x11rb` (11), `xkbcommon` (4), `naga` (4), `libasound` (0).
- `nm -C` : symboles `wgpu` (2), `winit` (20), `cpal` (3), `alsa` (2), `wayland` (9), `x11rb` (3), `xkbcommon` (0), `naga` (0).
- `size` : `text 2 359 129`, `data 39 120`, `bss 1 240`, `dec 2 399 489`.
- Tailles : `target/release/fanal` = 14 399 376 octets ; `target/release/fanal-server` = 3 277 304 octets.

**[État actuel]** Ces mesures prouvent que le code de `wgpu`, `winit` et `cpal` est présent dans le binaire serveur (référencé par des chaînes ou des symboles) même s'il n'est pas exécuté. Elles ne prouvent pas une utilisation à l'exécution : les compteurs restent à 0 et le serveur tourne sans `DISPLAY` ni `/dev/dri` ni `/dev/snd`.

## 5. Chemin d'exécution serveur

### 5.1 Schéma textuel du chemin réel

**[État actuel]** Chemin constaté dans `src/bin/fanal_server.rs` et `src/serveur.rs` :

```
src/bin/fanal_server.rs::main
  └─ fanal::serveur::executer(&args)                          serveur.rs:435
       ├─ analyser_arguments(&args)                            serveur.rs:101  (usage : 68)
       ├─ lancer(config)                                       serveur.rs:451
       │    ├─ resoudre_monde(nom, dossier, …)                 serveur.rs:171
       │    ├─ Game::create / Game::create_opts / Game::open   game.rs:242 / 245 / 291
       │    ├─ world.desactiver_maillage()                     fanal-world
       │    ├─ attendre_pret(&mut game)                        serveur.rs:211
       │    ├─ SessionHote::demarrer_avec(&mut game, …)        session.rs
       │    ├─ boucle(&mut game, session, …)                   serveur.rs:355
       │    │    ├─ SessionHote::evenements(&mut game)         session.rs
       │    │    ├─ SessionHote::tick(&mut game, None, …)      session.rs
       │    │    │    └─ Game::update_hote → update / update_interne / act / survive / …
       │    │    ├─ Game::etat_reseau()                        game.rs:2249 (hôte)
       │    │    └─ instantanés 30 Hz (SessionHote)
       │    ├─ SessionHote::arreter(&mut game)                 session.rs (sauvegarde + Ferme)
       │    └─ Game::save()                                    game.rs:414
       └─ bilan : render::instances_creees(), render::moteurs_crees(),
          audio::sorties_ouvertes(), lancement::fenetres_creees()   serveur.rs:635-638
```

### 5.2 Détail par appel important

**[État actuel]**

| Étape | Fichier / symbole | Rôle | Types et dépendances | Effets de bord |
|---|---|---|---|---|
| Entrée binaire | `src/bin/fanal_server.rs::main` | transmet les arguments | `fanal::serveur` | aucun |
| Analyse | `serveur.rs::analyser_arguments` (101), `usage` (68) | options CLI (`--monde`, `--port`, `--duree`, etc.) | `std`, `Config` | écrit sur stdout en cas d'erreur |
| Résolution | `serveur.rs::resoudre_monde` (171) | nom ou dossier de monde | `std::fs`, `Game::list_worlds`, `Meta` | lecture du dossier `mondes/` |
| Création/ouverture | `game.rs::create` (242), `create_opts` (245), `open` (291) | monde, `Meta`, `World`, `Joueur` | `fanal-world`, `fanal-core`, `Meta`, `Rng` | lecture/écriture de `mondes/<nom>/` |
| Maillage désactivé | `World::desactiver_maillage` | aucun maillage CPU | `fanal-world` | indicateur interne |
| Attente prêt | `serveur.rs::attendre_pret` (211) | génération initiale bornée | `Game`, `World`, threads de génération | attente |
| Session hôte | `SessionHote::demarrer_avec` | rôle hôte, réseau TCP/UDP, UPnP selon option | `reseau`, `session`, `upnp`, `std::net` | ouvre les sockets, écrit le port |
| Boucle | `serveur.rs::boucle` (355) | horloge monotone, 120 ticks/s, 30 Hz instantanés | `SessionHote`, `Game`, `EntreeSimulation` (`None`) | ticks, réseau, sauvegarde auto |
| Tick | `SessionHote::tick` → `Game::update_hote` → `update` / `update_interne` | simulation autoritaire | `fanal-core`, `fanal-world`, `fanal-protocol` | mutation de `Game` |
| Instantané | `Game::etat_reseau` (2249) | état réseau de l'hôte | `EtatReseau` (`fanal-protocol`) | aucun |
| Arrêt | `SessionHote::arreter`, `Game::save` (414) | sauvegarde et `Ferme` aux invités | `save`, `flate2`, `serde` | écrit `monde.json`, régions, `.bak` |
| Bilan | `serveur.rs:635-638` | affiche les compteurs | `render`, `audio`, `lancement` | lecture seule des compteurs |

**[État actuel]** Dépendances chargées à la compilation mais **jamais appelées** sur ce chemin à l'exécution : `Renderer`, `wgpu`, `winit`, `cpal`, `Audio`, `png`, `pollster`, `lancement`. Les seuls points de contact du chemin serveur avec ces modules sont les quatre lectures de compteurs (lignes 635-638) et, indirectement, les imports de `game.rs` (`render::{Camera, Frame, Renderer}`, `models`, `sculpt`) qui restent compilés dans `Game`.

### 5.3 Les quatre notions distinguées

**[État actuel]**

| Notion | `wgpu` / `winit` / `cpal` | `render` / `audio` / `lancement` |
|---|---|---|
| Appelé à l'exécution (chemin serveur) | non | non (sauf compteurs en lecture) |
| Compilé pour la cible `fanal-server` | oui (dépendances obligatoires du paquet `fanal`) | oui (`src/*.rs` du paquet) |
| Lié au binaire `fanal-server` | oui (symboles et chaînes présents, section 4.4) | oui |
| Présent dans le graphe Cargo | oui (paquet `fanal` → 178 paquets uniques) | oui |

**[État actuel]** Le serveur n'ouvre ni fenêtre, ni `Renderer`, ni sortie audio : `DISPLAY` et `WAYLAND_DISPLAY` absents, `/dev/dri` et `/dev/snd` absents, compteurs `Renderer 0 instance(s)`, `audio 0 sortie(s)`, `fenêtre 0 boucle(s)` (section 25).

## 6. Chemin d'exécution client

**[État actuel]** Point d'entrée : `src/main.rs::main` → `fanal::lancer` (`lancement::lancer`, ligne 428).

```
src/main.rs::main
  └─ lancement::lancer (428)
       ├─ EventLoop::new (winit) ; FENETRES++ (lancement::fenetres_creees)
       ├─ Renderer::instance() (wgpu) → Main { inst, … }
       └─ EventLoop::run_app(Main)
            ├─ Main::resumed (85)
            │    ├─ Window (winit) + inst.create_surface
            │    ├─ Renderer::new (render.rs:425) : GPU, pipelines, shaders
            │    ├─ App::new (app.rs:356) : Audio::new(sound) → cpal::default_host / build_output_stream
            │    └─ App::new_en_chargement (366) : thread audio::bank() ; App::coquille (293) : atlas UI
            ├─ window_event / RedrawRequested → App::tick (613)
            │    ├─ App::sounds (551) : vide g.evenements → Audio::play / Audio::mood
            │    ├─ App::reseau_evenements (2193) : SessionHote / SessionInvite
            │    ├─ menu ou Game::update / Game::update_invite / SessionHote::tick
            │    ├─ Game::frame (&mut Renderer) (1484) → Frame
            │    ├─ Renderer::draw (1747) → present
            │    └─ captures F2 / mode photo → Renderer::capture (2347) → PNG
            └─ exiting → App::finish (2082)
                 ├─ Game::save si non invité
                 ├─ Settings::store (mondes/reglages.json)
                 └─ fermeture réseau (SessionHote::arreter / SessionInvite)
```

**[État actuel]**

- **Fenêtre** : `winit` dans `lancement.rs` (`EventLoop`, `Window`, `ApplicationHandler`, `PhysicalKey`, `CursorGrabMode`, `Fullscreen`), `app.rs` (`KeyCode` pour les raccourcis UI), `input.rs`, `touches.rs`, `inv.rs`, `carnet.rs`, `tests.rs`, `tools.rs`. Résolution, redimensionnement, plein écran : gérés dans `lancement.rs`/`app.rs` via `winit` et la surface `wgpu`.
- **GPU** : `Renderer::instance()` puis `Renderer::new` dans `Main::resumed` ; shaders WGSL dans `src/shaders/*.wgsl` (8 fichiers, 998 lignes) ; `Game::frame` produit un `Frame` (caméra, instances, particules, main, sélection) consommé par `Renderer::draw`.
- **Audio** : `App::new` ouvre `cpal` (`Audio::new` → `Audio::open`, `cpal::default_host`, `build_output_stream`) ; la banque de sons est synthétisée par `audio::bank()` dans un thread de chargement ; `App::sounds` transforme les `EvenementSimulation` en `Audio::play`/`Audio::mood`.
- **Entrées** : `Input` (`src/input.rs`, types `winit`) → `Input::commandes()` produit `EntreeSimulation` (`fanal-core`) une fois par image ; `Game::update` reçoit `Option<&EntreeSimulation>`.
- **Simulation locale** : `Game::update` (solo/invité) ou `SessionHote::tick` (hôte) ; en invité, `Game::update_invite` et application des instantanés/entités.
- **Interface** : `app.rs`, `ui.rs`, `font.rs`, `carnet.rs`, `inv.rs`, `carte.rs`, `chargement.rs`, `credits.rs` ; atlas UI construit par `App::coquille` et poussé à `Renderer` (`set_ui_atlas`).
- **Sauvegarde** : `App::finish` (et sauvegarde auto de l'hôte via `SessionHote`) appelle `Game::save` ; réglages client dans `mondes/reglages.json` via `Settings::store`.
- **Fermeture** : `exiting` → `App::finish` ; erreurs GPU → sauvegarde, `plantage.log`, message (voir `ARCHITECTURE.md`).

## 7. Matrice des responsabilités

**[État actuel]** Matrice remplie à partir du code lu (`client` = binaire `fanal` ; `serveur` = binaire `fanal-server`).

| Responsabilité | Client | Serveur | Partagée | Module actuel | Destination cible |
|---|---|---|---|---|---|
| Fenêtre | oui | non | non | `lancement`, `app` | `fanal-client` |
| GPU | oui | non | non | `render`, `lancement` | `fanal-render` (usage), `fanal-client` (cycle de vie) |
| Audio | oui (lecture) | non | non | `audio` | `fanal-client` |
| Entrées | oui | non | non | `input`, `touches`, `app`, `lancement` | `fanal-client` |
| Simulation | oui (locale ou hôte) | oui (autoritaire) | oui | `game` + 22 fichiers `impl Game` | noyau simulation (`fanal`/`fanal-core`) |
| Physique | oui | oui | oui | `game`, `mobs`, `joueur`, `world` | noyau simulation |
| Mobs | oui (prédiction/rendu) | oui | oui | `mobs`, `mobs_geo` | simulation + `fanal-render` (géo) |
| Météo | oui | oui | oui | `meteo`, `meteo_geo`, `env` (core) | simulation + `fanal-render` (géo) |
| Monde | oui | oui | oui | `fanal-world`, `fanal-core::env` | `fanal-world` |
| Sauvegarde | oui | oui | oui | `game::save`, `fanal-world::save`, `etat_partie` | `fanal-world` + `fanal` |
| Réseau | oui | oui | oui | `reseau`, `session`, `upnp`, `fanal-protocol` | `fanal-protocol` + `fanal` |
| Interface | oui | non | non | `ui`, `font`, `app`, `carnet`, `inv`, `carte` | `fanal-client` |
| Statistiques | oui | oui | oui | `stats`, `fanal-core::stats_simulation` | `fanal-core` (`StatsSim`) + `fanal` (`StatsReseau`) |
| Inventaire | oui | oui | oui | `inv`, `survie`, `items` | noyau simulation + client (UI) |
| Particules | oui | non | non | `game` (`parts`, `chips`, `feuilles`, `particles`, `spark`) | `fanal-render` (préparation) |
| Sons logiques | oui | oui | oui | `fanal-core::evenements_simulation`, `fanal-protocol::sons` | `fanal-core` / `fanal-protocol` |
| Lecture audio | oui | non | non | `audio` | `fanal-client` |
| Géométrie | oui | non (sauf `fanal-world::mesh` prête mais non appelée) | partiellement | `geometrie_types` (core), `*_geo`, `models`, `sculpt`, `mesh` | `fanal-core` (types), `fanal-render` (géo), `fanal-world` (maillage) |

**[État actuel]** Remarque : le serveur exécute la simulation, la physique, les mobs, la météo, le monde, la sauvegarde, le réseau, les statistiques, l'inventaire et produit des sons logiques ; il n'exécute ni fenêtre, ni GPU, ni audio réel, ni interface, ni particules, ni géométrie. `fanal-world::mesh` reste compilé mais n'est pas appelé (`0 colonne(s) maillée(s)`).

## 8. Inventaire de `Game`

### 8.1 Structure

**[État actuel]** `src/game.rs:51` : `pub struct Game` comporte **73 champs** : 65 `pub`, 1 `pub(crate)` (`libelles`), 7 privés (`acc_hote`, `blocs_attente`, `acc`, `lamp_t`, `tick_t`, `flow_t`, `ph_t`). Aucun champ ne porte directement de type `wgpu`, `winit` ou `cpal`. Le couplage graphique de `Game` vient des méthodes (section 9) et des imports `use crate::render::{Camera, Frame, Renderer};` (`game.rs:13`), `models`, `sculpt`, etc.

**[État actuel]** Méthode de classification : chaque champ reçoit **une seule** catégorie (exclusive) d'après son usage dominant constaté dans le code. Les totaux sont donc additifs et ne comptent aucun champ deux fois. Pour tous les champs : lecture/écriture par les méthodes de `Game` ; utilisation client = via le rendu/l'interface quand affiché ; utilisation serveur = via la simulation, le réseau et la sauvegarde ; dépendance graphique/audio directe = aucune (seulement des dépendances indirectes via les méthodes de présentation ou `EvenementSimulation`).

### 8.2 Synthèse chiffrée

**[État actuel]**

| Catégorie | Sens | Nombre | Champs |
|---|---|---|---|
| A | État de simulation | 41 | `world`, `joueurs`, `acc_hote`, `time`, `clock`, `rng`, `acc`, `alpha`, `barques`, `ham_t`, `ham_n`, `mot`, `autosave`, `ready`, `flow`, `drops`, `chests`, `furnaces`, `decay`, `dusk_day`, `tick_t`, `flow_t`, `mobs`, `shots`, `mob_acc`, `spawn_t`, `no_spawn`, `seeded`, `ph_t`, `nefs`, `levi`, `levi_day`, `levi_wait`, `omen`, `aube`, `darts`, `shoot_t`, `melodie_jouant`, `melo_t`, `melo_i`, `sky` |
| B | État de présentation | 7 | `oeil`, `lamps`, `lamp_t`, `toast`, `picked`, `outside`, `fait` |
| C | Ressources client | 0 | — |
| D | État partagé | 11 | `local`, `role`, `absents`, `entrees_distantes`, `seqs_invites`, `seq_invite_local`, `noms`, `blocs_attente`, `tick_reseau`, `evenements`, `stats` |
| E | État persistant | 3 | `meta`, `dir`, `derniere_sauvegarde_ok` |
| F | Adaptateurs | 5 | `libelles`, `balance`, `particules`, `entites_pct`, `freeze_time` |
| G | Responsabilités mixtes | 6 | `parts`, `near_lamps`, `expo`, `open_s`, `quake`, `near_ph` |
| — | **Total** | **73** | |

**[État actuel]** Champs concernés par les sauvegardes : **13** — 11 champs sérialisés (`meta` porte les 52 clés de `monde.json`, `world` les régions, `joueurs`, `time`, `barques`, `drops`, `chests`, `furnaces`, `dusk_day`, `mobs`, `nefs`) plus `dir` (emplacement du monde) et `derniere_sauvegarde_ok` (résultat de la dernière sauvegarde, lu par `fanal-server`). `autosave` est un minuteur non sérialisé.

**[État actuel]** Champs candidats à une extraction future hors du cœur de simulation : **B + G + F = 18** (12 directs B/F et 6 mixtes G à refactorer d'abord ; `parts`, `near_lamps`, `expo`, `open_s`, `quake`, `near_ph` sont alimentés par la simulation mais ne servent qu'au rendu). Champs encore indéterminés : **0**. Aucun champ n'a été déplacé.

### 8.3 Inventaire détaillé des champs

**[État actuel]** Colonnes : catégorie (A–G), responsabilité, persistance, destination envisagée, risque d'extraction. « Persisté » = contenu de sauvegarde ; « emplacement » = utilisé pour localiser la sauvegarde ; « résultat » = indicateur de succès de `save`.

| Champ | Type | Cat. | Responsabilité | Persistance | Destination envisagée | Risque |
|---|---|---|---|---|---|---|
| `meta` | `Meta` | E | métadonnées du monde (52 clés) | oui (`monde.json`) | reste `fanal` (F3) | élevé (format) |
| `dir` | `Option<PathBuf>` | E | dossier du monde | emplacement | reste `fanal` | faible |
| `derniere_sauvegarde_ok` | `bool` | E | résultat de `Game::save` | résultat | reste `fanal` | faible |
| `world` | `World` | A | blocs, régions | oui (régions) | `fanal-world` | faible |
| `joueurs` | `Vec<Joueur>` | A | état des joueurs | oui | cœur simulation | moyen |
| `acc_hote` | `f32` | A | accumulateur du pas fixe hôte | non | cœur simulation | faible |
| `time` | `f64` | A | heure du monde | oui | cœur simulation | faible |
| `clock` | `f32` | A | horloge de simulation | non | cœur simulation | faible |
| `rng` | `Rng` | A | tirage déterministe | non | cœur simulation | faible |
| `acc` | `f32` | A | accumulation des pas locaux | non | cœur simulation | faible |
| `alpha` | `f32` | A | interpolation des pas | non | cœur simulation | faible |
| `barques` | `Vec<Barque>` | A | barques | oui | cœur simulation | moyen |
| `ham_t` | `f32` | A | minuteur des hameaux | non | cœur simulation | faible |
| `ham_n` | `([i32; 3], u8)` | A | dernier hameau observé | non | cœur simulation | faible |
| `mot` | `u32` | A | état des hameaux | non | cœur simulation | faible |
| `autosave` | `f32` | A | minuteur de sauvegarde auto | non | cœur simulation | faible |
| `ready` | `bool` | A | monde prêt | non | cœur simulation | faible |
| `flow` | `FxHashSet<IVec3>` | A | cellules d'eau actives | non | cœur simulation | faible |
| `drops` | `Vec<Drop>` | A | objets au sol | oui | cœur simulation | moyen (type F3) |
| `chests` | `FxHashMap<(i32,i32,i32), Vec<Stack>>` | A | coffres | oui | cœur simulation | moyen |
| `furnaces` | `FxHashMap<(i32,i32,i32), Furnace>` | A | fourneaux | oui | cœur simulation | moyen |
| `decay` | `Vec<IVec3>` | A | blocs à dégrader | non | cœur simulation | faible |
| `dusk_day` | `u32` | A | jour du crépuscule | oui | cœur simulation | faible |
| `tick_t` | `f32` | A | minuteur de tick | non | cœur simulation | faible |
| `flow_t` | `f32` | A | minuteur d'eau | non | cœur simulation | faible |
| `mobs` | `Vec<Mob>` | A | créatures | oui | cœur simulation | moyen |
| `shots` | `Vec<Shot>` | A | projectiles | non | cœur simulation | faible |
| `mob_acc` | `f32` | A | accumulation des mobs | non | cœur simulation | faible |
| `spawn_t` | `f32` | A | minuteur d'apparition | non | cœur simulation | faible |
| `no_spawn` | `bool` | A | interdiction d'apparition | non | cœur simulation | faible |
| `seeded` | `bool` | A | graine initialisée | non | cœur simulation | faible |
| `ph_t` | `f32` | A | minuteur des phares | non | cœur simulation | faible |
| `nefs` | `Vec<Nef>` | A | néfs | oui | cœur simulation | moyen |
| `levi` | `Option<Levi>` | A | Léviathan | non | cœur simulation | moyen |
| `levi_day` | `u32` | A | jour du Léviathan | non | cœur simulation | faible |
| `levi_wait` | `f32` | A | attente du Léviathan | non | cœur simulation | faible |
| `omen` | `u32` | A | présage | non | cœur simulation | faible |
| `aube` | `bool` | A | accélération de l'aube | non | cœur simulation | faible |
| `darts` | `Vec<Shot>` | A | dards | non | cœur simulation | faible |
| `shoot_t` | `f32` | A | minuteur des tirs | non | cœur simulation | faible |
| `melodie_jouant` | `bool` | A | lecture du composeur | non | cœur simulation | faible |
| `melo_t` | `f32` | A | minuteur de mélodie | non | cœur simulation | faible |
| `melo_i` | `usize` | A | index de mélodie | non | cœur simulation | faible |
| `sky` | `Meteo` | A | météo (pluie, éclairs) | non | cœur simulation | faible |
| `oeil` | `Option<(DVec3, f32, f32)>` | B | œil du mode photo | non | vue / caméra | faible |
| `lamps` | `FxHashMap<(i32,i32,usize), Vec<[i32; 3]>>` | B | lampadaires par colonne | non | préparation visuelle | moyen |
| `lamp_t` | `f32` | B | minuteur des lampes | non | préparation visuelle | faible |
| `toast` | `Vec<(String, f32)>` | B | notifications HUD | non | client / interface | faible |
| `picked` | `Vec<(Stack, f32)>` | B | ramassages à afficher | non | client / HUD | faible |
| `outside` | `bool` | B | exposition au ciel | non | rendu / HUD | faible |
| `fait` | `Option<(usize, f32)>` | B | étape franchie affichée | non | client / HUD | faible |
| `local` | `usize` | D | joueur local | non | cœur simulation / réseau | faible |
| `role` | `RoleJeu` | D | rôle réseau | non | `fanal-core` (déjà réexporté) | faible |
| `absents` | `Vec<bool>` | D | joueurs déconnectés | non | réseau / session | faible |
| `entrees_distantes` | `Vec<Option<EntreeJoueur>>` | D | entrées distantes (hôte) | non | réseau | faible |
| `seqs_invites` | `Vec<u32>` | D | séquences par invité | non | réseau | faible |
| `seq_invite_local` | `u32` | D | séquence de l'invité | non | réseau | faible |
| `noms` | `Vec<String>` | D | noms pour les messages | non | réseau / session | faible |
| `blocs_attente` | `Vec<BlocReseau>` | D | blocs reçus en attente | non | réseau | faible |
| `tick_reseau` | `u32` | D | compteur d'instantanés | non | réseau | faible |
| `evenements` | `Vec<EvenementSimulation>` | D | événements logiques (plafond 64) | non | `fanal-core` (déjà) | faible |
| `stats` | `StatsSim` | D | statistiques de simulation | non | `fanal-core` (déjà) | faible |
| `libelles` | `LibellesCommandes` | F | libellés de commandes injectés par le client | non | `fanal-core` (déjà) | faible |
| `balance` | `bool` | F | option vue (suit le pas/chocs) | non | client (réglages) | faible |
| `particules` | `u8` | F | qualité des particules | non | client (réglages) | faible |
| `entites_pct` | `u8` | F | distance des entités | non | client (réglages) | faible |
| `freeze_time` | `bool` | F | gel du temps (option) | non | client (réglages) | faible |
| `parts` | `Vec<Particle>` | G | particules simulées et dessinées | non | préparation visuelle | moyen |
| `near_lamps` | `Vec<Vec4>` | G | lampadaires proches pour la lumière | non | préparation visuelle | moyen |
| `expo` | `f32` | G | exposition (brume/éclairage) | non | rendu | moyen |
| `open_s` | `f32` | G | ouverture ciel, adoucie (brume grottes) | non | rendu | moyen |
| `quake` | `f32` | G | intensité du tremblement (vue) | non | vue / caméra | moyen |
| `near_ph` | `Vec<([i32; 3], bool)>` | G | phares proches (base, allumé) | non | préparation visuelle | moyen |

## 9. Analyse des méthodes

### 9.1 Volumétrie

**[État actuel]** 243 méthodes `impl Game` réparties dans 23 fichiers : `game` 44, `mobs` 34, `survie` 29, `chant` 15, `nef` 14, `leviathan` 14, `optique` 11, `hameaux` 10, `phares` 9, `equerre` 8, `meteo` 7, `celeste` 7, `barque` 7, `carnet` 6, `joueur` 6, `gobe` 6, `truelle` 6, `retour` 3, `nef_geo` 3, `mobs_geo` 2, `meteo_geo` 1, `album` 1.

### 9.2 Classification exclusive (total 243)

**[État actuel]**

| Classe | Définition | Nombre | Exemples |
|---|---|---|---|
| 1 | Simulation pure (lecture, calcul déterministe, sans mutation) | 58 | `joueur_vise`, `placement`, `held`, `glow`, `expo_but`, `part_facteur`, `cap_particules`, `shade_at`, `held_key` |
| 2 | Simulation avec mutation | 126 | `update_hote`, `pas_distant`, `update_invite`, `act`, `survive`, `break_block`, `place`, `mood` |
| 3 | Présentation pure (géométrie CPU, caméra, instances, sans GPU) | 28 | `part_geo`, `select_geo`, `drop_geo`, `meteo_geo`, `mobs_geo`, `gardien_geo`, `joueurs_geo`, `beacons`, `camera`, `hand`, `inst`, `raies` |
| 4 | Présentation avec mutation | 7 | `plafonner_particules`, `chips`, `feuilles`, `particles`, `frame`, `spark`, `nef_geo` (adaptateur `Renderer`) |
| 5 | Initialisation client | 0 | — |
| 6 | Initialisation de partie | 3 | `create`, `create_opts`, `open` |
| 7 | Sauvegarde | 1 | `save` |
| 8 | Réseau | 15 | `update_hote`, `update_hote_interne`, `pas_distant`, `update_invite`, `appliquer_etat_local`, `appliquer_nefs`, `recevoir_bloc`, `appliquer_blocs_attente`, `blocs_modifies`, `blocs_modifies_reference`, `etat_reseau`, `appliquer_etat`, `assurer_joueur`, `retirer_joueur_reseau`, `ajouter_joueur` |
| 9 | Adaptation | 3 | `sound`, `say`, `say_duree` |
| 10 | Méthodes mixtes (simulation + présentation dans le même corps) | 2 | `update`, `update_interne` |

**[État actuel]** Les classes 8 à 10 sont comptées comme classes propres ; la somme (58 + 126 + 28 + 7 + 0 + 3 + 1 + 15 + 3 + 2 = 243) est exacte. Les méthodes de présentation pure peuvent être spécifiques au rendu sans devoir aller dans `fanal-core` (section 10).

### 9.3 Méthodes prioritaires à séparer

**[État actuel]** Par ordre de priorité architecturale :

1. **`Game::frame`** (`game.rs:1484`, `pub fn frame(&mut self, r: &mut Renderer, fov: f32, show_hand: bool) -> Frame`) : assemble la caméra, les instances, les particules, la main et la sélection en un `Frame` consommé par `Renderer::draw`. C'est la méthode qui produit un objet GPU (`Frame`) en prenant `&mut Renderer`. La sortir de `Game` (fonction libre dans un module de vue ou dans `fanal-render`) supprime un des usages de `Renderer` dans `game.rs` et clarifie la frontière simulation → présentation.
2. **`Game::camera`** (`game.rs:1426`, `pub fn camera(&self, fov: f32) -> Camera`) : produit `render::Camera` (type GPU, 51 occurrences dans `render.rs`). La déplacer avec la vue ou la remplacer par une donnée neutre (position, cap, fov) coupe l'import `Camera` de `game.rs`.
3. **`Game::drop_geo`** (`game.rs:1680`, `fn drop_geo(&self, r: &Renderer, cam: DVec3, out: &mut Vec<(usize, EInst)>)`) et **`Game::hand`** (`game.rs:1736`, `fn hand(&self, r: &Renderer, cam: &Camera, …)`) : lisent des ressources GPU (`Renderer`) pour la géométrie de la main et des objets au sol. Sans elles, `game.rs` n'a plus besoin de `&Renderer`.
4. **`nef::Game::nef_geo`** (`nef.rs:546`, `pub fn nef_geo(&mut self, r: &mut Renderer, …)`) : même motif dans `nef.rs`, qui importe `crate::render::Renderer` (`nef.rs:9`). **`carnet::album_preparer`** (`carnet.rs:206`, `pub fn album_preparer(&mut self, r: &crate::render::Renderer)`) : seul autre module de jeu important `Renderer` pour préparer l'album.
5. **`Game::update` / `Game::update_interne`** (`game.rs:536`, `553`, privé) : le corps mélange simulation et état de présentation (`parts`, `near_lamps`, `expo`, `open_s`, `quake`, `near_ph`, `mob_acc`…). Réduire ce mélange est un préalable à la sortie des champs G, mais c'est un travail plus lourd et plus risqué que le déplacement de `frame`/`camera`.
6. **Adaptateurs `sound`/`say`/`say_duree`** (`survie.rs:17`, `game.rs:524`, `528`) : `sound` pousse dans `evenements` (déjà neutre, plafond 64) ; ces méthodes sont déjà compatibles avec un serveur sans moteur audio.

**[Hypothèse]** La séparation de `frame`, `camera`, `drop_geo`, `hand` et `nef_geo`/`album_preparer` suffirait à rendre `game.rs` et `nef.rs` indépendants de `render` à la compilation (hors types neutres `EV`/`EInst`/`UV` déjà dans `fanal-core`). À vérifier lors de P3.1-F6.

**[Décision]** Ne pas déplacer `Game` ni ses 73 champs en F4 ; la priorité est la frontière de présentation (`frame`/`camera`) avant toute extraction de crate.

## 10. Analyse du rendu

### 10.1 Modules et dépendances

**[État actuel]** `src/render.rs` concentre : `HDR`/`LDR` (13-14), `Globals` (22), `Camera` (51), `Frame` (73), `Model` (270), `Renderer` (275), `Renderer::new_interne` (430), `Renderer::draw` (1747), `Renderer::capture` (2347), et l'encodage PNG CPU `save_png` (2392), `reduire` (2407), `load_png` (2441). 326 occurrences de symboles `wgpu`/GPU dans ce fichier. Les shaders sont 8 fichiers WGSL dans `src/shaders/` (998 lignes) ; ils ne sont pas modifiés en F4.

**[État actuel]** Modules liés au rendu ou à la géométrie : `render`, `lancement` (surface/instance), `geometrie_types` (core : `EV`, `EInst`, `UV` réexportés par `render`), `env` (core : `Sky`), `meteo_geo`, `mobs_geo`, `nef_geo`, `models`, `sculpt`, `textures`, `mesh` (fanal-world), `font`, `ui`, `optique` (11 méthodes `Game`), `barque`, `leviathan`, `phares`, `celeste`, `chant`, `equerre`, `truelle`, `gobe` (`pose`), `carnet` (album), `app` (coordination). Les imports directs de `render` sont 8 modules : `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`.

### 10.2 Trois couches potentielles

**[État actuel]** Pour chaque symbole important, couche réelle et raison :

| Couche | Contenu | Symboles concernés | Statut |
|---|---|---|---|
| 1 — Données neutres | types mémoire, constantes, données d'entrée du rendu, sans GPU ni fenêtre | `EV`, `EInst`, `UV` (`fanal-core::geometrie_types`), `Sky` (`fanal-core::env`), `StatsSim` | Déjà dans `fanal-core` ; couche 1 propre |
| 2 — Préparation visuelle | construction CPU de géométrie, instances, lumière, particules | `Game::part_geo`, `select_geo`, `drop_geo` (partie calcul), `meteo_geo`, `mobs_geo`, `nef_geo` (calculs `Nef::mesh`, `gardien_geo`, `joueurs_geo`, `avatar_geo`), `models`, `sculpt`, `beacons`, `lamps`, `raies`, `inst`, `held_key`, `spark` | Mélange : la plupart sont pures (couche 2) mais certaines prennent `Renderer`/`Camera` (couche 3) et restent des méthodes de `Game` |
| 3 — Exécution graphique | instance/surface GPU, pipelines, buffers, textures, shaders, présentation, capture | `Renderer` (instance, `new`, `draw`, `capture`, `set_ui_atlas`), `Frame`, `Camera`, `Globals`, `Model` (partie GPU), `lancement::{Main, Win}`, `audio` (hors rendu, couche client) | Dans `fanal` ; dépend de `wgpu`, `winit`, `png`, `pollster` |

**[État actuel]** Symboles mixtes (couche 2 + 3) : `Game::frame` (assemble données et objets GPU), `Game::camera` (type `Camera` GPU), `Game::hand`/`drop_geo` (lisent `Renderer`), `Game::nef_geo` (prend `&mut Renderer`), `carnet::album_preparer` (prend `&Renderer`), `render::Renderer` (mélange pipelines, dessin, capture PNG CPU). `geometrie_types` et `env` sont déjà neutres.

**[Décision]** Toute la géométrie n'a pas à vivre dans `fanal-core` : `fanal-core` garde les types neutres (couche 1) ; la préparation visuelle (couche 2) appartient à `fanal-render` ; l'exécution graphique (couche 3) appartient à `fanal-render` et son cycle de vie au client. Aucun déplacement en F4.

## 11. Analyse de l'audio

**[État actuel]** `src/audio.rs` (2 059 lignes) contient : `SR` (12), `Cmd` (19), `Audio` (29, avec `_stream: Option<cpal::Stream>`), `Bank` (35), `bank()` (206, synthèse), `Mixer` (1269), `fill` (1441), `sorties_ouvertes` (1727), `Audio::muet` (1733), `installer` (1743), `Audio::new` (1753), `Audio::open` (1758 : `cpal::default_host`, `build_output_stream`), `Audio::mood` (1798), `Audio::play` (1804), `audio::render` (1853, WAV pour `tools.rs:92`).

**[État actuel]** Découpage par couche :

1. **Identifiants de sons** : `Sfx`, `Snd` dans `fanal-protocol::sons` (déjà extrait).
2. **Événements logiques** : `EvenementSon` et `EvenementSimulation` dans `fanal-core::evenements_simulation` ; `Game.evenements: Vec<EvenementSimulation>` (plafond 64 via `Game::sound`, `survie.rs:17`).
3. **Paramètres de position et de volume** : `EvenementSon` (`fanal-core`) pour le logique ; `Cmd`/`Mixer` dans `audio.rs` pour la lecture.
4. **Tables de correspondance** : dans `audio.rs` (seul consommateur) ; huit constantes d'espèces explicites depuis E3-C3 (`ARGENTINE`, `CARAPIER`, `ECHASSIER`, `LAMPYRE`, `MOUTELLE`, `RODEUR`, `SOUFFLEUR`, `VEILLEUR`), plus `chant`, `survie`, `blocks::Snd`, `noise::Rng`.
5. **Chargement/synthèse des sons** : `audio::bank()` (synthèse en thread côté client), `Bank`.
6. **Lecture audio réelle** : `cpal` (`Audio::open`, `default_host`, `build_output_stream`), `Mixer::fill`.
7. **Ressources et flux** : `_stream: Option<cpal::Stream>`, récepteurs de commandes ; côté serveur : aucun.

**[État actuel]** Le serveur n'a pas de moteur audio : `serveur.rs` n'importe `audio` que pour `audio::sorties_ouvertes()` (compteur, ligne 637). Le serveur ne lit ni ne vide `Game.evenements`, mais la simulation continue de produire les événements logiques (utiles au réseau via `EtatReseau.sons`). `audio::render` (WAV) n'est utilisé que par `tools.rs` (feature `robot`).

**[Décision]** Restent partagés : identifiants (`fanal-protocol::sons`), événements logiques (`fanal-core`), tables de sons tant qu'elles ne dépendent que de constantes neutres (à déplacer avec `audio` ou dans un module client). Devient exclusivement client : `audio.rs` (lecture `cpal`, mixage, synthèse, flux). Les banques de sons ne changent pas en F4.

## 12. Analyse des entrées et de la fenêtre

### 12.1 Utilisations résiduelles de `winit`

**[État actuel]**

| Fichier | Type winit | Fonction / usage | Direct/indirect | Côté | Neutralisation | Risque |
|---|---|---|---|---|---|---|
| `lancement.rs` | `Window`, `EventLoop`, `ApplicationHandler`, `PhysicalKey`, `CursorGrabMode`, `Fullscreen` | création fenêtre, boucle d'événements, capture souris, plein écran | direct | client | reste client | faible (client uniquement) |
| `input.rs` | `KeyCode`, `MouseButton` (via `winit`) | construction de `Input` puis `commandes()` | direct | client | reste client | faible |
| `touches.rs` | `Key`, `KeyCode`, `NamedKey` | `Lien(pub K, pub K, String)` sérialisé dans `Settings.touches` | direct | client | reste client | moyen (format de `reglages.json` à préserver) |
| `app.rs` | `KeyCode` | raccourcis UI et mode photo | direct | client | reste client | faible |
| `inv.rs`, `carnet.rs` | `KeyCode` | raccourcis panneaux | direct | client | reste client | faible |
| `tests.rs`, `tools.rs` | `KeyCode` | harnais robot (feature `robot`) | direct | tests | reste dans `fanal` | faible |

**[État actuel]** Mentions seulement (commentaires/docs) dans `lib.rs`, `main.rs`, `reseau.rs`, `serveur.rs`, `session.rs`, `credits.rs`. Aucun module de simulation (`game.rs`, `nef.rs`, `mobs.rs`, `barque.rs`, `session.rs`, `serveur.rs`, `reseau.rs`, `entree_simulation.rs`) n'importe `winit` : le graphe compte 0 arête vers `winit` (c'est une caisse externe). `entree_simulation` (`fanal-core`) est indépendant de `winit` ; `Input::commandes()` sert de frontière unique. Aucun contrôle du joueur n'est modifié en F4.

## 13. Graphe des modules

### 13.1 Méthode

**[État actuel]** Méthode identique à F3 : nœuds = `src/*.rs` (56) et `crates/fanal-core/src/*.rs` (8), soit 64 modules ; arêtes = imports `crate::…` et `fanal_core::…` hors commentaires, chaînes et blocs `#[cfg(test)] mod tests`, plus les déclarations `mod x;` non `pub mod` des fichiers non-`lib.rs` (les `pub mod` de `src/lib.rs` et `core/lib.rs` sont exclus, comme en F3) ; SCC par Tarjan. Le script reproduit exactement les métriques F2/F3.

### 13.2 Métriques

**[État actuel]**

| Métrique | Valeur F3 | Valeur F4 | Écart |
|---|---|---|---|
| Modules | 64 | 64 | 0 |
| Arêtes | 365 | 365 | 0 |
| Composantes fortement connexes | 42 | 42 | 0 |
| Grande SCC | 22 | 22 | 0 (mêmes 22 modules) |
| SCC cycliques | 2 | 2 | 0 |
| Cycles de taille 2 | 1 (`src::tests`, `src::tools`) | 1 | 0 |
| Imports directs de `render` | 8 | 8 | 0 |
| Imports directs de `game` | 30 | 30 | 0 |
| Imports directs de `audio` | 3 | 3 | 0 |
| Imports directs de `winit` / `wgpu` / `cpal` | 0 / 0 / 0 | 0 / 0 / 0 | 0 |
| Arêtes `fanal → fanal-core` | 7 | 7 | 0 |
| Arêtes `fanal-core → fanal` | 0 | 0 | 0 |
| Nœuds manquants (réexportés de `fanal-world`) | 9 | 9 | 0 |

**[État actuel]** Nœuds manquants (modules déclarés dans `src/lib.rs` par `pub use fanal_world::…`) : `blocks`, `coque`, `gen`, `geometrie`, `mesh`, `noise`, `ruins`, `save`, `world` (le module `section` de `fanal-world` n'a pas de contrepartie `src/`). Arêtes Cargo entre paquets : `fanal → core`, `fanal → protocol`, `fanal → world`, `core → protocol`, `world → protocol` ; aucune arête de retour.

**[État actuel]** Imports directs de `render` (8) : `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`. Imports directs de `game` (30) : `album`, `app`, `barque`, `bench`, `carnet`, `carte`, `celeste`, `chant`, `equerre`, `gobe`, `hameaux`, `inv`, `joueur`, `lancement`, `leviathan`, `meteo`, `meteo_geo`, `mobs`, `mobs_geo`, `nef`, `nef_geo`, `optique`, `phares`, `retour`, `serveur`, `session`, `survie`, `tests`, `tools`, `truelle`. Imports directs de `audio` (3) : `app`, `serveur`, `tools`. `fanal → fanal-core` (7) : `ambiance_simulation`, `entree_simulation`, `env`, `etat_partie`, `evenements_simulation`, `geometrie_types`, `stats` (plus les chemins `fanal_core::` internes à ces modules).

### 13.3 Graphe réel simplifié par responsabilités

**[État actuel]**

```
fanal-protocol (0 deps internes)
fanal-core ──► fanal-protocol
fanal-world ──► fanal-protocol
fanal
  ├─► fanal-core, fanal-world, fanal-protocol
  ├─► wgpu, winit, cpal, png, pollster (dépendances obligatoires du paquet)
  ├─ serveur ──► game, session, reseau, player, audio*, lancement*, render*   (* compteurs seulement)
  ├─ game ──► render, models, sculpt, carnet, gobe, joueur, nef, meteo, barque, leviathan, optique, items, statistiques… + fanal-core, fanal-world
  ├─ app ──► audio, render, input, touches, ui, font, carte, carnet, inv, menu, chargement, credits, session, game
  ├─ audio ──► chant, mobs, survie, ambiance_simulation (core)
  ├─ nef ──► render (Renderer), carnet, game…
  └─ lancement ──► app, render, input, touches, game…
```

**[État actuel]** Le graphe réel est un graphe très densément connecté autour de `game` (30 importateurs) et de la grande SCC de 22 modules. La frontière `fanal → fanal-core` est unidirectionnelle et propre.

### 13.4 Graphe cible proposé

**[Architecture cible]** (non implémenté)

```
fanal-protocol ◄── fanal-core ◄── fanal-simulation (cible, non créé)
      ▲                 ▲                ▲
      │                 │                │
fanal-world ────────────┴────────────────┤
                                         │
fanal-render ──► fanal-core, fanal-world (données neutres, géométrie CPU, GPU)
      ▲
      │
fanal-client ──► fanal-render, fanal-core, fanal-protocol, fanal-world, fanal-simulation
fanal-server ──► fanal-simulation, fanal-core, fanal-protocol, fanal-world
```

**[Décision]** La cible immédiate n'est pas de créer `fanal-simulation` mais de rendre `game`, `nef` et `serveur` indépendants de `render` à la compilation, puis d'extraire `fanal-render` et `fanal-client` (section 17).

### 13.5 Cycles empêchant actuellement l'extraction

**[État actuel]** Les cycles de modules sont au nombre de deux SCC cycliques : la grande SCC de 22 modules (`album`, `app`, `audio`, `barque`, `carnet`, `carte`, `chant`, `chargement`, `equerre`, `game`, `gobe`, `inv`, `joueur`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `retour`, `session`, `survie`, `truelle`) et la SCC `{tests, tools}`. Le cycle de taille 2 est `tests ↔ tools`. La grande SCC empêche d'isoler `game` d'`app`/`audio`/`carnet`/etc. sans couper d'abord les arêtes de présentation (`game → render`, `nef → render`) et les retours d'adaptation.

## 14. Cycles

**[État actuel]** Détail des cycles réels et de leur effet :

| Cycle (SCC) | Modules | Taille | Nature des arêtes | Effet sur l'extraction |
|---|---|---|---|---|
| Grande SCC | `album`, `app`, `audio`, `barque`, `carnet`, `carte`, `chant`, `chargement`, `equerre`, `game`, `gobe`, `inv`, `joueur`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `retour`, `session`, `survie`, `truelle` | 22 | `game` ↔ modules de gameplay ; `app` → `audio`/`render`/`carnet`/`session` ; `carnet` → `game`/`render` ; `chargement` → `app` ; `inv` → `app` ; `session` → `game`/`nef` | Empêche d'extraire `game` seul dans une crate sans faire partie du même paquet que les modules de gameplay |
| `{tests, tools}` | `tests`, `tools` | 2 | `tools → tests`, `tests → tools` (feature `robot`) | Sans effet sur la production ; n'est pas compilé par défaut |
| `game ↔ reseau` | — | — | Déjà supprimé au niveau modules par E2 (réexports) ; l'arête `game → reseau` reste | Faible ; `reseau` n'importe plus `game` |
| `audio ↔ mobs` | — | — | Supprimé par E3-C2 (Mood dans `fanal-core`) ; l'arête `audio → mobs` reste (tables) | Faible |
| `game → render` | — | — | Arête directe (import `render::{Camera, Frame, Renderer}`) | **Cycle potentiel** dès qu'un module de rendu importe `game` ou `Game` (c'est le cas via `frame` : `app` → `game` et `app` → `render`) ; bloque toute séparation de crate |
| `nef → render`, `carnet → render`, `serveur → render/audio/lancement` | — | — | Imports directs | Même effet, limité à trois modules |

**[État actuel]** Aucun cycle n'a été supprimé ni créé en F4 (aucun code modifié). Le cycle `audio → mobs → game → carnet → inv → app → audio` traverse toujours la grande SCC par les arêtes `game → carnet`, `carnet → game`, `inv → app`, `app → audio`.

## 15. Bloqueurs

### 15.1 Bloqueurs critiques (empêchent directement la compilation indépendante du serveur)

#### B1 — `fanal-server` est un binaire du paquet `fanal` et hérite de toutes ses dépendances obligatoires

- **[État actuel] Description** : le paquet `fanal` déclare `wgpu`, `winit`, `cpal`, `png`, `pollster` sans option ni feature ; Cargo les compile et les lie pour chaque binaire du paquet, dont `fanal-server`.
- **Preuve** : `Cargo.toml:19-21` (`[[bin]] name = "fanal-server"`), `cargo tree -p fanal-server --locked` échoue (code 101, ce n'est pas un paquet), `cargo tree -p fanal -i wgpu|winit|cpal` → chaîne unique `fanal` ; `nm`/`strings` sur le binaire serveur (section 4.4) ; compilation exigeant ALSA locale.
- **Fichiers** : `Cargo.toml`, `crates/fanal-core/Cargo.toml`, `crates/fanal-world/Cargo.toml`, `crates/fanal-protocol/Cargo.toml`.
- **Types concernés** : aucun type directement dans le manifeste ; dépendances `wgpu`/`winit`/`cpal`/`png`/`pollster` et transitives (`alsa-sys`, `wayland*`, `x11rb`, `wgpu-core`, `naga`…).
- **Risque** : toute machine sans ALSA système (ni en-têtes) ne peut pas compiler le serveur ; le binaire serveur embarque du code inutile (3,28 Mo).
- **Solution possible** : à l'étape P3.2-A, faire de `fanal` un paquet simulation + serveur sans dépendances graphiques, et déplacer rendu/client dans des paquets dédiés (`fanal-render`, `fanal-client`).
- **Solution alternative (rejetée comme solution principale)** : features Cargo optionnelles sur `fanal` (stratégie C) ; masque le couplage car `game.rs` importe `render` sans condition.
- **Tests nécessaires** : `cargo tree -p fanal -i wgpu` (attendu code 101 après extraction), compilation sans ALSA système, `cargo test --locked --test serveur_dedie`, scénario headless création + rechargement.
- **Ordre** : dernier verrou, à résoudre après B2/B3 (lots P3.2-A/B/C).
- **Critère de réussite** : `cargo build --release --locked --bin fanal-server` réussit dans un environnement sans ALSA, sans X11/Wayland, sans `libasound` ; `cargo tree` du paquet serveur ne contient plus `wgpu`, `winit`, `cpal`, `alsa-sys`.

#### B2 — `game.rs` importe directement `render` (types GPU) et des modules de modèles

- **[État actuel] Description** : `use crate::render::{Camera, Frame, Renderer};` (`game.rs:13`) ; `Game::camera` retourne `Camera`, `Game::frame` prend `&mut Renderer` et retourne `Frame`, `drop_geo`/`hand` prennent `&Renderer` ; `nef.rs:9` importe `Renderer` (`Game::nef_geo`), `carnet.rs:206` prend `&Renderer` (`album_preparer`). `game.rs` importe aussi `models`, `sculpt`.
- **Preuve** : lignes citées ; graphe : imports directs de `render` = `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`.
- **Fichiers** : `src/game.rs`, `src/nef.rs`, `src/carnet.rs`, `src/render.rs`, `src/models.rs`, `src/sculpt.rs`.
- **Types concernés** : `Camera`, `Frame`, `Renderer`, `Model`, `EInst`, `EV` (déjà neutre dans `fanal-core`), `Game`.
- **Dépendances** : `wgpu` via `render`, `glam`, `bytemuck`.
- **Risque** : impossible de compiler `game.rs` sans `render.rs` ; toute extraction de `fanal-render` crée un cycle si le rendu appelle `Game::frame`.
- **Solution possible** : sortir `frame`, `camera`, `drop_geo`, `hand` de `Game` vers une fonction libre de vue (module `vue` dans `fanal` d'abord, puis `fanal-render`) qui lit `&Game` (ou une structure de lecture) et produit un `Frame` ; remplacer les paramètres `&Renderer`/`&Camera` par des données neutres ou des index de modèles ; adapter `nef_geo` et `album_preparer`.
- **Solution alternative** : laisser `Game::frame` dans `game.rs` et déplacer `game.rs` dans `fanal-client` ; rejetée car le serveur a besoin de `Game`.
- **Tests nécessaires** : tests existants de simulation et de rendu (caractérisation des positions/caméra/instances avant déplacement), `cargo test --workspace --locked`, compilation croisée des deux binaires, `serveur_dedie`.
- **Ordre** : P3.1-F6 (juste après F5).
- **Critère de réussite** : `game.rs`, `nef.rs` et `carnet.rs` n'importent plus `render` ; `cargo tree -p fanal -i wgpu` ne passe plus que par les modules client/rendu (plus par `game`) ; sortie visuelle identique (hypothèse à valider côté client, non vérifiable sans GPU ici).

#### B3 — `serveur.rs` importe `audio`, `render` et `lancement` pour afficher quatre compteurs

- **[État actuel] Description** : `use crate::audio;` (ligne 9), `use crate::lancement;` (ligne 11), `use crate::render;` (ligne 13) ; seuls usages aux lignes 635-638 : `render::instances_creees()`, `render::moteurs_crees()`, `audio::sorties_ouvertes()`, `lancement::fenetres_creees()`. Le texte du bilan est vérifié par `tests/serveur_dedie.rs`.
- **Preuve** : `grep` des lignes dans `src/serveur.rs` ; graphe : `serveur → audio`, `serveur → lancement`, `serveur → render`.
- **Fichiers** : `src/serveur.rs`, `tests/serveur_dedie.rs`, `src/audio.rs` (`sorties_ouvertes`), `src/render.rs` (`instances_creees`, `moteurs_crees`), `src/lancement.rs` (`fenetres_creees`).
- **Types concernés** : aucun type partagé, seulement `AtomicUsize`/compteurs.
- **Dépendances** : aucune dépendance externe directe ; sert de fil vers `render`/`audio`/`lancement` dans le graphe.
- **Risque** : faible à l'exécution, mais entretient les arêtes `serveur → render/audio/lancement` et donc des cycles dans le graphe ; retirer les imports sans garder le texte du bilan casserait `serveur_dedie`.
- **Solution possible** : déplacer les compteurs dans un module neutre (`core::compteurs` ou module `compteurs` sans dépendance) ou les alimenter par des fonctions neutres déclarées dans `fanal-core` ; le serveur lit les compteurs neutres, le client continue d'incrémenter les mêmes compteurs.
- **Solution alternative** : supprimer les quatre compteurs du bilan serveur et adapter `serveur_dedie` (perte d'information de diagnostic).
- **Tests nécessaires** : `cargo test --locked --test serveur_dedie` (texte des compteurs inchangé), scénario headless (bilan identique).
- **Ordre** : P3.1-F5, en premier (petit lot, réversible, sans changement de comportement).
- **Critère de réussite** : `serveur.rs` n'importe plus `audio`, `render` ni `lancement` ; le bilan affiche toujours `Renderer 0 instance(s)`, `audio 0 sortie(s)`, `fenêtre 0 boucle(s)` ; 4 tests `serveur_dedie` passent.

### 15.2 Bloqueurs importants (empêchent une couche architecturale propre)

#### I1 — `Game` reste un objet central (73 champs, 243 méthodes, 23 fichiers `impl`, 30 importateurs)

- **[État actuel] Description** : `Game` mélange simulation, présentation, réseau, persistance, options client et adaptateurs ; 65 champs sont `pub`, 7 privés.
- **Preuve** : section 8 (`src/game.rs:51`) ; 23 fichiers `impl Game` ; 30 modules importent `game`.
- **Fichiers** : `src/game.rs` et les 22 autres fichiers `impl Game`.
- **Types** : `Game`, `Frame`, `Camera`, `Particle`, `Meteo`, `Mob`, `Nef`, `Drop`, `Meta`.
- **Dépendances** : toutes les couches via les champs et méthodes.
- **Risque** : toute extraction (`fanal-render`, `fanal-client`, `fanal-simulation`) doit soit traverser `Game`, soit modifier des dizaines de fichiers ; risque de régressions invisibles sans GPU.
- **Solution possible** : ne pas déplacer `Game` en bloc ; réduire d'abord la surface (`frame`/`camera` en fonctions libres, champs G séparés, accès en lecture via une structure de vue).
- **Alternative** : extraire `Game` tel quel dans un paquet `fanal-simulation` (stratégie A) ; volume et risque élevés tant que `game → render` existe.
- **Tests nécessaires** : tests de simulation existants, tests de non-régression de rendu (captures), tests serveur.
- **Ordre** : progressif (F6 puis G2/H2).
- **Critère de réussite** : `game.rs` n'importe plus aucun module de rendu, d'audio ou de fenêtre ; les champs de présentation sont hors de `Game` ou isolés dans une structure dédiée.

#### I2 — État de présentation mêlé à `update_interne` (champs G et B)

- **[État actuel] Description** : `Game::update` / `update_interne` met à jour des champs de rendu (`parts`, `near_lamps`, `expo`, `open_s`, `quake`, `near_ph`, `mob_acc`…) dans le même corps que la simulation ; 6 champs G, 7 champs B.
- **Preuve** : section 8.3 ; `game.rs:536-795`.
- **Fichiers** : `src/game.rs`, `src/mobs.rs`, `src/meteo.rs`, `src/optique.rs`, `src/phares.rs`.
- **Types** : `Vec<Particle>`, `Vec<Vec4>`, `f32`, `Vec<([i32; 3], bool)>`.
- **Dépendances** : aucune dépendance externe directe ; dépend de `Game` et de la simulation.
- **Risque** : sortir ces champs sans séparer les calculs changerait le comportement (particules, lumière) ; risque de divergence client/serveur si le serveur arrête de mettre à jour des champs utilisés par la simulation.
- **Solution possible** : identifier pour chaque champ G la part simulation (production d'événements/données) et la part présentation (consommation) ; conserver la production dans `Game`, déplacer la consommation dans la vue.
- **Alternative** : laisser les champs G dans `Game` et accepter leur présence inerte côté serveur (dette temporaire).
- **Tests nécessaires** : caractérisation des valeurs de `expo`/`open_s`/`near_lamps`/`near_ph` avant déplacement ; tests de simulation existants.
- **Ordre** : après F6, avant extraction de `fanal-render` (G2).
- **Critère de réussite** : la simulation ne met plus à jour de champ réservé au rendu, ou ces champs sont regroupés dans une structure de présentation hors de `Game`.

#### I3 — Tables de sons dans `audio.rs` et arêtes `audio → chant/mobs/survie`

- **[État actuel] Description** : `audio.rs` importe `mobs` (8 constantes d'espèces explicites depuis E3-C3), `chant`, `survie`, `blocks::Snd`, `noise::Rng` ; les tables de sons restent dans `audio.rs`. `serveur.rs` importe `audio` pour le compteur.
- **Preuve** : section 11 ; graphe `audio → chant`, `audio → mobs`, `audio → survie`.
- **Fichiers** : `src/audio.rs`, `src/chant.rs`, `src/mobs.rs`, `src/survie.rs`.
- **Types** : `Sfx`, `Snd`, `EvenementSon`, `Mood`, `Cmd`, `Mixer`.
- **Dépendances** : `cpal` (client uniquement).
- **Risque** : extraire `audio.rs` tel quel vers `fanal-client` emporterait les références à `chant`/`mobs`/`survie` (modules de simulation) ; à l'inverse, laisser les tables dans `fanal` ne bloque pas le serveur si `audio.rs` part au client.
- **Solution possible** : déplacer `audio.rs` entier dans `fanal-client` (les imports de constantes/types de simulation sont légitimes côté client) ; ne garder dans `fanal-core`/`fanal-protocol` que `Sfx`, `Snd`, `EvenementSon`, `Mood`.
- **Alternative** : table de correspondance dans un module neutre (`fanal-core`) alimentée par les identifiants de sons ; inutile si les tables ne servent qu'au client.
- **Tests nécessaires** : tests audio existants, `tools.rs` (WAV), tests de chargement de banque.
- **Ordre** : P3.1-H2.
- **Critère de réussite** : `fanal-core`/`fanal` (serveur) ne contiennent plus aucun import `cpal` ; les événements logiques restent produits sans moteur audio.

#### I4 — `winit` dans la configuration client (`touches::Lien`, `Settings`, `inv`, `carnet`, `app`)

- **[État actuel] Description** : `touches.rs` sérialise `Key`/`KeyCode` dans `Settings.touches: Vec<Lien>` (`Vecteur<Lien<Key, KeyCode>>`), stocké dans `mondes/reglages.json` ; `app.rs`, `inv.rs`, `carnet.rs`, `input.rs` manipulent `KeyCode`.
- **Preuve** : section 12 ; `Settings` (22 champs) et `touches::Lien` dans `src/touches.rs`.
- **Fichiers** : `src/touches.rs`, `src/app.rs`, `src/input.rs`, `src/inv.rs`, `src/carnet.rs`.
- **Types** : `Key`, `KeyCode`, `NamedKey`, `Lien`, `Settings`, `Input`.
- **Dépendances** : `winit` (feature `serde`).
- **Risque** : le format `reglages.json` existant doit rester relisible ; déplacer `touches.rs` au client est sûr, changer le format serait une rupture.
- **Solution possible** : `touches.rs`, `input.rs`, `Settings` et l'interface partent dans `fanal-client` sans changer le format JSON ; aucun impact serveur.
- **Alternative** : aucune nécessaire (ces modules ne sont pas importés par le serveur).
- **Tests nécessaires** : tests de sérialisation `Settings`/`Lien` existants ; relecture d'un `reglages.json` réel.
- **Ordre** : P3.1-H2.
- **Critère de réussite** : aucun type `winit` hors `fanal-client` ; `reglages.json` relisible à l'identique.

### 15.3 Bloqueurs secondaires

- **[État actuel] `flate2` direct redondant dans `fanal`** : déclaré racine mais utilisé seulement par `fanal-world/src/save.rs` (`png` l'utilise en transitif). Preuve : `Cargo.toml`, `cargo tree`. Solution : retirer la ligne directe lors d'un lot de nettoyage manifeste ; test : `cargo check --locked`. Ordre : P3.2-B. Critère : arbre `fanal` inchangé hors `flate2` retiré, build OK.
- **[État actuel] `png`/`pollster` dans `render.rs`** : `save_png`/`reduire`/`load_png` (PNG CPU) et `pollster` (blocage futures) sont dans `render.rs` ; ils partiront avec `render.rs` dans `fanal-render`, sans bloquer le serveur une fois B2 résolu. Ordre : G2. Critère : `render.rs` hors paquet serveur.
- **[État actuel] `models`/`sculpt` importés par `game.rs`** : `game.rs` importe `models` et `sculpt` pour la géométrie ; ces modules restent compilés dans `fanal`. À réexaminer avec B2 (le déplacement de `frame` doit retirer ou réduire ces imports). Ordre : F6/G2.
- **[État actuel] `robot` (`bench`, `tests`, `tools`) traverse `game`, `render`, `audio`** : feature non compilée par défaut ; `tools.rs:92` utilise `audio::render` (WAV) et `tools`/`tests` importent `render`. Aucun effet serveur. À isoler plus tard (paquet d'outils ou feature conservée). Ordre : différé.
- **[État actuel] Workflow de livraison** : attend `cargo build --release --bin fanal-server` et le binaire `fanal` dans `target/release` ; toute séparation de paquets devra préserver ces chemins ou adapter le workflow (documenter, ne pas casser). Ordre : P3.2-A.
- **[État actuel] `fanal-launcher` séparé** : possède ses propres `wgpu`/`winit`, hors arbre `fanal` ; à examiner lors de la séparation client (il devra peut-être appeler le nouveau binaire client). Ordre : différé.

### 15.4 Dette différable

- **[État actuel] `Meta`/`Beast`/`Drop` dans `fanal::etat_partie`** : laissés par F3 (version `env!("CARGO_PKG_VERSION")` = `1.6.0`, `Default` non implémentable depuis `fanal-core` pour un type de Core, workflow de libération). À traiter avec une décision explicite sur la version de paquet. Ordre : après P3.2.
- **[État actuel] DTO de protocole manquants** : `MessageHote` (dépend de `Meta`, `Drop` avec `glam::Vec3`), `EtatReseau`, etc. restent dans `reseau.rs` ; la séparation client/serveur n'en dépend pas immédiatement. Ordre : P3.2+.
- **[État actuel] Configuration serveur/console** : le serveur n'a ni fichier de configuration, ni console ; non requis pour l'indépendance. Ordre : après P3.2-C.
- **[État actuel] Performances et capacité multijoueurs** : aucun benchmark comparable n'est réalisé en F4 ; le serveur est mesuré sur 2 s seulement (observation, pas test de capacité). Ordre : après séparation.

## 16. Comparaison des stratégies

**[État actuel]** Quatre stratégies comparées sur le code réel. Aucune n'est mise en œuvre en F4.

### Stratégie A — Extraction progressive par responsabilités (`fanal-core`, `fanal-render`, `fanal-client`, `fanal-server`)

- **Principe** : créer les paquets cibles dans l'ordre et y déplacer les modules.
- **Avantages** : cible claire, indépendance serveur atteinte ; pas de features temporaires.
- **Inconvénients** : impossible d'extraire `render` avant d'avoir coupé `game → render` (B2) ; sinon cycle ou duplication ; volume élevé.
- **Dépendances** : toutes.
- **Risque** : élevé si tenté d'un bloc (déplacement massif, régressions invisibles sans GPU).

### Stratégie B — Séparation préalable de `Game`

- **Principe** : extraire/refactorer l'état et les méthodes de simulation de `Game` avant de créer `fanal-render`.
- **Avantages** : attaque la cause réelle (I1, I2) ; permet ensuite toutes les extractions.
- **Inconvénients** : volume très élevé (73 champs, 243 méthodes, 23 fichiers, 30 importateurs) ; risque de régression fonctionnelle ; sans étapes intermédiaires, difficile à valider sans GPU.
- **Dépendances** : `fanal-core`, `fanal-world`.
- **Risque** : élevé.

### Stratégie C — Features Cargo temporaires (`client`, `render`, `audio`, `server`)

- **Principe** : rendre `wgpu`/`winit`/`cpal` optionnels et conditionner les modules.
- **Avantages** : apparence de séparation rapide dans `cargo tree`.
- **Inconvénients** : ne fonctionne pas seule avec le graphe actuel — `game.rs` importe `render` sans condition ; il faudrait `#[cfg(feature = ...)]` dans `game.rs`, `nef.rs`, `carnet.rs`, `serveur.rs` et dans tous les appelants, ou couper les mêmes arêtes que B/D. Masque le couplage au lieu de le supprimer ; multiplie les combinaisons de compilation ; risque de configuration non testée.
- **Dépendances** : `fanal` uniquement.
- **Risque** : moyen à élevé (dette technique, faux sentiment d'avancement).

### Stratégie D — Architecture hybride

- **Principe** : garder temporairement les modules dans `fanal`, extraire d'abord les frontières réellement stabilisées (`fanal-core`, `fanal-world`, `fanal-protocol` déjà faits), utiliser des adaptateurs/réexports de compatibilité, puis extraire `fanal-render` et `fanal-client` quand les arêtes sont coupées.
- **Avantages** : réversible, étapes courtes, pas de rupture de chemins ; compatible avec les tests existants ; permet d'atteindre le serveur indépendant sans réécrire `Game`.
- **Inconvénients** : laisse une dette temporaire (modules client encore dans `fanal`, réexports) ; exige de la discipline pour ne pas s'arrêter en route.
- **Dépendances** : `fanal-core`, `fanal-world`, `fanal-protocol`.
- **Risque** : faible à moyen, maîtrisé par lots.

### Tableau comparatif

| Critère | A (paquets d'abord) | B (Game d'abord) | C (features) | D (hybride) |
|---|---|---|---|---|
| Complexité | élevée | très élevée | moyenne (faux simple) | moyenne |
| Risque de régression | élevé | très élevé | moyen | moyen |
| Compatibilité sauvegardes | à préserver | à préserver | à préserver | à préserver (rien de déplacé en F4) |
| Compatibilité réseau | à préserver | à préserver | à préserver | à préserver |
| Compatibilité client | chemins à adapter | chemins à adapter | OK | réexports temporaires |
| Indépendance serveur | atteinte en fin de parcours | atteinte après refactor | apparente seulement | atteinte progressivement |
| Facilité de test | moyenne | faible | faible (matrice de features) | bonne (chaque lot testable) |
| Dette technique temporaire | faible | faible | **élevée** (cfg non testés) | moyenne, bornée |
| Volume de modifications | très élevé | très élevé | moyen | maîtrisé par lots |
| Réversibilité | faible | très faible | moyenne | bonne |
| Nombre d'étapes | 4-5 grosses | 1 très grosse | 1 | 8-10 petites |
| Recommandation | non | seul, non | rejetée comme solution principale | **recommandée** |

**[Décision]** Stratégie D (hybride) recommandée, avec l'ordre de B pour la frontière de présentation : (1) B3/F5 compteurs neutres, (2) B2/F6 sortie de `frame`/`camera` de `Game`, (3) extraction `fanal-render` (G1-G3), (4) extraction `fanal-client` (H1-H2), (5) paquet serveur sans dépendances graphiques (P3.2-A/B/C). La stratégie C est rejetée comme solution principale car elle masque le couplage. Aucun délai arbitraire n'est fixé.

## 17. Architecture recommandée

**[Décision]** Architecture hybride en cinq temps, sans création de crate en F4 :

1. **Frontière de diagnostic (F5)** : compteurs graphiques/audio/fenêtre rendus neutres (module sans dépendance ou `fanal-core`), `serveur.rs` n'importe plus `audio`, `render`, `lancement`. Sortie du bilan identique.
2. **Frontière de présentation (F6)** : `Game::frame`, `Game::camera`, `Game::drop_geo`, `Game::hand`, `nef::Game::nef_geo` et `carnet::album_preparer` deviennent des fonctions libres (module `vue` dans `fanal`, puis déplacées dans `fanal-render`) qui lisent `&Game`/`Nef` et produisent `Frame`/`Camera`/instances. `game.rs` et `nef.rs` n'importent plus `render`.
3. **Rendu (G1-G3)** : préparation puis extraction contrôlée de `fanal-render` (couches 1-3 de la section 10), validation CPU/headless, compilation du client.
4. **Client (H1-H2)** : préparation puis extraction de `fanal-client` (fenêtre, boucle, entrées réelles, UI, audio réel, réglages, captures), le binaire `fanal` devenant une fine enveloppe ou étant déplacé.
5. **Serveur indépendant (P3.2-A/B/C)** : le paquet serveur (`fanal` ou paquet dédié) perd `wgpu`, `winit`, `cpal`, `png`, `pollster` ; `cargo tree` et `ldd` le confirment ; tests `serveur_dedie`, headless création/rechargement et compilation sans ALSA.

**[Architecture cible]** (non implémenté) : `fanal-protocol` ← `fanal-core` ← `fanal-world` (données) ; `fanal-render` dépend de `fanal-core`/`fanal-world`/`wgpu` ; `fanal-client` dépend de `fanal-render`, `fanal-core`, `fanal-world`, `fanal-protocol`, `winit`, `cpal` ; le serveur dépend de `fanal-core`, `fanal-world`, `fanal-protocol`, `serde`/`serde_json` et de la simulation, sans aucune dépendance graphique ni audio.

**[Décision]** Le paquet racine `fanal` garde la version `1.6.0` (simulation + serveur + éventuellement réexports temporaires). `fanal-render` et `fanal-client` seraient de nouveaux membres du workspace (versions `0.1.0`), comme `fanal-core`/`fanal-world`/`fanal-protocol`. Les chemins publics actuels (`fanal::render::…`, `fanal::app::…`) resteraient valables par réexports temporaires pendant la transition, jamais par un réexport client depuis le paquet serveur.

## 18. Périmètre de `fanal-render` (proposition documentaire)

**[Architecture cible]** Aucune crate créée, aucun manifeste modifié. Squelette proposé à titre indicatif.

### 18.1 Nom, responsabilités, dépendances

- **Nom** : `fanal-render` (membre `crates/fanal-render`, version `0.1.0`, édition 2021).
- **Responsabilités** : couches 2 et 3 de la section 10 — préparation visuelle CPU (géométrie `*_geo`, instances, modèles, textures, particules) et exécution graphique (`Renderer`, `Frame`, `Camera`, `Globals`, pipelines, buffers, shaders WGSL, capture PNG).
- **Dépendances directes nécessaires** : `wgpu = "24"`, `glam`, `bytemuck`, `png = "0.17"`, `pollster = "0.4"`, `fanal-core`, `fanal-world` (maillage `mesh`, `geometrie`), `fanal-protocol` (si des identifiants sont nécessaires).
- **Dépendances interdites** : `winit` (relève du client), `cpal` (audio, client), `serde_json` (sauf besoin prouvé), `fanal` (pas de retour vers le paquet racine), `fanal-client`. `fanal-render` ne doit pas dépendre de `fanal` ni être importé par le serveur.
- **Modules candidats** : `render` (`Renderer`, `Frame`, `Camera`, `Globals`, `Model`, `save_png`/`reduire`/`load_png`), `models`, `sculpt`, `textures`, `meteo_geo`, `mobs_geo`, `nef_geo` (partie calcul), et la future fonction de vue issue de `Game::frame`/`camera` (module `vue`).
- **Modules à laisser dans `fanal`/`fanal-core`** : `geometrie_types` (`EV`, `EInst`, `UV` — déjà dans `fanal-core`), `env` (`Sky` — déjà dans `fanal-core`), `mesh`/`geometrie` (`fanal-world`), les shaders (`src/shaders/*.wgsl` à embarquer ou déplacer avec `fanal-render`, sans modification de contenu).
- **Types conservés dans `fanal-core`** : `EV`, `EInst`, `UV`, `Sky`, `StatsSim`. **Dans `fanal-world`** : `Column`, `World`, `mesh`, `save`. **Dans `fanal-client`** : `Window`, `Surface`, boucle d'événements, `Audio`, UI, `Settings`. **Laissés temporairement dans `fanal`** : `Game` et ses méthodes de vue tant que F6 n'a pas eu lieu ; `Renderer` tant que G2 n'a pas eu lieu.
- **Interfaces publiques nécessaires** : `Renderer::instance()`, `Renderer::new(surface/config)`, `Renderer::draw(&mut self, frame)`, `Renderer::capture(...)`, `Frame { camera, instances, ui, … }`, `Camera`, `EV`/`EInst` (via `fanal-core`), `Model` (identifiants de modèles GPU), `fn vue(g: &Game, fov: f32, show_hand: bool) -> Frame` (nom indicatif), `fn camera(g: &Game, fov: f32) -> Camera`.
- **Adaptateurs nécessaires** : conversion `Game` → données de vue (lecture seule), accès aux modèles GPU sans exposer `Renderer` à `game.rs` (`drop_geo`/`hand`/`nef_geo`/`album_preparer`).
- **Réexports temporaires** : `fanal::render::{Renderer, Frame, Camera, Globals, Model, EV, EInst, UV}` restent valables pendant la transition (réexport depuis `fanal-render`), sans jamais exposer `fanal-render` au serveur.

### 18.2 Tests

- **Tests unitaires existants** de `render`, `models`, `sculpt`, `*_geo` (positions, matrices, instances, tailles/alignements) : à déplacer avec le code ou à garder en réexports.
- **Tests de géométrie** (CPU, sans GPU) : réalisables headless, y compris dans la VM.
- **Tests GPU** : non réalisables dans l'environnement de F4 (pas de `/dev/dri`, pas de client graphique) ; à prévoir sur une machine équipée (smoke test client, captures).
- **Tests headless possibles** : construction de `EV`/`EInst`, `Frame`, fonctions `*_geo` pures, encodage PNG (`save_png`/`reduire`).
- **Tests impossibles sans GPU** : création de `Renderer`, pipelines, shaders, présentation, captures réelles.

### 18.3 Squelette théorique (documentaire)

```toml
# crates/fanal-render/Cargo.toml — PROPOSITION, NON CRÉÉ
[package]
name = "fanal-render"
version = "0.1.0"
edition = "2021"

[dependencies]
fanal-core = { path = "../fanal-core" }
fanal-world = { path = "../fanal-world" }
fanal-protocol = { path = "../fanal-protocol" }
wgpu = "24"
glam = "0.29"
bytemuck = "1"
png = "0.17"
pollster = "0.4"
```

```text
crates/fanal-render/src/
  lib.rs          (réexports Renderer, Frame, Camera, modèle, vue)
  render.rs       (Renderer, Frame, Camera, Globals, Model, capture, PNG)
  vue.rs          (proposition : vue(&Game), camera(&Game), drop_geo, hand, nef_geo)
  models.rs       (modèles GPU)
  sculpt.rs       (sculpture)
  textures.rs     (textures)
  meteo_geo.rs    (pluie, neige, éclairs — données)
  mobs_geo.rs     (mobs, raies — données)
  nef_geo.rs      (néfs, avatars — données)
  shaders/        (8 fichiers WGSL, contenu inchangé)
```

**[Non vérifié]** La faisabilité de `vue.rs` sans cycle dépend de F6 (accès lecture seule à `Game`, suppression des paramètres `&Renderer`). Le manifeste ci-dessus est indicatif : aucune dépendance n'est ajoutée en F4.

## 19. Périmètre de `fanal-client` (proposition documentaire)

**[Architecture cible]** Aucune crate créée, aucun manifeste modifié. Périmètre vérifié responsabilité par responsabilité dans le code actuel :

| Responsabilité | Où elle vit aujourd'hui | Destination proposée | Remarque |
|---|---|---|---|
| Fenêtre, surface, plein écran, boucle d'événements | `lancement.rs` (`Window`, `EventLoop`, `Main`, `Win`) | `fanal-client` | dépend de `winit` et `fanal-render` (surface) |
| Entrées réelles (clavier, souris) | `input.rs`, `touches.rs` | `fanal-client` | `touches::Lien` sérialise `Key`/`KeyCode` : format `reglages.json` à préserver |
| Adaptateur entrées → commandes | `input.rs::commandes()` | `fanal-client` | produit `EntreeSimulation` (`fanal-core`) |
| Interface, menus, HUD | `app.rs`, `ui.rs`, `font.rs`, `inv.rs`, `carnet.rs`, `carte.rs`, `chargement.rs`, `credits.rs` | `fanal-client` | UI sans `Game` à terme via vue/adaptateurs |
| Audio réel (cpal, mixage, synthèse) | `audio.rs` | `fanal-client` | les événements logiques restent dans `fanal-core` |
| Configuration client | `Settings` (22 champs), `Settings::store`, `mondes/reglages.json` | `fanal-client` | format JSON à préserver |
| Connexion utilisateur, session | `app.rs`, `session.rs` | client pour l'IHM ; session réseau partagée | `SessionHote` sert aussi au serveur |
| Gestion du rendu | `app.rs`, `lancement.rs` | `fanal-client` (cycle de vie) + `fanal-render` | |
| Captures d'écran / photos | `render.rs::capture`, `app.rs`, `save_png` | `fanal-client` (déclenchement) / `fanal-render` (encodage) | |
| Fermeture graphique | `exiting` → `App::finish` | `fanal-client` | sauvegarde déléguée à `Game`/`SessionHote` |

**[Décision]** Répartition des données et événements :

- **Événements logiques de son** : `EvenementSon`/`EvenementSimulation` restent dans `fanal-core` (partagés, produits par la simulation) ; le client les consomme via `App::sounds` → `Audio::play`/`mood`.
- **Événements visuels** : restent dans la préparation de vue (`fanal-render`/client) ; le serveur n'en produit pas.
- **Données de caméra** : produites par la vue (`fanal-render`) à partir de `Game` en lecture seule ; le serveur n'en a pas besoin.
- **Commandes de jeu** : `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` restent dans `fanal-core` ; le client injecte les libellés dans `Game.libelles`.
- **Libellés de touches** : client uniquement (`touches.rs`) ; le serveur garde les défauts de `LibellesCommandes`.
- **Notifications** : `Game.toast`/`picked`/`fait` (champs B) à terme côté vue/client ; le serveur peut les produire sans les afficher.
- **Particules** : préparation et rendu côté client ; la simulation ne doit pas dépendre de `parts` à terme (F6).
- **Données météo** : simulation dans `Game.sky`/`meteo` (partagée) ; géométrie pluie/éclairs dans `meteo_geo` (`fanal-render`).
- **Statistiques affichées** : `StatsSim` (`fanal-core`) produit par la simulation ; l'affichage (`StatsReseau`, HUD) est côté client.

## 20. Critères du serveur indépendant (P3.2)

### 20.1 Critère minimal (obligatoire pour considérer le serveur indépendant)

**[Décision]** Le serveur est considéré indépendant quand **tous** ces points sont vérifiés :

1. `cargo build --release --locked --bin fanal-server` (ou le binaire du paquet serveur) réussit dans un environnement **sans** ALSA système, sans X11/Wayland, sans `/dev/dri`.
2. `cargo tree` du paquet serveur ne contient ni `wgpu`, ni `winit`, ni `cpal`, ni `alsa-sys`, ni `png`, ni `pollster` (requête inverse `-i` : code 101 attendu).
3. `ldd` du binaire serveur : bibliothèques standard uniquement ; `nm`/`strings` ne montrent plus de symboles `wgpu`/`winit`/`cpal`/`alsa` (ou seulement des résidus expliqués).
4. La simulation, la génération des mondes, les sauvegardes, le protocole V2, les événements logiques, la gestion des joueurs et la configuration existante fonctionnent à l'identique.
5. `cargo test --locked --test serveur_dedie` passe (4 tests), plus `cargo test --workspace --locked` sans régression.
6. Le serveur démarre en Linux headless (sans `DISPLAY`/`WAYLAND_DISPLAY`), crée un monde, l'écrit, le recharge, s'arrête avec code 0 et un bilan complet.
7. Aucune exécution graphique ni audio (compteurs à 0, aucune ouverture de périphérique).

### 20.2 Critère souhaitable

- Bilan serveur conservé (compteurs neutres, TPS, latences, réseau, colonnes, sauvegarde, CPU/RSS).
- `fanal-server` reste une cible facile à lancer et à packager (workflow de livraison adapté ou chemins conservés).
- Tests serveur exécutables sur une machine de CI sans GPU ni audio.
- Documentation `SERVEUR-DEDIE.md` et `ARCHITECTURE.md` mises à jour avec les nouveaux paquets.

### 20.3 Critère avancé

- Configuration serveur par fichier et console d'administration (dette différable).
- Sauvegarde asynchrone, mesure de capacité multijoueurs reproductible.
- Extraction ultérieure éventuelle de `Meta`/`Beast`/`Drop` et des DTO de protocole manquants.

**[Décision]** Aucune promesse de capacité de joueurs (au-delà des 4 joueurs actuels) n'est faite ici ; les mesures de 2 s de la section 25 ne sont pas une mesure de capacité.

## 21. Tests nécessaires

**[État actuel]** Tests existants pertinents (242 actifs, 5 ignorés) :

| Suite | Tests | Rôle pour F4 |
|---|---|---|
| `fanal` (unitaire) | 111 | simulation, `Game`, `Meta`, `etat_partie`, `reseaux`, rendu CPU, géométrie |
| `fanal-core` | 18 | entrées, ambiance, événements, géométrie, `env`, `stats_simulation` |
| `tests/meta_p31f3.rs` | 1 | création réelle d'un monde, `monde.json` (52 clés), `.bak` |
| `tests/monde_p31c4.rs` | 11 | sauvegarde/relecture (références recréées le 30 décembre 2026) |
| `tests/protocole.rs` | 6 | protocole V2 (messages, trames, entrées) |
| `tests/sauvegarde_p31c3.rs` | 1 + 2 ignorés | référence C3 recréée le 30 décembre 2026 |
| `tests/sauvegarde_p31c4.rs` | 1 + 2 ignorés | référence C4 recréée le 30 décembre 2026 |
| `tests/serveur_dedie.rs` | 4 | création/relecture headless, deux invités, échec de sauvegarde, copie antérieure |
| `fanal-launcher` | 23 | lanceur (hors arbre `fanal`) |
| `fanal-protocol` | 53 | types réseau, JSON exacts |
| `fanal-world` | 13 | génération, maillage, sauvegarde |
| `bench` (robot) | 0 + 1 ignoré | bancs (feature `robot`) |

**[Décision]** Aucun test ajouté en F4 : aucun code de production n'a été modifié et les frontières ne sont pas encore déplacées. Les tests de caractérisation à écrire **avant** chaque extraction sont :

- **P3.1-F5** : conserver le texte du bilan serveur (`serveur_dedie`) ; vérifier que `Game`/`SessionHote` ne changent pas de comportement (tests existants).
- **P3.1-F6** : caractériser `Game::camera` (position, cap, fov pour des états donnés), `Game::frame` (nombre et positions d'instances pour un monde de référence), `drop_geo`/`hand`/`nef_geo`/`album_preparer` avant déplacement ; comparer octet/JSON ou structures. Ces tests doivent rester CPU/headless (pas de `Renderer` GPU requis).
- **G1-G3** : tests CPU des fonctions de vue et de géométrie ; tests GPU sur machine équipée (non vérifiables ici).
- **H1-H2** : tests de sérialisation `Settings`/`touches::Lien` (`reglages.json` relisible).
- **P3.2-A/B/C** : `cargo tree -i`, `ldd`, `nm`, `serveur_dedie`, headless création/rechargement, compilation sans ALSA.

**[État actuel]** Les références de sauvegarde C3/C4 utilisées pendant F3 ont été recréées le 30 décembre 2026 (pas des références historiques) ; elles n'ont pas été recréées ni modifiées en F4, et les empreintes n'ont pas été revérifiées en F4 car aucun code de sauvegarde n'a changé.

## 22. Risques

**[Hypothèse]** Risques identifiés et parades :

| Risque | Probabilité | Impact | Parade |
|---|---|---|---|
| Extraction de `render` avant F6 → cycle ou duplication | élevée si l'ordre n'est pas respecté | élevé | imposer F5 puis F6 avant G1 |
| Régression visuelle après déplacement de `Game::frame`/`camera` | moyenne | élevé (non détectable sans GPU ici) | caractérisation CPU avant déplacement ; smoke test GPU ailleurs ; captures |
| Changement involontaire de `reglages.json` (`touches::Lien`) | faible | moyen | ne pas changer le format ; test de sérialisation |
| Changement de `monde.json`/`Meta` ou des régions | faible | élevé | interdiction de toucher `Meta`/`save` ; tests F3/C3/C4 |
| Rupture des chemins publics `fanal::…` | moyenne | moyen | réexports temporaires pendant la transition |
| Dette des features Cargo (stratégie C) | faible (rejetée) | moyen | ne pas utiliser de features pour masquer le couplage |
| Workflow de livraison cassé par la séparation de paquets | moyenne | moyen | adapter le workflow dans le même lot ou préserver les chemins |
| Validation limitée à Linux headless | certaine | moyen | documenter ; prévoir validation GPU/Windows hors de cette VM |
| `serveur_dedie` cassé par le retrait des compteurs | faible | faible | conserver le texte exact du bilan |
| Binaire serveur encore lié à `wgpu` bien que `game` séparé | moyenne | moyen | vérifier `cargo tree -i` et `nm`/`strings` à chaque étape (P3.2-B) |

## 23. Feuille de route

**[Décision]** Lots courts, sans durée arbitraire. Chaque lot reste réversible et testable sans GPU sauf mention contraire.

### P3.1-F5 — Neutraliser les compteurs et les imports directs du serveur

- **Objectif** : retirer `serveur.rs` des modules `audio`, `render`, `lancement` en rendant les compteurs neutres.
- **Périmètre** : module de compteurs sans dépendance (par exemple dans `fanal-core::compteurs` ou `src/compteurs.rs`), réexport ou accès depuis `render`/`audio`/`lancement` pour le client, `serveur.rs` lignes 9/11/13 et 635-638.
- **Fichiers probables** : `src/serveur.rs`, `src/render.rs`, `src/audio.rs`, `src/lancement.rs`, `crates/fanal-core/src/lib.rs` (si module ajouté), `tests/serveur_dedie.rs` (inchangé si texte identique).
- **Prérequis** : aucun (checkpoint F3 en place).
- **Tests** : `cargo test --locked --test serveur_dedie` (texte du bilan inchangé), `cargo test --workspace --locked`, scénario headless court.
- **Risques** : faible ; oubli d'un compteur ou changement du texte du bilan.
- **Critères de réussite** : `serveur.rs` n'importe plus `audio`/`render`/`lancement` ; graphe : arêtes `serveur → audio/render/lancement` disparues, aucun autre changement ; bilan identique (compteurs à 0).
- **Conditions d'arrêt** : toute modification du texte du bilan ou des compteurs non prévue.
- **Dépendances** : aucune.
- **Gain** : supprime trois arêtes de couplage et prépare B2.

### P3.1-F6 — Sortir la frontière de présentation de `Game`

- **Objectif** : rendre `game.rs`, `nef.rs`, `carnet.rs` indépendants de `render` (types GPU) en déplaçant `frame`, `camera`, `drop_geo`, `hand`, `nef_geo`, `album_preparer` vers une fonction libre de vue et en réduisant les imports `models`/`sculpt` si possible.
- **Périmètre** : `Game::frame` (`game.rs:1484`), `Game::camera` (1426), `drop_geo` (1680), `hand` (1736), `spark`/`inst` (si nécessaire), `nef.rs:546` (`nef_geo`), `carnet.rs:206` (`album_preparer`), création d'un module `vue` temporaire dans `fanal` ; aucune modification de formule ni de contrôle.
- **Fichiers probables** : `src/game.rs`, `src/nef.rs`, `src/carnet.rs`, `src/render.rs`, `src/app.rs`, `src/vehicles`/modules appelants (`app`, `carnet`, `nef`), nouveau `src/vue.rs` (ou équivalent), `src/lib.rs`.
- **Prérequis** : F5.
- **Tests** : tests de caractérisation CPU ajoutés avant déplacement (`camera`, `frame` positions/instances, `drop_geo`, `hand`, `nef_geo`, `album_preparer`) ; tests existants ; `serveur_dedie` ; compilation des deux binaires.
- **Risques** : moyen à élevé — la vue consomme des champs `pub` de `Game` et des modèles GPU ; risque de changement visuel non visible en headless.
- **Critères de réussite** : `game.rs`, `nef.rs`, `carnet.rs` n'importent plus `render` ; graphe : imports directs de `render` réduits à `app`, `lancement`, `tests`, `tools` ; tests identiques ou meilleurs ; aucune modification de `Meta`, sauvegarde ou protocole.
- **Conditions d'arrêt** : si `vue` doit dupliquer des champs ou modifier `Game` au-delà d'ajouts d'accesseurs en lecture, s'arrêter et réauditer (transition vers un lot dédié).
- **Dépendances** : F5.
- **Gain** : supprime la cause directe de B2 et le cycle potentiel `game ↔ render`.

### P3.1-G1 — Préparation de `fanal-render`

- **Objectif** : documenter et préparer l'extraction du rendu sans créer la crate trop tôt (ou créer la crate vide avec réexports si décidé au lot).
- **Périmètre** : inventaire final des modules/types (section 18), liste des réexports temporaires, tests de géométrie déplacés, plan de découpage `render`/`models`/`sculpt`/`textures`/`*_geo`/`vue`.
- **Fichiers probables** : documentation (`docs/P31-G1-…`), `src/render.rs` et modules candidats (lecture seule), tests existants.
- **Prérequis** : F6.
- **Tests** : `cargo test --workspace --locked` (témoin), tests CPU de géométrie listés.
- **Risques** : faible (lot documentaire).
- **Critères de réussite** : liste complète des symboles à déplacer, interfaces publiques et tests associés ; aucun code de production modifié si le lot reste documentaire.
- **Conditions d'arrêt** : découverte d'un cycle non prévu (retour à l'analyse).
- **Dépendances** : F6.
- **Gain** : cadre contrôlé pour G2.

### P3.1-G2 — Première extraction contrôlée du rendu

- **Objectif** : créer `crates/fanal-render` et y déplacer les couches 2 et 3 stabilisées (au minimum `render.rs` et types GPU, puis `models`/`sculpt`/`textures`/`*_geo` selon G1), avec réexports temporaires dans `fanal`.
- **Périmètre** : `crates/fanal-render/` (nouveau paquet), `Cargo.toml` racine (dépendance de chemin), `src/lib.rs` (réexports), modules déplacés, shaders embarqués sans modification de contenu.
- **Fichiers probables** : `Cargo.toml`, `crates/fanal-render/Cargo.toml`, `crates/fanal-render/src/*`, `src/lib.rs`, `src/render.rs` (réexport ou supprimé), `src/app.rs`, `src/lancement.rs`, `src/game.rs`/`nef.rs`/`carnet.rs` (adaptations).
- **Prérequis** : G1, F6.
- **Tests** : `cargo test --workspace --locked`, tests CPU de géométrie/PNG, `serveur_dedie`, compilation des deux binaires ; tests GPU non disponibles ici.
- **Risques** : moyen — shaders (chemins `include_str!`), layouts GPU, ordre de rendu ; non vérifiable visuellement sans GPU.
- **Critères de réussite** : `fanal-render` compile ; `fanal::render::…` reste valable par réexport ; le binaire serveur n'importe pas `fanal-render` ; aucun changement de shader ni de constantes GPU.
- **Conditions d'arrêt** : dépendance de `fanal-render` vers `fanal` ou cycle ; impossibilité de compiler le client (même sans exécuter).
- **Dépendances** : G1.
- **Gain** : isole réellement la couche graphique dans un paquet.

### P3.1-G3 — Validation du rendu extrait

- **Objectif** : valider que le rendu extrait produit les mêmes données CPU et que le binaire client compile ; préparer une validation GPU hors VM.
- **Périmètre** : tests de géométrie CPU, encodage PNG, `cargo check`/`build` client, documentation des tests GPU à faire sur machine équipée (smoke test client : menu, création, chargement, déplacement, ciel, météo, HUD, fermeture).
- **Fichiers probables** : tests de `fanal-render`, `docs/` de validation, éventuel script de smoke test.
- **Prérequis** : G2.
- **Tests** : suite workspace, `serveur_dedie`, tests headless ; GPU réel non exécuté ici (à faire ailleurs).
- **Risques** : faible ici, mais la non-disponibilité GPU laisse une part non vérifiée.
- **Critères de réussite** : tests CPU/headless verts ; client compile ; limites GPU/Windows documentées noir sur blanc.
- **Conditions d'arrêt** : régression CPU détectée (retour G2).
- **Dépendances** : G2.
- **Gain** : confiance avant extraction client.

### P3.1-H1 — Préparation de `fanal-client`

- **Objectif** : définir le périmètre exact du client (section 19), les réexports temporaires et le découpage des modules à déplacer.
- **Périmètre** : inventaire `app`, `lancement`, `input`, `touches`, `ui`, `font`, `carnet`, `inv`, `carte`, `chargement`, `credits`, `audio`, `Settings`, captures ; vérification des dépendances `winit`/`cpal` ; plan de préservation de `reglages.json` et des chemins publics.
- **Fichiers probables** : documentation (`docs/P31-H1-…`), lecture des modules concernés, aucun code de production requis.
- **Prérequis** : G3 (rendu extrait ou prêt).
- **Tests** : `cargo test --workspace --locked` (témoin), tests de sérialisation `Settings`.
- **Risques** : faible (documentaire).
- **Critères de réussite** : périmètre, interfaces et réexports listés ; format `reglages.json` documenté ; aucun code modifié si le lot reste documentaire.
- **Conditions d'arrêt** : dépendance client non identifiée ou cycle avec le serveur.
- **Dépendances** : G3.
- **Gain** : cadre contrôlé pour H2.

### P3.1-H2 — Extraction progressive du client

- **Objectif** : créer `crates/fanal-client` et y déplacer fenêtre, boucle d'événements, entrées réelles, UI, audio réel, réglages et captures ; le binaire `fanal` devient une enveloppe fine ou est déplacé.
- **Périmètre** : `lancement.rs`, `input.rs`, `touches.rs`, `app.rs`, `ui.rs`, `font.rs`, `carnet.rs`, `inv.rs`, `carte.rs`, `chargement.rs`, `credits.rs`, `audio.rs`, `Settings` ; `Cargo.toml` racine (dépendances `fanal-render`, `winit`, `cpal` déplacées ou activées côté client) ; réexports temporaires.
- **Fichiers probables** : `crates/fanal-client/Cargo.toml`, `crates/fanal-client/src/*`, `Cargo.toml`, `src/lib.rs`, `src/main.rs`, `src/app.rs`, `src/audio.rs`, `src/touches.rs`.
- **Prérequis** : H1, G2/G3 ; éventuellement retrait de `audio`/`render` du paquet serveur (P3.2-A) dans le même lot ou juste après.
- **Tests** : suite workspace, tests `Settings`/`touches`, `serveur_dedie`, compilation des binaires ; smoke test graphique non exécutable ici (à faire sur machine équipée).
- **Risques** : moyen à élevé — volume de modules, sérialisation `Settings`, chemins `fanal::…` utilisés par le launcher/tests ; validation visuelle impossible ici.
- **Critères de réussite** : `fanal-client` compile ; le client ne dépend plus du paquet serveur pour le rendu/la fenêtre ; `reglages.json` et `monde.json` inchangés ; binaire `fanal` toujours produits aux chemins attendus.
- **Conditions d'arrêt** : cycle `fanal-client ↔ fanal` ou rupture de format de réglages/sauvegardes.
- **Dépendances** : H1, G2.
- **Gain** : séparation nette client/serveur ; le serveur peut alors perdre ses dépendances cliente.

### P3.2-A — Première compilation indépendante du serveur

- **Objectif** : le paquet serveur (toute cible `fanal-server`) compile sans `wgpu`, `winit`, `cpal`, `png`, `pollster`.
- **Périmètre** : `Cargo.toml` racine (retrait des dépendances graphiques du paquet serveur), déplacement éventuel de `fanal-server` vers un paquet dédié ou maintien dans `fanal` si `fanal` est devenu paquet simulation+serveur ; mise à jour des chemins.
- **Fichiers probables** : `Cargo.toml`, `Cargo.lock`, éventuel `crates/fanal-server/Cargo.toml`, `src/lib.rs`, `src/bin/fanal_server.rs`, workflow de livraison.
- **Prérequis** : F5, F6, G2, H2.
- **Tests** : `cargo build --release --locked --bin fanal-server` sans ALSA système, `cargo tree -p <paquet serveur> -i wgpu|winit|cpal` (code 101), `cargo test --workspace --locked`, `serveur_dedie`, headless.
- **Risques** : moyen — `Cargo.lock`, chemins du workflow, résidus de dépendances.
- **Critères de réussite** : critère minimal de la section 20 vérifié (compilation sans ALSA, arbre sans dépendances graphiques).
- **Conditions d'arrêt** : une dépendance graphique reste requise par un module de simulation ; ne pas forcer par des features.
- **Dépendances** : H2, G2.
- **Gain** : objectif central de P3.2 atteint (compilation indépendante).

### P3.2-B — Suppression des dépendances graphiques résiduelles

- **Objectif** : nettoyer les résidus (symboles/chaînes, `flate2` direct redondant, imports, réexports inutiles) et vérifier le binaire.
- **Périmètre** : `Cargo.toml`, `src/` résiduel, `ldd`/`nm`/`strings` du binaire serveur, binaire client.
- **Fichiers probables** : `Cargo.toml`, `Cargo.lock`, docs, éventuels modules de `fanal` encore liés au rendu.
- **Prérequis** : P3.2-A.
- **Tests** : `ldd`, `readelf -d`, `nm -C`, `strings`, `cargo tree`, suite workspace, `serveur_dedie`.
- **Risques** : faible.
- **Critères de réussite** : plus de symboles/chaînes `wgpu`/`winit`/`cpal`/`alsa` dans le binaire serveur ; arbre Cargo du serveur propre.
- **Conditions d'arrêt** : résidu inexpliqué (analyser avant de continuer).
- **Dépendances** : P3.2-A.
- **Gain** : binaire serveur léger et cohérent avec l'architecture.

### P3.2-C — Validation serveur indépendant

- **Objectif** : valider le serveur indépendant de bout en bout.
- **Périmètre** : tests `serveur_dedie`, scénario headless création + rechargement sur courte durée, bilan, sauvegarde, arrêt code 0, protocole V2, sauvegardes C3/C4 (copies).
- **Fichiers probables** : tests existants, documentation de validation, aucune modification de production sauf correctifs.
- **Prérequis** : P3.2-B.
- **Tests** : `cargo test --locked --test serveur_dedie`, `cargo test --workspace --locked`, headless sans ALSA/GPU, vérification des empreintes de références.
- **Risques** : faible.
- **Critères de réussite** : tous les critères minimaux de la section 20 vérifiés et documentés.
- **Conditions d'arrêt** : régression sauvegarde/protocole.
- **Dépendances** : P3.2-B.
- **Gain** : jalon P3.2 clos.

## 24. Critères de réussite de F4

**[État actuel]** Bilan de F4 au regard des critères demandés :

| Critère | Statut F4 |
|---|---|
| F3 correctement stabilisée | oui — 4 fichiers relus, 5 tests vérifiés, aucun code de production modifié en F3 |
| Checkpoint local F3 créé | oui — `9605e8e4b3d1b398fedfc9fd95a022b47d4de4da`, 4 fichiers |
| Arbre Git propre après le checkpoint, avant F4 | oui — status vide, aucun non suivi |
| Dépendances graphiques du serveur expliquées précisément | oui — sections 3, 4, 5, 15 (B1-B3) |
| Chemins client et serveur documentés | oui — sections 5 et 6 |
| Responsabilités de `Game` inventoriées | oui — 73 champs, 243 méthodes, catégories exclusives |
| Principaux cycles identifiés | oui — section 14 (grande SCC 22, `{tests, tools}`) |
| Bloqueurs réels démontrés | oui — B1/B2/B3, I1-I4, secondaires, dette |
| Plusieurs stratégies comparées | oui — A, B, C, D (section 16) |
| Stratégie recommandée avec justification | oui — D hybride, ordre B (section 16) |
| Périmètre futur de `fanal-render` défini | oui — section 18 (documentaire) |
| Périmètre futur de `fanal-client` défini | oui — section 19 (documentaire) |
| Critères du serveur indépendant définis | oui — section 20 |
| Prochaines étapes ordonnées | oui — section 23 (F5 → F6 → G1-G3 → H1-H2 → P3.2-A/B/C) |
| Limitations de validation documentées | oui — section 25 |
| Aucun protocole ni format de sauvegarde cassé | oui — aucun code modifié ; `VERSION_PROTOCOLE = 2`, `Meta` intact |
| Aucune extraction massive prématurée | oui — aucune extraction, aucun manifeste modifié |

**[Décision]** F4 est réussi sans modification de production : l'audit répond aux questions posées et le seul commit est le checkpoint F3.

## 25. Limitations

**[Non vérifié]** Limites de l'environnement et de l'étape :

- **Client graphique** : non lancé (pas de `DISPLAY`, pas de `WAYLAND_DISPLAY`, pas de `/dev/dri`, pas de `/dev/snd`). Les chemins client (section 6) sont établis par lecture du code, pas par exécution.
- **GPU réel** : non testé (pas de Vulkan/DirectX 12 dans la VM) ; aucune capture ni rendu.
- **Audio réel** : non testé (pas de `/dev/snd`, ALSA système absente ; seule une ALSA locale de compilation est installée).
- **Windows** : non testé (VM Linux uniquement) ; non vérifié : `build.rs` icône, boîte d'erreur, DirectX 12.
- **Mesures de performance** : aucun protocole reproductible ni comparaison ; les essais headless de 2 s sont des observations d'exécution (239 ticks, 119,5 ticks/s) et non un test de capacité.
- **Serveur** : `cargo test --locked --test serveur_dedie` (4 réussis) et deux lancements release headless (création port 45121, rechargement port 45122, code 0, 2,00 s chacun, sans modification de production : ils confirment l'état de référence, pas une amélioration). `monde.json` 6 376 octets, 52 clés, version `1.6.0`, PVP `true`, `monde.json.bak` 6 376 octets ; compteurs `Renderer 0 instance(s)`, `audio 0 sortie(s)`, `fenêtre 0 boucle(s)`, `0 colonne(s) maillée(s)`.
- **Sauvegardes C3/C4** : non relancées en F4 (aucun code de sauvegarde modifié) ; les références utilisées en F3 ont été recréées le 30 décembre 2026 et ne sont pas historiques.
- **Compilation sans ALSA** : non vérifiée en F4 (l'ALSA locale est nécessaire pour compiler `fanal` ; c'est justement la preuve de B1).
- **Graphe** : établi par script sur les imports statiques (`crate::`, `fanal_core::`, `mod`) ; les appels de méthodes et les réexports ne sont pas des arêtes ; les nœuds `fanal-world` réexportés comptent dans les 9 « manquants ».
- **F4 ne modifie aucun code** : aucune modification de production, aucun test ajouté, aucun manifeste modifié ; le seul commit est F3.

## 26. Conclusion technique

**[État actuel]** `fanal-server` compile et lie encore `wgpu`, `winit` et `cpal` pour trois raisons cumulées : (1) c'est un binaire du paquet `fanal` dont les dépendances graphiques et audio sont obligatoires et non optionnelles (ni feature, ni dépendance optionnelle, ni cible séparée) ; (2) le code partagé `game.rs` (et `nef.rs`, `carnet.rs`, `serveur.rs`) importe directement `render` (types GPU `Camera`, `Frame`, `Renderer`) ; (3) `cpal` entraîne `alsa-sys`, qui exige ALSA à la compilation. À l'exécution, le chemin serveur n'utilise ni GPU, ni fenêtre, ni audio : les seuls contacts sont quatre compteurs affichés dans le bilan (`serveur.rs:635-638`).

**[Décision]** La séparation ne doit pas commencer par un déplacement massif ni par des features Cargo qui masqueraient le couplage. L'ordre recommandé est : F5 (compteurs neutres, retrait des imports `serveur → audio/render/lancement`), F6 (sortie de `Game::frame`/`camera` de `Game` vers une fonction de vue, rendant `game.rs`/`nef.rs`/`carnet.rs` indépendants de `render`), puis G1-G3 (`fanal-render`), H1-H2 (`fanal-client`), et enfin P3.2-A/B/C (paquet serveur sans dépendances graphiques, validation sans ALSA ni GPU). `fanal-core`, `fanal-world` et `fanal-protocol` restent les noyaux neutres ; `Meta`/`Beast`/`Drop` restent dans `fanal` comme décidé en F3 ; le protocole V2, les formats de sauvegarde et les contrôles ne changent pas.

**[Non vérifié]** La sortie visuelle après F6/G2 et le comportement Windows ne pourront être validés que sur une machine disposant d'un GPU, d'un affichage et de Windows.
