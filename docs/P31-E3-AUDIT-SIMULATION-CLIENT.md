# P3.1-E3-A — Audit des dépendances simulation / client

Date : 29 décembre 2026. Branche `freebuff/0ceeca78f8d957b64a5c1200`, HEAD
`182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5` (aucun commit). Cet audit précède et
accompagne P3.1-E3-B (`docs/P31-E3-EVENEMENTS-NEUTRES.md`). Il décrit l'état **réel**
du code ; l'architecture cible est marquée comme telle.

## 0. Méthode et limites de lecture

- Recherches exécutées : `crate::render|audio|ui|app`, `wgpu|winit|cpal`,
  `impl Game`, `.sound(`, `.say(`, `.chips(|.spark(`, graphe des `crate::<module>` par
  script Python (commentaires retirés, `tests.rs`/`tools.rs`/`bench.rs` exclus), plus
  contrôle du graphe de `game.rs` hors module de tests.
- Lecture réelle : `evenements_simulation.rs`, `etat_partie.rs`, `lib.rs` (complets) ;
  `game.rs` (imports, champs, boucle, pose/casse, particules, géométrie, instantané,
  tests), `survie.rs`, `app.rs`, `audio.rs`, `nef.rs`, `mobs.rs`, `meteo.rs`,
  `phares.rs`, `carnet.rs`, `inv.rs`, `hameaux.rs`, `optique.rs`, `session.rs`,
  `serveur.rs`, `reseau.rs`, `items.rs`, `player.rs`, `joueur.rs`, `etat_partie.rs`,
  `render.rs`, `ui.rs` : par sections ciblées et signatures.
  `fanal-world` et `fanal-protocol` : inventaire des modules, exports et tests
  (référence E2 et grep), pas relecture intégrale ligne à ligne.
- Limites : aucun rendu, aucun son réel, aucun Windows, aucun réseau multi-machines.
  Les usages « visuels » sont déduits du code, pas observés à l'écran.

## 1. Cartographie des responsabilités

### 1.1 Simulation, règles et état

| Module | Types et méthodes principales | `impl Game` | Dépend de `Game` | Monde / protocole | Persisté / réseau | Effets | Risque |
|---|---|---|---|---|---|---|---|
| `game.rs` | `Game`, `Particle`, `JOUR_COURT`, `avance_temps` ; `open`, `save`, `update`, `update_hote`, `update_invite`, `act`, `place`, `break_block`, `placement`, `chips`, `spark`, `particles`, `camera`, `frame`, `select_geo`, `part_geo`, `drop_geo`, `hand`, `etat_reseau`, `appliquer_etat` | oui (principal) | — | `World`, `fanal-protocol` via `reseau`/`survie` | `Meta` + registre ; `EtatReseau`, `BlocReseau` | sons, toasts, particules, géométrie, adaptation réseau | très élevé |
| `etat_partie.rs` | `Meta` + `Default`, `OptionsMonde`, `Beast`, `Drop`, `Open`, `RoleJeu`, alias `Celeste`, `COOK` | non | non (production) | `fanal-protocol` (`Stack`, `Furnace`, `NefS`), `env`, `glam`, `serde` | `Meta` (52 clés `monde.json`), `RoleJeu`/`Drop` réseau | aucun | faible |
| `survie.rs` | `Drop`/`Open`/`COOK` réexportés ; `sound`, `put`, `flow_step`, `spill`, `drop_block`, `drops_step`, `drops_pickup*`, `furnaces_step`, `hurt`, `blesser_joueur`, `renaitre_joueur`, `respawn`, `survive`, `activate`, `sleep`, `use_item`, `spend`, `wear`, `mine_speed`, `grow`, `orphan_leaves`, `key` | oui | oui (`use crate::game::*`) | blocs, `World`, `Sfx`/`Furnace`, `items`, `player` | via `Meta` (`hp`, `food`, `drops`, `chests`, `furnaces`…) ; `EtatJoueur`, `DropReseau` | 17 sons via `sound`, 1 `Pop` direct, 7 toasts, particules via `chips`/`spark` | élevé |
| `joueur.rs` | `Joueur` (avatar, sac, stats, équipement, panneaux, gestes), `Deref` vers `Player`, gestion des joueurs de `Game` | oui | oui (`use crate::game::{Game, Meta}`) | `Player`, `Stack`, `Open`, `Sfx`, `chant`/`optique`/`retour`/`truelle` | `Meta` (joueur 0) ; `EtatJoueur` | aucun direct | moyen (cycle) |
| `player.rs` | `EYE`, `HALF`, `DT`, `Glow`, `phase_solid`, `Aabb`, `obstacles`, `sweep`, `Wish`, `Ev`, `Player::step`, `raycast`, `Hit` | non | non | `blocks`, `World` | non | aucun | faible |
| `mobs.rs` | constantes d'espèces, `St`, `Mob`, `Shot`, `body`, `hostile`, IA `steer`/`sees`/`prey`/`mobs_step`, `mood() -> audio::Mood`, `mob_geo` | oui | oui | `blocks`, `env`, `gen`, `gobe`, `items`, `player`, `render::EInst`, `audio::Mood`, `reseau::MobReseau` | `Meta.mobs` (`Beast`) ; `MobReseau` | 24 sons, nombreux `spark`/`chips`, géométrie | très élevé |
| `nef.rs` | `Nef`, `crafted`, `load`/`store`, `hold`, `boxes_near`, `mesh() -> Vec<EV>`, `demo_nef`, `gardien_geo`, `joueurs_geo`, `avatar_geo`, `nefs_step`, `helm_keys`, `nef_geo` | oui | oui | `blocks`, `mesh`, `models`, `player`, `Joueur`, `render::{EInst, Renderer, EV}`, `reseau`, `survie`, `carnet` | `Meta.nefs` (`NefS`) ; `MessageHote::Nefs`, `NefReseau` | 8 sons, particules, géométrie + `Renderer` | très élevé |
| `barque.rs` | `Barque`, `cap`, `siege`, `proue`, `corps`, `BarqueReseau`, `surface`, `barques_step`, `barques_ramer`, `barque_act`, `descendre`, `barque_geo` | oui | oui | `player`, `items`, `reseau`, `render::EInst`, `survie`, `carnet` | `Meta.barques` ; `BarqueReseau` | 5 sons, 2 `spark`, géométrie `EInst` | élevé |
| `leviathan.rs` | `SEG`, `ORG`, `VIE`, `Lv`, `Levi`, conversions réseau, `organs`, `summon`, `wound`, `levi_step`, `levi_think`, `levi_geo`, `dart_geo`, `shoot` | oui | oui | `env`, `items`, `mobs::Shot`, `reseau`, `render::EInst`, `survie`, `carnet` | `Meta.levi` ; `LeviReseau`, `DardReseau` | 18 sons, particules, géométrie | très élevé |
| `celeste.rs` | alias `Celeste` (réexport `etat_partie`), `celeste_step`, `celeste_light`, `celeste_geo` | oui | oui | `env`, `etat_partie::Celeste`, `mobs::VEILLEUR`, `models`, `ruins`, `render::EV` | `Meta.celestes` ; `EtatReseau.celestes` | 1 son, géométrie `EV` | moyen |
| `meteo.rs` | `Meteo`, `trouble`, `veil`, `apply(&mut Sky)`, `ink`, `meteo_step`, `meteo_geo` | oui | oui | `env::{self, DAY, Sky}`, `gen`, `mobs`, `models`, `render::EV` | champ non persisté `Game.sky` ; temps dans `EtatReseau.temps` | 1 son (`Thunder`), particules pluie/éclairs, `EV` | moyen |
| `phares.rs` | `phares_step`, foyers, allumage, `phare_geo`, conseils de boussole | oui | oui | `butin`, `carnet`, `env`, `items`, `mobs`, `models`, `ruins`, `render::EInst`, `survie::{key, Open, Sfx}`, `Game`, `Meta` | `Meta.phares` ; `EtatReseau.phares` | 5 sons, toasts de conseil, géométrie | moyen |
| `carnet.rs` | drapeaux `CASE`/`PAS`/`ORDRE`, `flag`, `done`, `goal`, `carnet_step`, `reveal`, `album_preparer(&mut Renderer)`, `BagUi::carnet` (UI) | oui | oui | `Game`, `Meta`, `ui::*`, `input::Input` (winit), `render::{Renderer, load_png, reduire}`, `survie::Sfx`, `album`, `chant`, `gobe`, `inv` | `Meta` (`goals`, `flags`, `lieux`, `vu`, `balises`, `cadres`) | 2 sons, 1 toast, interface, album PNG | élevé (règles + UI) |
| `items.rs` | identifiants et règles d'objets (`name`, `tool`, `max_stack`, `durability`, `valide`, `assainir_pile`, `food`, `attack`, `armor`, `smelt`, `recipes`, `can_craft`, `craft`, `give`, `room`, `sort`, `drops`, `art`, `pixel`) ; réexport `Stack` | non | non | `blocks`, `fanal_protocol::Stack`, `blocks::Tool` | `Stack` (sac, coffres, `Meta`) ; messages réseau | icônes dessinées (données CPU) | faible/moyen |
| `butin.rs` | `loot(seed, p, kind) -> Vec<Stack>` | non | non | `blocks`, `items`, `noise` | via coffres de `Meta` | aucun | faible |
| `gobe.rs` | `GOBE` et créature apprivoisée : IA, nourrissage, `GOBE`, `gobe_lamps`, `gobe_light`, `pose` (`Mat4`), `spark` | oui | oui | `blocks`, `items`, `mobs::{fwd, yaw_of, Mob, St}`, `player::Glow`, `survie::Sfx` | via `Mob`/`Meta.mobs` | 5 sons, particules, lumière/géométrie | élevé |
| `hameaux.rs` | `hameaux_step`, `rebatir`, `habiter`, `troquer`, `truc`/`troc`, `lampadaires` ; `BagUi::troc` (UI) | oui | oui | `Game`, `Meta`, `ui::*`, `inv::BagUi`, `items`, `mobs`, `ruins`, `env` | `Meta` (`habites`, `chantiers`, `troc`, `phares`…) | 5 sons, 5 toasts, interface de troc | élevé (règles + UI) |
| `optique.rs` | `Optique`, `Rais`, `SEUIL`, `rayon`, `optique_step`, `optique_invite_step`, `optique_put`, `portance`, `optique_geo` | oui | oui | `env`, `evenements_simulation`, `mobs`, `models`, `player::Aabb`, `render::EV`, `survie::Sfx` | `Meta.optiques` ; `EtatReseau.optiques` | 1 son (direct événement), géométrie `EV` | moyen |
| `chant.rs` | `Chant`, `chant_step`, mélodie, `sonner`, `accorder`, `chant_geo`, codec texte | oui | oui | `Game`, `Meta`, `mobs`, `models`, `render::EV`, `survie::Sfx`, `carnet` | `Meta.melodie`, `timbre_melodie` | 2 sons (`Note`), géométrie `EV` | moyen |
| `equerre.rs` | `PORTEE`, `refleter`, `equerre_put`, `reflets`, `refleter_pose`, `refleter_casse`, `eclats`, `equerre_geo` | oui | oui | `Game`, `Meta`, `items`, `models`, `nef`, `render::EV`, `carnet` | `Meta.equerres`, `braises` ; `EtatReseau.equerres`, `braises` | géométrie `EV` | moyen |
| `truelle.rs` | `Truelle`, `MAX`, `tracer`, `truelle_step`, `truelle_use`, `truelle_geo` | oui | oui | `Game`, `items`, `models`, `player::Aabb`, `render::EV`, `survie::Sfx` | non persistant | 1 son, particules, géométrie | moyen |
| `retour.rs` | `Geste`, `geste_neuf`, `geste_note`, `annuler` | oui | oui | `Game`, `Meta` (annulation), `items`, `survie::Sfx`, `equerre` | non | 1 son, `Pop` | moyen |
| `album.rs` | `dossier`, `liste`, `supprimer`, `encadrer_photo` | oui | oui | `Game`, `items`, `survie::Sfx`, `player` | fichiers PNG + `Meta.cadres` | 1 son, fichier | faible |
| `env.rs` | `DAY`, `tod`, `day`, `moon`, `Sky` (depuis E1), `sky`, `ink` | non | non | aucun (pur) | non | aucun | faible |
| `stats.rs` | `StatsSim`, `ResumeSim`, `StatsReseau`, `ResumeReseau` | non | non | `fanal-protocol` (`InstantaneIgnore`) | non | aucun (mesures) | faible |
| `evenements_simulation.rs` | `EvenementSon`, `EvenementSimulation` (P3.1-E3) | non | non | `fanal-protocol::Sfx`, `glam::DVec3` | non ; conversion aux frontières | événements neutres | faible |
| `entree_simulation.rs` | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` | non | non | aucun type winit | non (entrées réseau converties ailleurs) | aucun | faible |

### 1.2 Réseau, serveur, client et outils

| Module | Responsabilités | Dépendances notables | Effets / remarques |
|---|---|---|---|
| `reseau.rs` | réexports `fanal-protocol`, `MessageHote` (dette), `Hote`/`Invite`, `EvtHote`/`EvtInvite`, conversions entrées/panneaux, découverte UDP, threads `std::net`, `StatsReseau` | `etat_partie`, `entree_simulation`, `items::assainir_pile`, `stats`, `upnp`, `fanal-protocol` ; plus `game` ni `survie` (E2) | transport réseau, aucun rendu/audio/UI ; 14 tests |
| `session.rs` | `SessionHote`, `Session` ; orchestration hôte (entrées distantes, blocs, néfs, instantanés, sauvegarde, arrêt) | `game`, `nef`, `reseau`, `entree_simulation`, `player` | partagé client/serveur ; envoie `etat_reseau()` toutes les 1/30 s ; aucun effet graphique |
| `serveur.rs` | `OptionsServeur`, boucle headless 120 Hz, `attendre_pret`, bilan, compteurs, tests ; binaire `fanal-server` | `audio`/`render`/`lancement` **uniquement pour les compteurs** ; `session`, `game`, `save` | n'initialise ni fenêtre, ni `Renderer`, ni audio ; lié à `wgpu`/`winit`/`cpal` |
| `app.rs` | `App`, `Settings`, écrans, `tick`, adaptateur `sounds` (`evenements` → `audio.play`), dessin des toasts, menus, orchestration réseau | `winit`, `render`, `audio`, `ui`, `game`, `inv`, `carnet`, `session`, `chargement`… | client graphique ; non testable ici |
| `render.rs` | `Renderer`, `Camera`, `Frame`, `EInst`, `EV`, réexport `Sky`, upload/draw, PNG, compteurs | `wgpu`, `pollster`, `png`, `textures`, `env`, `blocks`, `gen`, `mesh`, `world` | GPU exclusivement ; `crate::render::Sky` est un réexport de `env::Sky` |
| `audio.rs` | `Mood` (15 champs), `Cmd`, `Audio`, banque synthétisée, `Mixer`, `play`, `mood`, `sorties_ouvertes`, `render` de test | `cpal`, `blocks::Snd`, `mobs::*`, `noise::Rng`, `survie::Sfx` | client uniquement ; cycle `audio ↔ mobs` |
| `ui.rs` | `Ui`, `Col`, `frame`, `ATLAS`, primitives, polices | `font`, `render::UV` | client uniquement |
| `inv.rs` | `BagUi` (sac, coffres, fourneaux), `show`, `bubble` ; interface + logique d'échange | `app::slot`, `ui::*`, `input::Input` (winit), `game`, `items`, `survie` | mixte règles/UI ; cycle `app ↔ inv` |
| `carte.rs` | `minimap`, `grande` (interface de carte) | `ui::*`, `game::Game` | client |
| `chargement.rs` | écran de chargement | `ui::*`, `app::logo_a` | client ; cycle `app ↔ chargement` |
| `models.rs`, `sculpt.rs` | primitives de géométrie `EV` et rigs | `render::EV` | géométrie client |
| `input.rs`, `touches.rs`, `lancement.rs` | entrées winit → `EntreeSimulation` ; configuration des touches ; boucle winit/wgpu | `winit`, `wgpu`, `render`, `app` | client ; aucun type winit dans la simulation depuis P3.1-B1 |
| `tools.rs`, `tests.rs`, `bench.rs` | robot et bancs (`--features robot`) | `app`, `render`, `audio`, `winit::keyboard::KeyCode` | outils de test uniquement |
| `lib.rs` | déclarations de 51 modules `src` + réexports `fanal-world` | toutes | câblage ; 0 logique |
| `fanal-world` | 11 modules : `blocks`, `coque`, `gen`, `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world` | `fanal-protocol`, `glam`, `bytemuck`, `flate2`, `rustc-hash` | aucun rendu/audio/UI/wgpu ; 13 tests |
| `fanal-protocol` | constantes, blocs, `Stack`/`Furnace`, `Snd`/`Sfx`, entrées, panneaux, entités, conteneurs, `EtatReseau`/`EtatJoueur`/`EtatLocalInvite`, `MessageInvite`, trames | `serde`, `serde_json` uniquement | `VERSION_PROTOCOLE = 2` ; 53 tests ; `MessageHote` hors crate |

## 2. Inventaire des dépendances graphiques, audio et UI

### 2.1 `crate::render` (et usages `wgpu`/`winit`/`cpal`)

| Fichier:ligne | Import / usage | Nature réelle | Classe (voir §5.2 de la mission) |
|---|---|---|---|
| `game.rs:12` | `Camera, EInst, Frame, Renderer, EV` | types de description d'image ; `Renderer` seulement dans `frame`, `drop_geo`, `hand` | 5 et 6 (méthodes mélangées) |
| `game.rs` (`camera`, `frame`, `part_geo`, `select_geo`, `drop_geo`, `hand`, `inst`) | construit `Camera`/`Frame`/`EV`/`EInst` ; `frame` décharge/charge `Renderer` et écrit des toasts | présentation + mutations `world`/`Renderer` | 5/6 |
| `nef.rs:11` | `EInst, Renderer, EV` ; `mesh() -> Vec<EV>`, `avatar_geo`, `nef_geo` | géométrie pure sauf `nef_geo` qui prend `&mut Renderer` | 5, 6 |
| `barque.rs:7`, `leviathan.rs:7`, `phares.rs:5`, `mobs.rs:11` | `EInst` | sorties de géométrie passées en `Vec<(usize, EInst)>` | 5 (données neutres `render::EInst`) |
| `celeste.rs:8`, `chant.rs:8`, `equerre.rs:6`, `optique.rs:11`, `truelle.rs:7`, `meteo.rs:9` | `EV` (+ `Sky` pour `meteo`) | géométrie `EV` ; `Sky` est en réalité `env::Sky` réexporté par `render` | 5 ; `Sky` = 4 (chemin à nettoyer) |
| `carnet.rs:206,217,218,233,260` | `Renderer`, `load_png`, `reduire`, `r.ui_patch` | préparation d'album photo (interface + GPU) | 5/6 côté client |
| `serveur.rs:9,13` | `audio`, `render` | **uniquement** compteurs `instances_creees()`, `moteurs_crees()`, `sorties_ouvertes()` | 2/7 (aucun usage graphique réel) |
| `app.rs`, `ui.rs`, `lancement.rs`, `tools.rs`, `tests.rs`, `bench.rs` | client/outils | rendu, UI, fenêtre, captures | client |
| `wgpu` | `render.rs` (buffers, pipelines, `instance()`), `lancement.rs` (surface, config), `launcher/` | GPU | client exclusivement |
| `winit` | `lancement.rs`, `input.rs`, `touches.rs`, `app.rs`, `inv.rs`, `carnet.rs`, `tests.rs`, `tools.rs` | fenêtre, clavier (`KeyCode`), `ApplicationHandler` | client/outils ; **aucun** module de simulation n'importe winit |
| `cpal` | `audio.rs` uniquement (`Audio::open`, flux de sortie ; compteur `SORTIES`) | audio | client uniquement |

Constats :

- Aucun module de simulation n'importe `wgpu` ni `cpal`.
- `Game::frame` est le seul point où la simulation appelle directement des méthodes
  GPU (`r.upload`, `r.unload`, `r.upload_tint`, `r.upload_far`, `r.trim_far`,
  `r.prendre_incidents`).
- Les imports `render::{EInst, EV}` dans les modules de règles sont des **types de
  données de géométrie** (sommets/instances), pas des appels GPU ; ils restent une
  dépendance de compilation vers le module `render` et empêchent d'extraire `fanal-core`
  en l'état.
- `meteo.rs` importe `Sky` via `render` alors que le type vit dans `env` (réexport
  `render.rs:118`) : simple dette de chemin, sans cycle.
- `nef.rs` utilise `Renderer` dans `nef_geo` (signature `&mut Renderer`) : couplage fort.

### 2.2 `crate::audio`

| Fichier:ligne | Usage | Classe |
|---|---|---|
| `mobs.rs:1254`, `mobs.rs:1282` | `Game::mood() -> crate::audio::Mood` (construit les 15 champs d'ambiance à partir de `world`, `pl`, `env`, `mobs`, `ink`) | 4 : type de données à rendre neutre ; 1 : la règle lit la simulation mais le résultat n'est qu'une ambiance |
| `audio.rs:2-5` | `audio` importe `blocks::Snd`, `mobs::*`, `noise::Rng`, `survie::Sfx` | cycle `audio ↔ mobs` ; `Sfx` est neutre mais passe par `survie` |
| `serveur.rs:9` | `audio::sorties_ouvertes()` | 2/7 : compteur seulement |
| `app.rs:569-579` | `self.audio.play(son.son, rel, son.volume, 0.5 * self.mood.cave)` (adaptateur) | 3 : production de son côté client |
| `tools.rs:91` | banc `--sons` (feature `robot`) | outil |
| `app.rs:254,587`, `audio.rs` | `Mood`, `Audio::mood` | client |

Aucun autre module de simulation n'importe `audio`. Le seul couplage de type est
`Mood` dans `mobs.rs` ; `serveur.rs` ne l'initialise pas.

### 2.3 `crate::ui` / `crate::app`

| Fichier:ligne | Usage | Classe |
|---|---|---|
| `inv.rs:2,8` | `app::slot`, `ui::*` ; `BagUi::show`, `bubble` ; importe aussi `input::Input` (winit) | 6 : règles d'inventaire et interface dans le même fichier |
| `carnet.rs:11` | `ui::*` ; `BagUi::carnet`, pages, album | 6 : progression + interface |
| `hameaux.rs:11` | `ui::*` ; `BagUi::troc` ; le reste (`hameaux_step`) est simulation | 6 : à séparer (troc UI vs règles) |
| `carte.rs:8` | `ui::*` | 5 : interface pure, lit `Game` |
| `chargement.rs:7,790` | `ui::*`, `app::logo_a` | client |
| `app.rs`, `ui.rs`, `lancement.rs` | interface et boucle | client |
| `ui.rs:3` | `render::UV` | client |

`Game` ne contient pas de champ `Ui` ; il contient `toast`, `libelles`
(`LibellesCommandes` injectés par le client), `open: Option<Open>` et `aim`, lus par
l'interface. Les interfaces appellent des méthodes de `Game` (`BagUi`) : couplage
bidirectionnel de fait, sans cycle d'import `game ↔ ui` (game n'importe pas `ui`).

### 2.4 `impl Game` (19 fichiers, 19 blocs)

`album.rs:45`, `barque.rs:99`, `carnet.rs:57`, `celeste.rs:47`, `chant.rs:68`,
`equerre.rs:45`, `game.rs:240`, `gobe.rs:28`, `hameaux.rs:111`, `joueur.rs:148`,
`leviathan.rs:206`, `meteo.rs:74`, `mobs.rs:165`, `nef.rs:175`, `optique.rs:89`,
`phares.rs:13`, `retour.rs:13`, `survie.rs:16`, `truelle.rs:27`.

Ces blocs ajoutent des méthodes à `Game` sans que `game.rs` importe forcément leur
module (ex. `celeste`, `phares`, `chant`, `equerre`, `truelle`, `hameaux`, `album`,
`retour`). Pour extraire `fanal-core`, il faudra soit déplacer ces méthodes avec l'état
de `Game`, soit passer par des traits/fonctions libres prenant un état de simulation.

## 3. Audit des effets de simulation

| Effet | Fonctions émettrices | Condition | Données | Effet client attendu | Gameplay | Réseau | Sauvegarde | Événement neutre ? | Risque |
|---|---|---|---|---|---|---|---|---|---|
| Sons de pose/casse/minage | `game::place`, `break_block`, `act` (`Dig`, `Swing`) ; `survie` (`activate`, `use_item`, `drop_block`, etc.) | action acceptée / progression | `Sfx`, `Option<DVec3>`, volume | `audio.play` avec atténuation/pan | retour seulement (sauf `Swing`/`Dig` timing visuel) | `EtatReseau.sons` (hôte → invités) | non | **fait** (`EvenementSimulation::Son`) | faible |
| Autres sons (17 modules, 105 appels `.sound`) | `mobs` 24, `leviathan` 18, `survie` 17, `nef` 8, `game` 6, `phares`/`hameaux`/`gobe`/`barque` 5, `inv` 3, `chant`/`carnet` 2, `meteo`/`celeste`/`truelle`/`retour`/`album` 1 | événements de jeu (pas, pas de créature, tir, etc.) | idem | idem | surtout retour ; `Note` porte la mélodie | idem (`EtatReseau.sons`) | non | type prêt ; émetteurs déjà convertis par le type de file | faible à moyen |
| `Sfx::Pop` au ramassage | `survie.rs:211` (push direct, hôte local seulement) | objet ramassé (`dist < 0.75`, `d.age > 0.45`, place dans le sac) | `Pop`, `None`, `0.5` | son au centre | aucun | non (les invités voient `DropReseau` et leur propre ramassage est simulé par l'hôte) | non | **fait** (même file, push direct conservé) | faible |
| `Sfx::Phase` optique | `optique.rs:229` (push direct) | lentille bascule (`on != état`) | `Phase`, position, `0.5` | son spatial | état de la lentille déjà modifié | `EtatReseau.optiques` (état), son envoyé via `sons` | non | **fait** | faible |
| Toasts / notifications | `Game::say`, `say_duree` (+ `toast.push` direct dans `phares.rs:149`, `frame` pour incidents de rendu) | info, tutoriel, erreur, message réseau | `String`, durée 1–30 s | texte en bas d'écran (`app.rs:2564`) | affichage seulement ; `meta.tips` limite les conseils | non synchronisé (sauf textes déjà envoyés par messages dédiés) | non | possible (variante `Notification`) mais **non fait** | faible/moyen |
| Particules de casse/minage | `game::chips` (casse, minage, chute de neige/glaçon, `retour`, `nef`, `mobs`, etc.) | casse, minage, chute, IA | position, RNG, texture/uv/couleur, gravité | `part_geo` → `EV` | visuel seul, **mais consomme `Game.rng`** | non | non | possible mais données déjà neutres dans `Particle` ; **non fait** | moyen (RNG partagé) |
| Étincelles / gouttes | `Game::spark` (~35 appels : `barque`, `optique`, `meteo`, `phares`, `chant`, `mobs`, `equerre`, `nef`, `survie`, `hameaux`, `leviathan`, `gobe`, `truelle`) | effets variés | idem | `part_geo` | visuel, consomme `Game.rng` | non | non | idem | moyen |
| Pluie / éclairs / tonnerre | `meteo_step` | météo, `dt` | `Meteo`, `Game.rng`, `Sfx::Thunder`, `spark` | `meteo_geo` + son | `Thunder` sonore ; `quake`/flash visuels | temps dans l'instantané, pas de champ météo | non | son déjà typé ; particules non | moyen |
| Dégâts / mort / respawn | `survie::hurt`, `blesser_joueur`, `renaitre_joueur`, `respawn`, `survive` | chute, ennemi, faim, PvP, etc. | `Sfx::Hurt`, toasts, `inv_t`, `hp`, `deaths`, `mort` | son, toast, écran de mort | **oui** (règles) | `EtatJoueur.hp`, `mort`, `renaitre` | `Meta` (`hp`, `deaths`, `drops`) | son déjà typé ; toasts plus tard | élevé |
| Artisanat | `items::craft`/`can_craft` (règle pure) ; UI `inv.rs` | recette et ingrédients | `Recipe`, `Stack` | son `Sfx::Craft` (via `inv`), mise à jour UI | **oui** | `EtatLocalInvite.inv`/conteneurs | `Meta.inv`/coffres | règle déjà pure ; UI/son côté client | faible |
| Ramassage d'objets | `survie::drops_step`, `drops_pickup`, `drops_pickup_distants` | proximité, âge, place | `Drop`, `Stack`, `Sfx::Pop` | son, objet dans le sac | **oui** | `DropReseau`, `EtatLocalInvite` | `Meta` via joueur | **fait** pour le son | moyen |
| Créatures | `mobs_step`, `mob_geo`, `gobe` | IA, spawn, combat | `Mob`, `Sfx::Mob`, `spark`, `EInst` | sons, particules, modèles | **oui** | `MobReseau` | `Meta.mobs` (`Beast`) | sons déjà typés ; géométrie/sons séparables | élevé |
| Nefs | `nefs_step`, `helm_keys`, `nef_geo`, `mesh`, `gardien_geo`, `joueurs_geo` | pilotage, dégâts, dock | `Nef`, `NefReseau`, sons, particules, géométrie | sons, géométrie, upload | **oui** | `MessageHote::Nefs`, `NefReseau` | `Meta.nefs` | sons typés ; géométrie à sortir | élevé |
| Barques | `barques_step`, `barques_ramer`, `barque_act`, `barque_geo` | rame, dérive, montée | `Barque`, `BarqueReseau`, sons | sons, sillage, géométrie | **oui** | `BarqueReseau` | `Meta.barques` | sons typés ; géométrie à sortir | moyen |
| Léviathan | `levi_step`, `levi_think`, `levi_geo`, `shoot` | événement de nuit, combat | `Levi`, sons, particules, `EInst` | sons, géométrie | **oui** | `LeviReseau`, `levi_vies` | `Meta.levi` | sons typés ; géométrie à sortir | élevé |
| Objets spéciaux (carillon, lentilles, lanternes, équerres, truelle) | `chant`, `optique`, `celeste`, `equerre`, `truelle`, `phares` | interaction / état | `Sfx` (`Note`, `Phase`, `Lamp`…), `spark`, `EV` | sons, particules, géométrie | **oui** | selon objet (`optiques`, `celestes`, `equerres`, `braises`, `lieux`) | selon `Meta` | sons déjà typés | moyen |
| Menus / interfaces | `app`, `inv`, `carnet`, `hameaux::BagUi::troc`, `carte`, `chargement` | écran, touche | `Ui`, `Input` | dessin immédiat | lecture/écriture via méthodes | non | non | hors événements | moyen (mélange) |
| Animations | `pl.bob`, `swing`, `equip`, `kick`, `fov_kick`, `oeil`, interpolation `alpha` | temps, actions | flottants de `Player`/`Game` | balancement caméra/main/avatar, balance des items | visuel, mais `swing`/`cool` règlent le rythme des coups | partiellement (`swing` dans `EtatJoueur`) | non | non | moyen |
| Caméra | `Game::camera`, `Game::frame` | chaque image | `pl`, `oeil`, `helm`, `world`, `fov` | `Camera`, `Frame` | non (lecture seulement) | non | non | non | moyen |

## 4. Audit de la géométrie

| Méthode | Fichier | Rôle / dépendances | Pure ? | Caméra / temps visuel | Lit / écrit la simulation | Types rendu / GPU | Verdict |
|---|---|---|---|---|---|---|---|
| `Game::camera(fov) -> Camera` | `game.rs:1425` | œil, mode photo, balancement, recul hors néf avec `raycast(world)`, `clock`, `fov_kick` | lecture pure (aucune mutation) | oui (caméra, `clock`, `bob`) | lit joueur, `helm`, `world`, `oeil` | `render::Camera` | à déplacer côté client avec un adaptateur de lecture ; dépend de `raycast` et de l'état ; risque moyen |
| `Game::frame(&mut Renderer, fov, show_hand) -> Frame` | `game.rs:1483` | vide files de maillage/tints/far, appelle `Renderer`, construit caméra, géométries, entités, main ; `say` sur incidents | **non** (mute `world`, `lamps`, `Renderer`) | oui | lit et mute l'état de rendu | `Renderer`, `Frame` | **doit rester client** ; point d'entrée du rendu ; à extraire avec adaptateur ; risque élevé |
| `Game::part_geo(&self, cam, &mut Vec<EV>)` | `game.rs:1356` | transforme `Particle` en quads `EV` face caméra | oui (sortie mutable) | dépend de la caméra passée et `oeil` | lit `parts`, `oeil`, `pl` | `EV` | géométrie pure de présentation ; candidat `fanal-render` (adaptateur) |
| `Game::select_geo(&self, cam, &mut Vec<EV>)` | `game.rs:1380` | contour du bloc visé, fissures de minage | oui | non (caméra en paramètre) | lit `aim`, `breaking` | `EV`, `models::cuboid`, `blocks::boxes` | géométrie pure ; candidat client |
| `Game::drop_geo(&self, r: &Renderer, cam, out)` | `game.rs:1679` | objets au sol : modèle `r.item_models`, animation `d.age`, distance `entites_pct` | lecture | oui (`d.age`, `clock` non utilisé ici) | lit `drops`, `entites_pct` | `Renderer`, `EInst` | nécessite un résolveur de modèles ; client |
| `Game::hand(&self, r: &Renderer, cam: &Camera, out)` | `game.rs:1735` | objet tenu / poing, balancement, coup, équipement | lecture | oui (`bob`, `swing`, `equip`, `vel`) | lit `held`, `pl`, `equip` | `Renderer`, `Camera`, `EInst`, `sculpt::GARDIEN` | client |
| `Game::inst(m, at, tint) -> EInst` | `game.rs:1809` | emballage d'instance | oui | non | non | `EInst` | pur, utilitaire |
| `Game::chips(p, s, n, face)` | `game.rs:1223` | crée `n` particules de bloc (texture, lumière `shade_at`, RNG) | **non** (mute `parts`, consomme `rng`) | non | lit monde/lumière, mute `parts`/RNG | aucun type rendu (`Particle` neutre) | **garder dans la simulation** (RNG partagé) ; les particules pourront être exposées comme événement plus tard |
| `Game::spark(pos, vel, col, size, life, grav, glow)` | `game.rs:1711` | ajoute une particule unie/lumineuse | **non** (mute `parts`) | non | mute `parts` | `models::LUM`/`FLAT` (u32) | garder dans la simulation pour l'instant ; `Particle` neutre |
| `Game::particles(dt)` | `game.rs:1325` | intégration (vitesse, gravité, collisions, durée), plafond | **non** (mute `parts`) | non | lit monde, mute `parts` | aucun | simulation neutre ; peut rejoindre le core |
| `Nef::mesh(&self) -> Vec<EV>` | `nef.rs:146` | maillage voxel de la coque via `mesh::build_small`, `models::to_ev` | oui (alloue `Vec<EV>`) | non | lit `Nef.map` | `EV` | géométrie pure ; candidat `fanal-render` |
| `Game::gardien_geo` | `nef.rs:195` | avatar local visible hors vue subjective / photo | lecture | oui (`alpha`) | lit joueurs, `outside`, `oeil` | `EInst`, `rigs` | client |
| `Game::joueurs_geo` | `nef.rs:207` | avatars des autres joueurs (hôte/invité) | lecture | oui (`alpha`, `clock`, animation) | lit joueurs, `role`, `actif` | `EInst`, `rigs` | client |
| `Game::avatar_geo` | `nef.rs:224` | rig complet d'un avatar (`Mat4`, main, tête, membres) | lecture | oui (`clock`, `bob`, `swing`) | lit `Joueur`, `Game` | `EInst`, `rigs`, `sculpt` | client |
| `Game::nef_geo(&mut self, r: &mut Renderer, cam, out)` | `nef.rs:678` | construit/synchronise les maillages de néfs et émet les instances | **non** | oui | mute `self.nefs`/cache et `Renderer` | `Renderer`, `EInst`, `EV` | mélangé ; dépendance `Renderer` à casser en priorité |
| `Game::barque_geo` | `barque.rs:385` | coque, voile, rames des barques | lecture | oui (flottement) | lit `barques` | `EInst`, `sculpt`, `carnet` (?) | client |
| `Game::levi_geo` / `dart_geo` | `leviathan.rs:636,838` | corps articulé du Léviathan, dards | lecture | oui (phase, `clock`) | lit `levi`, `darts` | `EInst`, `sculpt` | client |
| `Game::mob_geo` | `mobs.rs:1577` | instances des créatures | lecture | oui (anim, `alpha`) | lit `mobs`, `entites_pct` | `EInst`, `rigs` | client |
| `Game::phare_geo` | `phares.rs:205` | faisceaux / lanternes des phares | lecture | oui (temps) | lit `near_ph`/`phares` | `EInst` | client |
| `Game::optique_geo`, `truelle_geo`, `equerre_geo`, `chant_geo`, `celeste_geo`, `meteo_geo` | fichiers dédiés | géométrie `EV` des objets/effets | lecture (sortie mutable) | variable (`clock`, `swipe`) | lit les champs de jeu | `EV`, `models` | candidats client ; à déplacer après E3 |
| `Game::frame` appelle ces méthodes | `game.rs:1527-1568` | agrégation de `parts` et `ents` | mélangé | oui | lit/mute | `Renderer` | reste client |

Note : `Sky` (ciel) vit dans `env.rs` depuis P3.1-E1 ; `render.rs:118` le réexporte.
`meteo.rs` importe encore `crate::render::Sky` (chemin historique).

## 5. Audit des cycles

Méthode : graphe des références `crate::<module>` hors commentaires (`tests.rs`,
`tools.rs`, `bench.rs` exclus). Les références de `etat_partie.rs` vers
`game`/`survie`/`reseau` sont **uniquement dans `#[cfg(test)] mod tests`** (vérification
d'identité des réexports, lignes 451–511) : aucun cycle de production.

### 5.1 Cycles de modules confirmés

| Cycle | Import précis | Types responsables | Pourquoi | Résolution progressive | Nouvelle crate ? | Événements utiles ? |
|---|---|---|---|---|---|---|
| `game ↔ survie` | `game.rs:17 use crate::survie::*` ; `survie.rs:5 use crate::game::*` | `Game`, `Meta`, `Drop`, `Open`, `Sfx`, `COOK` (réexportés), `Furnace` | `survie` ajoute ~25 méthodes à `Game` ; `game` réutilise `Sfx`/constantes et appelle `survie::*` | finir de retirer de `game → survie` les symboles déjà neutres (`Sfx` → `fanal_protocol::Sfx`, `Open`/`Drop`/`COOK` → `etat_partie`) ; puis déplacer les règles dans `fanal-core` avec un état de simulation ; `survie` ne doit plus importer `Game` | oui pour supprimer le cycle (`fanal-core`) ; étapes intermédiaires possibles | oui pour les effets (son déjà fait ; toasts/particules plus tard) |
| `game ↔ joueur` | `game.rs:6 use crate::joueur::Joueur` ; `joueur.rs:3 use crate::game::{Game, Meta}` | `Joueur`, `Game`, `Meta` | `Game.joueurs: Vec<Joueur>` ; `joueur.rs` gère l'ajout/retrait dans `Game` et `depuis_meta(&Meta)` | éliminer `Meta` via `etat_partie::Meta` (déjà extrait) ; déplacer `Joueur` dans l'état de simulation ; sortir les fonctions d'ajout/retrait de `Game` | non pour le chemin `Meta` ; oui pour le reste | non |
| `game ↔ carnet` | `game.rs:666,1999 crate::carnet::PORTE_AZUR` ; `carnet.rs:4 use crate::game::Game` | `Game`, `Meta`, drapeaux `carnet` | `game` teste un drapeau de progression ; `carnet` étend `Game` (`carnet_step`, `reveal`) et mélange l'UI | extraire les constantes/drapeaux neutres dans un module de progression ; déplacer `carnet_step`/`reveal` dans le core, les pages `BagUi` côté client | non pour les constantes ; oui pour le reste | non |
| `game ↔ mobs` | `game.rs:13 use crate::mobs::{…}` (champs, `mobs_step`, etc.) ; `mobs.rs:5 use crate::game::Game` | `Mob`, `Shot`, `St`, `Game` | `Game.mobs`/`shots` ; `mobs.rs` implémente `mobs_step`, `mob_geo`, `mood` sur `Game` | séparer types/IA (core) de `mob_geo`/`mood` (client) ; retirer `EInst` et `audio::Mood` de l'IA ; supprimer `use crate::game` après extraction de l'état | oui | oui (sons déjà typés ; particules/toasts) |
| `game ↔ nef` | `game.rs:11 use crate::render::…`, champs `nefs: Vec<crate::nef::Nef>`, `nef::*` ; `nef.rs:4 use crate::game::Game` | `Nef`, `NefS`, `Game`, `Renderer` | état des néfs dans `Game` ; `nef.rs` étend `Game`, calcule géométrie et uploade via `Renderer` | déplacer `Nef` et `nefs_step`/`helm_keys` dans le core ; `mesh`/`avatar_geo`/`nef_geo`/`joueurs_geo`/`gardien_geo` dans l'adaptateur client ; retirer `Renderer` de la simulation | oui | oui (sons, particules) |
| `game ↔ barque` | champ `barques: Vec<crate::barque::Barque>`, appels `barques_*` ; `barque.rs:4 use crate::game::Game` | `Barque`, `BarqueReseau`, `Game` | état des barques dans `Game` ; `barque.rs` étend `Game` et importe `EInst` | sortir `Barque` et la simulation dans le core ; `barque_geo` côté client ; `carnet`/`reseau` à découpler | oui | oui (Splash, Pop…) |
| `game ↔ leviathan` | champ `levi: Option<crate::leviathan::Levi>`, appels `levi_*` ; `leviathan.rs:4 use crate::game::Game` | `Levi`, `LeviReseau`, `Game` | état/IA du Léviathan dans `Game` ; `leviathan.rs` étend `Game` + géométrie + réseau | types/IA/réplication dans le core/serveur ; `levi_geo`/`dart_geo` côté client ; événements pour rugissements/particules | oui | oui |
| `game ↔ meteo` | champ `sky: crate::meteo::Meteo`, appels `meteo_step` ; `meteo.rs:4 use crate::game::Game` | `Meteo`, `Sky`, `Game` | `Game.sky` ; `meteo.rs` étend `Game`, importe `render::{Sky, EV}` | remplacer `render::Sky` par `env::Sky` (dette de chemin) ; séparer `meteo_step` (core) de `meteo_geo` (client) ; retirer `EV` de la météo | oui | oui (tonnerre déjà typé, pluie/éclairs) |
| `game ↔ optique` | `game.rs` importe `crate::optique` (méthodes/champs du système) ; `optique.rs:7 use crate::game::Game` | `Optique`, `Rais`, `Game`, `EV` | système optique étendu sur `Game` + géométrie `EV` | `Optique` et `optique_step` dans le core ; `optique_geo` côté client ; le son passe déjà par `evenements_simulation` | oui | oui (déjà utilisé) |
| `game ↔ gobe` / `gobe ↔ mobs` / `game ↔ mobs` | `game.rs` `crate::gobe::GOBE` ; `gobe.rs:4 use crate::game::Game`, `gobe.rs:6 use crate::mobs::{…}` ; `mobs.rs:7 use crate::gobe::GOBE` | `GOBE`/`Mob`, `Game`, `Mat4` | créature apprivoisée partage `Mob` et `Game` ; `gobe.rs` mêle IA, lumière et pose | séparer l'IA dans le core, la lumière/géométrie côté client ; supprimer l'import croisé `gobe ↔ mobs` en déplaçant les helpers communs | oui | oui (sons, particules) |
| `game ↔ chant` (indirect via `carnet`) | `chant.rs:5 use crate::game::Game`, `carnet.rs` importe `chant` et `game` | `Chant`, `Game`, `Meta` | mélodie dans `Meta`, lecture/écriture et géométrie `EV` | `Chant`/mélodie dans le core ; `chant_geo` côté client ; extraire les drapeaux de `carnet` | oui | oui (`Note` déjà typé) |

### 5.2 Couplages sans cycle de module (vérifiés)

- `celeste`, `phares`, `equerre`, `truelle`, `hameaux`, `album`, `retour`, `inv`,
  `carte` : ils importent `Game` (et parfois `Meta`), mais `game.rs` ne référence pas
  `crate::celeste`, `crate::phares`, etc. (graphe hors tests : `game` → `barque`,
  `carnet`, `entree_simulation`, `env`, `etat_partie`, `evenements_simulation`, `gobe`,
  `items`, `joueur`, `leviathan`, `meteo`, `mobs`, `models`, `nef`, `optique`,
  `player`, `render`, `reseau`, `sculpt`, `stats`, `survie`, plus réexports
  `fanal-world`). Ils restent des **extensions de `Game`** : obstacle à la séparation
  de crate, pas cycle d'import.
- `audio ↔ mobs` : confirmé. `audio.rs` importe `mobs::*` (tables de sons) ; `mobs.rs`
  importe `crate::audio::Mood` dans `Game::mood`. Résolution : déplacer `Mood` dans un
  type neutre (module d'événements/ambiance ou core), et passer à `audio` des tables
  explicites au lieu de `mobs::*`. Pas de nouvelle crate nécessaire pour `Mood` seul.
- `gobe ↔ mobs` : confirmé (`mobs.rs` importe `gobe::GOBE` ; `gobe.rs` importe
  `mobs::{fwd, yaw_of, Mob, St}`). À traiter avec le découpage des créatures.
- `app ↔ inv`, `app ↔ chargement` : confirmés, internes au client.
- `carnet ↔ chant` : confirmé (`carnet` importe `chant` ; `chant` importe `carnet`) ;
  constantes/drapeaux à extraire.
- `etat_partie ↔ game/survie/reseau` : **faux positifs de tests uniquement** (voir
  ci-dessus).
- `serveur → audio/render/lancement` : arêtes uniques pour les compteurs (pas de cycle,
  pas d'initialisation). `serveur → session → game` ; aucun retour de `audio`/`render`
  vers `serveur`.

### 5.3 Graphe Mermaid actuel (modules, simplifié)

```mermaid
flowchart LR
  subgraph client[Client graphique et outils]
    APP[app] --> RENDER[render]
    APP --> AUDIO[audio]
    APP --> UI[ui]
    APP --> GAME[game]
    APP --> SESSION[session]
    INV[inv] --> UI
    INV --> APP
    CARNET[carnet] --> UI
    CARNET --> GAME
    HAMEAUX[hameaux] --> UI
    SERVEUR[serveur] -->|compteurs seuls| RENDER
    SERVEUR -->|compteurs seuls| AUDIO
    SERVEUR --> SESSION
  end
  subgraph sim[Simulation et règles]
    GAME <--> SURVIE[survie]
    GAME <--> JOUEUR[joueur]
    GAME <--> MOBS[mobs]
    GAME <--> NEF[nef]
    GAME <--> BARQUE[barque]
    GAME <--> LEVI[leviathan]
    GAME <--> METEO[meteo]
    GAME <--> OPTIQUE[optique]
    GAME <--> GOBE[gobe]
    GOBE <--> MOBS
    GAME <--> CARNET
    GAME --> RENDER
    GAME --> EVEN[evenements_simulation]
    SURVIE --> EVEN
    OPTIQUE --> EVEN
    GAME --> ETAT[etat_partie]
    SURVIE --> ETAT
    GAME --> WORLD[fanal-world]
    RESEAU[reseau] --> ETAT
    EVEN --> PROTO[fanal-protocol]
  end
  AUDIO <--> MOBS
  MOBS --> AUDIO
  SESSION --> GAME
  EXT[phares, celeste, chant, equerre, truelle, hameaux, album, retour, inv, carte] --> GAME
```

### 5.4 Graphe Mermaid cible (non implémenté)

```mermaid
flowchart LR
  subgraph core[fanal-core — cible non créée]
    SIM[Simulation, règles, Meta, file d'événements neutres]
    SIM --> WORLD[fanal-world]
    SIM --> PROTO[fanal-protocol]
  end
  subgraph srv[fanal-server — cible]
    SRV[Serveur dédié headless]
    SESS[session / transport]
    SRV --> SIM
    SRV --> SESS
  end
  subgraph client[fanal-client / fanal-render — cible]
    APP[app, interface, contrôles]
    ADAPT[Adaptateurs: sons, toasts, particules, géométrie, caméra]
    RENDER[render wgpu]
    AUDIO[audio cpal]
    APP --> ADAPT
    ADAPT --> RENDER
    ADAPT --> AUDIO
    APP --> SIM
  end
  SESS --> SIM
  SESS --> PROTO
  ADAPT -->|EvenementSimulation| SIM
```

Les flèches vers `ADAPT` représentent la consommation des événements et des lectures
de l'état, pas une dépendance de `fanal-core` vers le client. Cette cible n'est **pas**
implémentée dans P3.1-E3.

## 6. Conclusion de l'audit

- La simulation dépend de `render` par des **types de géométrie** (`EInst`, `EV`,
  `Camera`, `Frame`, `Renderer`) et d'`audio` par `Mood` ; les vraies dépendances GPU
  (`wgpu`) sont cantonnées à `render.rs` et `lancement.rs`, l'audio réel à `audio.rs`.
- Les sons étaient **déjà** une file neutre dans `Game` (`Vec<(Sfx, Option<DVec3>, f32)>`)
  consommée par `App::sounds` et synchronisée par `EtatReseau.sons` : E3-B type cette
  file sans créer de second système.
- Les cycles de modules avec `game` restent : `survie`, `joueur`, `carnet`, `mobs`,
  `nef`, `barque`, `leviathan`, `meteo`, `optique`, `gobe`. Les autres modules cités
  par la mission ne forment pas de cycle d'import mais étendent `Game` (19 fichiers
  `impl Game`).
- Prochaines étapes proposées : (E3-C) déplacer `Mood` et remplacer `render::Sky` par
  `env::Sky` dans `meteo`, sortir `mob_geo`/`meteo_geo`/`celeste_geo`/`phare_geo` etc.
  vers un adaptateur client ; puis (E4/E5) réduire les cycles `game ↔ …` par extraction
  de types et d'événements ; enfin seulement créer `fanal-core` et `fanal-render`.
