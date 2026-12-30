# Fiche de reprise autonome — FANAL

Mise à jour après P3.1-H0/H1/H2 et P3.2-A/B/C (30 décembre 2026). À lire en premier si
la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Aucun push,
aucune fusion vers `main`.

## 2. HEAD

- P3.1-F4 : `d693c6a` (docs uniquement).
- P3.1-F5 : `fed59848c0d0144b4c27a0d62e609cf46050e77a` (compteurs neutres).
- P3.1-F6 : `58939cce79529a0b573295465d285c910bc707bd` (module `vue`).
- P3.1-G1/G2 : `855425e6e9d1fffc0dd9dba0dedd928313ca9694` (`fanal-render`).
- P3.1-G3 : `43286187909ccad73635e44b4b4359f8d6990c5d` (tests CPU rendu + doc).
- P3.1-H0 : `a289fc43ffe5ef24c65f2f620b3e0be708fc295b` (`etapes`, `icones`, troc).
- P3.1-H2 : `3b6968ec910d55d84b7e0a25a4645da7f170cc02` (`fanal-client`, serveur sans
  dépendances graphiques).
- Fusion `origin/main` (v1.6.0 + README) : `af529c4`.
- Préparation release v1.7.0 (version, notes, build.rs icône) : voir `git log -1 --oneline`.
- Publication : branche poussée ; fusion `main`, tag `v1.7.0` et workflow `Paquets` en cours.

## 3. État de l'arbre de travail

Propre après le commit des documents/outillage. Seules les modifications du prochain lot
doivent apparaître dans `git status --short`.

## 4. Dernier lot terminé / validé

- **P3.1-H2 + P3.2-A/B/C** — extraction de `fanal-client` et serveur indépendant :
  `cargo tree -p fanal -i wgpu|winit|cpal|alsa-sys|fanal-render` → code 101 ;
  `fanal-server` release construit sans ALSA (17,35 s), 2 566 128 octets, `ldd` sans
  Vulkan/X11/ALSA, `nm`/`strings` sans symbole graphique, création et rechargement
  headless réels code 0 (359 ticks / 3,00 s, 119,7 TPS, compteurs graphiques 0/0/0).
  Validé : fmt/check/clippy (std + robot) 0, tests workspace std et robot **250 passés,
  0 échec, 5 ignorés**, site OK (127 glyphes), release par défaut (client `fanal`
  14 563 664 o + serveur) 91 s.
- Précédent : P3.1-H0 (`a289fc4`), P3.1-G3 (`4328618`), G1/G2 (`855425e`), F6 (`58939cc`).

## 5. Lot en cours

**Publication de la release v1.7.0** (demandée par l'utilisateur) : push de la branche et de
`main`, tag `v1.7.0`, workflow `Paquets` (construit Windows, publie la release et met à
jour `versions.json`). Vérifier ensuite la release et les exécutions Actions via GitHub.
Lot technique suivant : **Phase F1 — audit réseau réel**, puis F2.

## 6. Objectif exact du prochain lot (F1)

Lire le code réel du réseau et dresser un inventaire factuel (sans modification de
protocole) : `src/reseau.rs`, `src/session.rs`, `src/upnp.rs`, `src/serveur.rs`,
`src/stats.rs`, `crates/fanal-protocol/src/*.rs`, `tests/serveur_dedie.rs`,
`tests/protocole.rs`, `docs/PROTOCOLE-RESEAU.md`. Pour chaque élément (handshake, version,
identité joueur, TCP/UDP, framing 16 Mio, séquences/ticks, snapshots, entrées, blocs,
conteneurs, entités, timeouts, déconnexion, reconnexion, erreurs, taille des messages),
classer : existe / fonctionne réellement / partiel / manque / à tester. Repérer les
validations d'entrées manquantes (NaN, infini, coordonnées hors limites, actions
impossibles, identifiants inconnus, fréquence excessive) et les cas limites à couvrir en
F2. Écrire le résultat dans `docs/PROGRESSION-AUTONOME.md` et un document dédié si utile,
puis enchaîner F2 sans attendre.

## 7. Fichiers actuellement modifiés

- Aucun code en cours. Le commit documentaire/outillage en attente couvre :
  `docs/P31-H1-H2-FANAL-CLIENT.md`, `docs/PROGRESSION-AUTONOME.md`,
  `docs/ROADMAP-AUTONOME.md`, `docs/REPRISE-AUTONOME.md`, `docs/ARCHITECTURE.md`,
  `docs/SERVEUR-DEDIE.md`, `src/lib.rs` (doc), `Cargo.toml` (`default-members`),
  `outils/site/police.py`, `outils/site/verifier.py`, `outils/paquets/icone_fenetre.rs`,
  `outils/verifier-serveur.py` et `.github/workflows/ci.yml` (étape graphe serveur).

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
cargo tree -p fanal --locked -i wgpu    # doit renvoyer 101
python3 outils/site/verifier.py
python3 outils/verifier-serveur.py     # doit renvoyer 0 (graphe fanal sans graphismes)
```

## 9. Problèmes connus

- Pas de GPU, pas d'affichage, pas d'audio, pas de Windows : validation visuelle/GPU et
  Windows impossibles localement. Client compilé et testé CPU seulement.
- ALSA système absente : le client Linux exige l'ALSA locale ; le serveur s'en passe.
- `fanal` garde `models`, `sculpt`, `*_geo` (géométrie CPU sans dépendance graphique) et
  les méthodes `*_geo` : nettoyage ultérieur possible, pas bloquant.
- Le launcher inclut `crates/fanal-client/src/font.rs` par `#[path]` (même police) ;
  `lancement.rs` inclut `outils/paquets/icone_fenetre.rs` par `include!`.
- Les shims de compatibilité de `fanal-core` dans `fanal` ne réexportent plus
  `render`/`audio`/`lancement` (ces chemins vivent dans `fanal-render`/`fanal-client`).
- `target/` n'est pas conservé entre sessions : recompiler après restauration.
- `outils/site/police.py` lit désormais `crates/fanal-client/src/font.rs`.

## 10. Décisions déjà prises

- Stratégie D (F4) : F5 → F6 → G1-G3 → H1-H3 → P3.2-A/B/C ; P3.2-A/B/C atteint.
- H0 : progression du carnet dans `fanal::etapes` ; `icones` client ; `troc` dans `inv`.
- H2 : client entier dans `fanal-client` (`[[bin]] fanal`) ; `fanal` = simulation + monde +
  protocole + serveur ; `models`/`sculpt` CPU restent dans `fanal` ; `default-members =
  [".", "crates/fanal-client"]` pour préserver `cargo build --release`.
- Ne pas modifier `Meta`/`Beast`/`Drop`, protocole V2, sauvegardes, shaders, contrôles,
  gameplay. Aucun `git add .`, aucun reset destructif, aucun push.

## 11. Prochaine commande utile

`git log -6 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md`
section 8 et ouvrir `src/reseau.rs`, `src/session.rs`, `tests/serveur_dedie.rs`.

## 12. Prochaine modification prévue

F1 : document d'audit réseau (aucun code de production modifié pendant l'audit). F2 :
ajouter dans `src/reseau.rs` / `src/serveur.rs` / `src/session.rs` les validations
d'entrées manquantes (positions finies, coordonnées bornées, identifiants connus,
actions impossibles, messages trop volumineux, séquences/ticks obsolètes) avec tests
locaux ciblés, sans changer le protocole V2 ni le JSON existant. Valider par
`cargo test --locked --test serveur_dedie`, `cargo test --workspace --locked` et clippy.

## 13. Conditions de réussite de F2

- Chaque validation ajoutée a un test local qui échoue sans elle et passe avec.
- Protocole V2 et formats JSON inchangés ; tests `fanal-protocol`, `protocole`,
  `serveur_dedie` et workspace verts ; fmt/check/clippy (std + robot) propres.
- Aucun test désactivé, aucune erreur masquée par une valeur par défaut silencieuse.

## 14. Travaux interdits ou reportés

- Push, fusion, publication, tag, reset destructif, suppression non vérifiée.
- Déplacement de `Meta`/`Beast`/`Drop` sans politique de version.
- Changement du protocole V2, des formats de sauvegarde, des shaders, des contrôles par
  défaut ou du gameplay sans décision documentée.
- Tests de charge réseau non locaux / outils de nuisance.

## 15. Prochaine étape après F2

F3 (identité joueur et données persistantes séparées), F4 (chargement des chunks autour de
plusieurs joueurs), F5 (synchronisation des chunks/snapshots mesurée), F6 (déconnexion /
reconnexion / robustesse), puis G1–G3 (sauvegardes, fixtures, écriture robuste), H/I
(benchmarks, charge), J/K/L (qualité, config, CI/distribution), M1 (validation finale et
rapport honnête).
