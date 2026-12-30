# Validation graphique — procédure et état

Ce document prépare la validation réelle du client graphique, du rendu wgpu et des
ressources audio sur une machine équipée (GPU, écran, audio). **Dans la session de
développement actuelle (Linux x86_64 sans `/dev/dri`, sans `DISPLAY`/`WAYLAND_DISPLAY`,
sans carte son, sans Windows), aucun scénario de ce document n'a été exécuté.** Les
validations CPU (compilation, tests de `fanal-render`, géométrie, PNG, layouts) sont
couvertes par les tests du workspace ; elles ne remplacent pas une validation visuelle.

## 1. Prérequis

### Linux

- Rust 1.101.0 (ou version de la CI), `cargo`, `rustfmt`, `clippy`.
- GPU avec Vulkan ou pilote logiciel (`mesa-vulkan-drivers` pour llvmpipe).
- Serveur d'affichage X11 ou Wayland ; en CI sans écran : `xvfb`, `libxkbcommon-x11-0`.
- Audio : `libasound2-dev` (construction) et une sortie ALSA ou PulseAudio pour le son.
- Outils de diagnostic facultatifs : `vulkaninfo`, `glxinfo`, `mangohud`, `nvtop`.

### Windows

- Rust stable MSVC (cible par défaut), Visual Studio Build Tools, DirectX 12 ou Vulkan.
- Pas de dépendance système supplémentaire : l'exécutable lie la bibliothèque C
  statique (`.cargo/config.toml`), et l'icône est intégrée par `build.rs`.

## 2. Commandes de construction et de tests sans affichage

```bash
export PATH="$HOME/.cargo/bin:$PATH"   # selon la machine
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo test --workspace --locked
cargo test --workspace --locked --features robot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo clippy --workspace --locked --all-targets --features robot -- -D warnings
cargo test -p fanal-render --locked
cargo build --release --locked
```

Sur Linux sans ALSA système, la construction du client exige une bibliothèque ALSA
locale ou installée (`libasound2-dev`) tant que P3.2-A n'a pas séparé le serveur.
Pour n'utiliser que le serveur, voir `docs/SERVEUR-DEDIE.md`.

## 3. Scénarios client à exécuter sur machine équipée

Créer un dossier de mondes isolé : `export FANAL_MONDES="$(mktemp -d)"` (variable lue
par `save::root()`), puis lancer `cargo run --release --locked --bin fanal` ou le
binaire `target/release/fanal`.

| # | Scénario | Geste | Attendu | État dans la session |
|---|---|---|---|---|
| C1 | Lancement | démarrer le client | fenêtre, menu titre, pas de panique, journal propre | NON EXÉCUTÉ (pas d'affichage) |
| C2 | Création de monde | nouveau monde, graine visible | chargement, apparition du joueur, HUD | NON EXÉCUTÉ |
| C3 | Chargement | ouvrir un monde existant | reprise de la position et de l'inventaire | NON EXÉCUTÉ |
| C4 | Déplacement / saut | ZQSD/WASD, espace, course, accroupi | mouvements fluides, collisions correctes | NON EXÉCUTÉ |
| C5 | Construction / destruction | poser puis casser un bloc, outils | blocs cohérents, fissures, sons, inventaire | NON EXÉCUTÉ |
| C6 | Inventaire et artisanat | touche E, fabriquer un outil | panneau lisible, recettes, glisser-déposer | NON EXÉCUTÉ |
| C7 | Entités et créatures | observer mobs, bêtes, barques, néfs | modèles, animations, lumière | NON EXÉCUTÉ |
| C8 | Ciel et météo | attendre nuit/pluie/orage | cycle jour/nuit, précipitations, éclairs | NON EXÉCUTÉ |
| C9 | Particules et lumière | torche, fanal, phare, rayons | particules, éclairage, rayons volumétriques | NON EXÉCUTÉ |
| C10 | Audio | effets, ambiance, musique | sons cohérents, pas de craquement | NON EXÉCUTÉ (pas de carte son) |
| C11 | Sauvegarde | quitter proprement | `monde.json` et `monde.json.bak` écrits, aucune perte | NON EXÉCUTÉ (côté client) |
| C12 | Rechargement | relancer et ouvrir le monde | état identique (blocs, position, inventaire) | NON EXÉCUTÉ |
| C13 | Connexion | héberger, rejoindre par adresse locale | deux clients voient les mêmes entités et blocs | NON EXÉCUTÉ (client) |
| C14 | Déconnexion | fermer l'invité | hôte stable, joueur retiré proprement | NON EXÉCUTÉ (client) |
| C15 | Fermeture | fermer la fenêtre ou Échap → quitter | sauvegarde, code de sortie 0 | NON EXÉCUTÉ |

## 4. Scénarios robot (CI fournie)

Sur une machine avec GPU (ou llvmpipe) et Xvfb :

```bash
cargo build --release --locked --features robot
export FANAL_MONDES="$(mktemp -d)"
export WGPU_BACKEND=vulkan
Xvfb :99 -screen 0 1280x720x24 >/tmp/xvfb.log 2>&1 &
export DISPLAY=:99
sleep 1
for scenario in coop base multi contenu; do
  target/release/fanal --test "$scenario"
done
```

Ces scénarios (`src/tests.rs`, `src/tools.rs`) vérifient le rendu hors fenêtre et les
interactions ; ils n'ont pas été exécutés ici (pas de GPU ni de pilote Vulkan).

## 5. Mesures de performances à collecter

Le client affiche FPS et détails avec la touche F3 (statistiques réseau et simulation
via `StatsSim`). Pour toute mesure publiée, noter :

- machine : CPU, GPU, RAM, OS, pilote, résolution ;
- version : commit, mode (`--release`), `RUSTFLAGS`, backend (`FANAL_API`) ;
- scénario : monde neuf ou chargé, graine, position, distance d'affichage et de
  simulation, qualité des particules/entités, ombres, transparents ;
- durée et méthode : nombre d'images, scène fixe ou déplacement, médiane, P95, maximum,
  écart-type ou amplitude ; ne jamais comparer deux conditions différentes sans le dire.

Aucune valeur de FPS n'est mesurée ni revendiquée dans cette session. Le symptôme
historique de 15–30 FPS dans certaines scènes reste à reproduire avec instrumentation
avant toute optimisation (phases H de la feuille de route).

## 6. Validation du rendu extrait (`fanal-render`, P3.1-G3)

- **Fait hors GPU** : compilation de `fanal-render` seule ; `cargo tree` sans `fanal`,
  `winit`, `cpal` ; 5 tests CPU (caméra, layout `Globals` 960 o / alignement 16,
  aller-retour PNG et réduction, mips déterministes, texel borné et périodique) ;
  contenu des 8 shaders identique (SHA-256).
- **À faire sur GPU** : chargement réel des pipelines (validation wgpu), rendu des
  passes (ombres, scène, eau, volumes, bloom, UI), captures PNG, absence de trous ou
  de scintillement, comparaison visuelle avant/après déplacement (fonctions déplacées
  sans changement de formule).
- **Critère de sortie** : les scénarios robot passent sur machine équipée ; toute
  différence visuelle est expliquée par un changement de code identifié ; sinon le lot
  est rouvert.

## 7. Ce qui doit être rapporté honnêtement

- Distinguer : compilé, testé automatiquement (CPU), exécuté réellement (GUI/GPU),
  mesuré, non vérifié.
- Un test de compilation ou un test headless ne prouve pas qu'un rendu est juste.
- Toute case NON EXÉCUTÉ ci-dessus reste NON EXÉCUTÉ tant qu'elle n'a pas été faite sur
  une machine équipée ; ne pas conclure « le client fonctionne » avant ces validations.
