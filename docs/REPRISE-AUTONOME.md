# Fiche de reprise autonome — FANAL

Mise à jour après les lots F1 (audit réseau), F2 (validations réseau), F3
(identité joueur et données persistantes séparées), l'optimisation petits PC sans
carte graphique, la release v1.7.1, F4 (chargement des colonnes autour de plusieurs
joueurs), F5 (synchronisation des chunks et des instantanés), F6 (déconnexion,
reconnexion et robustesse réseau) et G1 (audit des sauvegardes et politique de
version) — 31 décembre 2026.
À lire en premier si la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Les commits
F1/F2 (`df0823c`), F3 (`4159538`), les docs de release v1.7.0 (`38b80db`),
l'optimisation petits PC (`1752fc1`), la fusion `origin/main` (`965df5c`), les docs de
release v1.7.1 (`71df6fe`), le lot F4 (`0075c59`), le lot F5 (`38dd8db`), le lot F6
(`2d2fde9`) et le lot G1 (dernier commit de la branche, au-dessus de `2d2fde9`) sont
poussés sur cette branche. Le tag `v1.7.0` reste à `1ffa072` ; le tag
`v1.7.1` est sur `965df5c` et `main` est à `8147c6b` (commit du bot qui a mis
`versions.json` à jour pour v1.7.1).

## 2. HEAD et release

- Release **v1.7.1** publiée le 31 décembre 2026 (id **505213398**,
  https://github.com/RudyOfficiel/Fanal-Voxel/releases/tag/v1.7.1, non brouillon,
  dernière release) **avec ses 5 assets** publiés par `github-actions[bot]` via le
  workflow `Paquets` (run **52946887229**, tag `v1.7.1` sur `965df5c`, jobs `windows`
  et `publier-windows` verts) : `Fanal-Windows.exe` 4 717 778 o,
  `Fanal-Launcher-Windows.exe` 6 556 160 o, `Fanal-1.7.1-windows-x64.zip`
  4 002 886 o, `Fanal-site-1.7.1.zip` 2 035 517 o, `versions.json` 32 672 o. `main`
  est à **`8147c6b`** (« Met à jour versions.json pour v1.7.1 », parent `965df5c`),
  manifeste 13 versions avec 1.7.1 en tête et bloc launcher 0.3.1 sur `v1.7.1` ; il
  inclut F1 à F3 et l'optimisation petits PC. `Contrôles` n'est pas relancé sur ce
  push (`GITHUB_TOKEN`), mais `Paquets` a exécuté les contrôles Windows, le robot et
  la vérification du site. Détail complet dans `docs/PROGRESSION-AUTONOME.md`.
- Base release v1.7.0 : tag `v1.7.0` à `1ffa072` (« Corrige le nom d'étape YAML de la CI
  et documente la release v1.7.0 ») ; `main` à `d9d5d0c` (« Met à jour versions.json
  pour v1.7.0 », github-actions[bot]).
- Lots F1/F2/F3/F4/F5/F6/G1 : commits sur la branche au-dessus de `1ffa072` (F4
  `0075c59`, F5 `38dd8db`, F6 `2d2fde9`, G1 au-dessus, voir `git log`), pas encore
  fusionnés dans `main`.
- Release **v1.7.0** publiée (id `504260036`,
  https://github.com/RudyOfficiel/Fanal-Voxel/releases/tag/v1.7.0, non brouillon,
  dernière release) **avec ses 5 assets** publiés par `github-actions[bot]` :
  `Fanal-Windows.exe` 4 704 940 o, `Fanal-Launcher-Windows.exe` 6 556 160 o,
  `Fanal-1.7.0-windows-x64.zip` 3 977 665 o, `Fanal-site-1.7.0.zip` 2 035 517 o,
  `versions.json` 30 175 o. Les runs `Paquets` (tag `52800597607`) et `Contrôles`
  (`main`, `52800596346`) se sont exécutés et sont verts (débloqués vers 20:50 UTC).
  `versions.json` sur `main` est en 1.7.0 (entrée 1.7.0 + bloc launcher 0.3.1).
- Windows, GPU, écran, audio absents de la VM : les paquets Windows officiels sont
  construits par le workflow distant ; aucune exécution réelle du jeu Windows ici.

## 3. État de l'arbre de travail

Propre après le commit G1 (hors ce suivi). Aucun fichier ne doit traîner dans
`git status --short` avant le lot suivant.

## 4. Dernier lot terminé / validé

- **F1 — Audit réseau réel** (`docs/AUDIT-RESEAU-F1.md`) : inventaire classé de tous
  les éléments réseau, sans changement de protocole V2, de trame, de JSON, de
  sauvegarde, de shader, de contrôle ni de gameplay.
- **F2 — Autorité serveur et validation des entrées** : `appliquer_etat_local`,
  `appliquer_etat`, `recevoir_bloc`, plafond de connexions en attente, délai
  `Bonjour`, limiteur d'entrées ; 7 tests ajoutés ; 257 tests actifs avant F3.
- **F3 — Identité joueur et données persistantes séparées** :
  - nouveau `src/profil_joueur.rs` : `ProfilJoueur` (version, id, nom, position,
    orientation, sac 36, main, équipement, santé, faim, souffle, fanal, morts) dans
    `<monde>/joueurs/<uuid>.json`, écriture atomique `ecrire_atomique` + `.bak` ;
    reprise du `.bak` si le fichier principal est illisible ; fichier d'une version
    future ignoré sans écrasement ; assainissement des piles, de l'équipement, des
    jauges, des angles et de la position ; identité UUID canonique validée (nom de
    fichier sûr) ;
  - identité stable sans toucher au protocole V2 : `identite_depuis_nom` dérive un
    UUID déterministe (forme v5, FNV-1a 128 bits) du nom réseau nettoyé (≤ 20
    caractères, sans contrôle, sans bords, insensible à la casse) ;
  - `src/joueur.rs` : `accueillir_joueur_reseau` (slot réinitialisé sans héritage,
    identité + profil chargé), `sauvegarder_profil_joueur`,
    `sauvegarder_profils_reseau` ; `Game::save` écrit les profils actifs et intègre
    leurs erreurs à `derniere_sauvegarde_ok` ; un monde solo ne crée pas `joueurs/` ;
  - `src/session.rs` : accueil via `accueillir_joueur_reseau`, sauvegarde du profil à
    la déconnexion avant `retirer_joueur_reseau` ; le serveur dédié partage
    `SessionHote` et écrit dans `joueurs/` ; `monde.json` reste à 52 clés et contient
    toujours le joueur 0 (y compris placeholder du serveur dédié, retrait à décider
    en G1) ;
  - **10 nouveaux tests** : 4 `profil_joueur::tests`, 4 `joueur::tests`,
    1 `session::tests` (vrai invité réseau), 1 `serveur_dedie` (vrai processus
    `fanal-server`, inventaire d'un invité sauvegardé) ;
  - **Validé** : fmt 0 ; check workspace std + robot 0 ; clippy workspace std + robot
    `-D warnings` 0 ; `outils/verifier-serveur.py` 0 ; `outils/site/verifier.py` 0 ; tests
    std **267/267 verts** et tests robot **267/267 verts** par sous-ensembles (0 échec,
    5 ignorés ; relances ciblées après des dépassements de délai de 30 s sous charge CPU
    de la VM, détail dans `docs/PROGRESSION-AUTONOME.md`) ;
  - **Limites assumées** : identité dérivée du nom (deux homonymes partagent un
    profil, un changement de nom crée un nouveau profil, pas de secret ni de jeton de
    reconnexion — F6), statistiques limitées à `deaths`, joueur 0 du serveur dédié
    encore dans `Meta` (G1), tests réels UPnP/deux machines/Windows/charge non faits.
  - Détail complet : `docs/JOUEURS-PERSISTANTS-F3.md`.
- **Optimisation petits PC sans carte graphique (v1.7.1)** — `docs/PETITS-PC.md` :
  - `crates/fanal-render/src/render.rs` : `ClasseCarte` (`Dediee`, `Integree`,
    `Logiciel`) déduite du type wgpu et du nom de l'adaptateur ; sur carte intégrée ou
    logicielle, MSAA 1 (scène rendue directement dans la texture résolue,
    `resolve_target` absent, `StoreOp::Store`), cartes d'ombre 1024 au lieu de 2048,
    flou lumineux 4 niveaux au lieu de 6 ; carte dédiée inchangée ; nouvelle passe de
    profondeur simple (`depth_res1`, `DEPTH_SIMPLE_WGSL` sur `texture_depth_2d`,
    validée par Naga) ; repli automatique sur l'adaptateur logiciel si aucune carte
    n'est trouvée ; shaders existants et `Globals` inchangés ;
  - `crates/fanal-client/src/app.rs` : `Settings::appliquer_petit_pc` (8 chunks, 6
    simulation, finesse 75 %, sans ombres ni transparences, particules réduites,
    entités 75 %, 60 FPS max, FPS réduits inactif), `appliquer_qualite_normale`,
    `petit_pc`, `charger_pour_carte` (profil léger au premier lancement sur carte
    faible, fichier `reglages.json` existant toujours respecté) ; boutons « Profil
    petit PC » et « Qualité normale » dans Graphismes (panneau 196) ; F3 affiche
    `MSAA n` ;
  - **3 nouveaux tests** : 2 `fanal-render::render::tests` (classes/reglages, validation
    Naga des shaders de profondeur) et 1 `fanal-client::app::tests` (profils et
    préférences conservées), plus une extension de `reglages_json_abime_est_borne` ;
  - **Validé** : fmt 0 ; check std+robot 0 ; clippy std+robot 0 ; scripts serveur et
    site 0 ; **270 tests actifs verts** (std et robot, 0 échec, 5 ignorés) par
    sous-ensembles (`--test-threads=1`) ;
  - **Limites** : pas de GPU/écran/Windows dans la VM ; gain FPS réel non mesuré et
    chemin sans MSAA non exécuté graphiquement localement (compilation + Naga + tests
    unitaires seulement ; la CI robot/Windows l'exerce au prochain run).
- **F4 — Chargement des colonnes autour de plusieurs joueurs** —
  `docs/CHARGEMENT-MULTIJOUEURS-F4.md` :
  - `crates/fanal-world/src/world.rs` : `World::stream(px, pz)` délègue à
    `stream_autour(&[(px, pz)])` (mono-centre identique à l'ancien comportement) ;
    `World::stream_autour(centres)` dédoublonne les centres en chunks (le premier =
    centre principal pour `charge` et `ready_radius`), fusionne les `ordre_colonnes`,
    priorise par distance au centre le plus proche, cache `ordre_multi` (recalcul si
    chunks des centres ou rayon changent), ne décharge qu'au-delà de `radius + 5` de
    tous les centres ; `CENTRES_MAX = 8` borne défensivement ; `BilanStream` et
    `avancer_colonne` factorisent le traitement d'une colonne sans changer les seuils ;
  - `src/joueur.rs` : `Game::centres_chargement()` (joueur local d'abord, puis chaque
    autre joueur actif, borné par `MAX_JOUEURS` ; côté `RoleJeu::Invite`, un seul
    centre) ;
  - `src/game.rs` : `update_interne` appelle `stream_autour` avec ces centres ;
    `pas_distant` ignore un joueur dont la colonne n'est pas `Stage::Lit` (plus de
    simulation dans le vide, notamment après accueil d'un profil F3 lointain) ;
    `update_invite`, `session`, `serveur`, `reseau` inchangés ;
  - **4 nouveaux tests** : 1 `fanal-world::world::tests` (deux centres distants,
    dédoublonnage, déchargement) et 3 `tests/chargement_f4.rs` (hôte + deux joueurs
    éloignés avec déchargement au départ ; profil F3 lointain chargé puis joueur au
    sol ; solo/invité à un seul rayon et borne `MAX_JOUEURS`), plus un outil ignoré
    `bench_chargement_multi_centres` ;
  - **Coût mesuré (release, 4 cœurs, maillage désactivé, centres espacés)** : R=2 →
    69 colonnes (1 centre, 326 ms), 138 (2, 561 ms), 276 (4, 1 315 ms) ; R=4 → 137
    (787 ms), 274 (1 390 ms), 548 (3 091 ms, 242 Mio RSS) ; `stream_autour` au repos
    0,9 à 8,9 µs/appel ; environ 0,43 Mio RSS par colonne ;
  - **Validé** : fmt 0 ; check std+robot 0 ; clippy std+robot `-D warnings` 0 ;
    `outils/verifier-serveur.py` 0 ; `outils/site/verifier.py` 0 ; **274 tests actifs
    verts** en std et en robot (0 échec, 6 ignorés) par sous-ensembles
    (`--test-threads=1`) ;
  - **Limites** : même rayon pour tous les joueurs (réglages de l'hôte ou `--rayon`),
    `ready`/`charge` portent sur le centre principal, coût jusqu'à 4× en solo si les
    joueurs sont éloignés, pas de transfert de chunks (F5), créatures et Léviathan
    toujours ciblés sur l'hôte (B6), pas de GPU/écran/Windows.
- **G1 — Audit des sauvegardes et politique de version** — `docs/SAUVEGARDES-G1.md` :
  - **Aucun code de jeu modifié**, aucun format (`monde.json` 52 clés, `FANALRG1`,
    `joueurs/<uuid>.json`) ni le protocole V2 ne changent ; aucun nouveau test.
  - **Audit** : inventaire des fichiers (`monde.json`, `.bak`, `.tmp`, régions
    `FANALRG1`, `.corrompu`, profils v1 et `.bak`, `plantage.log`), formats et règles
    serde actuelles (52 clés, 15 clés de profil, `#[serde(default)]`, champs inconnus
    ignorés, types invalides refusés), chemins d'écriture (`Game::save`,
    `ecrire_atomique`, `remplacer`) et de lecture/récupération (`list_worlds_dans`,
    `.bak`, `Store::charger`, `lire_profil`).
  - **Constats C1–C8** : version de jeu non garde de format (C1), futur magic de région
    classé `.corrompu` (C2), `fanal-server --monde <dossier>` sans reprise `.bak` (C3),
    pas de sync du dossier parent / `.tmp` résiduel possible (C4), sauvegarde partielle
    non transactionnelle mais signalée (C5), ordre non déterministe des régions
    multi-colonnes et de `vu` (C6, G2), pas de borne de taille pour `monde.json` ni
    d'archive `.corrompu` multiple (C7), placeholder joueur 0 du serveur dédié (C8).
  - **Politique R1–R8** : `monde.json` = schéma 52 clés à évolution additive et
    facultative uniquement (sinon nouveau format/fichier/migration) ; `Meta.version` =
    version du jeu de diagnostic, réécrite à chaque sauvegarde ; `FANALRG1` figé (tout
    changement par nouveau magic lu en plus de l'ancien, jamais avant une garde contre
    la mise de côté `.corrompu`) ; `joueurs/<uuid>.json` versionné par
    `VERSION_PROFIL = 1` (version future déjà refusée sans écrasement) ; joueur 0
    placeholder du serveur dédié **maintenu** (question F3 tranchée) ; fixtures G2
    durables avec provenance et comparaison canonique ; liste de contrôle en 6 points
    pour tout futur changement de format.
  - **Validé** : tests de sauvegarde ciblés verts — `etat_partie::tests` 8,
    `profil_joueur::tests` 4, `game::tests::liste_des_mondes_et_recuperation` 1,
    `joueur::tests` 8, `fanal-world::save::tests` 7, `meta_p31f3` 1,
    `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés),
    `serveur_dedie` 5 ; références `/tmp` non relancées (G2).
  - **Limites / suite** : fixtures `/tmp` non durables (G2) ; constats C1–C5/C7 à
    traiter en G3 ; pas de Windows/GPU réel.
- **F6 — Déconnexion, reconnexion et robustesse réseau** —
  `docs/DECONNEXION-RECONNEXION-F6.md` :
  - `src/reseau.rs` : `DELAI_INACTIVITE = 30 s` (client accueilli sans TCP lu ni paquet
    UDP légitime depuis le délai → `Ferme` « Déconnecté pour inactivité. » puis
    `EvtHote::Deconnexion`, donc sauvegarde du profil) ; `PLAFOND_BUF_OUT = 1 Mio`
    (`pousser_sortie` ferme un client saturé sans bloquer les autres ; une trame seule
    plus grande passe quand le tampon est vide ; même plafond côté invité avec
    `EvtInvite::Ferme("Connexion perdue : tampon d'envoi saturé.")`) ; `ContexteHote`
    et `serveur_avec(tcp, udp, cmd, ctx)` pour les réglages de test (délai, plafond) ;
    `diffuser_etat` reçoit le plafond ; une fin TCP (`Ok(0)`) est traitée après les
    trames déjà lues pour ne pas perdre un `Ferme` motivé (inactivité, arrêt) ;
  - `src/session.rs` : purge des entrées en attente à `Connexion` et `Deconnexion`
    (`self.entrees.retain`), `EvtHote::Entree` ignoré si `g.role != RoleJeu::Hote` ou
    `!g.actif(id)` ;
  - `src/profil_joueur.rs` : `appliquer_a` remet `pl.peak = pos.y`, `ground = false`,
    `smooth_y = 0.0` avec la position reprise (sans cela, la différence avec la
    position d'accueil provoquait un `Ev::Land` mortel « Une chute de trop. » à la
    reconnexion ; bug réel trouvé par le test d'intégration F6) ;
  - `crates/fanal-client/src/app.rs` : côté invité, `tick_chargement` envoie chaque
    image `EntreeJoueur::default()` comme signe de vie pour ne pas être fermé par le
    délai d'inactivité de 30 s pendant un long chargement ;
  - **4 nouveaux tests** : 3 dans `reseau::tests`
    (`client_inactif_ferme_apres_delai_et_activite_le_garde_en_vie`,
    `client_lent_sature_buf_out_et_est_ferme`,
    `trames_partielles_reassemblees_et_coupure_en_cours_de_trame`) et 1 dans
    `tests/reseau_f6.rs` (`reconnexion_avec_un_autre_numero_reprend_profil_et_zone`,
    6/6 vert en robot après le correctif `peak`) ;
  - **Validé** : fmt 0 ; check std+robot 0 ; clippy std+robot `-D warnings` 0 ;
    `outils/verifier-serveur.py` 0 ; `outils/site/verifier.py` 0 ; **284 tests actifs
    verts** en std et en robot (0 échec, 7 ignorés) par sous-ensembles
    (`--test-threads=1`) ;
  - **Décision / limites** : protocole V2 strictement inchangé (pas de jeton ni
    d'identité opaque ; `Bonjour` inchangé), identité = UUID dérivé du nom (F3),
    reconnexion = nouveau numéro + profil rechargé + blocs de la zone renvoyés ;
    homonymes partagent un profil, pas de secret, nom GUI inchangé, pas de test
    30 s réelles/deux machines/GPU/Windows.
- **F5 — Synchronisation des chunks et des instantanés** —
  `docs/SYNCHRO-MULTIJOUEURS-F5.md` :
  - `src/game.rs` : `blocs_colonne` factorise la lecture d'une colonne modifiée prête
    (même ordre que `blocs_modifies_reference`) ; `colonnes_modifiees_autour(pos, rayon)`
    filtre les colonnes modifiées `Lit` dans `dx²+dz² <= rayon²` et
    `blocs_modifies_autour` en donne les blocs ; `construire_etat_reseau(pour)`
    filtre créatures (< 90 blocs, 64 max) et objets au sol (< 48 blocs, 96 max) sur la
    position d'un invité actif et ne garde que le conteneur qu'il a ouvert (joueurs,
    listes globales et `sons` inchangés) ; `etat_reseau_pour(id)` et
    `etats_reseau_pour(ids)` (un seul tick par émission) ; `recevoir_etat` refuse tout
    tick égal ou ancien via `classer_instantane` et mémorise `dernier_tick_etat`
    (champ privé non sauvegardé) ; `appliquer_etat` reste brut ;
  - `src/session.rs` : `colonnes_synchronisees` par joueur ; à l'accueil,
    `Bienvenue.modifs` ne porte que les colonnes chargées autour de l'invité ;
    `synchroniser_colonnes(g)` envoie à chaque tick, par `Bloc`/`Blocs` fiables, les
    colonnes modifiées nouvellement chargées autour de chaque invité (une seule fois
    par colonne, ensemble vidé à la déconnexion/reconnexion) ; instantané à 30 Hz :
    `envoyer_etat(&g.etat_reseau())` sans invité, sinon
    `envoyer_etats_pour(&g.etats_reseau_pour(&ids))` ;
  - `src/reseau.rs` : `CmdHote::EtatsPour(Vec<(u8, EtatReseau)>)`,
    `Hote::envoyer_etats_pour`, `diffuser_etat` factorise l'envoi existant (UDP, repli
    TCP, TCP > 60 000 o, compteurs `StatsReseau`, `serie_ns` par sérialisation) ;
    `VERSION_PROTOCOLE = 2` et messages/JSON inchangés ;
  - `crates/fanal-client/src/app.rs` : `EvtInvite::Etat` passe par `g.recevoir_etat(&e)`
    et ne met à jour `reference_invite` que si l'état est accepté ;
  - **6 nouveaux tests** (4 lib : 3 `game::tests`, 1 `reseau::tests` ; 2 `synchro_f5`)
    plus un outil ignoré `bench_synchro_f5` ;
  - **Mesures (release, 4 cœurs, maillage désactivé, 4 joueurs, 16 créatures et
    24 objets par joueur, 200 itérations)** : instantané par émission pour 3 invités
    87 909 → 32 101 o (−63,5 %, 2 575,5 → 940,5 Kio/s à 30 Hz) ; construction 5,9 µs
    (1 état) → 5,1 µs (3 états) ; sérialisation 44,7 → 46,3 µs (coût par état presque
    constant, gain réseau seulement) ; accueil `Bienvenue.modifs` 40 → 10 blocs
    (−75 %, 1 216 → 311 o, 12,2 → 2,3 µs) ; scan `colonnes_modifiees_autour`
    0,5 µs/appel ;
  - **Validé** : fmt 0 ; check std+robot 0 ; clippy std+robot `-D warnings` 0 ;
    `outils/verifier-serveur.py` 0 ; `outils/site/verifier.py` 0 ; **280 tests actifs
    verts** en std et en robot (0 échec, 7 ignorés) par sous-ensembles
    (`--test-threads=1`) ;
  - **Limites** : pas de protocole delta/binaire (JSON 25 clés, listes globales et
    `sons` non filtrés, coût CPU de sérialisation par état inchangé), pas de transfert
    du terrain généré (l'invité régénère avec la graine, seuls les blocs modifiés sont
    synchronisés), même rayon pour tous, suivi `colonnes_synchronisees` en mémoire de
    session, pas de test deux machines/GPU/Windows.

## 5. Lot en cours

Aucun. Prochain lot : **G2 — fixtures durables (provenance documentée)**.

## 6. Objectif exact du prochain lot (G2)

Lire `docs/SAUVEGARDES-G1.md` (règles R1–R8 et R7 pour les fixtures, constats C6),
`docs/JOUEURS-PERSISTANTS-F3.md` §11 (références C3/C4 recréées en `/tmp`, non
durables) et les tests `tests/sauvegarde_p31c3.rs` / `tests/sauvegarde_p31c4.rs`.
Créer dans le dépôt des fixtures de sauvegarde durables avec provenance documentée
(date, commit/checkpoint générateur, graine/options, SHA-256), couvrant au minimum
un `monde.json` C3 + sa région, un `monde.json` C4 + ses régions multi-colonnes, un
`monde.json` minimal ancien, un profil valide et un profil de version future ; les
tests lisent des copies, ne modifient jamais les originaux et comparent le contenu
canonique (colonnes triées, `vu` trié) sans dépendre de `/tmp` ni de variables
d'environnement manuelles. Ne pas casser `monde.json` (52 clés), `FANALRG1`,
`joueurs/<uuid>.json` ni le protocole V2 ; mettre à jour `PROGRESSION`, `ROADMAP` et
`REPRISE`.

## 7. Fichiers touchés par G1

- Nouveau : `docs/SAUVEGARDES-G1.md`.
- Modifiés : `docs/ARCHITECTURE.md`, `docs/JOUEURS-PERSISTANTS-F3.md`,
  `docs/PROGRESSION-AUTONOME.md`, `docs/ROADMAP-AUTONOME.md`,
  `docs/REPRISE-AUTONOME.md`.
- Aucun fichier de code, test, configuration ou format modifié ; `monde.json` (52 clés),
  `FANALRG1`, `joueurs/<uuid>.json` et le protocole V2 restent inchangés.

## 8. Tests à relancer

```bash
export PATH="$HOME/.cargo/bin:$PATH" \
  PKG_CONFIG_PATH="$HOME/.local/alsa-pc" \
  LD_LIBRARY_PATH="$HOME/.local/alsa/usr/lib/x86_64-linux-gnu"
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo test --workspace --locked
cargo test --workspace --locked --features robot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo clippy --workspace --locked --all-targets --features robot -- -D warnings
cargo test --locked --test serveur_dedie
cargo test --locked --test chargement_f4
cargo test --locked --test synchro_f5
cargo test --locked --test reseau_f6
python3 outils/verifier-serveur.py
python3 outils/site/verifier.py
cargo test --release --locked --test synchro_f5 -- --ignored --nocapture
```

Attendu : 284 tests actifs, 0 échec, 7 ignorés (std et robot) ; scripts code 0.
Répartition : lib `fanal` 114, client 23, `fanal-core` 19, launcher 23,
`fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14, intégrations 31
(`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1,
`sauvegarde_p31c4` 1, `serveur_dedie` 5, `chargement_f4` 3, `synchro_f5` 2,
`reseau_f6` 1) ; ignorés : 2+2 sauvegardes, `bench_monde`,
`bench_chargement_multi_centres`, `bench_synchro_f5`. Le test `reseau_f6` est stable
(relancé 6 fois de suite en robot après le correctif `peak` de `appliquer_a`). G1
n'ajoute aucun test (lot documentaire) ; ses vérifications ciblées sont dans
`docs/SAUVEGARDES-G1.md` §10 (tests de sauvegarde existants relancés et verts).
Si la VM est chargée (constaté le 30 décembre 2026), les tests de génération de
colonnes peuvent dépasser leurs délais internes de 30 s en parallèle
(`serveur_dedie`, `sauvegarde_p31c4`) : lancer les sous-ensembles avec
`-- --test-threads=1` et relancer seul le test concerné. Commandes de validation
séparées utilisées : `cargo test --locked --lib -- --test-threads=1`,
`cargo test --workspace --locked --exclude fanal`, puis chaque test d'intégration
`cargo test --locked --test <nom>` (idem avec `--features robot`).

## 9. Problèmes connus

- GitHub Actions : la file d'attente des runners s'est débloquée le 30 décembre 2026
  vers 20:50 UTC ; les runs `Paquets` (`52800597607`) et `Contrôles`
  (`52800596346`) sont verts et la release v1.7.0 est complète.
- Pas de GPU, pas d'affichage, pas d'audio, pas de Windows : validation visuelle/GPU et
  Windows impossibles localement.
- ALSA système absente : le client Linux exige l'ALSA locale ; le serveur s'en passe.
- `target/` n'est pas conservé entre sessions : recompiler après restauration.
- Limites réseau restantes détaillées dans `docs/AUDIT-RESEAU-F1.md` §3 ; limites F3
  dans `docs/JOUEURS-PERSISTANTS-F3.md` ; limites F4 dans
  `docs/CHARGEMENT-MULTIJOUEURS-F4.md` (même rayon pour tous, `ready` sur le centre
  principal, coût jusqu'à 4×, pas de transfert de chunks, B6 créatures) ; limites F5
  dans `docs/SYNCHRO-MULTIJOUEURS-F5.md` (pas de delta/binaire, listes globales et
  `sons` non filtrés, pas de transfert du terrain généré, même rayon pour tous, suivi
  `colonnes_synchronisees` en mémoire de session) ; limites F6 dans
  `docs/DECONNEXION-RECONNEXION-F6.md` (homonymes partagent un profil, pas de secret
  ni de jeton, délai 30 s et plafond 1 Mio non testés en durée réelle, pas de deux
  machines/GPU/Windows) ; constats et limites des sauvegardes dans
  `docs/SAUVEGARDES-G1.md` (C1–C8 : garde de version de `monde.json`, futur magic de
  région, reprise `.bak` pour `fanal-server --monde <dossier>`, sync dossier parent et
  `.tmp`, sauvegarde partielle, ordre non déterministe, bornes de taille ; fixtures
  `/tmp` non durables à reprendre en G2) ; limites de l'optimisation petits PC
  dans `docs/PETITS-PC.md` (gain FPS non mesuré, pas de GPU Windows local).

## 10. Décisions déjà prises

- F1/F2 : protocole V2, JSON, trames, sauvegardes, shaders, contrôles et gameplay
  inchangés ; chaque validation F2 a un test local dédié.
- F3 : `monde.json` et `FANALRG1` inchangés ; profils dans `joueurs/<uuid>.json` ;
  identité UUID dérivée du nom car le protocole V2 n'a pas de champ d'identité ;
  sauvegarde à la déconnexion et dans `Game::save` ; échec d'écriture = sauvegarde en
  échec. Services et dépendances inchangés.
- Release v1.7.0 terminée par le workflow standard (`Paquets` a publié les 5 assets
  et poussé `versions.json` sur `main`, commit `d9d5d0c`) ; aucune modification de
  `main` ni du tag par la mission ; les lots F1/F2/F3 restent sur la branche.
- v1.7.1 (petits PC) : classement de carte par type wgpu + nom ; sur carte intégrée
  ou logicielle MSAA 1, ombres 1024 et flou 4 niveaux sans toucher aux shaders
  existants ; repli logiciel automatique ; profil léger au premier lancement
  seulement (jamais un `reglages.json` existant) ; boutons de profil dans Graphismes
  qui ne touchent pas aux préférences personnelles ; `monde.json`, `FANALRG1`,
  protocole V2 et gameplay inchangés. `origin/main` est fusionné dans la branche
  avant le tag pour que le workflow puisse pousser `versions.json` sur `main` en
  avance rapide.
- F4 : `World::stream(px, pz)` reste le chemin mono-centre d'origine ; `World::stream_autour(centres)`
  charge l'union des rayons (dédoublonnée, priorisée par distance au centre le plus
  proche, cache `ordre_multi`, déchargement hors `radius + 5` de tous les centres,
  `CENTRES_MAX = 8`), le premier centre restant la référence de `charge`/`ready_radius`.
  `Game::centres_chargement` = joueur local puis autres joueurs actifs (≤ `MAX_JOUEURS`,
  invité seul) ; `pas_distant` ne simule pas un joueur dont la colonne n'est pas `Lit`.
  `monde.json`, `FANALRG1`, `joueurs/`, protocole V2, shaders, contrôles et gameplay
  inchangés ; coût mesuré par le banc ignoré `bench_chargement_multi_centres`.
- F5 : protocole V2 inchangé (`VERSION_PROTOCOLE = 2`, mêmes messages et JSON) ; seul
  le canal interne ajoute `CmdHote::EtatsPour`. Les blocs modifiés sont filtrés par
  zone de joueur (`colonnes_modifiees_autour`, `synchroniser_colonnes` une fois par
  colonne et par invité, `colonnes_synchronisees` vidé à la déconnexion) ; les
  instantanés sont filtrés par invité (`etats_reseau_pour`, même tick, créatures
  < 90 blocs, objets < 48 blocs, conteneurs ouverts par lui seulement, joueurs/listes
  globales/`sons` inchangés) et `recevoir_etat` refuse côté simulation tout tick égal
  ou ancien. Formats de sauvegarde, simulation solo et gameplay inchangés ; coût mesuré
  par le banc ignoré `bench_synchro_f5` (gain réseau de 63,5 % sur les instantanés à
  3 invités, pas de gain CPU de sérialisation).
- F6 : protocole V2 strictement inchangé (pas de jeton ni d'identité opaque,
  `Bonjour` inchangé) ; l'identité reste l'UUID dérivé du nom (F3) et la reconnexion
  avec reprise recharge `joueurs/<uuid>.json` dans le nouveau numéro attribué, avec
  `colonnes_synchronisees` vidé et entrées en attente purgées. `src/reseau.rs` :
  `DELAI_INACTIVITE = 30 s` (client accueilli sans TCP lu ni paquet UDP légitime →
  `Ferme` motivée puis `Deconnexion`), `PLAFOND_BUF_OUT = 1 Mio` (`pousser_sortie`
  ferme un client saturé sans bloquer les autres ; une trame seule plus grande passe
  si le tampon est vide ; même plafond côté invité), `ContexteHote`/`serveur_avec`
  pour les réglages de test, fin TCP traitée après les trames déjà lues pour ne pas
  perdre un `Ferme` motivé. `src/session.rs` : purge des entrées à la
  connexion/déconnexion, entrée ignorée si joueur inactif. `src/profil_joueur.rs` :
  `appliquer_a` remet `pl.peak`/`ground`/`smooth_y` à la position reprise (évite une
  chute imaginaire mortelle à la reconnexion). `crates/fanal-client/src/app.rs` :
  signe de vie `EntreeJoueur::default()` chaque image pendant `tick_chargement` côté
  invité. Formats de sauvegarde, simulation solo et gameplay inchangés.
- G1 : aucun changement de code ni de format. Politique dans `docs/SAUVEGARDES-G1.md` :
  `monde.json` reste le schéma 52 clés à évolution additive/facultative uniquement
  (sinon nouveau fichier/format avec migration) ; `Meta.version` est la version du jeu
  de diagnostic, réécrite à chaque sauvegarde, pas une version de format ; `FANALRG1`
  est figé (tout changement par nouveau magic lu en plus de l'ancien, jamais avant une
  garde contre la mise en `.corrompu` par les anciennes versions) ;
  `joueurs/<uuid>.json` garde `VERSION_PROFIL = 1` (version de format numérique,
  future refusée sans écrasement) ; le joueur 0 placeholder du serveur dédié est
  maintenu dans `Meta` ; protocole V2 inchangé. Constats C1–C8 à traiter en G2 (C6) et
  G3 (C1–C5, C7).
- Ne pas modifier `Meta`/`Beast`/`Drop` sans politique de version (G1) ; pas de
  `git add .`, pas de reset destructif.

## 11. Prochaine commande utile

`git log -8 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md` §8,
`docs/SAUVEGARDES-G1.md` (R1–R8, constats C1–C8, R7 pour G2),
`docs/JOUEURS-PERSISTANTS-F3.md` §11, `crates/fanal-world/src/save.rs`,
`src/profil_joueur.rs` et les tests `sauvegarde_p31c3`/`sauvegarde_p31c4`.

## 12. Prochaine étape après G1

G2–G3 (fixtures durables avec provenance et comparaison canonique, puis écriture
robuste et mesure : garde de version, futur magic de région, reprise `.bak` du serveur
en mode dossier, sync/nettoyage `.tmp`, bornes), puis H/I (benchmarks, charge),
J/K/L (qualité, config, CI/distribution), M1 (validation finale et rapport honnête).
