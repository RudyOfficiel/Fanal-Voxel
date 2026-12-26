# Rapport d'analyse — FANAL v1.0.3

Dépôt : `RudyOfficiel/Minecraft-Voxels` (branche `main`, commit `7232db5`, import de `nait-mp4/fanal`).
Périmètre : tout le dépôt (code source, shaders, tests, CI, paquets, documentation, captures).

## Méthode

- Lecture et revue statique de l'ensemble du dépôt (41 fichiers `.rs`, 8 shaders `.wgsl`, ~20 650 lignes dont 2 363 de tests).
- Audit indépendant complémentaire avec Rust 1.101 (Linux) : `cargo check --locked` (avec et sans la fonctionnalité `robot`) passe, `cargo clippy` échoue (23 erreurs, 102 avertissements), `cargo fmt --check` montre 1 440 écarts.
- Ce qui n'a pas pu être vérifié ici : lancer le jeu ou le harnais de test (il faut une carte graphique ; il n'y en a pas dans cet environnement). Les comportements décrits ci-dessous viennent de la lecture du code, pas d'une exécution.

## En bref

C'est un projet solo remarquable pour sa taille et son délai (22 versions en ~4 h selon `VERSIONS.md`) : un jeu voxel complet, original, sans aucun contenu externe, avec un moteur sérieux et un harnais de test intégré rare pour un projet de cette ampleur. Les faiblesses ne sont pas dans l'idée ni dans les fonctionnalités, mais dans ce qui rend un dépôt facile à reprendre et à faire durer : licence absente, code non formaté, avertissements ignorés, architecture centralisée dans un seul gros objet, tests non exécutés automatiquement, et quelques risques de fiabilité GPU et de perte silencieuse de sauvegarde.

## Ce qui est bien

### 1. Le jeu et son idée
- Concept original et lisible : **la lumière est une matière** (pierre de veille / pierre d'ombre, lentilles, miroirs, vitraux, équerre, carillons, nefs, marée d'encre, Léviathan). Le README explique clairement les règles et donne une première journée guidée.
- Contenu très large et cohérent : 9 biomes, grottes à 4 milieux, météo, mer, barque, hameaux qui se rebâtissent, habitants et troc, gobe-lueur, lanternes célestes, mode photo, carnet et carte, 22 versions documentées.
- Honnêteté sur les limites : section « Limites connues » dans le README (`README.md:89-96`), défauts connus à chaque version dans `VERSIONS.md`.

### 2. Zéro dépendance à des ressources externes
- Textures procédurales (`src/textures.rs`), police pixel maison (`src/font.rs`), sons synthétisés (`src/audio.rs`), modèles voxel sculptés par code (`src/sculpt.rs`, `src/models.rs`), icône générée à la volée (`src/main.rs:284`).
- Aucun risque de licence tierce sur des images, sons ou polices. C'est un vrai atout.

### 3. Un moteur voxel solide
- Sections de blocs en deux formes (`Uni` / `Dense`) avec partage par comptage de références (`src/world.rs:16-46`) : la mémoire reste petite quand de grandes zones sont uniformes.
- Génération, éclairage et maillage déportés dans des tâches de fond avec file priorisée (`src/world.rs:106-172`, `462-494`), donc le rendu n'attend pas le terrain.
- Rendu complet et maîtrisé : wgpu 24, ombres en cascade, HDR, MSAA, bloom, eau avec réflexion/réfraction, volumes, terrain lointain, ciel et météo (`src/render.rs`, 8 shaders WGSL).
- Précaution anti-emballement mémoire : deux images d'avance au plus (`src/render.rs:1084-1087`), corrigé en v1.0.2.

### 4. Séparation rendu / logique
- `Game::frame()` produit une description de l'image, `Renderer::draw` la consomme. La logique est testable sans fenêtre.
- `src/input.rs` abstraction clavier/souris : le même code sert au jeu et au robot de test. Bonne idée.

### 5. Disciplines saines
- **1 seul `unsafe` dans tout le code**, confiné à la mesure de mémoire Windows des tests (`src/tests.rs:1812`).
- Aucun `TODO`/`FIXME` oublié.
- Hook de panique qui écrit `plantage.log` à côté des mondes (`src/main.rs:297-302`).
- Sauvegarde par fichier temporaire puis renommage (`src/game.rs:300-310`, `src/save.rs:100-102`), colonnes compressées en zlib, `#[serde(default)]` pour la compatibilité des anciens mondes.
- `Cargo.lock` présent, builds CI en `--locked`.

### 6. Un harnais de test intégré impressionnant
- `src/tests.rs` (2 363 lignes) : 24 scénarios pilotés au clavier/souris simulés (base, survie, bêtes, phare, nef, temps, carnet, léviathan, partie, grotte, bâtir, rayon, hameau, mer, photo, équerre, chant, gobe-lueur, céleste, anciens, touches, vitrail, singe au hasard 45 s…).
- Outils de mesure : performances avec centiles, mémoire, captures (`src/tools.rs`).
- Protégé par une fonctionnalité de compilation `robot` : le jeu distribué ne contient pas les outils (`Cargo.toml`, `src/main.rs:17-26`, `src/main.rs:312-313`).

### 7. CI et paquets soignés
- `.github/workflows/paquets.yml` : sur tag `v*` ou lancement manuel → construit avec `robot`, exécute le scénario `nef`, vérifie par recherche de texte que le marqueur du robot n'est pas resté dans l'exécutable livré, compile en release, fabrique l'installateur Inno Setup, installe réellement le jeu et vérifie qu'il reste ouvert 45 s, puis publie la version GitHub.
- `outils/paquets/fanal.iss` : installation par utilisateur sans droits administrateur, les mondes survivent aux mises à jour et à la désinstallation.
- `.cargo/config.toml` : bibliothèque C statique, l'exécutable démarre sur un Windows neuf.

## Ce qui n'est pas bien (à traiter en priorité)

### P0 — à régler avant de s'appuyer sur le dépôt

1. **Aucune licence.** Pas de fichier `LICENSE`, pas de champ `license`, `authors` ni `repository` dans `Cargo.toml`. Par défaut, tous droits réservés : personne ne peut légalement contribuer ni redistribuer. À trancher explicitement (MIT, Apache-2.0, GPL…).

2. **Perte silencieuse de géométrie sur la carte graphique.** `Arena::alloc` renvoie une plage vide sans erreur quand la réserve est pleine (`src/render.rs:143`) et `upload` abandonne sans message si la liste d'emplacements est vide (`src/render.rs:647`). Seuls les **modèles** savent s'agrandir (`grow_models`, `src/render.rs:599-610`). Les sections de blocs (quads, détails, eau…) peuvent donc disparaître sans un mot : c'est exactement la classe de bug corrigée en v1.0.1 pour les modèles. Prévoir la même croissance ou, au minimum, un message clair et visible.

3. **Mémoire vidéo fixe et très élevée.** L'arène des détails réserve 15 728 640 × 16 octets, soit **240 Mo d'un coup** (`src/render.rs:403`), l'arène des quads jusqu'à **192 Mo** (`src/render.rs:402`), plus les modèles, instances, particules et l'interface. L'application exige `max_buffer_size: 256 Mo` (`src/render.rs:330`). Sur une carte intégrée ou une carte à 2–4 Go, la création peut échouer au démarrage sans repli. Réduire les tailles initiales et les faire croître à la demande.

4. **Aucune gestion de la perte du périphérique graphique.** Pas de reprise sur `DeviceLost` / `OutOfMemory`. Toute erreur de surface autre qu'un délai dépasse force `dirty = true` (`src/main.rs:240-241`), ce qui reconfigure indéfiniment sans message. Une erreur de validation wgpu fait planter le jeu (le journal `plantage.log` limite les dégâts).

### P1 — qualité et fiabilité

5. **Objet-dieu `Game`.** Environ 90 champs, presque tous `pub`, dans `src/game.rs:107-215`, et `impl Game` éclaté sur 17 fichiers (`mobs.rs` 1 293 l., `game.rs` 1 069 l., `survie.rs` 723 l., `nef.rs` 544 l., `leviathan.rs` 502 l.…). Tout module peut modifier tout l'état ; chaque évolution touche plusieurs fichiers. À découper progressivement par domaine (inventaire, combat, néf, chantier, ciel…).

6. **Fichiers et fonctions monolithiques.** `src/app.rs` mêle menus, HUD, mode photo, réglages, liste des mondes et génération d'icônes ; `src/render.rs` fait ~1 160 lignes (création GPU + rendu + captures) ; `textures::paint` (`src/textures.rs:248`) fait 698 lignes ; `tools::run` fait 482 lignes. Difficile à lire et à faire évoluer.

7. **Style jamais formaté, avertissements ignorés.**
   - `cargo fmt --check` : 1 440 écarts, 370 lignes de plus de 160 caractères (jusqu'à 505 dans `src/items.rs:326`).
   - `cargo clippy` : 23 erreurs, dont des constantes π/τ approximées (`3.14`, `6.283`) dans `audio.rs`, `mesh.rs`, `meteo.rs`, `optique.rs`… et 102 avertissements.
   - 16 à 23 avertissements rustc de code mort dans le build livré (constantes de blocs, `clear_world`, `mix`…).
   Sans formatage ni clippy propre, chaque modification est plus risquée.

8. **Tests non exécutés automatiquement.** Aucun test `#[test]` ; tout passe par le binaire et une carte graphique. La CI n'exécute qu'**1 scénario sur 24** (`nef`) et seulement sur tag ou lancement manuel : aucune vérification sur push ni pull request. Le mode `FANAL_API=logiciel` force DirectX 12 (`src/render.rs:312-317`), donc Windows uniquement. Objectif utile : CI sur push/PR avec compilation (avec et sans `robot`) + au moins quelques scénarios, et tests purs sans GPU pour la logique (recettes, inventaire, sauvegarde, génération).

9. **Erreurs de sauvegarde avalées.** `create_dir_all` ignoré (`src/game.rs:246`), écriture de `monde.json` sans retour ni message au joueur (`src/game.rs:300-310`), `Store::flush` silencieux en cas d'échec disque (`src/save.rs:100-102`). Une sauvegarde perdue serait invisible.

10. **État global non borné.** `ruins::CACHE` (`src/ruins.rs:14`) n'est jamais purgée et grossit avec l'exploration et les graines ; `touches::NOMS` est un statique mutable (`src/touches.rs:19`). Les `.lock().unwrap()` se répètent (`world.rs:132/166`, `ruins.rs:17/21`, `save.rs:45/80`) : une panique dans un thread empoisonne le verrou et fait planter le reste.

11. **Limite d'instances non contrôlée.** Dans `src/render.rs` (~810-820), l'écriture du tampon d'instances est plafonnée à 8 192 mais la liste `view_calls` ne l'est pas : au-delà, indices incohérents. Peu probable aujourd'hui, latent.

### P2 — finitions, documentation, accessibilité

12. **Pas de mode d'emploi développeur.** Le README explique l'installation pour les joueurs, mais pas comment compiler (`cargo build --release`), lancer les tests (`--test nef` avec `FANAL_MONDES` vers un dossier jetable, fonctionnalité `robot`), ni les prérequis (Windows, carte Vulkan/DX12, sous Linux `libasound2-dev`). Pas de crédits ni de guide de contribution.

13. **Résidus macOS contradictoires.** Le projet est Windows uniquement (README, CI, dernier commit « Windows uniquement »), mais il reste du code macOS : `src/save.rs:109-116` (Application Support), commentaires Metal/macOS (`src/render.rs:316-324`, `src/main.rs:270`). À nettoyer ou à assumer.

14. **Dépôt lourd pour rien.** `captures/` pèse **165 Mo** sur 166 Mo de projet (une quarantaine de PNG). Convertir en WebP/JPEG ou garder quelques captures clés allégerait fortement les clones.

15. **Démarrage.** La banque de sons est entièrement synthétisée même quand le son est coupé (`src/audio.rs:613`), et `panorama()` recrée un `World` complet et son pool de threads au démarrage puis à chaque retour au menu (`src/app.rs:131-143`). Le temps de lancement peut s'en ressentir.

16. **Accessibilité et confort.** Texte du jeu en français codé en dur (aucune traduction possible sans toucher au code), police pixel unique de 7 px, trois tailles d'interface, souris non réassignable (déjà listé comme limite), pas de mode daltonien, pas de manette. La boucle redessine en continu (`ControlFlow::Poll` + `request_redraw`, `src/main.rs:317`, `src/main.rs:276-282`) : consommation CPU/GPU élevée si la synchro verticale est désactivée.

17. **Outils mêlés.** `src/tools.rs` (~600 lignes) mêle mise en scène des captures, lanceur de tests et mesures. À séparer par rôle, même derrière la fonctionnalité `robot`.

### Détails mineurs
- Le README pointe vers `../../releases/latest/...` : valable sur GitHub, pas hors ligne.
- `src/tests.rs` contient déjà quelques `.unwrap()`/`.expect()` (normal dans un harnais) ; hors tests et outils, les `unwrap` restants sont surtout des verrous et des hypothèses d'initialisation, à documenter ou sécuriser au fil de l'eau.
- `VERSIONS.md` indique « Date : 24/25 décembre 2026 (hors défi) » : cohérent avec l'historique importé, rien à corriger.

## Recommandations, dans l'ordre

1. Choisir et ajouter une **licence** (`LICENSE` + champs `license`, `authors`, `repository` dans `Cargo.toml`).
2. Ajouter au README une section **« Développer »** : compiler, lancer, tester, prérequis, où sont les sauvegardes.
3. Rendre le dépôt **propre** : `cargo fmt` (avec un `rustfmt.toml` si le style dense est voulu), corriger les erreurs clippy (remplacer `3.14` par `PI`/`TAU`), supprimer le code mort, activer `-D warnings` en CI.
4. Ajouter une **CI sur push/PR** : `cargo check`/`clippy`/`fmt --check`, build avec et sans `robot`, et si possible les scénarios sur un bureau Windows.
5. Fiabiliser le **GPU** : faire croître les arènes quads/détails comme les modèles, réduire les réservations initiales, journaliser un échec d'allocation, prévoir un message/une reprise sur perte de périphérique.
6. Rendre les **échecs de sauvegarde visibles** (message au joueur, journal).
7. Découper progressivement `Game`, `app.rs`, `render.rs` et les fonctions géantes, et séparer `tools.rs` par rôle.
8. Borner ou vider `ruins::CACHE` ; éviter les verrous non empoisonnables (`parking_lot` ou gestion de l'empoisonnement).
9. Alléger `captures/` (WebP/JPEG) et nettoyer les restes macOS si le Windows uniquement est définitif.

## Conclusion

Le jeu est bon et le moteur est sérieux. Le dépôt, lui, est celui d'un sprint de 4 heures : très productif, mais pas encore rangé pour durer. Les trois chantiers les plus utiles sont la licence, une CI qui vérifie chaque modification, et la fiabilité GPU/sauvegarde. Le reste est du nettoyage progressif.
