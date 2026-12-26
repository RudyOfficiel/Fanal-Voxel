# TODO — feuille de route de FANAL

Liste priorisée des chantiers, tirée du [rapport d'analyse](../RAPPORT-ANALYSE.md) (révisé pour la v1.0.7 puis complété après l'étape 2 du multijoueur, le 26 décembre 2026), complétée par les envies prioritaires et les idées de jeu. Chaque entrée indique le problème ou l'idée, **pourquoi** elle compte, les fichiers concernés quand ils sont connus, l'action proposée et l'effort estimé (S : quelques heures, M : une journée, L : plusieurs jours, XL : plusieurs semaines). Cochez au fur et à mesure.

**Comment lire ces priorités :**

- **P0 — fiabilité** : à traiter avant de s'appuyer sur le dépôt pour une version publique sérieuse (plantages, perte de données, compatibilité matérielle).
- **P1 — qualité et fiabilité** : dette structurante ou manque de garde-fous ; à faire par petits morceaux, sans bloquer une version.
- **P2 — finitions** : confort, accessibilité, documentation, nettoyage.
- **Idées de jeu** : pistes créatives, aucune n'est engagée. Elles servent à choisir la prochaine fonctionnalité visible.

## Fait récemment

Cette liste garde la mémoire de ce qui a été livré, pour éviter de rouvrir un chantier déjà clos et pour montrer ce qui a déjà été éprouvé.

### Socle et documentation

- [x] Ajouter la licence MIT (`LICENSE`) et les champs `license`, `authors`, `repository` dans `Cargo.toml` (dépôt corrigé vers `RudyOfficiel/Fanal-Voxel`). *Pourquoi* : sans licence, personne ne sait ce qu'il peut faire du code ; sans dépôt correct, les liens de release et de CI pointent au mauvais endroit.
- [x] Ajouter une section « Développer » au [README](../README.md#développer-et-tester) : prérequis, compilation, lancement, tests, sauvegardes. *Pourquoi* : un contributeur doit pouvoir compiler et lancer les tests sans deviner.
- [x] Ajouter la documentation : [ARCHITECTURE.md](ARCHITECTURE.md), [TESTS.md](TESTS.md), [CONTRIBUTING.md](CONTRIBUTING.md), [GLOSSAIRE.md](GLOSSAIRE.md), ce fichier, et le [rapport d'analyse](../RAPPORT-ANALYSE.md). *Mise à jour v1.0.7* : toutes ces pages et le README sont réécrits avec des captures et des explications détaillées, pour que la documentation décrive le jeu réel, pas seulement la liste des fichiers.
- [x] Rendre les sauvegardes fiables (v1.0.4) : échecs d'écriture signalés à l'écran et dans `plantage.log`, régions illisibles mises de côté (`.corrompu`), `monde.json` abîmé restauré depuis `monde.json.bak`, scénario `hameau` qui repose le joueur au sol avant de quitter. *Pourquoi* : une sauvegarde qui échoue en silence est la pire régression possible dans un jeu de construction ; le joueur doit perdre au pire une région abîmée, jamais tout son monde.
- [x] Remplacement sûr des fichiers (`save::remplacer`) : renommage avec essais puis repli par copie, car Windows peut refuser le remplacement si un antivirus tient le fichier ouvert ; chemins de sauvegarde écrits par `save::ecrire_atomique` (`sync_all` + `.tmp`). *Pourquoi* : un remplacement interrompu ne doit jamais laisser un `monde.json` tronqué.
- [x] Formatage `cargo fmt` sur tout le dépôt ; `cargo clippy -- -D warnings` propre avec et sans `robot` ; code mort supprimé ou justifié (identifiants de blocs, variantes d'ingrédients, code réservé au robot, `too_many_arguments` dans `Cargo.toml`). *Pourquoi* : la CI bloque les avertissements ; un dépôt propre reste lisible et les revues portent sur le fond.
- [x] CI de pull request (`.github/workflows/ci.yml`) : formatage, Clippy, tests sans GPU sous Ubuntu et Windows, compilation du jeu livré.
- [x] Tests unitaires sans GPU (11, dans `src/save.rs`, `src/game.rs`, `src/chargement.rs` et `src/credits.rs`) : format strict des colonnes, quarantaine `.corrompu`, colonne refusée retirée et fichier réécrit, remplacement atomique répété (Windows), restauration `monde.json.bak`, progression et textes des écrans de chargement, textes des crédits. *Pourquoi* : ce sont les règles difficiles à tester par le robot et faciles à casser par mégarde.

### Rendu et interface

- [x] Rendu : réserves GPU initiales réduites (16 Mio pour les quads, 32 Mio pour les détails, au lieu de 192 et 240 Mio), croissance des arènes `quads` et `detail` par copie côté carte, limites demandées bornées à celles de la carte, échecs d'allocation signalés (toast + journal) sans jamais insérer une section à moitié. Éprouvé sous llvmpipe (Vulkan logiciel) avec `FANAL_ARENE_ESSAI=1`. *Pourquoi* : l'incident d'origine était une coque de nef ignorée sans message sur une carte où la réserve de modèles était pleine ; depuis, le jeu grandit avec la carte ou le dit clairement.
- [x] Écrans de chargement (v1.0.5) : lancement (avant la scène du menu), création et ouverture d'un monde ; scène de nuit au phare, barre de progression qui suit le vrai travail sans reculer, fondu enchaîné ; banque de sons synthétisée dans un fil. Couverts par trois tests unitaires et le scénario robot `chargement`. *Pourquoi* : le chargement d'un monde voxel est un vrai travail ; le montrer évite de croire à un gel et rend le lancement plus soigné.
- [x] Écran de crédits et boussole retravaillée (v1.0.6) : écran de crédits (`src/credits.rs`) accessible depuis le menu titre et la pause, scénario robot `credits` ; boussole en ruban d'encre et de laiton (fond, graduations, points cardinaux, nord doré), icônes de phares et de retour, flèche au bord quand le prochain phare éteint approche du bord ou sort du ruban, avec son nom et sa distance. *Pourquoi* : les crédits reconnaissent les outils et l'originalité du projet ; la boussole est le principal outil de navigation, elle devait être lisible et fiable.
- [x] Multijoueur coopératif, étape 1 (v1.0.7) : tout l'état d'un joueur est extrait dans `Joueur` (`src/joueur.rs` : avatar, sac, main, équipement, santé, faim, souffle, statuts, minage en cours, truelle, optique, chant, plan du hameau et gestes annulables), `Game.joueurs` et `Game.local`, accès solo conservé par `Deref`, sauvegarde de l'hôte (joueur 0) dans `Meta` ; bouton « Multijoueur » sous « Nouveau monde » dans le menu titre, ouvrant un écran d'attente (`Screen::Multiplayer`) ; scénario robot `coop`.
- [x] Multijoueur coopératif, étape 2 : module `src/reseau.rs` avec `std::net` et `serde_json` (TCP pour `Bonjour`, `Bienvenue`, les blocs et `Ferme` ; UDP pour les entrées et les instantanés d'état), sans nouvelle dépendance. L'hôte fait autorité : `Game::update_hote` avance à pas fixe `DT = 1/120 s` l'hôte (`Game::update`) et chaque invité actif (`Game::pas_distant`), consomme les impulsions au premier sous-pas, envoie les blocs du journal de `World` et des instantanés `EtatReseau` toutes les ~33 ms ; l'invité (`Game::update_invite`) ne simule pas le monde et applique les blocs reçus. Écrans « Héberger » (nouveau monde ou monde sauvegardé, port 7777) et « Rejoindre » (saisie d'adresse, `normaliser_adresse`), bouton « Créer un serveur » actif, rendu des avatars distants (`joueurs_geo`), sauvegarde interdite aux invités, accueil d'un invité avec `Game::blocs_modifies()`. Synchronisation complémentaire : créatures et bêtes (`MobReseau`), conteneurs ouverts — coffres et fourneaux — avec état local numéroté (`EtatLocalInvite`, `seq_invite`, acquittement par l'hôte), néfs (`NefReseau`, message `Nefs`) et leur position, optique et carillons (`optique_invite_step`), chantiers, hameaux, objectifs et drapeaux, découverte d'hôte (`chercher_hotes`, réponse UDP `AnnonceHote`, bouton « Chercher »). Scénario robot `multi` à deux robots (et un troisième invité) dans le même processus sur `127.0.0.1` (44 vérifications, dont l'hébergement par l'interface), scénario `coop` étendu à 20 vérifications. *Reste* : jeu en ligne et choix des droits des invités.

## Envies prioritaires (nouveaux chantiers)

- [x] **Écran de crédits** — un écran dédié, accessible depuis le menu titre et depuis la pause : conception et code (RudyOfficiel, Rudy Gimenez), remerciements (nait-mp4, FreeBuff, Claude), musique et bruits synthétisés, textures, police et créatures produites par le code de ce dépôt, outils libres (Rust, wgpu, winit, cpal, serde, flate2, png) et la mention « FANAL est un jeu original : moteur, textures, icônes, police, créatures et sons sont produits par le code du dépôt ». *Fait* : textes dans `src/credits.rs`, `Screen::Credits` dans `src/app.rs`, entrée dans le menu titre et dans le menu pause, bouton « Retour » et Échap, scénario robot `credits`. *Effort : S.*

- [ ] **Multijoueur coopératif** — jouer à 2 à 4 dans le même monde : explorer, rallumer les phares, bâtir une nef et tenir la nuit ensemble.

  *Ce qui est fait (étapes 1 et 2)* : tout l'état d'un joueur (position, sac, main, équipement, santé, faim, souffle, statuts, minage, truelle, optique, chant, plan, gestes) vit dans `Joueur` (`src/joueur.rs`) ; `Game` tient `joueurs: Vec<Joueur>` et `local`, ajoute un joueur avec `ajouter_joueur()`, et garde l'accès solo `g.pl`, `g.inv`, `g.hp`… par `Deref` vers le joueur actif ; `Game::save` écrit le joueur 0 (hôte) dans le format solo et ne fait rien pour un invité. Le module `src/reseau.rs` fournit le réseau local avec `std::net` (TCP pour l'arrivée, le monde initial, les blocs et la fermeture ; UDP pour les entrées et les instantanés d'état). L'hôte fait autorité et avance tous les joueurs à pas fixe (`update_hote`, `pas_distant`) ; l'invité envoie ses entrées et applique ce que l'hôte envoie (`update_invite`, `recevoir_bloc`, `appliquer_etat`). Les écrans « Multijoueur » → « Héberger » et « Rejoindre » sont actifs ; les avatars distants sont dessinés ; les blocs modifiés sont synchronisés (journal de `World`, accueil par `blocs_modifies()`). Le scénario `coop` (20 vérifications) couvre la séparation locale et le menu ; le scénario `multi` (44 vérifications) relie deux robots — et un troisième invité — en réseau local réel, avec conteneurs, créatures, néfs, optique, chantiers et découverte d'hôte.

  *Pourquoi c'est la priorité visible* : le jeu est déjà jouable seul de bout en bout ; le coopératif est la fonctionnalité qui changerait le plus l'expérience et qui justifie la séparation de `Joueur` faite en v1.0.7. L'écran d'attente existe pour annoncer le chantier sans faire croire que le réseau est prêt.

  *Reste par étapes* :

  1. ~~simulation à pas fixe reproductible pour tous les joueurs~~ (fait à l'étape 2) ;
  2. ~~autorité de l'hôte — l'hôte tient le monde, le temps, les bêtes, les blocs et les sauvegardes, les invités envoient leurs entrées~~ (fait pour les blocs, les joueurs, l'heure, les phares, les bêtes, les conteneurs, les néfs, les carillons et les chantiers) ;
  3. ~~réseau local avec `std::net` (UDP pour les entrées et les états, TCP pour l'arrivée, le monde initial et les blocs), sans nouvelle dépendance~~ (fait) ;
  4. ~~écrans « Héberger » et « Rejoindre », choix du monde~~ (faits ; la détection automatique des hôtes est faite par le bouton « Chercher » ; reste le choix des droits des invités) ;
  5. ~~synchronisation des créatures et des bêtes, des conteneurs (coffres, fourneaux), des néfs, des carillons, des phares allumés et des chantiers~~ (faite à l'étape 2) ;
  6. ~~test avec deux robots en réseau (`--test multi`)~~ (fait, 44 vérifications).

  *Critère de réussite* : deux joueurs sur le même réseau local voient le même monde, cassent et posent sans conflit, tiennent une nuit ensemble, et le solo reste strictement identique (mêmes sauvegardes, mêmes scénarios). *Effort : XL, à découper en plusieurs versions.*

  ![Écran Multijoueur en v1.0.7](../captures/v1.0.7-multijoueur.png)

  *L'écran Multijoueur en v1.0.7, avant l'étape 2 : depuis, « Créer un serveur » ouvre l'écran « Héberger » et « Rejoindre » ouvre l'écran d'adresse.*

## P0 — fiabilité, à traiter avant de s'appuyer sur le dépôt

- [x] **Perte de périphérique ou manque de mémoire GPU : message clair et sortie propre** — `Renderer::new` installe les callbacks `set_device_lost_callback` et `on_uncaptured_error` ; la boucle principale vérifie l'erreur avant et après le dessin, sauvegarde la partie (`exiting` → `finish`), écrit `plantage.log`, affiche une boîte d'erreur sous Windows et quitte. Les erreurs de surface (`Lost`, `Outdated`, etc.) reconfiguent la surface ; après 5 échecs rapprochés, sortie propre. `OutOfMemory` sort proprement. *Reste* : recréer entièrement le `Renderer` et la surface à chaud, sans fermer le jeu. *Effort restant : L.*

- [ ] **Recréation à chaud du moteur de rendu** — après une perte récupérable du périphérique, recréer `Renderer` et la surface et reprendre la partie sans la fermer (les modèles GPU et les indices de néfs doivent être reconstruits). *Pourquoi* : éviter de perdre la session en cours sur un simple reset du pilote. *Action* : reconstruire le `Renderer`, recharger l'atlas et les modèles, reprendre la boucle. *Effort : L.*

- [ ] **Essai sur une vraie carte modeste** — les arènes et leur croissance ont été éprouvées sous llvmpipe (processeur, Vulkan logiciel) et par `FANAL_ARENE_ESSAI=1`, pas encore sur une carte intégrée physique ou une carte à 2–4 Go. *Pourquoi* : la cible réelle du jeu est un PC Windows courant, pas seulement la configuration de développement (RTX 4060). Un adaptateur intégré et un pilote plus ancien sont les premiers risques de mauvaise surprise. *Action* : lancer le jeu, `--test base`, `--test nef` et `--perf` sur une carte intégrée ; noter les limites et les incidents. *Effort : S.*

## P1 — qualité et fiabilité

- [x] **Scénarios du robot en CI** — le job `fumee-robot` de `.github/workflows/ci.yml` compile le robot en release sous Ubuntu et lance `coop`, `base` et `multi` sous Xvfb avec Vulkan logiciel (Mesa) à chaque pull request et sur `main`. *Reste* : couvrir aussi les écrans et la 3D lourde sur Windows. *Effort restant : S/M.*

- [ ] **Étendre les tests unitaires sans GPU** — 11 tests couvrent les sauvegardes, l'état des écrans de chargement et les textes des crédits ; reste : recettes, inventaire, `seed_from` et génération, touches, transformations. *Pourquoi* : ces règles pures sont rapides à tester et leurs erreurs sont coûteuses (une recette impossible, une graine qui change de monde, une touche mal traduite). *Action* : un petit test ciblé par règle, sans GPU, dans le module concerné. *Effort : M.*

- [ ] **Découper l'objet `Game`** — environ 60 champs `pub` (`src/game.rs`), comportement éparpillé sur 17 fichiers (`mobs.rs`, `game.rs`, `survie.rs`, `nef.rs`, `leviathan.rs`…). L'état d'un joueur est désormais isolé dans `Joueur` (v1.0.7), mais le reste (monde, entités, ciel, effets, chantier, conteneurs, sauvegarde) reste accessible par `Game`. *Pourquoi* : chaque nouvelle règle peut lire et écrire presque tout ; les emprunts deviennent difficiles (`&mut Game` partout) et le multi-joueurs devra distinguer l'état du monde de celui de chaque joueur. *Action* : extraire progressivement des sous-objets possédés (monde, entités, néfs, chantier, ciel, effets, conteneurs), en commençant par le plus indépendant, sans changer le comportement ni les sauvegardes. *Effort : L.*

- [ ] **Découper les fichiers et fonctions géants** — `src/app.rs` (2 210 lignes : menus, HUD, mode photo, réglages, mondes, icônes), `src/render.rs` (2 398 lignes : création GPU + rendu + captures), `textures::paint`, `tools::run`. *Pourquoi* : ces fichiers concentrent plusieurs responsabilités ; une modification d'interface y côtoie la création des ressources GPU, ce qui rend la lecture et les revues plus lentes et les conflits de fusion plus probables. *Action* : sortir des modules spécialisés sans changer les signatures publiques, un domaine à la fois. *Effort : M/L.*

- [ ] **Borner ou vider les caches globaux** — `ruins::CACHE` n'est jamais purgée ; `touches::NOMS` est un statique mutable. *Pourquoi* : un cache de ruines qui grandit sans fin consomme de la mémoire au fil des voyages ; un statique mutable partagé entre fils est fragile et complique les tests parallèles. *Action* : cache limité ou lié au monde ; état possédé par `App`. *Effort : S.*

- [ ] **Verrous empoisonnables** — `.lock().unwrap()` répété (`src/world.rs`, `src/ruins.rs`, `src/save.rs`). Une panique dans une tâche de fond fait ensuite paniquer tout le jeu. *Pourquoi* : une seule panique dans un travail de fond se transforme en cascade de paniques au lieu d'un incident localisé. *Action* : `parking_lot`, ou traiter l'empoisonnement. *Effort : S/M.*

- [ ] **Plafonner `view_calls`** — l'écriture des instances est plafonnée à 8 192, la liste `view_calls` ne l'est pas (`src/render.rs`). *Pourquoi* : la vue extérieure d'une nef peut accumuler des appels au-delà de ce que le tampon d'instances accepte ; le plafond d'un côté seulement laisse un chemin de débordement. *Action* : même plafond des deux côtés, avec un test. *Effort : S.*

- [ ] **`FANAL_API=logiciel` limité à Windows** — le repli logiciel force DirectX 12 ; sous Linux, llvmpipe (Vulkan) sert d'adaptateur de test mais rien n'est prévu dans le jeu. *Pourquoi* : la documentation et les essais Linux pourraient un jour s'appuyer sur un repli équivalent ; aujourd'hui l'option n'a de sens que sous Windows. *Action* : documenter clairement, ou ajouter un équivalent Vulkan logiciel. *Effort : S.*

## P2 — finitions, documentation, accessibilité

- [ ] **Nettoyer les restes macOS** — `src/save.rs` (Application Support), commentaires Metal/macOS (`src/render.rs`, `src/main.rs`) alors que le projet est Windows uniquement (et Linux pour le développement). *Pourquoi* : un chemin macOS mort dans `save::root()` donne à croire que la cible est prise en charge ; c'est une source de confusion. *Action* : retirer le code et les commentaires morts, ou les remplacer par un message clair. *Effort : S.*

- [ ] **Alléger les captures** — `captures/` pèse environ 169 Mo après l'ajout des captures v1.0.7. *Pourquoi* : le dépôt grossit à chaque version et un clone devient long, surtout pour un contributeur qui n'a pas besoin de toutes les images. *Action* : convertir en WebP ou JPEG, ou ne garder que les captures clés. *Effort : S.*

- [ ] **Démarrage plus léger** — la banque de sons est maintenant synthétisée dans un fil derrière l'écran de chargement, mais reste entièrement calculée même son coupé ; `panorama()` recrée un `World` complet et son pool de tâches au démarrage et à chaque retour au menu. *Pourquoi* : le temps de lancement et le retour au menu restent plus lourds qu'ils ne pourraient l'être sur une machine modeste. *Action* : ne pas calculer la banque si le volume est nul, réutiliser le monde du panorama. *Effort : S/M.*

- [ ] **Séparer les rôles de `tools.rs`** — mise en scène des captures (~600 lignes), lanceur de tests, mesures. *Pourquoi* : le fichier mélange trois usages différents, ce qui rend un nouvel outil ou une capture plus difficile à ajouter. *Action* : découper en sous-modules. *Effort : S.*

- [ ] **Accessibilité** — texte français codé en dur (aucune traduction), police pixel unique de 7 px, trois tailles d'interface, souris non réassignable, pas de manette, pas de sous-titres de sons. *Pourquoi* : une partie des joueurs ne peut pas réassigner les boutons de souris, jouer à la manette ou lire les sons ; c'est un manque d'inclusion et une limite de confort. *Action* : par morceaux, commencer par les sous-titres et la réassignation des boutons de souris. *Effort : M/L.*

- [ ] **Boucle de rendu** — `ControlFlow::Poll` + redessin permanent : consommation élevée si la synchro verticale est désactivée. *Pourquoi* : un jeu de construction peut rester ouvert longtemps ; redessiner sans arrêt quand rien ne bouge chauffe la carte et le portable pour rien. *Action* : mode « attente d'événements » quand rien ne bouge (en respectant l'eau, les feuillages et les bêtes). *Effort : S/M.*

- [ ] **Outils de projet** — ajouter `rust-toolchain.toml`, `.editorconfig` ; compléter la section « Développer » quand la CI change. *Pourquoi* : cela aligne les outils des contributeurs sur la CI et évite les écarts de formatage ou de version de Rust. *Effort : S.*

- [ ] **Lien de téléchargement hors ligne** — `README.md` pointe vers `../../releases/latest/...`, valable sur GitHub seulement. *Pourquoi* : un lecteur du README rendu hors GitHub (archive, miroir) obtient un lien mort. *Action* : le préciser ou pointer vers la page Releases. *Effort : S.*

## Idées de jeu (suggestions)

Pistes pour enrichir le jeu, classées par thème ; aucune n'est engagée. *Effort* indicatif, comme ci-dessus. Pour chaque idée, on donne l'intention et ce qu'elle apporterait au thème « la lumière est une matière ».

### Explorer

- [ ] **Événements du ciel** — éclipses d'encre (la marée recule, des blocs rares affleurent), pluies d'étoiles filantes, aurores assez fortes pour éclairer sans lanterne. *Pourquoi* : donner des rendez-vous rares qui récompensent l'observation et font varier les nuits sans ajouter de système permanent. *Effort : S/M.*
- [ ] **Nuit des lanternes** — chaque hameau rallumé organise une fête : lanternes célestes par dizaines, musique, habitants réunis ; le joueur peut s'y joindre. *Pourquoi* : célébrer visiblement un hameau achevé, transformer la reconstruction en événement et donner envie d'en rallumer d'autres. *Effort : M.*
- [ ] **Repaire du Léviathan** — une fosse marine ou une île engloutie, des indices à récolter, un butin unique (écailles, os, harpon) et un combat en plusieurs phases. *Pourquoi* : le Léviathan est aujourd'hui surtout une menace ; lui donner un lieu et une fin fait un objectif d'exploration marine. *Effort : M/L.*
- [ ] **Créatures rares** — une baleine de brume au-dessus de la mer, un cerf-lanterne dans les forêts profondes : les observer et les photographier remplit le carnet, sans combat. *Pourquoi* : récompenser l'exploration calme et donner un usage au mode photo, sans imposer de combat. *Effort : M.*
- [ ] **Saisons** — neige qui s'accumule, feuilles qui tombent, floraisons, avec leurs effets sur l'encre et les cultures. *Pourquoi* : renouveler le paysage sur la durée et relier la météo (déjà dynamique) aux ressources et à l'encre. *Effort : L.*
- [ ] **Épaves et trésors** — cartes au trésor griffonnées, épaves à piller, coffres enterrés dont la position se devine à la lumière ou au râteau. *Pourquoi* : donner un usage ludique à la lumière comme détecteur et un but aux longues promenades sur la côte. *Effort : M.*
- [ ] **Marqueurs et carnet de voyage** — balises personnalisées sur la carte, notes par lieu, partage de graine en un clic. *Pourquoi* : faciliter les grands projets de construction et le partage entre joueurs ; la carte existe déjà, il manque la couche personnelle. *Effort : S.*

### Survivre et vivre

- [ ] **Cuisine** — marmite et four à pain : ragoûts, tartes, soupes de poisson qui réchauffent, soignent ou donnent un élan pour la nuit ; les plats se conservent moins longtemps que les ingrédients. *Pourquoi* : donner de la valeur aux récoltes et au troc, et un rituel de préparation avant la nuit. *Effort : M.*
- [ ] **Élevage** — apprivoiser plusieurs moutelles, les nourrir, obtenir laine et lait ; un enclos les garde la nuit. *Pourquoi* : les moutelles sont aujourd'hui décoratives ; en faire une ressource douce donne un rythme quotidien et un usage à la laine. *Effort : M.*
- [ ] **Montures** — seller l'échassier apprivoisé pour traverser les plaines plus vite, et le laisser brouter quand on descend. *Pourquoi* : le monde est grand ; une monture rend les voyages entre phares plus agréables sans supprimer la nef ni la barque. *Effort : M/L.*
- [ ] **Habitants vivants** — routines de jour et de nuit : les habitants dorment, s'assoient, allument les lanternes et demandent des objets précis contre des plans ou des décorations. *Pourquoi* : les habitants reconstruisent déjà mais restent statiques ; des routines rendraient le hameau habité, pas seulement réparé. *Effort : M/L.*
- [ ] **Barque à voile et pêche** — voile pour remonter au vent, filet et canne à pêche, coffre de bord ; les tempêtes secouent la barque. *Pourquoi* : développer la mer, aujourd'hui limitée à la rame et aux temples, et donner un usage à la météo en mer. *Effort : M.*
- [ ] **Options de monde à la création** — difficile, paisible (sans bêtes), marée d'encre douce ou absente, journée plus courte, mort définitive, monde sans ruines : des cases à cocher dans l'écran de création. *Pourquoi* : un même jeu ne convient pas à tous les rythmes ; ces options laissent le joueur choisir sa pression sans casser l'équilibre par défaut. *Effort : M.*

### Bâtir, créer, partager

- [ ] **Carnet de plans** — enregistrer une construction, la réafficher en surbrillance fantôme et la rebâtir à la truelle ; échanger des plans. *Pourquoi* : FANAL est un jeu de construction ; pouvoir copier un pont de lumière ou une maison et le partager prolonge naturellement la truelle et l'équerre. *Effort : L.*
- [ ] **Décorations** — meubles et objets posables : tables, chaises, tapis, cadres, horloges, épouvantails ; quelques recettes simples. *Pourquoi* : donner une échelle plus intime à l'intérieur des maisons et des nefs, sans ajouter de règle. *Effort : M/L.*
- [ ] **Composeur de carillons** — une petite grille pour écrire une mélodie (notes, durées, timbre des vitraux), la rejouer et la partager. *Pourquoi* : le système de carillons existe déjà ; une interface pour le composer le rendrait accessible aux joueurs qui ne veulent pas calculer des longueurs de rayons. *Effort : M.*
- [ ] **Bâtir son propre phare** — un foyer constructible, avec sa lentille et ses vitraux, qui repousse l'encre et devient un point de voyage une fois allumé. *Pourquoi* : les phares sont les repères des Veilleurs ; en bâtir un à soi, c'est s'approprier la mécanique centrale du jeu. *Effort : L.*
- [ ] **Album photo en jeu** — parcourir les photos prises avec F2, les revoir, les encadrer dans le monde ou les supprimer. *Pourquoi* : le mode photo et F2 existent, mais les images quittent le jeu ; un album les remettrait dans le monde et donnerait un usage aux cadres. *Effort : S.*
- [ ] **Défis facultatifs** — un carnet de défis : traverser la nuit sans lumière, rallumer trois phares, poser 500 blocs façonnés, nourrir un hameau ; récompenses cosmétiques. *Pourquoi* : proposer des objectifs à qui en veut, sans imposer un mode de jeu ni de récompense qui déséquilibrerait la survie. *Effort : M.*

## Idées / plus tard

- [ ] **Traduction anglaise du jeu** (préparer les chaînes). *Pourquoi* : la documentation a une note en anglais, mais le jeu reste entièrement en français ; extraire les chaînes est un préalable à toute autre langue. *Effort : M/L.*
- [ ] **Manette et réassignation des boutons de souris**. *Pourquoi* : le clavier est réassignable, pas la souris ni la manette ; c'est un manque d'accessibilité concret. *Effort : M.*
- [ ] **Mode daltonien et sous-titres des sons**. *Pourquoi* : les vitraux et les jauges reposent sur la couleur, et les sons portent des informations ; il faut une alternative visuelle et textuelle. *Effort : M.*
- [ ] **Prises de vues automatiques pour comparer les rendus entre versions**. *Pourquoi* : les captures `--menu` / `--capture` sont reproductibles ; comparer des images de référence attraperait les régressions visuelles que les scénarios ne voient pas. *Effort : M.*
- [ ] **Multijoueur en ligne (hors réseau local), après la version coopérative locale**. *Pourquoi* : le réseau local valide d'abord la simulation et la synchronisation ; le jeu en ligne ajoute NAT, adresses, sécurité et modération, un chantier à part. *Effort : XL.*

Voir aussi : [Rapport d'analyse](../RAPPORT-ANALYSE.md), [Architecture](ARCHITECTURE.md), [Tests](TESTS.md) et [Contribuer](CONTRIBUTING.md).
