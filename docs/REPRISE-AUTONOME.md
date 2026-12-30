# Fiche de reprise autonome — FANAL

Mise à jour après les lots F1 (audit réseau) et F2 (validations réseau) —
30 décembre 2026. À lire en premier si la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Les commits
F1/F2 sont poussés sur cette branche. `main` et le tag `v1.7.0` restent à `1ffa072`
pour laisser le workflow `Paquets` fast-forwarder `versions.json` s'il démarre.

## 2. HEAD et release

- Base release : `1ffa072` (« Corrige le nom d'étape YAML de la CI et documente la
  release v1.7.0 ») ; `main` et tag `v1.7.0` alignés dessus.
- Lots F1/F2 : commit sur la branche au-dessus de `1ffa072` (voir `git log -3`).
- Release **v1.7.0** publiée manuellement via GitHub (id `504260036`,
  https://github.com/RudyOfficiel/Fanal-Voxel/releases/tag/v1.7.0, non brouillon,
  dernière release) mais **sans asset** : les runs GitHub Actions `Paquets`
  (tag, `52800597607`), `Paquets` (dispatch `v1.7.0`, `52804243811`) et `Contrôles`
  (`main`, `52800596346`) sont restés `queued` sans runner (vérifié à 17:52 UTC).
  `versions.json` sur `main` est encore en 1.6.0.
- Windows, GPU, écran, audio absents de la VM : les assets Windows/ZIP ne peuvent pas
  être construits localement.

## 3. État de l'arbre de travail

Propre après le commit F1/F2 (hors ce suivi). Aucun fichier ne doit traîner dans
`git status --short` avant le lot suivant.

## 4. Dernier lot terminé / validé

- **F1 — Audit réseau réel** (`docs/AUDIT-RESEAU-F1.md`) : inventaire classé de tous
  les éléments réseau, sans changement de protocole V2, de trame, de JSON, de
  sauvegarde, de shader, de contrôle ni de gameplay.
- **F2 — Autorité serveur et validation des entrées** :
  - `src/game.rs` : `appliquer_etat_local` (séquence strictement plus récente
    circulaire, sac ≤ 36 piles refusé au-delà, panneau coffre/fourneau sans conteneur
    contrôlé contre bloc réel + portée ≤ 8) ; `appliquer_etat` (temps fini,
    `ack_local` circulaire, joueurs filtrés/bornés/assainis, id ≥ 16 ignoré sans
    mutation partielle, conteneurs via `assainir_conteneur`, néfs et sons finis,
    métadonnées bornées/assainies) ; `recevoir_bloc` (hauteur `0..H`, identifiant
    `<= CADRE`).
  - `src/reseau.rs` : 8 connexions en attente maximum, délai `Bonjour` 2 s, tampon
    d'accueil 64 Kio, limiteur de 600 entrées/s/client partagé UDP et repli TCP.
  - **7 nouveaux tests** : `etat_local_borne_taille_sequence_et_panneau`,
    `instantane_borne_et_filtre_les_donnees_invalides`,
    `instantane_ack_local_circulaire`,
    `recevoir_bloc_refuse_coordonnees_ou_etat_inconnus`,
    `limiteur_entrees_borne_la_frequence`,
    `connexions_en_attente_bornees_et_delai_bonjour`,
    `bonjour_trop_volumineux_ferme_la_session`.
  - **Validé** : fmt 0 ; tests workspace std et `--features robot` **257 passés,
    0 échec, 5 ignorés** ; clippy workspace std et robot `-D warnings` 0 ;
    `outils/verifier-serveur.py` 0 ; `outils/site/verifier.py` 0 (127 glyphes).
  - **Limites assumées** : listes client restantes (`phares`, `chantiers`, `habites`,
    `troc`, `optiques`, `aubes`, `lieux`), plafond `buf_out` TCP et délai
    d'inactivité des clients accueillis, identité persistante/reconnexion, tests réels
    UPnP/deux machines/Windows/charge non faits (F3/F6/I1/I2/hors VM).

## 5. Lot en cours

Aucun. Prochain lot : **F3 — identité joueur et données persistantes séparées**.

## 6. Objectif exact du prochain lot (F3)

Lire `src/etat_partie.rs` (`Meta`), `src/save.rs`, `src/session.rs`, `src/serveur.rs`,
`RAPPORT-MULTIJOUEUR.md` §10–11 et `docs/AUDIT-RESEAU-F1.md` §3. Constater que seul le
joueur 0 est sauvegardé dans `Meta` et que les invités n'ont pas d'identité persistante.
Définir une identité stable et un stockage séparé des données d'invités sans casser les
formats existants (tests de compatibilité et de non-régression des sauvegardes), sans
toucher au protocole V2, aux shaders, aux contrôles ni au gameplay. Documenter la
décision et les tests dans `docs/PROGRESSION-AUTONOME.md`, `ROADMAP` et `REPRISE`.

## 7. Fichiers actuellement modifiés

- Aucun après le commit F1/F2. Fichiers touchés par le lot : `src/game.rs`,
  `src/reseau.rs`, `docs/AUDIT-RESEAU-F1.md` (nouveau),
  `docs/PROGRESSION-AUTONOME.md`, `docs/ROADMAP-AUTONOME.md`,
  `docs/REPRISE-AUTONOME.md`, `RAPPORT-MULTIJOUEUR.md`.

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

Attendu : 257 tests actifs, 0 échec, 5 ignorés (std et robot) ; scripts code 0.

## 9. Problèmes connus

- GitHub Actions : runners non attribués aux runs `Paquets` et `Contrôles` en attente ;
  release v1.7.0 sans assets et `versions.json` encore en 1.6.0. Ne pas avancer `main`
  ni le tag `v1.7.0` tant que ce point n'est pas résolu ou décidé explicitement.
- Pas de GPU, pas d'affichage, pas d'audio, pas de Windows : validation visuelle/GPU et
  Windows impossibles localement.
- ALSA système absente : le client Linux exige l'ALSA locale ; le serveur s'en passe.
- `target/` n'est pas conservé entre sessions : recompiler après restauration.
- Limites réseau restantes détaillées dans `docs/AUDIT-RESEAU-F1.md` §3.

## 10. Décisions déjà prises

- F1/F2 : protocole V2, JSON, trames, sauvegardes, shaders, contrôles et gameplay
  inchangés ; chaque validation F2 a un test local dédié.
- `main` et tag `v1.7.0` laissés à `1ffa072` (base de la release) ; les lots F1/F2
  vivent sur la branche en attendant la publication des assets par le workflow.
- Ne pas modifier `Meta`/`Beast`/`Drop` sans politique de version (F3/G1) ; pas de
  `git add .`, pas de reset destructif.

## 11. Prochaine commande utile

`git log -6 --oneline && git status --short`, puis lire `docs/AUDIT-RESEAU-F1.md` §3,
`docs/ROADMAP-AUTONOME.md` §8 et ouvrir `src/etat_partie.rs`, `src/save.rs`.

## 12. Prochaine étape après F3

F4 (chargement des chunks autour de plusieurs joueurs), F5 (synchronisation des
chunks/snapshots mesurée), F6 (déconnexion / reconnexion / robustesse, plafond
`buf_out` et inactivité), puis G1–G3 (sauvegardes, fixtures, écriture robuste),
H/I (benchmarks, charge), J/K/L (qualité, config, CI/distribution), M1 (validation
finale et rapport honnête).
