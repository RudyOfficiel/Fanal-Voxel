# Fiche de reprise autonome — FANAL

Mise à jour après chaque lot. À lire en premier si la session est interrompue.

## 1. Branche

`freebuff/0ceeca78f8d957b64a5c1200` (worktree de `/workspace/repo.git`). Aucun push,
aucune fusion vers `main`.

## 2. HEAD

- P3.1-F4 : `d693c6a` (docs uniquement).
- P3.1-F5 : `fed59848c0d0144b4c27a0d62e609cf46050e77a` (compteurs neutres).
- P3.1-F6 : `58939cce79529a0b573295465d285c910bc707bd` (module `vue`).
- Commit de documentation du plan maître : voir `git log -1 --oneline` (docs seuls).

## 3. État de l'arbre de travail

Propre après le commit des documents de mission. Les modifications du lot G1/G2 en
cours sont visibles par `git status --short` et ne doivent pas être mélangées.

## 4. Dernier lot terminé / validé

- **P3.1-F6** — frontière de présentation : `camera`, `frame`, `drop_geo`, `hand`,
  `held_key`, `nef_geo`, `album_preparer` vivent dans `src/vue.rs` ; `game.rs`, `nef.rs`,
  `carnet.rs` n'importent plus `render`. Validé : fmt, check (std + robot), 245 tests
  actifs / 0 échec / 5 ignorés, clippy sans avertissement.
- Précédent : P3.1-F5 (`fed5984`), compteurs neutres.

## 5. Lot en cours

**P3.1-G1 — Préparation de `fanal-render`** (puis **P3.1-G2 — extraction contrôlée**).

## 6. Objectif exact en cours

Déterminer le périmètre minimal de `fanal-render` sans dépendance vers `fanal` :
vérifier les dépendances réelles de `src/render.rs` (`crate::textures`, shaders WGSL,
`fanal-world`, `fanal-core`, PNG, `pollster`), puis créer `crates/fanal-render` avec
`render.rs` et ses shaders, réexportés par `fanal` aux anciens chemins
(`fanal::render::…`), sans toucher aux shaders ni aux constantes GPU. Le serveur ne doit
pas importer `fanal-render`.

## 7. Fichiers actuellement modifiés

- Aucun code en cours ; lots G1/G2 prévus : `crates/fanal-render/` (nouveau),
  `Cargo.toml`, `src/render.rs`, `src/shaders/`, `src/lib.rs`, éventuellement
  `src/textures.rs` et appelants (`app.rs`, `lancement.rs`, `tools.rs`, `tests.rs`,
  `vue.rs`).

## 8. Tests à relancer

```bash
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo test --workspace --locked
cargo test --workspace --locked --features robot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test -p fanal-render --locked      # après création
cargo test --locked --test serveur_dedie
```

## 9. Problèmes connus

- Pas de GPU, pas d'affichage, pas d'audio, pas de Windows : validation visuelle/GPU et
  Windows impossibles localement.
- ALSA système absente : utiliser l'ALSA locale (`PKG_CONFIG_PATH`, `LD_LIBRARY_PATH`).
- `fanal-server` reste lié à `wgpu`/`winit`/`cpal` tant que P3.2-A n'est pas fait ;
  `render.rs` dépend encore de `crate::textures::build()` (à traiter en G1/G2).
- `target/` n'est pas conservé entre sessions : recompiler après restauration.

## 10. Décisions déjà prises

- Stratégie D (F4) : F5 → F6 → G1-G3 → H1-H3 → P3.2-A/B/C.
- F5 : compteurs dans `fanal-core::compteurs`, réexports aux anciens chemins.
- F6 : `src/vue.rs` temporaire dans `fanal` ; aucune formule changée. Il devra rejoindre
  `fanal-client` (qui dépend de `fanal` et `fanal-render`) ou être adapté si
  `fanal-render` ne peut pas dépendre de `fanal`.
- Ne pas modifier `Meta`/`Beast`/`Drop`, protocole V2, sauvegardes, shaders, contrôles,
  gameplay. Aucun `git add .`, aucun reset destructif, aucun push.

## 11. Prochaine commande utile

`git log -4 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md`
section 8 et `grep -n 'crate::' src/render.rs src/textures.rs`.

## 12. Prochaine modification prévue

G1 : inventaire écrit (dans `docs/PROGRESSION-AUTONOME.md` ou document dédié) des
symboles de `render.rs` et de leurs dépendances ; G2 : créer `crates/fanal-render`
(`Cargo.toml`, `src/lib.rs`, `src/render.rs`, `src/shaders/`), ajouter le membre au
workspace, réexporter depuis `fanal`. Si `render.rs` exige `textures`, extraire
`textures.rs` avec lui après vérification de ses propres dépendances.

## 13. Conditions de réussite de G2

- `cargo check/build -p fanal-render --locked` réussit sans dépendre de `fanal`, `winit`
  ni `cpal` ; `cargo tree -p fanal-render --locked` sans `fanal`.
- `fanal::render::…` reste valable par réexport ; le binaire client et le binaire
  serveur compilent ; tests workspace et `serveur_dedie` verts ; clippy propre.
- Aucun shader modifié (contenu identique), aucun layout GPU, protocole, sauvegarde ou
  contrôle modifié.

## 14. Travaux interdits ou reportés

- Push, fusion, publication, tag, reset destructif, suppression non vérifiée.
- Création de `fanal-client` avant G3/H1.
- Déplacement de `Meta`/`Beast`/`Drop` sans politique de version.
- Modifications de gameplay, contrôles par défaut, shaders, protocole V2, formats de
  sauvegarde.

## 15. Prochaine étape après G2

Documenter la validation G3 (tests CPU du rendu, procédure GPU hors VM), mettre à jour
`ARCHITECTURE.md`, committer, puis H1 (préparation `fanal-client`) et H2 (extraction
client), enfin P3.2-A/B/C (serveur sans dépendances graphiques).
