# Architecture de FANAL

Ce document explique **comment FANAL est construit et pourquoi**. Il complète le [README](../README.md), qui montre le jeu et donne les commandes ; pour les chantiers ouverts, voir [TODO.md](TODO.md) et le [rapport d'analyse](../RAPPORT-ANALYSE.md).

![Menu principal de FANAL v1.0.7](../captures/v1.0.7-menu.png)

*Le menu principal de la v1.0.7. Les captures citées dans ce document sont dans `../captures/` ; les écrans peuvent être reproduits avec l'outil `robot` décrit dans [TESTS.md](TESTS.md).*

## Vue d'ensemble

- **Un seul binaire Rust** : la crate `fanal` (édition 2021), environ 41 100 lignes dans `src/` (dont 5 570 pour les scénarios du robot), 46 fichiers `.rs` et 8 shaders WGSL.
- **Bibliothèques** : `wgpu` 24 (Vulkan / DirectX 12), `winit` 0.30 (fenêtre et entrées), `glam` (mathématiques), `cpal` (sortie audio), `serde` / `serde_json` (sauvegarde), `flate2` (compression des régions), `png` (captures), `rustc-hash`, `pollster`, `bytemuck`.
- **Aucun contenu externe** : textures, police, sons, modèles de créatures, icônes et interface sont générés par le code au démarrage. Ce choix rend le dépôt autonome : il n'y a ni atlas à télécharger, ni licence tierce à suivre, ni décalage entre le code et ses ressources.
- **Cible** : Windows 10/11 64 bits (Vulkan ou DirectX 12). La CI et l'installateur ne construisent que pour Windows. Linux compile pour le développement (`libasound2-dev` requis) ; macOS n'est plus pris en charge.
- **Fonctionnalité de compilation `robot`** : ajoute les scénarios de test et les outils en ligne de commande (`src/tests.rs`, `src/tools.rs`). Elle est absente du jeu livré, pour que le binaire public ne contienne aucun outil de test.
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
       │               ├─ écrans (titre, mondes, création, réglages, commandes, crédits, multijoueur, héberger, rejoindre, pause, chargement)
       │               ├─ mode photo
       │               ├─ réseau : src/reseau.rs (hôte ou invité, événements non bloquants) et src/upnp.rs (port de la box, IP publique)
       │               ├─ src/audio.rs (sons demandés par la partie)
       │               └─ si une partie est en cours :
       │                    src/game.rs : Game (règles, monde, joueurs, entités…)
       │                        ├─ src/joueur.rs : Joueur (état d'un joueur)
       │                        ├─ src/album.rs : album photo, cadres dans le monde
       │                        ├─ src/carnet.rs : carnet, carte, balises, album, composeur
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

Le harnais de test (`--features robot`) appelle exactement `App::tick` et `Renderer::draw` avec un `Input` rempli par le code : les scénarios passent par les mêmes chemins que le joueur. Ce n'est pas un hasard : un test qui contournerait l'interface ne vérifierait ni la capture de la souris, ni les écrans, ni le rendu.

## Boucle principale (`src/main.rs`)

- `Main` implémente `ApplicationHandler` de winit : création de la fenêtre et de la surface dans `resumed`, lecture des événements dans `window_event` / `device_event`, rendu dans `about_to_wait` / `RedrawRequested`.
- `Win` possède la fenêtre, la surface, le `Renderer` et l'`App`.
- La boucle tourne en `ControlFlow::Poll` et redemande une image en continu. C'est simple et réactif ; en contrepartie, elle consomme plus qu'une boucle événementielle quand la synchro verticale est coupée (voir [TODO.md](TODO.md)).
- La configuration de surface utilise la synchronisation verticale si `reglages.json` la demande (`auto` sinon), `desired_maximum_frame_latency: 2`. Cette limite de deux images d'avance évite d'empiler des images sur une carte lente.
- Un hook de panique écrit `plantage.log` à la racine des données. Les erreurs de démarrage (aucune carte compatible, échec de périphérique) sont aussi écrites dans ce fichier, pour qu'un plantage au lancement laisse une trace.
- En release Windows, `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]` masque la console. En debug, elle reste ouverte pour lire les messages.
- `std::process::exit(0)` en fin de `main` : les mondes sont déjà enregistrés, on n'attend pas la carte graphique.

## Application et écrans (`src/app.rs`)

![Menu principal de FANAL v1.0.7](../captures/v1.0.7-menu.png)

*Le menu titre : le bouton « Multijoueur » se place sous « Nouveau monde ». Le décor derrière le menu est un vrai monde voxel (`panorama`).*

- `Screen` : `Title`, `Worlds`, `Create`, `Settings`, `Keys` (liste des commandes), `Credits`, `Multiplayer`, `Heberger`, `Rejoindre`, `Play`, `Pause`, `Loading`.
- `Settings` : champ de vision, sensibilité, rayon de chargement (`radius`, 11 par défaut), taille de l'interface (`scale`), synchro verticale, ombres, plein écran, volumes, musique, balancement de la vue, touches réassignées. Lus et écrits dans `mondes/reglages.json` (`Settings::load`, `Settings::store`).
- `App` tient aussi : l'écran courant, la partie en cours (`Option<Game>`), l'atlas de l'interface, le mode photo (`Photo`), les vignettes de mondes, l'état de la capture (`shot`), la file des sons à jouer.
- `panorama()` crée un petit `World` pour l'arrière-plan du menu titre. Le joueur y flotte au-dessus du paysage ; le monde est figé mais reste rendu par le même moteur que le jeu.
- `App::new_en_chargement` (lancement réel, appelé par `src/main.rs`) affiche d'abord `Screen::Loading` : la banque de sons est synthétisée dans un fil (`banque`), le panorama du menu se charge derrière l'écran, puis le fondu de sortie passe à `Title`. `App::new` reste synchrone pour les outils et les scénarios du robot.
- `Screen::Credits` affiche l'écran de crédits, dont tous les textes sont dans `src/credits.rs` (titre, rubriques, mention) ; il s'ouvre depuis le menu titre et depuis la pause. « Retour » ou Échap revient à l'écran d'origine ; ouvert depuis la pause, le monde reste figé.
- `Screen::Multiplayer` s'ouvre par le bouton « Multijoueur » du menu titre, sous « Nouveau monde ». Il propose « Créer un serveur » (vers `Screen::Heberger`) et « Rejoindre » (vers `Screen::Rejoindre`), avec « Locale ou Internet. 2 à 4 joueurs. », « Le monde solo reste solo. » et « Retour » ; Échap ou « Retour » ramène au menu titre. Aucun monde solo n'est créé ni modifié par ces écrans.
- `Screen::Create` compose un `OptionsMonde` (paisible, difficile, encre douce ou absente, journées courtes, mort définitive, sans ruines) via les cases à bascule et `App::options_monde` ; « Créer » appelle `App::lancer_creation_opts` puis `Game::create_opts`. `App::lancer_creation` reste l'entrée historique avec les options par défaut (utilisée par les tests). Les options sont enregistrées dans `Meta` ; en mort définitive, l'écran de mort ramène au menu (`App::leave`) au lieu de ranimer.
- `Screen::Heberger` choisit un nouveau monde ou un monde sauvegardé (boutons « Précédent » / « Suivant »), une case « PVP : Activé / Désactivé » (cliquable, activée par défaut, appliquée à `Meta.pvp` du monde hébergé) puis « Créer un serveur » charge le monde (écran de chargement) et démarre le serveur à la fin du chargement, sur le port 7777. `Screen::Rejoindre` saisit l'adresse de l'hôte (champ texte, `Entrée` ou bouton « Rejoindre ») : adresse locale (`192.168.1.20:7777`) ou publique/Internet (`82.64.1.20:7777`, nom de domaine accepté) ; le bouton « Chercher » détecte les hôtes du réseau local et remplit le champ avec la première adresse trouvée ; un message affiche l'état ou l'erreur. Échap ferme la session en cours et revient au menu multijoueur.
- Le rendu de l'interface (menus, HUD, sac, carnet, troc…) produit des sommets `UV` 2D ajoutés à la `Frame` ; ils sont dessinés par le shader `ui.wgsl` avec l'atlas `ui.rs` (police + icônes + vignettes).
- Le menu garde volontairement peu de boutons : chaque écran a une fonction claire, et les options avancées (touches, caméra, volume) sont regroupées dans **Réglages**. Cela évite un menu titre surchargé et rend les raccourcis de test stables.

### Écrans de chargement (`src/chargement.rs`)

![Écran de chargement](../captures/v1.0.7-chargement.png)

*Le chargement de démarrage : scène de nuit, phare, barre de laiton, astuce et version. La barre suit le vrai travail (colonnes du monde et banque de sons).*

- Trois moments : `But::Demarrage` (lancement du `.exe`, arrivée sur la scène du menu), `But::Creation` (nouveau monde) et `But::Ouverture` (monde existant rouvert, bouton « Jouer » ou « Reprendre »).
- `Chargement` porte la progression réelle (`cible`), la progression affichée lissée (`affiche`), la phase (`Monte`, `Tenue`, `Sortie`), la durée minimale (2,0 s au lancement, 1,4 s pour un monde), la tenue (0,28 s) et le fondu de sortie (0,7 s). `avancer(dt, travail, pret)` fait suivre le vrai travail (banque de sons et colonnes du monde au lancement, `World::charge` pour un monde), sans jamais reculer et en plafonnant la barre sous 100 % tant que tout n'est pas prêt.
- `dessiner(ui, ch, alpha)` compose la scène de nuit (ciel dégradé, étoiles, lueur et brume à l'horizon, mer, rivage, phare et faisceau, braises), le logo FANAL, le nom du monde, la barre de laiton avec son reflet, le message d'étape, une astuce et le pied de page. `alpha` sert au fondu enchaîné.
- `App::lancer_creation` et `App::lancer_ouverture` construisent le vrai `Game` puis passent en `Screen::Loading` ; `App::tick_chargement` fait avancer `Game::update` et `Game::frame` (les envois GPU se terminent), exige `charge >= 0,999`, `ready` et quelques images de calme ; `finir_chargement` passe à `Title` ou à `Play`. Pendant la sortie, le menu (lancement) ou le HUD (monde) est dessiné sous l'écran qui s'efface.

Pourquoi un écran dédié ? Parce que le joueur doit comprendre que le jeu travaille, et voir une progression **honnête**. Une fausse barre de chargement qui saute à 100 % puis fige quelques secondes serait perçue comme un bug. Ici, la barre ne peut pas reculer et n'atteint 100 % qu'une fois les colonnes prêtes et la banque de sons installée.

## Une partie : `Meta`, `Game` et `Joueur` (`src/game.rs`, `src/joueur.rs`)

![Boussole et HUD](../captures/v1.6.0-boussole.png)

*Le HUD en jeu : la boussole en ruban de verre fumé et de laiton occupe le haut de l'écran (124 px logiques), la minimap est en haut à droite, la barre d'objets en bas. Le rendu du monde est décrit par `Game::frame` ; l'interface est ajoutée par `App::tick`.*

- **`Meta`** (`src/game.rs`) : tout ce qui est sauvegardé dans `monde.json` — nom, graine, mode créatif, heure, position, orientation, inventaire, mains, point de réapparition, vie, faim, objets au sol, coffres, fourneaux, phares et lieux découverts, néfs, bêtes, Léviathan, hameaux rallumés, lanternes célestes, chantiers, trocs, étapes du carnet, carte… ; depuis l'étape 3 : `balises` (position, nom), `cadres` (position, fichier de la photo), `melodie` (16 octets, 255 = silence), `timbre_melodie` et les options (`paisible`, `difficile`, `encre`, `jour_court`, `mort_definitive`, `sans_ruines`). Les phares personnels allumés sont ajoutés à `phares`. Les champs récents portent `#[serde(default)]` pour relire les anciens mondes. Le format reste du JSON lisible pour les métadonnées ; les blocs modifiés vont dans des régions binaires compressées.
- **`Game`** (`src/game.rs`) : l'état vivant d'une partie (monde, `joueurs`, entités, particules, effets, sons, ciel, interface locale…). Une soixantaine de champs, presque tous `pub`.
- **`Joueur`** (`src/joueur.rs`) : tout l'état propre à un joueur — avatar `pl`, sac `inv` (36 cases), case tenue `sel`, équipement `equipped`, santé, faim, souffle, encre, main, panneau ouvert, barque ou nef, mort, minage en cours `breaking`, truelle, optique, chant, plan du hameau et gestes annulables `gestes`.
- **Liste des joueurs** : `Game` tient `joueurs: Vec<Joueur>` (le premier est l'hôte) et le numéro `local` du joueur contrôlé par cette machine. `ajouter_joueur()` crée un joueur à côté du premier, `joueur(i)` et `joueur_mut(i)` donnent un accès explicite.
- **Compatibilité solo par `Deref`** : tant que le jeu reste solo, `Game` implémente `Deref` et `DerefMut` vers `joueurs[local]`. Ainsi `g.pl`, `g.inv`, `g.hp`, `g.chant`… désignent le joueur actif sans réécrire tout le code existant. C'est une étape de transition assumée : elle a permis de déplacer les champs un par un, avec le compilateur comme filet, sans casser le solo ni les sauvegardes. Le code multi-joueurs doit passer par `g.joueurs[i]` ou `g.joueur_mut(i)`.
- **Sauvegarde de l'hôte** : `Game::save` écrit le joueur 0 dans `Meta` (format solo actuel). Un invité (`role == RoleJeu::Invite`) ne sauvegarde jamais : `Game::save` et les sorties de partie s'arrêtent avant l'écriture, et son `Game` n'a pas de dossier. L'hôte sauvegarde normalement ; les autres joueurs ne sont pas encore écrits dans `Meta`.
- **Pourquoi cette séparation maintenant ?** Parce que déplacer l'état d'un joueur est plus simple avant d'ajouter la synchronisation réseau : une fois qu'un serveur envoie des entrées et reçoit des positions, mélanger les champs du joueur avec le monde rendrait chaque correction risquée. Le prix est faible aujourd'hui (un `Deref`, quelques corrections d'emprunt) et le bénéfice est de préparer un vrai modèle à plusieurs joueurs.
- `Game::create` crée un monde neuf, `Game::open` ouvre un monde existant, `Game::save` remplit `Meta` avec l'état du joueur 0 (l'hôte, format solo actuel) puis écrit `monde.json` (fichier `.tmp`, `sync_all`, puis remplacement par `save::remplacer`), `Game::frame` construit la `Frame`.
- **Le comportement est réparti par domaine** : plusieurs modules ajoutent des méthodes à `Game` (`impl Game` dans `survie.rs`, `mobs.rs`, `nef.rs`, `leviathan.rs`, `optique.rs`, `chant.rs`, `equerre.rs`, `gobe.rs`, `barque.rs`, `phares.rs`, `hameaux.rs`, `truelle.rs`, `retour.rs`, `carnet.rs`, `inv.rs`, `celeste.rs`, `ruins.rs`…). C'est le point à surveiller avant d'ajouter une fonctionnalité : tout le monde peut toucher tout l'état (voir [TODO.md](TODO.md)).

### Contenu du joueur (étape 3)

- **Options de monde** (`OptionsMonde`, `Game::create_opts`) : `sans_ruines` est passé à `Gen` et à `World::new_mode` — la génération saute `ruins::place` et `ruins::bare`, `carnet_step` et `hameaux_step` n'ajoutent plus de lieux, et `ph_now` vide les phares générés. `paisible` filtre les bêtes hostiles à `Game::open` et `spawn_some`, `difficile` augmente la faim (×1,3), la hauteur de l'encre (+4 × densité) et le plafond des bêtes (+2), `encre` (1 : niveau 64 + (niveau − 64) × 0,45 et densité × 0,55 ; 2 : `(0, 0)`), `jour_court` multiplie l'avance du temps par 1,4 (`JOUR_COURT`, `avance_temps`), et `mort_definitive` fait quitter la partie depuis l'écran de mort.
- **Album et cadres** (`src/album.rs`, `src/carnet.rs`) : `album::dossier()` pointe sur `mondes/photos`, `album::liste()` trie les PNG du plus récent au plus ancien, `album::supprimer` n'efface qu'un PNG de ce dossier. L'onglet Album du carnet charge la photo dans un coin libre de l'atlas d'interface (`Renderer::ui_patch`, 256×144, affiché en 224×126) ; `album_preparer` est appelé par `App::tick` quand le carnet est ouvert sur la page 2. `Game::encadrer_photo` lance un rayon de 6 blocs, exige une place remplaçable, consomme un bloc `CADRE` en survie, le pose, ajoute `(position, nom)` à `Meta.cadres` et inscrit le geste à l'annulation ; `Game::put` retire l'entrée si le bloc est cassé.
- **Balises et composeur** (`src/carnet.rs`, `src/chant.rs`) : la page Carte dessine les balises en orange, un champ de nom (touche **B**, 20 caractères, `Entrée` ou « Poser »), et « Suppr. » retire la dernière (64 au plus). La page Chant affiche les seize temps (`MELODIE_PAS`), un clic passe à la note suivante, un clic droit au silence ; quatre timbres ; `melodie_jouer` / `melodie_step` / `melodie_arreter` émettent `Sfx::Note(n, timbre)` toutes les 0,32 s, `melodie_code` / `melodie_decoder` gèrent `FANAL-MEL-1-<timbre>-<16 notes hex>`, `melodie_partager` / `melodie_charger` passent par `mondes/melodie.txt`. `BagUi::close` arrête la lecture.
- **Phare constructible** (`src/items.rs`, `src/phares.rs`) : `FOYER` est artisanable à l'établi (8 briques de roche, 2 éclats, 1 lentille) et présent au catalogue créatif. `kindle` consomme 4 éclats, pose le foyer allumé, ajoute `[x, y − HAUT − 1, z]` à `meta.phares` (la convention de `ruins::foyer`), met à jour le point de retour et appelle `ph_now`, qui ajoute les phares personnels à la liste des phares allumés. `warded` protège donc aussi ces phares, et ils deviennent des destinations de voyage.

### Pas fixe et simulation

La physique du joueur avance à pas fixe (`DT = 1/120 s` dans `src/player.rs`). `Game::update` accumule le temps écoulé dans `acc`, consomme des pas complets, puis calcule `alpha = acc / DT` pour interpoler l'affichage de la caméra et des entités. Pourquoi ? Parce qu'une physique à pas variable dépend de la fréquence d'image : un saut ou une collision pourraient donner un résultat différent entre un écran 60 Hz et un écran 165 Hz. Le pas fixe rend les déplacements reproductibles, ce qui est indispensable pour les scénarios du robot et pour le multijoueur.

Les entrées du joueur sont lues dans `Input`, transformées en `Wish` (avant/arrière, côté, saut, accroupi, course), puis passées à `Player::step` avec le monde et la lumière. Le rendu ne modifie jamais l'état : il lit la `Frame`.

Côté réseau, `Game::update_hote` fait la même chose pour tous les joueurs : il accumule `dt` dans `acc_hote` et exécute des pas fixes `DT = 1/120 s`. Au premier sous-pas, `Game::update` reçoit les entrées complètes de l'hôte (impulsions comprises), puis `Input::tenue` pour les suivants ; chaque invité actif rejoue sa dernière entrée reçue via `Game::pas_distant`, qui bascule temporairement `local` pour réutiliser exactement le code de mouvement, d'action et de survie du joueur local. Les impulsions d'un invité sont consommées une seule fois, au premier sous-pas, puis effacées de l'entrée stockée. Côté invité, `Game::update_invite` ne simule aucune autorité : il fait défiler les colonnes autour du joueur, applique les blocs reçus quand leur colonne est prête et laisse le temps venir des instantanés de l'hôte (`appliquer_etat`). Le solo, lui, appelle toujours `Game::update` de la même façon qu'avant.

## Le monde voxel (`src/world.rs`, `src/gen.rs`, `src/mesh.rs`)

### Découpage

- `CS = 32` : côté d'une section (32×32×32 blocs).
- `H = 256` : hauteur du monde ; `NS = 8` sections par colonne ; `VOL = 32×32×256` par colonne.
- Une **colonne** `(x, z)` (`Column`, `src/world.rs`) contient : `blocks` et `light` (chacun `Secs = [Sec; 8]`), `tint` (64 teintes de biome), `stage` (`Wait`, `Gen`, `Lighting`, `Lit`), `rev` (révision), `dirty` / `urgent` (sections à remailler), compteurs `mesh_req` / `mesh_got`, `modified` (à sauvegarder).
- Un **bloc** tient sur 16 bits : bits 0-7 identifiant, bits 8-15 métadonnées (orientation, forme, état) — `src/blocks.rs`. Ce format compact tient dans une seule valeur `u16` et rend les sections uniformes très petites (`Uni`).
- Une **section** (`Sec`, `src/world.rs`) est soit `Uni(u16)` (une seule valeur partout), soit `Dense(Arc<Vec<u16>>)` (32 768 valeurs partagées par comptage de références). Modifier une section dense la dédouble automatiquement (copie au premier changement) : les colonnes générées sont surtout de l'air et de la pierre, donc l'uniformité fait gagner beaucoup de mémoire.
- L'index dans une section est `li(x, y, z)` (`src/world.rs`). Les tableaux de sections sont indexés par `(x, z, section)` côté rendu.
- La lumière est stockée à part (RVB) et recalculée par boîtes locales (`LightBox`, `src/world.rs`) ; la constante `SKY` (`0xF000`) est la lumière par défaut : canal du ciel à 15, canaux de bloc à 0 (le ciel occupe les bits 12-15, les trois canaux de couleur les bits 0-11). Séparer la lumière des blocs permet de l'éclairer sans toucher au maillage.

### Tâches de fond

- `World` (`src/world.rs`) tient les colonnes en mémoire (`FxHashMap<(i32, i32), Column>`), le magasin de sauvegarde (`Arc<Store>`), une file priorisée et un canal de résultats.
- `n = (cœurs disponibles − 4).clamp(2, 12)` tâches de fond exécutent les `Job` :
  - `Gen(x, z)` : génère ou relit une colonne (`store.get` d'abord, sinon `gen.column`) ;
  - `Light(x, z, 9 sections, rev)` : recalcule la lumière d'une colonne et de son voisinage ;
  - `Mesh(x, z, section, Input, rev)` : construit la géométrie d'une section (`mesh::build`) ;
  - `Far(x, z)` : construit une tuile de terrain lointain (`mesh::far_tile`, 256 blocs, pas de 8).
- Les résultats reviennent par le canal (`Done`) et sont appliqués sur le fil principal, ce qui limite les accès concurrents : la file est un `BinaryHeap` protégé par `Mutex` + `Condvar`, avec une priorité par travail.
- Les maillages prêts sont placés dans `world.meshes`, vidés par `App::tick`, puis envoyés à `Renderer::upload`.
- Un compteur `inflight: [usize; 4]` suit les travaux en cours par catégorie (`Gen`, `Light`, `Mesh`, `Far`) ; les tuiles lointaines sont limitées à 6 en vol.
- `World::charge` (0..1) donne la fraction des colonnes du rayon entièrement prêtes (générées, éclairées et maillées) : c'est l'avancement lu par les écrans de chargement de monde.
- Quand une colonne sort du rayon de chargement, elle est déchargée et signalée dans `world.unloaded` pour libérer sa géométrie GPU ; `new_tints` fait de même pour les teintes.

Le choix de générer et mailler en arrière-plan vient d'un constat simple : la génération procédurale et la propagation de lumière coûtent cher, alors que le fil principal doit garder une image fluide. En bornant le nombre de travaux en vol, on évite de saturer la mémoire et de retarder l'image la plus proche du joueur.

### Maillage (`src/mesh.rs`)

- `mesh::build(&Input) -> MeshOut` transforme une section en six listes de géométrie : `quads` (faces opaques compactées et fusionnées), `cut` (découpes / transparence), `phase` (feuillages animés), `detail` (sommets détaillés), `fluff` (herbes, feuillages), `water` (eau), plus `dirs` (occlusion par direction) et les drapeaux `sky` / `vit`.
- Deux formats de sommets : `VO` 16 octets (quads en mémoire de stockage, lus par `voxel.wgsl` / `water.wgsl`) et `DV` 16 octets (détails, détaillés) ; les entités utilisent `EV`.
- `far_tile` construit la grille de hauteurs du terrain lointain (`FAR_TILE = 256`, `FAR_STEP = 8`).

La fusion des quads est ce qui permet d'afficher un monde de plusieurs kilomètres : au lieu d'émettre une face par bloc, le maillage regroupe les faces coplanaires de même matériau et de même lumière. Les herbes et feuillages restent séparés pour pouvoir être animés par le vent sans recalculer les quads opaques.

### Génération (`src/gen.rs`, `src/ruins.rs`, `src/hameaux.rs`)

- Tout est déterministe à partir de la graine (`seed_from`, texte → u32) : `Gen::surf(x, z)` donne la surface (hauteur, biome, etc.), `Gen` produit les colonnes (relief, 9 biomes, océans, rivières, grottes et leurs 4 milieux, filons, arbres, îles suspendues).
- `ruins.rs` place les vestiges des Veilleurs (phares éteints, caveaux, autels, épaves, temples noyés…) et garde un cache en mémoire (`CACHE`).
- `hameaux.rs` gère les hameaux, leurs lampadaires, leurs habitants et le chantier de reconstruction.
- `meteo.rs` (pluie, neige, orages) et `celeste.rs` (lanternes célestes) ne dépendent que de la graine et de l'heure : rien à simuler ni à sauvegarder.

Le monde est donc « gratuit » à régénérer : seule la liste des blocs modifiés par le joueur est sauvegardée. C'est ce qui explique le format de sauvegarde par régions et la présence de `modified` sur les colonnes.

## Rendu (`src/render.rs` et `src/shaders/`)

![Rayons, vitraux et lumière volumétrique](../captures/v0.15.0-rayons.png)

*Le rendu en jeu : ombres, lumière colorée, rayons visibles et vitraux. Les rayons ne sont pas qu'un effet de style : ils viennent du même calcul de lumière qui solidifie les blocs.*

### Initialisation

- `Renderer::instance()` choisit le moteur : `FANAL_API=dx12` ou `FANAL_API=logiciel` force DirectX 12 (avec l'adaptateur logiciel pour `logiciel`, ce que fait la CI Windows) ; sinon les moteurs principaux (Vulkan / DirectX 12 / Metal).
- `Renderer::new` demande un adaptateur haute performance compatible avec la surface, puis un périphérique avec des limites jamais supérieures à celles de la carte : `max_storage_buffer_binding_size` ≤ 192 Mio, `max_buffer_size` ≤ 256 Mio, `max_texture_dimension_2d` ≤ 8192. Une carte dont le tampon maximal fait moins de 4 Mio est refusée avec un message clair.
- Ressources créées au démarrage :
  - textures de blocs procédurales (`textures::build`) en deux tableaux de textures (albédo + émission), texture de teintes 256×256 ;
  - carte d'ombre 2048×2048 sur 3 cascades, texture des vitraux (1024×1024, 2 couches) ;
  - cibles de rendu : scène MSAA 4×, HDR, profondeurs, cible de volumes, chaîne de flou lumineux (bloom), image LDR, atlas d'interface ;
  - **arènes** (`Arena`, `src/render.rs`) : allocateur « premier ajusté » avec fusion des trous, libérées à l'unité (`Range`). Trois arènes : `quads` (stockage, 16 o, réserve initiale 1 M d'entrées = 16 Mio, plafond `storage/16`), `detail` (sommets, 16 o, réserve initiale 2 M = 32 Mio, plafond `max_buffer_size/16`), `models` (sommets `EV`, réserve initiale 2^19, plafond `max_buffer_size/taille(EV)`) ; `MAX_SEC = 16384` emplacements de sections. Les trois **grandissent** : `quads` et `detail` par copie du tampon côté carte (`copy_buffer_to_buffer`), ce qui garde tous les décalages valides, puis `bg1` est recréé pour `quads` ; `models` est réallouée depuis les copies processeur (`grow_models`).
- **Contrôles mémoire** : `Renderer::upload` vérifie chaque allocation ; si une arène est pleine, elle grandit et la section est réessayée (trois essais). En cas d'échec définitif (limite de la carte atteinte, plus d'emplacement de section), la section n'est **pas** insérée à moitié : l'incident est signalé (`prendre_incidents`, toast + `plantage.log`). La variable `FANAL_ARENE_ESSAI` réduit les réserves initiales à 64 entrées pour éprouver la croissance sur un petit adaptateur (llvmpipe).

Les réserves initiales ont été divisées par douze environ après un incident réel : sur une carte où la réserve de modèles était pleine, la coque de la nef était ignorée sans message. Depuis, les arènes grandissent au besoin et un échec d'allocation ne laisse jamais une section à moitié insérée.

### La `Frame`

`Frame` (`src/render.rs`) est le contrat entre logique et rendu : caméra, temps, ciel, lanterne, lampes, bêtes lumineuses, eau, météo, exposition, encre, dégâts, coupure du lointain, balises, instances d'entités (`ents`), entités de la vue extérieure (`view_ents`), particules, sommets d'interface (`ui`), givre. `Game::frame` la remplit côté jeu ; `App::tick` y ajoute l'interface.

Cette séparation permet au même code de servir à la fenêtre, aux captures PNG et aux scénarios du robot : seul le dernier appel (`Renderer::draw`) change de cible.

### Ordre des passes (`Renderer::draw`)

1. **Ombres** : trois cascades, calées au texel près sur le monde, puis couleur des vitraux sur la lumière du soleil.
2. **Scène opaque** multi-échantillonnée : blocs (`voxel.wgsl`), entités, particules ; main et objet tenu devant, avec tranche de profondeur réservée.
3. Résolution de profondeur (`z`) et copie de la scène dans la cible HDR (`copie`).
4. **Eau** (`water.wgsl`) : réflexion et réfraction à partir de la scène copiée.
5. **Volumes** (`volumes`) : brume et rais lumineux.
6. **Flou lumineux** : seuil (`seuil`), flou descendant (`flou bas`), flou remontant (`flou haut`).
7. **Final** : tonemap et étalonnage, givre, puis interface (`ui.wgsl`) et blit vers la surface ou la capture.

Les ombres sont recalées au texel pour éviter le scintillement des contours quand la caméra bouge. L'eau lit la scène copiée plutôt que de redessiner le monde : elle hérite ainsi gratuitement des blocs, entités et particules visibles dans la réflexion.

### Shaders

| Shader | Rôle |
|---|---|
| `common.wgsl` | Bloc `Globals` partagé (caméra, soleil, ciel, brouillard, fanal, phares, météo, bêtes) et utilitaires communs aux autres shaders. |
| `light.wgsl` | Éclairage partagé : ombres en cascade et couleur du soleil à travers les vitraux. |
| `voxel.wgsl` | Blocs opaques et découpes : quads lus en mémoire de stockage, origines de sections, lumière, textures ; contient aussi la variante « carte d'ombre » (séparée par `// --- carte d'ombre`). |
| `water.wgsl` | Surface de l'eau, réflexion/réfraction de la scène. |
| `scene.wgsl` | Ciel : rayons par pixel, astres, nuages, aurores. |
| `entsh.wgsl` | Ombre des entités et des modèles. |
| `post.wgsl` | Post-traitement : copie, seuil et flou du bloom, tonemap final, blit. |
| `ui.wgsl` | Interface 2D texturée par l'atlas. |

## Contenu procédural

| Module | Ce qu'il fabrique |
|---|---|
| `textures.rs` | Toutes les textures 32×32 (albédo, relief, émission), peintes par code (`paint`). |
| `audio.rs` | Banque de bruitages synthétisés au lancement (`Audio::muet` puis `Audio::installer` permettent de la préparer dans un fil derrière l'écran de chargement), `Mixer` pour ambiances et musique en direct, sortie `cpal` (f32 ou i16). |
| `sculpt.rs`, `models.rs` | Créatures sculptées en voxels de 1/16 de bloc, géométrie des objets (`EV`), icônes et objets tenus dessinés en logiciel. |
| `font.rs`, `ui.rs` | Police pixel maison (capitales 7 px, accents composés), atlas (police + icônes), primitives de dessin et thème. |
| `noise.rs` | Bruits procéduraux déterministes (bruit de gradient à hachage entier). |

Cette approche a un coût : le code de génération est plus long qu'un import de ressources. En échange, le jeu tient dans un dépôt unique, les captures sont reproductibles et aucune texture ne dépend d'un asset extérieur.

## Entrées et touches

- `Input` (`src/input.rs`) : touches tenues et pressées, texte saisi, mouvement de souris, position de la souris, clics gauche/droit/milieu, molette, dernière touche brute (pour la page Commandes). `Input::end()` nettoie les impulsions en fin d'image.
- `touches.rs` traduit les touches physiques par leur **position** (ZQSD sur clavier français, WASD sur clavier américain) et applique les réassignations enregistrées dans `Settings`. Le jeu ne connaît que les touches d'origine ; la fenêtre traduit ce que la main presse.
- `src/main.rs` capture le curseur en jeu (`Confined`, repli `Locked`) et le libère dans les menus.

La lecture par position physique évite un écueil classique : sur un clavier AZERTY, la touche marquée « W » n'est pas à la même place que sur un clavier QWERTY. En raisonnant en position, le même code donne ZQSD en France et WASD aux États-Unis sans traduction de configuration.

## Audio

`audio.rs` synthétise les bruitages au lancement dans un fil séparé, ce qui permet à l'écran de chargement de rester animé pendant ce travail. Le jeu demande des sons par `Sfx` (pas, minage, pose, dégâts, carillon, tonnerre…) ; le mixeur applique volume et musique, atténue selon la distance et baisse la musique quand un carillon joue. Les sons sont mesurés (niveau, justesse) mais n'ont pas encore été écoutés par un musicien : c'est une limite connue.

## Sauvegarde

### Emplacement (`save::root()`, `src/save.rs`)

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
- `photos/` : PNG enregistrés par **F2** ou le mode photo (`fanal_<horodatage>.png`), lus par l'onglet Album du carnet.
- `melodie.txt` : code `FANAL-MEL-1-…` de la dernière mélodie partagée par le composeur de carillons.
- `plantage.log` : dernière panique, erreur de démarrage ou incident de sauvegarde.

Pourquoi deux formats ? Le JSON de `Meta` reste lisible et tolérant (`#[serde(default)]`) pour les réglages, l'inventaire et les découvertes, qui changent souvent. Les blocs modifiés sont nombreux et réguliers : un format binaire compressé par région garde les sauvegardes petites et rapides à écrire, et permet de ne réécrire que la région touchée.

## Launcher (`launcher/`)

Le launcher est une **caisse séparée** `fanal-launcher` (membre du workspace racine), sans nouvelle dépendance : il réutilise `wgpu`, `winit`, `pollster`, `bytemuck`, `serde`, `serde_json`, `flate2` et `png`, et partage la police pixel du jeu (`#[path = "../../src/font.rs"]`).

- `launcher/src/main.rs` et `gfx.rs`/`ui.rs`/`ui.wgsl` : fenêtre 800×450 au démarrage (redimensionnable, 640×360 au minimum) avec l'icône FANAL du dépôt dans la barre de titre et la barre des tâches (`with_window_icon` et, sous Windows, `with_taskbar_icon`). Interface 0.3.0 : rail de navigation à gauche (lanterne et marque, onglets **Jouer**, **Actualités** et **Profils**, profil actif en bas), contenu à plat sur un fond nuit sobre (étoiles discrètes, horizon et faisceau de phare lent), listes à filets fins et boutons principaux en laiton, fenêtres modales de création de profil et de code PIN. S'y ajoutent l'actualisation en arrière-plan, la vérification horaire des mises à jour (jeu installé comparé à la dernière version publiée, version du launcher comparée au bloc `launcher` du manifeste), le bandeau de mise à jour (téléchargement, prêt avec **Redémarrer et installer**, erreur avec **Réessayer**) et la capture hors écran (`--capture`, écrans `creation`, `profils`, `pin`, `jouer`, `actualites` et `maj`, cette dernière sans téléchargement réel). En release Windows, l'exécutable est en mode fenêtre (`windows_subsystem = "windows"`) et lance ses commandes réseau (`curl`, PowerShell), le jeu et le processus aide de mise à jour avec `CREATE_NO_WINDOW` : aucun terminal ne s'ouvre. `launcher/build.rs` (comme le `build.rs` racine pour le jeu) écrit un fichier de ressources `.res` depuis `outils/paquets/icone.ico` (via `outils/paquets/icone_ressource.rs`, sans dépendance ni `rc.exe`) et le lie à l'exécutable MSVC : `Fanal.exe` et `Fanal-Launcher-Windows.exe` portent l'icône FANAL dans l'Explorateur et les raccourcis, en plus de la barre des tâches. Sous Windows, `outils/paquets/icone_fenetre.rs` (inclus par `src/main.rs` et `launcher/src/main.rs`) charge cette même icône aux tailles système et la pose aussi sur la classe de fenêtre (`SetClassLongPtrW`, `GCLP_HICON` et `GCLP_HICONSM`) avant d'afficher la fenêtre, née cachée (`with_visible(false)` puis `set_visible(true)`) : la barre des tâches lit l'icône dans la classe sans attendre le fil de l'interface, occupé par le démarrage du moteur graphique. Sans cela, Windows 11 peut garder l'icône générique.
- `launcher/src/profils.rs` : `profils.json` dans `%LOCALAPPDATA%\FanalLauncher` (ou `$XDG_DATA_HOME/fanal-launcher`, surcharge `FANAL_LAUNCHER_DOSSIER`), PIN salé et haché SHA-256, dossiers `profils/<id>/mondes` et `sauvegardes/<id>/`, copie récursive, écriture atomique.
- `launcher/src/manifeste.rs` : structures de `versions.json` (`schema: 1`, `updated`, `versions[]` avec `windows_x64 { file, url, size, sha256 }`, bloc facultatif `launcher { version, file, url, size, sha256 }`) et d'`actualites.json` (`schema: 1`, `entrees[]`), tri des versions, validation, cache local dans `cache/`, lecture d'un fichier local ou d'une URL (surcharges d'essai `FANAL_LAUNCHER_MANIFESTE` et `FANAL_LAUNCHER_ACTUALITES`), téléchargement par `curl` puis PowerShell (Windows) ou `wget` (Linux).
- `launcher/src/sha256.rs` et `archive.rs` : SHA-256 et CRC-32 en Rust pur, lecture du répertoire central d'un ZIP (méthodes 0 et 8, sans ZIP64), refus du zip-slip, des liens symboliques, des doublons, du repère robot et des tailles excessives ; extraction dans un dossier temporaire puis renommage en `versions/<version>/`.
- `launcher/src/installation.rs` : `installer` (taille, SHA-256, extraction, `Fanal.exe` requis), `sauvegarder_avant_changement` (copie des mondes dans `sauvegardes/<id>/<horodatage>-v<ancienne>-vers-v<nouvelle>/`) et `lancer_version` (variable `FANAL_MONDES`, dossier du profil, puis mise à jour de `derniere_version`).
- `launcher/src/maj.rs` : mise à jour automatique du launcher dans `maj/` (`%LOCALAPPDATA%\FanalLauncher\maj`). `valider_paquet` vérifie le numéro de version, le nom `.exe` sans chemin, l'adresse HTTPS (ou un fichier local pour les essais), une taille comprise entre 1 octet et `MAX_LAUNCHER` (128 Mio) et une empreinte SHA-256 de 64 caractères hexadécimaux ; `preparer` télécharge dans un fichier `.part`, vérifie la taille exacte et le SHA-256 (`verifier_fichier`), puis renomme en `Fanal-Launcher-Windows.exe`. À l'écran, `EtatMaj` passe de `Telechargement` à `Prete` ou `Erreur` ; au clic sur **Redémarrer et installer**, le fichier est contrôlé une dernière fois. `lancer_installation` démarre le nouvel exécutable avec `--maj-installer <pid> <ancien exe>` (sans fenêtre) ; dans ce mode caché, `executer_installeur` attend la fin du launcher parent (sous Windows `OpenProcess`/`WaitForSingleObject`/`CloseHandle` sur `kernel32`, au plus 30 s), copie le nouvel exécutable sur l'ancien avec 40 essais espacés de 250 ms, puis relance le launcher ; si la copie échoue, il rouvre le nouvel exécutable depuis `maj/`. Tests unitaires : validation, préparation avec un fichier local, refus d'un SHA-256 ou d'une taille faux, fichier modifié, copie avec essais, arguments et état de mise à jour dans `main.rs`.
- `actualites.json` à la racine est mis à jour à la main ; `versions.json` est mis à jour par la CI à chaque release, qui y ajoute aussi le bloc `launcher` (version lue dans `launcher/Cargo.toml`, taille et SHA-256 de `Fanal-Launcher-Windows.exe`). Launcher et jeu partagent le thème, pas le code de jeu (le launcher ne dépend pas de la caisse `fanal`).

## Site web (`site/`)

Le site du jeu (`https://rudofficiel.github.io/Fanal-Voxel/`) est un site statique du même dépôt, publié par GitHub Pages.

- `site/index.html`, `site/style.css` et `site/site.js` : page unique en français, sans dépendance ni ressource externe. Sections Accueil (capture des lanternes, parallaxe, canvas de lanternes célestes, marée d'encre), Le jeu (jauge d'encre et chiffres animés), La lumière (scène que la lanterne du pointeur éclaire), Le monde (cinq tableaux illustrés, dont le coopératif local avec la capture Multijoueur v1.4.3), Galerie (dix captures et visionneuse `<dialog>`), Le launcher (atouts, aide SmartScreen et carte d'installation) et FAQ (neuf questions `<details>` : compte, configuration, SmartScreen, mise à jour du launcher, multijoueur local, mondes et sauvegardes, désinstallation, jeu hors ligne, signalement de bug). Le mouvement réduit (`prefers-reduced-motion`) coupe les animations ; le contenu reste lisible sans JavaScript, car les règles d'apparition sont limitées à `html.js`.
- **Dernière version du launcher** : les boutons « Installer le launcher » pointent sur `https://github.com/RudyOfficiel/Fanal-Voxel/releases/latest/download/Fanal-Launcher-Windows.exe` : GitHub redirige vers la dernière release publiée, sans modification du site. `site.js` interroge aussi `https://api.github.com/repos/RudyOfficiel/Fanal-Voxel/releases/latest` pour afficher le numéro de version et la date de publication et pointer directement sur les fichiers de cette release ; si l'appel échoue (hors ligne, quota), le lien `latest` reste valable.
- `outils/site/police.py` : fabrique `site/assets/fanal-pixel.ttf` depuis `src/font.rs` (mêmes glyphes, accents composés, largeur `(w + 1) × 64`, em de 832 unités, tables TrueType écrites à la main, sans dépendance). `outils/site/images.py` : convertit les captures de `captures/` en WebP (ffmpeg/libwebp, deux tailles pour l'accueil et le monde), règle l'image de partage `og.jpg` et les icônes.
- `outils/site/verifier.py` : contrôle sans navigateur les fichiers obligatoires, les ressources locales, les ancres, les sections (`#jeu`, `#lumiere`, `#monde`, `#galerie`, `#launcher`, `#faq`), la FAQ (au moins six `details.faq__item`), les liens `releases/latest/download`, l'absence de ressource externe et la fraîcheur de la police par rapport à `src/font.rs`. Il est lancé dans le job `qualite` de `ci.yml` et au début de `pages.yml`.
- `.github/workflows/pages.yml` : sur push `main` touchant `site/**` ou à la demande, vérifie le site puis le déploie sur GitHub Pages (`configure-pages`, `upload-pages-artifact`, `deploy-pages`). Chaque release joint aussi une copie du site (`Fanal-site-<version>.zip`, `outils/paquets/site_zip.py`), à côté du jeu, du launcher et de `versions.json`.

## Tests et outils (`--features robot`)

- `src/main.rs` ne compile `mod tests;` et `mod tools;` qu'avec la fonctionnalité `robot` (`Cargo.toml`). Le jeu livré ne les contient pas ; la CI vérifie que le texte repère du robot est absent de l'exécutable publié.
- `src/tools.rs` analyse la ligne de commande (`--test`, `--capture`, `--perf`, `--fenetre`, `--sons`, `--icones`, `--carte`, `--biomes`, `--ruines`, `--menu`, `--chargement`…). Toute option inconnue rend le code 2.
- Tests unitaires sans GPU : `#[cfg(test)]` dans `src/save.rs` (format strict, quarantaine `.corrompu`, colonne retirée et disque réécrit, remplacement atomique répété), `src/game.rs` (`list_worlds_dans` : monde sain, monde restauré depuis `.bak`, monde illisible ignoré, journal), `src/chargement.rs` (barre monotone, durées minimales et tenue, textes et genre) et `src/credits.rs` (noms et outils cités). `cargo test --locked`.
- `src/tests.rs` contient le robot (`Bot`) et 27 scénarios nommés plus le « singe » aléatoire. `FANAL_MONDES` est obligatoire : le robot refuse de tourner sans dossier jetable. Le scénario `contenu` (étape 3) couvre les options de monde, l'album et les cadres, les balises, le composeur et le phare bâti. Le scénario `multi` crée un second `Bot` (second `Renderer` et second `App`) dans le même processus pour le réseau local.
- Détails, liste des scénarios et options : [TESTS.md](TESTS.md).

## Construction et intégration continue

- `Cargo.lock` fixe les versions ; la CI compile avec `--locked`.
- `.cargo/config.toml` : sous MSVC, bibliothèque C statique (`+crt-static`) pour que l'exécutable démarre sur un Windows neuf.
- `.github/workflows/ci.yml` (pull requests, push sur `main`, lancement manuel) : sous Ubuntu, `python3 outils/site/verifier.py`, `cargo fmt --all --check`, `cargo clippy --locked -- -D warnings` avec et sans `robot`, Clippy du launcher, puis `cargo test --locked` et les tests du launcher ; sous Windows, `cargo test --locked --release` (dont les sauvegardes répétées), les tests du launcher, puis `cargo build --release --locked` et `cargo build --release --locked -p fanal-launcher`.
- `.github/workflows/pages.yml` (push `main` sur `site/**`, lancement manuel) : `python3 outils/site/verifier.py`, puis déploiement de `site/` sur GitHub Pages.
- `.github/workflows/paquets.yml` : sur tag `v*` ou lancement manuel → build `--release --locked --features robot`, scénario `nef`, contrôle du repère du robot, tests et build du launcher (`Fanal-Launcher-Windows.exe`), build release sans `robot`, installateur Inno Setup (`outils/paquets/fanal.iss`), installation réelle et lancement 45 s, ZIP portable (`Fanal-<version>-windows-x64.zip`, contrôlé par extraction), puis dans le job de publication : `python3 outils/site/verifier.py`, archive du site (`outils/paquets/site_zip.py` → `Fanal-site-<version>.zip`), mise à jour de `versions.json` (`outils/paquets/versions.py` : version, titre et notes lus dans `VERSIONS.md`, taille et SHA-256 du ZIP, bloc `launcher` avec la version de `launcher/Cargo.toml` et l'empreinte de `Fanal-Launcher-Windows.exe`), et publication GitHub Releases des cinq fichiers (installateur, launcher, ZIP portable, ZIP du site, `versions.json`). Le job de publication pousse `versions.json` sur `main` pour que le launcher lise une liste unique et à jour.
- Licence : MIT (`LICENSE`), champs `license`, `authors`, `repository` dans `Cargo.toml`.

## Multijoueur (`src/reseau.rs`, `src/upnp.rs`)

Le multijoueur est en place pour **2 à 4 joueurs, sur le réseau local ou par Internet**. Trois étapes ont été livrées :

1. **Étape 1 (v1.0.7)** : `Joueur` contient tout l'état d'un joueur ; `Game` tient `joueurs` et `local` ; le solo reste compatible par `Deref` ; la sauvegarde écrit le joueur 0 ; le menu expose le bouton et l'écran Multijoueur ; le scénario `coop` vérifie deux joueurs sur la même machine.
2. **Étape 2** : simulation à pas fixe pour tous les joueurs et autorité de l'hôte ; réseau local avec `std::net` et `serde_json`, sans nouvelle dépendance ; écrans « Héberger » et « Rejoindre » ; synchronisation des blocs, des états, des créatures et bêtes, des conteneurs, des néfs, de l'optique et des carillons, des chantiers et de la progression des hameaux ; découverte des hôtes ; rendu des avatars distants ; scénario `multi` à deux robots et un troisième invité.
3. **Étape 3** : jeu en ligne hors réseau local (`src/upnp.rs` : ouverture automatique du port 7777 en TCP et UDP sur la box par UPnP IGD, lecture de l'IP publique, retrait à la fermeture ; adresse UDP réelle de l'invité apprise au premier paquet pour traverser sa box ; adresse publique affichée en toast et dans la pause ; aide au port à ouvrir si UPnP manque) ; PVP réglable à la création du serveur (`Meta.pvp`) avec coups entre joueurs, mort, objets lâchés et demande de renaissance des invités ; synchronisation complète : objets au sol et ramassage par les invités, barques et rame des invités, Léviathan et ses lumières, dards, lanternes célestes, cadres photo, équerres, braises, lieux découverts, sons et raisons de mort ; repli TCP des entrées et des instantanés si l'UDP de l'invité ne passe pas (`MessageInvite::Entree`, `MessageHote::Etat`) ; tests unitaires `pvp_reglable_et_renaissance_des_invites`, `instantane_synchronise_tout_le_monde`, `udp_hote_retient_l_adresse_reelle_derriere_une_box`, `tcp_repli_quand_l_udp_ne_passe_pas`, `fusion_des_entrees_garde_les_impulsions`, `reponse_chunked_decodee` et vérifications ajoutées à `multi`. Les entrées reçues avant un même pas de l'hôte sont fusionnées (impulsions conservées, regard cumulé) ; la demande de renaissance d'un invité est répétée 0,8 s.

### Rôles et protocole

- `RoleJeu` vaut `Solo`, `Hote` ou `Invite`. L'hôte (`Hote::demarrer_nomme(port, nom)`) écoute en TCP et en UDP sur le même port (7777 depuis l'interface, 0 pour un port éphémère) et tourne dans le fil `fanal-hote` ; il répond aussi aux recherches d'hôte en UDP. L'invité (`Invite::connecter(adresse, nom)`) ouvre un TCP avec délai de 3 s, annonce son nom et son port UDP dans `Bonjour`, puis tourne dans le fil `fanal-invite`. Aucun fil ne bloque le fil principal : tout passe par des canaux d'événements (`EvtHote`, `EvtInvite`) lus par `App::reseau_evenements` à chaque image, y compris pendant les écrans de chargement et de connexion.
- **TCP (fiable)** : trames `[u32 petit-boutiste longueur][JSON]`. Messages de l'hôte vers un invité (`MessageHote`) : `Bienvenue` (numéro, `Meta`, blocs modifiés, heure), `Bloc` / `Blocs` (changements de bloc), `Nefs { nefs }` (géométrie complète des néfs), `Ferme` (raison). L'invité envoie `Bonjour`, puis `MessageInvite::EtatLocal(EtatLocalInvite)` : numéro de séquence `seq`, sac, équipement, panneau ouvert et conteneur ouvert (coffre ou fourneau).
- **UDP (rapide)** : l'invité envoie `EntreeUdp { id, seq, entree }` à chaque image (`EntreeJoueur` porte aussi `renaitre`, la demande de renaissance) ; l'hôte envoie des instantanés `EtatReseau` (temps, phares, liste d'`EtatJoueur` : position, orientation, sac, équipement, santé, faim, souffle, fanal, geste, panneau ouvert, barque occupée, raison de mort, dernier `seq_invite` acquitté ; créatures et bêtes proches à moins de 90 blocs, 64 au plus ; position des néfs ; conteneurs ouverts ; chantiers, hameaux, troc, objectifs, drapeaux, optiques et aubes ; objets au sol, 96 au plus à moins de 48 blocs d'un joueur ; barques ; Léviathan et ses lumières ; dards ; lanternes célestes ; cadres photo ; équerres ; braises ; lieux découverts ; bruitages de la dernière image) à tous les invités, environ toutes les 33 ms. Un état trop lourd (plus de 60 000 octets) n'est pas envoyé. L'hôte stocke la dernière entrée reçue de chaque invité dans `Game.entrees_distantes`.
- **État local de l'invité** : l'invité garde un état optimiste tant que l'hôte n'a pas acquitté son numéro de séquence (`ack_local >= seq_invite_local`). Il ne renvoie que ses modifications locales (comparées à `reference_invite`) ; l'hôte applique `EtatLocal` seulement si `seq` est plus récent (`seqs_invites`). Sans cela, un ancien état de l'invité pourrait écraser un changement déjà validé par l'hôte.
- **Découverte** : `chercher_hotes(port)` envoie `FANAL_DECOUVERTE_V1` en diffusion locale et sur `127.0.0.1`, puis écoute 350 ms les réponses `AnnonceHote { nom, port }` ; le serveur répond à ce message en UDP. Le bouton « Chercher » de l'écran « Rejoindre » appelle cette fonction.
- **Adresse** : `normaliser_adresse` accepte une adresse locale (`192.168.1.20:7777`), une adresse publique (`82.64.1.20:7777`), un nom de domaine (`box.exemple.fr`), `localhost` ou `127.0.0.1:port` (le port 7777 est ajouté si absent). L'hôte affiche son adresse locale (`ip_locale`, 127.0.0.1 à défaut de route) dans un toast au démarrage.
- **Internet (UPnP)** : quand le port n'est pas 0, `Hote::demarrer_nomme` lance un fil `fanal-upnp` qui appelle `upnp::ouvrir(port)` : recherche SSDP de la passerelle Internet (IGD, cibles IGD:1, IGD:2 et `upnp:rootdevice`), lecture de la description XML (réponses HTTP `chunked` décodées), appel SOAP `AddPortMapping` en TCP et en UDP (bail permanent, ou une semaine si la box refuse, erreur 725), puis `GetExternalIPAddress`. Si UPnP échoue, l'IP publique est lue par HTTP simple (`api.ipify.org`, `ifconfig.me`) pour donner l'adresse à ouvrir. Le résultat arrive par canal (`Hote.upnp`) : l'application l'affiche en toast 12 s (« Ouvert sur Internet : IP:port (UPnP). » ou « IP publique : IP:port — ouvrez le port 7777 TCP et UDP sur la box »), garde `App.adresse_publique` (affichée dans la pause sous « Serveur : … ») et `Hote` retire les redirections à sa fermeture (`upnp::fermer`).
- **Traversée de la box de l'invité** : à la connexion TCP, l'hôte retient l'adresse IP de l'invité avec le port UDP 0. Le premier paquet `EntreeUdp` valide venant de cette IP fixe l'adresse source réelle (`f.udp = src`) ; les paquets suivants doivent venir exactement de cette adresse. L'hôte envoie les instantanés à cette adresse apprise, pas au port UDP annoncé dans `Bonjour` (que la box de l'invité traduit). C'est le NAT classique : la box de l'invité accepte la réponse de l'hôte vers l'adresse d'où son paquet est parti.
- **Repli TCP** : si l'UDP ne passe pas chez un invité (réseau filtré), ses entrées partent aussi en TCP (`MessageInvite::Entree`, avant d'avoir reçu un instantané UDP depuis plus de 0,8 s) ; l'hôte marque alors ce client (`FluxClient.tcp_etat`) et lui envoie les instantanés par TCP (`MessageHote::Etat`) au lieu de l'UDP. Dès qu'un paquet UDP valide arrive de cet invité, il reprend le chemin UDP. La connexion TCP déjà ouverte suffit donc pour jouer.

### Autorité, blocs et sauvegarde

- L'hôte fait autorité : il tient le monde, le temps, les blocs et la sauvegarde. Sa boucle `update_hote` exécute des pas fixes pour l'hôte et pour chaque invité actif (`pas_distant`). L'invité ne simule pas le monde : il envoie ses entrées et applique les instantanés (`appliquer_etat`) et les blocs reçus (`recevoir_bloc`).
- **Blocs** : `World` tient un `journal` optionnel (`journaliser` vrai chez l'hôte). Chaque modification de bloc y est empilée par `World::set` ; `App::tick` draine le journal après `update_hote` et l'envoie en TCP (`Bloc` ou `Blocs`). À l'arrivée d'un invité, l'hôte envoie `Bienvenue` avec `Game::blocs_modifies()` : toutes les colonnes modifiées et chargées de l'hôte, comparées à `gen.column`. Chez l'invité, un bloc dont la colonne n'est pas encore prête attend dans `blocs_attente` et s'applique dès qu'elle passe `Stage::Lit`.
- **Sauvegarde** : seul l'hôte sauvegarde (joueur 0 dans `Meta`, format solo). `Game::save` sort immédiatement si `role == Invite` ; les sorties de pause et de fin de partie font de même. L'invité n'a pas de dossier de monde.
- **Départs** : fermer un invité envoie `Deconnexion` à l'hôte, qui marque le joueur absent (`retirer_joueur_reseau`), libère le numéro et prévient les autres par toast. Fermer l'hôte envoie `Ferme` (ou ferme le TCP, ce qui produit le même effet côté client) ; l'invité revient au menu titre avec le message.
- **Rendu** : `nef.rs::joueurs_geo` dessine les avatars des autres joueurs avec le même rig que le joueur local (`avatar_geo`), en sautant le joueur local et les absents ; l'invité utilise `alpha = 1.0` car sa position vient des instantanés.
- **Synchronisation complète** : l'hôte simule et envoie les objets au sol (`DropReseau`) et ramasse pour chaque invité actif (`drops_pickup_distants`, `drops_pickup`) ; les barques (`BarqueReseau`) sont avancées une fois par l'hôte et l'invité assis rame par `barques_ramer` ; le Léviathan (`LeviReseau` : tête, traînée du corps, phase, lumières restantes) et les dards sont dessinés chez l'invité ; `meta.celestes`, `cadres`, `equerres`, `braises` et `lieux` suivent l'hôte ; les bruitages de l'image (`sfx`) partent dans l'instantané et sont joués chez l'invité avec leur position ; la raison de mort et la barque occupée sont dans `EtatJoueur`. Côté invité, les listes reçues sont bornées et assainies (piles connues, coordonnées finies, tailles maximales).

### PVP

- L'option est une case à bascule de l'écran « Héberger », activée par défaut ; elle est copiée dans `Meta.pvp` (`heberger`) au démarrage du serveur et envoyée aux invités dans `Bienvenue`.
- `Game::joueur_vise` cherche un autre joueur actif dans l'axe du regard, dans la portée d'un coup et avant le bloc visé. Dans `act`, un clic gauche quand `Meta.pvp` est vrai appelle `Game::blesser_joueur(cible, dégâts, œil de l'attaquant)` : dégâts de l'objet tenu (`items::attack`) atténués par le temps de recharge et l'armure, répit de 0,45 s (`inv_t`), recul, puis mort, chute du sac au sol et toast « X a été tué par Y » (noms dans `Game.noms`). Les dégâts passent par le même `hurt` que les autres blessures (mode créatif et mort définitive respectés).
- Un invité mort envoie `EntreeJoueur.renaitre` en cliquant sur « Rallumer » ; l'hôte appelle `Game::renaitre_joueur` qui replace l'invité au point de départ (`meta.spawn`) avec 20 de santé, sans déplacer le joueur de l'hôte.

### Limites et suite

- **Internet** : l'ouverture automatique demande une box avec UPnP activé et une vraie IP publique. Sans UPnP, l'hôte doit rediriger le port 7777 en TCP et en UDP vers son ordinateur ; le pare-feu de l'hôte (Windows) doit aussi autoriser FANAL en TCP et en UDP. En CGNAT (IP publique partagée) la redirection ne suffit pas. Si l'UDP est filtré chez un invité, le repli TCP prend le relais. Il n'y a pas encore de serveur relais public : en attendant, un réseau virtuel privé (Tailscale, ZeroTier) entre les joueurs fonctionne comme un réseau local.
- **Synchronisation** : les particules ne sont pas synchronisées (les bruitages, oui). Les créatures hostiles et le Léviathan prennent pour cible le joueur de l'hôte ; les invités voient leur état et peuvent les frapper. L'hôte ne charge le monde qu'autour de son propre joueur : un invité très éloigné voit le monde, mais ses modifications ne sont fiables que dans la zone chargée par l'hôte. Le chat n'existe pas.
- Pour la suite, voir [TODO.md](TODO.md).

Pourquoi ce choix ? Le réseau local et `std::net` évitent une dépendance lourde et gardent le projet compilable hors ligne ; l'autorité de l'hôte évite les conflits de simulation et reste simple à raisonner pour un petit groupe de joueurs ; le pas fixe rend les déplacements reproductibles d'une machine à l'autre. UPnP et le NAT par adresse apprise sont écrits à la main avec `std::net`, sans bibliothèque.

## Limites de conception

- Un seul fil pour la logique et le rendu : `Game` et `App` ne sont pas conçus pour être partagés entre fils. Les tâches de fond du monde communiquent par canal et résultats appliqués sur le fil principal.
- Le robot exige un adaptateur graphique (sauf `FANAL_API=logiciel`, DirectX 12 uniquement).
- Perte de périphérique graphique (`DeviceLost`, `OutOfMemory`, erreur de validation wgpu) : les callbacks de `Renderer` retiennent un message clair ; le jeu sauvegarde la partie, écrit `plantage.log`, affiche une boîte d'erreur sous Windows et quitte proprement. Les erreurs de surface sont reconfigurées ; il n'y a pas encore de recréation complète du `Renderer` à chaud.
- `Game` reste un objet central avec une soixantaine de champs `pub`, même si l'état d'un joueur est désormais isolé dans `Joueur`. Les tests unitaires ne couvrent que les sauvegardes et l'état des écrans de chargement ; le reste passe par des scénarios de bout en bout.
- Le texte du jeu est en français dans le code, sans internationalisation.
- Le multijoueur fonctionne en réseau local et par Internet (2 à 4 joueurs, UPnP ou redirection du port 7777 TCP+UDP, sans serveur relais). Avatars, sacs, heure, phares, blocs, créatures et bêtes, conteneurs, néfs, carillons, chantiers, progression des hameaux, objets au sol, barques, Léviathan, dards, ciel, cadres, équerres, braises, lieux, sons et morts sont synchronisés ; le PVP est réglable à la création du serveur ; la découverte d'hôte passe par le bouton « Chercher ». Les particules ne sont pas synchronisées.
- Les options de monde sont fixées à la création et ne se modifient plus. Le bloc Cadre photo retient le nom de la photo dans `Meta.cadres` mais affiche pour l'instant la même marine de nuit : projeter l'image choisie sur le bloc reste à faire. La mélodie du composeur est une grille personnelle de seize temps, distincte des carillons posés dans le monde.

Voir [TODO.md](TODO.md) pour la liste priorisée des chantiers et [CONTRIBUTING.md](CONTRIBUTING.md) pour les conventions.
