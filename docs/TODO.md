# TODO — feuille de route de FANAL

Liste priorisée des chantiers, tirée de l'[audit complet](../RAPPORT-ANALYSE.md). Chaque entrée indique le problème, les fichiers concernés et l'effort estimé (S : quelques heures, M : une journée, L : plusieurs jours). Cochez au fur et à mesure.

## Fait récemment

- [x] Ajouter la licence MIT (`LICENSE`) et les champs `license`, `authors`, `repository` dans `Cargo.toml`.
- [x] Ajouter une section « Développer » au [README](../README.md#développer) : prérequis, compilation, lancement, tests, sauvegardes.
- [x] Ajouter la documentation : [ARCHITECTURE.md](ARCHITECTURE.md), [TESTS.md](TESTS.md), [CONTRIBUTING.md](CONTRIBUTING.md), [GLOSSAIRE.md](GLOSSAIRE.md), ce fichier, et le [rapport d'analyse](../RAPPORT-ANALYSE.md).
- [x] Rendre les sauvegardes fiables (v1.0.4) : échecs d'écriture signalés à l'écran et dans `plantage.log`, régions illisibles mises de côté (`.corrompu`), `monde.json` abîmé restauré depuis `monde.json.bak`, scénario `hameau` qui repose le joueur au sol avant de quitter.

## P0 — fiabilité, à traiter avant de s'appuyer sur le dépôt

- [ ] **Perte silencieuse de géométrie GPU** — `Arena::alloc` renvoie une plage vide sans erreur quand la réserve est pleine (`src/render.rs:138-149`) ; `upload` abandonne sans message si un emplacement manque (`src/render.rs:647`) ; seuls les modèles savent grandir (`grow_models`, `src/render.rs:602-610`). *Action* : faire grandir (ou signaler) `quads` et `detail` comme `models`, journaliser tout échec d'allocation. *Effort : M.*
- [ ] **Empreinte VRAM énorme et fixe** — arène `detail` : 15 728 640 × 16 o ≈ **240 Mio** réservés d'emblée (`src/render.rs:403`) ; arène `quads` jusqu'à 192 Mio (`src/render.rs:402`) ; `max_buffer_size: 256 Mio` exigé (`src/render.rs:330`). Risque d'échec au démarrage sur carte intégrée ou carte 2–4 Go. *Action* : tailles initiales réduites et croissance à la demande ; repli si la limite n'est pas atteignable. *Effort : M/L.*
- [ ] **Aucune reprise sur perte de périphérique ou manque de mémoire GPU** — pas de gestion de `DeviceLost` / `OutOfMemory` ; toute erreur de surface est traitée par `dirty = true` (`src/main.rs:240-241`), ce qui reconfigure en boucle ; une erreur de validation wgpu panique. *Action* : au minimum un message clair et une sortie propre ; ensuite, une tentative de recréation du `Renderer` (et de la surface). *Effort : L.*

## P1 — qualité et fiabilité

- [ ] **Formater le code** — `cargo fmt --check` montre 1 440 écarts, 370 lignes de plus de 160 caractères (jusqu'à 505 dans `src/items.rs:326`). *Action* : décider d'un style (ajouter `rustfmt.toml` si le style dense est voulu), formater module par module, ou au moins les fichiers touchés. *Effort : S/M.*
- [ ] **Faire passer `cargo clippy`** — 23 erreurs (constantes π/τ approchées `3.14`, `6.283` dans `src/audio.rs`, `src/mesh.rs:618`, `src/meteo.rs:158`, `src/optique.rs:271`…) et 102 avertissements. *Action* : remplacer par `PI` / `TAU`, corriger les avertissements, ajouter `-D warnings` en CI. *Effort : S/M.*
- [ ] **Supprimer le code mort** — 16 à 23 avertissements rustc dans le build livré (constantes de blocs, variantes d'énumérations, `clear_world`, `mix`…). *Effort : S.*
- [ ] **CI sur push et pull request** — la CI n'existe que sur tag `v*` ou lancement manuel, et n'exécute qu'**1 scénario sur 24** (`nef`, `.github/workflows/paquets.yml:22`). *Action* : un travail rapide sur push/PR : `cargo fmt --check`, `cargo clippy`, `cargo check` avec et sans `robot`, puis les scénarios sur le bureau Windows. *Effort : M.*
- [ ] **Tests unitaires purs (sans GPU)** — 0 `#[test]` ; tout passe par un scénario graphique. *Action* : tester en `#[test]` les recettes, l'inventaire, les formats de sauvegarde, `seed_from` et la génération, les touches, les transformations. *Effort : M.*
- [ ] **Découper l'objet `Game`** — ~90 champs `pub` (`src/game.rs:107-215`), comportement éparpillé sur 17 fichiers (`mobs.rs` 1 293 l., `game.rs` 1 069 l., `survie.rs` 723 l., `nef.rs` 544 l., `leviathan.rs` 502 l.…). *Action* : extraire progressivement des sous-objets possédés (inventaire, combat, néf, chantier, ciel, effets), en commençant par le plus indépendant. *Effort : L.*
- [ ] **Découper les fichiers et fonctions géants** — `src/app.rs` (998 l. : menus, HUD, mode photo, réglages, mondes, icônes), `src/render.rs` (1 159 l. : `new` ~300 l., `draw` ~390 l.), `textures::paint` (698 l., `src/textures.rs:248`), `tools::run` (482 l., `src/tools.rs:51`). *Effort : M/L.*
- [ ] **Borner ou vider les caches globaux** — `ruins::CACHE` (`src/ruins.rs:14`) n'est jamais purgée ; `touches::NOMS` est un statique mutable (`src/touches.rs:19`). *Action* : cache limité ou lié au monde ; état possédé par `App`. *Effort : S.*
- [ ] **Verrous empoisonnables** — `.lock().unwrap()` répété (`src/world.rs:132/166`, `src/ruins.rs:17/21`, `src/save.rs:45/80/87`). Une panique dans une tâche de fond fait ensuite paniquer tout le jeu. *Action* : `parking_lot`, ou traiter l'empoisonnement. *Effort : S/M.*
- [ ] **Plafonner `view_calls`** — l'écriture des instances est plafonnée à 8 192, la liste `view_calls` ne l'est pas (`src/render.rs:810-820`). *Action* : même plafond des deux côtés. *Effort : S.*

## P2 — finitions, documentation, accessibilité

- [ ] **Nettoyer les restes macOS** — `src/save.rs:109-116` (Application Support), commentaires Metal/macOS (`src/render.rs:316-324`, `src/main.rs:270`) alors que le projet est Windows uniquement. *Effort : S.*
- [ ] **Alléger les captures** — `captures/` pèse 165 Mo sur 166 Mo de dépôt. *Action* : convertir en WebP ou JPEG, ou ne garder que les captures clés. *Effort : S.*
- [ ] **Démarrage plus léger** — la banque de sons est entièrement synthétisée même son coupé (`src/audio.rs:613`) ; `panorama()` recrée un `World` complet et son pool de tâches au démarrage et à chaque retour au menu (`src/app.rs:131-143`). *Effort : S/M.*
- [ ] **Séparer les rôles de `tools.rs`** — mise en scène des captures (~600 lignes), lanceur de tests, mesures. *Effort : S.*
- [ ] **Accessibilité** — texte français codé en dur (aucune traduction), police pixel unique de 7 px, trois tailles d'interface, souris non réassignable, pas de manette, pas de sous-titres de sons. *Effort : M/L, par morceaux.*
- [ ] **Boucle de rendu** — `ControlFlow::Poll` + redessin permanent (`src/main.rs:317`, `276-282`) : consommation élevée si la synchro verticale est désactivée. *Action* : mode « attente d'événements » quand rien ne bouge. *Effort : S/M.*
- [ ] **Outils de projet** — ajouter `rust-toolchain.toml`, `.editorconfig` ; compléter la section « Développer » quand la CI change. *Effort : S.*
- [ ] **Lien de téléchargement hors ligne** — `README.md:15` pointe vers `../../releases/latest/...`, valable sur GitHub seulement. *Action* : le préciser ou pointer vers la page Releases. *Effort : S.*

## Idées / plus tard

- [ ] Traduction anglaise du jeu (préparer les chaînes).
- [ ] Manette et réassignation des boutons de souris.
- [ ] Mode daltonien et sous-titres des sons.
- [ ] Exécuter les 24 scénarios du robot en CI sur un bureau Windows (ou via `FANAL_API=logiciel`), et publier le rapport.
- [ ] Prises de vues automatiques pour comparer les rendus entre versions.
- [ ] Multijoueur : hors périmètre pour l'instant (monde et sauvegardes conçus pour un joueur seul).
