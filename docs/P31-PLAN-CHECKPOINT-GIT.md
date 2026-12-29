# Plan de futur checkpoint Git — état après P3.1-E3-C1/C2

Date : 29 décembre 2026. Branche `freebuff/0ceeca78f8d957b64a5c1200`, HEAD
`182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`. **Aucun `git add`, `git commit`, `git
push`, `git reset` ni nettoyage n'a été exécuté par ce lot.** Ce document prépare un
futur point de sauvegarde ; toutes les commandes sont des propositions.

## 1. État du worktree à la clôture

- Index vide ; branche et HEAD inchangés ; aucun commit ni push.
- Suivis : **7 `D`**, **26 `M`** ; non suivis : **61 `??`** (58 à l'ouverture + 3
  fichiers E3-C1/C2 : `src/ambiance_simulation.rs`,
  `docs/P31-E3-C1-STABILISATION.md`, `docs/P31-E3-C2-MOOD-NEUTRE.md`).
- Ignorés : `.apercus/`, `target/` (jamais à versionner). Les références C3/C4 sont
  hors dépôt (`/tmp/p31c3-reference-original`, `/tmp/p31c4-reference-original`) et ne
  doivent pas être ajoutées.
- Fichiers non suivis (61) : 26 crates (14 `fanal-protocol`, 12 `fanal-world`), 12
  modules `src` (dont `src/lib.rs`, `src/bin/fanal_server.rs`,
  `src/ambiance_simulation.rs`), 6 tests d'intégration, 16 docs dans `docs/` et
  `RAPPORT-MULTIJOUEUR.md`. Détail exhaustif et classement :
  [P31-E3-C1-STABILISATION.md](P31-E3-C1-STABILISATION.md).

## 2. Groupes logiques et dépendances

| Groupe | Fichiers | Dépendances | Compile après commit partiel ? |
|---|---|---|---|
| G1 — Manifests, workspace, CI | `Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml` | G2 (membres et deps `fanal-protocol`/`fanal-world`), G6 (`src/bin/fanal_server.rs` déclaré dans `[[bin]]`) | **Non** seul : `Cargo.toml` final déclare `src/bin/fanal_server.rs` absent de `HEAD`, ajoute les membres et `autobins=false` |
| G2 — `fanal-protocol` | `crates/fanal-protocol/**` (14), `tests/protocole.rs` | G1 (membre), consommateurs dans G5/G6 (réexports de `src/reseau.rs`, etc.) | **Non** intégré : la crate seule compile, mais le workspace final ne compile pas sans G5/G6 |
| G3 — `fanal-world` + suppressions | `crates/fanal-world/**` (12), 7 `D` `src/{blocks,gen,mesh,noise,ruins,save,world}.rs`, `tests/{monde_p31c4,sauvegarde_p31c4,bench_monde}.rs` | G1, G2 (`fanal-world` dépend de `fanal-protocol`), G4 (`src/lib.rs` réexporte) | **Non** : supprimer les anciens `src/*.rs` sans `src/lib.rs` et les imports adaptés casse la compilation |
| G4 — Réexports et déplacements | `src/lib.rs`, `src/ambiance_simulation.rs` (réexport `audio`), `src/evenements_simulation.rs`, `src/etat_partie.rs`, `src/entree_simulation.rs` | G2, G3, G5/G6 | **Non** : `src/lib.rs` déclare tous les modules, dont ceux de G6 et les crates |
| G5 — Simulation, client, audio, protocole/état/événements | 26 fichiers suivis `M` (hors docs/CI) : `src/{app,audio,barque,celeste,env,game,input,inv,items,main,mobs,nef,optique,phares,player,render,reseau,survie,tests,tools,touches,ui}.rs` + `src/{bench,butin,lancement,session,stats}.rs` | G1–G4, G6, G7 | **Non** isolément : chaque fichier mélange plusieurs lots |
| G6 — Serveur dédié, session, réseau, outils | `src/bin/fanal_server.rs`, `src/{serveur,session,butin,stats,bench,lancement}.rs`, `tests/{serveur_dedie,sauvegarde_p31c3}.rs` | G2, G4, G5 | **Non** : `serveur.rs`/`session.rs` lisent `Game`, `audio`, `render` |
| G7 — Tests et fixtures | `tests/*.rs` (6), tests intégrés à `src/game.rs`, `src/mobs.rs`, `src/audio.rs`, `src/ambiance_simulation.rs`, `src/evenements_simulation.rs` | G2–G6 | **Non** : les tests référencent les modules nouveaux ; aucune fixture binaire interne (les tests créent leurs mondes ; C3/C4 ignorés = références externes) |
| G8 — Documentation | `docs/ARCHITECTURE.md` (M), `docs/{AUDIT-ARCHITECTURE-MULTIJOUEUR,DEPENDANCES-MOTEUR,EXTRACTION-FANAL-WORLD,P31-E2-ETAT-NEUTRE,P31-E3-AUDIT-SIMULATION-CLIENT,P31-E3-EVENEMENTS-NEUTRES,P31-E3-REFERENCE,P31-E3-C1-STABILISATION,P31-E3-C2-MOOD-NEUTRE,P31-PLAN-CHECKPOINT-GIT,PERFORMANCES-MULTIJOUEUR,PREPARATION-FANAL-CORE,PREPARATION-FANAL-WORLD,PROTOCOLE-RESEAU,SERVEUR-DEDIE,STABILISATION-P31D}.md`, `RAPPORT-MULTIJOUEUR.md` | aucune (hors liens) | **Oui** seul : un commit documentaire (G8) laisse le code inchangé et compilable |

Fichiers à lots mélangés (à ne jamais isoler au niveau fichier) :
`Cargo.toml`, `Cargo.lock`, `.github/workflows/ci.yml`, `docs/ARCHITECTURE.md`,
`docs/PREPARATION-FANAL-CORE.md`, `src/lib.rs`, `src/game.rs`, `src/app.rs`,
`src/audio.rs`, `src/mobs.rs`, `src/reseau.rs`, `src/survie.rs`, `src/celeste.rs`,
`src/env.rs`, `src/render.rs`, `src/main.rs`, `src/input.rs`, `src/tools.rs`,
`src/tests.rs`, `src/ui.rs`, `src/items.rs`.

## 3. Stratégie A — checkpoint unique cohérent (recommandée)

Un seul commit contenant tout le worktree vérifié (E3-C1/C2 inclus), car les lots
C1–C4/D–E2–E3-A/B/C1/C2 sont interdépendants et aucun sous-ensemble fichier par
fichier ne laisse le workspace compilable. Avant staging : `cargo fmt --all -- --
check`, `cargo check --workspace --locked --all-targets`, `cargo check --workspace
--locked --all-targets --features robot`, `cargo clippy --workspace --all-targets
--locked -- -D warnings`, `cargo clippy --workspace --all-targets --locked --features
robot -- -D warnings`, `cargo test --workspace --locked`,
`cargo test --workspace --locked --features robot` (état vérifié : 209 réussis,
5 ignorés).

Commandes de staging proposées, **non exécutées** :

```bash
git add -- \
  Cargo.toml Cargo.lock .github/workflows/ci.yml \
  crates/fanal-protocol/Cargo.toml crates/fanal-protocol/src/*.rs \
  crates/fanal-world/Cargo.toml crates/fanal-world/src/*.rs \
  src/ambiance_simulation.rs src/evenements_simulation.rs src/etat_partie.rs src/entree_simulation.rs \
  src/bench.rs src/lib.rs src/bin/fanal_server.rs src/butin.rs src/lancement.rs \
  src/serveur.rs src/session.rs src/stats.rs \
  src/app.rs src/audio.rs src/barque.rs src/celeste.rs src/env.rs src/game.rs src/input.rs \
  src/inv.rs src/items.rs src/main.rs src/mobs.rs src/nef.rs src/optique.rs src/phares.rs \
  src/player.rs src/render.rs src/reseau.rs src/survie.rs src/tests.rs src/tools.rs \
  src/touches.rs src/ui.rs \
  tests/bench_monde.rs tests/monde_p31c4.rs tests/protocole.rs \
  tests/sauvegarde_p31c3.rs tests/sauvegarde_p31c4.rs tests/serveur_dedie.rs \
  docs/ARCHITECTURE.md docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md docs/DEPENDANCES-MOTEUR.md \
  docs/EXTRACTION-FANAL-WORLD.md docs/P31-E2-ETAT-NEUTRE.md \
  docs/P31-E3-AUDIT-SIMULATION-CLIENT.md docs/P31-E3-EVENEMENTS-NEUTRES.md \
  docs/P31-E3-REFERENCE.md docs/P31-E3-C1-STABILISATION.md docs/P31-E3-C2-MOOD-NEUTRE.md \
  docs/P31-PLAN-CHECKPOINT-GIT.md docs/PERFORMANCES-MULTIJOUEUR.md \
  docs/PREPARATION-FANAL-CORE.md docs/PREPARATION-FANAL-WORLD.md docs/PROTOCOLE-RESEAU.md \
  docs/SERVEUR-DEDIE.md docs/STABILISATION-P31D.md RAPPORT-MULTIJOUEUR.md

# Suppressions suivies (déplacements vers crates/fanal-world) :
git add -u -- \
  src/blocks.rs src/gen.rs src/mesh.rs src/noise.rs src/ruins.rs src/save.rs src/world.rs
```

Contrôles avant commit (proposés) : `git diff --cached --name-status` doit montrer
**7 `D`**, **26 `M`**, **61 `A`** (94 chemins, index sinon vide auparavant),
`git diff --cached --check` code 0, et aucun fichier de `target/`, `.apercus/` ou
`/tmp`. Message de commit suggéré : « P3.1 point de contrôle : crates protocole/monde,
état et événements neutres, Mood neutre, serveur dédié ». Commit non exécuté ici.

## 4. Stratégie B — plusieurs commits logiques

**Verdict : pas sûre en l'état au niveau fichier.** Seul un commit documentaire (G8)
peut être isolé sans risque ; tous les autres groupes échouent à la condition
« workspace compilable et testable après chaque commit » :
- G1 sans `src/bin/fanal_server.rs` casse `Cargo.toml` (`[[bin]]` manquant) ;
- G2/G3 sans `src/lib.rs` et sans imports adaptés cassent le paquet racine ;
- G4/G5/G6 dépendent mutuellement (`game` ↔ `mobs`/`reseau`/`render`, `app` ↔
  `audio`/`session`, `serveur` ↔ `session`) ;
- `src/game.rs`, `src/app.rs`, `src/reseau.rs`, `src/lib.rs`, `Cargo.toml`,
  `src/audio.rs`, `src/mobs.rs`, `docs/ARCHITECTURE.md` contiennent des hunks de
  plusieurs lots qu'un `git add <fichier>` ne sépare pas.

Si un historique détaillé est exigé plus tard, il faudra un découpage **par hunks**
(`git add -p` sur les fichiers mélangés), avec une vérification intermédiaire dans un
worktree temporaire avant chaque commit. Esquisse conditionnelle (non recommandée,
non exécutée) : (B1) socle documentaire G8 ou hunks manifests+crates+`src/bin` ;
(B2) hunks `fanal-world` + suppressions + `src/lib.rs` ; (B3) hunks état/entrées/
événements/ambiance + consommateurs ; (B4) hunks serveur/session/client ; (B5) tests
et docs restants. Chaque étape devrait passer `cargo check --workspace --locked
--all-targets` puis `cargo test --workspace --locked` avant poursuite. Les commandes
de staging B sont donc volontairement des `git add -p <fichiers>` à définir hunk par
hunk, pas des `git add` de fichiers entiers.

## 5. Conclusion

Recommandation : **stratégie A** (commit unique cohérent) immédiatement après
validation complète, puis commit documentaire séparé facultatif seulement s'il est
créé avant A ou après A sans toucher au code. Prochaine étape technique recommandée :
P3.1-E3-C3 (tables de sons de `audio.rs` sans `mobs::*`, `meteo` sans
`render::Sky`, extraction de la géométrie pure), avant de créer `fanal-core`.
