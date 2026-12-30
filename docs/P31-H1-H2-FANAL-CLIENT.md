# P3.1-H1/H2 — Préparation et extraction de `fanal-client` ; serveur indépendant (P3.2-A/B/C)

Date : 30 décembre 2026. Commits locaux : `a289fc43ffe5ef24c65f2f620b3e0be708fc295b`
(P3.1-H0), `3b6968ec910d55d84b7e0a25a4645da7f170cc02` (P3.1-H2). Aucun push.

## 1. Inventaire H1 (avant extraction)

Frontière retenue après l'analyse de couplage de production (hors tests et outils) :

- **Client (`fanal-client`)** : `app`, `audio`, `carnet` (panneau), `carte`, `chargement`,
  `credits`, `font`, `icones` (icônes logicielles, extraites de `models` en H0), `input`,
  `inv` (sac + troc, extrait de `hameaux` en H0), `lancement`, `touches`, `ui`, `vue`
  (caméra et trame visuelles), le binaire `main.rs`, et `tests`/`tools` sous `robot`.
- **Rend (`fanal-render`)** : `render.rs`, `textures.rs`, les 8 shaders WGSL.
- **Reste dans `fanal` (bibliothèque simulation/monde/protocole/serveur)** : `game`,
  `etapes` (étapes et drapeaux du carnet, extraits de `carnet` en H0), `joueur`, `player`,
  `mobs`, `survie`, `items`, `nef`, `barque`, `gobe`, `leviathan`, `hameaux` (données et
  règles), `meteo`, `celeste`, `phares`, `optique`, `equerre`, `truelle`, `chant`,
  `retour`, `album`, `butin`, `reseau`, `upnp`, `session`, `serveur`, `stats`, `bench`
  (`robot`), et les réexports de `fanal-world` / `fanal-core`.

Décisions H1 :

- `models` et `sculpt` restent dans `fanal` : ce sont des producteurs `EV` CPU. En H0,
  `models::icon`/`iso` (seuls usages de `textures`) sont partis dans `icones` (client) et
  `hameaux::troc` dans `inv` (client) ; `models` n'importe plus `fanal-render`.
- Les méthodes `impl Game` de géométrie (`*_geo`, `part_geo`, `select_geo`) restent dans
  leurs modules pour l'instant : elles ne dépendent que de `models`/`sculpt` CPU et
  n'introduisent aucune dépendance graphique. Leur déplacement vers `fanal-client` est un
  lot de nettoyage ultérieur, pas un prérequis de P3.2.
- Les réexports de compatibilité `fanal::render::…` et `fanal::textures::…` disparaissent
  de `fanal` (le client utilise directement `fanal_render::render` / `textures`) ; les
  shims `fanal-core` de `fanal` ne réexportent plus les anciens chemins client.

## 2. Changements H0 et H2

- **H0** (`a289fc4`) : `src/etapes.rs` (constantes `PAS`/`ORDRE`/drapeaux, `Game::{flag,
  done, pas_actif, goal, carnet_step, reveal}`, test associé) ; `carnet` réexporte les
  constantes et ne garde que le panneau ; `hameaux` expose `VOIR_PHARE`, `VOIR_EPAVE`,
  `paroles` ; `src/icones.rs` (`icon`, `iso`) ; `models` sans `textures`.
- **H2** (`3b6968e`) :
  - nouvelle crate `crates/fanal-client` (lib + `[[bin]] fanal`), 16 modules déplacés
    (`git mv`), `main.rs` appelle `fanal_client::lancer()` ;
  - 462 chemins `crate::…` réécrits : modules restés dans `fanal` → `fanal::…`,
    `render`/`textures` → `fanal_render::render`/`textures`, modules client inchangés ;
  - `src/render.rs` et `src/textures.rs` (réexports de compatibilité) supprimés ;
  - élaborations de visibilité : `Game::{libelles, journaliser, part_geo, select_geo}`,
    `Nef::dirty`, `Nef::mesh` (`nef_geo`) ;
  - `Cargo.toml` racine : `default-members = [".", "crates/fanal-client"]` pour que
    `cargo build --release --locked` (CI, paquets) construise toujours les deux binaires ;
    dépendances retirées de `fanal` : `fanal-render`, `wgpu`, `winit`, `cpal`, `pollster`,
    `png`, `flate2` ; `robot = []` côté `fanal`, `robot = ["fanal/robot",
    "fanal-render/robot"]` côté client ;
  - shims `ambiance_simulation`, `compteurs`, `env`, `geometrie_types` : tests de
    compatibilité limités à `fanal-core`/`fanal` ; un test `tests_compat` dans
    `fanal-client` vérifie `fanal_client::audio::Mood`, `fanal_client::audio::
    sorties_ouvertes`, `fanal_client::lancement::fenetres_creees` et les réexports
    `fanal_render::render::{EV, EInst, UV, Sky, instances_creees, moteurs_crees}` ;
  - outillage : `launcher/src/ui.rs` pointe vers `crates/fanal-client/src/font.rs` ;
    `lancement.rs` inclut `../../../outils/paquets/icone_fenetre.rs` ;
    `outils/site/police.py` et `verifier.py` lisent la police dans
    `crates/fanal-client/src/font.rs` (vérificateur : 127 glyphes, site OK) ;
  - `Cargo.lock` : ajout de `fanal-client` et retrait des 7 dépendances ci-dessus de
    `fanal` uniquement (aucune version tierce modifiée).

## 3. Validation P3.2-A/B/C

Environnement : Linux x86_64, 4 vCPU, 15 Gio, Rust 1.101.0 ; pas de GPU, d'affichage,
d'audio système ni de Windows ; ALSA locale pour le client.

- **Graphe** (`cargo tree -p fanal --locked --depth 1`) : `bytemuck`, `fanal-core`,
  `fanal-protocol`, `fanal-world`, `glam`, `rustc-hash 2.1.5`, `serde`, `serde_json`.
  `cargo tree -p fanal --locked -i <c>` renvoie **101** pour `wgpu`, `winit`, `cpal`,
  `alsa-sys` et `fanal-render`.
- **Release serveur sans ALSA** (`env -u PKG_CONFIG_PATH -u LD_LIBRARY_PATH cargo build
  --release --locked --bin fanal-server`) : code 0 en **17,35 s**.
- **Binaire serveur** : `target/release/fanal-server` = **2 566 128 octets** ; `ldd` :
  `linux-vdso`, `libgcc_s`, `libm`, `libc`, `ld-linux` seulement ; `nm -C | grep -ciE
  'wgpu|winit|cpal|alsa'` = **0** ; `strings | grep -iE 'wgpu|winit|cpal|alsa|libasound'`
  = **0 ligne** ; `--aide` s'affiche.
- **Exécution headless réelle** (sans `DISPLAY`, `WAYLAND_DISPLAY`, `PKG_CONFIG_PATH`,
  `LD_LIBRARY_PATH`) : création `--creer --graine h2 --port 0 --sans-upnp --duree 3` →
  code 0, **359 ticks en 3,00 s (119,7 ticks/s, 0 sauté)**, sauvegarde 172,9 ms, 577
  colonnes chargées, 0 maillée, compteurs `Renderer 0/0, audio 0, fenêtre 0`, RSS max
  259,2 Mio ; rechargement 3 s → code 0, 359 ticks (119,7 ticks/s), sauvegarde 178,3 ms,
  RSS max 258,5 Mio.
- **Qualité** : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --locked
  --all-targets` et `--features robot` 0 ; `cargo clippy --workspace --locked
  --all-targets -- -D warnings` et `--features robot` 0 ; `cargo test --workspace
  --locked` et `--features robot` : **250 passés, 0 échec, 5 ignorés** (dont
  `serveur_dedie` 4, `fanal-core` 19, `fanal-render` 5, launcher 23) ; build release
  par défaut (client + serveur) : code 0 en 91 s, `fanal` = **14 563 664 octets**.
- **Site** : `python3 outils/site/verifier.py` → OK (127 glyphes, police à jour).

## 4. Limites et résidus

- **Client non exécuté** : aucun GPU/écran/audio dans la VM ; la compilation et les tests
  CPU passent, mais menus, HUD, rendu, audio et FPS restent **non vérifiés**.
- **Windows** non compilé ni exécuté ici ; CI Windows préparée mais non lancée.
- `fanal` contient encore `models`, `sculpt`, `meteo_geo`, `mobs_geo`, `nef_geo` et les
  méthodes `*_geo` : géométrie CPU sans dépendance graphique, à déplacer vers le client
  lors d'un lot de nettoyage (taille du binaire serveur).
- `fanal-server` reste lié à `fanal` (simulation, monde, protocole, serveur) — c'est
  voulu ; aucune dépendance graphique n'y entre.
- Les tests et scénarios `robot` vivent désormais dans `fanal-client` ; `cargo test
  --workspace --features robot` et `cargo build --release --locked --features robot`
  fonctionnent (binaire `target/release/fanal` produit par `fanal-client`).
