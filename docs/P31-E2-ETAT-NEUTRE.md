# P3.1-E2 — État neutre et tests de caractérisation

Date : 29 décembre 2026. Dépôt : `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
Aucun commit, aucun push, aucune crate `fanal-core` créée dans ce lot.

Ce document décrit le lot P3.1-E2 : extraction des types d'état neutres dans
`src/etat_partie.rs`, suppression des imports directs de `reseau.rs` vers `game.rs`
et `survie.rs`, et tests de caractérisation. Les faits sont **exécutés**,
**vérifiés par lecture** ou **impossibles** (limites §9).

## 1. Résultat

- Module interne `src/etat_partie.rs` créé (réexporté par `fanal::etat_partie`,
  jamais une crate Cargo). Il n'importe ni `render`, ni `audio`, ni `app`, ni `ui`,
  ni `input`, ni `winit`, ni `wgpu`, ni `cpal`, ni `Game`.
- Types déplacés : `Meta` (et son `Default`), `OptionsMonde`, `Beast`, `Drop`, `Open`,
  `RoleJeu`, l'alias `Celeste` et la borne `COOK`.
- Anciens chemins conservés par réexport : `game::{Meta, OptionsMonde, Beast}`,
  `survie::{Drop, Open, COOK}`, `reseau::RoleJeu`, `celeste::Celeste`.
- `reseau.rs` n'importe plus `game.rs` ni `survie.rs` : 1 import direct vers `game`
  et 2 références vers `survie` (`Open`, `COOK`) avant, 0 après. Le cycle
  `game ↔ reseau` est supprimé au niveau des modules ; l'arête simple
  `game → reseau` reste (adaptation réseau dans `game.rs`).
- 12 tests ajoutés (inventaire, artisanat, raycast, AABB, pose/casse, survie,
  créatures, 3 pour l'état neutre, `Bienvenue`) : 200 tests actifs, 0 échec, 5 ignorés.
- Protocole v2, identifiants, génération et format de sauvegarde inchangés
  (vérifié par tests JSON, tests de compatibilité et références C3/C4 sur copies).

## 2. Audit des types candidats

| Type | Fichier initial | Dépendances | Sérialisation | Usages | Risque | Déplaçable ? |
|---|---|---|---|---|---|---|
| `Meta` | `src/game.rs` l. 26-108, `Default` l. 142-198 | `serde`, `Stack`, `Furnace`, `NefS` (`fanal-protocol`), `Drop`, `Beast`, `Celeste`, `FxHashSet`, `env::DAY` | `#[derive(Serialize, Deserialize, Clone)]`, `#[serde(default)]` sur le conteneur et 20 champs, JSON `monde.json` | 72 références dans 13 fichiers ; `MessageHote::Bienvenue`, sauvegardes, `Meta::default` | élevé (format figé) | **oui**, avec `Drop`, `Beast`, `Celeste` déplacés aussi et test JSON complet |
| `OptionsMonde` | `src/game.rs` l. 113-121 | aucune | non | 12 références (`game`, `app`, `tests`) | faible | **oui** |
| `Beast` | `src/game.rs` l. 133-141 | `serde` | `Serialize, Deserialize, Clone` | 5 références (`Meta.mobs`, `game`, `tests`) | faible | **oui** |
| `Open` | `src/survie.rs` l. 23-36 | `glam::IVec3` | non (`PartialEq, Debug, Copy, Clone`) | 82 références : `game`, `inv`, `app`, `hameaux`, `phares`, `reseau` (`panneau_*`) | moyen (type de gameplay partagé avec interface et réseau) | **oui** : données pures sans champ graphique ni méthode ; `reseau` en a besoin |
| `RoleJeu` | `src/reseau.rs` l. 41-48 | aucune | non | 41 références (`game`, `session`, `serveur`, `app`, `nef`, `bench`, `tests`) | faible | **oui** |
| `Drop` (hors liste initiale) | `src/survie.rs` l. 12-19 | `serde`, `Stack`, `glam::Vec3` | `Clone, Serialize, Deserialize`, `#[serde(skip)] v` | `Meta.drops`, `Game.drops`, `survie`, `bench` | moyen (champ `v` ignoré volontairement) | **oui**, requis par `Meta` |
| `Celeste` (hors liste initiale) | `src/celeste.rs` l. 21 | aucune (alias de tuple) | via `Meta.celestes` | 1 usage hors `celeste.rs` : champ `Meta.celestes` | faible | **oui** : alias `([f64; 3], f64, f32)` déplacé, réexporté par `celeste` |
| `COOK` (hors liste initiale) | `src/survie.rs` l. 20 | aucune | borne de `Furnace.cook` | `survie::furnaces_step`, `reseau::assainir_conteneur`, `inv`, `game` | faible | **oui** : constante de données partagée ; nécessaire pour supprimer le dernier accès `reseau → survie` |

Points vérifiés avant déplacement :

- `Meta` n'a aucune méthode propre ni référence à `Game` ; seul son `Default` lit
  `env::DAY` et `env!("CARGO_PKG_VERSION")`.
- `Meta` contient `vu: FxHashSet<(i16, i16)>` (sérialisé en tableau), `equipped: [Stack; 2]`,
  `furnaces: Vec<((i32, i32, i32), Furnace)>`, `nefs: Vec<NefS>`, `celestes: Vec<Celeste>`,
  `mobs: Vec<Beast>`, `drops: Vec<Drop>`.
- `pvp` (comme `habites`, `celestes`, `chantiers`, `troc`, `barques`, `optiques`,
  `balises`, `cadres`, `melodie`, `timbre_melodie`, `paisible`, `difficile`, `encre`,
  `jour_court`, `mort_definitive`, `sans_ruines`) porte `#[serde(default)]` au niveau du
  champ : absent d'un ancien `monde.json`, il prend le défaut du **type** (`false`, `0`,
  vide), et non celui de `Meta::default()` (`pvp = true`). Ce comportement existant est
  conservé et figé par test.
- `MessageHote::Bienvenue { id, meta: Box<Meta>, modifs, temps, proto }` reste dans
  `reseau.rs` et continue de transporter `Meta` (dette documentée §9 ; JSON inchangé).

## 3. Contenu de `etat_partie.rs`

Imports : `crate::env`, `fanal_protocol::{Furnace, NefS, Stack}`, `glam::{IVec3, Vec3}`,
`rustc_hash::FxHashSet`, `serde::{Deserialize, Serialize}`. Aucun import interdit, aucune
référence à `Game`. Éléments :

- `pub struct Meta` (52 champs, attributs `serde` recopiés à l'identique) + `impl Default` ;
- `pub struct OptionsMonde` ; `pub struct Beast` ; `pub type Celeste = ([f64; 3], f64, f32)` ;
- `pub struct Drop` (`#[serde(skip)] pub v: Vec3`) ; `pub const COOK: f32 = 6.0` ;
- `pub enum Open` (7 variantes) ; `pub enum RoleJeu` (`Solo` par défaut, `Hote`, `Invite`).

Tests internes (3) : `meta_par_defaut_json_et_cles`,
`meta_json_ancien_et_aller_retour_complet`, `types_neutres_et_chemins_reexportes`.

## 4. Réexports conservés

| Ancien chemin | Réexport | Fichier |
|---|---|---|
| `game::Meta`, `game::OptionsMonde`, `game::Beast` | `pub use crate::etat_partie::{Beast, Meta, OptionsMonde};` | `src/game.rs` |
| `survie::Drop`, `survie::Open`, `survie::COOK` | `pub use crate::etat_partie::{Drop, Open, COOK};` | `src/survie.rs` |
| `reseau::RoleJeu` | `pub use crate::etat_partie::RoleJeu;` | `src/reseau.rs` |
| `celeste::Celeste` | `pub use crate::etat_partie::Celeste;` | `src/celeste.rs` |
| `fanal::etat_partie::*` | `pub mod etat_partie;` | `src/lib.rs` |

Aucun autre import interne réécrit dans les modules clients (`app`, `inv`, `session`,
`serveur`, `phares`, `hameaux`, `nef`, `tests.rs`, `bench.rs`, `tests/*.rs`) : les
réexports suffisent et sont vérifiés par le test d'identité de types
`types_neutres_et_chemins_reexportes` et par la compilation de tous les tests.

## 5. Imports de `reseau.rs` avant / après (hors module de tests)

Avant (l. 10-14 + chemins internes) :

```text
use crate::entree_simulation::EntreeSimulation;
use crate::game::Meta;
use crate::stats::StatsReseau;
use crate::survie::Open;
use crate::upnp::ResultatOuvrir;
crate::items::assainir_pile        (l. 156, 168)
crate::survie::COOK                (l. 175)
crate::upnp::ouvrir, fermer        (l. 397, 429)
```

Après :

```text
use crate::entree_simulation::EntreeSimulation;
use crate::etat_partie::{Meta, Open, COOK};
use crate::stats::StatsReseau;
use crate::upnp::ResultatOuvrir;
crate::items::assainir_pile        (l. 147, 159)
crate::upnp::ouvrir, fermer        (l. 388, 420)
```

| Dépendance directe de `reseau.rs` | Avant | Après |
|---|---:|---:|
| vers `game` | 1 import (`Meta`) | **0** |
| vers `survie` | 1 import (`Open`) + 1 chemin (`COOK`) | **0** |
| vers `etat_partie` | 0 | 1 import (`Meta`, `Open`, `COOK`) + 1 réexport (`RoleJeu`) |
| vers `entree_simulation` | 1 | 1 |
| vers `stats` | 1 | 1 |
| vers `upnp` | 1 import + 2 chemins | 1 import + 2 chemins |
| vers `items` | 2 chemins (`assainir_pile`) | 2 chemins (`assainir_pile`) |
| vers `fanal_protocol` | réexports + `trame`/`extraire_trame` | inchangé |

`MessageHote`, le transport TCP/UDP, la validation, les conversions et la compatibilité
du protocole restent dans `reseau.rs`. `Meta` n'entre pas dans `fanal-protocol`.

## 6. Cycles après E2

- **Supprimé** : `game ↔ reseau` (le cycle n'existe plus : `reseau` ne cite plus aucun
  symbole de `game` ni de `survie` ; l'arête `game → reseau` subsiste pour les types
  réseau et les conversions). L'arête `reseau → survie` disparaît aussi.
- **Restants (inchangés)** : `game ↔ survie` (19 fichiers avec `impl Game`, dont
  `survie`), `game ↔ joueur` (`joueur.rs` importe encore `crate::game::{Game, Meta}`
  même si `Meta` est désormais réexporté), `game ↔ carnet`, `game ↔ nef ↔ carnet/reseau`,
  `game ↔ mobs`, `game ↔ barque`, `game ↔ leviathan`, `game ↔ meteo`,
  `game ↔ celeste/phares/optique/chant/equerre/truelle`, `game ↔ gobe/hameaux/retour/album`,
  `game → render`, `mobs → audio::Mood`. `impl Game` reste dans 19 fichiers.
- Graphe simplifié (modules touchés) :

```mermaid
flowchart LR
  G[game] --> R[reseau]
  G --> S[survie]
  S --> G
  G --> E[etat_partie]
  S --> E
  R --> E
  J[joueur] --> G
  E --> P[fanal-protocol]
  E --> ENV[env]
  R --> ES[entree_simulation]
  R --> ST[stats]
  R --> UP[upnp]
  R --> IT[items]
```

## 7. Tests ajoutés (12, tous verts)

| Test | Fichier | Comportement protégé |
|---|---|---|
| `meta_par_defaut_json_et_cles` | `src/etat_partie.rs` | 52 clés de `Meta`, valeurs par défaut (`Monde`, seed 1, hp/food 20, `pvp = true`, version du paquet), JSON relu à l'identique |
| `meta_json_ancien_et_aller_retour_complet` | `src/etat_partie.rs` | ancien JSON minimal (`pvp` absent → `false`, `lit`/`fresh` → `true`, autres champs au défaut) ; aller-retour complet (sac, équipement, coffre, fourneau, bête, néf, lanterne, objets au sol, `vu`) ; `Drop.v` jamais écrit/relu |
| `types_neutres_et_chemins_reexportes` | `src/etat_partie.rs` | identité de types entre `etat_partie` et `game`/`survie`/`reseau`/`celeste`, `COOK = 6.0`, valeurs de `OptionsMonde`, `RoleJeu`, `Open` |
| `inventaire_ajout_fusion_limite_retrait_et_tri` | `src/items.rs` | ajout, fusion jusqu'à 64, reste renvoyé (38), inventaire plein, `room`, retrait partiel/excessif, non-fusion des outils, `sort` (BATON puis BAIES 64 + 6) |
| `artisanat_consomme_les_ingredients_et_refuse_sinon` | `src/items.rs` | recette du bâton : 4 bâtons contre 2 planches réparties sur 2 piles ; ingrédient sans rapport conservé ; `can_craft` faux avant/après |
| `raycast_touche_un_bloc_et_respecte_la_portee` | `src/player.rs` | impact sur `ROCHE` à 1,5 bloc, normale (0,0,1), point local (0,5;0,5;1,0), portée trop courte, vide, rayon opposé |
| `aabb_contact_decalage_et_elargissement` | `src/player.rs` | demi-largeur 0,3 / hauteur 1,8, contact strict sans chevauchement, `grow`, `shift`, pieds posés sur un bloc |
| `pose_casse_et_bornes_de_placement_en_survie` | `src/game.rs` | pose valide au-dessus d'un bloc (consomme 1, `Sfx::Place`), case occupée refusée, case du joueur refusée, objet ≥ 256 refusé, casse avec pioche (bloc retiré, 1 moellon, `Sfx::Break`), casse d'une case vide sans butin, créatif sans consommation ni butin |
| `survie_degats_armure_soin_mort_et_entree_neutre` | `src/game.rs` | 12 entrées neutres sans changement (hp, faim, position, sac, drops) ; dégâts 20 → 15 ; invulnérabilité brève ; manteau cuivre 32 % (15 → 8,2) ; créatif immune ; soin +1 après 3,5 s (9,2) ; mort (hp 0, `deaths = 1`, message, sac et équipement au sol, plus de dégâts) ; `respawn` (20/20, position de départ, compteur conservé) |
| `creature_proche_simulee_et_retiree_apres_mort` | `src/game.rs` | tourteau proche sur la plateforme : conservé, position finie, santé inchangée, âge > 1 s ; morte (`dead > 0,75 s`) retirée |
| `creation_determinee_avec_graine_fixe` | `src/mobs.rs` | `Mob::new` déterministe : cap `seed × TAU`, `walk = seed × 9`, santé `body().2`, même graine → même cap, graine différente → cap différent |
| `bienvenue_json_caracterise_sans_changer_le_format` | `src/reseau.rs` | `MessageHote::Bienvenue` : ordre/format `{"t":"Bienvenue","id":2,"meta":{…52 clés…},"modifs":[…],"temps":12.5,"proto":2}`, relecture et resérialisation identiques |

Aucun test existant supprimé ni affaibli.

## 8. Validation et mesures

### 8.1 Validation (exécutée, tous codes 0 après correction)

- `cargo fmt --all -- --check` ; `cargo check --workspace --locked --all-targets`
  (std et `--features robot`) ; `cargo clippy --workspace --locked --all-targets -- -D warnings`
  (std, `robot`, et `-p fanal-launcher`) ; `cargo build --workspace --release --locked`
  et `cargo build --release --locked --features robot`.
- `cargo test --workspace --locked` : **200 actifs, 0 échec, 5 ignorés** — lib `fanal` 88
  (76 + 12), `fanal-world` 13, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1
  (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23,
  `fanal-protocol` 53, `bench_monde` 0 (+1 ignoré), binaires 0.
- `cargo test -p fanal-world --locked` (13), `cargo test -p fanal-protocol --locked`
  (53), tests ciblés : `protocole` 6, `serveur_dedie` 4, `monde_p31c4` 11,
  `sauvegarde_p31c3` 1 + 2 ignorés, `sauvegarde_p31c4` 1 + 2 ignorés, launcher 23.
- Références C3/C4 (`reference_p31c3_relire`, `reference_p31c4_relire`, `--ignored`,
  `FANAL_P31C3_REF`/`FANAL_P31C4_REF` sur copies isolées) : codes 0 ; originaux intacts
  (SHA-256 identiques avant/après). Copies : `monde.json` identique octet pour octet,
  `monde.json.bak` ajouté par la resauvegarde, `regions/r.0.0.fnl` (C4) réécrit avec les
  **mêmes colonnes dans l'autre ordre** (2 colonnes ; contenu `(x,z) → octets` identique
  après décodage `FANALRG1`, ordre non garanti par le format et par le test) ; autres
  fichiers de région identiques octet pour octet. Aucune incompatibilité de contenu.
- `serveur_dedie` : serveur sans fenêtre/Renderer/audio à l'exécution (compteurs 0),
  création, deux vrais clients headless en boucle locale, entrées/instantanés,
  déconnexion, sauvegarde, rechargement ; il reste compilé et lié à `wgpu`/`winit`/`cpal`
  (non résolu avant P3.1-F).

### 8.2 Benchmarks avant / après (exécuté, headless, non FPS)

Protocole : release, mêmes graines et options ; « avant » = mesures P3.1-E1 finales
(3 exécutions), « après » = 3 exécutions E2 ; agrégation = **médiane des 3 exécutions**
de chaque statistique. Aucun gain ni régression attribuable démontré (code de production
inchangé en logique, VM bruitée).

**`bench_monde`** (médianes) :

| Mesure | Avant | Après |
|---|---:|---:|
| Génération P50 / P95 / P99 (µs) | 2 942,82 / 6 670,36 / 12 170,66 | 3 302,53 / 8 679,13 / 11 905,53 |
| Maillage P50 / P95 / P99 (µs) | 1 081,24 / 1 288,96 / 1 396,66 | 1 117,07 / 1 442,87 / 1 583,70 |
| `get` P50 / P95 (µs) | 8,03 / 8,18 | 8,21 / 8,60 |
| `set` P50 (µs) | 0,11 | 0,11 |
| Sauvegarde P50 (ms) | 4,85 | 3,36 |
| Rechargement P50 (ms) | 157,45 | 130,07 |
| Chargement rayon 2 (ms) | 115,89 | 90,43 |
| RSS (Mio) | 31,50 | 33,10 |
| Compteurs maillage (970/485/0/2 240/3 328/1 240) | identiques | identiques |

**Serveur dédié** (`p31c3`, rayon 4, 10 s, 0 invité, `--sans-upnp`, 3 créations + 3 rechargements,
médianes) :

| Mesure | Création avant | Création après | Rechargement avant | Rechargement après |
|---|---:|---:|---:|---:|
| Chargement (ms) | 179 | 181 | 192 | 201 |
| Démarrage complet (ms) | 187 | 185 | 193 | 202 |
| Ticks / TPS / rattrapages | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 |
| Tick moyen / P50 / P95 / P99 / max (µs) | 43,1 / 32 / 85 / 175 / 2 359 | 53,1 / 38 / 82 / 385 / 2 794 | 44,4 / 34 / 79 / 169 / 2 347 | 61,6 / 40 / 85 / 196 / 3 707 |
| Sauvegarde et arrêt (ms) | 64,8 | 62,5 | 63,0 | 62,8 |
| Sauvegarde seule, moyenne (ms) | 4,6 | 2,3 | 2,8 | 2,6 |
| CPU processus (s) | 1,48 | 1,41 | 1,39 | 1,43 |
| RSS max (Mio) | 68,5 | 68,6 | 68,4 | 68,6 |
| Instantanés (nombre, moy µs, max µs) | 299, 9,1, 103 | 299, 8,8, 60 | 299, 7,4, 27 | 299, 9,8, 203 |

Compteurs graphiques/audio/fenêtre : 0/0/0 ; 137 colonnes chargées, 0 maillée,
registre 0 octet, 0 message réseau dans les 12 runs retenus. Un premier lot de
rechargements E2 a été **écarté** : `--rayon 4` avait été omis (577 colonnes chargées,
288,3 Mio RSS, CPU 6,18 s, ticks 81 µs) ; relancé avec `--rayon 4`, il donne 137 colonnes
et ~68,6 Mio.

**`fanal --bench`** (release `robot`, 1 exécution avant / 1 après) : tailles identiques
(instantané représentatif 4 joueurs 31 356 o, joueur seul 1 100 o ; banc F : 90 instantanés,
2 822 040 o UDP, 2 822 866 o TCP+UDP, 91 messages, 826 o TCP, 0 repli ; `monde.json`
3 099 o). Banc E 1 joueur : P50 0,005 → 0,006 ms, P99 0,036 → 0,039 ms, max 2,549 →
1,986 ms ; 4 joueurs : P50 0,008 → 0,009 ms. Banc F : sérialisation hôte moyenne
127,0 → 83,0 µs, désérialisation invitée 238,5 → 191,4 µs. Banc sauvegarde : `monde.json`
3 099 o, moyennes 2,74 → 2,78 ms (0 colonne), 4,11 → 5,29 ms (1), 6,50 → 7,01 ms (9),
12,63 → 14,61 ms (25). Écarts non attribués (bruit).

Valeurs aberrantes E2 : génération max 22 624,18 µs (run 2) contre 11 233–11 906 µs
(runs 1 et 3) ; maillage max 3 984,11 µs (run 1) contre 1 257–1 584 µs ; tick serveur
max 8 972 µs sur un run de rechargement (processus/machine partagés). Aucune sauvegarde
> 100 ms (`bench_monde` max 9,17 ms ; serveur max 2,8 ms ; « sauvegarde et arrêt »
62,3–63,0 ms).

### 8.3 Tailles des binaires et dépendances

| Binaire | P3.1-E1 | E2 | Écart |
|---|---:|---:|---:|
| `fanal` std | 14 398 776 o | 14 399 192 o | +416 o |
| `fanal-server` std | 3 268 552 o | 3 271 280 o | +2 728 o |
| `fanal` robot | 15 151 240 o | 15 147 392 o | −3 848 o |
| `fanal-server` robot | 3 301 696 o | 3 294 592 o | −7 104 o |

`Cargo.toml`, `Cargo.lock`, `crates/fanal-world` et `crates/fanal-protocol` ne sont pas
modifiés par E2 : 0 dépendance Cargo ajoutée, aucune nouvelle crate.

## 9. Risques, dettes et limites

- **Dette `Bienvenue`** : `MessageHote` reste dans `reseau.rs` et transporte
  `Box<Meta>` ; le découplage complet demande de déplacer `MessageHote` et les
  conversions vers une future bibliothèque serveur (P3.1-E4/F), sans toucher au JSON.
- **Dépendances restantes de `reseau.rs`** : `entree_simulation`, `items::assainir_pile`
  (règle de validation), `stats::StatsReseau`, `upnp`. `game.rs` importe toujours
  `reseau.rs` (12 symboles) ; le cycle est cassé, mais l'adaptation réseau reste dans
  `Game` (`etat_reseau`, `appliquer_etat`, `update_hote`, `update_invite`).
- **`game ↔ joueur`** : non supprimé ; `joueur.rs` importe encore `Meta` via
  `crate::game`. Un test d'identité vérifie que le type est le même.
- **Couverture partielle** : la faim n'est testée que sur l'absence de variation en
  entrée neutre (pas la décroissance sur 115 s) ; la mort par faim, noyade, encre,
  chute et magma ne sont pas couvertes ; l'IA des créatures n'est testée que sur un
  cas déterministe ; `sweep`/`obstacles` dépendent de `World` (couverts indirectement
  par la plateforme et `raycast` testé directement) ; les É/S de sauvegarde restent
  couvertes par les tests d'intégration C3/C4.
- **Compatibilité** : seules les références P3.1-C3 et P3.1-C4 sont testées ; aucune
  compatibilité universelle n'est affirmée.
- **Validation impossible ici** : rendu graphique, Windows, réseau multi-machines/UPnP
  réel, CI GitHub Actions réelle. Les bancs sont headless (pas des mesures FPS).

## 10. Prochain lot recommandé : P3.1-E3

Sortir les effets et la géométrie de la simulation : déplacer `camera`, `frame`,
`*_geo`, `mesh` (nef), `part_geo`, `select_geo`, `drop_geo`, `hand` vers un adaptateur
client ; remplacer `audio::Mood` par un type neutre ; convertir `sfx`/`toast`/particules
en événements neutres. Critères : aucun module de simulation n'importe `render`,
`audio` ou `ui` ; instantanés, sauvegardes et tests inchangés.
