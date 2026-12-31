# Feuille de route autonome — FANAL

Source de vérité de la mission autonome. Mise à jour après chaque lot. Les statuts sont :
`TODO`, `EN_COURS`, `TERMINE`, `VALIDE`, `PARTIEL`, `BLOQUE`, `REPORTE`,
`ABANDONNE_AVEC_JUSTIFICATION`. Un lot n'est `VALIDE` que si ses critères de réussite
sont vérifiés par des commandes réelles (voir `PROGRESSION-AUTONOME.md`).

## 1. État réel initial (30 décembre 2026)

- Dépôt : `RudyOfficiel/Fanal-Voxel`, branche `freebuff/0ceeca78f8d957b64a5c1200`.
- HEAD au début de la mission : `d693c6a` (P3.1-F4 documentaire, commit local créé en
  début de mission après vérification ; HEAD précédent `9605e8e` = P3.1-F3).
- Workspace : paquets `fanal` (client + serveur), `fanal-core`, `fanal-world`,
  `fanal-protocol`, `fanal-launcher`. Version commerciale `1.6.0` inchangée.
- Tests de référence : 242 actifs, 5 ignorés (avant ajouts de cette mission).
- Limites d'environnement : Linux x86_64, 4 cœurs, 15 Gio de RAM, pas de GPU
  (`/dev/dri` absent), pas d'affichage (`DISPLAY`/`WAYLAND_DISPLAY` absents), pas de
  carte son, pas de Windows, pas de push GitHub. ALSA locale (`~/.local/alsa`,
  `~/.local/alsa-pc`) obligatoire pour lier le client Linux.
- Rust 1.101.0, `cargo`, `rustfmt`, `clippy` disponibles dans `~/.cargo/bin`.

## 2. Objectifs de la mission

1. Serveur `fanal-server` réellement indépendant de `wgpu`, `winit`, `cpal`, `alsa-sys`,
   `png`, `pollster` (graphe Cargo, binaires, compilation sans ALSA, exécution headless).
2. Frontières client/serveur propres : `fanal-render` (GPU/rendu), `fanal-client`
   (fenêtre, entrées, UI, audio réel), simulation et serveur sans dépendances graphiques.
3. Multijoueur robuste : autorité serveur, identité, chunks par joueurs, synchronisation,
   déconnexion/reconnexion, tests locaux, mesure de charge réelle et documentée.
4. Sauvegardes protégées : fixtures durables, politique de version, écriture atomique,
   mesures, compatibilité des formats existants.
5. Performances mesurées : baseline CPU/serveur, instrumentation, benchmarks,
   optimisations seulement mesurées ; FPS client non vérifiables sans GPU.
6. Qualité, CI, distribution préparée (sans publication) et validation finale honnête.

## 3. Lots

### Phase A — Baseline et planification

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| A0 | Inspection réelle, plan maître, journal, reprise | VALIDE | ce document, `PROGRESSION-AUTONOME.md`, `REPRISE-AUTONOME.md` |
| A1 | Checkpoint F4 (docs) | VALIDE | commit local `d693c6a` |
| A2 | Baseline technique (compile, tests, tailles, dépendances) | PARTIEL | check initial 18,33 s ; 250 tests actifs / 5 ignorés après H2 ; release serveur 2 566 128 o (17,35 s sans ALSA), client 14 563 664 o (build par défaut 91 s) ; FPS/CPU/GPU client non mesurables ici |
| A3 | Bloqueurs client/serveur | VALIDE | `docs/P31-F4-SEPARATION-CLIENT-SERVEUR.md` |

### Phase B — Moteur partagé et frontière de présentation

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| P3.1-F5 | Compteurs neutres dans `fanal-core::compteurs` ; `serveur.rs` n'importe plus `audio`, `render`, `lancement` | VALIDE | voir progression (tests `serveur_dedie`, `fanal-core`, `compteurs`) |
| P3.1-F6 | Sortir `camera`, `frame`, `drop_geo`, `hand`, `nef_geo`, `album_preparer` de `game.rs`/`nef.rs`/`carnet.rs` vers `vue` | VALIDE | commit `58939cc` ; imports `render` 8 → 5 ; tests workspace et robot verts |
| P3.1-H0 | Sortir la progression du carnet vers `etapes`, le troc vers `inv`, les icônes vers `icones` ; `models` sans `textures` | VALIDE | commit `a289fc4` ; 250 tests std/robot verts |
| P3.1-F7 | (si nécessaire) autres frontières de `Game` : champs G, notifications, entrées ; décidé après F6 | TODO | dépend de F6 |
| B2 | Réduction de la grande SCC de 22 modules | TODO | mesurer avant/après chaque lot |

### Phase C — Extraction du rendu

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| P3.1-G1 | Préparation de `fanal-render` (inventaire final, frontières, shaders) | VALIDE | inventaire dans `docs/P31-G1-G2-FANAL-RENDER.md` |
| P3.1-G2 | Créer `crates/fanal-render`, y déplacer la couche graphique (`render.rs`, `textures.rs`, PNG, Globals, shaders) avec réexports temporaires | VALIDE | crate créée, shaders inchangés, 245 tests verts, clippy propre |
| P3.1-G3 | Validation CPU du rendu extrait ; procédure GPU hors VM | VALIDE | 5 tests CPU dans `fanal-render` ; `docs/VALIDATION-GRAPHIQUE.md` ; GPU non exécuté |

### Phase D — Extraction du client

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| P3.1-H1 | Préparation de `fanal-client` (périmètre, réexports, format `reglages.json`) | VALIDE | inventaire et décisions dans `docs/P31-H1-H2-FANAL-CLIENT.md` §1 |
| P3.1-H2 | Créer `crates/fanal-client`, y déplacer fenêtre, boucle, entrées, UI, audio réel, réglages, captures ; binaire `fanal` | VALIDE | commit `3b6968e` ; 16 modules + `main.rs`, 462 chemins réécrits, lock minimal ; tests 250/0/5 ; client non exécuté visuellement |
| P3.1-H3 | Neutraliser les entrées restantes ; audio logique séparé de l'audio réel | PARTIEL | entrées neutres (`EntreeSimulation`) et audio logique (`Sfx`/`Mood`) déjà séparés ; `Input` winit reste côté `fanal-client` (voulu) ; aucun reliquat côté serveur |

### Phase E — Serveur indépendant

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| P3.2-A | Compilation indépendante du serveur sans `wgpu`/`winit`/`cpal`/`png`/`pollster` | VALIDE | `cargo tree -p fanal -i wgpu|winit|cpal|alsa-sys|fanal-render` → 101 ; `fanal` sans ces dépendances |
| P3.2-B | Nettoyage des résidus (graphe, `ldd`, `nm`, `strings`, `flate2` direct) | VALIDE | release serveur sans ALSA 17,35 s, 2 566 128 o ; `ldd` sans Vulkan/X11/ALSA ; `nm`/`strings` : 0 ; `flate2` retiré de `fanal` |
| P3.2-C | Validation serveur indépendant (création/rechargement, tests, sans ALSA) | VALIDE | création/rechargement headless réels code 0 (359 ticks/3,00 s, 119,7 TPS, compteurs 0/0/0) ; `serveur_dedie` 4/4 ; résidus CPU `models`/`sculpt` sans dépendance graphique |

### Phases F à L — Multijoueur, sauvegardes, performances, charge, qualité, config, CI/distribution

| Lot | Contenu | Statut | Preuve / remarque |
|---|---|---|---|
| F1 | Audit réseau réel (protocole V2, identité, autorité, timeouts) | VALIDE | `docs/AUDIT-RESEAU-F1.md` ; inventaire classé, aucun changement du protocole V2 |
| F2 | Autorité serveur et validation des entrées (tests cas limites) | VALIDE | `docs/AUDIT-RESEAU-F1.md` §2 ; 7 tests ajoutés (game 4, reseau 3) ; 257 tests std/robot verts, fmt/check/clippy 0 |
| F3 | Identité joueur et données persistantes séparées | VALIDE | `docs/JOUEURS-PERSISTANTS-F3.md` ; `joueurs/<uuid>.json` atomique + `.bak`, `monde.json` 52 clés et `FANALRG1` inchangés, protocole V2 inchangé ; 10 tests ajoutés ; 267 tests std et 267 tests robot verts par sous-ensembles (délais VM sur exécutions parallèles), fmt/check/clippy 0 |
| F4 | Chargement des chunks autour de plusieurs joueurs | VALIDE | `docs/CHARGEMENT-MULTIJOUEURS-F4.md` ; `World::stream_autour`, `Game::centres_chargement`, garde de `pas_distant` ; 4 tests ajoutés (1 `fanal-world`, 3 `chargement_f4`) ; 274 tests std/robot verts, fmt/check/clippy 0 ; formats `monde.json`/`FANALRG1`/`joueurs/` et protocole V2 inchangés ; coût mesuré (4 centres à R=4 : 548 colonnes, 3,1 s, 242 Mio RSS) |
| F5 | Synchronisation des chunks et snapshots (mesurée) | VALIDE | `docs/SYNCHRO-MULTIJOUEURS-F5.md` ; blocs modifiés filtrés par zone (`colonnes_modifiees_autour`, `synchroniser_colonnes`) et instantanés filtrés par invité (`etats_reseau_pour`, `envoyer_etats_pour`, `recevoir_etat`) ; 6 tests ajoutés (4 lib + 2 `synchro_f5`) + banc ignoré ; 280 tests std/robot verts, fmt/check/clippy 0 ; protocole V2, `monde.json` 52 clés, `FANALRG1`, `joueurs/` inchangés ; instantanés 3 invités 87 909 → 32 101 o (−63,5 %), accueil 40 → 10 blocs (−75 %) |
| F6 | Déconnexion / reconnexion / tests de robustesse réseau | VALIDE | `docs/DECONNEXION-RECONNEXION-F6.md` ; plafond `buf_out` 1 Mio serveur et client, délai d'inactivité 30 s (entrées ou TCP réguliers gardent en vie), `Ferme` motivée, reconnexion avec reprise du profil `joueurs/<uuid>.json` et renvoi des blocs de la zone, correctif `peak` à la reprise, signe de vie invité pendant le chargement ; 4 tests ajoutés (3 lib + 1 `reseau_f6`) ; 284 tests actifs std/robot verts (7 ignorés), fmt/check/clippy 0 ; protocole V2, `monde.json` 52 clés, `FANALRG1`, `joueurs/` inchangés |
| G1 | Audit des sauvegardes et politique de version | VALIDE | `docs/SAUVEGARDES-G1.md` ; inventaire des fichiers (`monde.json`, `.bak`, `FANALRG1`, `joueurs/<uuid>.json`, `.tmp`, `.corrompu`), formats et règles serde actuelles, chemins d'écriture/lecture, 8 constats C1–C8, politique R1–R8 (schéma 52 clés additif, `FANALRG1` figé, profils versionnés, joueur 0 du serveur dédié maintenu), suite G2/G3 ; aucun code ni format modifié ; tests de sauvegarde ciblés verts (8+4+1+8+7 lib, `meta_p31f3` 1, C3 1, C4 1, `serveur_dedie` 5) |
| G2 | Fixtures durables (provenance documentée) | TODO | |
| G3 | Écriture robuste et mesure des sauvegardes | TODO | |
| H1 | Instrumentation client (FPS, temps de frame, chunks, maillage, réseau) | TODO | |
| H2 | Benchmarks reproductibles CPU/serveur et baseline mesurée | TODO | |
| H3 | Optimisations mesurées (maillage, génération, simulation, réseau) | TODO | |
| I1 | Outil de charge local contrôlé et scénarios progressifs | TODO | |
| I2 | Mesures serveur multi-clients (durée réelle documentée) | TODO | |
| J1 | Chasse aux bugs et gestion des erreurs | TODO | |
| J2 | Audit des tests ignorés et documentation Rust des interfaces | TODO | |
| K1 | Diagnostics accessibles et configuration persistante | TODO | |
| L1 | CI locale vérifiée, contrôle automatique du graphe serveur, scripts de build | PARTIEL | `outils/verifier-serveur.py` + étape CI `qualite` (code 0 local) ; reste scripts de build/paquets et CI distante |
| L2 | Packaging préparé (Linux/Windows, client/serveur/launcher), sans publication | TODO | |
| M1 | Validation finale complète et rapport honnête | TODO | |

## 4. Dépendances et priorités

- Ordre principal : F5 → F6 → G1-G3 → H1-H3 → P3.2-A/B/C (décision F4, stratégie D).
- La suite (phases F à L) peut avancer entre deux lots d'architecture dès qu'elle est
  indépendante et mesurable sans GPU (tests réseau loopback, sauvegardes, benchmarks CPU,
  CI, charge serveur locale).
- Ne pas mener deux refactorisations risquées en parallèle.
- Ne pas toucher `Meta`/`Beast`/`Drop` sans décision de version ; protocole V2, formats de
  sauvegarde, shaders, contrôles et gameplay restent inchangés sauf justification et tests.

## 5. Critères de réussite globaux

- `cargo tree -p <paquet serveur> -i wgpu` (et `winit`, `cpal`, `alsa-sys`) échoue (code 101).
- `cargo build --release --locked --bin fanal-server` réussit sans ALSA système ; `ldd`
  du binaire serveur ne montre que les bibliothèques standard ; aucun symbole
  `wgpu`/`winit`/`cpal`/`alsa` dans `nm`/`strings`.
- Le client compile toujours ; les tests workspace, `serveur_dedie`, `fanal-core`,
  `fanal-world`, `fanal-protocol`, launcher passent ; formats de sauvegarde inchangés.
- Multijoueur : scénarios locaux testés à 1, 2, 4, 8… clients avec durée et ressources
  rapportées ; aucune capacité non mesurée n'est annoncée.
- Sauvegardes : fixtures de référence, écriture atomique, backup, tests de compatibilité.
- Performances : toute amélioration est mesurée avant/après dans les mêmes conditions ;
  FPS client explicitement non vérifié tant qu'aucun GPU n'est disponible.
- CI : format, check, tests, clippy, graphe serveur, Linux et Windows (préparés ;
  Windows non exécuté ici sauf workflow distant indisponible).

## 6. Risques et limites

- **Sans GPU/écran** : aucune validation visuelle du client, des shaders ou des FPS. Les
  lots de rendu sont validés CPU/compilation uniquement ; documenter la part non vérifiée.
- **Sans Windows** : compilation Windows non exécutée localement ; CI Windows préparée.
- **Sans accès GitHub** : aucun push, aucune exécution distante de la CI.
- **ALSA système absente** : le client Linux exige l'ALSA locale ; le serveur indépendant
  devra compiler sans elle (critère de validation).
- **Volume de `Game`** : 73 champs, 243 méthodes, 23 fichiers `impl`, 30 importateurs ;
  toute extraction massive est interdite ; avancer par frontières testables.
- **Checkpoints** : `target/` n'est pas conservé entre sessions ; réinstaller les
  dépendances et recompiler si nécessaire. Les commits locaux sont la sauvegarde durable.

## 7. Décisions prises

- F4 : stratégie D hybride, ordre F5 → F6 → G1-G3 → H1-H2 → P3.2-A/B/C.
- F5 : compteurs déplacés dans `fanal-core::compteurs`, réexportés aux anciens chemins
  (`fanal::compteurs`, `fanal::render::{instances_creees, moteurs_crees}`,
  `fanal::audio::sorties_ouvertes`, `fanal::lancement::fenetres_creees`) ; le serveur lit
  `crate::compteurs` sans importer les modules client.
- F6 : `src/vue.rs` temporaire dans `fanal`, fonctions libres lisant `&Game` ;
  `game.rs`, `nef.rs`, `carnet.rs` n'importent plus `render`. `nef::Nef.dirty`,
  `game::{journaliser, part_geo, select_geo}` élargis à `pub(crate)` ; aucun autre
  élargissement.
- G2/G3 : `fanal-render` autonome (sans `fanal`/`winit`/`cpal`), 8 shaders inchangés,
  5 tests CPU ; validation GPU/Windows laissée à `docs/VALIDATION-GRAPHIQUE.md`.
- H0 : progression du carnet dans `fanal::etapes` (réexport temporaire par `carnet`) ;
  `icones` (icônes logicielles) dans le client ; `hameaux::troc` dans `inv` ; `models` et
  `sculpt` restent dans `fanal` comme géométrie CPU sans dépendance graphique.
- H2 : client entier dans `crates/fanal-client` (`[[bin]] fanal`), simulation + monde +
  protocole + serveur dans `fanal` (`[[bin]] fanal-server`) ; `default-members = [".",
  "crates/fanal-client"]` pour que `cargo build --release` construise les deux binaires ;
  les réexports `fanal::render`/`fanal::textures` disparaissent (le client importe
  `fanal_render::render`/`textures`) ; le launcher inclut la police du client par
  `#[path]`.
- v1.7.1 (petits PC) : la classe de carte (`Dediee`, `Integree`, `Logiciel`) est
  déduite du type wgpu et du nom ; sur carte intégrée ou logicielle, MSAA 1 (scène
  rendue directement dans la texture résolue, profondeur simple `DEPTH_SIMPLE_WGSL`),
  ombres 1024 et flou 4 niveaux, sans toucher aux shaders existants ni aux formats ;
  repli logiciel automatique si aucune carte n'est trouvée ; profil léger appliqué au
  premier lancement sans `reglages.json` sur carte faible, jamais aux fichiers
  existants ; boutons « Profil petit PC » et « Qualité normale » dans Graphismes.
- F3 : le protocole V2 reste inchangé (`Bonjour` ne transporte que `nom`) ; l'identité
  stable d'un joueur réseau est un UUID déterministe dérivé du nom nettoyé
  (`profil_joueur::identite_depuis_nom`, forme v5). Les profils sont dans
  `<monde>/joueurs/<uuid>.json` (atomique + `.bak`), hors de `Meta` ; `monde.json` et
  `FANALRG1` inchangés. Limites documentées : homonymes partagent un profil, un
  changement de nom crée un nouveau profil, pas de jeton de reconnexion (F6). Un serveur
  dédié garde le joueur 0 inactif dans `Meta` pour compatibilité (retrait à décider en
  G1) et écrit les joueurs réseau dans `joueurs/`.
- F6 (réseau) : protocole V2 strictement inchangé (pas de jeton ni d'identité opaque ; `Bonjour` inchangé) ; l'identité reste l'UUID dérivé du nom (F3) et la reconnexion avec reprise recharge `joueurs/<uuid>.json` dans le nouveau numéro attribué, avec `colonnes_synchronisees` vidé et entrées en attente purgées. `src/reseau.rs` : `DELAI_INACTIVITE = 30 s` (client accueilli sans TCP lu ni paquet UDP légitime → `Ferme` « Déconnecté pour inactivité. » puis `Deconnexion`), `PLAFOND_BUF_OUT = 1 Mio` (`pousser_sortie` ferme un client saturé sans bloquer les autres ; une trame seule plus grande passe si le tampon est vide ; même plafond côté invité), `ContexteHote`/`serveur_avec` pour les réglages de test, fin TCP traitée après les trames déjà lues pour ne pas perdre un `Ferme` motivé. `src/session.rs` : purge des entrées à la connexion/déconnexion, entrée ignorée si joueur inactif. `src/profil_joueur.rs` : `appliquer_a` remet `pl.peak`/`ground`/`smooth_y` à la position reprise (évite une chute imaginaire mortelle à la reconnexion). `crates/fanal-client/src/app.rs` : signe de vie `EntreeJoueur::default()` chaque image pendant `tick_chargement` côté invité. Limites documentées : homonymes partagent un profil, pas de secret ni de jeton, nom GUI inchangé, pas de test 30 s réelles/deux machines/GPU/Windows.
- G1 : audit et politique de version dans `docs/SAUVEGARDES-G1.md`, sans changement de code ni de format. Décisions : `monde.json` reste le schéma 52 clés à évolution strictement additive/facultative (verrou de clés et fixtures mis à jour dans le même lot ; un champ essentiel ou une rupture passe par un nouveau format/fichier, jamais par une réinterprétation) ; `Meta.version` est la version du jeu (diagnostic, réécrite à chaque sauvegarde), pas une version de format ; `FANALRG1` est figé (tout changement passerait par un nouveau magic lu en plus de l'ancien, jamais avant une garde contre la mise de côté `.corrompu` par les anciennes versions) ; `joueurs/<uuid>.json` garde `VERSION_PROFIL = 1` (version de format numérique, version future déjà refusée sans écrasement) ; le joueur 0 placeholder du serveur dédié est conservé dans `Meta` ; protocole V2 inchangé. Constats à traiter en G3 : garde d'écrasement d'un `monde.json` plus récent (C1), futur magic de région (C2), reprise `.bak` pour `fanal-server --monde <dossier>` (C3), synchronisation du dossier parent et nettoyage `.tmp` (C4), sauvegarde partielle (C5), ordre non déterministe des régions multi-colonnes/`vu` pour les fixtures (C6, G2), bornes de taille et archive `.corrompu` unique (C7). G2 doit fournir des fixtures durables dans le dépôt avec provenance et SHA-256 ; les références `/tmp` actuelles ne sont pas durables.
- F5 : protocole V2 inchangé (`VERSION_PROTOCOLE = 2`, mêmes messages `Bloc`, `Blocs`,
  `Bienvenue.modifs`, `EtatReseau` à 25 clés) ; seul le canal interne de l'hôte
  ajoute `CmdHote::EtatsPour`. Côté chunks, `colonnes_modifiees_autour(pos, rayon)`
  filtre les colonnes modifiées `Lit` dans `dx²+dz² <= rayon²` (rayon = `world.radius`) ;
  `Bienvenue.modifs` ne porte que la zone de l'invité, et `SessionHote::synchroniser_colonnes`
  envoie une seule fois par colonne (ensemble `colonnes_synchronisees` vidé à la
  déconnexion) les colonnes chargées plus tard autour de chaque invité. Côté
  instantanés, `etats_reseau_pour` construit un état par invité au même tick (créatures
  < 90 blocs et objets < 48 blocs filtrés sur sa position, conteneurs seulement
  ouverts par lui, joueurs/listes globales/`sons` inchangés) ; `envoyer_etats_pour`
  réutilise le transport existant (UDP, repli TCP, TCP > 60 000 o) ; `recevoir_etat`
  refuse côté simulation tout tick égal ou ancien. Formats de sauvegarde, simulation
  solo et gameplay inchangés. Mesure : `tests/synchro_f5.rs::bench_synchro_f5`
  (ignoré, release) ; limites dans `docs/SYNCHRO-MULTIJOUEURS-F5.md`.
- F4 : `World::stream_autour(centres)` charge l'union des rayons de plusieurs centres
  (dédoublonnée, priorisée par distance au centre le plus proche, cache `ordre_multi`
  recalculé seulement si les chunks des centres ou le rayon changent) ; le premier
  centre reste la référence de `charge` et `ready_radius` ; une colonne n'est déchargée
  que hors du rayon élargi (`radius + 5`) de tous les centres ; `CENTRES_MAX = 8` borne
  les centres ; `World::stream` garde le chemin mono-centre d'origine. `Game::centres_chargement`
  donne le joueur local puis chaque autre joueur actif (borné par `MAX_JOUEURS` ; un
  invité n'a que lui-même) ; `update_interne` appelle `stream_autour` ; `pas_distant`
  ignore un joueur distant dont la colonne n'est pas `Lit` (pas de simulation dans le
  vide). `update_invite`, `session`, `serveur`, `reseau`, formats de sauvegarde,
  protocole V2, shaders, contrôles et gameplay inchangés. Mesure : `tests/chargement_f4.rs::bench_chargement_multi_centres`
  (ignoré, release) ; limites dans `docs/CHARGEMENT-MULTIJOUEURS-F4.md`.

## 8. Prochaine action exacte

Phase G2 — fixtures durables (provenance documentée), puis G3 écriture robuste et
mesure des sauvegardes. Lire `docs/SAUVEGARDES-G1.md` (constats C1–C8, règles R1–R8,
liste de contrôle et décision sur le joueur 0 maintenu), `docs/JOUEURS-PERSISTANTS-F3.md`
et les tests `sauvegarde_p31c3`/`sauvegarde_p31c4` ; préserver `monde.json` (52 clés),
`FANALRG1`, `joueurs/<uuid>.json` et le protocole V2. La release v1.7.0 est publiée
avec ses 5 assets par le workflow `Paquets` (30 décembre 2026 ; runs `52800597607` et
`52800596346` verts, `versions.json` 1.7.0 sur `main`, commit `d9d5d0c`).

La release **v1.7.1** (optimisation petits PC sans carte graphique, lots F1 à F3
inclus ; détail dans `docs/PETITS-PC.md` et `docs/PROGRESSION-AUTONOME.md`) est
**publiée** le 31 décembre 2026 avec ses 5 assets par le workflow `Paquets` (run
`52946887229`, tag `v1.7.1` sur `965df5c`, `main` à `8147c6b`, `versions.json` 1.7.1,
release id `505213398`) : rendu allégé sur carte intégrée ou logicielle (MSAA 1,
ombres 1024, flou 4 niveaux), repli logiciel automatique, profil léger au premier
lancement et boutons « Profil petit PC » / « Qualité normale » dans Graphismes.
Aucun shader existant, format de sauvegarde ni protocole V2 modifié.

Le lot **F4 — chargement des colonnes autour de plusieurs joueurs** est **VALIDE** le
31 décembre 2026 (détail : `docs/CHARGEMENT-MULTIJOUEURS-F4.md`) :
`World::stream_autour` charge l'union des rayons des joueurs actifs (dédoublonnée,
rayon borné par `MAX_JOUEURS`), `Game::centres_chargement` fournit les centres et
`pas_distant` attend que la colonne d'un joueur distant soit prête au lieu de le
simuler dans le vide ; solo, invité, serveur dédié, formats de sauvegarde et protocole
V2 inchangés. Coût mesuré en release : à R=4, 137 colonnes pour 1 centre, 274 pour 2,
548 pour 4 (3,1 s et 242 Mio RSS pour 4 centres éloignés). 4 tests ajoutés ; 274 tests
actifs std et robot verts (6 ignorés), fmt/check/clippy 0.

Le lot **F5 — synchronisation des chunks et des instantanés** est **VALIDE** le
31 décembre 2026 (détail : `docs/SYNCHRO-MULTIJOUEURS-F5.md`) : `Bienvenue.modifs`
ne porte que les blocs modifiés de la zone de l'invité et `synchroniser_colonnes`
envoie une seule fois chaque colonne chargée plus tard autour de lui ; les instantanés
sont filtrés par invité (`etats_reseau_pour`, même tick, mêmes 25 clés JSON) et
`recevoir_etat` refuse tout tick ancien ou en double côté simulation ; protocole V2 et
formats de sauvegarde inchangés. Mesuré en release (4 joueurs, 16 créatures et
24 objets par joueur, 3 invités) : 87 909 → 32 101 octets par émission (−63,5 %,
2 575,5 → 940,5 Kio/s à 30 Hz, sérialisation 44,7 → 46,3 µs pour 3 états) ; accueil :
40 → 10 blocs (−75 %, 1 216 → 311 octets). 6 tests ajoutés (4 lib, 2 `synchro_f5`) plus
un banc ignoré ; 280 tests actifs std et robot verts (7 ignorés), fmt/check/clippy 0,
scripts serveur et site 0.

Le lot **F6 — déconnexion, reconnexion et robustesse réseau** est **VALIDE** le
31 décembre 2026 (détail : `docs/DECONNEXION-RECONNEXION-F6.md`) : plafond de `buf_out`
TCP (1 Mio, serveur et client, client saturé fermé sans bloquer les autres), délai
d'inactivité de 30 s pour les invités accueillis (`Ferme` motivée puis `Deconnexion`),
reconnexion avec reprise du profil `joueurs/<uuid>.json` dans un nouveau numéro
(blocs de la zone renvoyés, entrées en attente purgées, `peak` remis à la position
reprise pour éviter une chute imaginaire), signe de vie de l'invité pendant le
chargement ; protocole V2 et formats de sauvegarde inchangés. 4 tests ajoutés (3 lib,
1 `reseau_f6`) ; 284 tests actifs std et robot verts (7 ignorés), fmt/check/clippy 0,
scripts serveur et site 0.

Le lot **G1 — audit des sauvegardes et politique de version** est **VALIDE** le
31 décembre 2026 (détail : `docs/SAUVEGARDES-G1.md`) : inventaire complet des fichiers
et formats (`monde.json` 52 clés, `monde.json.bak`, régions `FANALRG1`, `.corrompu`,
`joueurs/<uuid>.json` v1 et `.bak`, `.tmp`), chemins d'écriture et de lecture, constats
C1–C8, politique R1–R8 (évolution additive/facultative, `Meta.version` de diagnostic,
`FANALRG1` figé, profil versionné, joueur 0 du serveur dédié maintenu, fixtures G2
canoniques, liste de contrôle) et suite G2/G3. Aucun code, format ni protocole V2
modifié ; tests de sauvegarde ciblés verts (lib 8+4+1+8 et 7 `fanal-world`,
`meta_p31f3` 1, `sauvegarde_p31c3` 1, `sauvegarde_p31c4` 1, `serveur_dedie` 5).
