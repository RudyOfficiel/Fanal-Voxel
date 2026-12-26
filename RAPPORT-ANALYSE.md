# Rapport d'analyse — FANAL (révision du 26 décembre 2026)

- **Dépôt** : `RudyOfficiel/Fanal-Voxel`, branche `main` (l'ancien nom `Minecraft-Voxels` redirige vers ce dépôt).
- **Version de référence** : v1.0.6 (publiée le 26 décembre 2026), après la v1.0.5 (commit `72ec499`) ; les corrections et ajouts depuis le rapport initial sont décrits à la section « Ce qui a été corrigé depuis le rapport initial ».
- **Périmètre** : 44 fichiers `src/*.rs` (environ 36 600 lignes), `src/shaders/`, tests, CI, paquets, documentation, captures.

> Cette révision remplace le rapport établi sur la v1.0.3. Les constats de l'ancienne version qui ne sont plus exacts (licence, métadonnées Cargo, consignes de développement, formatage, Clippy, sauvegardes, allocation GPU) sont corrigés ci-dessous. Seuls les points de la section « Ce qui reste à traiter » sont encore ouverts.

## Méthode

- Revue statique du code, des shaders, des documents et des workflows.
- Outils (Rust 1.101) : `cargo fmt --all --check` (aucun écart), `cargo clippy --locked -- -D warnings` et `cargo clippy --locked --features robot -- -D warnings` (aucun diagnostic), `cargo test --locked` (11 tests sans GPU, 11 réussis), `cargo build --release --locked` avec et sans `robot`.
- Scénarios du robot sous Linux avec llvmpipe (Vulkan logiciel, adaptateur processeur) : `chargement` (10/10), `credits` (7/7), `coop` (16/16), `base` (14/14), `nef` (13/13), `hameau` (13/13), `anciens` (2/2), plus `base` avec `FANAL_ARENE_ESSAI=1` (arènes réduites à 64 entrées pour forcer leur croissance) ; aucun incident de rendu.
- CI : `.github/workflows/ci.yml` exécuté sur la pull request de cette révision (Ubuntu : formatage, Clippy, tests sans GPU ; Windows : `cargo test --release` dont les sauvegardes répétées, puis `cargo build --release`).
- **Non vérifié** : carte graphique physique (uniquement llvmpipe logiciel) ; écoute des sons (niveaux mesurés seulement) ; remplacement d'un fichier réellement verrouillé par un antivirus sous Windows (les essais répétés sous Windows et le repli par copie sont couverts par les tests et la CI).

## En bref

FANAL est un jeu voxel de survie et d'exploration en Rust, sans moteur externe : rendu wgpu, fenêtre winit, son cpal, image procédurale, sauvegardes en régions compressées. Le dépôt est désormais propre (formatage, Clippy, licence, documentation, CI de PR, tests sans GPU) et les points de fiabilité relevés sur les sauvegardes et la mémoire vidéo ont été traités. Les principaux risques restants sont la **reprise après perte du périphérique graphique**, la **taille de l'objet `Game`** et ses fichiers géants, et le fait que les **scénarios du robot ne tournent pas sur chaque pull request**.

## Ce qui est bien

### 1. Un jeu complet, original et documenté
- 28 versions documentées dans `VERSIONS.md` (v0.1.0 → v1.0.6) ; un monde généré (biomes, grottes, ruines, cinq milieux), la survie (récolte, fabrication, fourneau, faim), les bêtes, les phares, la nef volante, le Léviathan, les rayons (lentilles, miroirs, carillons, vitraux), le carnet et la carte, l'eau, la météo, le mode photo, le menu, les réglages, les écrans de chargement (lancement, création et ouverture d'un monde), l'écran de crédits et la boussole retravaillée.
- Textes, noms et commentaires en français, cohérents.
- Documentation à jour : `README.md` (installation, jouer, développer, sauvegardes), `docs/ARCHITECTURE.md`, `docs/TESTS.md`, `docs/CONTRIBUTING.md`, `docs/GLOSSAIRE.md`, `docs/TODO.md`, ce rapport, `LICENSE` (MIT) et `VERSIONS.md`.

### 2. Zéro dépendance externe lourde
- Pas de moteur ni de bibliothèque de jeu : `wgpu`, `winit`, `cpal`, `serde`/`serde_json`, `flate2`. Tout le reste (bruit, maillage, modèles voxel, sons, polices, images, physique) est écrit dans le dépôt, avec `Cargo.lock` versionné et `--locked` dans les builds.

### 3. Un moteur voxel solide
- Génération par régions de 32³, maillage par sections avec six familles de géométrie, éclairage propagé, occlusion, lumière colorée, ombres en cascade, eau, volumes, bloom et tonemap.
- Arènes GPU (`quads`, `detail`, `models`) avec allocateur à trous fusionnés ; les trois **grandissent** désormais (voir plus bas), et les réserves initiales ne sont plus surdimensionnées.
- Shaders lisibles et commentés en français dans `src/shaders/`.

### 4. Séparation rendu / logique
- `Frame` est le contrat entre `Game::frame` et `Renderer::draw` ; le jeu peut être simulé sans fenêtre (`--test`, `--capture`), et `App::tick` reste le seul point d'entrée des entrées.

### 5. Disciplines saines
- Très peu d'`unsafe` ; hook de panique qui écrit `plantage.log` ; pas de `unwrap` dans les chemins d'entrée réseau/fichier critiques ; sauvegardes atomiques avec copie de secours ; décodage strict ; erreurs de sauvegarde visibles à l'écran et journalisées.
- CI de publication qui construit l'installateur, vérifie l'absence du robot dans le jeu livré et lance une installation réelle.

### 6. Un harnais de test rare pour un projet solo
- 25 scénarios nommés et un « singe » aléatoire, pilotés par un robot à travers les entrées du joueur (`src/tests.rs`, `src/tools.rs`), avec vérifications chiffrées et code de sortie.
- 11 tests unitaires sans GPU (format, corruption, quarantaine, remplacement atomique, restauration, progression et textes des écrans de chargement, textes des crédits).

### 7. CI de PR et CI de publication
- `.github/workflows/ci.yml` (pull requests, push sur `main`, manuel) : formatage, Clippy (jeu livré et `robot`), tests sans GPU sous Ubuntu ; tests sous Windows (`cargo test --release`) et compilation du jeu livré.
- `.github/workflows/paquets.yml` : sur tag `v*`, build `robot`, scénario `nef`, contrôle du repère du robot, installateur Inno Setup, essai d'installation, publication GitHub Releases.

## Ce qui a été corrigé depuis le rapport initial

1. **Licence, métadonnées, documentation** — `LICENSE` (MIT) présente ; `Cargo.toml` complété (`license`, `authors`, `repository`). Le champ `repository` pointait vers `RudyOfficiel/Minecraft-Voxels` : corrigé en `RudyOfficiel/Fanal-Voxel`. Section « Développer » et dossier `docs/` ajoutés, rapport remis à jour.
2. **Formatage et Clippy** — `cargo fmt --all` appliqué à tout le dépôt (le code dense est désormais aéré par rustfmt). Diagnostics Clippy traités : constantes `PI`/`TAU`/`FRAC_PI_2`/`FRAC_PI_3`/`FRAC_1_SQRT_2` à la place de valeurs approchées, `map_or(false, …)` → `is_some_and`, `contains` sur les plages, boucles et tranches simplifiées, code mort supprimé (`bulle_t`, `Hit.b`, `clear_world`, `mix`, `NAMES`, `BOIS`). Lints conservés et justifiés : `too_many_arguments` (`Cargo.toml`), `dead_code` des identifiants de blocs et de l'atlas (numéros stables des sauvegardes), variantes d'ingrédients, et `cfg_attr(not(feature = "robot"), allow(dead_code))` dans `src/main.rs`. Les deux configurations compilent sans avertissement avec `-D warnings`.
3. **Sauvegardes durcies** — `save::remplacer` remplace un fichier existant par renommage avec cinq essais espacés, puis repli par copie qui écrase la destination (Windows peut refuser `rename` si un antivirus tient le fichier ouvert) ; `save::ecrire_atomique` écrit `<fichier>.tmp`, force l'écriture disque (`sync_all`) puis remplace. `Store::read` refuse une colonne hors de sa région ou de longueur invalide ; `Store::decode` n'accepte que les étiquettes `0` (`Uni`) et `1` (`Dense` avec remplissage nul), exige la taille exacte et refuse tout octet en trop. Une colonne illisible est retirée de la carte en mémoire, la région est marquée sale et **réécrite tout de suite** sans elle (message « illisible … régénérée et retirée du disque »). Un fichier de région abîmé est mis de côté (`.corrompu`). Les tests de corruption couvrent ces cas.
4. **Rendu GPU, mémoire limitée** — réserves initiales réduites de 192 Mio à 16 Mio (`quads`, 1 M d'entrées) et de 240 Mio à 32 Mio (`detail`, 2 M d'entrées) ; les arènes `quads` et `detail` grandissent par copie du tampon côté carte (`copy_buffer_to_buffer`, décalages conservés, `bg1` reconstruit pour `quads`) ; les limites demandées sont bornées à celles de la carte (`max_buffer_size` ≤ 256 Mio, stockage ≤ 192 Mio, texture ≤ 8192) et une carte sous 4 Mio de tampon est refusée avec un message clair. `Renderer::upload` fait jusqu'à trois essais, libère les allocations partielles, et en cas d'échec définitif n'insère jamais une section à moitié : l'incident est signalé par un toast et journalisé. Variable `FANAL_ARENE_ESSAI=1` pour éprouver la croissance.
5. **Défaut `hameau` / `anciens`** — le joueur est reposé au sol avant la sauvegarde de fin ; `anciens` relit le monde sans écart de position.
6. **Écrans de chargement** — le lancement du `.exe`, la création et l'ouverture d'un monde passent par un écran dédié (`src/chargement.rs`) : scène de nuit au phare, logo, barre de laiton qui suit le vrai travail (banque de sons synthétisée dans un fil, colonnes du monde via `World::charge`) sans jamais reculer, durée minimale, tenue et fondu enchaîné vers la scène du menu ou vers la partie. Trois tests unitaires couvrent la progression et les textes ; un scénario robot (`chargement`) couvre les trois parcours, y compris « Échap », « Sauvegarder et quitter » puis « Reprendre » depuis le titre par de vrais clics.
7. **Écran de crédits et boussole** — écran de crédits accessible depuis le menu titre et depuis la pause, textes rassemblés dans `src/credits.rs` (RudyOfficiel, nait-mp4, FreeBuff, Claude, outils libres), retour par « Retour » ou Échap ; couvert par un test unitaire et le scénario robot `credits`. La boussole du HUD devient un ruban d'encre et de laiton lisible : fond et liserés fondus aux extrémités, graduations tous les 5°, points cardinaux dont le nord doré, icônes de phares éteints ou allumés et de point de retour, flèche au bord quand la tour éteinte visée approche du bord ou sort du ruban, nom et distance du prochain phare éteint ; le bandeau du Léviathan est descendu pour ne pas la chevaucher.

## Ce qui reste à traiter

### P0 — fiabilité

1. **Perte de périphérique ou mémoire GPU** — aucun traitement de `DeviceLost` / `OutOfMemory` : les erreurs de surface renvoient vers `dirty = true` (`src/main.rs`), ce qui peut reconfigurer en boucle, et une erreur de validation wgpu panique. Il faut au minimum un message clair et une sortie propre, puis une tentative de recréation du `Renderer` et de la surface.
2. **Essai sur une vraie carte modeste** — les arènes ont été éprouvées sous llvmpipe (processeur) et en croissance forcée, pas encore sur une carte intégrée physique ou une carte à 2–4 Go. Un essai `base` + `nef` avec `FANAL_ARENE_ESSAI=1` sur une telle machine reste à faire.

### P1 — qualité et fiabilité

3. **Objet-dieu `Game`** — environ 60 champs `pub` dans `src/game.rs`, comportement réparti sur 17 fichiers (`mobs.rs`, `game.rs`, `survie.rs`, `nef.rs`, `leviathan.rs`, `rayon.rs`, `ruines.rs`, `meteo.rs`…). L'état d'un joueur est maintenant isolé dans `Joueur` (`src/joueur.rs`), mais le monde, les entités et les règles restent dans `Game`. Toute règle peut lire et écrire n'importe quel état. À découper par sous-objets possédés, en commençant par le plus indépendant.
4. **Fichiers et fonctions géants** — `src/app.rs` (~1 940 lignes : menus, HUD, mode photo, réglages, mondes, icônes), `src/render.rs` (~2 400 lignes : création GPU, passes, captures), `src/game.rs` (~1 900 lignes), `src/tests.rs` (~4 130 lignes), `textures::paint`, `tools::run`. La compilation reste rapide, mais la lecture et la revue en souffrent.
5. **Scénarios du robot absents de la CI de PR** — seuls les tests unitaires sans GPU tournent sur chaque pull request ; les 25 scénarios et le singe ne tournent qu'à la publication d'un tag, et seul `nef`. Un test de fumée (`base` ou `nef` sous `FANAL_API=logiciel`) sur `windows-latest` éviterait les régressions visuelles.
6. **Tests unitaires à étendre** — 11 tests couvrent les sauvegardes, l'état des écrans de chargement et les textes des crédits ; recettes, inventaire, génération, `seed_from`, touches et transformations ne sont vérifiés que par des scénarios avec rendu.
7. **État global non borné** — `ruins::CACHE` n'est jamais purgée (croît avec le nombre de graines vues) ; `touches::NOMS` est un statique mutable.
8. **Verrous empoisonnables** — `.lock().unwrap()` répété (`src/world.rs`, `src/ruins.rs`, `src/save.rs`) : une panique dans une tâche de fond fait ensuite paniquer le jeu.
9. **`view_calls` non plafonné** — l'écriture des instances (`view_ents`) est plafonnée à 8 192 dans `src/render.rs`, la liste `view_calls` ne l'est pas.
10. **`FANAL_API=logiciel` limité à Windows** — le repli logiciel force DirectX 12 ; sous Linux, llvmpipe (Vulkan) sert d'adaptateur de test, mais le jeu n'offre pas de repli équivalent.

### P2 — finitions

11. **Restes macOS** — `src/save.rs` (Application Support), commentaires Metal/macOS dans `src/render.rs` et `src/main.rs`, alors que le projet est Windows uniquement.
12. **Captures lourdes** — `captures/` pèse environ 165 Mo.
13. **Démarrage** — la banque de sons est désormais synthétisée dans un fil derrière l'écran de chargement, mais reste entièrement calculée même son coupé ; `panorama()` recrée un `World` et son pool de tâches au démarrage et à chaque retour au menu.
14. **`tools.rs` mêle les rôles** — mise en scène des captures (~600 lignes), lanceur de tests, mesures.
15. **Accessibilité** — texte français codé en dur, police pixel unique de 7 px, trois tailles d'interface, souris non réassignable, pas de manette, pas de sous-titres de sons.
16. **Boucle de rendu** — `ControlFlow::Poll` et redessin permanent : consommation élevée si la synchronisation verticale est désactivée.
17. **Outils de projet** — pas de `rust-toolchain.toml` ni d'`.editorconfig`.
18. **Lien de téléchargement hors ligne** — le README pointe vers `../../releases/latest/…`, valable seulement sur GitHub.

## Recommandations, dans l'ordre

1. **Gérer `DeviceLost` / `OutOfMemory`** : sortie propre avec message, puis recréation du `Renderer` et de la surface. C'est le seul risque de plantage matériel encore silencieux.
2. **Lancer un scénario du robot sur chaque pull request** (Windows, `FANAL_API=logiciel` ou llvmpipe sous Linux, `--test base` puis `--test nef`).
3. **Essayer le jeu sur une vraie carte modeste** avec `FANAL_ARENE_ESSAI=1`, pour confirmer la croissance des arènes sur un pilote réel.
4. **Découper progressivement** `Game`, `app.rs`, `render.rs`, `tools.rs`, avec les tests unitaires comme filet pour les morceaux isolables.
5. **Borner les caches, remplacer les `.lock().unwrap()`**, plafonner `view_calls`.
6. **Finitions** : alléger `captures/`, retirer les restes macOS, compléter les tests unitaires, documenter le repli logiciel.

## Conclusion

Par rapport au rapport initial, le dépôt a rattrapé ses manques de présentation et de fiabilité de base : licence et métadonnées justes, documentation, formatage et Clippy propres, CI de PR avec tests Windows, sauvegardes strictes et atomiques, arènes GPU qui grandissent et signalent leurs échecs. Les risques restants sont connus et listés dans [docs/TODO.md](docs/TODO.md) ; aucun ne remet en cause le fonctionnement actuel du jeu sur une machine disposant d'un adaptateur graphique conforme.
