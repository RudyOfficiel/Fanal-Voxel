# Fiche de reprise autonome — FANAL

Mise à jour après les lots F1 (audit réseau), F2 (validations réseau), F3
(identité joueur et données persistantes séparées), l'optimisation petits PC sans
carte graphique, la release v1.7.1 et F4 (chargement des colonnes autour de plusieurs
joueurs) — 31 décembre 2026. À lire en premier si la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Les commits
F1/F2 (`df0823c`), F3 (`4159538`), les docs de release v1.7.0 (`38b80db`),
l'optimisation petits PC (`1752fc1`), la fusion `origin/main` (`965df5c`), les docs de
release v1.7.1 (`71df6fe`) et le lot F4 (dernier commit de la branche, au-dessus de
`71df6fe`) sont poussés sur cette branche. Le tag `v1.7.0` reste à `1ffa072` ; le tag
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
- Lots F1/F2/F3/F4 : commits sur la branche au-dessus de `1ffa072` (F4 au-dessus de
  `71df6fe`, voir `git log`), pas encore fusionnés dans `main`.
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

Propre après le commit F4 (hors ce suivi). Aucun fichier ne doit traîner dans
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

## 5. Lot en cours

Aucun. Prochain lot : **F5 — synchronisation des chunks et des instantanés (mesurée)**.

## 6. Objectif exact du prochain lot (F5)

Lire `docs/CHARGEMENT-MULTIJOUEURS-F4.md`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md`
§5.4, `docs/AUDIT-RESEAU-F1.md` §3 (I1, I2, I4) et `docs/PERFORMANCES-MULTIJOUEUR.md`.
Mesurer d'abord tailles et fréquences des instantanés et des transferts ; définir la
synchronisation des chunks et des instantanés (ordre des instantanés, filtrage par
joueur, mesure avant/après) sans casser la simulation solo ni les formats de
sauvegarde (`monde.json` 52 clés, `FANALRG1`, `joueurs/<uuid>.json`) ; ne pas modifier
le protocole V2 sans justification et tests. Ajouter des tests locaux, mesurer,
documenter les limites et mettre à jour `docs/PROGRESSION-AUTONOME.md`, `ROADMAP` et
`REPRISE`.

## 7. Fichiers touchés par F4

- Nouveaux : `tests/chargement_f4.rs`, `docs/CHARGEMENT-MULTIJOUEURS-F4.md`.
- Modifiés : `crates/fanal-world/src/world.rs`, `src/joueur.rs`, `src/game.rs`,
  `docs/ARCHITECTURE.md`, `docs/PROGRESSION-AUTONOME.md`, `docs/ROADMAP-AUTONOME.md`,
  `docs/REPRISE-AUTONOME.md`.
- Inchangés volontairement : `src/etat_partie.rs` (`Meta` 52 clés), formats
  `monde.json`/`FANALRG1`/`joueurs/<uuid>.json`, `src/reseau.rs` et protocole V2,
  `src/session.rs`, `src/serveur.rs`, shaders, contrôles, gameplay, `Globals`.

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
python3 outils/verifier-serveur.py
python3 outils/site/verifier.py
```

Attendu : 274 tests actifs, 0 échec, 6 ignorés (std et robot) ; scripts code 0.
Répartition : lib `fanal` 107, client 23, `fanal-core` 19, launcher 23,
`fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14, intégrations 28
(`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1,
`sauvegarde_p31c4` 1, `serveur_dedie` 5, `chargement_f4` 3) ; ignorés : 2+2
sauvegardes, `bench_monde`, `bench_chargement_multi_centres`.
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
  principal, coût jusqu'à 4×, pas de transfert de chunks, B6 créatures) ; limites de
  l'optimisation petits PC dans `docs/PETITS-PC.md` (gain FPS non mesuré, pas de GPU
  Windows local).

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
- Ne pas modifier `Meta`/`Beast`/`Drop` sans politique de version (G1) ; pas de
  `git add .`, pas de reset destructif.

## 11. Prochaine commande utile

`git log -8 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md` §8,
`docs/CHARGEMENT-MULTIJOUEURS-F4.md`, `docs/PETITS-PC.md`,
`docs/JOUEURS-PERSISTANTS-F3.md` et ouvrir `src/game.rs` / `crates/fanal-world/src/world.rs`.

## 12. Prochaine étape après F4

F5 (synchronisation des chunks/instantanés mesurée), F6 (déconnexion / reconnexion /
robustesse, plafond `buf_out`, inactivité, identité opaque), puis G1–G3 (sauvegardes,
fixtures, écriture robuste, retrait éventuel du joueur 0 du serveur dédié), H/I
(benchmarks, charge), J/K/L (qualité, config, CI/distribution), M1 (validation finale
et rapport honnête).
