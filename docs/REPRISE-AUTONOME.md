# Fiche de reprise autonome — FANAL

Mise à jour après les lots F1 (audit réseau), F2 (validations réseau) et F3
(identité joueur et données persistantes séparées) et la publication de la release
v1.7.0 — 30 décembre 2026. À lire en premier si la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Les commits
F1/F2 (`df0823c`) et F3 (au-dessus, voir `git log -3`) sont poussés sur cette branche.
Le tag `v1.7.0` reste à `1ffa072` ; `main` est à `d9d5d0c` (commit du bot qui a mis
`versions.json` à jour pour la release).

## 2. HEAD et release

- Base release : tag `v1.7.0` à `1ffa072` (« Corrige le nom d'étape YAML de la CI
  et documente la release v1.7.0 ») ; `main` à `d9d5d0c` (« Met à jour versions.json
  pour v1.7.0 », github-actions[bot]).
- Lots F1/F2/F3 : commits sur la branche au-dessus de `1ffa072` (voir `git log -4`),
  pas encore fusionnés dans `main`.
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

Propre après le commit F3 (hors ce suivi). Aucun fichier ne doit traîner dans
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

## 5. Lot en cours

Aucun. Prochain lot : **F4 — chargement des chunks autour de plusieurs joueurs**.

## 6. Objectif exact du prochain lot (F4)

Lire `src/game.rs` (`update_hote`, streaming), `src/world.rs`, `src/serveur.rs`,
`tests/serveur_dedie.rs` et `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` §5.2 et §5.7.
Constater que l'hôte ne charge les colonnes qu'autour de son propre joueur ; définir
le chargement autour de chaque joueur actif (rayon borné, coût mesuré) sans casser la
simulation solo, les formats de sauvegarde (`monde.json` 52 clés, `FANALRG1`) ni le
protocole V2. Ajouter des tests avec deux joueurs éloignés et documenter les limites.
Ne pas toucher aux shaders, contrôles ni au gameplay. Mettre à jour
`docs/PROGRESSION-AUTONOME.md`, `ROADMAP` et `REPRISE`.

## 7. Fichiers touchés par F3

- Nouveaux : `src/profil_joueur.rs`, `docs/JOUEURS-PERSISTANTS-F3.md`.
- Modifiés : `src/lib.rs`, `src/joueur.rs`, `src/game.rs`, `src/session.rs`,
  `tests/serveur_dedie.rs`, `docs/ARCHITECTURE.md`, `docs/PROGRESSION-AUTONOME.md`,
  `docs/ROADMAP-AUTONOME.md`, `docs/REPRISE-AUTONOME.md`, `RAPPORT-MULTIJOUEUR.md`.
- Inchangés volontairement : `src/etat_partie.rs` (`Meta` 52 clés), formats
  `monde.json`/`FANALRG1`, `src/reseau.rs` et protocole V2, shaders, contrôles,
  gameplay.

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
python3 outils/verifier-serveur.py
python3 outils/site/verifier.py
```

Attendu : 267 tests actifs, 0 échec, 5 ignorés (std et robot) ; scripts code 0.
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
  dans `docs/JOUEURS-PERSISTANTS-F3.md`.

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
- Ne pas modifier `Meta`/`Beast`/`Drop` sans politique de version (G1) ; pas de
  `git add .`, pas de reset destructif.

## 11. Prochaine commande utile

`git log -6 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md` §8,
`docs/JOUEURS-PERSISTANTS-F3.md` et ouvrir `src/game.rs` / `src/world.rs`.

## 12. Prochaine étape après F4

F5 (synchronisation des chunks/snapshots mesurée), F6 (déconnexion / reconnexion /
robustesse, plafond `buf_out`, inactivité, identité opaque), puis G1–G3 (sauvegardes,
fixtures, écriture robuste, retrait éventuel du joueur 0 du serveur dédié), H/I
(benchmarks, charge), J/K/L (qualité, config, CI/distribution), M1 (validation finale
et rapport honnête).
