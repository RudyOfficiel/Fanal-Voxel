# P3.1 — Checkpoint architectural avant E3-C3

Date : 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`.

- **SHA ancien (HEAD initial)** : `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
- **SHA du checkpoint** : `bd61aa4e6153a5c5185cd04b275554a7591c0254` (renseigné en tête et au §2 par le
  commit documentaire qui suit le checkpoint).
- **Périmètre** : P3.1-C1 à P3.1-C4/D, P3.1-E2, P3.1-E3-A/B/C1/C2 et serveur dédié.
  **P3.1-E3-C3 n'est pas exécuté.** Aucun push.

## 1. Décision de checkpoint

Le worktree contient un ensemble interdépendant : les crates `fanal-protocol` et
`fanal-world`, leurs réexports, les modules neutres, le serveur dédié et les
adaptations client/audio/réseau ne peuvent pas être séparés en commits par fichier
sans casser la compilation. Le checkpoint est donc un **commit unique cohérent**
(stratégie A de `docs/P31-PLAN-CHECKPOINT-GIT.md`), complété par un **commit
documentaire** qui inscrit le SHA réel du checkpoint et les résultats de la
validation post-commit.

- Commit 1 (checkpoint) : 7 `D`, 26 `M`, 62 `A` = **95 chemins** (les 94 chemins du
  plan + ce document). Message : `refactor: isolate protocol and world crates,
  prepare headless server`.
- Commit 2 (documentation seule) : mise à jour de ce fichier avec le SHA du commit 1
  et les résultats de la validation indépendante. Aucun fichier de code n'y change.

Indexation explicite uniquement (`git add -- <liste>` et `git add -u -- <7
suppressions>`) ; aucun `git add .` ni `git add -A`, aucun `git reset --hard`, aucun
`git clean`, aucun changement de branche, aucune suppression de fichier.

## 2. État Git avant et après

### Avant (29 décembre 2026, 14:44 UTC, sortie conservée dans `/tmp/p31cp-git-initial.txt`)

- Branche : `freebuff/0ceeca78f8d957b64a5c1200` ; HEAD :
  `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
- Index vide (`git diff --cached --stat` vide) ; `git diff --check` : code 0.
- **7 `D`** : `src/{blocks,gen,mesh,noise,ruins,save,world}.rs`.
- **26 `M`** : `.github/workflows/ci.yml`, `Cargo.lock`, `Cargo.toml`,
  `docs/ARCHITECTURE.md`, `src/{app,audio,barque,celeste,env,game,input,inv,items,main,mobs,nef,optique,phares,player,render,reseau,survie,tests,tools,touches,ui}.rs`.
- **61 `??`** : 26 fichiers de crates (14 `fanal-protocol`, 12 `fanal-world`),
  12 fichiers `src/` (`ambiance_simulation`, `bench`, `bin/fanal_server`, `butin`,
  `entree_simulation`, `etat_partie`, `evenements_simulation`, `lancement`, `lib`,
  `serveur`, `session`, `stats`), 6 tests d'intégration, 16 documents `docs/` et
  `RAPPORT-MULTIJOUEUR.md`.
- Ignorés : `.apercus/` et `target/` (`git check-ignore -v` :
  `.gitignore:1:/target`, `.gitignore:9:.apercus/`). Les références de sauvegardes
  C3/C4 sont hors dépôt, sous `/tmp`, et ne sont pas versionnées.

### Après

- Commit 1 (checkpoint) : `bd61aa4e6153a5c5185cd04b275554a7591c0254` —
  `refactor: isolate protocol and world crates, prepare headless server`.
  `git show --stat --summary` : 88 fichiers changés, 22 258 insertions(+),
  2 094 suppressions(-), 7 renommages détectés ; `--no-renames` : 7 `D`, 26 `M`,
  62 `A` = **95 chemins**.
- Commit 2 (documentation seule) : HEAD final de ce document (hash complet dans le
  rapport de mission) — mise à jour de `docs/P31-CHECKPOINT-ARCHITECTURE.md` avec le
  SHA du checkpoint et les résultats de validation post-commit. Aucun code modifié.
- Branche inchangée : `freebuff/0ceeca78f8d957b64a5c1200` ; `git status --short
  --branch` : `## freebuff/0ceeca78f8d957b64a5c1200` seul, index vide, répertoire de
  travail propre ; `git diff --cached --stat` vide.
- `git diff --check` : code 0 ; `git diff HEAD^ HEAD --check` : code 0.
- Fichiers ignorés restants : `.apercus/`, `target/`,
  `outils/site/__pycache__/` (généré par la vérification locale du site, non
  versionné).
- Aucun fichier non suivi volontaire ; aucun push.

## 3. Inventaire exhaustif des modifications

Chaque chemin du périmètre est listé ci-dessous. Les 94 chemins présents à
l'ouverture sont complétés par ce document (`docs/P31-CHECKPOINT-ARCHITECTURE.md`,
créé par ce lot, non suivi avant le staging). Colonnes : statut Git avant staging
(`D`, `M`, `??`), lot principal (C1–C4/D/E2/E3/P3 ; certains fichiers cumulent
plusieurs lots), rôle, nécessités build/tests, génération automatique, volonté de
versionnement et risque d'oubli.

| Chemin | Statut Git | Lot supposé | Rôle | Nécessaire au build | Nécessaire aux tests | Généré automatiquement | Doit être versionné | Risque d'oubli |
|---|---|---|---|---|---|---|---|---|
| `.github/workflows/ci.yml` | M | C1/C4 | Configuration CI | Non | Non | Non | Oui | élevé |
| `Cargo.lock` | M | C1/C3/C4 | Verrou Cargo (généré, versionné) | Oui | Oui | Oui (Cargo) | Oui | élevé |
| `Cargo.toml` | M | C1/C3/C4 | Manifeste workspace/paquet | Oui | Oui | Non | Oui | élevé |
| `RAPPORT-MULTIJOUEUR.md` | ?? | P3 | Rapport multijoueur | Non | Non | Non | Oui | moyen |
| `crates/fanal-protocol/Cargo.toml` | ?? | C1/C3 | Manifeste crate | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/bloc.rs` | ?? | C1 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/constantes.rs` | ?? | C1 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/conteneurs.rs` | ?? | C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/entites.rs` | ?? | C1/C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/entrees.rs` | ?? | C2 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/etats.rs` | ?? | C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/instantanes.rs` | ?? | C1 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/lib.rs` | ?? | C1/C2/C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/messages.rs` | ?? | C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/objets.rs` | ?? | C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/panneaux.rs` | ?? | C2 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/sons.rs` | ?? | C3 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-protocol/src/trames.rs` | ?? | C1 | Code crate protocole | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/Cargo.toml` | ?? | D | Manifeste crate | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/blocks.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/coque.rs` | ?? | D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/gen.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/geometrie.rs` | ?? | D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/lib.rs` | ?? | D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/mesh.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/noise.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/ruins.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/save.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/section.rs` | ?? | D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `crates/fanal-world/src/world.rs` | ?? | C4/D | Code crate monde | Oui | Oui | Non | Oui | élevé |
| `docs/ARCHITECTURE.md` | M | P3/E2/E3 | Documentation architecture | Non | Non | Non | Oui | moyen |
| `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` | ?? | P3 | Audit architecture | Non | Non | Non | Oui | moyen |
| `docs/DEPENDANCES-MOTEUR.md` | ?? | P3 | Documentation dépendances | Non | Non | Non | Oui | moyen |
| `docs/EXTRACTION-FANAL-WORLD.md` | ?? | C4/D | Documentation extraction monde | Non | Non | Non | Oui | moyen |
| `docs/P31-E2-ETAT-NEUTRE.md` | ?? | E2 | Documentation état neutre | Non | Non | Non | Oui | moyen |
| `docs/P31-E3-AUDIT-SIMULATION-CLIENT.md` | ?? | E3 | Audit simulation/client | Non | Non | Non | Oui | moyen |
| `docs/P31-E3-C1-STABILISATION.md` | ?? | E3 | Stabilisation et plan checkpoint | Non | Non | Non | Oui | moyen |
| `docs/P31-E3-C2-MOOD-NEUTRE.md` | ?? | E3 | Neutralisation Mood | Non | Non | Non | Oui | moyen |
| `docs/P31-E3-EVENEMENTS-NEUTRES.md` | ?? | E3 | Événements neutres | Non | Non | Non | Oui | moyen |
| `docs/P31-E3-REFERENCE.md` | ?? | E3 | Références E3 | Non | Non | Non | Oui | moyen |
| `docs/P31-PLAN-CHECKPOINT-GIT.md` | ?? | E3 | Plan checkpoint Git | Non | Non | Non | Oui | moyen |
| `docs/PERFORMANCES-MULTIJOUEUR.md` | ?? | P3 | Performances | Non | Non | Non | Oui | moyen |
| `docs/PREPARATION-FANAL-CORE.md` | ?? | P3/E2/E3 | Préparation fanal-core | Non | Non | Non | Oui | moyen |
| `docs/PREPARATION-FANAL-WORLD.md` | ?? | C4/D | Préparation fanal-world | Non | Non | Non | Oui | moyen |
| `docs/PROTOCOLE-RESEAU.md` | ?? | C1/C2/C3 | Documentation protocole | Non | Non | Non | Oui | moyen |
| `docs/SERVEUR-DEDIE.md` | ?? | P3 | Documentation serveur dédié | Non | Non | Non | Oui | moyen |
| `docs/STABILISATION-P31D.md` | ?? | D | Stabilisation P3.1-D | Non | Non | Non | Oui | moyen |
| `src/ambiance_simulation.rs` | ?? | E3 | Code Mood neutre | Oui | Oui | Non | Oui | élevé |
| `src/app.rs` | M | P3/E3 | Code client/session/événements | Oui | Oui | Non | Oui | élevé |
| `src/audio.rs` | M | P3/E3 | Code audio (réexport Mood) | Oui | Oui | Non | Oui | élevé |
| `src/barque.rs` | M | P3 | Code simulation | Oui | Oui | Non | Oui | élevé |
| `src/bench.rs` | ?? | P3 | Bancs (feature robot) | Non | Oui | Non | Oui | moyen |
| `src/bin/fanal_server.rs` | ?? | P3 | Binaire serveur dédié | Oui | Oui | Non | Oui | élevé |
| `src/blocks.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/butin.rs` | ?? | D | Code butin | Oui | Oui | Non | Oui | élevé |
| `src/celeste.rs` | M | P3/E2 | Code simulation | Oui | Oui | Non | Oui | élevé |
| `src/entree_simulation.rs` | ?? | E1 | Types entrées neutres | Oui | Oui | Non | Oui | élevé |
| `src/env.rs` | M | P3/E1 | Code simulation (Sky) | Oui | Oui | Non | Oui | élevé |
| `src/etat_partie.rs` | ?? | E2 | État de partie neutre | Oui | Oui | Non | Oui | élevé |
| `src/evenements_simulation.rs` | ?? | E3 | Événements neutres | Oui | Oui | Non | Oui | élevé |
| `src/game.rs` | M | P3/E2/E3 | Code simulation + tests | Oui | Oui | Non | Oui | élevé |
| `src/gen.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/input.rs` | M | P3/E1 | Code entrées client | Oui | Oui | Non | Oui | élevé |
| `src/inv.rs` | M | P3 | Code inventaire | Oui | Oui | Non | Oui | élevé |
| `src/items.rs` | M | P3/C3 | Code objets + réexport protocole | Oui | Oui | Non | Oui | élevé |
| `src/lancement.rs` | ?? | P3 | Boucle client/winit | Oui | Oui | Non | Oui | élevé |
| `src/lib.rs` | ?? | C1/C3/C4/D/E2/E3 | Bibliothèque + réexports | Oui | Oui | Non | Oui | élevé |
| `src/main.rs` | M | P3 | Point d’entrée client | Oui | Oui | Non | Oui | élevé |
| `src/mesh.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/mobs.rs` | M | P3/E1/E2/E3 | Code créatures + Mood | Oui | Oui | Non | Oui | élevé |
| `src/nef.rs` | M | P3/C3 | Code néfs + réexport protocole | Oui | Oui | Non | Oui | élevé |
| `src/noise.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/optique.rs` | M | P3/E3 | Code optique | Oui | Oui | Non | Oui | élevé |
| `src/phares.rs` | M | P3/D | Code phares | Oui | Oui | Non | Oui | élevé |
| `src/player.rs` | M | P3/E1 | Code joueur/physique | Oui | Oui | Non | Oui | élevé |
| `src/render.rs` | M | P3 | Code rendu + compteurs | Oui | Oui | Non | Oui | élevé |
| `src/reseau.rs` | M | P3/C1/C2/C3/E2 | Code réseau + réexports protocole | Oui | Oui | Non | Oui | élevé |
| `src/ruins.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/save.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `src/serveur.rs` | ?? | P3 | Serveur dédié headless | Oui | Oui | Non | Oui | élevé |
| `src/session.rs` | ?? | P3 | Orchestration hôte | Oui | Oui | Non | Oui | élevé |
| `src/stats.rs` | ?? | P3 | Statistiques + réexport protocole | Oui | Oui | Non | Oui | élevé |
| `src/survie.rs` | M | P3/C3/E2/E3 | Code survie + réexport protocole | Oui | Oui | Non | Oui | élevé |
| `src/tests.rs` | M | P3/E3 | Scénarios robot (feature robot) | Non | Oui | Non | Oui | moyen |
| `src/tools.rs` | M | P3/E1/E3 | Outils robot (feature robot) | Non | Oui | Non | Oui | moyen |
| `src/touches.rs` | M | P3/E1 | Configuration touches | Oui | Oui | Non | Oui | élevé |
| `src/ui.rs` | M | P3 | Interface client | Oui | Oui | Non | Oui | élevé |
| `src/world.rs` | D | C4/D | Code supprimé (déplacé dans fanal-world) | Non | Non | Non | Oui | élevé |
| `tests/bench_monde.rs` | ?? | D | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `tests/monde_p31c4.rs` | ?? | C4 | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `tests/protocole.rs` | ?? | C1/C2/C3 | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `tests/sauvegarde_p31c3.rs` | ?? | C3 | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `tests/sauvegarde_p31c4.rs` | ?? | C4 | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `tests/serveur_dedie.rs` | ?? | P3 | Test d’intégration | Non | Oui | Non | Oui | élevé |
| `docs/P31-CHECKPOINT-ARCHITECTURE.md` | ?? | P3.1-CHECKPOINT | Documentation checkpoint | Non | Non | Non | Oui | faible |

Synthèse : 95 chemins au checkpoint = 7 suppressions suivies, 26 modifications
suivies, 62 ajouts (61 fichiers non suivis au départ + ce document). `Cargo.lock`
est le seul fichier généré automatiquement et il est versionné (verrou du
workspace). Tous les autres fichiers du périmètre sont des sources, manifests,
tests ou documents à versionner. Aucun fichier de `target/`, `.apercus/`, log,
secret, référence `/tmp` ou fichier personnel n'est inclus.

## 4. Suppressions suivies et déplacements vers `fanal-world`

Les 7 fichiers supprimés de `src/` existent dans `crates/fanal-world/src/` et
`src/lib.rs` réexporte les 10 modules de la crate :

```rust
pub use fanal_world::{blocks, coque, gen, geometrie, mesh, noise, ruins, save, section, world};
```

| Ancien chemin (`HEAD`) | Nouveau chemin | Lignes `HEAD` → nouveau |
|---|---|---|
| `src/blocks.rs` | `crates/fanal-world/src/blocks.rs` | 976 → 964 |
| `src/gen.rs` | `crates/fanal-world/src/gen.rs` | 1130 → 1130 |
| `src/mesh.rs` | `crates/fanal-world/src/mesh.rs` | 1045 → 1101 |
| `src/noise.rs` | `crates/fanal-world/src/noise.rs` | 155 → 159 |
| `src/ruins.rs` | `crates/fanal-world/src/ruins.rs` | 1383 → 1264 |
| `src/save.rs` | `crates/fanal-world/src/save.rs` | 557 → 557 |
| `src/world.rs` | `crates/fanal-world/src/world.rs` | 933 → 990 |

Les chemins historiques `fanal::blocks::…`, `fanal::gen::…`, `fanal::mesh::…`,
`fanal::save::…`, `fanal::world::…` restent utilisés par les tests d'intégration
(`tests/monde_p31c4.rs`, `tests/sauvegarde_p31c4.rs`, `tests/protocole.rs`,
`tests/bench_monde.rs`, `tests/serveur_dedie.rs`) et compilent grâce aux réexports.
Aucun test n'a été supprimé : les 209 tests actifs et 5 ignorés du worktree sont
retrouvés avant et après (`Cargo.toml` inchangé sur ce point).

## 5. Exclusions, secrets et fichiers ignorés

- `git status --ignored --short` : `.apercus/`, `target/` et
  `outils/site/__pycache__/` (créé par l'exécution locale de
  `python3 outils/site/verifier.py`, ignoré par `.gitignore:10:__pycache__/`). Ce
  dernier n'est pas versionné.
- `git check-ignore -v target .apercus` : `.gitignore:1:/target` et
  `.gitignore:9:.apercus/` (code 0).
- Aucun fichier nécessaire à la compilation ou aux tests n'est ignoré : les
  manifests, crates, sources, tests et documents sont tous visibles dans
  `git status --porcelain=v1 -uall` ou suivis.
- Analyse de secrets sur 260 fichiers versionnables (suivis + non suivis hors
  ignorés) : une seule correspondance, `launcher/src/main.rs:869` `secret: bool,`
  dans la signature du champ de saisie masqué du launcher (faux positif, fichier
  suivi non modifié par ce lot). Aucun nom de fichier suspect (`.env`, clé, `.log`,
  base, binaire, image, secret/token/password).
- Les références `/tmp/p31c3-reference-original` et
  `/tmp/p31c4-reference-original` restent hors dépôt.

## 6. Audit d'architecture réelle

### 6.1 Workspace

`Cargo.toml` déclare les membres `launcher`, `crates/fanal-protocol`,
`crates/fanal-world` et le paquet racine `fanal` 1.6.0 (`autobins = false`, binaires
`fanal` = `src/main.rs` et `fanal-server` = `src/bin/fanal_server.rs`, feature
`robot = []`). `cargo metadata --locked` (log `/tmp/p31cp-metadata.log`) confirme
4 membres : `fanal 1.6.0`, `fanal-protocol 0.1.0`, `fanal-world 0.1.0`,
`fanal-launcher 0.3.1`.

### 6.2 `fanal-protocol`

- Manifeste `crates/fanal-protocol/Cargo.toml` présent (`publish = false`).
- Dépendances directes : `serde`, `serde_json` uniquement (aucune dépendance
  graphique, audio ou moteur).
- 12 modules déclarés dans `src/lib.rs`, tous présents :
  `bloc`, `constantes`, `conteneurs`, `entites`, `entrees`, `etats`, `instantanes`,
  `messages`, `objets`, `panneaux`, `sons`, `trames` (14 fichiers avec `Cargo.toml`
  et `lib.rs`).
- Protocole toujours en version 2 : `pub const VERSION_PROTOCOLE: u16 = 2;`
  (`src/constantes.rs:14`). Aucun changement de version ni de format n'est apporté
  par ce lot.
- 53 tests unitaires `#[test]` dans la crate (tous verts) ; `tests/protocole.rs`
  ajoute 6 tests d'intégration. Les tests de sérialisation (trames, messages,
  entrées, états, instantanés, objets, entités, conteneurs, panneaux) sont
  présents.
- Compatibilité des anciens imports : `src/reseau.rs` réexporte les types publics
  (`BarqueReseau`, `BlocReseau`, `ConteneurReseau`, `DardReseau`, `DropReseau`,
  `EntreeJoueur`, `EntreeUdp`, `EtatJoueur`, `EtatLocalInvite`, `EtatReseau`,
  `LeviReseau`, `MessageInvite`, `MobReseau`, `NefReseau`, `PanneauReseau`,
  `MAX_JOUEURS`, `PORT_DEFAUT`, `VERSION_PROTOCOLE`) et conserve les fonctions
  d'adaptation ; `src/survie.rs`, `src/nef.rs`, `src/items.rs`, `src/stats.rs`
  réexportent leurs types historiques.

### 6.3 `fanal-world`

- Manifeste `crates/fanal-world/Cargo.toml` présent.
- Dépendances directes : `fanal-protocol`, `bytemuck`, `flate2`, `glam`,
  `rustc-hash`. Aucune dépendance `wgpu`, `winit`, `cpal`, `render` ou `audio` ;
  la crate est indépendante du client graphique.
- 10 modules déclarés dans `src/lib.rs`, tous présents : `blocks`, `coque`, `gen`,
  `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world` (12 fichiers
  avec `Cargo.toml` et `lib.rs`).
- 13 tests unitaires (dont 7 dans `save.rs` pour la sauvegarde, plus génération,
  maillage, monde, ruines, etc.), tous verts. Tests d'intégration dédiés :
  `tests/monde_p31c4.rs` (11 verts) et `tests/bench_monde.rs` (1 ignoré).
- Réexports des anciens chemins : `src/lib.rs` réexporte les 10 modules ; les
  consommateurs historiques compilent sans changement (vérifié par les tests
  ci-dessus).

### 6.4 Modules neutres de simulation

| Module | Rôle réel | Imports de production | Tests |
|---|---|---|---|
| `src/entree_simulation.rs` | Types d'entrée neutres (`EntreeSimulation`, `CommandeJeu`, `LibellesCommandes`) sans winit ni client | **aucun** | 5 |
| `src/etat_partie.rs` | État de partie neutre (`Meta`, `OptionsMonde`, `Beast`, `Celeste`, `Drop`, `Open`, `RoleJeu`, `COOK`) | `crate::env`, `fanal_protocol::{Furnace, NefS, Stack}`, `glam::{IVec3, Vec3}`, `rustc_hash::FxHashSet`, `serde` | 3 (les tests `cfg(test)` utilisent `crate::game`/`survie`) |
| `src/evenements_simulation.rs` | Événements neutres (`EvenementSon`, `EvenementSimulation`) et file bornée | `fanal_protocol::Sfx`, `glam::DVec3` | 2 |
| `src/ambiance_simulation.rs` | `Mood` neutre (14 champs `f32`, `Clone, Copy, Default, Debug`, sans `serde`) | **aucun** | 2 |

`src/audio.rs` conserve le réexport temporaire
`pub use crate::ambiance_simulation::Mood;` pour `crate::audio::Mood` (utilisé par
`src/tools.rs`) ; `src/mobs.rs` et `src/app.rs` importent directement le type
neutre. Aucun de ces modules n'ajoute de dépendance graphique ou audio.

### 6.5 Serveur dédié

- Cible `fanal-server` présente (`src/bin/fanal_server.rs` → `fanal::serveur::executer`),
  déclarée dans `Cargo.toml` ; options `--monde`, `--creer`, `--graine`, `--port`,
  `--nom`, `--pvp`, `--rayon`, `--sans-upnp`, `--duree`, `--aide`.
- Création et rechargement d'un monde : vérifiés par le test d'intégration
  `serveur_dedie_headless_creation_sauvegarde_et_rechargement` et par deux
  exécutions réelles du binaire (`--creer` puis rechargement, logs
  `/tmp/p31cp-serveur-creation.log` et `/tmp/p31cp-serveur-rechargement.log`).
- **Absence d'initialisation graphique à l'exécution** : le serveur affiche
  `Rendu : désactivé (ni fenêtre, ni Renderer, ni audio, ni maillage)` et le bilan
  final `Dépendances graphiques initialisées : Renderer 0 instance(s), 0 moteur(s) ·
  audio 0 sortie(s) · fenêtre 0 boucle(s)` ; compteurs lus via
  `render::instances_creees()`, `render::moteurs_crees()`, `audio::sorties_ouvertes()`,
  `lancement::fenetres_creees()`. Aucun `Renderer`, moteur, sortie audio ni boucle
  de fenêtre n'est créé.
- **Dépendances graphiques encore présentes à la compilation** : le paquet `fanal`
  dépend toujours de `wgpu`, `winit` et `cpal` (et le binaire `fanal-server` est
  compilé dans ce même paquet) ; `cargo tree` montre `wgpu v24.0.5`,
  `winit v0.30.13`, `cpal v0.15.3`. C'est une dépendance de compilation/liaison,
  pas une initialisation à l'exécution. Les crates `fanal-protocol` et
  `fanal-world` n'ont, elles, aucune dépendance graphique.

## 7. Validations exécutées avant indexation

Environnement : `rustc 1.101.0 (4fe83d837 2026-12-22)`, `cargo 1.101.0
(6b5fa4792 2026-12-16)`, 4 CPU, sans GPU, sans audio, sans DISPLAY/WAYLAND. Les
commandes Cargo utilisent le cache du répertoire `target/` existant ; les logs sont
dans `/tmp/p31cp-<nom>.log` et les verdicts dans `/tmp/p31cp-valid-verdicts.txt`.

| Commande exacte | Code | Durée (s) | Tests passés | Échecs | Ignorés | Log |
|---|---:|---:|---:|---:|---:|---|
| `cargo fmt --all -- --check` | 0 | 1.339 | — | — | — | `/tmp/p31cp-fmt.log` |
| `cargo check --workspace --locked --all-targets` | 0 | 7.540 | — | — | — | `/tmp/p31cp-check-ws.log` |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | 0.087 | — | — | — | `/tmp/p31cp-check-robot.log` |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | 0.157 | — | — | — | `/tmp/p31cp-clippy-ws.log` |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | 0.103 | — | — | — | `/tmp/p31cp-clippy-robot.log` |
| `cargo clippy --locked --all-targets -p fanal-launcher -- -D warnings` | 0 | 0.117 | — | — | — | `/tmp/p31cp-clippy-launcher.log` |
| `cargo test --workspace --locked` | 0 | 72.346 | **209** | **0** | **5** | `/tmp/p31cp-test-ws.log` |
| `cargo test --workspace --locked --features robot` | 0 | 47.434 | **209** | **0** | **5** | `/tmp/p31cp-test-robot-ws.log` |
| `cargo build --workspace --locked` | 0 | 1.399 | — | — | — | `/tmp/p31cp-build-debug.log` |
| `cargo build --workspace --release --locked` | 0 | 0.131 | — | — | — | `/tmp/p31cp-build-release.log` |
| `cargo metadata --locked --format-version 1` | 0 | 0.181 | — | — | — | `/tmp/p31cp-metadata.log` |
| `cargo tree --locked` | 0 | 0.100 | — | — | — | `/tmp/p31cp-tree.log` |
| `cargo test --locked -p fanal-protocol` | 0 | 0.747 | 53 | 0 | 0 | `/tmp/p31cp-t-protocol-unit.log` |
| `cargo test --locked -p fanal-world` | 0 | 0.414 | 13 | 0 | 0 | `/tmp/p31cp-t-world-unit.log` |
| `cargo test --locked -p fanal-launcher` | 0 | 1.710 | 23 | 0 | 0 | `/tmp/p31cp-t-launcher.log` |
| `cargo test --locked --test protocole` | 0 | 0.157 | 6 | 0 | 0 | `/tmp/p31cp-t-protocole.log` |
| `cargo test --locked --test monde_p31c4` | 0 | 2.777 | 11 | 0 | 0 | `/tmp/p31cp-t-monde.log` |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1.334 | 1 | 0 | 2 | `/tmp/p31cp-t-c3.log` |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 14.305 | 1 | 0 | 2 | `/tmp/p31cp-t-c4.log` |
| `cargo test --locked --test serveur_dedie` | 0 | 16.294 | 4 | 0 | 0 | `/tmp/p31cp-t-serveur.log` |
| `cargo test --locked --lib evenement` | 0 | 0.747 | 5 | 0 | 0 | `/tmp/p31cp-t-evenements.log` |
| `cargo test --locked --lib mood` | 0 | 3.898 | 3 | 0 | 0 | `/tmp/p31cp-t-mood.log` |

Notes : les durées très courtes des checks/clippy/builds correspondent au cache
chaud du répertoire `target/`; chaque commande a bien été exécutée avec code 0 et
sans warning. Les tests ciblés sont un sous-ensemble des tests workspace et ne sont
**pas recomptés** dans le total : le total unique de référence est **209 actifs
réussis, 0 échec, 5 ignorés** pour `cargo test --workspace --locked` (identique avec
`--features robot`).

Décomposition des 15 suites de `cargo test --workspace --locked` :

| Suite | Passés | Échecs | Ignorés |
|---|---:|---:|---:|
| Bibliothèque `fanal` (`--lib`) | 97 | 0 | 0 |
| `tests/bench_monde.rs` | 0 | 0 | 1 |
| `tests/monde_p31c4.rs` | 11 | 0 | 0 |
| `tests/protocole.rs` | 6 | 0 | 0 |
| `tests/sauvegarde_p31c3.rs` | 1 | 0 | 2 |
| `tests/sauvegarde_p31c4.rs` | 1 | 0 | 2 |
| `tests/serveur_dedie.rs` | 4 | 0 | 0 |
| `launcher` (unitaires) | 23 | 0 | 0 |
| `fanal-protocol` (unitaires) | 53 | 0 | 0 |
| `fanal-world` (unitaires) | 13 | 0 | 0 |
| 5 suites à 0 test (doc-tests, binaires sans test) | 0 | 0 | 0 |
| **Total** | **209** | **0** | **5** |

Les 5 tests ignorés sont : 1 benchmark (`bench_monde`), 2 références C3
(`sauvegarde_p31c3`), 2 références C4 (`sauvegarde_p31c4`). Ils ne sont pas
présentés comme réussis ; les références C3/C4 sont relues séparément en §9.

Autres vérifications : `python3 outils/site/verifier.py` code 0
(`/tmp/p31cp-ci-site.log` : « Site OK : 5 boutons vers la dernière release, 10
images de galerie, 9 questions FAQ, police à jour (127 glyphes), 2100 Ko. »). La
syntaxe YAML de `.github/workflows/ci.yml` n'a pas pu être parsée par un parseur
dédié (`PyYAML`, `ruamel`, `ruby`, modules Node absents) ; le fichier a été inspecté
structurellement (indentation, absence de tabulations) et ses commandes ont été
exécutées localement à l'identique.

## 8. Reproductibilité sur copies indépendantes

### 8.1 Copie indépendante avant commit

- Copie `/tmp/p31cp-pre` créée par copie de **254 fichiers** exactement : tous les
  fichiers suivis présents dans le worktree (hors 7 suppressions) + les 62 fichiers
  non suivis du périmètre (dont ce document). Aucun `.git`, `target/`, `.apercus/`
  ni `__pycache__/` ; vérification `find` : 254 fichiers, liste identique à
  `git ls-files --cached --others --exclude-standard` (fichiers présents).
- Répertoire de compilation neuf : `CARGO_TARGET_DIR=/tmp/p31cp-pre-target`
  (aucun artefact réutilisé depuis le `target/` du dépôt).

| Commande (dans `/tmp/p31cp-pre`) | Code | Durée (s) | Tests passés | Échecs | Ignorés | Log |
|---|---:|---:|---:|---:|---:|---|
| `cargo metadata --locked --format-version 1` | 0 | 0.178 | — | — | — | `/tmp/p31cp-pre-metadata.log` |
| `cargo check --workspace --locked --all-targets` | 0 | 28.713 | — | — | — | `/tmp/p31cp-pre-check.log` |
| `cargo test --workspace --locked` | 0 | 93.438 | **209** | **0** | **5** | `/tmp/p31cp-pre-test.log` |
| `cargo build --workspace --release --locked` | 0 | 82.340 | — | — | — | `/tmp/p31cp-pre-release.log` |

- Manifests, résolution du workspace et cibles vérifiés : `cargo metadata` liste
  les 4 membres sous `/tmp/p31cp-pre` (`fanal`, `fanal-launcher`, `fanal-protocol`,
  `fanal-world`) et `target_directory=/tmp/p31cp-pre-target`. Les manifests et
  sources de `fanal-protocol`, `fanal-world`, `src/bin/fanal_server.rs` et des quatre
  modules neutres sont présents.
- Binaires produits : `/tmp/p31cp-pre-target/release/fanal` (14 399 760 octets) et
  `/tmp/p31cp-pre-target/release/fanal-server` (3 271 664 octets),
  `/tmp/p31cp-pre-binaires.log`.
- Serveur headless depuis les binaires neufs (`FANAL_MONDES=/tmp/p31cp-pre-mondes`, ports
  44811/44812, 2 s, `--sans-upnp`) : création code 0
  (`/tmp/p31cp-pre-serveur-creation.log`), rechargement code 0
  (`/tmp/p31cp-pre-serveur-rechargement.log`) ; les deux affichent
  `Rendu : désactivé …` et `Dépendances graphiques initialisées : Renderer 0
  instance(s), 0 moteur(s) · audio 0 sortie(s) · fenêtre 0 boucle(s)`.
- Cette copie de travail n'est **pas** encore la preuve d'un clone Git
  reproductible : la validation depuis le commit lui-même est décrite au §8.2.

### 8.2 Validation indépendante depuis le commit

- Archive Git du commit `bd61aa4e6153a5c5185cd04b275554a7591c0254` extraite par
  `git archive bd61aa4e6153a5c5185cd04b275554a7591c0254 | tar -x -C /tmp/p31cp-post` :
  `git ls-tree -r --name-only` = **254 fichiers**, extraits = **254**, ni `.git` ni
  `target/` (`/tmp/p31cp-post-archive.txt`). Le SHA archivé est vérifié.
- Manifests, crates `fanal-protocol`/`fanal-world`, `src/bin/fanal_server.rs` et
  modules neutres présents dans l'archive. `cargo metadata` liste les 4 membres sous
  `/tmp/p31cp-post` et `target_directory=/tmp/p31cp-post-target` (répertoire de
  compilation neuf, aucun binaire ni artefact réutilisé).

| Commande (dans `/tmp/p31cp-post`) | Code | Durée (s) | Tests passés | Échecs | Ignorés | Log |
|---|---:|---:|---:|---:|---:|---|
| `cargo metadata --locked --format-version 1` | 0 | 0.205 | — | — | — | `/tmp/p31cp-post-metadata.log` |
| `cargo check --workspace --locked --all-targets` | 0 | 30.586 | — | — | — | `/tmp/p31cp-post-check.log` |
| `cargo test --workspace --locked` | 0 | 93.080 | **209** | **0** | **5** | `/tmp/p31cp-post-test.log` |
| `cargo build --workspace --release --locked` | 0 | 71.282 | — | — | — | `/tmp/p31cp-post-release.log` |

- Binaires produits dans `/tmp/p31cp-post-target/release/` : `fanal`
  (14 399 760 octets) et `fanal-server` (3 271 664 octets),
  `/tmp/p31cp-post-binaires.log`.
- Serveur headless depuis les binaires du commit (`FANAL_MONDES=/tmp/p31cp-post-mondes`,
  ports 44821/44822, 2 s, `--sans-upnp`) : création code 0
  (`/tmp/p31cp-post-serveur-creation.log`), rechargement code 0
  (`/tmp/p31cp-post-serveur-rechargement.log`) ; les deux affichent
  `Rendu : désactivé …` et `Dépendances graphiques initialisées : Renderer 0
  instance(s), 0 moteur(s) · audio 0 sortie(s) · fenêtre 0 boucle(s)`, avec
  `Monde sauvegardé : /tmp/p31cp-post-mondes/post`.
- Le commit 2 est **documentaire seul** : `git diff --stat <sha-checkpoint> HEAD`
  ne montre que `docs/P31-CHECKPOINT-ARCHITECTURE.md`. L'arbre de code validé
  reste exactement celui du commit 1.

## 9. Compatibilité des sauvegardes (références historiques C3/C4)

Les deux références historiques sont disponibles hors dépôt :
`/tmp/p31c3-reference-original` et `/tmp/p31c4-reference-original`. Elles sont
limitées et **ne prouvent pas** la compatibilité avec toutes les sauvegardes
historiques.

- Empreintes SHA-256 des originaux avant tests (`/tmp/p31cp-ref/hash-c3-orig-avant.txt`,
  `/tmp/p31cp-ref/hash-c4-orig-avant.txt`) :
  - C3 : `monde.json` `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21`,
    `regions/r.0.0.fnl` `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7`.
  - C4 : `monde.json` `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc`,
    `regions/r.-1.0.fnl` `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c`,
    `regions/r.0.-1.fnl` `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925`,
    `regions/r.0.0.fnl` `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d`.
- Copies neuves utilisées pour les tests : `/tmp/p31cp-c3-copie` et
  `/tmp/p31cp-c4-copie` (copie `cp -a` des originaux ; aucun test n'écrit dans les
  originaux).
- Relectures filtrées :
  - `FANAL_P31C3_REF=/tmp/p31cp-c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --nocapture`
    → code 0, **1 passé, 0 échec, 2 filtrés**, log `/tmp/p31cp-ref/relire-c3.log`.
  - `FANAL_P31C4_REF=/tmp/p31cp-c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --nocapture`
    → code 0, **1 passé, 0 échec, 2 filtrés**, log `/tmp/p31cp-ref/relire-c4.log`.
- Empreintes des originaux après tests : identiques aux empreintes avant
  (`diff` vide, `/tmp/p31cp-ref/diff-orig-c3.txt` et `diff-orig-c4.txt`, code 0).
- Les copies de travail diffèrent des originaux uniquement par `monde.json.bak`
  créé par le test de sauvegarde (`/tmp/p31cp-ref/diff-copie-c3.txt`,
  `diff-copie-c4.txt`, code 1 attendu pour ce seul fichier) ; les originaux sont
  intacts.

## 10. Compatibilité réseau

- `VERSION_PROTOCOLE` reste **2** ; aucun changement de protocole, de trame, de
  type sérialisé ou de comportement réseau n'est introduit par ce lot (les fichiers
  concernés ne font que déplacer des types vers `fanal-protocol`, réexporter les
  anciens chemins et adapter les imports de simulation).
- Tests : 53 tests unitaires de `fanal-protocol`, 6 tests d'intégration
  `tests/protocole.rs`, 4 tests `tests/serveur_dedie.rs` (dont deux invités
  headless et déconnexion, sur boucle locale uniquement), tous verts.
- Le serveur accepte TCP + UDP, protocole 2, 4 joueurs maximum ; les tests
  headless utilisent la boucle locale et ne constituent **pas** un test Internet ni
  multi-machines réel.

## 11. Dépendances restantes, risques et limites

### Dépendances restantes

- Le paquet racine `fanal` (client + serveur) dépend encore de `wgpu 24.0.5`,
  `winit 0.30.13`, `cpal 0.15.3`, `glam`, `bytemuck`, `flate2`, `pollster`, `png`,
  `serde`, `serde_json`, `rustc-hash` et des crates internes `fanal-protocol` et
  `fanal-world`.
- `fanal-protocol` : `serde`, `serde_json` seulement. `fanal-world` :
  `fanal-protocol`, `bytemuck`, `flate2`, `glam`, `rustc-hash` seulement.
- Le binaire `fanal-server` reste compilé dans le paquet `fanal` et conserve donc
  les dépendances graphiques à l'édition de liens, sans les initialiser à
  l'exécution.
- Adaptateurs temporaires restants avant E3-C3 : `src/audio.rs` importe
  `crate::mobs::*` et réexporte `Mood` ; `src/render.rs` réexporte `env::Sky` ;
  `src/tools.rs` utilise `use crate::audio::*;` pour construire des `Mood`.

### Risques connus

- Extraction non encore séparée en crates `fanal-core`/`fanal-client` : le client
  et le serveur partagent le même paquet, donc les dépendances graphiques restent
  dans l'arbre de compilation du serveur.
- Les réexports de compatibilité (`src/lib.rs`, `src/reseau.rs`, `src/audio.rs`,
  `src/render.rs`, etc.) masquent temporairement les anciens chemins ; leur
  suppression prématurée casserait des imports historiques.
- Couplages `audio ↔ mobs` et `tools → audio::Mood` encore présents.
- Les validations headless ne couvrent pas le client graphique réel ni la montée en
  charge.

### Limites des validations (éléments non testés)

N'ont **pas** été testés dans ce lot :

- client graphique réel (fenêtre, rendu, Vulkan, interface utilisateur, FPS) ;
- audio réel (périphérique, sortie sonore) ;
- Windows ;
- parties Internet multi-machines ;
- UPnP réel ;
- CI GitHub Actions réelle (aucune exécution sur GitHub) ;
- montée en charge 50/100 joueurs ;
- compatibilité avec toutes les sauvegardes historiques (seules les deux références
  C3/C4 ciblées ont été relues) ;
- tests de fumée robot réels `--test base/coop/multi/contenu` (aucun GPU/Vulkan ni
  Xvfb disponible ici ; `fanal --test base` échouerait faute de carte graphique).

Aucun gain de performance n'est revendiqué : aucune mesure comparative n'a été
faite dans ce lot.

## 12. Risques et étapes suivantes

1. **P3.1-E3-C3 (préparé, non exécuté)** — court périmètre proposé :
   - extraire les tables de sons de `src/audio.rs` (`DAY`, `NIGHT`, `CAVE`, etc.)
     hors du glob `use crate::mobs::*;` et supprimer ce glob ;
   - faire dépendre la météo directement de `env::Sky` (le type vit dans `env`,
     `render::Sky` n'est qu'un réexport) ;
   - migrer `src/tools.rs` vers `crate::ambiance_simulation::Mood` ;
   - supprimer le réexport temporaire `audio::Mood` après migration de tous les
     consommateurs ;
   - ajouter les tests de caractérisation nécessaires (tables de sons, formules
     météo, Mood dans les outils) et vérifier les risques de régression
     audio/mobs/tools.
2. Après E3-C3 : vérifier à nouveau workspace, tests et sauvegardes, puis préparer
   les extractions suivantes (`fanal-core`/`fanal-client`) sans mélange de lots.
3. Le commit 2 documentaire doit rester local ; aucun push n'est autorisé par ce
   lot.

## 13. Instructions de reproduction

Prérequis : Linux x86_64 avec Rust 1.101.0 (`rustup` avec `rustfmt` et `clippy`),
et `libasound2-dev` pour le lien audio de `fanal` (paquet installé dans la CI
Ubuntu). Aucun GPU, Vulkan, X11/Wayland ni périphérique audio n'est requis pour les
commandes workspace et le serveur headless ; le robot (feature `robot`) nécessite
en plus `mesa-vulkan-drivers`, `xvfb` et `libxkbcommon-x11-0` pour des scénarios
réels.

Depuis la racine du dépôt :

```bash
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo clippy --workspace --all-targets --locked --features robot -- -D warnings
cargo test --workspace --locked
cargo test --workspace --locked --features robot
cargo build --workspace --locked
cargo build --workspace --release --locked
cargo metadata --locked --format-version 1
```

Reproduction depuis le commit du checkpoint dans un répertoire neuf, sans
`target/` :

```bash
git archive <sha-checkpoint> | tar -x -C /tmp/fanal-verif
cd /tmp/fanal-verif
CARGO_TARGET_DIR=/tmp/fanal-verif-target cargo check --workspace --locked --all-targets
CARGO_TARGET_DIR=/tmp/fanal-verif-target cargo test --workspace --locked
CARGO_TARGET_DIR=/tmp/fanal-verif-target cargo build --workspace --release --locked
CARGO_TARGET_DIR=/tmp/fanal-verif-target target/release/fanal-server --monde demo --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 44801
```

Relecture des références C3/C4 (copies neuves obligatoires, jamais les originaux) :

```bash
cp -a /tmp/p31c3-reference-original /tmp/c3-copie
cp -a /tmp/p31c4-reference-original /tmp/c4-copie
FANAL_P31C3_REF=/tmp/c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --nocapture
FANAL_P31C4_REF=/tmp/c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --nocapture
```

Contrôle serveur headless : observer `Rendu : désactivé …` et
`Dépendances graphiques initialisées : Renderer 0 instance(s), 0 moteur(s) · audio
0 sortie(s) · fenêtre 0 boucle(s)` dans la sortie du binaire.
