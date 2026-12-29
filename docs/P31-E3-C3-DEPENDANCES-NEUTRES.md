# P3.1-E3-C3 — Finalisation des dépendances neutres de simulation

Date : 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD initial et final
`e17bd301c97c06fb5cddd37db1a49856f8892913` (checkpoint architectural
`bd61aa4e6153a5c5185cd04b275554a7591c0254`). Aucun commit, aucun push, aucun
changement de branche, aucune crate créée, aucun fichier supprimé.

## 1. État initial

À l'ouverture du lot (29 décembre 2026) :

- `git status --short --branch` : `## freebuff/0ceeca78f8d957b64a5c1200` seul.
- `git log -5 --oneline` : `e17bd30 docs: record P3.1 checkpoint SHA and validation`,
  `bd61aa4 refactor: isolate protocol and world crates, prepare headless server`,
  puis `182aa75`, `330773b`, `e61f292`.
- `git diff --check` : code 0. `git diff --cached --stat` : vide.
- Référence : **209 tests actifs réussis, 0 échec, 5 ignorés**.

## 2. Audit réel des dépendances avant modification

### 2.1 Imports avant

| Fichier | Import avant | Symbols réellement utilisés |
|---|---|---|
| `src/audio.rs` | `use crate::mobs::*;` (ligne 3) | 8 constantes d'espèces seulement : `MOUTELLE`, `ECHASSIER`, `LAMPYRE`, `ARGENTINE`, `RODEUR`, `SOUFFLEUR`, `CARAPIER`, `VEILLEUR` |
| `src/meteo.rs` | `use crate::render::{Sky, EV};` (ligne 9) | `Sky` (en réalité `env::Sky`, réexporté par `render`) et `EV` (sommets pluie/neige/éclair dans `meteo_geo`) |
| `src/tools.rs` (feature `robot`) | `use crate::audio::*;` (ligne 91, bloc `--sons`) | `Mood` et la fonction `audio::render` uniquement |
| `src/mobs.rs` | aucun import `crate::audio` | `crate::ambiance_simulation::Mood` déjà utilisé directement (lignes 1254 et 1282) |
| `src/ambiance_simulation.rs` | aucun | 14 champs `f32` seulement |

`audio.rs` utilise aussi `crate::blocks::Snd`, `crate::noise::Rng`,
`crate::survie::Sfx` (réexport de `fanal_protocol::Sfx`), `crate::chant::GAMME`
(dans `hauteur`) et `crate::ambiance_simulation::Mood` (réexport public) ; ses
dépendances externes sont `cpal`, `glam`, `rustc-hash` et `std`. Dans
`mobs.rs`, `use crate::render::EInst;` reste la dépendance graphique (animation)
et `Game::mood` construit `Mood` sans appel audio.

Le couplage `audio → mobs` est une dépendance de **données** : les tables de
sons de `bank()` sont indexées par espèce (`m(k, w) = 200 + k * 10 + w`) et
`code(Sfx::Mob(k, w))` ajoute l'offset `+20` pour `k >= 10` (gobe-lueur,
identifiant 10). `audio.rs` n'utilise ni `Mob`, ni `St`, ni `Shot`, ni une
fonction d'IA de `mobs`. `mobs.rs` n'importe ni n'appelle `audio` : l'arête
directe `mobs → audio` n'existe pas.

### 2.2 Tables de sons analysées (`src/audio.rs`)

`bank()` produit **106 entrées** (clé de hachage `u32` → variantes `Vec<Buf>`) :

| Table | Clés | Variantes (ordre conservé) | Paramètres / rôle |
|---|---|---|---|
| Matières (11 `Snd`) | `100+i` pas/posé au sol (`Step`/`Land`), `120+i` minage, `140+i` casse, `160+i` pose | 5, 4, 3, 3 | `mat(Snd) -> (Hz, q, déclin, ton, Hz du ton, grain)` figé par test |
| Bruitages fixes | `1..=13` (`Hurt`, `Eat`, `Pop`, `Splash`, `Door`, `Lamp`, `Craft`, `Swing`, `Hit`, `Tide`, `Sleep`, `Phase`, `Engine`) | 3,3,3,3,2,2,3,3,3,1,1,3,1 | synthèse `thud`/`voice`/`bell`/`make` |
| Grands sons | `14` tonnerre, `15` rugissement, `16` lance-lueur | `14` = 3, `15` = 2, `16` = 3 | synthèse propre, comptées dans les 106 entrées |
| Créatures | `MOUTELLE` 200..202 ; `ECHASSIER` 210..213 ; `LAMPYRE` 221..222 ; `ARGENTINE` 231..232 ; `RODEUR` 250..254 ; `SOUFFLEUR` 260..264 ; `CARAPIER` 270..275 ; `VEILLEUR` 280 | 3,2,1 / 3,1,1,1 / 1,1 / 1,1 / 3,2,1,1,1 / 2,1,1,1,1 / 2,1,1,1,1,3 / 4 | 28 entrées ; `RAIE` (240..) et `MEDUSE` (290..) n'ont aucune table ; `LAMPYRE` n'a pas de `w=0` |
| Gobe-lueur | `320..=323` (`gb(w)`) | 3, 1, 1, 2 | `GOBE = 10`, `code(Sfx::Mob(10, w)) = 320 + w` |
| Carillons | `400..=411` | 1 chacune | 4 timbres × 3 registres, sélection `400 + reg`, `403 + reg`, `406 + reg`, `409 + reg` |
| Ambiances | `300` oiseaux, `301` gouttes | 8, 4 | boucles aléatoires du mélangeur |

Les tables d'accords de musique (`DAY`, `NIGHT`, `CAVE`, chacune 4 accords de
6 sons) sont inchangées ; `Mixer::compose` choisit `CAVE` si `m.cave > 0.5`,
sinon `DAY` si `m.day > 0.45 || m.menu > 0.5`, sinon `NIGHT`. Le volume de
lecture (`play`) et les distances (`pres` 15 pour `Note`, 5,5 sinon, coupure à
48) sont inchangés.

Décision : ces tables restent dans `audio.rs`. Leur seul consommateur est
`audio::bank()`/`code()`/`play()` et elles s'appuient sur les fonctions de
synthèse privées (`Svf`, `Rng`, `thud`, `voice`, `bell`, `make`, `mix`, `norm`).
Créer un module ou une crate pour 8 identifiants `u8` n'apporterait aucun gain
architectural ; les imports explicites suffisent.

### 2.3 Météo et `Mood`

- `meteo.rs` contient `trouble(seed, time)` (perturbation 0..1, première
  journée claire via `smooth(0.80, 0.95, time / DAY)`), `Meteo::veil()`
  (`max(rain, snow * 0.8)`), `Meteo::apply(&mut Sky)` (voile gris, pluie, neige,
  orage, éclair), `Game::ink`, `wx`, `meteo_step`, `strike_bolt`, `scan_tops`,
  `top_at`, `drip`, `meteo_geo`. `strike_bolt` utilise `mobs::hostile` ; aucune
  formule n'est modifiée par ce lot.
- `tools.rs` (feature `robot`) définit quatre scènes `Mood` pour `--sons`
  (`jour` : day, wind, forest, water, volume, music ; `nuit` : day, wind,
  forest, ink, volume, music ; `grotte` : cave, volume, music ; `muet` :
  volume). Ces valeurs ne changent pas ; seul le chemin du type change.
  L'outil `--sons` n'a pas pu être exécuté dans cet environnement (il construit
  un `Renderer` avant de lire l'option, sans GPU ni affichage).

## 3. Changements réalisés

### 3.1 `src/audio.rs`

```diff
-use crate::mobs::*;
+use crate::mobs::{ARGENTINE, CARAPIER, ECHASSIER, LAMPYRE, MOUTELLE, RODEUR, SOUFFLEUR, VEILLEUR};
```

- Le commentaire du réexport de `Mood` est actualisé (réexport de compatibilité
  publique et usage par l'adaptateur audio ; `tools.rs` ne l'utilise plus).
- `pub use crate::ambiance_simulation::Mood;` est **conservé** : le type neutre
  reste accessible par le chemin public historique `fanal::audio::Mood`,
  l'adaptateur audio (`Cmd::Mood`, `Mixer`, `Audio::mood`, `render`) s'en sert,
  et le test existant `audio::tests::reexport_mood_est_le_type_neutre` reste
  valable. Aucun autre code de `src/` n'utilise `audio::Mood` après migration de
  `tools.rs`. Le retrait éventuel serait une rupture d'API publique à planifier
  hors de ce lot.
- Aucune table, aucun volume, aucune distance, aucun algorithme de synthèse ni
  de mélange n'est modifié.

### 3.2 `src/meteo.rs`

```diff
-use crate::env::{self, DAY};
+use crate::env::{self, Sky, DAY};
...
-use crate::render::{Sky, EV};
+use crate::render::EV;
```

- `Sky` provient désormais directement de `env` ; `apply(&self, s: &mut Sky)` et
  tout le module utilisent le même type (identité de type, `render` réexportant
  toujours `env::Sky`).
- `render::EV` reste importé : `meteo_geo` construit des quadrillages `EV` pour
  la pluie, la neige et les éclairs. La dépendance graphique de `meteo` est donc
  réduite à ce seul type, pas supprimée.
- Aucune formule, aucun seuil, aucune constante (`N = 48`, `LONG = 210.0`) ni
  aucun appel `sound(Sfx::Thunder, …)` n'est modifié.

### 3.3 `src/tools.rs` (feature `robot`)

```diff
     if let Some(p) = o.get("--sons") {
-        use crate::audio::*;
+        use crate::ambiance_simulation::Mood;
+        use crate::audio::render;
         use crate::survie::Sfx;
```

- `Mood` vient du module neutre ; `audio::render` reste l'outil de rendu WAV.
- Les scènes et les listes de bruitages de `--sons` sont inchangées.

### 3.4 Fichiers non modifiés

`src/mobs.rs`, `src/env.rs`, `src/render.rs` (réexport `pub use crate::env::Sky`
conservé), `src/ambiance_simulation.rs`, `src/evenements_simulation.rs`,
`src/app.rs`, `src/serveur.rs`, `src/game.rs`, `tests/`, `crates/`,
`Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml` : aucun changement.

## 4. Tests de caractérisation

### 4.1 Tests ajoutés (5)

| Test | Fichier | Ce qui est figé |
|---|---|---|
| `audio::tests::matieres_audio_caracterisation` | `src/audio.rs` | les 11 tuples de `mat(Snd)` (Hz, q, déclin, ton, Hz du ton, grain) |
| `audio::tests::code_sfx_et_cles_banque_caracterisation` | `src/audio.rs` | clé de banque de chaque variante `Sfx` (matières, fixes, `Note`, `Mob` dont l'offset `k >= 10`) |
| `audio::tests::banque_betes_et_gobe_caracterisation` | `src/audio.rs` | 106 entrées de `bank()`, clés et nombre de variantes des 8 espèces et du gobe-lueur, buffers non vides, finis et non silencieux, absence de table pour `RAIE`/`MEDUSE`/`LAMPYRE(0)`, `GOBE = 10` |
| `meteo::tests::trouble_caracterisation` | `src/meteo.rs` | première journée claire (`temps <= 0.8 * DAY`), bornes 0..1 sur 6 graines, valeur de référence `trouble(42, 3 * DAY) = 0.40371737` à 1e-6, variation après la première journée |
| `meteo::tests::meteo_apply_caracterisation` | `src/meteo.rs` | `veil` (pluie/neige), no-op sous 0,001 sans éclair, pluie pleine (valeurs exactes de `zen`, `hor`, `amb` et deltas brouillard/nuages/glow/light_col), neige, orage sans éclair, contribution fixe de l'éclair, éclair seul |

Le test existant `audio::tests::reexport_mood_est_le_type_neutre` est conservé
sans modification. Aucun test n'a été supprimé.

### 4.2 Exécution avant refactorisation

Les cinq nouveaux tests ont d'abord été exécutés sur le code d'origine
(HEAD + tests seuls). Deux attentes initiales du brouillon de test ont été
corrigées **dans les tests**, pas dans le code :

- `CARAPIER` variante 5 possède réellement **3** tirages (`(0..3)`) et non 1 ;
- l'orage n'augmente pas `clouds` par rapport à la pluie et son brouillard
  (`0.0042`) est inférieur à celui de la neige (`0.00736`) ; les assertions
  figent désormais les deltas réels et la contribution séparée de l'éclair.

Résultats finaux avant refactorisation (commande `cargo test --locked --lib
<nom> -- --exact`, code 0 pour chacune) :

- `audio::tests::matieres_audio_caracterisation` : 1 passé, 0 échec ;
- `audio::tests::code_sfx_et_cles_banque_caracterisation` : 1 passé, 0 échec ;
- `audio::tests::banque_betes_et_gobe_caracterisation` : 1 passé, 0 échec
  (2,49 s) ;
- `audio::tests::reexport_mood_est_le_type_neutre` : 1 passé, 0 échec ;
- `meteo::tests::trouble_caracterisation` : 1 passé, 0 échec ;
- `meteo::tests::meteo_apply_caracterisation` : 1 passé, 0 échec.

Logs : `/tmp/p31c3-0cee/avant-*.log` et
`/tmp/p31c3-0cee/carac-avant-verdicts.txt`. Après refactorisation, les mêmes
six tests, avec les mêmes noms exacts, passent (code 0 chacun, logs
`/tmp/p31c3-0cee/apres-*.log` et `carac-apres-verdicts.txt`).

## 5. Dépendances avant/après

Dépendances internes de production (hors sections `#[cfg(test)]`), lues dans
les `use` et les chemins `crate::<module>` :

| Module | Dépendances avant | Dépendances après | Cycle supprimé ? |
|---|---|---|---|
| `audio` | `blocks::Snd`, `mobs::*` (8 constantes + tout l'espace de noms), `noise::Rng`, `survie::Sfx`, `ambiance_simulation::Mood` (réexport), `chant::GAMME` ; externe `cpal`, `glam`, `rustc-hash` | `blocks::Snd`, `mobs::{ARGENTINE, CARAPIER, ECHASSIER, LAMPYRE, MOUTELLE, RODEUR, SOUFFLEUR, VEILLEUR}`, `noise::Rng`, `survie::Sfx`, `ambiance_simulation::Mood`, `chant::GAMME` ; mêmes externes | Non : arête directe `audio → mobs` conservée, réduite aux 8 constantes |
| `mobs` | `ambiance_simulation::Mood`, `blocks`, `entree_simulation`, `env`, `game`, `gobe::GOBE`, `items`, `models`, `player`, `render::EInst`, `reseau::MobReseau`, `sculpt`, `survie::Sfx` | identique (aucun changement) | Non |
| `tools` (robot) | `app`, `audio::*` (glob), `bench`, `blocks`, `carnet`, `chargement`, `env`, `game`, `hameaux`, `input`, `items`, `leviathan`, `mobs::parade`, `render`, `survie`, `tests`, `ui`, `winit` | `ambiance_simulation::Mood`, `audio::render` (explicite), reste identique | Non (hors bibliothèque de production, feature `robot`) |
| `meteo` | `blocks`, `env::{self, DAY}`, `game`, `gen`, `mobs::hostile`, `models`, `noise`, `render::{Sky, EV}`, `survie::Sfx`, `glam` | `blocks`, `env::{self, Sky, DAY}`, `game`, `gen`, `mobs::hostile`, `models`, `noise`, `render::EV`, `survie::Sfx`, `glam` | Non : `Sky` ne vient plus de `render` ; `EV` reste |
| `ambiance_simulation` | aucune | aucune | — |

Types et natures de dépendances :

- **Compilation** : `audio` dépend toujours de `mobs` (constantes `u8`) et de
  `chant` ; `meteo` dépend toujours de `mobs`, `models` et `render::EV`.
- **Exécution** : `audio` n'initialise `cpal` que dans `Audio::open` (client) ;
  le serveur headless ne l'appelle pas. `meteo` produit de la géométrie `EV`
  côté client mais aucune sortie audio directe (elle émet `Sfx::Thunder` dans la
  file neutre).
- **Graphique** : `fanal` (paquet racine) compile et lie toujours `wgpu`,
  `winit` et `cpal` ; `fanal-server` reste dans ce paquet. Ce lot ne rend pas
  le serveur indépendant des bibliothèques graphiques dans le graphe Cargo.

## 6. Cycles réels

Analyse du graphe de production (sections de test exclues) avant et après :

- `audio → mobs` existe (glob avant, 8 constantes après).
- `mobs → audio` n'existe pas : aucun import ni chemin `crate::audio` dans
  `mobs.rs`. Le cycle direct `audio ↔ mobs` n'était donc **déjà plus présent**
  au HEAD de départ ; il ne l'est pas davantage après.
- Un cycle plus large existe avant et après :
  `audio → mobs → game → carnet → inv → app → audio` (arêtes de production :
  `mobs.rs` `use crate::game::Game`, `game.rs` `crate::carnet::PORTE_AZUR`,
  `carnet.rs` `use crate::inv::BagUi`, `inv.rs` `use crate::app::slot`,
  `app.rs` champs `crate::audio::Audio`). Ce cycle n'est pas modifié.
- `meteo → render` existe après via `render::EV` ; `render → meteo` n'existe
  pas. Aucun cycle n'est supprimé par ce lot, et aucun nouveau cycle n'est
  créé. Les composantes fortement connexes du graphe de production sont
  identiques avant et après.

Conclusion honnête : **cycles supprimés par P3.1-E3-C3 : aucun**. Le lot réduit
la surface des imports (glob → symboles explicites), retire le chemin historique
`render::Sky` de la météo et migre `tools.rs` vers le type neutre ; il ne
prétend pas supprimer le grand cycle `Game`/`App` ni la dépendance `render::EV`
de `meteo`.

## 7. Événements de simulation et audio

- `src/evenements_simulation.rs` est inchangé : `EvenementSon` ne contient que
  `fanal_protocol::Sfx`, `Option<DVec3>` et `f32` ; `EvenementSimulation` n'a
  que la variante `Son`. Aucun import audio, graphique, interface, fenêtre ou
  GPU.
- La file reste `Game.evenements: Vec<EvenementSimulation>` (plafond 64 pour
  `sound()` et l'invité) ; `App::sounds` reste l'adaptateur client qui appelle
  `Audio::play`. `EtatReseau.sons` et le protocole ne changent pas.
- Le serveur headless n'ouvre aucune sortie audio : vérifié par les tests
  `tests/serveur_dedie.rs` et par les compteurs du binaire release.

## 8. Résultats des validations

Toutes les commandes ont été exécutées depuis le dépôt réel, avec
`source /tmp/cargo-env.sh` (cargo 1.101.0, rustc 1.101.0 ; ALSA locale
`~/.local/alsa`). Logs : `/tmp/p31c3-0cee/`.

| Commande | Code | Résultat |
|---|---|---|
| `cargo fmt --all -- --check` | 0 | conforme |
| `cargo check --workspace --locked --all-targets` | 0 | OK |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | OK |
| `cargo build --workspace --locked` | 0 | OK |
| `cargo build --workspace --release --locked` | 0 | OK |
| `cargo test --workspace --locked` | 0 | 214 passés, 0 échec, 5 ignorés |
| `cargo test --workspace --locked --features robot` | 0 | 214 passés, 0 échec, 5 ignorés |
| `cargo test --locked --lib mood` | 0 | 3 passés, 0 échec |
| `cargo test --locked --lib evenement` | 0 | 5 passés, 0 échec |
| `cargo test --locked --test serveur_dedie` | 0 | 4 passés, 0 échec |
| `cargo test --locked --test protocole` | 0 | 6 passés, 0 échec |
| `cargo test --locked --test monde_p31c4` | 0 | 11 passés, 0 échec |
| `cargo test --locked --lib audio::tests` | 0 | 4 passés, 0 échec |
| `cargo test --locked --lib meteo::tests` | 0 | 2 passés, 0 échec |

Répartition du workspace (`cargo test --workspace --locked`, identique avec
`--features robot`) : `fanal` lib **102** (97 + 5 nouveaux), `monde_p31c4` 11,
`protocole` 6, `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1
(+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23, `fanal-protocol` 53,
`fanal-world` 13 ; binaires `fanal`, `fanal-server` et tests de doc 0 ; total
**214 passés, 0 échec, 5 ignorés** (les tests ciblés sont des sous-ensembles,
non recomptés). Les 5 ignorés sont inchangés : `bench_monde` (1) et les outils
manuels C3/C4 (2 + 2).

### Références C3/C4

Originaux hors dépôt inchangés, copies neuves utilisées :
`/tmp/p31c3-0cee-c3-copie` et `/tmp/p31c3-0cee-c4-copie`.

- `FANAL_P31C3_REF=/tmp/p31c3-0cee-c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --nocapture` : code 0, **1 passé, 0 échec, 2 filtrés**.
- `FANAL_P31C4_REF=/tmp/p31c3-0cee-c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --nocapture` : code 0, **1 passé, 0 échec, 2 filtrés**.
- Empreintes SHA-256 des originaux avant et après : identiques (`diff` code 0,
  logs `/tmp/p31c3-0cee/ref/orig-c*-avant.txt`, `orig-c*-apres.txt`,
  `diff-orig-c*.txt`). C3 : `monde.json`
  `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21`,
  `regions/r.0.0.fnl`
  `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7`.
  C4 : `monde.json`
  `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`,
  `regions/r.-1.0.fnl`
  `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c`,
  `regions/r.0.-1.fnl`
  `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925`,
  `regions/r.0.0.fnl`
  `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d`.
- Copies de travail : C3 diffère de l'original uniquement par `monde.json.bak` ;
  C4 par `monde.json.bak` et `regions/r.0.0.fnl` réécrit par le test de
  resauvegarde (attendu). Les originaux sont intacts. Ces deux références ne
  prouvent pas la compatibilité avec toutes les sauvegardes historiques.

### Serveur headless

Binaires release : `fanal` 14 399 728 octets, `fanal-server` 3 271 656 octets.

- Création : `FANAL_MONDES=/tmp/p31c3-0cee/mondes target/release/fanal-server
  --monde c3e3 --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp
  --port 44901` → code 0, log `/tmp/p31c3-0cee/serveur-creation.log`.
- Rechargement : même monde, `--port 44902` → code 0, log
  `/tmp/p31c3-0cee/serveur-rechargement.log`.
- Les deux bilans affichent : `Renderer 0 instance(s), 0 moteur(s) · audio 0
  sortie(s) · fenêtre 0 boucle(s)` et `0 colonne(s) maillée(s)`. Le monde est
  sauvegardé (`monde.json`, `monde.json.bak`, `regions/`).
- `tests/serveur_dedie.rs` : 4 tests verts, dont création/rechargement et
  invités headless en boucle locale uniquement.

### Protocole et compatibilité

`VERSION_PROTOCOLE` reste **2** (`crates/fanal-protocol/src/constantes.rs:14`).
Aucune modification de `crates/`, `Cargo.toml`, `Cargo.lock`, `tests/` ni des
types `Sfx`/`Snd`/messages/sauvegardes.

## 9. Limites, risques et suite

### Limites (non testées)

- **Client graphique, rendu Vulkan/DirectX, interface, audio réel** : aucun
  `DISPLAY`, aucun `WAYLAND_DISPLAY`, aucun périphérique `/dev/snd` dans
  l'environnement. Aucun test visuel ni audio réel n'a été fait ; les sons
  d'ambiance, de créatures, d'actions et les variations météo ne sont couverts
  que par les tests de données/synthèse et la compilation. Le banc `--sons`
  n'a pas été exécuté (il exige un `Renderer`).
- **Windows**, **CI GitHub Actions réelle**, **Internet multi-machines**,
  **UPnP réel**, **charge 50/100 joueurs**, **FPS** : non testés.
- **Sauvegardes** : seules les deux références C3/C4 ont été relues.

### Dépendances Cargo restantes

- `fanal` dépend toujours de `wgpu 24.0.5`, `winit 0.30.13`, `cpal 0.15.3`,
  `glam 0.29.3`, `bytemuck`, `flate2`, `pollster`, `png`, `serde 1.0.230`,
  `serde_json 1.0.157`, `rustc-hash 2.1.5`, `fanal-protocol` et `fanal-world`.
- `fanal-protocol` : `serde`, `serde_json` seulement. `fanal-world` :
  `fanal-protocol`, `bytemuck`, `flate2`, `glam`, `rustc-hash`.
- Aucune dépendance ajoutée ; `Cargo.toml` et `Cargo.lock` inchangés.

### Risques

- Faibles : seuls des imports et un commentaire changent ; les tests de
  caractérisation figent les tables, clés, volumes/paramètres et formules
  météo. Le test `banque_betes_et_gobe_caracterisation` synthétise la banque
  complète (106 entrées) et dure environ 1,7 à 2,5 s en debug ; il reste sans
  périphérique audio.
- Le réexport `audio::Mood` est conservé pour la compatibilité publique ; sa
  suppression future nécessitera une décision d'API (le test de réexport
  existant et `fanal::audio::Mood` en dépendent).
- `meteo` dépend encore de `render::EV` pour ses particules ; un futur lot de
  géométrie neutre devra extraire ces sommets si `fanal-core` doit être
  autonome. Le grand cycle `Game`/`App` reste inchangé.

### Prochaine étape recommandée

Sortir la géométrie cliente restante de la simulation (`render::EV` dans
`meteo`, `render::EInst` dans `mobs`, `*_geo`) vers un adaptateur de rendu, puis
préparer l'extraction de `fanal-core` sur les modules déjà neutres
(`ambiance_simulation`, `evenements_simulation`, `etat_partie`,
`entree_simulation`, `env`) — hors de ce lot. Aucune optimisation de performance
n'a été mesurée ni revendiquée.

## 10. État Git final

- Branche : `freebuff/0ceeca78f8d957b64a5c1200` ; HEAD inchangé
  `e17bd301c97c06fb5cddd37db1a49856f8892913`.
- Fichiers modifiés : `src/audio.rs`, `src/meteo.rs`, `src/tools.rs`,
  `docs/ARCHITECTURE.md`.
- Fichier ajouté non suivi : `docs/P31-E3-C3-DEPENDANCES-NEUTRES.md`.
- Index vide ; aucun commit, aucun push ; `git diff --check` code 0.
