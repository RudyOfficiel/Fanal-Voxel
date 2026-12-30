# P3.1-F2 — Extension contrôlée de `fanal-core`

Lot P3.1-F2, 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`. Checkpoint F1 local
`61a9f370eadf39d725b4adce290713da52424116` (aucun push). Aucun `git reset`,
aucun `git clean`, aucune suppression massive. F2 reste non commité dans le
répertoire de travail.

## 1. Contexte

Le lot P3.1-F1 a créé `crates/fanal-core` avec quatre modules neutres
(`entree_simulation`, `ambiance_simulation`, `evenements_simulation`,
`geometrie_types`) et conservé les anciens chemins par des modules de
compatibilité dans `fanal`. `fanal-core` ne dépend que de `bytemuck`, `glam` et
`fanal-protocol` ; `fanal-server` reste une cible du paquet `fanal` et compile
et lie toujours `wgpu`, `winit` et `cpal`.

F1 était annoncé terminé mais non commité. F2 commence par stabiliser et
committer localement ce checkpoint, puis étudie une extension limitée à des
candidats démontrés neutres : `StatsSim`, `Sky`/`env` et le sous-ensemble non
sérialisé de `etat_partie`. Aucun changement de protocole, de sauvegarde, de
gameplay, de contrôle ni de shader n'est autorisé.

## 2. Objectifs

1. Vérifier l'état Git réel et créer le checkpoint local F1 après validation.
2. Auditer `src/etat_partie.rs`, `src/env.rs` et `src/stats.rs` avant tout
   déplacement, avec les consommateurs et dépendances indirectes.
3. Ajouter ou identifier des tests de caractérisation et les exécuter avant
   extraction.
4. Déplacer uniquement les éléments dont l'indépendance est démontrée :
   `StatsSim`, `Sky`/`env`, puis un petit sous-ensemble neutre de `etat_partie`.
5. Conserver les anciens chemins par réexports explicites et vérifier
   l'identité de type.
6. Garder `Meta`, `Beast`, `Drop` dans `fanal` tant que leur découplage
   (sérialisation, version de paquet, `rustc_hash`) n'est pas traité.
7. Vérifier les dépendances Cargo, l'absence de cycle nouveau, le protocole V2,
   les sauvegardes C3/C4, le serveur release headless et le graphe avant/après.

## 3. Checkpoint F1

### 3.1 État Git initial

- HEAD initial : `c230945052658163f6c280a1685946d9b1ea8378` (checkpoint E4).
- Branche : `freebuff/0ceeca78f8d957b64a5c1200`.
- 8 fichiers suivis modifiés F1 et 7 fichiers non suivis (6 fichiers sous
  `crates/fanal-core/` et `docs/P31-F1-FANAL-CORE.md`), index vide.
- `git diff --check` : code 0. Aucun fichier sensible, monde, journal, capture
  ou artefact de compilation dans les fichiers F1.

### 3.2 Validations avant commit F1

Toutes exécutées avant le commit, codes de sortie à 0 :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | formatage conforme |
| `cargo check --workspace --locked --all-targets` | 0 | compile |
| `cargo test --workspace --locked` | 0 | 232 tests actifs, 0 échec, 5 ignorés |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | aucun avertissement |
| `cargo build --workspace --release --locked` | 0 | binaires release produits |
| `cargo test -p fanal-core --locked` | 0 | 12 tests passés |
| `cargo tree -p fanal-core --locked` | 0 | aucune dépendance interdite |

Répartition des 232 tests actifs : `fanal` lib 108, `fanal-core` 12,
`monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 (+2 ignorés),
`sauvegarde_p31c4` 1 (+2 ignorés), `serveur_dedie` 4, `fanal-launcher` 23,
`fanal-protocol` 53, `fanal-world` 13, `bench_monde` 0 (+1 ignoré).

### 3.3 Commit local F1

Index inspecté explicitement : 15 fichiers (8 modifiés, 7 ajoutés),
1 056 insertions, 599 suppressions, aucun fichier suspect, `git diff --cached
--check` code 0. Commit créé sans `git add -A` :

```text
Crée fanal-core et extrait les premiers modules neutres (P3.1-F1)

SHA complet : 61a9f370eadf39d725b4adce290713da52424116
```

Après le commit : `git show --stat` confirme les 15 fichiers attendus ;
`git status --short --branch` ne montre aucun fichier modifié ni non suivi et
l'index est vide. Aucun push n'a été effectué.

## 4. Audit des candidats F2

### 4.1 Méthode

Lecture intégrale de `src/etat_partie.rs`, `src/env.rs` et `src/stats.rs` avant
modification, recherche des consommateurs dans tout le workspace, lecture des
consommateurs principaux (`game`, `render`, `meteo`, `meteo_geo`, `mobs`,
`survie`, `reseau`, `inv`, `phares`, `celeste`, `app`, `serveur`, `session`,
`bench`, tests d'intégration) et vérification de l'arbre Cargo. Les blocs
`#[cfg(test)]` sont exclus du graphe de production. Aucun candidat n'a été
déplacé sur la seule base de son nom ou de son apparence conceptuelle.

### 4.2 Classification par nature

| Élément | Nature principale | Ne dépend pas de |
|---|---|---|
| `StatsSim`, `ResumeSim` | État de mesure et calculs de statistiques de boucle ; aucune sérialisation | `Game`, rendu, audio, réseau, serveur, GPU, `fanal` |
| `Sky` | Type de données pur (couleurs, astres, lumière) utilisé par la présentation et la météo ; pas de type GPU | renderer, `wgpu`, `winit`, `cpal`, `Frame`, `Camera` |
| `DAY`, `tod`, `day`, `moon`, `sky`, `ink` | Calcul déterministe pur (cycle jour/nuit, marée d'encre) | renderer, audio, réseau, `Game`, `World` |
| `OptionsMonde` | Configuration pure, non sérialisée directement | `Game`, `serde`, rendu |
| `Open` | État local de panneau, données pures (`glam::IVec3`) | `Game`, réseau, `serde` |
| `RoleJeu` | Configuration/état de rôle de partie, énumération pure | `serde`, réseau, `Game` |
| `Celeste` | Alias de données pures, sérialisé indirectement dans `Meta` | logique de rendu, `Game` |
| `COOK` | Constante de règle gameplay/validation partagée | `Game`, `serde`, rendu |
| `Meta` | État sérialisé de sauvegarde + adaptateur de format/version | — (c'est le point de couplage) |
| `Beast` | Données sérialisées incluses dans `Meta.mobs` | `Game` directement, rendu |
| `Drop` | Données sérialisées incluses dans `Meta.drops`, avec `glam::Vec3` et `Stack` | `Game` directement, rendu |
| `StatsReseau`, `ResumeReseau` | Adaptateur de mesure réseau (compteurs atomiques) | `Game`, rendu, mais lié au rôle réseau/serveur |

### 4.3 Tableau des dépendances

| Élément | Dépendances | Consommateurs | Sérialisation | Cycle | Destination possible | Risque |
|---|---|---|---|---|---|---|
| `StatsSim` | `std` seul : `std::time::Instant`, `Vec`, primitives ; constantes et aides privées `Duree`, `Echantillons`, `en_us`, `CAP_ECHANTILLONS`, `MIN_POURCENTILES` | `game` (`Game.stats`, `enregistrer_pas/tick/etat/sauvegarde`, tests), `session` (réinitialisation/résumé), `serveur` (bilan), `bench` (bancs, feature `robot`), tests de `game`/`session`/`serveur` | Aucune (pas de `serde`) | Aucun : aucun import vers un module `fanal` ; type contenu par `Game`, sans retour | `fanal-core::stats_simulation` (retenu) | Faible : type de mesure sans effet gameplay ; API et comportement identiques ; `Instant` non sérialisé |
| `ResumeSim` | Primitives et `Option<u32>` ; aucune dépendance | Retour de `StatsSim::resume()` utilisé par `game`, `session`, `serveur`, `bench`, tests | Aucune | Aucun | `fanal-core::stats_simulation` (retenu avec `StatsSim`) | Faible |
| `Sky` | `glam::Vec3` (déjà dépendance de `fanal-core`), `f32`, `Clone, Copy` | `meteo` (`Sky`, `Meteo::apply(&self, &mut Sky)`, `env::sky`), `render` (`Frame.sky: Sky`, `pub use crate::env::Sky`), `game`/`meteo_geo`/`mobs`/`optique` via `env::sky(...)` | Aucune (pas de `serde`) | Aucun dans `env` ; `render` réexporte sans modifier `env` | `fanal-core::env` (retenu) | Faible à moyen : données de couleur/lumière à connotation présentation, mais aucun type GPU ; formules verrouillées par tests |
| `DAY`, `tod`, `day`, `moon`, `sky`, `ink` | `glam::Vec3`, `std::f32::consts::TAU`, constantes ; `key` privé ; `lerp`/`smooth` privés copiés de `fanal-world::noise` | `app`, `carte`, `celeste`, `carnet`, `game`, `hameaux`, `leviathan`, `meteo`, `meteo_geo`, `mobs`, `optique`, `phares`, `survie`, `tests`, `tools`, `etat_partie` (`env::DAY` via `Meta::default`), `render` (`Sky`) ; `moon` est utilisé par `sky`/`ink` et testé depuis la compatibilité | Aucune | Aucun | `fanal-core::env` (retenu avec `Sky`) | Faible ; `key` reste privé ; `lerp`/`smooth` dupliqués (aide à surveiller) |
| `OptionsMonde` | Aucune dépendance Cargo (booléens, `u8`) | `game` (`Game::create_opts`, `Game::create`, réexport `game::OptionsMonde`), `app` (`options_monde`), `tests` (scénario d'options) | Aucune (recopié champ par champ dans `Meta` par le jeu) | Aucun | `fanal-core::etat_partie` (retenu) | Faible : configuration pure ; anciens chemins `etat_partie::{OptionsMonde}` et `game::OptionsMonde` conservés |
| `Open` | `glam::IVec3` | `survie` (réexport, ouverture), `inv` (`show`, zones), `joueur` (champ `open`), `app`, `tools`, `game`, `hameaux`, `phares`, `reseau` (`panneau_depuis_open`, `panneau_vers_open`), `tests`, `tests/protocole.rs` | Aucune (pas de `serde` ; converti vers `PanneauReseau`) | Aucun | `fanal-core::etat_partie` (retenu) | Faible à moyen : état de jeu local, mais données pures ; identité et conversions réseau vérifiées |
| `RoleJeu` | Aucune dépendance (énumération à 3 variantes) | `reseau` (réexport), `game` (champ `role`, branches hôte/invité/solo), `session`, `app`, `serveur`, `nef_geo`, `tests`, `bench`, `tests/protocole.rs` | Aucune (rôle local ; le protocole porte `proto`, pas `RoleJeu`) | Aucun | `fanal-core::etat_partie` (retenu) | Faible |
| `Celeste` | Aucune dépendance : alias `([f64; 3], f64, f32)` | `celeste` (réexport, `age`, `flamme`, `place`), `etat_partie` (`Meta.celestes`) | Indirecte via `Meta.celestes` (tableau JSON de tuples ; pas d'attribut `serde` propre) | Aucun | `fanal-core::etat_partie` (retenu) | Faible : alias sans logique ; format JSON inchangé, testé par `Meta` |
| `COOK` | Aucune dépendance (`f32 = 6.0`) | `survie` (réexport, cuisson), `inv` (progression), `reseau` (validation `f.cook.clamp(0.0, COOK)`), `game` (test), `etat_partie` (tests) | Aucune | Aucun | `fanal-core::etat_partie` (retenu) | Faible : borne partagée règles/validation, valeur inchangée |
| `Meta` | `serde` (`Serialize`, `Deserialize`), `fanal_protocol::{Furnace, NefS, Stack}`, `glam::Vec3` via `Drop`, `rustc_hash::FxHashSet`, `crate::env::DAY`, `Drop`, `Beast`, `Celeste`, `env!("CARGO_PKG_VERSION")` | `game` (`Game.meta`, chargement/sauvegarde/liste des mondes), `serveur`, `reseau` (`MessageHote::Bienvenue { meta: Box<Meta> }`), `session`, `app`, `joueur`, `tools`, `bench`, `carnet`, `phares`, `mobs`, `mobs_geo`, `nef_geo`, `meteo_geo`, `input`, `tests` et tests d'intégration (`protocole`, `sauvegarde_p31c3`, `sauvegarde_p31c4`, `serveur_dedie`) | Oui : JSON `monde.json`, 52 clés, `#[serde(default)]` sur le conteneur et plusieurs champs ; `pvp` a un défaut de champ `false` en lecture alors que `Meta::default().pvp == true` ; `Drop.v` est `#[serde(skip)]` | Aucun cycle propre, mais fortement couplé à `game`/`reseau`/sauvegarde | Laissé dans `fanal::etat_partie` ; cible future après découplage | Élevé : format de sauvegarde, version par défaut, réseau `Bienvenue`, 52 clés et défauts subtils |
| `Beast` | `serde` uniquement (`k`, `var`, `p`, `hp`, `tame`, `seed`) | `game` (chargement/sauvegarde de `Meta.mobs`, réexport `game::Beast`), `etat_partie` (`Meta.mobs`), `tests` | Oui, dans `Meta.mobs` | Aucun propre | Pourrait suivre `Meta` en F3 avec `serde` ; laissé dans `fanal` maintenant | Faible en soi, mais nécessite `serde` et n'a pas d'intérêt isolé de `Meta` |
| `Drop` | `serde`, `#[serde(skip)]`, `glam::Vec3`, `fanal_protocol::Stack` | `survie` (création et réexport), `game` (`Game.drops`, `Meta.drops`), `bench` (feature `robot`), `etat_partie` (`Meta.drops`), `tests` | Oui, dans `Meta.drops` ; `v` n'est ni écrit ni relu (`Vec3::ZERO` après lecture) | Aucun propre | Pourrait suivre `Meta` en F3 ; laissé dans `fanal` maintenant | Moyen : `serde(skip)` et type `Vec3` ; test JSON exact conservé dans `fanal` |
| `StatsReseau`, `ResumeReseau`, `InstantaneIgnore` | `std::sync::atomic`, `AtomicU64` ; `InstantaneIgnore` vient de `fanal-protocol` | `reseau` (`Hote.stats`, `Invite.stats`, tests), `serveur`/`bench` (bilans via `.stats.resume()`), tests `protocole` | Aucune | Aucun propre | Laissés dans `fanal::stats` | Faible ; `StatsReseau` est une mesure réseau, pas de la simulation pure ; `stats.rs` reste un vrai module non vide |

### 4.4 Dépendances indirectes et points de vigilance

- **`StatsSim`** : `Game` contient `stats: StatsSim` et appelle ses méthodes, mais
  `StatsSim` ne cite aucun type de `Game` en code. Les commentaires de
  documentation mentionnent `Game::update`, `Game::etat_reseau` et `Game::save`
  comme sites d'appel ; aucune dépendance compilée n'en résulte. Aucun `Frame`,
  `Renderer`, `Camera`, `wgpu`, `winit`, `cpal`, `World`, `Column`, `mobs`,
  `nef`, `joueur`, `player`, `items`, `survie`, `meteo`, `save`, `fanal-world`
  ou `fanal-protocol` dans le code déplacé.
- **`Sky` et `env`** : avant F2, `src/env.rs` importait `crate::noise::{lerp,
  smooth}` (réexport de `fanal-world::noise`). Ce n'était pas un module
  `src/*.rs` du graphe, et `fanal-core` ne doit pas dépendre de `fanal-world`.
  Les deux fonctions (4 et 5 lignes) ont donc été copiées à l'identique comme
  aides privées dans `fanal-core::env`, avec un commentaire de provenance. Le
  seul type externe est `glam::Vec3`, déjà présent dans `fanal-core`. Les
  couleurs et la lumière de `Sky` sont consommées par `render` (`Frame.sky`),
  mais aucun adaptateur GPU n'entre dans `fanal-core` ; `render::Sky` reste un
  réexport de compatibilité dans `fanal`.
- **`Meta`** : le déplacement direct changerait `Meta::default().version` :
  `env!("CARGO_PKG_VERSION")` vaut `1.6.0` dans `fanal` et `0.1.0` dans
  `fanal-core`. Il faudrait aussi ajouter `serde` et `rustc-hash` comme
  dépendances directes de `fanal-core` (même si `serde` est déjà transitif via
  `fanal-protocol`) et vérifier `Drop.v`, `Beast`, `Furnace`, `NefS`, `Stack`,
  `FxHashSet` et les 52 clés JSON. Cette extraction n'est pas faite.
- **`Celeste`** : l'alias est utilisé dans `Meta.celestes` ; le déplacer ne
  change pas le JSON car le type et le chemin de sérialisation restent les
  mêmes, mais le test de `Meta` reste dans `fanal` pour continuer à verrouiller
  ce format.
- **`Open`, `RoleJeu`, `COOK`** : ce sont des types/constantes neutres, mais
  leurs conversions et usages restent dans `fanal` (`reseau::panneau_*`,
  `survie`, `game`, `inv`, `app`). Les réexports explicites conservent tous les
  chemins et l'identité de type.
- **`StatsReseau`** : n'a pas été déplacé avec `StatsSim` pour ne pas mélanger
  une mesure de transport réseau avec la mesure de boucle de simulation et pour
  laisser `src/stats.rs` porter encore du code réel.
- **Dépendances Cargo indirectes vérifiées** : `fanal-core` n'apporte toujours
  que `bytemuck` (macro dérivée), `glam` et `fanal-protocol` (`serde`,
  `serde_json` et leurs dépendances transitives). Aucun paquet graphique,
  fenêtre, audio, réseau ou `fanal` n'y figure.

## 5. Tests de caractérisation avant extraction

### 5.1 C1 — `StatsSim`

Le code réel ne contient pas de sérialisation. Les tests couvrent les méthodes
existantes : `Default`/`new` (état vide), `noter_tick` privé via les tests,
`enregistrer_pas`, `enregistrer_etat`, `enregistrer_sauvegarde`,
`enregistrer_tick`, `reinitialiser` et `resume` (TPS, pas/s, compteurs,
relevés). Avant extraction, un test `stats_sim_default_et_bornes` a été ajouté
pour verrouiller l'état par défaut, le cas d'un seul tick (TPS inconnu,
percentiles absents), deux ticks espacés d'une seconde (TPS = 1,0) et les
compteurs après relevés.

### 5.2 C2 — `Sky`

`Sky` n'a pas de `Default` ni de sérialisation ; sa construction passe par
`sky(time)`. Les tests existants `ciel_et_maree_deterministes` figent les
valeurs de minuit, midi, périodicité huit jours, marée d'encre et bornes du
cycle. Un test `ciel_bornes_constantes_et_traits` a été ajouté avant extraction
pour vérifier `DAY`, `tod` (dont retour à zéro au tour suivant), `day`, `moon`,
`Sky: Clone + Copy`, normalisation de `light`/`sun`, `night` dans `0..=1`,
`fog` fini, `clouds`, `moon_phase`, `spin`, et les bornes de `ink`. Aucune
formule n'a été modifiée.

### 5.3 C3 — `Meta` et état de partie

Les trois tests existants de `src/etat_partie.rs` ont été utilisés comme
caractérisation avant toute extraction :

- `meta_par_defaut_json_et_cles` : 52 clés exactes, valeurs par défaut
  (`Meta`, `pvp = true`, `paisible = false`, `time = DAY * 0.285`,
  `version = CARGO_PKG_VERSION` de `fanal`), aller-retour JSON.
- `meta_json_ancien_et_aller_retour_complet` : ancien JSON minimal
  (`name`, `seed`, `hp`, `food`, `pos`) ; tous les autres champs prennent les
  défauts du conteneur, notamment `pvp = false` (défaut de champ) alors que
  `Meta::default().pvp == true` ; `Drop.v` ignoré en lecture et jamais écrit
  (`#[serde(skip)]`) ; aller-retour complet avec `Stack`, `Furnace`, `Beast`,
  `NefS`, `Celeste`, `FxHashSet<(i16, i16)>`, `pvp` et vérification de sous-objets
  JSON exacts.
- `types_neutres_et_chemins_reexportes` : identité/conservation des chemins
  `game::{Meta, OptionsMonde, Beast}`, `survie::{Drop, Open, COOK}`,
  `reseau::RoleJeu`, `celeste::Celeste`, valeurs de `OptionsMonde`, `RoleJeu`,
  `Open`, `COOK == 6.0` et `game::avance_temps(true) == 1.4`.

Aucun test `Meta` n'a été modifié ou déplacé : ils restent dans `fanal` et
continuent de passer après extraction.

### 5.4 Résultats avant extraction

Exécutés sur le code F1 avant tout déplacement (seuls les deux nouveaux tests
de caractérisation avaient été ajoutés dans `src/stats.rs` et `src/env.rs`) :

| Commande ciblée | Code | Tests | Échecs | Ignorés |
|---|---:|---:|---:|---:|
| `cargo test --locked --lib stats::tests` | 0 | 5 passés | 0 | 0 |
| `cargo test --locked --lib env::tests` | 0 | 2 passés | 0 | 0 |
| `cargo test --locked --lib etat_partie::tests` | 0 | 3 passés | 0 | 0 |

## 6. Éléments déplacés

| Module `fanal-core` | Fichier | Contenu déplacé | Tests déplacés |
|---|---|---|---:|
| `stats_simulation` | `crates/fanal-core/src/stats_simulation.rs` (396 lignes) | `CAP_ECHANTILLONS = 4096`, `MIN_POURCENTILES = 100`, `Duree`, `Echantillons`, `en_us`, `StatsSim`, `ResumeSim` | 4 : `echantillons_percentiles_et_anneau`, `stats_sim_ticks_percentiles_et_tps`, `stats_sim_releves_et_reinitialisation`, `stats_sim_default_et_bornes` |
| `env` | `crates/fanal-core/src/env.rs` (236 lignes) | `DAY`, `Sky` (12 champs), `tod`, `day`, `moon`, `key` (privé), `sky`, `ink` ; aides privées `lerp`/`smooth` copiées à l'identique | 2 : `ciel_et_maree_deterministes`, `ciel_bornes_constantes_et_traits` |
| `etat_partie` | `crates/fanal-core/src/etat_partie.rs` (47 lignes) | `OptionsMonde`, `Celeste`, `COOK`, `Open`, `RoleJeu` ; aucune sérialisation, aucun `serde` | 0 (les tests de caractérisation de `Meta`/chemins restent dans `fanal`) |

Vérification d'équivalence par comparaison normalisée (espaces et retours à la
ligne) entre le code de production de `HEAD` et les modules déplacés :

- `StatsSim`/`ResumeSim` et constantes : identiques ;
- `env` (hors helpers) : identique ; `lerp` et `smooth` : identiques aux
  fonctions correspondantes de `crates/fanal-world/src/noise.rs` ;
- `OptionsMonde`, `Celeste`, `COOK`, `Open`, `RoleJeu` : identiques ;
- `Meta`, `Beast`, `Drop` : restés dans `src/etat_partie.rs`.

## 7. Éléments non déplacés et justifications

- **`Meta`** : reste dans `fanal::etat_partie`. Motifs : `serde`, `rustc_hash`,
  `fanal-protocol` (`Stack`, `Furnace`, `NefS`), `glam::Vec3` via `Drop`,
  `env!("CARGO_PKG_VERSION")` dépendant du paquet, format `monde.json` à
  52 clés, défauts subtils (`pvp`, `Drop.v`), utilisation réseau dans
  `MessageHote::Bienvenue`. Aucun changement de JSON, de défaut ou de
  compatibilité n'est fait.
- **`Beast` et `Drop`** : restent avec `Meta` pour ne pas ajouter `serde` par
  anticipation et pour garder ensemble le format sérialisé. `Drop` utilise déjà
  `glam::Vec3` et `fanal_protocol::Stack` ; son déplacement devra être
  accompagné de tests JSON exacts.
- **`StatsReseau`, `ResumeReseau`** : restent dans `fanal::stats` ; ce sont des
  compteurs de mesure réseau/transport, pas des types de simulation purs.
  `InstantaneIgnore` reste réexporté depuis `fanal-protocol`.
- **Aides `lerp`/`smooth` de `fanal-world::noise`** : ne sont pas importées par
  `fanal-core` (pas de dépendance `fanal-world`) ; deux copies privées
  identiques vivent dans `fanal-core::env`.
- **`Game`, `World`, `Column`, `Frame`, `Renderer`, `Camera`, `Joueur`,
  `Player`, `mobs`, `nef`, `meteo`, `survie`, `items`, `inv`, `reseau`,
  `serveur`, `app`, `audio`, `render`** : non déplacés ; seule la partie
  explicitement auditée ci-dessus a rejoint `fanal-core`.

## 8. Structure finale de `fanal-core`

```text
crates/fanal-core/
├── Cargo.toml                  (14 lignes, seule la description change)
└── src/
    ├── lib.rs                  (25 lignes, 7 modules publics)
    ├── ambiance_simulation.rs  (84 lignes, F1)
    ├── entree_simulation.rs    (291 lignes, F1)
    ├── env.rs                  (236 lignes, F2)
    ├── etat_partie.rs          (47 lignes, F2)
    ├── evenements_simulation.rs (97 lignes, F1)
    ├── geometrie_types.rs      (149 lignes, F1)
    └── stats_simulation.rs     (396 lignes, F2)
```

Modules publics déclarés dans `lib.rs` : `ambiance_simulation`,
`entree_simulation`, `env`, `etat_partie`, `evenements_simulation`,
`geometrie_types`, `stats_simulation`. La documentation de `lib.rs` rappelle
les dépendances autorisées et l'absence de dépendance vers `fanal`, le rendu,
la fenêtre, l'audio ou le réseau.

## 9. Dépendances Cargo

`crates/fanal-core/Cargo.toml` conserve exactement les mêmes dépendances :

```toml
[dependencies]
fanal-protocol = { path = "../fanal-protocol" }
bytemuck = { version = "1", features = ["derive"] }
glam = { version = "0.29", features = ["bytemuck"] }
```

`cargo tree -p fanal-core --locked` (code 0) contient uniquement : `fanal-core`,
`bytemuck` (`bytemuck_derive`, `proc-macro2`, `quote`, `syn`,
`unicode-ident`), `fanal-protocol` (`serde`, `serde_core`, `serde_derive`,
`serde_json`, `itoa`, `memchr`, `zmij`) et `glam`. Aucun `serde` direct ni
`rustc-hash` n'a été ajouté. `Cargo.lock` et `Cargo.toml` racine sont inchangés
depuis F1 ; seule la ligne `description` de `crates/fanal-core/Cargo.toml` a été
actualisée.

Vérifications inverses `cargo tree -p fanal-core --locked -i <dep>` : code 101
(« package ID specification did not match any packages ») pour `fanal`,
`fanal-world`, `wgpu`, `winit`, `cpal` et `fanal-launcher`. La recherche de
termes interdits dans le code de production de `fanal-core` ne trouve que des
commentaires de documentation (mentions de `fanal::env`, `fanal::etat_partie`
et des noms de caisses dans les commentaires d'ambiance) ; aucun import, type
ou appel vers ces éléments.

`fanal-server` reste lié aux caisses graphiques via le paquet `fanal` :
`cargo tree -p fanal --locked -i wgpu`, `-i winit` et `-i cpal` (codes 0)
montrent chacun `wgpu v24.0.5`, `winit v0.30.13` et `cpal v0.15.3` sous
`fanal v1.6.0`. Le serveur ne les initialise pas (compteurs à 0 dans son bilan)
mais les compile et les lie toujours.

## 10. Réexports de compatibilité

| Ancien chemin | Relais dans `fanal` | Cible `fanal-core` | Test d'identité |
|---|---|---|---|
| `fanal::stats::{StatsSim, ResumeSim}` | `src/stats.rs` : `pub use fanal_core::stats_simulation::{ResumeSim, StatsSim};` | `fanal_core::stats_simulation` | `stats::tests::stats_sim_compatibles_avec_fanal_core` |
| `fanal::env::{DAY, Sky, tod, day, moon, sky, ink}` | `src/env.rs` : `pub use fanal_core::env::{day, ink, moon, sky, tod, Sky, DAY};` | `fanal_core::env` | `env::tests::env_et_sky_compatibles_avec_fanal_core_et_render` |
| `fanal::render::Sky` | `src/render.rs` inchangé : `pub use crate::env::Sky;` | même `Sky` via `env` | même test (affectation à `crate::render::Sky`) |
| `fanal::etat_partie::{OptionsMonde, Open, RoleJeu, Celeste, COOK}` | `src/etat_partie.rs` : `pub use fanal_core::etat_partie::{Celeste, OptionsMonde, Open, RoleJeu, COOK};` | `fanal_core::etat_partie` | `etat_partie::tests::types_neutres_compatibles_avec_fanal_core` |
| `fanal::game::OptionsMonde` | `src/game.rs` inchangé : `pub use crate::etat_partie::{Beast, Meta, OptionsMonde};` | même type via `etat_partie` | même test + test existant `types_neutres_et_chemins_reexportes` |
| `fanal::survie::{Open, COOK}` | `src/survie.rs` inchangé : `pub use crate::etat_partie::{Drop, Open, COOK};` | mêmes types via `etat_partie` | même test |
| `fanal::reseau::RoleJeu` | `src/reseau.rs` inchangé : `pub use crate::etat_partie::RoleJeu;` | même type via `etat_partie` | même test + `tests/protocole.rs` |
| `fanal::celeste::Celeste` | `src/celeste.rs` inchangé : `pub use crate::etat_partie::Celeste;` | même alias via `etat_partie` | même test |

Aucun import global n'a été ajouté. Les modules de compatibilité
`src/stats.rs`, `src/env.rs` et `src/etat_partie.rs` ne sont pas vides : ils
contiennent du code réel ou des tests. `src/lib.rs` conserve toutes ses
déclarations `pub mod`.

## 11. Compatibilité réseau

- `VERSION_PROTOCOLE = 2` est inchangé.
- `git diff HEAD -- crates/fanal-protocol src/reseau.rs src/shaders
  tests/protocole.rs` est vide (0 ligne).
- Aucun message, champ sérialisé, conversion ou format de trame n'a été
  modifié. `Open` et `RoleJeu` sont les mêmes types qu'avant, réexportés ;
  `panneau_depuis_open`/`panneau_vers_open` et `MessageHote`/`MessageInvite`
  restent dans `fanal` et compilent sans changement.
- Tests : `tests/protocole.rs` 6 passés (0 échec) ; tests réseau unitaires de
  `src/reseau.rs` inclus dans les 107 tests de `fanal` lib ; `serveur_dedie`
  4 passés (dont création/rechargement, deux invités headless et déconnexion,
  sauvegarde en échec, copie antérieure avec inventaire d'invité).

## 12. Compatibilité des sauvegardes

`Meta`, `Beast`, `Drop` et leur sérialisation n'ont pas été modifiés. Les tests
`meta_par_defaut_json_et_cles`, `meta_json_ancien_et_aller_retour_complet` et
`types_neutres_et_chemins_reexportes` passent après extraction.

### Références C3/C4

Provenance exacte : les références `/tmp/p31f1-0cee/c3-ref` et
`/tmp/p31f1-0cee/c4-ref` ont été **recréées pendant le lot F1** (29 décembre
2026) à partir du code du checkpoint `c230945` archivé dans
`/tmp/p31f1-0cee/source-avant`. Ce ne sont **pas** des sauvegardes historiques
d'une version antérieure au dépôt ; elles servent de références reproductibles
du format C3/C4. Les originaux n'ont pas été modifiés pendant F2.

Copies F2 créées à partir de ces références :
`/tmp/p31f2-0cee/c3-copie` et `/tmp/p31f2-0cee/c4-copie`. Empreintes SHA-256
avant et après relecture :

| Fichier | Avant (copie et référence) | Après relecture sur copie | Référence après |
|---|---|---|---|
| C3 `monde.json` | `6f5a601dda8cf420b667dd252cc205f968d9a4ca01e8855c89c0fe8546010c21` | identique + `monde.json.bak` identique | identique |
| C3 `regions/r.0.0.fnl` | `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7` | identique | identique |
| C4 `monde.json` | `573a07f47dfb893a49405bf98aef5868b9fb9b28ec115519a725069100bf6fbc` | identique + `monde.json.bak` identique | identique |
| C4 `regions/r.-1.0.fnl` | `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c` | identique | identique |
| C4 `regions/r.0.-1.fnl` | `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925` | identique | identique |
| C4 `regions/r.0.0.fnl` | `d6ac33f11497effc24e077b37490ad9912ccbe375e02501d68aa6955670c55e7` | identique | identique |

Contenu décodé comparé entre références et copies : en-tête `FANALRG1`, C3
1 colonne (262 432 octets décodés), C4 1 + 1 + 2 colonnes (262 432, 327 968 et
524 864 octets décodés), identique pour chaque région ; `monde.json` 52 champs,
version `1.6.0`, identique.

Commandes de relecture (code 0 chacune, 1 test passé) :

```text
FANAL_P31C3_REF=/tmp/p31f2-0cee/c3-copie cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --exact
FANAL_P31C4_REF=/tmp/p31f2-0cee/c4-copie cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --exact
```

Le monde `f2` créé par le serveur headless pendant F2 est une sauvegarde
nouvellement générée, pas une référence historique.

## 13. Tests ajoutés, déplacés et total

### Avant / après F2

| Suite | Avant F2 (F1) | Après F2 |
|---|---:|---:|
| `fanal` lib | 108 | 107 |
| `fanal-core` lib | 12 | 18 |
| `monde_p31c4` | 11 | 11 |
| `protocole` | 6 | 6 |
| `sauvegarde_p31c3` | 1 (+2 ignorés) | 1 (+2 ignorés) |
| `sauvegarde_p31c4` | 1 (+2 ignorés) | 1 (+2 ignorés) |
| `serveur_dedie` | 4 | 4 |
| `fanal-launcher` | 23 | 23 |
| `fanal-protocol` | 53 | 53 |
| `fanal-world` | 13 | 13 |
| `bench_monde` | 0 (+1 ignoré) | 0 (+1 ignoré) |
| **Total actif / ignoré** | **232 / 5** | **237 / 5** |

Détail de l'évolution : +2 tests de caractérisation (`stats_sim_default_et_bornes`
et `ciel_bornes_constantes_et_traits`), +3 tests de compatibilité dans `fanal`
(`stats_sim_compatibles_avec_fanal_core`,
`env_et_sky_compatibles_avec_fanal_core_et_render`,
`types_neutres_compatibles_avec_fanal_core`), et 6 tests déplacés de `fanal`
vers `fanal-core` (4 `StatsSim`, 2 `env`). Net : `fanal` lib
`108 + 2 - 6 + 3 = 107`, `fanal-core` `12 + 6 = 18`, total `232 + 2 + 3 = 237`.
Aucun test de `Meta` n'est déplacé. Les doc-tests ne contiennent aucun test
(0 dans chaque crate).

## 14. Validation complète du workspace

Tous les codes proviennent de l'exécution finale après modifications F2
(`/tmp/p31f2-0cee/valid-f2.log`) :

| Commande exacte | Code | Résultat | Tests | Échecs | Ignorés |
|---|---:|---|---:|---:|---:|
| `cargo fmt --all -- --check` | 0 | formatage conforme | — | — | — |
| `cargo check --workspace --locked --all-targets` | 0 | compile | — | — | — |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | compile avec `robot` | — | — | — |
| `cargo test --workspace --locked` | 0 | tous passés | 237 | 0 | 5 |
| `cargo test --workspace --locked --features robot` | 0 | tous passés | 237 | 0 | 5 |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | aucun avertissement | — | — | — |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | aucun avertissement | — | — | — |
| `cargo build --workspace --locked` | 0 | binaires debug produits | — | — | — |
| `cargo build --workspace --release --locked` | 0 | binaires release produits | — | — | — |
| `cargo check -p fanal-core --locked` | 0 | compile seul | — | — | — |
| `cargo test -p fanal-core --locked` | 0 | tests unitaires seuls | 18 | 0 | 0 |
| `cargo clippy -p fanal-core --all-targets --locked -- -D warnings` | 0 | aucun avertissement | — | — | — |

Tests ciblés finaux (tous code 0) : `stats::tests` 2 passés (105 filtrés),
`env::tests` 1 passé (106 filtrés), `etat_partie::tests` 4 passés (103
filtrés), `protocole` 6 passés, `reference_p31c3_relire` 1 passé (2 filtrés),
`reference_p31c4_relire` 1 passé (2 filtrés).

## 15. Serveur headless release

Binaire testé : `target/release/fanal-server` construit par
`cargo build --workspace --release --locked`, sans `DISPLAY` ni
`WAYLAND_DISPLAY`, dossier temporaire `/tmp/p31f2-0cee/mondes-f2`, sans UPnP.

### Création

Commande : `FANAL_MONDES=/tmp/p31f2-0cee/mondes-f2 target/release/fanal-server
--monde f2 --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 45041`.

- Code de sortie : 0 ; durée murale mesurée : 2 387 ms.
- Chargement : 280 ms, 76 colonnes chargées initialement ; démarrage complet :
  289 ms.
- Boucle : 238 ticks en 2,00 s, 119,0 ticks/s, 1 rattrapage abandonné
  (1 tick sauté).
- Instantanés : 59 construits (moyenne 59,9 µs, max 2 959 µs).
- Sauvegarde et arrêt : 69,5 ms, 1 sauvegarde (moyenne 9,3 ms).
- Réseau : 0 joueur connecté, 0 message, 0 octet TCP/UDP.
- Monde : 137 colonnes chargées, 0 colonne maillée, registre 0 position
  modifiée.
- Compteurs : Renderer 0 instance / 0 moteur, audio 0 sortie, fenêtre
  0 boucle ; protocole 2 (4 joueurs max).
- Mémoire : RSS max rapportée par le serveur 66,9 Mio (initiale 24,3 Mio) ;
  échantillonnage `/proc/<pid>/status` max 68 540 Kio.
- Sauvegarde : « Monde sauvegardé : /tmp/p31f2-0cee/mondes-f2/f2 ».

### Rechargement

Commande : `FANAL_MONDES=/tmp/p31f2-0cee/mondes-f2 target/release/fanal-server
--monde f2 --duree 2 --sans-upnp --port 45042`.

- Code de sortie : 0 ; durée murale mesurée : 2 985 ms.
- Chargement : 778 ms, 73 colonnes chargées initialement ; démarrage complet :
  778 ms.
- Boucle : 236 ticks en 2,01 s, 117,6 ticks/s, 2 rattrapages abandonnés
  (2 ticks sautés).
- Instantanés : 59 construits (moyenne 34,1 µs, max 1 483 µs).
- Sauvegarde et arrêt : 103,0 ms, 1 sauvegarde (moyenne 42,4 ms).
- Réseau : 0 joueur connecté, 0 message, 0 octet TCP/UDP.
- Monde : 231 colonnes chargées, 0 colonne maillée, registre 0 position
  modifiée ; compteurs graphiques/audio/fenêtre à 0 ; protocole 2.
- Mémoire : RSS max rapportée par le serveur 101,2 Mio (initiale 24,4 Mio) ;
  échantillonnage `/proc/<pid>/status` max 103 616 Kio.
- Sauvegarde : dossier `f2` avec `monde.json` (6 318 octets, 52 champs,
  version `1.6.0`, graine `1102075109`, `pvp = true`), `monde.json.bak`
  (6 319 octets) ; aucune région `.fnl` car 0 bloc modifié.

Les tests d'intégration `serveur_dedie` (4, déjà inclus dans le workspace)
lancent le vrai binaire headless, dont un scénario à deux invités réseau
headless distincts et déconnexion de l'un. Ce ne sont pas deux clients
graphiques réels et cela ne démontre pas une capacité à 50–100 joueurs.

## 16. Graphe architectural avant/après

Méthode : `/tmp/p31f1-0cee/graphe_f2.py`, copie de `graphe.py` de F1 étendue
pour afficher aussi `GAME_IMPORTS`, `AUDIO_IMPORTS`, `CYCLES_2` et la liste des
arêtes ; les métriques comparées sont calculées par le même algorithme
(nœuds = `src/*.rs` et `crates/fanal-core/src/*.rs` ; arêtes = références
`crate::module` de production hors blocs `#[cfg(test)]`, déclarations
`mod`/`pub mod`, références `fanal_core::module` ; SCC par Tarjan). Mesure
« avant » sur le checkout F1 commité, mesure « après » sur le checkout F2.
Les réexports de `fanal-world` (dont `noise`) ne sont pas des nœuds `src/*.rs`
et n'étaient déjà pas comptés avant F2.

| Mesure | Avant F2 (F1) | Après F2 | Variation |
|---|---:|---:|---|
| Modules (nœuds) | 61 | 64 | +3 : `core::env`, `core::etat_partie`, `core::stats_simulation` |
| Arêtes | 359 | 365 | +3 déclarations `pub mod` dans `core::lib`, +3 réexports de compatibilité |
| SCC | 39 | 42 | +3 SCC terminales (les trois nouveaux modules) |
| Grande SCC | 22 | 22 | inchangée, mêmes 22 modules |
| SCC cycliques | 2 (22 et `tests`/`tools` = 2) | 2 (identiques) | 0 |
| Cycles à deux modules | 1 (`src::tests` + `src::tools`) | 1 (identique) | 0 |
| Imports directs de `render` | 8 (`app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`) | 8 (identiques) | 0 |
| Imports directs de `game` | 30 | 30 (mêmes modules) | 0 |
| Imports directs de `audio` | 3 (`app`, `serveur`, `tools`) | 3 (identiques) | 0 |
| Arêtes `fanal → fanal-core` | 4 | 7 | +3 réexports (`env`, `etat_partie`, `stats`) |
| Arêtes `fanal-core → fanal` | 0 | 0 | 0 |

Arêtes réellement ajoutées (différence exhaustive des listes triées) :

```text
core::lib -> core::env
core::lib -> core::etat_partie
core::lib -> core::stats_simulation
src::env -> core::env
src::etat_partie -> core::etat_partie
src::stats -> core::stats_simulation
```

Modules déplacés : `stats_simulation` (nouveau), `env` (nouveau),
`etat_partie` (sous-ensemble neutre seulement ; `Meta`, `Beast`, `Drop` restent
dans `src/etat_partie.rs`). Réexports ajoutés : ceux du tableau de la section
10. Aucune arête n'a été supprimée du graphe compté (l'ancien import
`src/env.rs -> crate::noise` ne visait pas un module `src/*.rs` et n'était pas
compté ; il est remplacé par deux aides privées dans `core::env`).

Aucun cycle supprimé par ce lot.

Cycles réellement créés : aucun. Les trois nouveaux modules de `fanal-core`
n'importent aucun autre module de `fanal-core` ni de `fanal` ; aucune arête ne
revient de `fanal-core` vers `fanal`.

## 17. Taille des binaires

Mesures `stat -c %s` (même profil release, même chaîne d'outils) :

| Binaire | Avant F2 (release F1) | Après F2 (release F2) | Écart |
|---|---:|---:|---:|
| `target/release/fanal` | 14 411 832 octets | 14 399 376 octets | −12 456 octets (−0,086 %) |
| `target/release/fanal-server` | 3 275 704 octets | 3 277 304 octets | +1 600 octets (+0,049 %) |

Ces écarts sont une simple observation de taille, pas une mesure de
performance. Les binaires debug F2 mesurent 216 032 504 octets (`fanal`) et
175 322 720 octets (`fanal-server`) ; aucune taille debug F1 n'a été relevée,
donc aucune comparaison debug n'est revendiquée.

## 18. Limites de vérification

- Vérifié par lecture : audit intégral des trois modules, consommateurs,
  réexports, absence de dépendance interdite dans `fanal-core`, absence de
  modification du protocole, des shaders, des layouts GPU et des sauvegardes.
- Vérifié par compilation : `fanal-core` seul, workspace avec et sans `robot`,
  exemples et tests compilés, Clippy sans avertissement.
- Vérifié par test automatique : 237 tests actifs (5 ignorés), 18 tests
  `fanal-core`, tests de compatibilité, protocole 6, sauvegardes C3/C4 1+1 et
  relectures sur copies, serveur dédié 4, tests unitaires réseau et session
  inclus dans `fanal` lib.
- Vérifié en exécution réelle : serveur release headless en création et
  rechargement (codes 0, compteurs graphiques à 0), copies C3/C4 relues par le
  code F2 et décodées.
- Non vérifié : rendu graphique réel et client graphique (`DISPLAY` et
  `WAYLAND_DISPLAY` absents, `/dev/dri` absent), audio réel (`/dev/snd` absent),
  Windows (environnement Linux uniquement), exécution réelle de GitHub Actions,
  réseau réel/Internet/UPnP, charge 50–100 joueurs, FPS et performances.
- Les références C3/C4 sont des références recréées en F1 à partir du
  checkpoint, pas des sauvegardes historiques externes.

## 19. Travaux futurs

1. **F3 — découpler `Meta` avant tout déplacement** : injecter la version du
   paquet (`fanal` fournit `1.6.0`) au lieu d'utiliser
   `env!("CARGO_PKG_VERSION")` dans le type déplacé ; isoler la sérialisation
   dans un adaptateur `fanal` ou justifier explicitement l'ajout direct de
   `serde` (et de `rustc-hash` pour `FxHashSet`) à `fanal-core` ; déplacer
   ensuite `Beast` et `Drop` avec des tests JSON exacts (52 clés, `pvp`,
   `Drop.v` ignoré, `Celeste` tuple, anciens JSON).
2. **Réseau** : garder `MessageHote`, `MessageInvite`, le transport et
   `StatsReseau` dans `fanal` tant que `fanal-render`/`fanal-client` ne sont
   pas séparés ; ne pas déplacer `Meta` dans `fanal-protocol` sans traiter sa
   dépendance à `Drop`/`Beast` et au format de sauvegarde.
3. **Rendu/client** : séparer `fanal-render` et `fanal-client` pour que
   `fanal-server` ne compile plus `wgpu`, `winit` et `cpal` ; `Sky` restant un
   type de `fanal-core::env`, `Frame` et `Renderer` gardent les adaptateurs.
4. **Simulation** : `Game`, `World`, `joueur`/`player`, `mobs`, `nef`,
   `survie`, `items` et les `*_geo` restent hors de `fanal-core` ; traiter
   d'abord les cycles de la grande SCC et les `impl Game` dispersés.
5. **Aides `lerp`/`smooth`** : si un module partagé de calculs purs est créé,
   remplacer les deux copies privées de `fanal-core::env` par cet original
   unique, sans introduire `fanal-world` dans `fanal-core`.

## 20. Risques identifiés

- **Duplication de deux aides** : `lerp` et `smooth` existent dans
  `fanal-world::noise` et en privé dans `fanal-core::env`. Un changement futur
  de l'une sans l'autre ferait diverger le rendu et la simulation ; les tests
  de valeurs figées limitent ce risque mais ne le suppriment pas.
- **Faux sentiment de découplage de `etat_partie`** : le module
  `fanal-core::etat_partie` ne contient pas `Meta` ; `fanal::etat_partie` reste
  nécessaire pour la sauvegarde et le réseau. Déplacer `Meta` en F3 sans
  traiter la version de paquet (`1.6.0` vs `0.1.0`) changerait silencieusement
  `Meta::default().version`.
- **Réexports en chaîne** : `game`, `survie`, `reseau` et `celeste` réexportent
  via `fanal::etat_partie`, qui réexporte `fanal-core` ; toute suppression
  prématurée d'un relais casserait les chemins publics. Les tests de
  compatibilité doivent rester.
- **Connotation présentation de `Sky`** : `Sky` porte des couleurs et de la
  lumière utilisées par `render` et `meteo` ; il n'y a aujourd'hui aucun type
  GPU dans `fanal-core`, mais un futur besoin de shaders ou de layouts devra
  rester dans `fanal-render`.
- **Serveur toujours lié au rendu** : `fanal-server` compile et lie encore
  `wgpu`, `winit` et `cpal` via `fanal` ; les compteurs à 0 ne prouvent pas une
  indépendance de compilation.
- **Tests non exécutés hors Linux** : aucune validation Windows, GPU réel,
  audio réel, CI distante ou charge multijoueur n'a été faite dans ce lot.
