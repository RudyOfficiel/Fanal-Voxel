# Préparation de `fanal-core` — lot P3.1-E1

Date : 29 décembre 2026. Dépôt : `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
Aucun commit, aucun push, aucune crate `fanal-core` n'a été créé dans ce lot.

Ce document est l'audit de préparation de `fanal-core`. Il s'appuie sur le code réel
après le lot P3.1-D et sur la stabilisation `docs/STABILISATION-P31D.md`. Chaque
affirmation est **exécutée**, **vérifiée par lecture**, **déduite**, ou **impossible**
(voir la section 3 pour les fichiers réellement lus).

> **Mise à jour P3.1-E2** : `src/etat_partie.rs` existe désormais (`Meta` + `Default`,
> `OptionsMonde`, `Beast`, `Drop`, `Open`, `RoleJeu`, alias `Celeste`, `COOK`), les
> anciens chemins sont réexportés, et `reseau.rs` n'importe plus `game.rs` ni
> `survie.rs` : le cycle `game ↔ reseau` est supprimé au niveau des modules.
> 200 tests actifs, 5 ignorés. Détail : `docs/P31-E2-ETAT-NEUTRE.md`.
>
> **Mise à jour P3.1-E3-C1/C2** : `src/ambiance_simulation.rs` définit désormais
> `Mood` (14 `f32`, mêmes dérivations, aucun import) ; `mobs.rs` (`Game::mood`) et
> `app.rs` l'utilisent directement et `audio.rs` le réexporte temporairement pour
> `tools.rs`. Le cycle `audio ↔ mobs` est supprimé (`audio → mobs` unidirectionnel
> pour les tables de sons subsiste). 209 tests actifs, 5 ignorés. Détail :
> `docs/P31-E3-C2-MOOD-NEUTRE.md`, `docs/P31-E3-C1-STABILISATION.md`.
>
> **Mise à jour P3.1-E3-A/B** : `src/evenements_simulation.rs` définit
> `EvenementSon` (`Sfx`, `Option<DVec3>`, volume) et `EvenementSimulation::Son`,
> sans dépendance graphique/audio/UI. `Game.sfx` devient
> `Game.evenements: Vec<EvenementSimulation>` (plafond 64 inchangé) ; `App::sounds`
> reste l'adaptateur client ; `EtatReseau.sons` et `MessageHote` ne changent pas.
> Chemin protégé : pose/casse de bloc (un événement unique, refus silencieux).
> 205 tests actifs, 5 ignorés. Les cycles `game ↔ …` et `mobs → audio::Mood`
> subsistent ; `Mood`, la géométrie (`*_geo`, `frame`, `camera`) et les toasts ne
> sont pas encore déplacés. Détail : `docs/P31-E3-AUDIT-SIMULATION-CLIENT.md`,
> `docs/P31-E3-EVENEMENTS-NEUTRES.md`.

## 1. État initial réel

- Workspace Cargo : membres `launcher`, `crates/fanal-protocol`, `crates/fanal-world` ;
  paquet racine `fanal` 1.6.0 (éditions 2021, `autobins = false`) avec deux binaires :
  `fanal` (`src/main.rs`) et `fanal-server` (`src/bin/fanal_server.rs`). Fonctionnalité
  `robot = []`.
- Dépendances directes de `fanal` (`Cargo.toml`) : `fanal-protocol` (chemin),
  `fanal-world` (chemin), `wgpu = "24"`, `winit = "0.30"` (feature `serde`),
  `glam = "0.29"` (feature `bytemuck`), `bytemuck = "1"` (derive), `pollster = "0.4"`,
  `png = "0.17"`, `cpal = "0.15"`, `serde = "1"` (derive), `serde_json = "1"`,
  `flate2 = "1"`, `rustc-hash = "2"`. **Aucune dépendance `rand`** : le générateur
  pseudo-aléatoire est `noise::Rng` dans `fanal-world`.
- `crates/fanal-world` : dix modules (`blocks`, `coque`, `gen`, `geometrie`, `mesh`,
  `noise`, `ruins`, `save`, `section`, `world`), dépendances `fanal-protocol`,
  `bytemuck`, `flate2`, `glam`, `rustc-hash` ; ni `wgpu`, ni `winit`, ni `cpal`, ni
  `fanal` (graphe Cargo, `docs/STABILISATION-P31D.md` §3).
- `src/lib.rs` réexporte les dix modules de `fanal-world` et déclare 49 modules
  (`app`, `audio`, `barque`, `bench` [robot], `butin`, `carnet`, `carte`, `celeste`,
  `chant`, `chargement`, `credits`, `entree_simulation`, `env`, `equerre`, `font`,
  `game`, `gobe`, `hameaux`, `input`, `inv`, `items`, `joueur`, `lancement`,
  `leviathan`, `meteo`, `mobs`, `models`, `nef`, `optique`, `phares`, `player`,
  `render`, `reseau`, `retour`, `sculpt`, `serveur`, `session`, `stats`, `survie`,
  `tests` [robot], `textures`, `tools` [robot], `touches`, `truelle`, `ui`, `upnp`).
  Il n'existe pas de fichier `src/harnais.rs` : ce nom de la liste de mission est
  absent du dépôt (rien n'a été inventé).
- Tests : 188 actifs, 0 échec, 5 ignorés après le test ajouté par P3.1-E1 (187 avant
  P3.1-E1). Aucun commit : l'état Git reste celui décrit dans
  `docs/STABILISATION-P31D.md` §2, plus `src/env.rs` modifié et
  `docs/{STABILISATION-P31D,PREPARATION-FANAL-CORE}.md` créés.
- `fanal-server` est une cible binaire du paquet `fanal` : il compile et lie encore
  `wgpu`, `winit`, `cpal` (le paquet `fanal` les déclare et `src/lib.rs` déclare
  `render`, `audio`, `lancement`). Il ne les initialise pas (compteurs 0 au bilan).

## 2. Responsabilités actuelles (classement)

| Module | Responsabilités réelles (code lu) | Catégorie | Destination |
|---|---|---|---|
| `game.rs` | `Meta`, `OptionsMonde`, `Game` (état de partie, joueurs, monde), création/ouverture/sauvegarde, boucle `update`, actions (`act`, `place`, `break_block`), particules, caméra/`frame`, orchestration hôte/invité, instantanés (`etat_reseau`, `appliquer_etat`), 19 tests | mélange : règles+état (core), sauvegarde, adaptation réseau, présentation, composition | découper (§4) |
| `entree_simulation.rs` | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` ; 5 tests | entrée de simulation neutre ; libellés d'interface | `fanal-core` |
| `butin.rs` | `loot(seed, p, kind) -> Vec<Stack>` : tirage déterministe des coffres | règles de jeu | `fanal-core` |
| `items.rs` | identifiants d'objets, `name`, `tool`, `max_stack`, `durability`, `valide`, `assainir_pile`, `food`, `attack`, `armor`, `fuel`, `smelt`, `fits`, `give`, `room`, `count`, `Ing`, `Recipe`, `recipes`, `can_craft`, `craft`, `take`, `sort`, `drops`, `rayon`, `all` ; `art`/`pixel` (dessin d'icônes) ; `pub use fanal_protocol::Stack` | règles + présentation (icônes) | règles → `fanal-core`, `art`/`pixel` → client |
| `survie.rs` | `Drop`, `Open`, `sound`, `put`, `wake`, `flow_step`, `spill`, `drop_block`, `throw`, `drops_step`, `drops_pickup*`, `furnaces_step`, `hurt`, `blesser_joueur`, `renaitre_joueur`, `respawn`, `safe_light`, `in_ink`, `survive`, `splash`, `activate`, `sleep`, `sleep_step`, `use_item`, `spend`, `wear`, `mine_speed`, `grow`, `random_ticks`, `orphan_leaves`, `key` ; `pub use fanal_protocol::{Furnace, Sfx}` | règles de survie (pousse des `EvenementSimulation` dans `Game.evenements` depuis E3) | `fanal-core` |
| `joueur.rs` | `Joueur` (avatar, sac, stats, équipement, panneaux, gestes), `nouveau`, `depuis_meta(&Meta)`, gestion `Game` (ajouter/assurer/retirer joueur), `Deref`/`DerefMut` vers `joueurs[local]` | état du joueur | `fanal-core` |
| `player.rs` | physique : `EYE`, `HALF`, `DT`, `Glow`, `phase_solid`, `Aabb`, `obstacles`, `sweep`, `Wish`, `Ev`, `Player::step`, `raycast`, `Hit` | simulation pure | `fanal-core` |
| `stats.rs` | `StatsReseau`/`ResumeReseau` (compteurs réseau), `StatsSim`/`ResumeSim` (durées de tick), 4 tests | stats ; réseau pour `StatsReseau` | `StatsSim` → `fanal-core` ; `StatsReseau` → adaptateur réseau/serveur |
| `env.rs` | `DAY`, `tod`, `day`, `moon`, `sky(time) -> Sky`, `ink(time)` ; depuis P3.1-E1 `Sky` vit ici ; 1 test ajouté | simulation pure (cycle jour/nuit) | `fanal-core` |
| `mobs.rs` | constantes d'espèces, `St`, `Mob`, `Shot`, `body`, `hostile`, `mood() -> ambiance_simulation::Mood` (neutre depuis E3-C2), IA (`steer`, `sees`, `prey`, `mobs_step`…), conversions `MobReseau`, géométrie `EInst` ; 2 tests | IA/état (core) + géométrie (render) + conversion réseau | découper |
| `nef.rs` | `Nef`, `crafted`, `load/store`, `hold`, `boxes_near`, `mesh() -> Vec<EV>`, `demo_nef`, `gardien_geo`, `joueurs_geo`, `avatar_geo`, `activate_heart`, `nefs_step`, `helm_keys`, `spin_nef`, `dock`, `nef_aim`, `nef_geo`, `nef_lamps`, `nef_light`, `nef_fx` ; `pub use fanal_protocol::NefS` ; `RoleJeu`, `carnet::VOL` | simulation + géométrie + réseau | découper |
| `barque.rs` | `Barque`, `cap`, `siege`, `proue`, `corps`, conversions `BarqueReseau`, `surface`, `barques_step`, `barques_ramer`, `barque_act`, `descendre`, `barque_geo` | simulation + conversion + géométrie | découper |
| `gobe.rs` | `GOBE`, `PLEIN`, `portee`, `think_gobe`, `gobe_rend`, `gobe_nourrir`, `gobe_proche`, `gobe_lamps`, `gobe_light`, `pose` (`Mat4`) | IA (core) + rendu/lumière (render) | découper |
| `leviathan.rs` | `SEG`, `ORG`, `VIE`, `Lv`, `Levi`, `vers_reseau`/`depuis_reseau`/`appliquer_reseau`, `organs`, `summon`, `wound`, `levi_ray`, `levi_body`, `levi_step`, `levi_think`, `levi_lamps`, `levi_geo`, `shoot` | simulation + réseau + géométrie | découper |
| `hameaux.rs` | `METIERS`, `PAR_JOUR`, `offres`, `lampadaires`, `habitants`, `cap`, `hameaux_step`, `rebatir`, `place_libre`, `habiter`, `think_veilleur`, `parler`, `restant`, `peut_troquer`, `troquer`, `renseigner`, interface `BagUi::troc` (`ui::*`) | règles + interface locale | règles → core, fenêtre de troc → client |
| `meteo.rs` | `Meteo`, `trouble`, `veil`, `apply(&mut Sky)`, `ink()`, `meteo_step` (particules, éclairs), `Mood` via `game::mood` ? (non : `Game::mood` est dans `mobs.rs`) | simulation + présentation (`Sky`, `EV`, `models`) | découper |
| `celeste.rs` | `Celeste` (sérialisé dans `Meta`), `celeste_step`, `celeste_light`, `celeste_geo` (`EV`, `models`) | simulation + géométrie | découper |
| `phares.rs` | logique des phares (`phares_step`, `foyer`, allumage), `carnet::CAVEAU`, `butin::loot`, `EInst` | règles + géométrie | découper |
| `optique.rs` | `Optique`, `Rais`, `SEUIL`, `rayon`, `optique_step`, `optique_invite_step`, `optique_put`, `portance`, `optique_geo` (`EV`, `models`), réexports `geometrie` | simulation + géométrie | découper |
| `chant.rs` | `Chant`, `nom`, `boucle`, `decoder_melodie`, `chant_step`, mélodies, `sonner`, `accorder`, `chant_geo` ; 2 tests | règles + géométrie | découper |
| `equerre.rs` | `PORTEE`, `refleter`, `actif`, `equerre_put`, `reflets`, `refleter_pose`, `refleter_casse`, `eclats`, `equerre_geo` | règles + géométrie | découper |
| `truelle.rs` | `Truelle`, `MAX`, `free_cell`, `tracer`, `truelle_step`, `truelle_stop`, `truelle_use`, `truelle_geo` | règles + géométrie | découper |
| `retour.rs` | `Geste`, `geste_neuf`, `geste_note`, `annuler` | règles | `fanal-core` |
| `album.rs` | `dossier`, `liste`, `supprimer`, `encadrer_photo` | composition/stockage de captures | client (ou adaptateur) |
| `carnet.rs` | `CASE`, `PAS`, `ORDRE`, drapeaux (`CAVEAU`…), `flag`, `done`, `pas_actif`, `goal`, `carnet_step`, `reveal`, interface `BagUi` (album, pages, `render`/`load_png`) ; 1 test | règles de progression + interface | règles → core, pages → client |
| `reseau.rs` | `RoleJeu`, conversions `entree_*`, `panneau_*`, `assainir_conteneur`, `MessageHote`, `Hote`, `Invite`, `EvtHote`/`EvtInvite`, découverte UDP, threads `std::net`, `StatsReseau` ; réexports `fanal-protocol` ; 14 tests | données réseau (déjà dans `fanal-protocol` pour l'essentiel) + adaptation + transport | `MessageHote`/`RoleJeu`/conversions → serveur ou protocole ; transport → serveur |
| `session.rs` | `SessionHote` (démarrage, `evenements`, `tick`, `sauvegarder`, `arreter`), `PERIODE_INSTANTANE` ; 3 tests | adaptation réseau + orchestration d'hôte | serveur / bibliothèque serveur |
| `serveur.rs` | `OptionsServeur`, `usage`, `analyser_arguments`, `resoudre_monde`, `attendre_pret`, `boucle`, `executer`, `lancer`, bilan ; 5 tests | composition serveur | `fanal-server` |
| `render.rs` | `Renderer` (wgpu, pipelines, arènes), `Camera`, `Frame`, `EV`, `EInst`, `UV`, `Sky` (réexport de `env`), `Globals`, `Model`, `save_png`, `reduire`, `load_png`, compteurs d'instances | présentation graphique | futur `fanal-render` |
| `audio.rs` | `Audio` (cpal), réexport temporaire de `ambiance_simulation::Mood`, `Cmd`, `Bank`, synthèse, compteur de sorties | audio client | client |
| `app.rs` | `Settings`, `Screen`, `Session` (Hôte/Invité), `Photo`, `App` (menus, HUD, réseau, audio, boucle d'image), `tick`, `reseau_evenements`, 4 tests | composition applicative + interface + contrôles | client (`fanal`) |
| `ui.rs` | `Atlas`, `Ui`, `Col`, `hex`, constantes de style | interface + `render::UV` | client |
| `inv.rs` | `BagUi`, `Zone`, écrans sac/artisanat/coffre/fourneau/catalogue, `hint`, `bubble`, `winit` ; aucune logique de jeu hors `items` | interface | client |
| `input.rs` | `Input` (winit), `commandes() -> EntreeSimulation` ; 5 tests | contrôles physiques → frontière neutre | client |
| `touches.rs` | `ACTIONS`, `Lien`, `publier`, `nom`, `libelles_commandes`, `traduire`, `lier`, `fixe`, `libelle` ; 1 test | configuration clavier | client |
| `lancement.rs` | boucle winit (`ApplicationHandler`), fenêtre, icône, boîte d'erreur Windows, `lancer` | composition client | client |
| `main.rs` / `serveur` bin | `fanal::lancer()` / `fanal::serveur::executer(&args)` | points d'entrée | client / serveur |
| `carte.rs` | `Carte` (cache du relief), 2 tests | interface | client |
| `chargement.rs` | `But`, `Chargement`, `Phase`, 3 tests | interface | client |
| `credits.rs` | écran de crédits, 1 test | interface | client |
| `font.rs`, `textures.rs`, `models.rs`, `sculpt.rs` | police bitmap, textures, modèles `EV`, sculpture | présentation | client / render |
| `upnp.rs` | ouverture de port UPnP IGD, 3 tests | transport réseau | serveur |
| `bench.rs`, `tests.rs`, `tools.rs` | bancs, scénarios robot, outil `--bench` (fonctionnalité `robot`) | outils de test | client (outils) |
| `crates/fanal-world` | monde voxel (déjà extrait) | état du monde, génération, maillage, sauvegarde | `fanal-world` |
| `crates/fanal-protocol` | constantes, blocs réseau, objets, sons, conteneurs, entités, entrées, panneaux, états, instantanés, trames | données réseau | `fanal-protocol` |

## 3. Modules inspectés

Lecture complète (fichier entier) : `src/entree_simulation.rs`, `src/butin.rs`,
`src/joueur.rs`, `src/player.rs`, `src/env.rs`, `src/session.rs`, `src/lib.rs`,
`src/main.rs`, `src/bin/fanal_server.rs`, `Cargo.toml`, `crates/fanal-world/Cargo.toml`,
`crates/fanal-world/src/lib.rs`, `crates/fanal-protocol/Cargo.toml`, `launcher/Cargo.toml`,
`src/harnais.rs` (absent : constaté).

Lecture partielle ciblée (lignes lues entre parenthèses) : `src/game.rs` (1–330, 399–1210,
1989–2755, 2755–2900, 3643–3760 ; le reste : tests et `placement`/`place` hors extraits),
`src/survie.rs` (1–120, 313–470), `src/items.rs` (1–80), `src/stats.rs` (tout sauf la fin
des tests), `src/render.rs` (45–135, 300–370), `src/audio.rs` (12–60),
`src/app.rs` (1–60, 205–300, 548–625, 780–845, 2190–2260), `src/serveur.rs` (1–90,
160–215, 355–470), `src/reseau.rs` (1–90, extraits de conversions),
`src/carnet.rs` (1–70, 57–155), `src/inv.rs` (1–60), `src/ui.rs` (96–140),
`src/meteo.rs` (1–80), `src/mobs.rs` (31–80), `src/nef.rs` (22–62).

Inspection par inventaire et recherche de symboles (pas de lecture intégrale) :
`src/mobs.rs` (suite), `src/nef.rs` (suite), `src/barque.rs`, `src/gobe.rs`,
`src/leviathan.rs`, `src/hameaux.rs`, `src/celeste.rs`, `src/phares.rs`,
`src/optique.rs`, `src/chant.rs`, `src/equerre.rs`, `src/truelle.rs`, `src/retour.rs`,
`src/album.rs`, `src/input.rs`, `src/touches.rs`, `src/lancement.rs`, `src/carte.rs`,
`src/chargement.rs`, `src/credits.rs`, `src/font.rs`, `src/textures.rs`,
`src/models.rs`, `src/sculpt.rs`, `src/upnp.rs`, `src/bench.rs`, `src/tests.rs`,
`src/tools.rs`, `src/lib.rs` des crates, `tests/*.rs` (noms et structure),
`crates/fanal-world/src/*.rs` (déjà audités en P3.1-D, non relus intégralement ici).

Limite : cet audit ne prétend pas avoir relu ligne à ligne les 52 000 lignes du dépôt.
Les responsabilités des modules partiellement lus reposent sur leurs signatures, leurs
imports et leurs appels, vérifiés par recherche.

## 4. Cartographie détaillée de `game.rs`

### 4.1 Types et constantes

| Nom | Responsabilité | Dépendances directes | Entrées / sorties | État modifié | wgpu / winit / rendu / caméra / audio / réseau / UI | Destination | Risque | Tests existants | Tests manquants |
|---|---|---|---|---|---|---|---|---|---|
| `Meta` (l. 28) | état sérialisé du monde et du joueur 0 (temps, position, sac, santé, entités, phares, néfs, options) | `serde`, `Stack`, `Drop`, `Furnace`, `Beast`, `NefS`, `Celeste` | — / JSON `monde.json` | — | non / non / non / non / non / non (type utilisé par `reseau::MessageHote`) / non | `fanal-core` (format de sauvegarde figé) ou module d'état partagé | élevé (format) | sauvegardes P3.1-C3/C4, `liste_des_mondes…` | compat anciennes sauvegardes |
| `OptionsMonde` | options de création (paisible, difficile, encre, jour court, mort définitive, sans ruines) | — | — | — | aucun | `fanal-core` | faible | via `create_opts` | — |
| `JOUR_COURT`, `avance_temps` | facteur de vitesse du temps | — | `bool` / `f64` | — | aucun | `fanal-core` | faible | `journees_plus_courtes_accelerent_le_temps` | — |
| `Beast` | créature sérialisée dans `Meta.mobs` | `Mob` (chargement) | — | — | aucun | `fanal-core` | faible | sauvegardes | — |
| `Particle` | particule d'effet (position, vitesse, durée, taille, texture, UV, couleur, gravité) | `glam` | — | — | champs de rendu (`tex`, `uv`, `col`) mais aucun type `render` | présentation / événements | moyen (mélange état visuel et simulation) | `particules_pluie_eclairs_respectent_qualite_et_plafond` | — |

### 4.2 Champs de `Game` par catégorie

- **Simulation / monde / règles** : `world`, `time`, `rng`, `tick_reseau`, `ham_t`,
  `ham_n`, `mot`, `lamps`, `near_lamps`, `lamp_t`, `flow`, `drops`, `picked`, `chests`,
  `furnaces`, `decay`, `dusk_day`, `tick_t`, `flow_t`, `mobs`, `shots`, `mob_acc`,
  `spawn_t`, `no_spawn`, `seeded`, `quake`, `near_ph`, `ph_t`, `nefs`, `levi`,
  `levi_day`, `levi_wait`, `omen`, `aube`, `darts`, `shoot_t`, `fait`, `melodie_jouant`,
  `melo_t`, `melo_i`, `sky` (`Meteo`), `barques`, `parts` (particules), `oeil`.
- **Joueurs** : `joueurs`, `local`, `noms`, `absents`.
- **Sauvegarde / partie** : `meta`, `dir`, `autosave`, `derniere_sauvegarde_ok`, `stats`.
- **Adaptateurs réseau / serveur** : `role`, `entrees_distantes`, `seqs_invites`,
  `seq_invite_local`, `acc_hote`, `blocs_attente`.
- **Présentation / client** : `toast`, `sfx`, `libelles`, `balance`, `particules`,
  `entites_pct`, `ready`, `freeze_time`, `expo`, `open_s`, `alpha`, `clock`, `acc`.
- **Champs strictement privés** : `acc_hote`, `blocs_attente`, `acc`, `lamp_t`, `tick_t`,
  `flow_t`, `ph_t`.

Conclusion : `Game` n'est pas « un état de simulation » ; c'est un agrégat de
simulation, de présentation, d'adaptateurs réseau et de réglages client. Un simple
renommage `Game` → `Core` ne réglerait rien.

### 4.3 Fonctions et méthodes (ordre du fichier)

| Nom | Responsabilité | Entrées → sorties | État modifié | Dépendances (wgpu/winit/rendu/caméra/audio/réseau/UI) | Destination | Risque | Tests existants | Tests manquants |
|---|---|---|---|---|---|---|---|---|
| `slug` | nom de dossier sûr | `&str` → `String` | — | aucun | composition | faible | via `liste_des_mondes…` | — |
| `journaliser_dans`, `journaliser` | trace d'erreur console + fichier | `&Path`, `&str` | fichier `plantage.log`/journal | aucun (I/O) | composition | faible | `liste_des_mondes…` | — |
| `lire_meta`, `list_worlds`, `list_worlds_dans` | découverte et récupération `.bak` des mondes | `&Path` → `Vec<(PathBuf, Meta)>` | fichiers (restauration) | aucun | composition / sauvegarde | faible | `liste_des_mondes_et_recuperation` | — |
| `Game::create`, `create_opts` | crée dossier + `Meta` + monde, sauvegarde initiale ; graine vide = `SystemTime` | `&str`, `&str`, `bool`, `i32`, `OptionsMonde` → `Game` | dossier de monde | aucun | composition (`fanal`) | moyen (horloge = non déterministe) | via `partie_essai` | graine vide non testée |
| `Game::open` | charge `meta`, crée `World::new_mode`, place le joueur, construit `Game` | `Option<PathBuf>`, `Meta`, `i32` → `Game` | — | aucun | composition | moyen (nombreux champs) | nombreux | — |
| `Game::save` | écrit `Meta` + colonnes via `Store`, copie `.bak`, gère erreurs, `say`, `stats` | `&mut self` → `()` | `meta`, `dossier`, `derniere_sauvegarde_ok`, `autosave`, `toast`, `stats` | non / non / non / non / non / non (refuse `RoleJeu::Invite`) / toast | sauvegarde | moyen | `sauvegarde_p31c3/c4`, `echec_de_sauvegarde_est_signale`, `stats_sim…` | — |
| `held`, `glow` | objet tenu, source de lumière portée (fanal, barque, gobe) | `&self` → `Stack`, `Glow` | — | aucun | `fanal-core` | faible | via `entree_neutre…` | — |
| `say`, `say_duree` | empile un message d'interface (5 max) | `impl Into<String>`, `f32` → `()` | `toast` | UI (file de messages) | événement neutre → client | faible | `libelles_des_commandes…` | — |
| `update` | point d'entrée solo : `update_interne` puis `stats` | `Option<&EntreeSimulation>`, `f32`, `f32` → `()` | `stats` | non / non / non / non / non / non / non | `fanal-core` | élevé (boucle complète) | `stats_sim…`, `entree_neutre…`, `partie_essai` | — |
| `update_interne` | pas de simulation : streaming monde, temps, autosave, lecture de l'entrée (regard, case, molette, actions), physique à pas fixe (`Player::step`), survie, sommeil, objets, fourneaux, créatures, Léviathan, dards, néfs, météo, phares, carnet, `flow_step`, `random_ticks`, `raycast` de visée, `act`, adaptation de l'exposition | `Option<&EntreeSimulation>`, `f32`, `f32` → `()` | quasi tout `Game`/`Joueur`/`World` | non / non / non / non / non (`RoleJeu::Hote` pour `drops_pickup_distants`) / non / non (`say`, `sound`) | `fanal-core` (avec événements) | très élevé | couvert indirectement par plusieurs tests | test pas-à-pas multi-systèmes |
| `expo_but`, `joueur_vise` | exposition visée ; autre joueur visé | `DVec3` / `&self` → `f32`, `Option<(usize, f64)>` | — | aucun | `fanal-core` | faible | via `instantane_synchronise…` (PVP) | `joueur_vise` seul |
| `act` | actions du joueur depuis `EntreeSimulation` : clic milieu, barre de nef, Léviathan, PVP, bête, minage, pose, activation, usage d'objet | `&EntreeSimulation`, `f32` → `()` | `sel`, `inv`, `swing`, `cool`, `breaking`, `nef`, etc. | non / non / non / non / non (`carnet`) / non / `say` | `fanal-core` | élevé (règles fines) | `entree_neutre…` (partiel) | pose/casse via entrée |
| `break_block` | casse un bloc : particules, remplacement (eau), son, phares, portes, blocs reposant dessus, butin, usure, feuilles orphelines | `IVec3`, `State` → `()` | `world`, `meta`, `drops`, `sfx`, `parts`, `inv` | non / non / non / non / non / non / non | `fanal-core` | élevé | via `registre_des_blocs_modifies` (set/get directs) | casse via `break_block` |
| `placement` | calcule le bloc à poser selon objet tenu, face, regard, remplacement, créatif | `&self`, `IVec3`, `State`, `Vec3`, `IVec3` → `Option<(IVec3, State)>` | — | aucun | `fanal-core` | moyen | non testé directement | oui |
| `place` | pose effective : modifications, son, consommation, carnet, bloque si entité dans la case | `&mut self`, `IVec3`, `State`, `Vec3`, `IVec3`, `bool` → `bool` | `world`, `inv`, `meta`, `sfx`, `carnet` | non / non / non / non / non / non / non | `fanal-core` | moyen | non testé directement | oui |
| `part_facteur`, `cap_particules`, `plafonner_particules`, `chips`, `shade_at`, `feuilles`, `particles`, `part_geo`, `select_geo` | particules (pluie, feuilles, éclats, éclair), échantillon de lumière, géométrie `EV` des particules et de la sélection | `&self`/`&mut self`, `DVec3`, `&mut Vec<EV>` → `f32`/`usize`/`()` | `parts`, `feuilles`, `rng` | non / non / oui (`EV`) / non / non / non / non | effets → core (spawn neutre), géométrie → `fanal-render` | moyen | `particules_pluie_eclairs_respectent_qualite_et_plafond` | — |
| `camera` | caméra selon œil, mode photo, fonctionnement, barque | `fov: f32` → `Camera` | — | non / non / oui (`render::Camera`) / oui / non / non / non | `fanal-render` / client | faible | via scénarios | — |
| `frame` | construit une `Frame` complète (ciel, entités, particules, UI, main), téléverse au `Renderer` | `&mut self`, `&mut Renderer`, `f32`, `bool` → `Frame` | `Renderer`, `alpha`, `sky` | non / non / oui / oui / non / non / `say` (erreur de rendu) | `fanal-render` / client | moyen | scénarios robot | — |
| `drop_geo`, `spark`, `hand`, `held_key`, `inst` | géométrie des objets au sol, main, modèle tenu, instanciation `EInst` | `&Renderer`/`&Camera`, `DVec3`, `Mat4`, `Vec4` → `Vec<(usize, EInst)>`/`EInst`/`u32` | — | non / non / oui / oui / non / non / non | `fanal-render` | faible | via `frame` | — |
| `update_hote` | enveloppe `update_hote_interne` + `stats` | `Option<&EntreeSimulation>`, `f32`, `f32`, `&[(usize, EntreeJoueur)]` → `()` | `stats` | non / non / non / non / non / relation (`EntreeJoueur`) / non | `fanal-core` (commandes neutres) | élevé | `hote_sans_entree_locale_joue_les_entrees_distantes`, `session_hote_*` | — |
| `update_hote_interne` | hôte autoritaire : applique renaissances, fusionne les entrées distantes, sous-pas fixes (`update`), pas des joueurs distants (`pas_distant`), `alpha` | idem → `()` | `acc_hote`, `entrees_distantes`, tout l'état | non / non / non / non / non / conversion `entree_vers_commandes` / non | adaptation réseau → appele `fanal-core` | élevé | 3 tests session + `hote_sans_entree…` | — |
| `pas_distant` | un pas fixe pour un joueur distant en basculant `local` (même code que le joueur local) | `usize`, `&EntreeSimulation`, `f32`, `f32` → `()` | joueur `i`, monde | non / non / non / non / non / non / `libelles`, `say` | `fanal-core` | élevé | `hote_sans_entree_locale…` | — |
| `update_invite` | invité sans autorité : blocs en attente, streaming, météo/optique/chant locaux | `f32` → `()` | `clock`, `alpha`, `blocs_attente`, `mobs`/`sky`/etc. | non / non / non / non / non / `appliquer_blocs_attente` / non | adaptation réseau / client invité | moyen | `instantane_synchronise…` | — |
| `appliquer_etat_local` | hôte applique l'état local d'un invité (sac, équipement, panneau, conteneur) après validation | `usize`, `&EtatLocalInvite` → `()` | `joueurs[id]`, `seqs_invites`, `chests`/`furnaces` | non / non / non / non / non / `reseau::{panneau_vers_open, assainir_conteneur}` / non | adaptation réseau / serveur | moyen | `etat_local_invite_est_valide_par_l_hote` | — |
| `appliquer_nefs` | remplace la liste des néfs depuis le réseau | `&[NefS]` → `()` | `nefs` | non / non / non / non / non / type `NefS` / non | adaptation réseau | faible | via session | — |
| `recevoir_bloc`, `appliquer_blocs_attente` | applique un bloc reçu de l'hôte ; met en attente si la colonne n'est pas chargée | `BlocReseau` → `()` | `world`, `blocs_attente` | non / non / non / non / non / type `BlocReseau` / non | adaptation réseau | faible | via session | — |
| `blocs_modifies`, `blocs_modifies_reference` | liste des blocs différents de la génération (cache `Column::modifications()` ; référence par balayage complet, `#[cfg(test/robot)]`) | `&self` → `Vec<BlocReseau>` | — | non / non / non / non / non / type `BlocReseau` / non | adaptateur réseau (ou helper `fanal-core`) | faible | 5 tests `registre_des_blocs_modifies_*` | — |
| `etat_reseau` | construit l'instantané complet autoritaire (`EtatReseau`) | `&mut self` → `EtatReseau` | `tick_reseau`, `seqs_invites`, `stats` | non / non / non / non / non / nombreuses conversions `reseau` / non | adaptation réseau (serveur) | élevé (champs) | `instantane_synchronise_tout_le_monde`, `stats_sim…` | tous les champs |
| `appliquer_etat` | applique un instantané reçu (temps, phares, joueurs, créatures, néfs, conteneurs, drapeaux…) | `&EtatReseau` → `()` | tout l'état invité | non / non / non / non / non / conversions `reseau` / non | adaptation réseau (client) | élevé | `instantane_synchronise_tout_le_monde`, `pvp_reglable…` | — |
| `mod tests` (19 tests) | liste, temps, stats, registre différentiel (5), accueil multijoueur, validation `EtatLocalInvite`, filtrage créatures, PVP/renaissance, instantané complet, paisible/Léviathan, distance, particules, entrée neutre, libellés, hôte sans entrée locale, échec de sauvegarde | — | — | — | tests | — | — | — |

## 5. Dépendances Cargo

| Dépendance | Type | Utilisation réelle vérifiée | Core ? | Client ? | Serveur ? |
|---|---|---|---|---|---|
| `wgpu` 24.0.5 | directe `fanal` | `src/render.rs` uniquement (Renderer, textures, pipelines, buffers) ; mention dans `serveur.rs` (commentaire) et `credits.rs` (texte) | non | oui | **non** (compilée aujourd'hui via `fanal`) |
| `winit` 0.30.13 | directe `fanal` | `input.rs`, `touches.rs`, `app.rs`, `inv.rs`, `carnet.rs`, `lancement.rs`, `tests.rs`/`tools.rs` (robot) ; mentions en commentaires dans `serveur.rs`, `session.rs`, `reseau.rs`, `lib.rs` | non | oui | **non** |
| `cpal` 0.15.3 | directe `fanal` | `src/audio.rs` (`Audio`, `Mixer`, sortie) ; texte dans `credits.rs` | non | oui | **non** |
| `pollster` 0.4 | directe `fanal` | `src/render.rs` (blocage de l'initialisation wgpu) | non | oui | non |
| `png` 0.17 | directe `fanal` | `render.rs` (`save_png`, `load_png`), `album.rs`, `app.rs`, `carnet.rs`, `credits.rs`, `lancement.rs`, `bench.rs`, `tests.rs`, `tools.rs` | non | oui | non |
| `glam` 0.29.3 | directe `fanal`, `fanal-world` | vecteurs/matrices : `player`, `joueur`, `game`, `mobs`, `nef`, `render`, `env`, `meteo`, `fanal-world` (`mesh`, `gen`, `coque`, `geometrie`…) | **oui** | oui | oui (via core/world) |
| `bytemuck` 1.25.2 | directe `fanal`, `fanal-world`, launcher | `render.rs` (`Pod`, `Zeroable`), `fanal-world/mesh.rs` ; `launcher/src/gfx.rs` | non (direct) ; oui via `fanal-world` | oui | via `fanal-world` |
| `serde` 1.0.230 | directe `fanal`, `fanal-protocol`, launcher | `Meta`, `Settings`, `App` (`Settings`), `reseau` (messages), `serveur`, `session`, `touches`, `survie` (`Drop`), `fanal-protocol` | **oui** (format `Meta`) | oui | oui |
| `serde_json` 1.0.157 | directe `fanal`, `fanal-protocol` | `monde.json`, messages/trames, `Settings`, tests/bench | **oui** (sauvegarde) | oui | oui |
| `rustc-hash` 2.1.5 | directe `fanal`, `fanal-world` | `FxHashMap`/`FxHashSet` : `game`, `optique`, `chant`, `nef`, `inv`, `render`, `audio`, `fanal-world` | **oui** | oui | oui |
| `flate2` 1.1.11 | directe `fanal`, `fanal-world`, launcher | `fanal-world/save.rs` (zlib régions) ; `launcher/src/archive.rs` ; dans `src/` : texte `credits.rs` seulement | non (dans `fanal`) ; oui via `fanal-world` | via `fanal-world` | oui via `fanal-world` |
| `fanal-world` (chemin) | directe `fanal` | `blocks`, `coque`, `gen`, `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world` | **oui** | oui | oui |
| `fanal-protocol` (chemin) | directe `fanal`, `fanal-world` | `fanal-world` : `blocks.rs` réexporte `Snd` (`pub use fanal_protocol::Snd`) ; `fanal` : `reseau` (tout le noyau), `items` (`Stack`), `survie` (`Furnace`, `Sfx`), `stats` (`InstantaneIgnore`), `nef` (`NefS`), `game` (via `reseau`) | **oui, si justifié** : données pures seulement (`Stack`, `Sfx`, `Furnace`) ; jamais le transport | oui | oui |
| `rand` | absente | aucun générateur externe ; `fanal_world::noise::Rng` (LCG/xorshift interne) | non nécessaire | — | — |
| `fanal-launcher` (paquet séparé) | membre workspace | dépend de `wgpu`, `winit`, `pollster`, `bytemuck`, `serde`, `serde_json`, `flate2`, `png` ; ne dépend ni de `fanal`, ni de `fanal-protocol`, ni de `fanal-world` | non | — | non |

Distinction directe / transitive : voir `cargo tree -p fanal-world --locked`
(`docs/STABILISATION-P31D.md` §3.2). Pour `fanal`, les dépendances directes sont celles
du `Cargo.toml` racine ; les transitives incluent `naga`, `ash`, `gpu-allocator`, etc.
(via `wgpu`), `wayland`/`x11` (via `winit`), `alsa` (via `cpal`). **Ce sont ces
dépendances transitives qui empêchent aujourd'hui `fanal-server` d'être compilé sans
graphisme** : `fanal-server` est une cible de `fanal`, qui dépend de `wgpu`, `winit`,
`cpal`.

## 6. Cycles réels de dépendances

Convention : `A ↔ B` signifie que les fichiers de `A` citent des symboles de `B` et
réciproquement (imports ou chemins `crate::…`). Presque tous les cycles passent par
`impl Game` dispersés : chaque module de gameplay étend `Game` (`use crate::game::Game`)
et `game.rs` appelle ses méthodes ou lit ses champs.

| # | Cycle | Fichiers | Symboles réellement utilisés | Pourquoi le cycle existe | Bloie une extraction ? | Plus petite réduction | Risque | Tests nécessaires |
|---|---|---|---|---|---|---|---|---|
| 1 | `game ↔ survie` | `src/game.rs`, `src/survie.rs` | `game.rs` : `use crate::survie::*`, `self.put`, `self.sound`, `self.flow_step`, `self.drops_step`, `self.furnaces_step`, `self.survive`, `self.sleep_step`, `self.use_item`, `self.activate`, `self.break_block`, `self.wake` ; `survie.rs` : `use crate::game::*` (`Game`, `Meta`, `Joueur`, `Particle`), `impl Game` | `survie.rs` est une extension de `Game` (même état) | **oui** si un seul des deux part dans `fanal-core` | déplacer `survie` et `game` ensemble, ou exposer des accesseurs minimaux (aucun `pub` global) | moyen | tests de survie dédiés (à créer), sauvegardes |
| 2 | `game ↔ joueur` | `src/game.rs`, `src/joueur.rs` | `game.rs` : `use crate::joueur::Joueur`, `self.joueurs`, `Joueur::depuis_meta` ; `joueur.rs` : `use crate::game::{Game, Meta}`, `impl Game`, `Deref` | `Joueur::depuis_meta` lit `Meta` ; `Game` possède `Vec<Joueur>` | **oui** si `Meta` reste dans `game` | extraire `Meta` dans un module d'état neutre (réexporté par `game`) | faible-moyen | `liste_des_mondes`, sauvegardes |
| 3 | `game ↔ carnet` | `src/game.rs`, `src/carnet.rs` | `game.rs` : `self.carnet_step()`, `self.flag(crate::carnet::PORTE_AZUR)` (l. 825, 2158) ; `carnet.rs` : `use crate::game::Game`, `impl Game`, `self.meta.goals`, `self.meta.flags`, `self.meta.lieux`, `self.meta.vu` ; autres drapeaux posés hors de `game.rs` : `carnet::VOL` (`nef`), `MER` (`barque`), `AUBE` (`leviathan`), `CHANT` (`chant`), `REFLET` (`equerre`), `CAVEAU` (`phares`) | carnet = règles de progression stockées dans `Meta` + interface (`BagUi`, `render`) | **oui** (mélange UI et règles) | extraire les règles (`flag`, `done`, `goal`, `carnet_step`, `reveal`, constantes) dans un module sans `ui`/`render` ; laisser les pages dans `inv`/`carnet` client | moyen | `carnet` test existant + test `flag/goal` |
| 4 | `game ↔ reseau` | `src/game.rs`, `src/reseau.rs` (+ `src/survie.rs` via `Open`) | `game.rs` : `BlocReseau`, `ConteneurReseau`, `DardReseau`, `DropReseau`, `EntreeJoueur`, `EtatJoueur`, `EtatLocalInvite`, `EtatReseau`, `NefReseau`, `RoleJeu`, `reseau::entree_vers_commandes`, `panneau_depuis_open`, `panneau_vers_open`, `assainir_conteneur`, `MobReseau` ; `reseau.rs` : `use crate::game::Meta`, `use crate::survie::Open`, `use crate::entree_simulation::EntreeSimulation`, `MessageHote::Bienvenue { meta: Box<Meta> }` | `MessageHote` transporte `Meta` (état sauvegardé) ; `game` produit/consomme les types réseau | **oui** (bloquant pour une crate sans transport) | extraire `Meta`, `RoleJeu`, `Open` dans un module d'état neutre ; sortir `etat_reseau`/`appliquer_etat`/`blocs_modifies` de `Game` vers un adaptateur dans `fanal` | moyen-élevé | tests réseau (14) + session (3) + protocole (6) |
| 5 | `game ↔ render` (arête, pas cycle) | `src/game.rs` → `src/render.rs` ; aucune arête `render → game` (vérifié) | `game.rs` : `Camera`, `EInst`, `Frame`, `Renderer`, `EV`, `models::cuboid`, `crate::meteo::Meteo::apply(&mut Sky)` | fonctions de rendu (`camera`, `frame`, `drop_geo`, `hand`, `part_geo`, `select_geo`) logées dans `game.rs` | **oui** pour extraire `game` : `game` importe `render` | déplacer `camera`, `frame`, `drop_geo`, `hand`, `part_geo`, `select_geo`, `spark`, `inst` dans un adaptateur client (lecture d'accesseurs) ; remplacer `Renderer` par des événements | moyen | scénarios robot + `particules_pluie…` |
| 6 | `game ↔ audio` (arête indirecte) | `src/mobs.rs` → `src/audio.rs` (`Mood`) ; `audio.rs` n'importe ni `game` ni `render` | `mobs.rs` : `pub fn mood(&self) -> crate::audio::Mood`, `crate::audio::Mood { … }` ; `app.rs` : `g.mood()`, `self.audio.play/mood` | `Mood` (décor sonore) est un type de données dans `audio.rs` | **oui** pour `mobs` : `mobs` dépend de `audio` (cpal) | déplacer `Mood` dans un type neutre (`fanal-core` ou module d'effets) ; `audio` le consomme | faible | tests `mobs` (2) |
| 7 | `game ↔ nef ↔ carnet/reseau` | `src/game.rs`, `src/nef.rs`, `src/carnet.rs`, `src/reseau.rs` | `nef.rs` : `use crate::game::Game`, `DIRS`, `carnet::VOL`, `RoleJeu`, `EInst`, `Renderer`, `EV` ; `game.rs` : `nefs`, `nef::Nef`, `nef_geo`, `nefs_step`, `nef_boxes`, `nef_aim`, `helm_keys`, `nef_fx`, `NefS` | extension `impl Game` + géométrie + rôle réseau | **oui** | séparer géométrie (`nef_geo`, `avatar_geo`, `gardien_geo`, `joueurs_geo`, `mesh`) et supprimer `RoleJeu` des modules de simulation | moyen-élevé | tests session/instantané ; ajouter test `nef_aim` |
| 8 | `game ↔ mobs` (+ `reseau`, `render`, `audio`) | `src/game.rs`, `src/mobs.rs` | `game.rs` : `mobs`, `shots`, `mob_acc`, `spawn_t`, `mobs_step`, `mob_aim`, `strike`, `pet`, `Mob` ; `mobs.rs` : `Game`, `MobReseau`, `EInst`, `models`, `audio::Mood`, `impl Game` | `mobs.rs` étend `Game`, sérialise et convertit pour le réseau | **oui** | sortir géométrie/conversions/`Mood` ; garder IA+état dans `fanal-core` | moyen | `mobs` (2) + ajouter tests IA |
| 9 | `game ↔ barque ↔ carnet/reseau/render` | `src/game.rs`, `src/barque.rs` | `barque.rs` : `Game`, `BarqueReseau`, `EInst`, `carnet::MER`, `impl Game` ; `game.rs` : `barques`, `barques_step`, `barque_act`, `barques_ramer`, `descendre`, `Barque` | extension `impl Game` + conversion + géométrie | **oui** | sortir `barque_geo` et conversions | moyen | tests session/instantané |
| 10 | `game ↔ leviathan ↔ carnet/reseau` | `src/game.rs`, `src/leviathan.rs` | `leviathan.rs` : `Game`, `LeviReseau`, `EInst`, `carnet::{AUBE}` ; `game.rs` : `levi`, `darts`, `levi_step`, `levi_geo`, `levi_lamps`, `wound`, `summon`, `shoot` | extension `impl Game` + réseau + géométrie | **oui** | sortir géométrie et conversions | moyen | tests session/instantané |
| 11 | `game ↔ meteo ↔ render` | `src/game.rs`, `src/meteo.rs`, `src/env.rs` | `meteo.rs` : `Game`, `env::{self, DAY}`, `render::{Sky, EV}`, `models::LUM`, `survie::Sfx`, `impl Game` ; `game.rs` : `sky: Meteo`, `meteo_step`, `ink()` | `meteo_step` étend `Game` et produit `EV`/`Sky` | **oui** | sortir `apply`/`EV`/`models` ; garder règles/état dans core ; `Sky` est déjà dans `env` (P3.1-E1) | moyen | `particules_pluie_eclairs…` |
| 12 | `game ↔ celeste/phares/optique/chant/equerre/truelle` | `src/game.rs` et chacun de ces fichiers | tous : `use crate::game::Game`, `impl Game`, `EInst`/`EV`/`models` ; `game` : champs `celestes` (dans `Meta`), `phares`, `optique`, `chant`, `truelle`, `equerres` (dans `Meta`) et appels `*_step`/`*_geo` | modules = extension `impl Game` + géométrie `EV` | **oui** | sortir `*_geo` vers l'adaptateur client ; les règles restent dans core | moyen | à compléter (peu de tests unitaires) |
| 13 | `game ↔ gobe/hameaux/retour/album` | `src/game.rs`, `src/gobe.rs`, `src/hameaux.rs`, `src/retour.rs`, `src/album.rs` | `Game`, `impl Game` ; `hameaux` : `inv::BagUi`, `ui::*` ; `album` : `PathBuf` | extension `impl Game` ; `hameaux` mêle règle et fenêtre de troc | **oui** (hameaux/album) | sortir `BagUi::troc` et `encadrer_photo` ; garder `troquer`/`parler`/`restant` dans core | moyen | aucun test dédié sauf `phares` (1) |
| 14 | `game ↔ ` `env` | `src/game.rs`, `src/env.rs`, `src/meteo.rs` | `game.rs` : `env::sky`, `env` ; `env.rs` : `noise::{lerp, smooth}`, `glam` (plus `render` depuis P3.1-E1) ; `meteo.rs` : `env::{self, DAY}` | cycle de simulation normal | non (couche interne du futur core) | — | faible | test `ciel_et_maree_deterministes` |
| 15 | `game ↔ items` | `src/game.rs`, `src/items.rs` | `game.rs` : `items::{self, Stack}`, `items::attack`, `items::tool`, `self.held()` ; `items.rs` : `blocks`, aucun `game` | pas un cycle : arête simple `game → items` | non | — | faible | — |
| 16 | `game ↔ inv` | `src/game.rs` (aucun import `inv`), `src/inv.rs` | `inv.rs` : `use crate::game::Game`, `BagUi` méthodes prennent `&mut Game` et modifient `inv`/`chests`/`furnaces`/`open` | l'inventaire est une interface qui écrit dans `Game` | non pour `game` ; **oui** pour séparer l'interface de l'état (inv → client) | sortir les mutations de `BagUi` vers des méthodes de `Game` (`fanal-core`) | faible | tests `inv` ? (aucun test unitaire dédié) |
| 17 | `game ↔ player` | `src/game.rs`, `src/player.rs` | `game.rs` : `use crate::player::*`, `Player::step`, `raycast`, `Wish`, `Ev`, `Aabb`, `Glow` ; `player.rs` : `blocks`, `world` (pas `game`) | arête simple | non | — | faible | ajouter tests `sweep`/`raycast` |
| 18 | `reseau ↔ session/serveur` | `src/reseau.rs`, `src/session.rs`, `src/serveur.rs` | `session` : `Hote`, `EvtHote`, `MessageHote`, `MessageInvite`, `EntreeJoueur`, `RoleJeu` ; `serveur` : `SessionHote`, `reseau::{MAX_JOUEURS, PORT_DEFAUT, VERSION_PROTOCOLE}` ; `reseau` ne cite ni `session` ni `serveur` | arête simple (adaptateur → transport) | non | — | faible | tests serveur (4) + session (3) |
| 19 | `affichage ↔ simulation via carnet/hameaux` | `src/carnet.rs`, `src/hameaux.rs`, `src/inv.rs`, `src/app.rs`, `src/ui.rs` | `carnet.rs` : `render::{Renderer, load_png, reduire}`, `font::glyph`, `BagUi` ; `hameaux.rs` : `inv::BagUi`, `ui::*` ; `inv.rs` : `app::slot`, `input::Input`, `winit`, `ui::*`, `touches::nom` ; `app.rs` : `Game`, `Input`, `Renderer`, `models`, `ui::*` | interface et règles dans les mêmes fichiers | **oui** pour `carnet`/`hameaux`/`inv` | découper règles (core) et écrans (client) | moyen | tests UI faibles |

Cycles **non** bloquants : 14, 15, 17, 18, plus la dépendance interne
`gen ↔ ruins` déjà enfermée dans `fanal-world` (classe 5, documentée en P3.1-D).
Arêtes bloquantes pour créer `fanal-core` : 1 à 13 (tout ce qui touche `Game`,
`Meta`, `Open`, `RoleJeu`, les types `render::{EV, EInst, Camera, Frame, Renderer}` et
`audio::Mood`). La suppression du cycle `env ↔ render` (en fait arête
`env → render` sur `Sky`) a été faite par P3.1-E1 (§Annexe A) : `env` est désormais un
module de simulation pur, sans dépendance au rendu.

Depuis P3.1-E2, le cycle 4 (`game ↔ reseau`) est supprimé au niveau des modules :
`reseau.rs` n'importe plus `game` ni `survie` (`Meta`, `Open`, `RoleJeu` et `COOK`
viennent de `etat_partie`) ; l'arête `game → reseau` reste (types réseau et conversions
dans `game.rs`). Les cycles 1 à 3 et 5 à 19 restent inchangés, y compris `game ↔ joueur`
(`joueur.rs` importe encore `Meta` via `crate::game`, même si le type est défini dans
`etat_partie`). Détail : `docs/P31-E2-ETAT-NEUTRE.md`.

## 7. Graphes Mermaid

### 7.1 État actuel (après P3.1-E1)

```mermaid
flowchart LR
  subgraph proto["crates/fanal-protocol"]
    P["constantes, blocs, objets, sons,<br/>conteneurs, entités, entrées, panneaux,<br/>états, instantanés, messages, trames"]
  end
  subgraph world["crates/fanal-world"]
    W["blocks, coque, geometrie, section, noise,<br/>gen, ruins, mesh, save, world"]
  end
  subgraph fanal["paquet fanal (src/)"]
    subgraph sim["Simulation et règles"]
      G["game"]
      REG["survie, joueur, player, items, butin,<br/>stats, env, entree_simulation"]
      ENT["mobs, nef, barque, gobe, leviathan, hameaux,<br/>meteo, celeste, phares, optique, chant,<br/>equerre, truelle, retour, album"]
      CAR["carnet"]
    end
    subgraph net["Réseau et serveur"]
      R["reseau"]
      S["session, serveur, upnp"]
    end
    subgraph cli["Client et présentation"]
      A["app, input, touches, lancement"]
      REN["render, models, textures, sculpt"]
      AUD["audio"]
      UI["ui, font, inv, carte, chargement, credits"]
    end
  end
  W --> P
  REG --> W
  ENT --> W
  G --> W
  G --> REG
  REG --> G
  G --> ENT
  ENT --> G
  G --> CAR
  CAR --> G
  G --> REN
  G --> R
  R --> G
  R --> REG
  ENT --> REN
  ENT --> R
  ENT --> AUD
  CAR --> UI
  CAR --> REN
  A --> G
  A --> REN
  A --> AUD
  A --> UI
  A --> S
  S --> G
  S --> R
  S --> W
  UI --> REN
  UI --> G
```

### 7.2 Cible (non imposée, à valider par les lots E2–E4 puis P3.1-F)

```mermaid
flowchart TD
  subgraph client["client graphique (paquet fanal)"]
    CLI["app, interface, contrôles, audio,<br/>composition applicative"]
    RENDER["crates/fanal-render<br/>wgpu, winit, EV/EInst, shaders"]
  end
  subgraph server["crates/fanal-server"]
    SRVLIB["bibliothèque : Hote, Invite, SessionHote,<br/>conversions réseau, serveur"]
    SRVBIN["binaire fanal-server"]
  end
  subgraph core["crates/fanal-core"]
    CORE["Simulation, règles, joueurs,<br/>événements neutres"]
  end
  WORLD["crates/fanal-world"]
  PROTO["crates/fanal-protocol"]
  CLI --> CORE
  CLI --> RENDER
  CLI --> SRVLIB
  CLI --> WORLD
  RENDER --> WORLD
  RENDER --> CORE
  SRVLIB --> CORE
  SRVLIB --> WORLD
  SRVLIB --> PROTO
  SRVBIN --> SRVLIB
  CORE --> WORLD
  CORE -. "types de données justifiés<br/>seulement (Stack, Sfx, Furnace)" .-> PROTO
  WORLD --> PROTO
```

Lecture : le serveur ne dépend ni de `fanal-render`, ni du client, ni de l'audio ; il
ne compile donc pas `wgpu`, `winit`, `cpal`. `fanal-core` ne dépend ni du rendu, ni du
transport, ni de l'interface.

## 8. Types candidats à l'extraction vers `fanal-core`

- Entrées : `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` (`entree_simulation`).
- État de partie : `Meta`, `OptionsMonde`, `Beast`, `Drop`, `Open`, `Joueur`, `Player`,
  `Wish`, `Ev`, `Aabb`, `Glow`, `Hit`.
- Temps : `env::{DAY, tod, day, moon, sky, ink, Sky}`.
- Physique et terrain : `player::{phase_solid, obstacles, sweep, raycast, DT, EYE, HALF}`.
- Objets et règles : tout `items` sauf `art`/`pixel` ; `butin::loot` ; `Stack`, `Sfx`,
  `Furnace` (types de données de `fanal-protocol`, à réexporter ou déplacer selon la
  règle retenue en §12).
- Survie : `survie::{put, flow_step, spill, drop_block, throw, drops_step,
  drops_pickup, drops_pickup_distants, furnaces_step, hurt, blesser_joueur,
  renaitre_joueur, respawn, safe_light, in_ink, survive, splash, activate, sleep,
  sleep_step, use_item, spend, wear, mine_speed, grow, random_ticks, orphan_leaves,
  key, sound}` ; `Sfx` comme identifiant logique.
- Créatures : `mobs::{Mob, Shot, St, body, hostile, fwd, yaw_of}` et IA ; `gobe`.
- Véhicules et structures : `nef::{Nef, crafted, load/store, hold, boxes_near,
  activate_heart, nefs_step, helm_keys, spin_nef, dock, nef_aim, nef_light, nef_fx,
  free}` ; `barque::{Barque, cap, siege, proue, corps, surface, barques_step,
  barques_ramer, barque_act, descendre}`.
- Autres règles : `leviathan` (état/IA, sans `LeviReseau` ni géométrie),
  `hameaux::{offres, lampadaires, habitants, cap, hameaux_step, rebatir, habiter,
  think_veilleur, parler, restant, peut_troquer, troquer}`, `meteo::{Meteo, trouble,
  veil, ink, meteo_step}` (sans `apply`/`EV`), `celeste` (état), `phares` (règles),
  `optique::{Optique, Rais, SEUIL, rayon, optique_step, optique_put, portance}`,
  `chant::{Chant, nom, boucle, decoder_melodie, chant_step, sonner, accorder, melodie_*}`,
  `equerre::{PORTEE, refleter, actif, equerre_put, reflets, refleter_pose,
  refleter_casse}`, `truelle::{Truelle, free_cell, tracer, truelle_step, truelle_stop,
  truelle_use}`, `retour::{Geste, geste_neuf, geste_note, annuler}`,
  `carnet::{flag, done, pas_actif, goal, carnet_step, reveal, constantes}`.
- Mesures : `stats::{StatsSim, ResumeSim}`.
- Futur : `Simulation` (ou `Partie`) qui possède `World`, l'état de partie et les
  joueurs, reçoit des entrées neutres et produit des `EvenementSimulation`.

## 9. Types à conserver dans le client (`fanal` / futur `fanal-render`)

`app::{App, Settings, Screen, Session, Photo}`, `input::{Input}`, `touches::{ACTIONS,
Lien, publier, nom, libelles_commandes, traduire, lier, fixe, libelle}`,
`render::{Renderer, Camera, Frame, EV, EInst, UV, Globals, Model, save_png, reduire,
load_png}`, `models`, `textures`, `sculpt`, `font`, `ui::{Atlas, Ui, Col, hex}`,
`audio::{Audio, Mood, Cmd, Bank, SR}`, `inv::{BagUi, hint, bubble}`, `carnet` (pages,
album, `album_preparer`), `carte::Carte`, `chargement::{But, Chargement, Phase}`,
`credits`, `lancement`, `album` (captures), `hameaux::BagUi::troc`, `items` (art/pixel).
Les géométries `*_geo`, `frame`, `camera`, `drop_geo`, `hand`, `part_geo`, `select_geo`,
`pose`, `mesh` (nef), `chant_geo`, `equerre_geo`, `truelle_geo`, `optique_geo`,
`celeste_geo`, `levi_geo`, `barque_geo` iront dans `fanal-render` ou un adaptateur
client qui lit les événements de `fanal-core`.

## 10. Types à conserver dans le serveur

`serveur::{OptionsServeur, usage, analyser_arguments, resoudre_monde, attendre_pret,
boucle, executer, lancer, BilanBoucle}`, `bin/fanal_server.rs`, `session::{SessionHote,
PERIODE_INSTANTANE, Journal}`, `reseau::{RoleJeu, MessageHote, Hote, Invite, EvtHote,
EvtInvite, HoteVu, ip_locale, normaliser_adresse, chercher_hotes, entree_depuis_commandes,
entree_vers_commandes, panneau_depuis_open, panneau_vers_open, assainir_conteneur}`,
`upnp`, `stats::{StatsReseau, ResumeReseau}`. Décision recommandée : créer plus tard une
crate `crates/fanal-server` avec **une bibliothèque** (transport, `Hote`/`Invite`,
`SessionHote`, conversions, boucle serveur) **et un binaire** `fanal-server` ; le client
graphique dépend de cette bibliothèque (jamais l'inverse) pour héberger/rejoindre en
local ; `cargo tree -p fanal-server` ne contient alors ni `wgpu`, ni `winit`, ni `cpal`.
Justification : `SessionHote` et `Hote` sont partagés par le client et le serveur
(`src/app.rs`, `src/serveur.rs`) ; les mettre dans le binaire seul forcerait à les
dupliquer ou à faire dépendre le serveur du client. Un simple binaire dans le paquet
`fanal` ne suffit pas : c'est la situation actuelle qui compile `wgpu`/`winit`/`cpal`.

## 11. Types à conserver dans `fanal-protocol`

Déjà présents : constantes (`VERSION_PROTOCOLE = 2`, `MAX_JOUEURS`, `PORT_DEFAUT`),
blocs réseau (`BlocReseau`), objets (`Stack`), sons (`Snd`, `Sfx`, `Furnace` ?),
conteneurs (`ConteneurReseau`), entités (`MobReseau`, `DropReseau`, `DardReseau`,
`LeviReseau`, `NefReseau`, `BarqueReseau`), entrées (`EntreeJoueur`, `EntreeUdp`),
panneaux (`PanneauReseau`), états (`EtatJoueur`, `EtatLocalInvite`, `EtatReseau`),
instantanés (`classer_instantane`, `instantane_plus_recent`, `InstantaneIgnore`),
messages (`MessageInvite`, `NefS`), trames (`trame`, `extraire_trame`). À ne pas y
mettre : `Meta` (format de sauvegarde), `RoleJeu`, `MessageHote` (il transporte
`Meta`), les conversions et le transport. `MessageHote` peut rester dans la
bibliothèque serveur ; le déplacer dans `fanal-protocol` exigerait que le protocole
dépende du format de sauvegarde, ce qui est refusé ici.

## 12. API envisagée (non imposée)

Deux étapes, pas un renommage :

1. **Avant création** : extraire de petits modules neutres sans changer les chemins
   (`pub use` conservés) : module d'état (`Meta`, `OptionsMonde`, `Open`, `RoleJeu`),
   puis adaptateur d'état réseau hors de `Game`.
2. **`fanal-core`** : exposer une API minimale, sans champs publics :
   - `pub struct Simulation` (ou `Partie`) : monde `World`, état `Meta`-like, joueurs,
     générateur, horloge ; méthodes `Simulation::pas(&mut self, pas: &[EntreeJoueurSim],
     dt: f32)`, `Simulation::etat_pour_envoi(...)` ailleurs (adaptateur) ;
   - entrées : `EntreeSimulation` (une par joueur), `CommandeJeu`, libellés fournis par
     le client ;
   - sorties : `Vec<EvenementSimulation>` ;
   - lecture contrôlée : `joueur(i) -> &Joueur`, `meta() -> &Meta`, `monde() -> &World`
     (accesseurs en lecture seule, pas de `pub` de tous les champs) ;
   - aucune dépendance à `Renderer`, `Camera`, `Frame`, `EV`, `EInst`, `Audio`, `Mood`,
     `Ui`, `winit`, `wgpu`, `cpal`, `std::net`, `mpsc` réseau ;
   - `serde` autorisé pour le format de sauvegarde (`Meta`) ; `fanal-protocol` autorisé
     uniquement pour les types de données justifiés (`Stack`, `Sfx`, `Furnace`), jamais
     pour le transport.

## 13. Événements de simulation

Le code possède déjà des files neutres :

- `Game.sfx: Vec<(Sfx, Option<DVec3>, f32)>` rempli par `Game::sound` et vidé par
  `App::sounds` (`src/app.rs` l. 566–580) : son demandé + position + volume ;
- `Game.toast: Vec<(String, f32)>` rempli par `say`/`say_duree`, lu par l'interface ;
- `World.journal: Vec<(i32, i32, i32, State)>` des blocs modifiés (hôte), vidé par
  `SessionHote::tick` en `BlocReseau` ;
- `Player.events: Vec<Ev>` (`Step`, `Jump`, `Land(f32)`, `Splash(f32)`) consommé par
  `survie::survive` ;
- `Game.picked: Vec<(Stack, f32)>` (objets ramassés), `Game.fait: Option<(usize, f32)>`
  (étape du carnet), `Game.quake`, `Game.hop`, `Game.flash`.

Ébauche proposée, à adapter après réduction des cycles :

```rust
pub enum EvenementSimulation {
    BlocModifie { pos: IVec3, etat: u16 },              // ou State
    SonDemande { son: Sfx, position: Option<DVec3>, volume: f32 },
    Message { texte: String, duree: f32 },
    ParticuleDemandee { /* variante neutre, identifiant logique */ },
    ObjetRamasses { joueur: usize, pile: Stack },
    EtapeCarnet { etape: usize },
    JoueurTouche { cible: usize, degats: f32 },
    // à compléter selon les besoins réels
}
```

Règles : la simulation ne crée pas de `EV`/`EInst` et n'appelle ni `audio` ni `ui` ;
elle émet l'événement ; le client décide de la position, du son, de la particule et du
texte (les libellés de touches viennent déjà de `LibellesCommandes`). Ne pas modifier
tous les événements dans ce lot : la liste ci-dessus est conceptuelle.

## 14. Risques

| Risque | Effet | Réduction |
|---|---|---|
| Changement du format `monde.json` / régions | sauvegardes incompatibles | ne pas toucher aux types sérialisés (`Meta`, `Drop`, `Beast`, `Celeste`, `OptionsMonde`…) ; tests références P3.1-C3/C4 à chaque lot |
| Ordre des tirages aléatoires (`Rng`, `rng.f()`, `hash3`) | génération, butin, créatures différents | garder `Rng` et l'ordre des appels ; tests d'empreintes ; ne pas déplacer `noise`/`gen` hors de `fanal-world` |
| Protocole v2 (`VERSION_PROTOCOLE`, JSON) | clients incompatibles | ne pas modifier `fanal-protocol` ; tests `protocole` + `fanal-protocol` à chaque lot |
| Élargissement de visibilité | API incontrôlée | accesseurs nommés et en lecture seule uniquement ; pas de `pub` massif |
| Découpage de `Game` | erreurs d'emprunt (`&mut self` multiples), changements subtils | petits lots, tests de caractérisation avant déplacement, réexports temporaires |
| Dépendances de types de rendu dans la simulation (`EV`, `EInst`, `Camera`, `Frame`) | `fanal-core` entraînerait `wgpu` | déplacer les producteurs de géométrie vers un adaptateur client avant de créer `fanal-core` |
| `Mood` dans `audio` | `fanal-core` entraînerait `cpal` via `mobs` | déplacer `Mood` dans un type neutre |
| Performance | régression ou faux gain | mesurer 3 runs, même graine/rayon/commande ; ne rien attribuer sans preuve |
| Outils `robot` et tests | compilation cassée sans `robot` | vérifier les deux profils (`--features robot` et sans) à chaque lot |
| `fanal-server` | reste lié à `wgpu`/`winit`/`cpal` jusqu'à P3.1-F | ne pas déclarer le problème résolu avant `cargo tree -p fanal-server` sans ces caisses |

## 15. Tests nécessaires avant extraction

| Test à créer | Ce qu'il garantit | Où | Avant extraction ? | Refactoring préalable ? |
|---|---|---|---|---|
| Déplacement d'un joueur par entrée neutre | `Player::step` + `Game::update` inchangés | `src/game.rs` (existe : `entree_neutre_deplacement_saut_et_actions`) | déjà fait | non |
| `EntreeSimulation::tenue`/`case_valide` | impulsions effacées, case bornée | `src/entree_simulation.rs` (5 tests existants) | déjà fait | non |
| Application d'une commande (`act` : clic milieu, allumer, lâcher) | `act` garde ses règles | `src/game.rs` (nouveau test, sur `partie_sur_plateforme`) | oui | non |
| Pose d'un bloc (`placement` + `place` via entrée `droite_pressee`) | position, état, consommation, refus si entité | `src/game.rs` ou `tests/caracterisation_core.rs` | oui | non |
| Destruction d'un bloc (`break_block`, minage via `gauche`) | butin, outils, blocs dépendants, eau | idem | oui | non |
| Inventaire (`items::{give, room, count, fits, craft, take, sort, drops}`) | règles d'objets et de recettes | `src/items.rs` (aucun test dédié aujourd'hui) | oui | non |
| Butin (`butin::loot`) | tirages déterministes | `tests/monde_p31c4.rs` (14 tirages épinglés) | déjà fait | non |
| Survie (`survive`, `hurt`, `use_item`, `flow_step`) | faim, dégâts, eau, fourneaux | `src/survie.rs` (aucun test dédié aujourd'hui) | oui | non |
| État des créatures (`mobs_step`, `steer`, `strike`) | déplacement/IA/dommages | `src/mobs.rs` (2 tests existants à compléter) | oui | non |
| Production d'instantanés (`etat_reseau`) | champs et tailles stables | `src/game.rs` (`instantane_synchronise_tout_le_monde`) + `bench` | déjà partiel | non |
| Application d'un instantané (`appliquer_etat`, `appliquer_etat_local`) | état invité et validation | `src/game.rs` (2 tests existants) | déjà partiel | non |
| Sauvegarde et rechargement | format et octets | `tests/sauvegarde_p31c3.rs`, `p31c4.rs` + références | déjà fait | non |
| Simulation sans entrée client | hôte sans `inp` et serveur | `src/game.rs` (`hote_sans_entree_locale…`), `src/session.rs` | déjà fait | non |
| Simulation à plusieurs joueurs | entrées distantes, PVP, renaissance | `src/game.rs` (2 tests) + `tests/serveur_dedie.rs` | déjà partiel | non |
| `env::sky`/`ink` | valeurs du cycle jour/nuit | `src/env.rs` (`ciel_et_maree_deterministes`, ajouté P3.1-E1) | déjà fait | non |
| `StatsSim` | compteurs de pas/tick | `src/stats.rs` (4 tests) | déjà fait | non |

## 16. Découpage en lots

- **P3.1-E1 (ce lot)** : audit P3.1-E0/E1, `Sky` déplacé de `render` vers `env` + test
  de caractérisation, documentation (`STABILISATION-P31D.md`,
  `PREPARATION-FANAL-CORE.md`), benchmarks avant/après. Aucune crate créée.
- **P3.1-E2 — état neutre et tests de caractérisation (fait)** : module
  `src/etat_partie.rs` créé avec `Meta` (+ `Default`), `OptionsMonde`, `Beast`, `Drop`,
  `Open`, `RoleJeu`, l'alias `Celeste` et `COOK` (réexportés par
  `game`/`survie`/`reseau`/`celeste`) ; 12 tests ajoutés (pose, casse, inventaire,
  artisanat, survie, créatures, raycast/AABB, JSON `Meta`/`Bienvenue`) ; `reseau.rs`
  n'importe plus `game` ni `survie` : cycle `game ↔ reseau` supprimé au niveau des
  modules, l'arête `game → reseau` reste. `game ↔ joueur` subsiste (`joueur.rs` importe
  encore `Meta` via `game`). 200 tests actifs, 5 ignorés. Détail :
  `docs/P31-E2-ETAT-NEUTRE.md`.
- **P3.1-E3 — effets et géométrie hors simulation** : déplacer les fonctions `*_geo`,
  `camera`, `frame`, `part_geo`, `select_geo`, `drop_geo`, `hand`, `pose`, `mesh` (nef)
  dans un module/adaptateur client (réexports temporaires) ; remplacer `Mood` de
  `audio` par un type neutre ; convertir `sfx`/`toast`/`particules` en événements
  neutres. Objectif : plus aucun module de simulation n'importe `render`, `audio`, `ui`.
- **P3.1-E4 — création de `crates/fanal-core`** : y déplacer les modules purs
  (`entree_simulation`, `env`, `player`, `joueur`, `items` règles, `butin`, `survie`,
  `mobs`, `player`, etc.) et l'état de simulation, avec réexports dans `fanal` ;
  première API `Simulation`/`EvenementSimulation` ; validations complètes.
- **P3.1-F (hors de ce lot)** : `fanal-render`/client et `fanal-server` sans
  `wgpu`/`winit`/`cpal` ; `cargo tree -p fanal-server` sans caisses graphiques.

## 17. Ordre recommandé d'extraction

1. `Sky` (fait, P3.1-E1) ; puis les types neutres sans `Game` : `EntreeSimulation`,
   `env`, `items` (règles), `butin`, `player`, `stats::StatsSim`.
2. Module d'état `Meta`/`OptionsMonde`/`Open`/`RoleJeu` (E2), pour couper
   `game ↔ reseau` et `game ↔ joueur`.
3. Effets et géométrie hors simulation (E3), y compris `audio::Mood` neutre.
4. `survie`, `joueur`, puis `mobs`/`nef`/`barque`/etc. avec `Game` → `Simulation`
   (E4).
5. Adaptateurs réseau (`etat_reseau`, `appliquer_etat`, `blocs_modifies`) dans la
   future bibliothèque serveur ; `fanal-server` ; `fanal-render` (P3.1-F).

## 18. Conditions pour créer réellement `fanal-core`

- `Game` (ou son successeur) n'importe plus aucun type de `render`, `audio`, `ui`,
  `input`, `touches`, `carnet` (interface) ni `reseau` (transport) ;
- `Meta`/`Open`/`RoleJeu` vivent dans un module neutre et `reseau.rs` ne cite plus
  `crate::game` ;
- les fonctions `*_geo`, `camera`, `frame` sont hors des modules de simulation ;
- `mobs` ne dépend plus de `audio::Mood` ;
- `cargo tree -p fanal-core --locked` ne contient ni `wgpu`, ni `winit`, ni `cpal`, ni
  `fanal`, ni dépendance de transport ;
- les tests de caractérisation de §15 sont verts avant tout déplacement ;
- les références de sauvegarde P3.1-C3/C4, les empreintes de génération/maillage et les
  tests protocole/serveur restent verts ;
- aucune modification de `VERSION_PROTOCOLE`, des identifiants, des algorithmes de
  génération ni des formats de sommets.

## 19. Critères d'acceptation par lot

Critères communs à E2, E3, E4 : `cargo fmt --all -- --check` ; `cargo check
--workspace --locked --all-targets` et `--features robot` ; `cargo clippy --workspace
--locked --all-targets -- -D warnings` et `--features robot` ; `cargo test --workspace
--locked` vert ; tests ciblés (monde, sauvegardes C3/C4, protocole, serveur, launcher) ;
références de sauvegarde relues sur copie à l'identique ; `cargo tree` de la crate
concernée sans dépendance interdite ; aucune suppression de test ; aucun `unwrap()`
nouveau non justifié ; un seul objectif par lot ; comportement et tirages inchangés.

- **P3.1-E2** : `reseau.rs` n'importe plus `crate::game` ni `crate::survie` (ou
  seulement via le module d'état neutre) ; tests de pose/casse/inventaire/survie/créatures
  ajoutés et verts ; aucun changement de sérialisation (`monde.json` identique) ;
  aucun `pub` massif.
- **P3.1-E3** : aucun module destiné à `fanal-core` n'importe `render`/`audio`/`ui` ;
  les scénarios robot et les tests graphiques headless restent verts ; taille des
  instantanés inchangée ; aucun changement de shader/texture.
- **P3.1-E4** : `crates/fanal-core` compile seule et ses tests passent ; `cargo tree -p
  fanal-core` sans `wgpu`/`winit`/`cpal`/`fanal` ; `fanal` réexporte les anciens
  chemins ; 188+ tests verts ; sauvegardes/génération/maillage/protocole inchangés ;
  benchmarks comparables documentés.

## 20. Blocages restants

- Cycles `impl Game` dispersés dans 19 fichiers (§6, cycles 1–13) : bloquants pour une
  extraction directe de `Game` dans `fanal-core`.
- `game ↔ reseau` par `Meta`, `Open`, `RoleJeu` et les conversions : bloquant pour une
  crate sans transport.
- Types de rendu (`EV`, `EInst`, `Camera`, `Frame`, `Renderer`) importés par `game` et
  par 15 modules de simulation : bloquant pour retirer `wgpu` de `fanal-core`.
- `audio::Mood` dans `mobs` : bloquant pour retirer `cpal`.
- `carnet`, `hameaux`, `inv`, `album` mêlent règles et interface : bloquant pour une
  frontière propre (à découper en E2/E3).
- `fanal-server` reste une cible du paquet `fanal` : `wgpu`/`winit`/`cpal` compilés et
  liés (P3.1-F).
- Tests absents : `items`, `survie`, `player` (sweep/raycast), `inv`, une partie de
  `mobs`/`nef` ; à créer avant déplacement.
- Validation impossible ici : rendu réel (pas de GPU/affichage), Windows, réseau
  multi-machines, UPnP réel, CI GitHub Actions.

---

## Annexe A — modification réalisée en P3.1-E1

Objectif unique : retirer une dépendance réelle de la simulation vers le rendu
(`env → render`) sans changer le comportement.

| Fichier | Changement |
|---|---|
| `src/env.rs` | ajout du type `Sky` (12 champs, `#[derive(Clone, Copy)]`, copié sans changement) ; `use crate::render::Sky` supprimé ; module de doc mis à jour ; test `ciel_et_maree_deterministes` ajouté (valeurs `sky(0)`, `sky(DAY*0.5)`, `sky(DAY*8)`, `ink(0)`, `ink(0.85*DAY)`, `tod`, `day`, `moon` figées) |
| `src/render.rs` | définition de `Sky` remplacée par `pub use crate::env::Sky;` (le chemin `fanal::render::Sky` reste valable, `meteo.rs` inchangé) |

- Le type `Sky` n'a pas changé (mêmes champs, mêmes dérivés). Aucun shader, aucune
  texture, aucun format, aucun algorithme, aucune constante ne change.
- `env.rs` n'importe plus `render` ; dépendances de `env` : `crate::noise::{lerp,
  smooth}` (`fanal-world`) et `glam::Vec3`.
- Réversible en déplaçant le type dans l'autre sens et en retirant le test.
- Validation : 76 tests `fanal` (dont 1 nouveau), 188 tests workspace actifs, 5 ignorés,
  0 échec ; `fmt`, `check`, `clippy` std et `robot` : code 0.

## Annexe B — benchmarks avant / après P3.1-E1

Conditions : même VM Linux partagée, même profil `release`, même graine (`fanal` pour
`bench_monde`, `p31c3` pour le serveur), même rayon, même durée, mêmes commandes ;
3 exécutions avant et 3 après ; médianes. La modification ne touche qu'un type déplacé
entre deux modules (même code machine attendu) : aucun gain ni régression n'est
attribué aux écarts.

### B.1 `tests/bench_monde.rs` (release, 3 exécutions)

| Mesure (médiane) | Avant | Après |
|---|---:|---:|
| Génération colonne, P50 | 2 881,11 µs | 2 942,82 µs |
| Génération colonne, P95 / P99 / max | 5 863,57 / 11 773,59 / 11 773,59 µs | 6 670,36 / 12 170,66 / 12 170,66 µs |
| Maillage section (0,0), P50 | 1 127,36 µs | 1 081,24 µs |
| Maillage section (0,0), P95 / P99 / max | 1 388,41 / 1 415,83 / 1 415,83 µs | 1 288,96 / 1 396,66 / 1 396,66 µs |
| Compteurs (970 quads, 485 cut, 0 phase, 2 240 detail, 3 328 fluff, 1 240 water) | identiques aux 3 runs | identiques aux 3 runs |
| Sommets quads / detail / indices partagés | 5 820 / 6 808 / 8 730 | identiques |
| Chargement monde rayon 2 | 90,54 ms | 115,89 ms |
| `get` 1 000 blocs, P50 / P95 / P99 / max | 5,88 / 5,96 / 14,87 / 24,93 µs | 8,03 / 8,18 / 15,30 / 23,68 µs |
| `set` 1 024 blocs, P50 / P95 / P99 / max | 0,10 / 0,14 / 0,18 / 7,21 µs | 0,11 / 0,15 / 0,20 / 7,25 µs |
| Différentiel après 1 024 écritures | 1 024 entrées / 8 192 o | 1 024 entrées / 8 192 o |
| Retour à l'état initial | 0 entrée, 0,09 ms | 0 entrée, 0,10 ms |
| Sauvegarde monde, P50 / P99 / max | 5,43 / 8,36 / 8,36 ms | 4,85 / 8,33 / 8,33 ms |
| Rechargement monde, P50 / max | 146,63 / 156,39 ms | 157,45 / 171,19 ms |
| RSS | 34,7 Mio | 31,5 Mio |

### B.2 Serveur dédié (3 créations + 3 rechargements, `p31c3`, rayon 4, 10 s, 0 invité)

| Médiane | Création avant | Création après | Rechargement avant | Rechargement après |
|---|---:|---:|---:|---:|
| Chargement du monde | 166 ms | 179 ms | 173 ms | 192 ms |
| Démarrage complet | 170 ms | 187 ms | 173 ms | 193 ms |
| Ticks / TPS | 1 199 / 119,9 | 1 199 / 119,9 | 1 199 / 119,9 | 1 199 / 119,9 |
| Tick d'hôte moyen / P50 / P95 / P99 / max | 42,7 / 34 / 74 / 174 / 2 274 µs | 43,1 / 32 / 85 / 175 / 2 359 µs | 52,1 / 41 / 83 / 363 / 2 452 µs | 44,4 / 34 / 79 / 169 / 2 347 µs |
| Sauvegarde seule | 4,7 ms | 4,6 ms | 3,0 ms | 2,8 ms |
| Sauvegarde et arrêt | 64,9 ms | 64,8 ms | 63,2 ms | 63,0 ms |
| CPU processus | 1,37 s | 1,48 s | 1,48 s | 1,39 s |
| RSS max | 67,9 Mio | 68,5 Mio | 66,9 Mio | 68,4 Mio |

Tous les codes de sortie sont 0 ; 0 rattrapage abandonné ; compteurs graphiques/audio/
fenêtre : 0/0/0 ; 0 joueur connecté.

### B.3 `fanal --bench` (release robot, 1 exécution avant, 1 après)

Tailles identiques : instantané synthétique représentatif 4 joueurs 31 356 octets
(somme des composants 31 086, joueur seul 1 100) ; banc F : 90 instantanés,
2 822 040 octets UDP, 2 822 866 octets TCP+UDP, 91 messages, 0 repli ; `monde.json`
3 099 octets. Banc E (1 joueur, 1 500 ticks) : P50 0,007 → 0,005 ms, P95 0,013 → 0,015,
P99 0,026 → 0,036, max 0,175 → 2,549 ms ; 4 joueurs : P50 0,008 → 0,009 ms. Banc F :
sérialisation hôte moyenne 96,6 → 127,0 µs, désérialisation invitée 182,1 → 238,5 µs.
Écarts dans le bruit de la VM, aucune attribution.

### B.4 Tailles des binaires et dépendances compilées

| Binaire | Avant | Après | Écart |
|---|---:|---:|---:|
| `target/release/fanal` (std) | 14 398 712 o | 14 398 776 o | +64 o |
| `target/release/fanal-server` (std) | 3 268 528 o | 3 268 552 o | +24 o |
| `target/release/fanal` (robot) | 15 151 456 o | 15 151 240 o | −216 o |
| `target/release/fanal-server` (robot) | 3 301 776 o | 3 301 696 o | −80 o |

`Cargo.toml` et `Cargo.lock` n'ont pas été modifiés par P3.1-E1 ; l'arbre de
`fanal-world` est inchangé (`cargo tree -p fanal-world --locked`, code 0).

### B.5 Valeurs aberrantes

- `bench_monde` avant, run 2 : `get` max 2 047,14 µs (contre 15–25 µs ailleurs) et
  génération P95 11 465,55 µs ; run 2 après : génération P99 13 748,52 µs.
- `set` max : 12,86 µs (avant, run 3), 10,19 µs (après, run 2).
- Aucune sauvegarde mesurée au-delà de 100 ms dans ce lot (maximum : sauvegarde serveur
  17,2 ms avant, 6,2 ms après ; « sauvegarde et arrêt » 77,5 ms avant, 66,4 ms après ;
  `bench_monde` sauvegarde 10,28 ms max). Pour mémoire, P3.1-D avait relevé un run à
  128,7 ms sur une VM chargée ; ce n'est pas reproduit ici et n'est pas attribué.
- Les démarrages de création/rechargement sont ~13 à 20 ms plus lents après dans ces
  runs ; aucun lien causal n'est démontré (code de production identique en dehors du
  déplacement de type).

## Annexe C — fichiers et tests de P3.1-E1

- Créés : `docs/STABILISATION-P31D.md`, `docs/PREPARATION-FANAL-CORE.md`.
- Modifiés : `src/env.rs` (+ type `Sky`, test), `src/render.rs` (réexport de `Sky`),
  `docs/ARCHITECTURE.md` (note confirmée sur `env`/`Sky`, voir le rapport de session).
- Tests ajoutés : 1 (`env::tests::ciel_et_maree_deterministes`) ; aucun test supprimé
  ni affaibli ; 188 tests actifs, 5 ignorés.
