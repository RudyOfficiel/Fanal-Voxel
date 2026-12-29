# P3.1-E4 — Dépendances simulation/rendu et extraction de la géométrie météo

Date : 29 décembre 2026. Dépôt : `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD
`e17bd301c97c06fb5cddd37db1a49856f8892913`.

Ce document est l'audit P3.1-E4-A et le compte rendu de P3.1-E4-B. **Aucune crate
`fanal-core` n'a été créée, aucun commit, aucun push, aucun `git add`, aucune
suppression de fichier.** Les modifications P3.1-E3-C3 non commitées sont conservées.

Méthode : lecture ciblée des modules, recherches `rg` sur les symboles et les
imports, inventaire des fonctions et effets de bord, graphe d'imports de production
(`/tmp/p31e4-0cee/graphe.py`, résultat `/tmp/p31e4-0cee/graphe.log`), tests de
caractérisation exécutés avant et après déplacement. Les affirmations ci-dessous
sont issues du code lu et des commandes rejouées ; les limites sont explicitées au
§ 12.

## 1. État initial

- Branche : `freebuff/0ceeca78f8d957b64a5c1200` ; HEAD complet :
  `e17bd301c97c06fb5cddd37db1a49856f8892913`.
- `git status --short --branch` initial : `M docs/ARCHITECTURE.md`,
  `M src/audio.rs`, `M src/meteo.rs`, `M src/tools.rs`,
  `?? docs/P31-E3-C3-DEPENDANCES-NEUTRES.md`. Index vide.
- `git diff --stat` initial : 4 fichiers, 318 insertions, 7 suppressions ;
  `git diff --check` : code 0.
- Les modifications P3.1-E3-C3 sont bien présentes : import explicite des huit
  constantes `mobs` dans `audio.rs`, réexport `audio::Mood`, `meteo.rs` important
  `Sky` depuis `env` et ses deux tests de caractérisation, `tools.rs` utilisant
  `ambiance_simulation::Mood` et `audio::render`, documentation C3 non suivie.
- Workspace : paquet `fanal` 1.6.0 + `launcher`, `crates/fanal-protocol`,
  `crates/fanal-world` ; 214 tests actifs, 0 échec, 5 ignorés à la fin de C3.
- Environnement : Linux sans `DISPLAY`, sans `WAYLAND_DISPLAY`, sans `/dev/snd`.
  Cargo nécessite `source /tmp/cargo-env.sh` (cargo/rustc 1.101.0, ALSA locale).

## 2. Cartographie des modules

| Module | Rôle lu dans le code | Références directes au rendu/client | Références au réseau | Effets de bord principaux |
|---|---|---|---|---|
| `game.rs` | état de partie, joueurs, actions, boucle, sauvegarde, réseau, `frame`/`camera`, particules, géométries internes | `render::{Camera,EInst,Frame,Renderer,EV}`, `models`, `EInst` | `reseau::*`, `entree_simulation`, `evenements_simulation` | mut, RNG, monde, fichiers (sauvegarde), particules, file d'événements sonores, `Renderer` dans `frame` |
| `meteo.rs` | état `Meteo`, `trouble`, `veil`, `apply(&mut Sky)`, `ink`, `wx`, `meteo_step`, `strike_bolt`, cache `top`, `drip`, `bolt()` | **aucun import `render`/`models` après E4** (seulement `env`, `Game`) | aucun | `meteo_step` modifie ciel/cache/RNG/particules/sons ; `strike_bolt` RNG, flash, éclair, dégâts, particules ; `drip` RNG + particules ; requêtes `ink`/`wx`/`top_at` sans mutation |
| `meteo_geo.rs` (nouveau) | `Game::meteo_geo` : pluie, neige, éclair | `render::EV`, `models::{LUM,FLAT}`, `Game`, `meteo::N/bolt()` | aucun | **aucun** : méthode `&self`, écrit uniquement dans `out` |
| `mobs.rs` | constantes, `Mob`, IA et physiologie, tirs, sons/particules, `mood`, `mob_geo`, `raies`, `pose` | `render::EInst`, `models::LUM` (constante seulement), `sculpt` (rigs via `mob_geo`) | `MobReseau` (conversion) | IA/simulation : RNG, monde, joueur, créatures, particules, événements sonores ; `mood` lit seulement ; `mob_geo`/`raies` lisent seulement |
| `render.rs` | `Renderer` wgpu, pipelines/arènes, `Frame`, `Camera`, `EV`, `EInst`, `UV`, réexport `Sky`, captures | tout le rendu ; `wgpu`, `pollster`, `png` | aucun | GPU, allocations, fichiers PNG lors des captures ; `draw` lit `Frame` |
| `env.rs` | `DAY`, `tod`, `day`, `moon`, `sky`, `ink`, `Sky` | aucun | aucun | aucun (fonctions pures) |
| `models.rs` | `EV`/`FLAT`/`LUM`, `to_ev`, `block`, `cuboid`, `extrude`, `icon`, `iso` | `render::EV`, `textures::texel` (dans `icon`) | aucun | aucun : constructions et rastérisation logicielle locales |
| `nef.rs` | `Nef`, `mesh`, avatars/`gardien_geo`/`joueurs_geo`/`avatar_geo`, `nef_geo`, simulation (`nefs_step`, `helm_keys`, `dock`, `nef_fx`) | `render::{EInst,Renderer,EV}`, `models`, `mesh` | `NefS` (réexport protocole), `RoleJeu` | simulation : RNG, sons, particules, déplacement ; `nef_geo` mute `nefs[i].dirty/model` et le renderer |
| `truelle.rs`, `equerre.rs`, `celeste.rs`, `chant.rs`, `optique.rs`, `phares.rs`, `leviathan.rs`, `barque.rs`, `gobe.rs` | simulation propre au module (`*_step`, actions, `Game` étendu) + géométrie `*_geo` | `render::EV` pour `truelle/equerre/celeste/chant/optique` ; `render::EInst` pour `phares/leviathan/barque` ; `models`, `sculpt` | conversions réseau pour `barque/leviathan` ; aucun pour les autres | simulation : monde, RNG, sons, particules, `meta` ; `*_geo` majoritairement `&self` sans mutation (sauf `nef_geo`, `game::frame`) |
| `ambiance_simulation.rs` | `Mood` (14 `f32`) | aucun (mots `audio/render/cpal/wgpu/winit` seulement dans le commentaire de module) | aucun | aucun |
| `evenements_simulation.rs` | `EvenementSon`, `EvenementSimulation`, `son`, `comme_son` | aucun | `fanal_protocol::Sfx` uniquement | aucun |
| `etat_partie.rs` | `Meta`, `OptionsMonde`, `Beast`, `Drop`, `Open`, `RoleJeu`, `Celeste`, `COOK` | aucun (références `crate::game/survie/reseau` seulement dans les tests de réexport) | types `fanal_protocol::{Furnace,NefS,Stack}` | aucun hors sérialisation ; `Default` lit `env::DAY` |
| `entree_simulation.rs` | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` | aucun | aucun | aucun |

Modules serveur/client complémentaires lus par recherche : `reseau.rs` (transport,
adaptation, 15 tests ; aucune dépendance vers `game` ni `survie` depuis E2),
`session.rs` (orchestration hôte), `serveur.rs` (binaire headless, importe `audio`,
`render`, `lancement` pour les compteurs et la compilation mais n'initialise rien),
`app.rs`/`ui.rs`/`inv.rs`/`input.rs`/`winit`, `audio.rs` (`cpal`).

## 3. Inventaire et classification

Catégories utilisées, sans ambiguïté :

- **A — simulation** : règles et état de jeu ; peut muter le monde, le joueur, les
  créatures ou le RNG, les effets de bord sont alors listés.
- **B — géométrie pure** : construit des données `EV`/`EInst`/`Mat4` ou des maillages
  à partir d'un instantané lu ; **ne mute ni monde, ni joueur, ni créature, ni RNG,
  ni compteur global, ni cache**, et n'utilise pas le GPU.
- **C — présentation cliente** : caméra, interface, effets visuels, mise à jour
  des particules, préparation de données pour le renderer, calculs de ciel/éclairage
  sans état de jeu.
- **D — adaptateur graphique** : dépend de `Renderer`, `Frame`, `Camera`, de
  ressources GPU ou de leurs conventions (`item_models`, `rigs`, `Model`).
- **E — mixte** : plusieurs responsabilités dans la même fonction, en particulier
  mutation de l'état de jeu/créatures/RNG/cache pendant une production visuelle ou
  une étape de simulation.

Une fonction qui mute le RNG partagé, le monde, le joueur, les créatures ou un
compteur n'est jamais classée B. Les fonctions d'IA ou de physique sont A même
si elles sont déterministes ; leurs éventuelles émissions de particules/sons sont
signalées.

### 3.1 `game.rs`

| Module | Fonction | Catégorie | Dépendances | Effets de bord | Destination proposée | Risque |
|---|---|---|---|---|---|---|
| game | `avance_temps`, `JOUR_COURT` | A | aucune | aucun | `fanal-core` | faible |
| game | `slug`, `journaliser*`, `list_worlds*` | A/composition | `std::fs`, `Meta` | fichiers, journal | adaptateur sauvegarde/serveur | faible |
| game | `Game::create*`, `open`, `save` | A/composition | `World`, `Store`, `Meta`, `joueur`, `stats` | crée/écrit monde et `monde.json` | `fanal-core` (sauvegarde séparée) | moyen |
| game | `held`, `glow`, `expo_but`, `joueur_vise`, `placement` | A | monde, joueur | aucun | `fanal-core` | faible |
| game | `say`, `say_duree` | C | `toast` | pousse des toasts (UI) | événement neutre → client | faible |
| game | `update`, `update_interne`, `act`, `break_block`, `place` | A | `survie`, `mobs`, `nef`, `meteo`, réseau, `evenements` | état complet, RNG, monde, événements | `fanal-core` (après split `Game`) | élevé |
| game | `update_hote*`, `pas_distant`, `update_invite`, `appliquer_*`, `recevoir_bloc`, `etat_reseau`, `blocs_modifies*` | A + adaptation réseau | `reseau`, `EntreeJoueur`, `EtatReseau` | état joueurs/monde/réseau | adaptateur serveur/client autour du core | élevé |
| game | `part_facteur`, `cap_particules` | C | réglage `particules` | aucun (lus aussi par la simulation pour doser les particules) | client (configuration) ; à passer en paramètre du core | faible |
| game | `plafonner_particules` | C | `parts` | tronque `parts` | client | faible |
| game | `chips` | E | RNG, `blocks`, `spark`/`parts`, `shade_at`, `world.gen` | consomme RNG, ajoute des particules | spawn neutre côté core → rendu client | moyen |
| game | `shade_at` | B | `world.light`, `env::sky` | aucun | utilitaire lumière neutre | faible |
| game | `feuilles` | E | RNG, `world`, `chips`, `parts`, `sky.rain` | consomme RNG, ajoute/modifie particules | spawn neutre côté core → client | moyen |
| game | `particles` | C | `parts`, `world`, `clock` | met à jour `parts` (visuel) | client | faible |
| game | `part_geo`, `select_geo` | B | `parts`/`aim`/`breaking`, `models`, `EV` | aucun | `fanal-render`/géométrie cliente | faible |
| game | `camera` | C | `pl`, `oeil`, `raycast`, `nefs`, `helm` | aucun | client / `fanal-render` | faible |
| game | `frame(&mut self, r: &mut Renderer, …)` | E (D + orchestration) | `Renderer`, `Camera`, `Frame`, `EV`, `EInst`, `models`, toutes les `*_geo`, `sky.apply` | vide `world.unloaded/meshes/new_tints/far`, mute `r`, `lamps`, `world.far`, ajoute `say` sur incident, construit `Frame` | adaptateur client `fanal-render` | moyen à élevé |
| game | `drop_geo` | D | `Renderer::item_models`, `self.inst`, `EInst` | aucun | `fanal-render` | faible |
| game | `hand` | D | `Renderer::{rigs,item_models}`, `Camera`, `EInst` | aucun | `fanal-render` | faible |
| game | `held_key` | C | `held`, `shape` | aucun | client (`fanal-render`) | faible |
| game | `inst` | B | `world.light`, `EInst` | aucun | préparation d'instances client (EV/EInst neutres à extraire) | faible |
| game | `spark` | E | `parts`, `Particle`, `models::{LUM,FLAT}` | ajoute une particule et plafonne `parts` (sans RNG propre) | événement de particule neutre → client | moyen |

### 3.2 `meteo.rs` et `meteo_geo.rs`

| Module | Fonction | Catégorie | Dépendances | Effets de bord | Destination proposée | Risque |
|---|---|---|---|---|---|---|
| meteo | `trouble(seed, time)` | A | `hash3`, `unit`, `smooth`, `lerp`, `DAY` | aucun | `fanal-core` (règles météo) | faible |
| meteo | `Meteo::veil` | A | `Meteo` | aucun | `fanal-core` | faible |
| meteo | `Meteo::apply(&self, &mut Sky)` | C (calcul déterministe de ciel) | `Sky` (`env`), `glam::Vec3` | aucune mutation de `Game` ; modifie uniquement le `Sky` passé | présentation/cœur neutre, avec `Sky` | faible |
| meteo | `Meteo::bolt(&self)` (nouveau, `pub(crate)`) | A | `Meteo` | aucun (lecture du champ privé pour `meteo_geo`) | accesseur interne temporaire | faible |
| meteo | `Game::ink` | A | `env::ink`, `meta`, `sky`, `phares` | aucun | `fanal-core` | faible |
| meteo | `Game::wx` | C | `sky` | aucun | préparation de `Frame` (client) ; donnée pure | faible |
| meteo | `Game::meteo_step` | A | `trouble`/`force`, `world.gen`, `pl.pos`, `mobs`/`survie::Sfx`, `strike_bolt`, `scan_tops`, `drip` | modifie `sky` (pluie/neige/orage/mouillé/couverture/flash/éclair/tonnerre), consomme RNG via `strike_bolt`/`drip`, pousse sons et particules | règles météo dans `fanal-core` ; effets visuels/sonores via événements neutres | moyen |
| meteo | `Game::strike_bolt` | E | RNG, `world`, `gen`, `mobs::hostile`, `survie::Sfx`, `spark` | RNG, `sky.bolt/flash/thunder`, met `hp=0` aux hostiles proches, ~30 particules, son | séparer règle foudre (core) et particules/son (événements) | moyen |
| meteo | `Game::scan_tops` | E | `world.sky_light/get`, `sky.top/row` | remplit un cache `Vec<(i32,i32,i32)>` ; cache utilisé par `drip` et `meteo_geo` | cache à sortir de `Meteo` ou fournisseur neutre | moyen |
| meteo | `Game::top_at` | A | `sky.top` | aucun | `fanal-core` (cache météo) | faible |
| meteo | `Game::drip` | E | RNG, `top_at`, `world`, `env::sky`, `spark` | consomme RNG, pousse des particules | événement de particule neutre → client | moyen |
| meteo_geo | `Game::meteo_geo` | B | `env::sky`, `top_at`, `clock`, `sky`, `N`, `H`, `models::{LUM,FLAT}`, `hash3/unit`, `EV` | **aucun** ; écrit seulement dans `out` (vérifié par tests) | géométrie cliente / futur `fanal-render` | faible |

Détail de `meteo_geo` : pluie `2800 * rain` itérations avec seuil strict
`rain > 0.02`, couronnes `15.0`/`N-4.0`, deux triangles par quad
`[v0,v1,v2,v0,v2,v3]`, `n=[0,127,0,0]`, `uv=[0,0]`, `tex=LUM` ; neige
`2200 * snow`, seuil strict `snow > 0.02` ; éclair 16 segments + 3 rameaux de
4 quads (condition `i % 5 == 3`) = 28 quads = 168 sommets ; largeur modulée par
`life` (`on = 0.35` si `(life*24) as i32 % 3 == 1`, sinon `1.0`) ; aucune
génération si `eye_water`, ni pluie/neige sous `H` sans cache (`top_at` rend
alors `H`). C'est ce comportement que figent les 5 tests ajoutés.

### 3.3 `mobs.rs` (préparation E4-C, aucun refactor)

| Module | Fonction | Catégorie | Dépendances | Effets de bord | Destination proposée | Risque |
|---|---|---|---|---|---|---|
| mobs | `body`, `hostile`, `fwd`, `yaw_of`, `wrap`, `flat`, `ray_box`, `hostile_ground`, `flat_opaque`, `nuit_du_monde` | A | `blocks`, `glam` | aucun | `fanal-core` | faible |
| mobs | `Mob::{new,aabb,set,face,turn}`, `steer`, `sees`, `prey` | A | `Mob`, `World`, `Aabb` | état `Mob` | `fanal-core` | faible |
| mobs | `mobs_step`, `walk_phys`, `fly_phys`, `think_*`, `shots_step`, `break_block_quiet`, `ink_puff`, `dust`, `mob_aim`, `strike`, `dart_mob`, `slay`, `pet`, `threat_near`, `night_over`, `floor_at`, `top`, `count`, `spawn`, `spawn_some`, `carapier_possible`, `parade` | A | `Game` (monde, joueur, RNG, `spark`, `sound`), `gobe`, `items`, `player` | déplacent/muent créatures, monde, joueur, RNG, projectiles ; poussent particules et événements sonores | `fanal-core` (après séparation `Game`/particules) | moyen à élevé |
| mobs | `vers_reseau`, `depuis_reseau` | A/adaptation | `MobReseau`, `Mob` | conversion | adaptateur réseau ou core | faible |
| mobs | `Game::mood` | A (requête pure) | monde, `mobs`, `env::sky`, `ink`, `glam` | aucun ; retourne `Mood` neutre | `fanal-core` (`Mood` déjà neutre) | faible |
| mobs | `meduse_lamps` | C | `mobs`, caméra | aucun | client / préparation `Frame` | faible |
| mobs | `mob_geo` | B | `mobs` (interpolation `prev/p`, `mob_acc/STEP`, `yaw/size/hurt/dead/st/...`), `rigs`, `pose`/`gobe::pose`, `self.inst`, `EInst`, `raies` | aucun ; pousse `(rig, EInst)` | géométrie cliente (`fanal-render`), après `pose` et `EInst` neutres | moyen (couplage fort à `Game`/`rigs`) |
| mobs | `raies` | B | `meta.seed`, `time`, `clock`, `inst`, `rigs`, `EInst` | aucun ; pousse des instances | client / `fanal-render` | moyen |
| mobs | `pose` (l. 1741) | B | `Mob`, `Mat4`, `gobe::pose` | aucun | utilitaire géométrie cliente | faible |
| mobs | `Mood` via `ambiance_simulation` | A (type neutre) | aucun import | aucun | `fanal-core` | faible |

Pourquoi ne pas déplacer `mob_geo` maintenant : elle dépend de `Game` (champs
`mob_acc`, `clock`, `mobs`, `shots`), de `self.inst` (qui lit `world.light` et
construit `EInst`), des `rigs` fournis par `Renderer`, de `pose`/`gobe::pose` et
de `EInst`. Aucune petite fonction de créature n'est à la fois autonome et
utilisée ailleurs sans ce graphe ; `pose` seule est pure mais reste dépendante de
`Mob` et de `gobe::pose` et n'a pas de consommateur hors `mob_geo`. Elle est donc
laissée inchangée, avec l'ordre d'extraction proposé au § 10.

### 3.4 `nef.rs`, géométries associées et modules neutres

| Module | Fonction | Catégorie | Dépendances | Effets de bord | Destination proposée | Risque |
|---|---|---|---|---|---|---|
| nef | `Nef::{new,measure,load,store,hold,boxes_near,activate_heart,free}`, `nefs_step`, `rustle`, `nef_boxes`, `helm_keys`, `spin_nef`, `dock`, `nef_aim`, `nef_lamps`, `nef_light`, `nef_fx` | A (certaines C pour lamps/light) | `Game`, `Joueur`, `items`, `survie::Sfx`, RNG/monde | état nefs, joueurs, monde, RNG, sons/particules | `fanal-core` + événements | moyen |
| nef | `Nef::mesh` | B | `map`, `mesh::build_small`, `models::to_ev`, `EV` | aucun | géométrie cliente / `fanal-render` | faible |
| nef | `Game::gardien_geo`, `joueurs_geo`, `avatar_geo` | B | `Joueur`, `rigs`, `clock`, `self.inst`, `EInst` | aucun ; pousse des instances (retourne matrice main pour objet tenu) | client / `fanal-render` | moyen |
| nef | `Game::nef_geo(&mut self, r: &mut Renderer, …)` | E | `Renderer::{set_model,add_model,nef_models}`, `Nef::mesh`, `EV`, `EInst` | mute `nefs[i].dirty/model`, ajoute/réemploie des modèles dans `r.nef_models`, pousse instances | séparer `Nef::mesh` (B) et adaptateur modèles (D) | moyen |
| truelle | `truelle_geo` | B | `truelle.plan/n`, `clock`, `models::cuboid`, `EV`, `LUM` | aucun | géométrie cliente | faible |
| equerre | `equerre_geo` | B | `meta.equerres`, `held`, `plan`, `aim`, `placement`, `reflets`, `tient`, `models`, `EV`, `place` (lecture) | aucun | géométrie cliente | faible |
| celeste | `celeste_geo` | B | `celestes()` (filtre sur `meta.celestes`/`time`), `clock`, `models`, `EV` | aucun | géométrie cliente | faible |
| chant | `chant_geo` | B | `chant.boucles`, `optique.rais`, `chant.temps`, `models`, `EV` | aucun | géométrie cliente | faible |
| optique | `optique_geo`, `troncon` | B | `optique.rais`, `clock`, `hash3/unit`, `models`, `EV` | aucun | géométrie cliente | faible |
| phares | `phare_geo` | B | `near_ph`, `world.loaded`, `self.inst`, `rigs`, `EInst` | aucun | géométrie cliente | faible |
| leviathan | `levi_geo`, `dart_geo` | B | `levi`/`darts`, `self.inst`, `rigs`, `EInst` | aucun | géométrie cliente | faible |
| barque | `barque_geo` | B | `barques`, `alpha`, `entites_pct`, `self.inst`, `rigs`, `EInst` | aucun | géométrie cliente | faible |
| models | `normal`, `n8`, `tri`, `to_ev`, `block`, `cuboid`, `extrude`, `iso` | B | `blocks`, `mesh`, `render::EV`, `glam` | aucun | géométrie cliente / `fanal-render` (EV neutre à extraire) | faible à moyen |
| models | `icon` | C | `EV`, `textures::texel`, `glam` | aucun (rastérisation et allocations locales) | client / `fanal-render` | moyen |
| render | `Renderer::{new,new_interne,draw,upload,unload,upload_tint,upload_far,add_model,set_model,trim_far,prendre_incidents,capture}`, `save_png`, `load_png`, `reduire` | D | `wgpu`, `pollster`, `png`, `Frame`, `Camera`, `EV`, `EInst`, `Sky` (réexport) | GPU, allocations, fichiers PNG | `fanal-render` (client uniquement) | élevé (hors périmètre) |
| env | `tod`, `day`, `moon`, `sky`, `ink`, `key` | A | `fanal_world::noise`, `glam` | aucun | `fanal-core` | faible |
| ambiance_simulation | `Mood` | A (donnée neutre) | aucun | aucun | `fanal-core` | faible |
| evenements_simulation | `EvenementSon`, `EvenementSimulation::{son,comme_son}` | A (événement neutre) | `fanal_protocol::Sfx`, `glam::DVec3` | aucun | `fanal-core` | faible |
| etat_partie | `Meta`, `OptionsMonde`, `Beast`, `Drop`, `Open`, `RoleJeu`, `Celeste`, `COOK` | A (état neutre) | `env`, `fanal_protocol`, `glam`, `rustc-hash`, `serde` | sérialisation seule | `fanal-core` | moyen (format de sauvegarde) |
| entree_simulation | `EntreeSimulation::{tenue,case_valide}`, `CommandeJeu`, `LibellesCommandes` | A (entrée neutre) | aucun | aucun | `fanal-core` | faible |

## 4. Analyse particulière : météo, `EV`, `EInst`, `Sky`, `Sfx`, `Frame`, `Camera`

### 4.1 Météo : simulation, présentation, déplacement

1. **Simulation** : `Meteo` (état), `trouble`, `veil`, `meteo_step`, `strike_bolt`,
   `scan_tops`, `top_at`, `drip`, `ink`, et les règles de foudre/dégâts. Ils lisent
   ou muent le monde, le joueur, les créatures, le RNG et les événements.
2. **Présentation** : `Meteo::apply` (transformation déterministe de `Sky`),
   `wx`, `meteo_geo` (sommets `EV`), et la consommation de `Sfx::Thunder` par
   l'adaptateur audio. `meteo_geo` ne mute rien : c'est le seul bloc météo déplacé.
3. **Déplaçable sans changement comportemental** : `meteo_geo` et ses tests, à
   condition de laisser `Meteo::bolt` accessible en `pub(crate)` et `N` en
   `pub(crate)`. Les appels `self.meteo_geo(cp, &mut parts)` dans `game.rs:1537`
   restent identiques. Aucune formule, aucun seuil, aucune couleur, aucun ordre de
   sommets n'a changé (tests avant/après identiques).
4. **`EV`** : `#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable, Default, Debug)]`
   avec `p:[f32;3]`, `n:[i8;4]`, `uv:[f32;2]`, `col:[u8;4]`, `tex:u32`. Aucun type
   `wgpu`, `winit`, `cpal`, aucune ressource GPU dans sa définition ; `render.rs`
   l'utilise seulement comme format de sommets (`size_of::<EV>()`, attributs de
   pipeline). C'est un **type de données neutre par le contenu**, mais il vit
   encore dans `render.rs` et douze modules l'importent (`game`, `render`, `models`,
   `sculpt`, `celeste`, `chant`, `equerre`, `truelle`, `meteo_geo`, `optique`, `nef`,
   `app`). **Cas 1 retenu** : pas de type intermédiaire ni de conversion ; le type
   reste en place pour ce lot.
5. **`EInst`** : `#[repr(C)] Pod`, `m:[[f32;4];3]`, `light:[f32;4]`, `tint:[f32;4]`,
   aucune ressource GPU dans le type ; utilisé par `render`, `game`, `nef`, `mobs`,
   `leviathan`, `phares`, `barque` et construit par `Game::inst` (qui lit
   `world.light`). Même conclusion que `EV` à court terme : données neutres de
   contenu, couplage de localisation et de convention d'instance. Aucun type
   intermédiaire n'est créé maintenant ; `EInst` et `inst` restent hors du
   déplacement météo.
6. **`Sky` et `Sfx`** : `Sky` vit déjà dans `env.rs` (simulation du cycle
   jour/nuit) et `render` le réexporte ; `meteo::apply` ne dépend donc plus que
   d'un type neutre. `Sfx` vient de `fanal-protocol` et `EvenementSon` de
   `evenements_simulation` ; la météo ne dépend plus d'`audio`. `Frame` et `Camera`
   restent dans `render.rs` : `Frame` est un agrégat de présentation (caméra, ciel,
   `EV`, `EInst`, UI) et `Camera` est une convention de rendu ; aucun des deux n'est
   utilisé par `meteo_geo`.
7. **Faut-il différer l'extraction ?** Non pour `meteo_geo` : c'est un ensemble
   autonome de construction de sommets, testable sans GPU, sans mutation, et le
   déplacement est mécanique. Oui pour extraire `Meteo` dans `fanal-core` :
   `meteo.rs` porte encore `impl Game` (monde, RNG, particules, sons) et `Meteo`
   contient le cache `top` et l'éclair, donc l'indépendance de crate n'est pas
   atteinte. Aucun cycle n'est supprimé par ce seul déplacement (voir § 8).

### 4.2 Synthèse « cas 1 / 2 / 3 »

- **Cas 1** pour `EV` (type de données neutre, réutilisation propre sans conversion) :
  `meteo_geo` est déplacé dans `src/meteo_geo.rs` et importe toujours `render::EV`.
- **Cas 2** inutile : pas de type intermédiaire, pas de conversion, pas de
  duplication de `EV`.
- **Cas 3** non retenu : `meteo_geo` ne modifie ni monde, ni RNG, ni créature ;
  les fonctions réellement mixtes (`meteo_step`, `strike_bolt`, `scan_tops`, `drip`)
  restent dans `meteo.rs` et sont documentées avec leur plan de séparation.

## 5. Tests de caractérisation avant/après

Cinq tests ajoutés **avant** le déplacement, exécutés sur le code d'origine puis
déplacés avec `meteo_geo` dans `meteo_geo::tests` (mêmes assertions) :

| Test | Comportement figé |
|---|---|
| `meteo_geo_ciel_degage_et_seuils` | ciel dégagé = 0 sommet ; `eye_water` masque pluie/neige ; seuils stricts `0.02` éliminé / `0.021` produit ; caméra sous `H` sans cache = 0 (top par défaut `H`) |
| `meteo_geo_pluie_caracterisation` | pluie pleine = **16 794** sommets = 2 799 quads (une goutte éliminée par `d < 0.7`), ordre des triangles `q[0]==q[3]`, `q[2]==q[4]`, attributs `n=[0,127,0,0]`, `uv=[0,0]`, `col=[127,145,166,0]`, `tex=LUM`, deux premiers sommets à 1e-3 près, déterminisme et absence de mutation de l'état |
| `meteo_geo_neige_caracterisation` | neige pleine = **13 200** sommets = 2 200 quads, couleur `[177,177,177,0]`, positions de référence (1e-3), déterminisme, `eye_water` = 0 |
| `meteo_geo_orage_et_flash` | orage : même nombre de quads, inclinaison différente (position de référence), flash : couleur `[183,209,239,0]` sans changer les positions ; flash seul sans pluie/neige/éclair = 0 |
| `meteo_geo_eclair_caracterisation` | `strike_bolt` sur graine 7 : `flash=1`, 30 particules ; 168 sommets = 28 quads ; 96 sommets blancs (16 segments) + 72 sommets `[216,229,255,0]` (3 rameaux × 4 quads) ; positions de référence (1e-3) ; deux appels identiques ; même graine ⇒ même sortie ; après `meteo_step(0.05)`, largeur changée et 168 sommets conservés |

Résultats :

- **Avant extraction** (code d'origine + tests ajoutés, sans modification de
  production) : `cargo test --locked --lib meteo::tests -- --nocapture` → **7
  passés, 0 échec, 0 ignoré** ; log `/tmp/p31e4-0cee/avant-meteo-tests.log`
  (copié depuis `/tmp/p31c3-0cee/avant-meteo-tests.log`). Les 5 tests de géométrie
  étaient alors dans `meteo::tests` avec les 2 tests E3-C3.
- **Après extraction** : `cargo test --locked --lib meteo -- --nocapture` → **7
  passés** (`meteo::tests` 2, `meteo_geo::tests` 5) ; logs
  `/tmp/p31e4-0cee/apres-meteo-tests-fmt.log`.
- **Après extraction, ciblés** : `meteo::tests` 2/2, `meteo_geo::tests` 5/5,
  `evenement` 5/5, `mood` 3/3, `protocole` 6/6, `monde_p31c4` 11/11,
  `serveur_dedie` 4/4.
- Les tests figent le comportement public de `meteo_geo` (nombre de sommets,
  ordre, attributs, positions à tolérance `1e-3`, couleurs entières, invariants
  d'état) sans figer les allocations internes ni la structure de `Vec`.

## 6. Modifications exactes réalisées

1. **`src/meteo_geo.rs` (nouveau)** : module de géométrie météo ; imports
   `env`, `game::Game`, `gen::H`, `meteo::N`, `models::{self,LUM}`, `noise::{hash3,unit}`,
   `render::EV`, `glam::{DVec3,Vec3}` ; `impl Game { pub fn meteo_geo(&self, cam: DVec3, out: &mut Vec<EV>) }`
   repris **à l'identique** (formules, ordre, seuils, couleurs, constantes),
   seul `y.bolt` devient `y.bolt()` ; tests déplacés dans
   `meteo_geo::tests`.
2. **`src/meteo.rs`** : retrait des imports `crate::models::{self,LUM}` et
   `crate::render::EV` ; `const N` devient `pub(crate) const N` ; ajout de
   `Meteo::bolt(&self) -> Option<(DVec3,u32,f32)>` en `pub(crate)` ; retrait de
   `meteo_geo` et des 5 tests/helpers de géométrie (déplacés). Les modifications
   E3-C3 (`use crate::env::{self,Sky,DAY}`, `trouble_caracterisation`,
   `meteo_apply_caracterisation`) restent intactes.
3. **`src/lib.rs`** : ajout de `pub mod meteo_geo;`.
4. **`docs/P31-E4-DEPENDANCES-SIMULATION-RENDU.md` (nouveau)** : ce document.
5. **`docs/ARCHITECTURE.md`** : entrée concise E4 ajoutée ; historique C3 non
   réécrit.

Aucune dépendance Cargo ajoutée, aucun fichier supprimé, aucun réexport public
supprimé. `Game::meteo_geo` reste une méthode inhérente (`fanal::Game::meteo_geo`
inchangé) ; aucun réexport de compatibilité n'est nécessaire pour la méthode.
`render::Sky`, `audio::Mood`, `game::{Meta,OptionsMonde,Beast}`,
`survie::{Drop,Open,COOK,Sfx,Furnace}`, `reseau::RoleJeu`, `celeste::Celeste`,
`nef::NefS`, `items::Stack` sont conservés tels quels.

## 7. Dépendances avant/après

### 7.1 Arêtes directes de production (`crate::…`)

| Module | Avant E4 | Après E4 |
|---|---|---|
| `meteo` | `blocks`, `env`, `game`, `gen`, `mobs`, `models`, `noise`, `render`, `survie` | `blocks`, `env`, `game`, `gen`, `mobs`, `noise`, `survie` |
| `meteo_geo` | n'existe pas | `env`, `game`, `gen`, `meteo`, `models`, `noise`, `render` |
| `game` | `…`, `render::{Camera,EInst,Frame,Renderer,EV}`, `models`, `meteo`, `sculpt`, `reseau`, `stats`, … | inchangé (les appels `*_geo` restent ; `self.meteo_geo` est un appel de méthode, pas un `use`) |
| `render` | `blocks`, `env`, `gen`, `mesh`, `textures`, `world` | inchangé |
| `mobs` | `ambiance_simulation`, `blocks`, `entree_simulation`, `env`, `game`, `gen`, `gobe`, `items`, `models`, `noise`, `player`, `render`, `reseau`, `sculpt`, `survie` | inchangé |
| `env` | `noise` | inchangé |

**Nature exacte du changement** : suppression de deux imports concrets de
`meteo.rs` (`models`, `render::EV`) et déplacement de ces imports dans le nouveau
module `meteo_geo.rs` ; **déplacement simple de code**, pas suppression de
dépendance fonctionnelle. `meteo` bénéficie d'une **réduction de sa surface
d'import direct** ; l'arête de dépendance vers le rendu existe toujours au niveau
de `meteo_geo → render` et `game → render`. Aucune crate n'est indépendante.

### 7.2 Portée des symboles sensibles (lecture + `rg`)

- `EV` : 12 modules consommateurs (liste § 4.1), type `#[repr(C)]` Pod sans type
  GPU ; utilisé comme format de sommets par `render.rs`.
- `EInst` : 7 modules (`render`, `game`, `nef`, `mobs`, `leviathan`, `phares`,
  `barque`), même statut de données ; construit par `Game::inst` et consommé par
  `Renderer::draw`.
- `Frame` : `game` (construction), `render` (consommation), `app`/`serveur`
  (références de comptage/typage), aucun dans `meteo`/`meteo_geo`.
- `Camera` : `render.rs` (définition) et `game.rs` (`camera`, `hand`), aucun dans
  `meteo`/`meteo_geo`.
- `Sky` : `env.rs` (définition + test), `render.rs` (réexport et champ `Frame`),
  `meteo.rs` (`apply`), aucun import `render` dans `meteo` après E4.
- `Renderer` : `app`, `render`, `tools`, `lancement`, `game`, `serveur`, `tests`,
  `nef`, `session`, `lib`, `carnet`, `bench` ; `nef_geo` est la seule `*_geo` qui
  le prend en paramètre mutable ; `drop_geo`/`hand` le lisent.
- `wgpu`/`winit`/`cpal` : `wgpu` est utilisé dans `render.rs` (et des références
  de compilation/outils), `winit` dans le client (`input`, `lancement`, `app`,
  `carnet`, `inv`, `touches`, `outils`), `cpal` dans `audio.rs`. `fanal-server`
  compile toujours le paquet `fanal` et lie ces modules, mais les compteurs
  d'initialisation sont à zéro à l'exécution (voir § 11).

## 8. Analyse des cycles

### 8.1 Méthode

Le script `/tmp/p31e4-0cee/graphe.py` lit les 53 fichiers `src/*.rs`, retire les
blocs `#[cfg(test)] mod … { … }` et les commentaires, puis trace les arêtes
`module → cible` pour chaque référence `crate::<module>` (modules `src` et
modules réexportés de `fanal-world`). **Limite** : il ne compte pas les appels de
méthodes inhérentes (`Game::frame` appelle `self.meteo_geo`, etc.) ni les macros.
Pour l'« avant E4 », le fichier `meteo_geo.rs` est replié dans `meteo` (état
exact avant sa création). Résultat brut : `/tmp/p31e4-0cee/graphe.log`.

### 8.2 Résultat

| Mesure (imports `crate::` de production) | Avant E4 | Après E4 |
|---|---|---|
| Modules | 52 | 53 |
| Arêtes directes | 368 | 373 |
| SCC (composantes fortement connexes) | 30 | 31 |
| Grande SCC | **22** modules | **22** modules (mêmes membres) |
| Cycles à deux nœuds | 15 | 15 (mêmes paires) |

Grande SCC (identique avant/après, imports seuls) : `album`, `app`, `audio`,
`barque`, `carnet`, `carte`, `chant`, `chargement`, `equerre`, `game`, `gobe`,
`inv`, `joueur`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `retour`,
`session`, `survie`, `truelle`.

- `meteo` était et reste dans cette grande SCC : `game → meteo` et `meteo → game`
  subsistent (`meteo` porte toujours `impl Game`).
- `meteo_geo` est un **nouveau nœud sans arête entrante d'import** (il est appelé
  par `game.rs` comme méthode). Si l'on ajoute l'arête d'appel sémantique
  `game → meteo_geo`, `meteo_geo` rejoint la grande SCC (`meteo_geo → game` par
  `impl Game` et `meteo_geo → meteo`) ; `meteo` y reste via `game ↔ meteo`. Aucun
  chemin ne disparaît.
- `render` n'est pas dans la grande SCC : il dépend de `env`, `blocks`, `gen`,
  `mesh`, `textures`, `world` (et nul ne remonte vers `game`/`audio` depuis lui).
  `render` est une dépendance aval de `game`, `meteo_geo`, `models`, etc.
- `meteo → render` était direct avant E4 ; directs après : `meteo_geo → render`.
  La **joignabilité** `meteo → render` reste vraie via `meteo → game → render`
  (et `meteo → game → meteo_geo → render`). De même `meteo → models` reste
  joignable via `game`.
- Cycles à deux nœuds inchangés : `game ↔ meteo`, `game ↔ mobs`, `game ↔ survie`,
  `game ↔ nef`, `game ↔ gobe`, `game ↔ joueur`, `game ↔ optique`, `game ↔
  leviathan`, `game ↔ barque`, `carnet ↔ game`, `carnet ↔ chant`, `app ↔
  chargement`, `app ↔ inv`, `tests ↔ tools`, `gobe ↔ mobs`.

### 8.3 Distinctions demandées

| Notion | Ce lot |
|---|---|
| suppression d'un import générique | Non : `meteo.rs` n'avait plus `use crate::render::*` depuis E3-C3 ; E4 retire deux imports nommés (`models`, `render::EV`) et les déplace. |
| réduction de la surface d'import | **Oui** pour `meteo.rs` : 2 imports de moins (surface `render`/`models` retirée). |
| suppression d'une arête de dépendance | **Partielle** : `meteo → render` et `meteo → models` directs supprimés ; `meteo_geo → render` et `meteo_geo → models` créés ; la dépendance fonctionnelle persiste. |
| suppression effective d'un cycle | **Non** : aucun cycle supprimé ; grande SCC inchangée (et `meteo_geo` s'y ajoute si on compte l'appel de méthode). |
| déplacement simple de code | **Oui** : `meteo_geo` et ses tests, code de production inchangé hormis `bolt()`/`N` visibles en `pub(crate)`. |
| indépendance réelle d'une crate | **Non** : aucune crate créée ; `meteo_geo` dépend encore de `Game`, `render::EV`, `models` ; `meteo` dépend encore de `Game`/`mobs`/`survie`. |

### 8.4 Ordre de découpage réaliste

Pour casser réellement la grande SCC, il faut retirer les arêtes de retour, pas
seulement déplacer des fichiers :

1. déplacer les types de données de rendu (`EV`, `EInst`, `UV`, `Camera`, `Sky`
   déjà fait) hors de `render.rs` dans un module de données neutres, avec
   réexports dans `render` ; `models`, `sculpt`, `meteo_geo` et les `*_geo`
   cessent alors de dépendre du module graphique ;
2. sortir de `Game` les champs et méthodes de présentation/particules
   (`parts`, `expo`, `open_s`, `lamps`, `near_lamps`, `toast`, `frame`, `camera`,
   `hand`, `*_geo`) ou les faire passer par un adaptateur ; `game` ne doit plus
   importer `render` ni `models` ;
3. séparer les modules `impl Game` en noyau d'état (`Game`/`Joueur`/monde) et
   adaptateurs de règles (`survie`, `mobs`, `nef`, `meteo`, …) ;
4. sortir `audio` du graphe simulation (`game → audio` existe via `serveur`/
   `audio::render` et `app` ; `mobs → audio` par les tables de sons) ;
5. seulement ensuite créer `fanal-core` et vérifier que `fanal-server` ne dépend
   plus des caisses graphiques à la compilation (pas seulement à l'exécution).

## 9. Préparation de `fanal-core`

Classement : **I** = extractible immédiatement (dépendances neutres seulement) ;
**M** = après adaptation mineure (dépendance `fanal-world`/`fanal-protocol` ou
réexport à organiser) ; **S** = après séparation simulation/rendu (ou découpage
de `Game`) ; **F** = à conserver temporairement dans `fanal`.

| Module candidat | Imports / dépendances internes | Dépendances externes | Réf. client / rendu | Réf. réseau | Effets de bord | Tests | Visibilité | Extractibilité | Ordre | Blocages |
|---|---|---|---|---|---|---|---|---|---|---|
| `ambiance_simulation` | aucun | aucune | aucune (commentaire seulement) | aucune | aucun | 2 | `Mood` public, 14 champs publics | **I** | 1 | aucun |
| `evenements_simulation` | `fanal_protocol::Sfx` | `fanal-protocol`, `glam` | aucune | type `Sfx` neutre | aucun | 2 | `EvenementSon`, `EvenementSimulation` publics | **I** (avec ces 2 deps) | 1 | aucune |
| `entree_simulation` | aucun | aucune | aucune | aucune | aucun | 5 | `EntreeSimulation`, `CommandeJeu`, `LibellesCommandes` publics | **I** | 1 | aucun |
| `env` | `fanal_world::noise::{lerp,smooth}` | `fanal-world`, `glam` | aucune ; `Sky` réexporté par `render` | aucune | aucun | 1 | `DAY`, `Sky`, `sky`, `ink`, `tod`, `day`, `moon` publics | **M** | 2 | dépend de `fanal-world` ; garder `render::Sky` |
| `items` | `blocks::Tool` ; réexport `fanal_protocol::Stack` | `fanal-world`, `fanal-protocol` | aucune ; `art`/`pixel` sont des données de dessin sans import client | aucune | aucun ( règles pures ; `drops` prend un RNG en paramètre ) | 2 | constantes et fonctions publiques ; `Stack` réexporté | **M** | 2 | dépend de `blocks` ; conserver `Stack` |
| `butin` | `blocks`, `items`, `noise::{hash3,Rng}` | `fanal-world` | aucune | aucune | RNG local seulement | 0 | `loot` public | **M** (après `items`) | 3 | dépend de `items` |
| `player` | `blocks`, `world::World` | `fanal-world`, `glam` | aucune | aucune | physique sur `Player`/`World` fournis | 2 | `Player`, `Aabb`, `Wish`, `Ev`, `Hit`, constantes publiques | **M** | 2 | dépend de `fanal-world` ; `World` mutable |
| `etat_partie` | `env` ; `fanal_protocol::{Furnace,NefS,Stack}` | `fanal-protocol`, `glam`, `rustc-hash`, `serde` | aucune (tests de réexport seulement) | types protocole | sérialisation | 3 | `Meta` + `Default`, `OptionsMonde`, `Beast`, `Drop`, `Open`, `RoleJeu`, `Celeste`, `COOK` publics | **M** (après `env`) | 2 | format sauvegarde ; réexports `game/survie/reseau/celeste` |
| `stats` | `fanal_protocol::InstantaneIgnore` | `fanal-protocol` | aucune | `StatsReseau` (compteurs réseau) | horloge `Instant`, atomics | 4 | `StatsReseau`, `StatsSim` et résumés publics | **M** (scinder `StatsSim` / `StatsReseau`) | 3 | ne pas déplacer les compteurs réseau dans le cœur sans adaptateur |
| `meteo` | `blocks`, `env`, `game::Game`, `gen`, `mobs::hostile`, `noise`, `survie::Sfx` | `fanal-world`, `glam` | aucune (depuis E4) | aucune | `meteo_step`/`strike_bolt`/`scan_tops`/`drip` : état, RNG, cache, sons, particules via `Game` | 2 (+5 dans `meteo_geo`) | `Meteo`, `trouble`, `veil`, `apply`, `ink`, `wx`, `meteo_step`, `strike_bolt`, `top_at`, `bolt` (crate) | **S** | 5 | `impl Game`, `Game::spark`, `mobs::hostile`, `survie::Sfx`, cache `top` |
| `meteo_geo` | `env`, `game`, `gen`, `meteo::N`, `models`, `noise`, `render::EV` | `fanal-world`, `glam` | `render::EV`, `models` | aucune | aucun | 5 | `Game::meteo_geo` public (méthode) ; tests | **F** / géométrie cliente | 6 | `EV` encore dans `render` ; dépend de `Game` |
| `survie` | `blocks`, `env`, `evenements_simulation`, `game::*`, `items`, `player` ; réexports protocole/état | `fanal-world`, `fanal-protocol`, `glam` | aucune | aucune | mut monde/joueurs/objets, RNG, événements neutres | 0 | `Game` methods, `sound`, `put`, `flow_step`, `hurt`, etc. ; `Drop/Open/COOK/Sfx/Furnace` | **S** | 5 | `impl Game`, `game::*`, monde, joueur, sauvegarde |
| `joueur` | `blocks`, `game::{Game,Meta}`, `items`, `player`, `survie::Open` ; champs `truelle::Truelle`, `optique::Optique`, `chant::Chant`, `retour::Geste` | `fanal-world`, `fanal-protocol`, `glam` | aucune | aucune | état joueur ; méthodes `Game` + `Deref/DerefMut` | 0 | `Joueur` public, champs publics | **S** | 5 | dépend de `Game` et des types d'outils ; `Deref Game` |
| `gobe` | `game`, `items`, `mobs`, `player`, `survie::Sfx` | `fanal-world`, `glam` | aucune (pas d'import `render`) | aucune | IA, monde, sons ; `pose`/`gobe_lamps` pour le rendu | 0 | `GOBE`, `portee`, `pose`, `Game` methods | **S** | 5 | `impl Game`, `pose` mélangée à l'IA |
| `retour` | `blocks`, `game`, `items`, `survie::Sfx` | `fanal-world`, `glam` | aucune | aucune | annule des gestes (monde, inventaire) | 0 | `Geste`, `geste_neuf`, `geste_note`, `annuler` | **S** | 5 | `impl Game`, dépend de `items`/blocs |
| `hameaux` | `game`, `inv::BagUi`, `items`, `mobs`, `noise`, `ruins`, `survie`, `ui::*` | `fanal-world`, `glam` | `inv`/`ui` (interface) | aucune | règles + mutations monde + UI de troc | 0 | `METIERS`, `offres`, `Game` methods, `BagUi::troc` | **S** (règles) | 6 | interface `ui`/`inv` dans le même module |
| `carnet` | `blocks`, `env`, `game`, `gen`, `ruins`, `items`, `input`, `inv`, `ui`, `winit` | `fanal-world`, `winit` | interface + `winit` | aucune | progression + pages UI | 1 | drapeaux/`goal`/`reveal`, `BagUi` | **F** (règles plus tard) | 7 | mélange règles et UI/clavier |
| `reseau` | `fanal_protocol`, `etat_partie`, `entree_simulation`, `stats`, … | `fanal-protocol`, std net | aucune (pas de `game`/`survie` depuis E2) | tout le module | transport, sockets, threads, validation | 15 | nombreux réexports protocole, `Hote`, `Invite`, `MessageHote` | **F** (adaptateur serveur/client) | 7 | transport et DTO `MessageHote` ; pas dans le cœur |
| `session`, `serveur` | `game`, `reseau`, `session`, `entree_simulation` ; `serveur` importe `audio`, `render`, `lancement` | std, `wgpu`/`winit`/`cpal` via le paquet | `serveur` lie le client (compteurs) | réseau | orchestration, boucle, sauvegarde, compteurs | 3 + 5 | `SessionHote`, `OptionsServeur`, `executer` | **F** (serveur séparé après core) | 8 | `fanal-server` dépend encore du paquet `fanal` complet |
| `render`, `audio`, `models`, `sculpt`, `ui`, `app`, `input`, `lancement`, `inv`, `carte`, `chargement`, `credits`, `textures`, `font`, `tools`, `bench`, `tests` | client/rendu/outils | `wgpu`, `winit`, `cpal`, `png`, `pollster`, … | oui | non (sauf `app`/`serveur` via session) | GPU, audio, UI, fichiers | 4+4+… | API client | **F** | 8 | caisses graphiques à extraire plus tard dans `fanal-render`/client |

### 9.1 Ordre recommandé des prochains lots

1. **Neutraliser les types géométriques** : sortir `EV`, `EInst`, `UV` (et
   éventuellement `Camera`) de `render.rs` vers un module de données sans `wgpu`,
   avec réexports dans `render` ; adapter `models`, `sculpt`, `meteo_geo`, `nef`,
   `mobs`, etc. Faire un test de compatibilité des chemins publics. Cela ne crée
   pas encore `fanal-core`.
2. **Sortir la géométrie restante des modules simulateurs** : créer des modules
   de géométrie cliente pour `mobs` (`mob_geo`, `raies`, `pose`), `nef` (`mesh`,
   `gardien/joueurs/avatar_geo` et séparer `nef_geo` en adaptateur `Renderer`),
   et les `*_geo` de `truelle/equerre/celeste/chant/optique/phares/leviathan/
   barque` ; conserver les méthodes `Game` ou des réexports de compatibilité.
   `Game::frame` reste l'adaptateur de composition.
3. **Découper `Game`/`Joueur`** : extraire les champs de présentation et les
   files de particules/événements visuels ; transformer `spark`/`drip`/`chips`/
   `feuilles`/`strike_bolt` en émissions d'événements neutres ou de données de
   particules ; sortir `impl Game` des modules de règles vers des fonctions sur
   un état noyau.
4. **Constituer `fanal-core`** : y déplacer d'abord `entree_simulation`,
   `ambiance_simulation`, `evenements_simulation`, `env`, `player`, `items`,
   `butin`, `etat_partie`, `stats::StatsSim`, puis les règles (`survie`, `mobs`
   hors géométrie, `meteo` hors géométrie/effets, `nef`/`barque`/etc. hors
   géométrie). Déclarer les dépendances `fanal-protocol`, `fanal-world`, `glam`,
   `serde`, `rustc-hash` selon le graphe, sans `wgpu`/`winit`/`cpal`.
5. **Séparer `fanal-render`/client et le serveur** : `fanal-server` ne doit plus
   dépendre que de `fanal-core`/`fanal-protocol`/`fanal-world` ; vérifier le
   graphe Cargo (`cargo tree`) et pas seulement les compteurs à l'exécution.

## 10. Blocages, risques et limites

- **Blocages de périmètre** : `meteo_geo` reste lié à `Game` et à `render::EV` ;
  `meteo.rs` n'est pas extractible seul dans un `fanal-core` autonome
  (`impl Game`, `spark`, `mobs::hostile`, `survie::Sfx`, cache `top`).
  `mobs.rs` et `nef.rs` mélangent IA/simulation et géométrie ; aucun refactor
  massif n'a été fait.
- **Risques** : le type `EV` reste dans `render.rs`, donc `meteo_geo` continue de
  dépendre du module de rendu ; le nouveau `meteo_geo` est un nœud sans import
  entrant mais avec appel `Game::meteo_geo` ; le cache `top` partagé entre
  `drip` et `meteo_geo` est une dette ; `Game::frame` et `nef_geo` mutent encore
  l'état pendant la préparation graphique.
- **Tests** : la tolérance `1e-3` concerne les positions `f32` de référence ;
  les couleurs et attributs sont comparés exactement. Les tests utilisent une
  partie sans disque (`Game::open(None, meta, 0)`) et une caméra au-dessus de
  `H` pour rendre la pluie/neige visible sans charger de colonne ; c'est un
  scénario de caractérisation, pas une validation du rendu réel.
- **Non vérifié** : rendu graphique, pluie/neige/orage à l'écran, audio réel,
  Windows, CI distante, Internet multi-machines, UPnP réel, charge 50/100
  joueurs, FPS. Aucune mesure comparative de performance n'a été faite, aucun
  gain n'est revendiqué.
- **Sauvegardes** : seules les références C3 et C4 testées sont couvertes ; cela
  ne généralise pas à toutes les sauvegardes historiques.

## 11. Validation et compatibilité

Toutes les commandes ci-dessous ont été exécutées depuis le dépôt réel, avec
`source /tmp/cargo-env.sh`. Logs : `/tmp/p31e4-0cee/`.

| Commande | Code | Résultat |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | conforme |
| `cargo check --workspace --locked --all-targets` | 0 | OK |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | OK (après correction des 2 avertissements de test) |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | OK |
| `cargo test --workspace --locked` | 0 | 219 passés, 0 échec, 5 ignorés |
| `cargo test --workspace --locked --features robot` | 0 | 219 passés, 0 échec, 5 ignorés |
| `cargo build --workspace --locked` | 0 | OK |
| `cargo build --workspace --release --locked` | 0 | OK |
| `cargo test --locked --lib meteo::tests` | 0 | 2 passés |
| `cargo test --locked --lib meteo_geo::tests` | 0 | 5 passés |
| `cargo test --locked --lib evenement` | 0 | 5 passés |
| `cargo test --locked --lib mood` | 0 | 3 passés |
| `cargo test --locked --test protocole` | 0 | 6 passés |
| `cargo test --locked --test monde_p31c4` | 0 | 11 passés |
| `cargo test --locked --test serveur_dedie` | 0 | 4 passés |
| `cargo test --locked --lib meteo::tests -- --nocapture` (avant déplacement) | 0 | 7 passés (5 nouveaux + 2 C3) |

Répartition du total actif (sans et avec `robot`) : `fanal` lib **107**
(102 + 5), `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 (+2 ignorés),
`sauvegarde_p31c4` 1 (+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23,
`fanal-protocol` 53, `fanal-world` 13 ; binaires `fanal`, `fanal-server` et
tests de doc 0. Total **219 passés, 0 échec, 5 ignorés** ; les 5 ignorés sont
`bench_monde` (1) et les outils manuels C3/C4 (2 + 2), inchangés.

### Références C3/C4

Originaux hors dépôt inchangés ; copies neuves
`/tmp/p31e4-0cee-c3-copie` et `/tmp/p31e4-0cee-c4-copie` :

- `FANAL_P31C3_REF=/tmp/p31e4-0cee-c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --nocapture` :
  code 0, **1 passé, 0 échec, 2 filtrés**. Empreintes SHA-256 des originaux
  avant/après identiques (`diff` code 0) : `monde.json`
  `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21`,
  `regions/r.0.0.fnl`
  `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7`.
- `FANAL_P31C4_REF=/tmp/p31e4-0cee-c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --nocapture` :
  code 0, **1 passé, 0 échec, 2 filtrés**. Empreintes identiques : `monde.json`
  `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`,
  `regions/r.-1.0.fnl`
  `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c`,
  `regions/r.0.-1.fnl`
  `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925`,
  `regions/r.0.0.fnl`
  `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d`.
- Copies de travail : après la relecture, chacune diffère de l'original
  uniquement par l'ajout de `monde.json.bak` (`diff -rq` code 1 attendu pour ce
  fichier) ; les originaux sont intacts.

### Protocole et compatibilité

`VERSION_PROTOCOLE` reste **2** (`crates/fanal-protocol/src/constantes.rs:14`).
Aucune modification de `crates/`, `Cargo.toml`, `Cargo.lock`, `tests/`,
`src/reseau.rs`, `src/serveur.rs`, `src/session.rs`, `src/game.rs`,
`src/survie.rs` ; les messages réseau, la génération du monde, les recettes,
blocs, créatures, contrôles et équilibrages n'ont pas été touchés.

### Serveur headless

Binaires release : `fanal` 14 399 712 octets, `fanal-server` 3 271 648 octets.

- Création : `FANAL_MONDES=/tmp/p31e4-0cee/mondes target/release/fanal-server
  --monde e4a --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 44911`
  → code 0, log `/tmp/p31e4-0cee/serveur-creation.log`.
- Rechargement : même monde, `--port 44912` → code 0, log
  `/tmp/p31e4-0cee/serveur-rechargement.log`.
- Les deux bilans affichent `Renderer 0 instance(s), 0 moteur(s) · audio 0
  sortie(s) · fenêtre 0 boucle(s)` et `0 colonne(s) maillée(s)`. Le monde est
  sauvegardé (`monde.json`, `monde.json.bak`). `tests/serveur_dedie.rs` : 4 tests
  verts (invité headless en boucle locale uniquement ; pas une validation
  Internet ni une charge).

### Dépendances Cargo restantes

`fanal` déclare toujours `fanal-protocol`, `fanal-world`, `wgpu 24`, `winit 0.30`,
`glam 0.29`, `bytemuck`, `pollster`, `png`, `cpal 0.15`, `serde`, `serde_json`,
`flate2`, `rustc-hash`, sans ajout. `fanal-protocol` reste `serde` +
`serde_json` ; `fanal-world` reste `fanal-protocol`, `bytemuck`, `flate2`,
`glam`, `rustc-hash`. `cargo tree` n'a pas été rejoué pour ce lot ; le graphe
Cargo n'est pas modifié (aucun fichier manifeste modifié).

## 12. État Git final et fichiers

- Branche : `freebuff/0ceeca78f8d957b64a5c1200` ; HEAD inchangé
  `e17bd301c97c06fb5cddd37db1a49856f8892913`.
- Fichiers modifiés : `docs/ARCHITECTURE.md` (entrée E4), `src/lib.rs`
  (`pub mod meteo_geo;`), `src/meteo.rs` (retraits/visibilité/accesseur),
  `src/audio.rs` et `src/tools.rs` (modifications E3-C3 conservées).
- Fichiers ajoutés non suivis : `src/meteo_geo.rs`,
  `docs/P31-E4-DEPENDANCES-SIMULATION-RENDU.md` et
  `docs/P31-E3-C3-DEPENDANCES-NEUTRES.md` (C3, conservé).
- Aucun fichier supprimé ; index vide ; aucun commit, aucun push, aucun `git add`.
- `git diff --check` : code 0.
