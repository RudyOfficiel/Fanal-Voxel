# TODO — feuille de route de FANAL

Liste priorisée des chantiers, tirée du [rapport d'analyse](../RAPPORT-ANALYSE.md) (révisé le 26 décembre 2026). Chaque entrée indique le problème, les fichiers concernés et l'effort estimé (S : quelques heures, M : une journée, L : plusieurs jours). Cochez au fur et à mesure.

## Fait récemment

- [x] Ajouter la licence MIT (`LICENSE`) et les champs `license`, `authors`, `repository` dans `Cargo.toml` (dépôt corrigé vers `RudyOfficiel/Fanal-Voxel`).
- [x] Ajouter une section « Développer » au [README](../README.md#développer) : prérequis, compilation, lancement, tests, sauvegardes.
- [x] Ajouter la documentation : [ARCHITECTURE.md](ARCHITECTURE.md), [TESTS.md](TESTS.md), [CONTRIBUTING.md](CONTRIBUTING.md), [GLOSSAIRE.md](GLOSSAIRE.md), ce fichier, et le [rapport d'analyse](../RAPPORT-ANALYSE.md), remis à jour.
- [x] Rendre les sauvegardes fiables (v1.0.4) : échecs d'écriture signalés à l'écran et dans `plantage.log`, régions illisibles mises de côté (`.corrompu`), `monde.json` abîmé restauré depuis `monde.json.bak`, scénario `hameau` qui repose le joueur au sol avant de quitter.
- [x] Formatage `cargo fmt` sur tout le dépôt ; `cargo clippy -- -D warnings` propre avec et sans `robot` ; code mort supprimé ou justifié (identifiants de blocs, variantes d'ingrédients, code réservé au robot, `too_many_arguments` dans `Cargo.toml`).
- [x] CI de pull request (`.github/workflows/ci.yml`) : formatage, Clippy, tests sans GPU sous Ubuntu et Windows, compilation du jeu livré.
- [x] Écrans de chargement (v1.0.5) : lancement (avant la scène du menu), création et ouverture d'un monde ; scène de nuit au phare, barre de progression qui suit le vrai travail sans reculer, fondu enchaîné ; banque de sons synthétisée dans un fil. Couverts par trois tests unitaires et le scénario robot `chargement`.
- [x] Tests unitaires sans GPU (10, dans `src/save.rs`, `src/game.rs` et `src/chargement.rs`) : format strict des colonnes, quarantaine `.corrompu`, colonne refusée retirée et fichier réécrit, remplacement atomique répété (Windows), restauration `monde.json.bak`, progression et textes des écrans de chargement.
- [x] Remplacement sûr des fichiers (`save::remplacer`) : renommage avec essais puis repli par copie, car Windows peut refuser le remplacement si un antivirus tient le fichier ouvert ; chemins de sauvegarde écrits par `save::ecrire_atomique` (`sync_all` + `.tmp`).
- [x] Rendu : réserves GPU initiales réduites (16 Mio pour les quads, 32 Mio pour les détails, au lieu de 192 et 240 Mio), croissance des arènes `quads` et `detail` par copie côté carte, limites demandées bornées à celles de la carte, échecs d'allocation signalés (toast + journal) sans jamais insérer une section à moitié. Éprouvé sous llvmpipe (Vulkan logiciel) avec `FANAL_ARENE_ESSAI=1`.

## P0 — fiabilité, à traiter avant de s'appuyer sur le dépôt

- [ ] **Aucune reprise sur perte de périphérique ou manque de mémoire GPU** — pas de gestion de `DeviceLost` / `OutOfMemory` ; toute erreur de surface est traitée par `dirty = true` (`src/main.rs`), ce qui reconfigure en boucle ; une erreur de validation wgpu panique. *Action* : au minimum un message clair et une sortie propre ; ensuite, une tentative de recréation du `Renderer` (et de la surface). *Effort : L.*
- [ ] **Essai sur une vraie carte modeste** — les arènes et leur croissance ont été éprouvées sous llvmpipe (processeur, Vulkan logiciel) et par `FANAL_ARENE_ESSAI=1`, pas encore sur une carte intégrée physique ou une carte à 2–4 Go. *Effort : S.*

## P1 — qualité et fiabilité

- [ ] **Scénarios du robot en CI** — la CI de PR ne lance que les tests sans GPU ; les 23 scénarios et le singe ne tournent que sur tag `v*` (et seulement `nef`). *Action* : lancer quelques scénarios sur `windows-latest` (ou via `FANAL_API=logiciel`) à chaque pull request. *Effort : M.*
- [ ] **Étendre les tests unitaires sans GPU** — 10 tests couvrent les sauvegardes et l'état des écrans de chargement ; reste : recettes, inventaire, `seed_from` et génération, touches, transformations. *Effort : M.*
- [ ] **Découper l'objet `Game`** — ~90 champs `pub` (`src/game.rs`), comportement éparpillé sur 17 fichiers (`mobs.rs`, `game.rs`, `survie.rs`, `nef.rs`, `leviathan.rs`…). *Action* : extraire progressivement des sous-objets possédés (inventaire, combat, néf, chantier, ciel, effets), en commençant par le plus indépendant. *Effort : L.*
- [ ] **Découper les fichiers et fonctions géants** — `src/app.rs` (menus, HUD, mode photo, réglages, mondes, icônes), `src/render.rs` (création GPU + rendu + captures), `textures::paint`, `tools::run`. *Effort : M/L.*
- [ ] **Borner ou vider les caches globaux** — `ruins::CACHE` n'est jamais purgée ; `touches::NOMS` est un statique mutable. *Action* : cache limité ou lié au monde ; état possédé par `App`. *Effort : S.*
- [ ] **Verrous empoisonnables** — `.lock().unwrap()` répété (`src/world.rs`, `src/ruins.rs`, `src/save.rs`). Une panique dans une tâche de fond fait ensuite paniquer tout le jeu. *Action* : `parking_lot`, ou traiter l'empoisonnement. *Effort : S/M.*
- [ ] **Plafonner `view_calls`** — l'écriture des instances est plafonnée à 8 192, la liste `view_calls` ne l'est pas (`src/render.rs`). *Action* : même plafond des deux côtés. *Effort : S.*
- [ ] **`FANAL_API=logiciel` limité à Windows** — le repli logiciel force DirectX 12 ; sous Linux, llvmpipe (Vulkan) sert d'adaptateur de test mais rien n'est prévu dans le jeu. *Effort : S.*

## P2 — finitions, documentation, accessibilité

- [ ] **Nettoyer les restes macOS** — `src/save.rs` (Application Support), commentaires Metal/macOS (`src/render.rs`, `src/main.rs`) alors que le projet est Windows uniquement. *Effort : S.*
- [ ] **Alléger les captures** — `captures/` pèse environ 165 Mo. *Action* : convertir en WebP ou JPEG, ou ne garder que les captures clés. *Effort : S.*
- [ ] **Démarrage plus léger** — la banque de sons est maintenant synthétisée dans un fil derrière l'écran de chargement, mais reste entièrement calculée même son coupé ; `panorama()` recrée un `World` complet et son pool de tâches au démarrage et à chaque retour au menu. *Effort : S/M.*
- [ ] **Séparer les rôles de `tools.rs`** — mise en scène des captures (~600 lignes), lanceur de tests, mesures. *Effort : S.*
- [ ] **Accessibilité** — texte français codé en dur (aucune traduction), police pixel unique de 7 px, trois tailles d'interface, souris non réassignable, pas de manette, pas de sous-titres de sons. *Effort : M/L, par morceaux.*
- [ ] **Boucle de rendu** — `ControlFlow::Poll` + redessin permanent : consommation élevée si la synchro verticale est désactivée. *Action* : mode « attente d'événements » quand rien ne bouge. *Effort : S/M.*
- [ ] **Outils de projet** — ajouter `rust-toolchain.toml`, `.editorconfig` ; compléter la section « Développer » quand la CI change. *Effort : S.*
- [ ] **Lien de téléchargement hors ligne** — `README.md` pointe vers `../../releases/latest/...`, valable sur GitHub seulement. *Action* : le préciser ou pointer vers la page Releases. *Effort : S.*

## Idées / plus tard

- [ ] Traduction anglaise du jeu (préparer les chaînes).
- [ ] Manette et réassignation des boutons de souris.
- [ ] Mode daltonien et sous-titres des sons.
- [ ] Prises de vues automatiques pour comparer les rendus entre versions.
- [ ] Multijoueur : hors périmètre pour l'instant (monde et sauvegardes conçus pour un joueur seul).
