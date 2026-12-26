# Architecture de FANAL

Ce document décrit comment le jeu est construit : boucle principale, modules, monde voxel, rendu, sauvegarde, tests. Pour les commandes de compilation et de lancement, voir la section « Développer » du [README](../README.md#développer). Pour les défauts connus et les chantiers, voir [TODO.md](TODO.md) et le [rapport d'analyse](../RAPPORT-ANALYSE.md).

## Vue d'ensemble

- **Un seul binaire Rust** : la crate `fanal` (édition 2021), ~36 600 lignes dans `src/` (dont 4 440 de tests), 44 fichiers `.rs` et 8 shaders WGSL.
- **Bibliothèques** : `wgpu` 24 (rendu Vulkan / DirectX 12), `winit` 0.30 (fenêtre et entrées), `glam` (mathématiques), `cpal` (sortie audio), `serde` / `serde_json` (sauvegarde), `flate2` (compression des régions), `png` (captures), `rustc-hash`, `pollster`, `bytemuck`.
- **Aucun contenu externe** : textures, police, sons, modèles de créatures, icônes et interface sont générés par le code au démarrage.
- **Cible** : Windows 10/11 64 bits (Vulkan ou DirectX 12). La CI et l'installateur ne construisent que pour Windows. Linux compile pour le développement (`libasound2-dev` requis) ; macOS n'est plus pris en charge.
- **Fonctionnalité de compilation `robot`** : ajoute les scénarios de test et les outils en ligne de commande (`src/tests.rs`, `src/tools.rs`). Elle est absente du jeu livré.
- **Données du joueur** : un dossier `mondes`, voir [Sauvegarde](#sauvegarde).

## Flux principaux

```
                événements winit (clavier, souris, fenêtre)
                              │
                              ▼
src/main.rs (Main, Win) ──► src/input.rs (Input)
       │                        │
       │                        ▼
       │             src/app.rs : App::tick
       │               ├─ écrans (titre, mondes, création, réglages, commandes, pause, chargement)
       │               ├─ mode photo
       │               ├─ src/audio.rs (sons demandés par la partie)
       │               └─ si une partie est en cours :
       │                    src/game.rs : Game (règles, monde, joueurs, entités…)
       │                        ├─ src/world.rs : colonnes, lumière, tâches de fond
       │                        ├─ src/mesh.rs  : maillage → Renderer::upload
       │                        └─ Game::frame() → Frame (caméra, ciel, entités, UI)
       │                        │
       ▼                        ▼
src/render.rs : Renderer::draw(&Frame) ──► image (wgpu) ──► surface / capture PNG
```

Par image :

1. `main.rs` remplit `Input` avec les événements de la fenêtre et calcule `dt`.
2. `App::tick(&mut r, &inp, dt, w, h) -> Frame` fait avancer l'état (menus, partie, interface) et décrit l'image à dessiner.
3. `Renderer::draw(&f, w, h, Some(&view))` dessine la `Frame` dans la surface.
4. `Input::end()` efface les impulsions (touches pressées, clics, molette) pour l'image suivante.
5. **F2** ou le clic du mode photo déclenche `Renderer::capture()` puis l'écriture d'un PNG dans `mondes/photos`.

Le harnais de test (`--features robot`) appelle exactement `App::tick` et `Renderer::draw` avec un `Input` rempli par le code : les scénarios passent par les mêmes chemins que le joueur.

## Boucle principale (`src/main.rs`)

- `Main` implémente `ApplicationHandler` de winit : création de la fenêtre et de la surface dans `resumed`, lecture des événements dans `window_event` / `device_event`, rendu dans `about_to_wait` / `RedrawRequested`.
- `Win` possède la fenêtre, la surface, le `Renderer` et l'`App`.
- La boucle tourne en `ControlFlow::Poll` et redemande une image en continu.
- La configuration de surface utilise la synchronisation verticale si `reglages.json` la demande (`auto` sinon), `desired_maximum_frame_latency: 2`.
- Un hook de panique écrit `plantage.log` à la racine des données (`src/main.rs:297-302`). Les erreurs de démarrage (aucune carte compatible, échec de périphérique) sont aussi écrites dans ce fichier.
- En release Windows, `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` masque la console. En debug, elle reste ouverte.
- `std::process::exit(0)` en fin de `main` : les mondes sont déjà enregistrés, on n'attend pas la carte graphique.

## Application et écrans (`src/app.rs`)

- `Screen` : `Title`, `Worlds`, `Create`, `Settings`, `Keys` (liste des commandes), `Credits`, `Multiplayer`, `Play`, `Pause`, `Loading`.
- `Settings` : champ de vision, sensibilité, rayon de chargement (`radius`, 11 par défaut), taille de l'interface (`scale`), synchro verticale, ombres, plein écran, volumes, musique, balancement de la vue, touches réassignées. Lus et écrits dans `mondes/reglages.json` (`Settings::load`, `Settings::store`).
- `App` tient aussi : l'écran courant, la partie en cours (`Option<Game>`), l'atlas de l'interface, le mode photo (`Photo`), les vignettes de mondes, l'état de la capture (`shot`), la file des sons à jouer.
- `panorama()` crée un petit `World` pour l'arrière-plan du menu titre.
- `App::new_en_chargement` (lancement réel, appelé par `src/main.rs`) affiche d'abord `Screen::Loading` : la banque de sons est synthétisée dans un fil (`banque`), le panorama du menu se charge derrière l'écran, puis le fondu de sortie passe à `Title`. `App::new` reste synchrone pour les outils et les scénarios du robot.
- `App::finish()` (appelé à la sortie, y compris Cmd+Q) enregistre la partie.
- `Screen::Credits` affiche l'écran de crédits, dont tous les textes sont dans `src/credits.rs` (titre, rubriques, mention) ; il s'ouvre depuis le menu titre et depuis la pause. « Retour » ou Échap revient à l'écran d'origine ; ouvert depuis la pause, le monde reste figé.
- `Screen::Multiplayer` s'ouvre par le bouton « Multijoueur » du menu titre, sous « Nouveau monde ». Il montre « Créer un serveur » (désactivé pour l'instant), « Bientôt disponible. » et « Retour » ; Échap ou « Retour » ramène au menu titre. Aucun monde solo n'est créé ni modifié ; la création de serveur viendra à l'étape suivante.
- Le rendu de l'interface (menus, HUD, sac, carnet, troc…) produit des sommets `UV` 2D ajoutés à la `Frame` ; ils sont dessinés par le shader `ui.wgsl` avec l'atlas `ui.rs` (police + icônes + vignettes).

### Écrans de chargement (`src/chargement.rs`)

- Trois moments : `But::Demarrage` (lancement du `.exe`, arrivée sur la scène du menu), `But::Creation` (nouveau monde) et `But::Ouverture` (monde existant rouvert, bouton « Jouer » ou « Reprendre »).
- `Chargement` porte la progression réelle (`cible`), la progression affichée lissée (`affiche`), la phase (`Monte`, `Tenue`, `Sortie`), la durée minimale (2,0 s au lancement, 1,4 s pour un monde), la tenue (0,28 s) et le fondu de sortie (0,7 s). `avancer(dt, travail, pret)` fait suivre le vrai travail (banque de sons et colonnes du monde au lancement, `World::charge` pour un monde), sans jamais reculer et en plafonnant la barre sous 100 % tant que tout n'est pas prêt.
- `dessiner(ui, ch, alpha)` compose la scène de nuit (ciel dégradé, étoiles, lueur et brume à l'horizon, mer, rivage, phare et faisceau, braises), le logo FANAL, le nom du monde, la barre de laiton avec son reflet, le message d'étape, une astuce et le pied de page. `alpha` sert au fondu enchaîné.
- `App::lancer_creation` et `App::lancer_ouverture` construisent le vrai `Game` puis passent en `Screen::Loading` ; `App::tick_chargement` fait avancer `Game::update` et `Game::frame` (les envois GPU se terminent), exige `charge >= 0,999`, `ready` et quelques images de calme ; `finir_chargement` passe à `Title` ou à `Play`. Pendant la sortie, le menu (lancement) ou le HUD (monde) est dessiné sous l'écran qui s'efface.

## Une partie : `Game` et `Meta` (`src/game.rs`)

- **`Meta`** (`src/game.rs:22`) : tout ce qui est sauvegardé dans `monde.json` — nom, graine, mode créatif, heure, position, orientation, inventaire, mains, point de réapparition, vie, faim, objets au sol, coffres, fourneaux, phares et lieux découverts, néfs, bêtes, Léviathan, hameaux rallumés, lanternes célestes, chantiers, trocs, étapes du carnet, carte… Les champs récents portent `#[serde(default)]` pour relire les anciens mondes.
- **`Game`** (`src/game.rs:107-215`) : l'état vivant d'une partie (monde, `joueurs`, entités, particules, effets, sons, ciel, interface locale…). Une soixantaine de champs, presque tous `pub`.
- **Joueurs (`src/joueur.rs`)** : `Joueur` rassemble tout l'état propre à un joueur — avatar `pl`, sac `inv`, case tenue `sel`, équipement `equipped`, santé, faim, souffle, encre, main, panneau ouvert, barque ou nef, mort, minage en cours `breaking`, truelle, optique, chant, plan du hameau et gestes annulables `gestes`. `Game` tient la liste `joueurs: Vec<Joueur>` (le premier est l'hôte) et le numéro `local` du joueur contrôlé par cette machine. Tant que le jeu reste solo, `Game` implémente `Deref` et `DerefMut` vers `joueurs[local]` : `g.pl`, `g.inv`, `g.hp`… désignent donc le joueur actif sans changer le code existant. Le code multi-joueurs passe par `g.joueurs[i]`, `g.ajouter_joueur()`, `g.joueur(i)` ou `g.joueur_mut(i)`.
- `Game::create` crée un monde neuf, `Game::open` ouvre un monde existant, `Game::save` remplit `Meta` avec l'état du joueur 0 (l'hôte, format solo actuel) puis écrit `monde.json` (fichier `.tmp`, `sync_all`, puis remplacement par `save::remplacer`), `Game::frame` construit la `Frame`.
- **Le comportement est réparti par domaine** : plusieurs modules ajoutent des méthodes à `Game` (`impl Game` dans `survie.rs`, `mobs.rs`, `nef.rs`, `leviathan.rs`, `optique.rs`, `chant.rs`, `equerre.rs`, `gobe.rs`, `barque.rs`, `phares.rs`, `hameaux.rs`, `truelle.rs`, `retour.rs`, `carnet.rs`, `inv.rs`, `celeste.rs`, `ruins.rs`…). C'est le point à surveiller avant d'ajouter une fonctionnalité : tout le monde peut toucher tout l'état (voir [TODO.md](TODO.md)).

## Le monde voxel (`src/world.rs`, `src/gen.rs`, `src/mesh.rs`)

### Découpage

- `CS = 32` : côté d'une section (32×32×32 blocs).
- `H = 256` : hauteur du monde ; `NS = 8` sections par colonne ; `VOL = 32×32×256` par colonne.
- Une **colonne** `(x, z)` (`Column`, `src/world.rs:59`) contient : `blocks` et `light` (chacun `Secs = [Sec; 8]`), `tint` (64 teintes de biome), `stage` (`Wait`, `Gen`, `Lighting`, `Lit`), `rev` (révision), `dirty` / `urgent` (sections à remailler), compteurs `mesh_req` / `mesh_got`, `modified` (à sauvegarder).
- Un **bloc** tient sur 16 bits : bits 0-7 identifiant, bits 8-15 métadonnées (orientation, forme, état) — `src/blocks.rs`.
- Une **section** (`Sec`, `src/world.rs:16`) est soit `Uni(u16)` (une seule valeur partout), soit `Dense(Arc<Vec<u16>>)` (32 768 valeurs partagées par comptage de références). Modifier une section dense la dédouble automatiquement (copie au premier changement).
- L'index dans une section est `li(x, y, z)` (`src/world.rs:74`). Les tableaux de sections sont indexés par `(x, z, section)` côté rendu.
- La lumière est stockée à part (RVB) et recalculée par boîtes locales (`LightBox`, `src/world.rs:504`) ; la constante `SKY` (`0xF000`) est la lumière par défaut : canal du ciel à 15, canaux de bloc à 0 (le ciel occupe les bits 12-15, les trois canaux de couleur les bits 0-11).

### Tâches de fond

- `World` (`src/world.rs:112`) tient les colonnes en mémoire (`FxHashMap<(i32, i32), Column>`), le magasin de sauvegarde (`Arc<Store>`), une file priorisée et un canal de résultats.
- `n = (cœurs disponibles − 4).clamp(2, 12)` tâches de fond (`src/world.rs:145`) exécutent les `Job` :
  - `Gen(x, z)` : génère ou relit une colonne (`store.get` d'abord, sinon `gen.column`) ;
  - `Light(x, z, 9 sections, rev)` : recalcule la lumière d'une colonne et de son voisinage ;
  - `Mesh(x, z, section, Input, rev)` : construit la géométrie d'une section (`mesh::build`) ;
  - `Far(x, z)` : construit une tuile de terrain lointain (`mesh::far_tile`, 256 blocs, pas de 8).
- Les résultats reviennent par le canal (`Done`) et sont appliqués sur le fil principal, ce qui limite les accès concurrents : la file est un `BinaryHeap` protégé par `Mutex` + `Condvar`, avec une priorité par travail.
- Les maillages prêts sont placés dans `world.meshes`, vidés par `App::tick`, puis envoyés à `Renderer::upload`.
- Un compteur `inflight: [usize; 4]` suit les travaux en cours par catégorie (`Gen`, `Light`, `Mesh`, `Far`) ; les tuiles lointaines sont limitées à 6 en vol.
- `World::charge` (0..1) donne la fraction des colonnes du rayon entièrement prêtes (générées, éclairées, maillées) : c'est l'avancement lu par les écrans de chargement de monde.
- Quand une colonne sort du rayon de chargement, elle est déchargée et signalée dans `world.unloaded` pour libérer sa géométrie GPU ; `new_tints` fait de même pour les teintes.

### Maillage (`src/mesh.rs`)

- `mesh::build(&Input) -> MeshOut` transforme une section en six listes de géométrie : `quads` (faces opaques compactées et fusionnées), `cut` (découpes / transparence), `phase` (feuillages animés), `detail` (sommets détaillés), `fluff` (herbes, feuillages), `water` (eau), plus `dirs` (occlusion par direction) et les drapeaux `sky` / `vit`.
- Deux formats de sommets : `VO` 16 octets (quads en mémoire de stockage, lus par `voxel.wgsl` / `water.wgsl`) et `DV` 16 octets (détails, détaillés) ; les entités utilisent `EV`.
- `far_tile` construit la grille de hauteurs du terrain lointain (`FAR_TILE = 256`, `FAR_STEP = 8`).

### Génération (`src/gen.rs`, `src/ruins.rs`, `src/hameaux.rs`)

- Tout est déterministe à partir de la graine (`seed_from`, texte → u32) : `Gen::surf(x, z)` donne la surface (hauteur, biome, etc.), `Gen` produit les colonnes (relief, 9 biomes, océans, rivières, grottes et leurs 4 milieux, filons, arbres, îles suspendues).
- `ruins.rs` place les vestiges des Veilleurs (phares éteints, caveaux, autels, épaves, temples noyés…) et garde un cache en mémoire (`CACHE`).
- `hameaux.rs` gère les hameaux, leurs lampadaires, leurs habitants et le chantier de reconstruction.
- `meteo.rs` (pluie, neige, orages) et `celeste.rs` (lanternes célestes) ne dépendent que de la graine et de l'heure : rien à simuler ni à sauvegarder.

## Rendu (`src/render.rs` et `src/shaders/`)

### Initialisation

- `Renderer::instance()` choisit le moteur : `FANAL_API=dx12` ou `FANAL_API=logiciel` force DirectX 12 (avec l'adaptateur logiciel pour `logiciel`, ce que fait la CI Windows) ; sinon les moteurs principaux (Vulkan / DirectX 12 / Metal).
- `Renderer::new` demande un adaptateur haute performance compatible avec la surface, puis un périphérique avec des limites jamais supérieures à celles de la carte : `max_storage_buffer_binding_size` ≤ 192 Mio, `max_buffer_size` ≤ 256 Mio, `max_texture_dimension_2d` ≤ 8192. Une carte dont le tampon maximal fait moins de 4 Mio est refusée avec un message clair.
- Ressources créées au démarrage :
  - textures de blocs procédurales (`textures::build`) en deux tableaux de textures (albédo + émission), texture de teintes 256×256 ;
  - carte d'ombre 2048×2048 sur 3 cascades, texture des vitraux (1024×1024, 2 couches) ;
  - cibles de rendu : scène MSAA 4×, HDR, profondeurs, cible de volumes, chaîne de flou lumineux (bloom), image LDR, atlas d'interface ;
  - **arènes** (`Arena`, `src/render.rs`) : allocateur « premier ajusté » avec fusion des trous, libérées à l'unité (`Range`). Trois arènes : `quads` (stockage, 16 o, réserve initiale 1 M d'entrées = 16 Mio, plafond `storage/16`), `detail` (sommets, 16 o, réserve initiale 2 M = 32 Mio, plafond `max_buffer_size/16`), `models` (sommets `EV`, réserve initiale 2^19, plafond `max_buffer_size/taille(EV)`) ; `MAX_SEC = 16384` emplacements de sections. Les trois **grandissent** : `quads` et `detail` par copie du tampon côté carte (`copy_buffer_to_buffer`), ce qui garde tous les décalages valides, puis `bg1` est recréé pour `quads` ; `models` est réallouée depuis les copies processeur (`grow_models`).
- **Contrôles mémoire** : `Renderer::upload` vérifie chaque allocation ; si une arène est pleine, elle grandit et la section est réessayée (trois essais). En cas d'échec définitif (limite de la carte atteinte, plus d'emplacement de section), la section n'est **pas** insérée à moitié : l'incident est signalé (`prendre_incidents`, toast + `plantage.log`). La variable `FANAL_ARENE_ESSAI` réduit les réserves initiales à 64 entrées pour éprouver la croissance sur un petit adaptateur (llvmpipe).

### La `Frame`

`Frame` (`src/render.rs:87`) est le contrat entre logique et rendu : caméra, temps, ciel, lanterne, lampes, bêtes lumineuses, eau, météo, exposition, encre, dégâts, coupure du lointain, balises, instances d'entités (`ents`), entités de la vue extérieure (`view_ents`), particules, sommets d'interface (`ui`), givre. `Game::frame` la remplit côté jeu ; `App::tick` y ajoute l'interface.

### Ordre des passes (`Renderer::draw`)

1. **Ombres** : trois cascades, calées au texel près sur le monde, puis couleur des vitraux sur la lumière du soleil.
2. **Scène opaque** multi-échantillonnée : blocs (`voxel.wgsl`), entités, particules ; main et objet tenu devant, avec tranche de profondeur réservée.
3. Résolution de profondeur (`z`) et copie de la scène dans la cible HDR (`copie`).
4. **Eau** (`water.wgsl`) : réflexion et réfraction à partir de la scène copiée.
5. **Volumes** (`volumes`) : brume et rais lumineux.
6. **Flou lumineux** : seuil (`seuil`), flou descendant (`flou bas`), flou remontant (`flou haut`).
7. **Final** : tonemap et étalonnage vers l'image LDR.
8. **Interface** (`ui.wgsl`) si des sommets sont présents.
9. **Copie à l'écran** (`ecran`), puis présentation.

Deux images au plus peuvent être en vol (`en_vol` ≤ 2) : au-delà, le fil principal attend la plus ancienne. `capture()` relit l'image LDR en PNG (`save_png`), `reduire()` fabrique les vignettes, `load_png()` relit les vignettes.

### Shaders

| Fichier | Rôle |
|---|---|
| `common.wgsl` | Structures partagées : `Globals` (matrices vue/projection, caméra, temps, brouillard…). |
| `light.wgsl` | Échantillonnage des ombres et des vitraux ; inclus dans `scene`, `water` et `voxel`. |
| `voxel.wgsl` | Blocs opaques et découpes : quads lus en mémoire de stockage, origines de sections, lumière, textures ; contient aussi la variante « carte d'ombre » (séparée par `// --- carte d'ombre`). |
| `water.wgsl` | Surface de l'eau, réflexion/réfraction de la scène. |
| `scene.wgsl` | Ciel : rayons par pixel, astres, nuages, aurores. |
| `entsh.wgsl` | Ombre des entités et des modèles. |
| `post.wgsl` | Post-traitement : copie, seuil et flou du bloom, tonemap final, blit. |
| `ui.wgsl` | Interface 2D texturée par l'atlas. |

## Contenu procédural

| Module | Ce qu'il fabrique |
|---|---|
| `textures.rs` | Toutes les textures 32×32 (albédo, relief, émission), peintes par code (`paint`, 698 lignes). |
| `audio.rs` | Banque de bruitages synthétisés au lancement (`Audio::muet` puis `Audio::installer` permettent de la préparer dans un fil derrière l'écran de chargement), `Mixer` pour ambiances et musique en direct, sortie `cpal` (f32 ou i16). |
| `sculpt.rs`, `models.rs` | Créatures sculptées en voxels de 1/16 de bloc, géométrie des objets (`EV`), icônes et objets tenus dessinés en logiciel. |
| `font.rs`, `ui.rs` | Police pixel maison (capitales 7 px, accents composés), atlas (police + icônes), primitives de dessin et thème. |
| `noise.rs` | Bruits procéduraux déterministes (bruit de gradient à hachage entier). |

## Entrées et touches

- `Input` (`src/input.rs`) : touches tenues et pressées, texte saisi, mouvement de souris, position de la souris, clics gauche/droit/milieu, molette, dernière touche brute (pour la page Commandes). `Input::end()` nettoie les impulsions en fin d'image.
- `touches.rs` traduit les touches physiques par leur **position** (ZQSD sur clavier français, WASD sur clavier américain) et applique les réassignations enregistrées dans `Settings`. Le jeu ne connaît que les touches d'origine ; la fenêtre traduit ce que la main presse.
- `src/main.rs` capture le curseur en jeu (`Confined`, repli `Locked`) et le libère dans les menus.

## Sauvegarde

### Emplacement (`save::root()`, `src/save.rs:157`)

1. `FANAL_MONDES` si la variable est définie ;
2. sinon, sous Windows, `mondes\` à côté de l'exécutable : `target\release\mondes\` en développement, ou `mondes\` à côté de `Fanal.exe` si le jeu est lancé sans installation ; une fois installé, `%LOCALAPPDATA%\Programs\Fanal\mondes` ;
3. un reste de code macOS pointe vers `~/Library/Application Support/FANAL` (voir [TODO.md](TODO.md)).

### Contenu

- `monde.json` par monde : `Meta` en JSON lisible (`serde_json`), écrit dans `monde.json.tmp` (avec `sync_all`) puis remplacé par `save::remplacer`. Avant chaque remplacement, le dernier `monde.json` lisible est recopié de la même façon dans `monde.json.bak` ; au lancement, un `monde.json` abîmé est restauré depuis cette copie (sinon le monde est ignoré et signalé dans `plantage.log`).
- `regions/r.X.Z.fnl` : régions de 16×16 colonnes (`X = x >> 4`, `Z = z >> 4`). Format binaire :
  - en-tête magique `FANALRG1` (8 octets) ;
  - puis, pour chaque colonne modifiée : `x` (i32), `z` (i32), `len` (i32), `data` (`len` octets) ;
  - `data` est un flux zlib qui contient les 8 sections (pour chacune : étiquette u16 `0` = `Uni` suivie de la valeur u16, ou `1` = `Dense` suivie d'un u16 nul puis de 32 768 u16) puis 128 u16 de teintes. Tout est en petit-boutiste.
- `Store` (`src/save.rs`) garde les régions chargées en mémoire (`Mutex<HashMap<…>>`) et ne réécrit que les régions modifiées (`flush`, `.tmp` puis `save::remplacer`). `save::remplacer` réessaie le renommage (`std::fs::rename` remplace bien un fichier existant sous Windows, mais peut échouer si un antivirus le tient ouvert), puis se replie sur une copie qui écrase la destination. Le décodage des colonnes est strict : étiquettes 0 ou 1 seulement, remplissage nul pour `Dense`, taille exactement attendue, aucun octet en trop, colonne rattachée à sa région. Un fichier de région illisible est mis de côté (`r.X.Z.corrompu`) ; une colonne refusée est retirée de la région et le fichier est réécrit immédiatement sans elle. Les incidents passent par `Store::prendre_erreurs` et sont affichés (toast) et journalisés (`plantage.log`) par `Game::update` et `Game::save`.
- `reglages.json` : réglages et touches (`Settings`).
- `photos/` : PNG enregistrés par **F2** ou le mode photo (`fanal_<horodatage>.png`).
- `plantage.log` : dernière panique, erreur de démarrage ou incident de sauvegarde.

## Tests et outils (`--features robot`)

- `src/main.rs` ne compile `mod tests;` et `mod tools;` qu'avec la fonctionnalité `robot` (`Cargo.toml`). Le jeu livré ne les contient pas ; la CI vérifie que le texte repère du robot est absent de l'exécutable publié.
- `src/tools.rs` analyse la ligne de commande (`--test`, `--capture`, `--perf`, `--fenetre`, `--sons`, `--icones`, `--carte`, `--biomes`, `--ruines`, `--menu`, `--chargement`…). Toute option inconnue rend le code 2.
- Tests unitaires sans GPU : `#[cfg(test)]` dans `src/save.rs` (format strict, quarantaine `.corrompu`, colonne retirée et disque réécrit, remplacement atomique répété), `src/game.rs` (`list_worlds_dans` : monde sain, monde restauré depuis `.bak`, monde illisible ignoré, journal), `src/chargement.rs` (barre monotone, durées minimales et tenue, textes et genre) et `src/credits.rs` (noms et outils cités). `cargo test --locked`.
- `src/tests.rs` contient le robot (`Bot`) et 25 scénarios nommés plus le « singe » aléatoire. `FANAL_MONDES` est obligatoire : le robot refuse de tourner sans dossier jetable.
- Détails, liste des scénarios et options : [TESTS.md](TESTS.md).

## Construction et intégration continue

- `Cargo.lock` fixe les versions ; la CI compile avec `--locked`.
- `.cargo/config.toml` : sous MSVC, bibliothèque C statique (`+crt-static`) pour que l'exécutable démarre sur un Windows neuf.
- `.github/workflows/ci.yml` (pull requests, push sur `main`, lancement manuel) : sous Ubuntu, `cargo fmt --all --check`, `cargo clippy --locked -- -D warnings` avec et sans `robot`, puis `cargo test --locked` ; sous Windows, `cargo test --locked --release` (dont les sauvegardes répétées) et `cargo build --release --locked`.
- `.github/workflows/paquets.yml` : sur tag `v*` ou lancement manuel → build `--release --locked --features robot`, scénario `nef`, contrôle du repère du robot, build release sans `robot`, installateur Inno Setup (`outils/paquets/fanal.iss`), installation réelle et lancement 45 s, publication GitHub Releases.
- Licence : MIT (`LICENSE`), champs `license`, `authors`, `repository` dans `Cargo.toml`.

## Limites de conception

- Un seul fil pour la logique et le rendu : `Game` et `App` ne sont pas conçus pour être partagés entre fils.
- Le robot exige un adaptateur graphique (sauf `FANAL_API=logiciel`, DirectX 12 uniquement).
- Aucune reprise sur perte de périphérique graphique (`DeviceLost`, `OutOfMemory`) : le jeu s'arrête et écrit `plantage.log`.
- `Game` est un objet central sans frontières de possession ; les tests unitaires ne couvrent que les sauvegardes et l'état des écrans de chargement, le reste passe par des scénarios de bout en bout.
- Le texte du jeu est en français dans le code, sans internationalisation.

Voir [TODO.md](TODO.md) pour la liste priorisée des chantiers et [CONTRIBUTING.md](CONTRIBUTING.md) pour les conventions.
