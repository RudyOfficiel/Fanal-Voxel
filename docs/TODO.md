# TODO — feuille de route de FANAL

Liste priorisée des chantiers, tirée du [rapport d'analyse](../RAPPORT-ANALYSE.md) (révisé le 26 décembre 2026), complétée par les envies prioritaires et les idées de jeu. Chaque entrée indique le problème ou l'idée, les fichiers concernés quand ils sont connus, et l'effort estimé (S : quelques heures, M : une journée, L : plusieurs jours, XL : plusieurs semaines). Cochez au fur et à mesure.

## Fait récemment

- [x] Ajouter la licence MIT (`LICENSE`) et les champs `license`, `authors`, `repository` dans `Cargo.toml` (dépôt corrigé vers `RudyOfficiel/Fanal-Voxel`).
- [x] Ajouter une section « Développer » au [README](../README.md#développer) : prérequis, compilation, lancement, tests, sauvegardes.
- [x] Ajouter la documentation : [ARCHITECTURE.md](ARCHITECTURE.md), [TESTS.md](TESTS.md), [CONTRIBUTING.md](CONTRIBUTING.md), [GLOSSAIRE.md](GLOSSAIRE.md), ce fichier, et le [rapport d'analyse](../RAPPORT-ANALYSE.md), remis à jour.
- [x] Rendre les sauvegardes fiables (v1.0.4) : échecs d'écriture signalés à l'écran et dans `plantage.log`, régions illisibles mises de côté (`.corrompu`), `monde.json` abîmé restauré depuis `monde.json.bak`, scénario `hameau` qui repose le joueur au sol avant de quitter.
- [x] Formatage `cargo fmt` sur tout le dépôt ; `cargo clippy -- -D warnings` propre avec et sans `robot` ; code mort supprimé ou justifié (identifiants de blocs, variantes d'ingrédients, code réservé au robot, `too_many_arguments` dans `Cargo.toml`).
- [x] CI de pull request (`.github/workflows/ci.yml`) : formatage, Clippy, tests sans GPU sous Ubuntu et Windows, compilation du jeu livré.
- [x] Écrans de chargement (v1.0.5) : lancement (avant la scène du menu), création et ouverture d'un monde ; scène de nuit au phare, barre de progression qui suit le vrai travail sans reculer, fondu enchaîné ; banque de sons synthétisée dans un fil. Couverts par trois tests unitaires et le scénario robot `chargement`.
- [x] Écran de crédits et boussole retravaillée (v1.0.6) : écran de crédits (`src/credits.rs`) accessible depuis le menu titre et la pause, scénario robot `credits` ; boussole en ruban d'encre et de laiton (fond, graduations, points cardinaux, nord doré), icônes de phares et de retour, flèche au bord quand le prochain phare éteint approche du bord ou sort du ruban, avec son nom et sa distance.
- [x] Multijoueur coopératif, étape 1 (v1.0.7) : tout l'état d'un joueur est extrait dans `Joueur` (`src/joueur.rs` : avatar, sac, main, équipement, santé, faim, souffle, statuts, minage en cours, truelle, optique, chant, plan du hameau et gestes annulables), `Game.joueurs` et `Game.local`, accès solo conservé par `Deref`, sauvegarde de l'hôte (joueur 0) dans `Meta` ; bouton « Multijoueur » sous « Nouveau monde » dans le menu titre, ouvrant un écran d'attente (`Screen::Multiplayer`, « Créer un serveur » désactivé pour l'instant) ; scénario robot `coop` (16 vérifications). Le réseau, la création de serveur et les écrans « Héberger » / « Rejoindre » restent à faire.
- [x] Tests unitaires sans GPU (11, dans `src/save.rs`, `src/game.rs`, `src/chargement.rs` et `src/credits.rs`) : format strict des colonnes, quarantaine `.corrompu`, colonne refusée retirée et fichier réécrit, remplacement atomique répété (Windows), restauration `monde.json.bak`, progression et textes des écrans de chargement, textes des crédits.
- [x] Remplacement sûr des fichiers (`save::remplacer`) : renommage avec essais puis repli par copie, car Windows peut refuser le remplacement si un antivirus tient le fichier ouvert ; chemins de sauvegarde écrits par `save::ecrire_atomique` (`sync_all` + `.tmp`).
- [x] Rendu : réserves GPU initiales réduites (16 Mio pour les quads, 32 Mio pour les détails, au lieu de 192 et 240 Mio), croissance des arènes `quads` et `detail` par copie côté carte, limites demandées bornées à celles de la carte, échecs d'allocation signalés (toast + journal) sans jamais insérer une section à moitié. Éprouvé sous llvmpipe (Vulkan logiciel) avec `FANAL_ARENE_ESSAI=1`.

## Envies prioritaires (nouveaux chantiers)

- [x] **Écran de crédits** — un écran dédié, accessible depuis le menu titre et depuis la pause : conception et code (RudyOfficiel, Rudy Gimenez), remerciements (nait-mp4, FreeBuff, Claude), musique et bruits synthétisés, textures, police et créatures produites par le code de ce dépôt, outils libres (Rust, wgpu, winit, cpal, serde, flate2, png) et la mention « FANAL est un jeu original : moteur, textures, icônes, police, créatures et sons sont produits par le code du dépôt ». *Fait* : textes dans `src/credits.rs`, `Screen::Credits` dans `src/app.rs`, entrée dans le menu titre et dans le menu pause, bouton « Retour » et Échap, scénario robot `credits`. *Effort : S.*
- [ ] **Multijoueur coopératif** — jouer à 2 à 4 dans le même monde : explorer, rallumer les phares, bâtir une nef et tenir la nuit ensemble. *Étape 1 faite* : tout l'état d'un joueur (position, sac, main, équipement, santé, faim, souffle, statuts, minage, truelle, optique, chant, plan, gestes) vit dans `Joueur` (`src/joueur.rs`) ; `Game` tient `joueurs: Vec<Joueur>` et `local`, ajoute un joueur avec `ajouter_joueur()`, et garde l'accès solo `g.pl`, `g.inv`, `g.hp`… par `Deref` vers le joueur actif ; `Game::save` écrit le joueur 0 (hôte) dans le format solo ; entrée « Multijoueur » dans le menu titre ouvrant un écran d'attente (création de serveur à venir) ; scénario `coop` (deux joueurs sur la même machine et vérification du menu). *Reste par étapes* : (1) simulation à pas fixe reproductible pour tous les joueurs ; (2) autorité de l'hôte — l'hôte tient le monde, le temps, les bêtes, les blocs et les sauvegardes, les invités envoient leurs entrées ; (3) réseau local d'abord avec `std::net` (UDP pour les positions et les coups, TCP pour l'arrivée et les morceaux de monde), sans nouvelle dépendance ; (4) écrans « Héberger » et « Rejoindre » (adresse ou détection sur le réseau local), choix du monde et des droits (les invités peuvent casser et poser, ou non) ; (5) synchronisation des blocs modifiés, des conteneurs, des néfs, des phares, des créatures et des lanternes ; (6) test avec deux robots en réseau (`--test multi`). Le solo doit rester identique. *Effort : XL, à découper en plusieurs versions.*

## P0 — fiabilité, à traiter avant de s'appuyer sur le dépôt

- [ ] **Aucune reprise sur perte de périphérique ou manque de mémoire GPU** — pas de gestion de `DeviceLost` / `OutOfMemory` ; toute erreur de surface est traitée par `dirty = true` (`src/main.rs`), ce qui reconfigure en boucle ; une erreur de validation wgpu panique. *Action* : au minimum un message clair et une sortie propre ; ensuite, une tentative de recréation du `Renderer` (et de la surface). *Effort : L.*
- [ ] **Essai sur une vraie carte modeste** — les arènes et leur croissance ont été éprouvées sous llvmpipe (processeur, Vulkan logiciel) et par `FANAL_ARENE_ESSAI=1`, pas encore sur une carte intégrée physique ou une carte à 2–4 Go. *Effort : S.*

## P1 — qualité et fiabilité

- [ ] **Scénarios du robot en CI** — la CI de PR ne lance que les tests sans GPU ; les 25 scénarios et le singe ne tournent que sur tag `v*` (et seulement `nef`). *Action* : lancer quelques scénarios sur `windows-latest` (ou via `FANAL_API=logiciel`) à chaque pull request. *Effort : M.*
- [ ] **Étendre les tests unitaires sans GPU** — 11 tests couvrent les sauvegardes, l'état des écrans de chargement et les textes des crédits ; reste : recettes, inventaire, `seed_from` et génération, touches, transformations. *Effort : M.*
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

## Idées de jeu (suggestions)

Pistes pour enrichir le jeu, classées par thème ; aucune n'est engagée. *Effort* indicatif, comme ci-dessus.

### Explorer

- [ ] **Événements du ciel** — éclipses d'encre (la marée recule, des blocs rares affleurent), pluies d'étoiles filantes, aurores assez fortes pour éclairer sans lanterne. *Effort : S/M.*
- [ ] **Nuit des lanternes** — chaque hameau rallumé organise une fête : lanternes célestes par dizaines, musique, habitants réunis ; le joueur peut s'y joindre. *Effort : M.*
- [ ] **Repaire du Léviathan** — une fosse marine ou une île engloutie, des indices à récolter, un butin unique (écailles, os, harpon) et un combat en plusieurs phases. *Effort : M/L.*
- [ ] **Créatures rares** — une baleine de brume au-dessus de la mer, un cerf-lanterne dans les forêts profondes : les observer et les photographier remplit le carnet, sans combat. *Effort : M.*
- [ ] **Saisons** — neige qui s'accumule, feuilles qui tombent, floraisons, avec leurs effets sur l'encre et les cultures. *Effort : L.*
- [ ] **Épaves et trésors** — cartes au trésor griffonnées, épaves à piller, coffres enterrés dont la position se devine à la lumière ou au râteau. *Effort : M.*
- [ ] **Marqueurs et carnet de voyage** — balises personnalisées sur la carte, notes par lieu, partage de graine en un clic. *Effort : S.*

### Survivre et vivre

- [ ] **Cuisine** — marmite et four à pain : ragoûts, tartes, soupes de poisson qui réchauffent, soignent ou donnent un élan pour la nuit ; les plats se conservent moins longtemps que les ingrédients. *Effort : M.*
- [ ] **Élevage** — apprivoiser plusieurs moutelles, les nourrir, obtenir laine et lait ; un enclos les garde la nuit. *Effort : M.*
- [ ] **Montures** — seller l'échassier apprivoisé pour traverser les plaines plus vite, et le laisser brouter quand on descend. *Effort : M/L.*
- [ ] **Habitants vivants** — routines de jour et de nuit : les habitants dorment, s'assoient, allument les lanternes et demandent des objets précis contre des plans ou des décorations. *Effort : M/L.*
- [ ] **Barque à voile et pêche** — voile pour remonter au vent, filet et canne à pêche, coffre de bord ; les tempêtes secouent la barque. *Effort : M.*
- [ ] **Options de monde à la création** — difficile, paisible (sans bêtes), marée d'encre douce ou absente, journée plus courte, mort définitive, monde sans ruines : des cases à cocher dans l'écran de création. *Effort : M.*

### Bâtir, créer, partager

- [ ] **Carnet de plans** — enregistrer une construction, la réafficher en surbrillance fantôme et la rebâtir à la truelle ; échanger des plans. *Effort : L.*
- [ ] **Décorations** — meubles et objets posables : tables, chaises, tapis, cadres, horloges, épouvantails ; quelques recettes simples. *Effort : M/L.*
- [ ] **Composeur de carillons** — une petite grille pour écrire une mélodie (notes, durées, timbre des vitraux), la rejouer et la partager. *Effort : M.*
- [ ] **Bâtir son propre phare** — un foyer constructible, avec sa lentille et ses vitraux, qui repousse l'encre et devient un point de voyage une fois allumé. *Effort : L.*
- [ ] **Album photo en jeu** — parcourir les photos prises avec F2, les revoir, les encadrer dans le monde ou les supprimer. *Effort : S.*
- [ ] **Défis facultatifs** — un carnet de défis : traverser la nuit sans lumière, rallumer trois phares, poser 500 blocs façonnés, nourrir un hameau ; récompenses cosmétiques. *Effort : M.*

## Idées / plus tard

- [ ] Traduction anglaise du jeu (préparer les chaînes).
- [ ] Manette et réassignation des boutons de souris.
- [ ] Mode daltonien et sous-titres des sons.
- [ ] Prises de vues automatiques pour comparer les rendus entre versions.
- [ ] Multijoueur en ligne (hors réseau local), après la version coopérative locale.
