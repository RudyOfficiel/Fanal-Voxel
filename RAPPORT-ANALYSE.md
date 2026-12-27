# Rapport d'analyse — FANAL (révision du 26 décembre 2026, v1.0.7, complétée pour les v1.0.8 et v1.1.0)

> **Document historique.** Ce rapport a été rédigé pour la v1.0.7 puis complété jusqu'à la v1.1.0 (26 décembre 2026). Il n'est plus tenu à jour depuis la v1.3.0 : les constats, les chiffres et les versions cités peuvent être dépassés. Pour l'état courant du dépôt, voir [VERSIONS.md](VERSIONS.md) et [docs/TODO.md](docs/TODO.md). Les problèmes de priorité 0 et le reste des points ouverts ont été traités dans les commits qui ont suivi la v1.3.0.

- **Dépôt** : `RudyOfficiel/Fanal-Voxel`, branche `main` (l'ancien nom `Minecraft-Voxels` redirige vers ce dépôt).
- **Version de référence** : v1.1.0 (étape 3 « contenu » : options de monde, album photo et cadres, balises de carte, composeur de carillons, phare constructible), publiée le 26 décembre 2026 ; elle suit la v1.0.8 (multijoueur en réseau local), la v1.0.7 (séparation de l'état joueur et menu Multijoueur, commit `9babf11`), la v1.0.6 (crédits et boussole) et la v1.0.5 (écrans de chargement).
- **Note après l'étape 3 « contenu »** : la v1.1.0 livre les cinq ajouts de contenu demandés et le scénario `contenu` (19 vérifications). Les chiffres et l'état décrits ci-dessous sont mis à jour pour cette étape ; les constats datés v1.0.7 restent historiques.
- **Périmètre** : 46 fichiers `src/*.rs` (environ 41 100 lignes, dont 5 570 pour les scénarios du robot), 8 shaders WGSL dans `src/shaders/`, 11 tests unitaires, 27 scénarios robot + le singe, CI, paquets, documentation et `captures/` (environ 169 Mo, dont 7 nouvelles captures v1.0.7).

> Cette révision remplace celle établie sur la v1.0.6. Les constats des versions précédentes qui ne sont plus exacts (nombre de versions, état du menu, taille des fichiers, captures) sont corrigés ci-dessous. Seuls les points de la section « Ce qui reste à traiter » sont encore ouverts.

## Méthode

- Revue statique du code, des shaders, des documents, des workflows et des captures.
- Outils : `cargo fmt --all --check` (aucun écart), `cargo clippy --locked -- -D warnings` et `cargo clippy --locked --features robot -- -D warnings` (aucun diagnostic), `cargo test --locked` (11 tests sans GPU, 11 réussis), `cargo build --release --locked` avec et sans la fonctionnalité `robot`.
- Scénarios du robot sous Linux avec llvmpipe (Vulkan logiciel, adaptateur processeur), dossier `FANAL_MONDES` jetable : lors de la campagne de la v1.0.7, `coop` (16/16), `credits` (7/7) et `base` (14/14) ont été rejoués ; la campagne précédente avait relevé `chargement` (10/10), `nef` (13/13), `hameau` (13/13), `anciens` (2/2), plus `base` avec `FANAL_ARENE_ESSAI=1` (arènes réduites à 64 entrées pour forcer leur croissance). Après l'étape 2, `multi` (44/44), `coop` (20/20), `credits` (7/7), `base` (14/14) et `chargement` (10/10) passent sous llvmpipe ; après l'étape 3, `contenu` (19/19), `multi` (44/44, un premier passage a échoué une fois sous charge avant de repasser 44/44), `coop` (20/20) et `base` (14/14) passent, avec 11 tests unitaires et Clippy propre avec et sans `robot`.
- Captures v1.0.7 régénérées par l'outil `robot` (`--menu`, `--chargement`) et relues visuellement : `v1.0.7-menu.png`, `v1.0.7-multijoueur.png`, `v1.0.7-credits.png`, `v1.0.7-reglages.png`, `v1.0.7-creation.png`, `v1.0.7-chargement.png`, `v1.0.7-boussole.png`.
- CI : `.github/workflows/ci.yml` (formatage, Clippy avec et sans `robot`, tests sans GPU sous Ubuntu ; tests Windows en release et compilation du jeu livré) et `.github/workflows/paquets.yml` (installation réelle de l'installateur et lancement 45 s avant publication) ont réussi pour la v1.0.7 ; la branche de documentation passera par la CI de PR.
- **Non vérifié** : campagne automatisée complète sur une carte graphique physique (les essais du cadre de travail tournent sous llvmpipe ; la machine Windows 11 / RTX 4060 de l'auteur n'a pas servi à une campagne robot complète ici) ; écoute des sons (niveaux mesurés seulement) ; remplacement d'un fichier réellement verrouillé par un antivirus sous Windows (les essais répétés sous Windows et le repli par copie sont couverts par les tests et la CI) ; réseau entre deux machines physiques distinctes (vérifié par `multi`, deux robots dans le même processus sur `127.0.0.1`) ; affichage de la photo choisie dans le bloc Cadre photo (le bloc retient le nom de la photo et affiche une marine de nuit).

## En bref

FANAL est un jeu voxel de survie, d'exploration et de construction en Rust, sans moteur externe : rendu wgpu, fenêtre winit, son cpal, image procédurale, sauvegardes en régions compressées. En v1.0.7, le dépôt a gagné une **étape structurante vers le multijoueur** : tout l'état d'un joueur vit dans `Joueur`, `Game` en contient plusieurs et le solo reste compatible par `Deref` ; le menu titre expose une entrée **Multijoueur** avec un écran d'attente honnête ; le scénario `coop` couvre cette base (16 vérifications). La v1.0.8 ajoute le **réseau local** : autorité de l'hôte, pas fixe, écrans « Héberger » / « Rejoindre », synchronisation des avatars et des blocs, et scénario `multi` à deux robots (33 vérifications). L'étape 2 du coopératif complète la synchronisation (créatures, conteneurs, néfs, optique et carillons, chantiers, hameaux, objectifs, drapeaux), ajoute la découverte des hôtes par le bouton « Chercher », et porte `multi` à 44 vérifications avec un troisième invité. La v1.1.0 (étape 3 « contenu ») ajoute les options de monde à la création, l'album photo avec cadres, les balises de carte, le composeur de carillons et le foyer de phare constructible, couverts par le scénario `contenu` (19 vérifications). La documentation et le README ont été réécrits avec des captures et des explications détaillées, pour montrer le jeu réel et justifier ses choix.

Les principaux risques restants sont la **reprise après perte du périphérique graphique**, la **taille de `Game` et des fichiers géants**, le fait que les **scénarios du robot ne tournent pas sur chaque pull request**, et le **réseau limité au réseau local** (pas de jeu en ligne ni de traversée de NAT ; les essais sur deux PC physiques restent à faire).

## Ce qui est bien

### 1. Un jeu complet, original et documenté

- **31 versions documentées** dans `VERSIONS.md` (v0.1.0 → v1.1.0) : un monde généré (biomes, grottes, plusieurs milieux), la survie (récolte, fabrication, fourneau, faim), les bêtes, les phares, la nef volante, le Léviathan, les rayons (lentilles, miroirs, carillons, vitraux), le carnet et la carte, l'eau, la météo, le mode photo, le menu, les réglages, les écrans de chargement (lancement, création et ouverture d'un monde), l'écran de crédits, la boussole retravaillée, depuis la v1.0.7 la séparation de l'état joueur et l'écran Multijoueur, depuis la v1.0.8 le réseau local coopératif, et depuis la v1.1.0 le contenu du joueur (options de monde, album et cadres, balises, composeur de carillons, phare bâti).
- **Cohérence française** : textes, noms de types et commentaires sont en français, avec des noms compréhensibles par un joueur (« phare », « hameau », « pierre de veille », « marée d'encre »).
- **Documentation illustrée et argumentée** : `README.md` (galerie, installation, interface, première journée, lumière, nef, hameaux, sous terre, mer, état du multijoueur, développement, sauvegardes, limites), `docs/ARCHITECTURE.md`, `docs/TESTS.md`, `docs/CONTRIBUTING.md`, `docs/GLOSSAIRE.md`, `docs/TODO.md`, ce rapport, `LICENSE` (MIT) et `VERSIONS.md`. Les captures de la v1.0.7 montrent les écrans réels ; les captures de gameplay (lanternes, rayons, nef, hameau, grotte, barque) illustrent les règles.

### 2. Zéro dépendance externe lourde

- Pas de moteur ni de bibliothèque de jeu : `wgpu`, `winit`, `cpal`, `serde`/`serde_json`, `flate2`, `png`, `glam`. Tout le reste (bruit, maillage, modèles voxel, sons, polices, images, physique) est écrit dans le dépôt, avec `Cargo.lock` versionné et `--locked` dans les builds.
- **Argument** : ce choix rend le projet autonome et reproductible. Les captures et les tests peuvent compter sur un contenu identique d'une machine à l'autre, sans banque d'images ni licence tierce. Le coût est un code de génération plus long, visible dans `textures.rs`, `sculpt.rs` et `audio.rs`.

### 3. Un moteur voxel solide

- Génération par régions de 32³, maillage par sections avec six familles de géométrie, éclairage propagé, occlusion, lumière colorée, ombres en cascade, eau, volumes, bloom et tonemap.
- **Arènes GPU** (`quads`, `detail`, `models`) avec allocateur à trous fusionnés ; les trois **grandissent** désormais (voir plus bas), et les réserves initiales ne sont plus surdimensionnées.
- Shaders lisibles et commentés en français dans `src/shaders/`.

### 4. Séparation rendu / logique

- `Frame` est le contrat entre `Game::frame` et `Renderer::draw` ; le jeu peut être simulé sans fenêtre (`--test`, `--capture`), et `App::tick` reste le seul point d'entrée des entrées.
- **Argument** : c'est ce qui rend possible le harnais robot sans fenêtre, les captures reproductibles et les écrans de chargement qui dessinent le vrai monde. Sans ce contrat, tester le jeu demanderait de piloter une vraie fenêtre et les tests seraient lents et fragiles.

### 5. Disciplines saines

- Très peu d'`unsafe` ; hook de panique qui écrit `plantage.log` ; pas de `unwrap` dans les chemins d'entrée fichier critiques ; sauvegardes atomiques avec copie de secours ; décodage strict ; erreurs de sauvegarde visibles à l'écran et journalisées.
- CI de publication qui construit l'installateur, vérifie l'absence du robot dans le jeu livré et lance une installation réelle.
- Le menu Multijoueur annonce désormais des fonctions réelles : « Créer un serveur » et « Rejoindre » ne sont actifs que parce que le réseau local et le scénario `multi` existent ; le solo reste strictement séparé.

### 6. Un harnais de test rare pour un projet solo

- 27 scénarios nommés et un « singe » aléatoire, pilotés par un robot à travers les entrées du joueur (`src/tests.rs`, `src/tools.rs`), avec vérifications chiffrées et code de sortie. Le scénario `contenu` de l'étape 3 clique les options de l'écran de création, manipule l'album et le composeur, pose un cadre, des balises et un foyer, et vérifie leurs effets dans le monde et la sauvegarde.
- 11 tests unitaires sans GPU (format, corruption, quarantaine, remplacement atomique, restauration, progression et textes des écrans de chargement, textes des crédits).
- Le scénario `coop` vérifie la séparation : deux `Joueur` distincts, `Deref` vers le joueur local, sauvegarde du joueur 0, et le parcours des écrans Multijoueur, Héberger et Rejoindre. Le scénario `multi` ajoute deux robots en réseau local réel (TCP + UDP sur `127.0.0.1`) : accueil, autorité de l'hôte, pas fixe, entrées, regard, pose et casse de blocs, sauvegarde de l'hôte seul.

### 7. CI de PR et CI de publication

- `.github/workflows/ci.yml` (pull requests, push sur `main`, manuel) : formatage, Clippy (jeu livré et `robot`), tests sans GPU sous Ubuntu ; tests sous Windows (`cargo test --release`) et compilation du jeu livré.
- `.github/workflows/paquets.yml` : sur tag `v*`, build `robot`, scénario `nef`, contrôle du repère du robot, installateur Inno Setup, essai d'installation, publication GitHub Releases.

## Preuves visuelles (v1.0.7)

Les captures ci-dessous sont celles de la documentation, toutes produites par le jeu ou relues depuis le jeu. Elles servent de référence pour juger l'interface mieux qu'une description.

![Menu principal v1.0.7](captures/v1.0.7-menu.png)

*Le menu principal : « Nouveau monde », puis « Multijoueur » juste dessous, « Mondes », « Réglages / Quitter », « Crédits ». Le panorama est un vrai monde voxel. La version est rappelée en bas à gauche.*

![Écran Multijoueur](captures/v1.0.7-multijoueur.png)

*L'écran Multijoueur en v1.0.7 : « Créer un serveur » était grisé et « Bientôt disponible. » s'affichait. Depuis l'étape 2, « Créer un serveur » ouvre « Héberger » et « Rejoindre » ouvre l'écran d'adresse.*

![Écran de crédits](captures/v1.0.7-credits.png)

*Les crédits : conception et code, remerciements, musique et bruits, textures, police et créatures, outils libres, et la mention d'originalité. Un test unitaire et le scénario `credits` vérifient que les noms et les outils restent cités.*

![Boussole et HUD](captures/v1.0.7-boussole.png)

*La boussole en ruban : graduations, nord, icônes, nom et distance du phare (« Phare de Belrene · 309 m »), flèche au bord. En bas, la barre d'objets.*

![Écran de chargement](captures/v1.0.7-chargement.png)

*L'écran de chargement au lancement : scène de nuit, phare, logo, barre de laiton et astuce. La barre suit le vrai travail (colonnes et banque de sons) et ne recule jamais.*

![Rayons et vitraux en jeu](captures/v0.15.0-rayons.png)

*En jeu : rayons colorés à travers les vitraux, lumière volumétrique, pierres de veille. Ce que montrent les captures de gameplay ne peut pas être vérifié par une simple assertion : il faut le regarder.*

**Ce que ces images prouvent** : le menu et les écrans sont atteignables et cohérents ; la boussole affiche une information utile et lisible ; les crédits rendent visible la contrainte d'originalité ; le chargement montre un vrai travail ; le gameplay rend la règle de lumière concrète. **Ce qu'elles ne prouvent pas** : la fluidité, l'absence de scintillement en mouvement, le rendu sur une autre carte ou l'ergonomie à la manette. Une capture est un instant, pas un test de performance.

## Nouveautés de la v1.1.0 (étape 3 « contenu »)

1. **Options de monde** — `OptionsMonde` et `Game::create_opts` transmettent à la création le mode paisible, difficile, l'encre douce ou absente, les journées courtes, la mort définitive et l'absence de ruines. Chaque option agit dans son module : `gen.rs` et `world.rs` (pas de vestiges ni de hameaux), `mobs.rs` (bêtes hostiles filtrées ou plafond augmenté), `meteo.rs` (hauteur et densité de l'encre), `survie.rs` (faim et mort définitive), `phares.rs` et `carnet.rs` (phares et lieux ignorés). L'écran de création gagne sept cases à bascule qui s'excluent logiquement (Paisible / Difficile, Encre douce / Sans encre).
2. **Album photo et cadres** — `src/album.rs` liste, supprime et encadre les PNG de `mondes/photos` ; l'onglet Album du carnet charge la photo dans l'atlas d'interface et l'affiche en 224×126. « Encadrer » consomme un bloc `CADRE` (2 planches, 1 verre), le pose sur le mur visé et retient `(position, nom de la photo)` dans `Meta.cadres`. *Limite* : le bloc affiche une marine de nuit générique ; projeter la photo choisie sur le bloc reste à faire.
3. **Balises de carte** — la page Carte dessine jusqu'à 64 balises nommées, les pose à la position du joueur (touche B puis « Poser » ou Entrée) et retire la dernière (« Suppr. »).
4. **Composeur de carillons** — la page Chant propose seize temps, un clic par note, quatre timbres, l'écoute (`Sfx::Note` toutes les 0,32 s), l'effacement, le partage et le chargement par `mondes/melodie.txt` et par code `FANAL-MEL-1-<timbre>-<16 notes hex>`. C'est une grille personnelle, distincte des carillons posés dans le monde.
5. **Phare constructible** — `FOYER` devient artisanable (8 briques de roche, 2 éclats, 1 lentille) et conserve son comportement de rallumage : 4 éclats, foyer allumé, phare ajouté à `meta.phares`, zone protégée et point de voyage.

## Nouveautés et corrections de la v1.0.7

1. **État joueur séparé** — `src/joueur.rs` (181 lignes) contient désormais avatar, sac, main, équipement, santé, faim, souffle, encre, minage, truelle, optique, chant, plan du hameau et gestes. `Game` tient `joueurs: Vec<Joueur>` et `local` ; `ajouter_joueur()`, `joueur(i)` et `joueur_mut(i)` permettent un accès explicite. Le code solo reste compatible grâce à `Deref`/`DerefMut` vers `joueurs[local]` : `g.pl`, `g.inv`, `g.hp` désignent le joueur actif. `Game::save` écrit le joueur 0 (hôte) dans `Meta`, sans changer le format des mondes existants.
   - *Pourquoi c'est bien* : la séparation a été faite avant le réseau, quand les champs étaient encore faciles à déplacer ; le compilateur a servi de filet. Le scénario `coop` vérifie qu'un second joueur est bien distinct et que le solo n'est pas touché.
   - *Limite assumée* : `Deref` cache le joueur actif. Le code multi-joueurs devra utiliser `joueurs[i]` explicitement, sinon une règle écrite pour le solo modifiera silencieusement le premier joueur.
2. **Bouton et écran Multijoueur** — « Multijoueur » sous « Nouveau monde » dans le menu titre, ouvrant `Screen::Multiplayer` : « Créer un serveur » désactivé, « Bientôt disponible. », « Le monde solo reste solo. », retour par bouton ou Échap. L'outil `--menu --ecran multijoueur` capture cet écran ; le scénario `coop` (16 vérifications) couvre le parcours.
   - *Pourquoi c'est bien* : l'entrée existe sans mentir sur l'état du réseau ; le solo n'est jamais modifié par cet écran.
3. **Documentation et README réécrits avec captures** — toutes les pages (`README.md`, `docs/ARCHITECTURE.md`, `docs/TESTS.md`, `docs/CONTRIBUTING.md`, `docs/GLOSSAIRE.md`, `docs/TODO.md`, ce rapport) expliquent désormais le jeu et le code avec des captures et des raisons, pas seulement des listes de fichiers. Sept captures v1.0.7 ont été ajoutées (`captures/v1.0.7-*.png`, 960×540).
   - *Pourquoi c'est bien* : un lecteur découvre le menu, la création, les réglages, la boussole et le chargement avant d'installer le jeu ; un contributeur comprend pourquoi `Frame`, les arènes ou le format de sauvegarde sont ainsi faits.
   - *Limite* : les captures de gameplay anciennes datent de versions antérieures ; elles restent représentatives du rendu, mais pas de chaque détail d'interface de la v1.0.7.

## Ce qui a été corrigé depuis le rapport initial (v1.0.3)

1. **Licence, métadonnées, documentation** — `LICENSE` (MIT) présente ; `Cargo.toml` complété (`license`, `authors`, `repository`) ; dépôt corrigé vers `RudyOfficiel/Fanal-Voxel`. Section « Développer », dossier `docs/` et rapport remis à jour ; en v1.0.7, documentation enrichie de captures et d'explications.
2. **Formatage et Clippy** — `cargo fmt --all` appliqué à tout le dépôt ; diagnostics Clippy traités (constantes `PI`/`TAU`…, `is_some_and`, `contains` sur les plages, boucles et tranches simplifiées, code mort supprimé). Lints conservés et justifiés : `too_many_arguments` (`Cargo.toml`), `dead_code` des identifiants de blocs et de l'atlas (numéros stables des sauvegardes), variantes d'ingrédients, et `cfg_attr(not(feature = "robot"), allow(dead_code))` dans `src/main.rs`. Les deux configurations compilent sans avertissement avec `-D warnings`.
3. **Sauvegardes durcies** — `save::remplacer` remplace un fichier existant par renommage avec cinq essais espacés, puis repli par copie qui écrase la destination (Windows peut refuser `rename` si un antivirus tient le fichier ouvert) ; `save::ecrire_atomique` écrit `<fichier>.tmp`, force l'écriture disque (`sync_all`) puis remplace. `Store::read` refuse une colonne hors de sa région ou de longueur invalide ; `Store::decode` n'accepte que les étiquettes `0` (`Uni`) et `1` (`Dense` avec remplissage nul), exige la taille exacte et refuse tout octet en trop. Une colonne illisible est retirée de la carte en mémoire, la région est marquée sale et **réécrite tout de suite** sans elle. Un fichier de région abîmé est mis de côté (`.corrompu`). Les tests de corruption couvrent ces cas.
4. **Rendu GPU, mémoire limitée** — réserves initiales réduites de 192 Mio à 16 Mio (`quads`) et de 240 Mio à 32 Mio (`detail`) ; les arènes `quads` et `detail` grandissent par copie du tampon côté carte (`copy_buffer_to_buffer`, décalages conservés, `bg1` reconstruit pour `quads`) ; les limites demandées sont bornées à celles de la carte (`max_buffer_size` ≤ 256 Mio, stockage ≤ 192 Mio, texture ≤ 8192) et une carte sous 4 Mio de tampon est refusée avec un message clair. `Renderer::upload` fait jusqu'à trois essais, libère les allocations partielles, et en cas d'échec définitif n'insère jamais une section à moitié : l'incident est signalé par un toast et journalisé. Variable `FANAL_ARENE_ESSAI=1` pour éprouver la croissance.
5. **Défaut `hameau` / `anciens`** — le joueur est reposé au sol avant la sauvegarde de fin ; `anciens` relit le monde sans écart de position.
6. **Écrans de chargement** — le lancement du `.exe`, la création et l'ouverture d'un monde passent par un écran dédié (`src/chargement.rs`) : scène de nuit au phare, logo, barre de laiton qui suit le vrai travail (banque de sons synthétisée dans un fil, colonnes du monde via `World::charge`) sans jamais reculer, durée minimale, tenue et fondu enchaîné. Trois tests unitaires couvrent la progression et les textes ; le scénario `chargement` couvre les trois parcours par de vrais clics.
7. **Écran de crédits et boussole** — écran de crédits accessible depuis le menu titre et depuis la pause, textes rassemblés dans `src/credits.rs`, retour par « Retour » ou Échap ; couvert par un test unitaire et le scénario `credits`. La boussole du HUD devient un ruban d'encre et de laiton lisible : fond et liserés fondus aux extrémités, graduations tous les 5°, points cardinaux dont le nord doré, icônes de phares éteints ou allumés et de point de retour, flèche au bord quand la tour éteinte visée approche du bord ou sort du ruban, nom et distance du prochain phare éteint ; le bandeau du Léviathan est descendu pour ne pas la chevaucher.

## Ce qui reste à traiter

### P0 — fiabilité

1. **Perte de périphérique ou mémoire GPU : sortie propre faite, recréation à chaud à faire** — `Renderer` capture `DeviceLost`, `OutOfMemory` et les erreurs de validation wgpu ; la partie est sauvegardée, `plantage.log` écrit, une boîte d'erreur s'affiche sous Windows et le jeu quitte. Les erreurs de surface sont reconfigurées, avec sortie propre après 5 échecs. Il reste à recréer entièrement `Renderer` et la surface pour reprendre la partie sans la fermer.
2. **Essai sur une vraie carte modeste** — les arènes ont été éprouvées sous llvmpipe (processeur) et en croissance forcée, pas encore sur une carte intégrée physique ou une carte à 2–4 Go. Un essai `base` + `nef` avec `FANAL_ARENE_ESSAI=1` sur une telle machine reste à faire.

### P1 — qualité et fiabilité

3. **Objet-dieu `Game`, à moitié dégonflé** — environ 60 champs `pub` dans `src/game.rs`, comportement réparti sur 17 fichiers (`mobs.rs`, `game.rs`, `survie.rs`, `nef.rs`, `leviathan.rs`, `optique.rs`, `meteo.rs`…). L'état d'un joueur est maintenant isolé dans `Joueur` (`src/joueur.rs`), ce qui est un progrès réel, mais le monde, les entités et les règles restent dans `Game` : toute règle peut lire et écrire n'importe quel état. À découper par sous-objets possédés (monde, entités, néfs, chantier, ciel, effets), en commençant par le plus indépendant, sans toucher aux sauvegardes.
4. **Fichiers et fonctions géants** — `src/app.rs` (2 937 lignes : menus, HUD, mode photo, réglages, mondes, icônes, réseau, options de création), `src/render.rs` (2 398 lignes : création GPU, passes, captures), `src/game.rs` (2 494 lignes), `src/tests.rs` (5 572 lignes), `textures::paint`, `tools::run` (1 037 lignes). La compilation reste rapide, mais la lecture et la revue en souffrent, et les conflits de fusion deviennent probables sur `app.rs` et `tests.rs`.
5. **Scénarios du robot en CI** — le job `fumee-robot` lance maintenant `coop`, `base` et `multi` sous Ubuntu avec Xvfb et Vulkan logiciel à chaque pull request et sur `main`. Les écrans Windows et les scénarios 3D lourds (`nef`, `hameau`, `photo`) restent hors CI.
6. **Tests unitaires à étendre** — 11 tests couvrent les sauvegardes, l'état des écrans de chargement et les textes des crédits ; recettes, inventaire, `seed_from`, génération, touches et transformations ne sont vérifiés que par des scénarios avec rendu.
7. **État global non borné** — `ruins::CACHE` n'est jamais purgée (croît avec le nombre de graines vues) ; `touches::NOMS` est un statique mutable.
8. **Verrous empoisonnables** — `.lock().unwrap()` répété (`src/world.rs`, `src/ruins.rs`, `src/save.rs`) : une panique dans une tâche de fond fait ensuite paniquer le jeu.
9. **`view_calls` non plafonné** — l'écriture des instances (`view_ents`) est plafonnée à 8 192 dans `src/render.rs`, la liste `view_calls` ne l'est pas.
10. **`FANAL_API=logiciel` limité à Windows** — le repli logiciel force DirectX 12 ; sous Linux, llvmpipe (Vulkan) sert d'adaptateur de test, mais le jeu n'offre pas de repli équivalent.
11. **Multijoueur : suite du chantier** — l'étape 2 a livré le pas fixe, l'autorité de l'hôte, le réseau local avec `std::net`, les écrans « Héberger » / « Rejoindre », la synchronisation des avatars, des sacs, de l'heure, des phares, des blocs, des créatures et bêtes, des conteneurs, des néfs, des carillons, des chantiers et de la progression des hameaux, la découverte des hôtes, et le scénario `multi` à deux robots et un troisième invité (44 vérifications). Restent le jeu en ligne, le choix des droits des invités et les essais sur deux PC physiques.

### P2 — finitions

12. **Restes macOS** — `src/save.rs` (Application Support), commentaires Metal/macOS dans `src/render.rs` et `src/main.rs`, alors que le projet est Windows uniquement (et Linux pour le développement).
13. **Captures lourdes** — `captures/` pèse environ 169 Mo après l'ajout des sept captures v1.0.7 (dont celles de gameplay, anciennes et volumineuses). Convertir en WebP ou ne garder que les images clés allégerait le clone.
14. **Démarrage** — la banque de sons est désormais synthétisée dans un fil derrière l'écran de chargement, mais reste entièrement calculée même son coupé ; `panorama()` recrée un `World` et son pool de tâches au démarrage et à chaque retour au menu.
15. **`tools.rs` mêle les rôles** — mise en scène des captures (~600 lignes), lanceur de tests, mesures.
16. **Accessibilité** — texte français codé en dur, police pixel unique de 7 px, trois tailles d'interface, souris non réassignable, pas de manette, pas de sous-titres de sons.
17. **Boucle de rendu** — `ControlFlow::Poll` et redessin permanent : consommation élevée si la synchronisation verticale est désactivée.
18. **Outils de projet** — pas de `rust-toolchain.toml` ni d'`.editorconfig`.
19. **Lien de téléchargement hors ligne** — le README pointe vers `../../releases/latest/…`, valable seulement sur GitHub ; c'est désormais précisé dans le README, mais le lien reste relatif à GitHub.
20. **Album photo : afficher la photo choisie dans le bloc Cadre** — l'album, le bloc `CADRE` et `Meta.cadres` existent, mais le bloc affiche encore une marine de nuit générique. Projeter la photo choisie sur la face du bloc demanderait une passe de rendu ou une texture dédiée.

## Risques et recommandations, dans l'ordre

1. **Gérer `DeviceLost` / `OutOfMemory`** : sortie propre avec message, puis recréation du `Renderer` et de la surface. C'est le seul risque de plantage matériel encore silencieux, et il augmente avec le nombre de PC visés.
2. **Lancer un scénario du robot sur chaque pull request** (Windows, `FANAL_API=logiciel`, ou llvmpipe sous Linux ; `--test base` puis `--test coop`). La v1.0.7 montre que les écrans et l'état joueur bougent vite : un test de fumée éviterait qu'un menu cassé n'arrive sur `main`.
3. **Essayer le jeu sur une vraie carte modeste** avec `FANAL_ARENE_ESSAI=1`, pour confirmer la croissance des arènes sur un pilote réel.
4. **Multijoueur** : la synchronisation de l'étape 2 est en place et couverte par `multi` (44 vérifications) ; reste le jeu en ligne, le choix des droits des invités et les essais sur deux PC physiques. Rejouer `multi` et `coop` à chaque changement et ne pas ajouter de bouton actif sans scénario réseau.
5. **Découper progressivement** `Game`, `app.rs`, `render.rs`, `tools.rs`, avec les tests unitaires et les scénarios comme filet. Commencer par `Game` (monde, entités) pour préparer le réseau, puis `app.rs`.
6. **Borner les caches, remplacer les `.lock().unwrap()`**, plafonner `view_calls`.
7. **Finitions** : alléger `captures/`, retirer les restes macOS, compléter les tests unitaires, documenter le repli logiciel.
8. **Documentation** : renouveler les captures de gameplay anciennes lors d'une prochaine version visible (les captures v1.0.7 couvrent les écrans modifiés) ; ajouter la nouvelle capture au README quand un écran change, avec l'outil `--menu`.

## Conclusion

La v1.0.7 ne change pas seulement le menu : elle prépare le multijoueur en séparant l'état d'un joueur, sans casser le solo ni les sauvegardes, et elle rend ce chantier visible et honnête dans l'interface. En parallèle, le dépôt a maintenant une documentation illustrée qui montre le jeu réel (menu, Multijoueur, crédits, boussole, chargement, rayons) et explique les choix techniques qui rendent ces écrans possibles : `Frame`, arènes GPU, sauvegardes atomiques, robot de test.

Les points de fiabilité déjà traités (licence, métadonnées, formatage, Clippy, CI de PR, tests Windows, sauvegardes strictes, arènes qui grandissent et signalent leurs échecs, écrans de chargement, crédits, boussole) tiennent toujours. L'étape 2 du multijoueur ajoute un réseau local réel, l'autorité de l'hôte et un scénario à deux robots, sans casser le solo ; l'étape 3 « contenu » (v1.1.0) ajoute les options de monde, l'album photo, les balises, le composeur de carillons et le phare constructible, couverts par le scénario `contenu`. Les risques restants sont connus et listés dans [docs/TODO.md](docs/TODO.md) : reprise GPU, essai sur une vraie carte modeste, taille de `Game` et des fichiers, jeu en ligne. Aucun ne remet en cause le fonctionnement actuel du jeu sur une machine disposant d'un adaptateur graphique conforme ; les prochains pas utiles sont l'affichage de la photo choisie dans le cadre, les essais sur une carte modeste et deux PC physiques.
