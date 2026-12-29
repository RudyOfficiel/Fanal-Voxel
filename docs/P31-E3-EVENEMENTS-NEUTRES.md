# P3.1-E3-B — Événements neutres de la simulation

Date : 29 décembre 2026. Branche `freebuff/0ceeca78f8d957b64a5c1200`, HEAD
`182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5` (aucun commit, aucun push). Ce lot introduit
le plus petit ensemble utile d'événements neutres et type la file de sons déjà
présente. Il ne crée ni `fanal-core`, ni `fanal-render`, ni `fanal-client`, et ne
change ni le protocole (version 2) ni les sauvegardes.

## 1. Décision d'architecture

Avant E3, la simulation possédait déjà une file de sons neutre :
`Game.sfx: Vec<(Sfx, Option<DVec3>, f32)>`, remplie par `Game::sound` (plafond 64),
deux pushes directs (`survie.rs` pour `Sfx::Pop`, `optique.rs` pour `Sfx::Phase`), et
alimentée côté invité depuis `EtatReseau.sons`. Elle était consommée par
`App::sounds` (`std::mem::take`, conversion en position relative à la tête, puis
`Audio::play`). `Sfx` vit déjà dans `fanal-protocol` (P3.1-C3), sans dépendance audio.

Choix : **réutiliser cette file** et la typer avec un événement neutre, plutôt que créer
une seconde file parallèle ou un bus générique. Un seul producteur central reste
`Game::sound` (dans `survie.rs`) ; les deux pushes directs et l'application réseau
construisent le même type. L'adaptateur client reste `App::sounds`.

```
simulation (Game, survie, optique, invité)
        │  EvenementSimulation::Son(EvenementSon { son: Sfx, position, volume })
        ▼
Game.evenements : Vec<EvenementSimulation>   (plafond 64 pour sound()/invité)
        │                                  │
        │ hôte : etat_reseau()             │ client : App::sounds (std::mem::take)
        ▼                                  ▼
EtatReseau.sons  (tuple JSON inchangé)   audio.play(son, rel, volume, 0.5*cave)
        │
        ▼ invité : appliquer_etat() (filtre volumes non finis, borne 0..=2)
Game.evenements (invité) → App::sounds
```

## 2. Types neutres créés

Fichier `src/evenements_simulation.rs` (déclaré par `pub mod evenements_simulation;`
dans `src/lib.rs`). Imports : `fanal_protocol::Sfx` et `glam::DVec3` uniquement.
Aucun import de `wgpu`, `winit`, `cpal`, `render`, `audio`, `ui`, `app`, `game`,
`survie`, ni de fenêtre/GPU/périphérique audio.

```rust
pub struct EvenementSon {
    pub son: Sfx,
    pub position: Option<DVec3>, // None = au centre de l'écoute
    pub volume: f32,
}

pub enum EvenementSimulation {
    Son(EvenementSon),
}

impl EvenementSimulation {
    pub fn son(son: Sfx, position: Option<DVec3>, volume: f32) -> Self;
    pub fn comme_son(&self) -> Option<&EvenementSon>;
}
```

- Dérivés : `Clone, Copy, Debug, PartialEq` (données compactes sans allocation).
- Pas de `Serialize`/`Deserialize` : la conversion vers `EtatReseau.sons` reste
  explicite dans `game.rs` ; le format réseau n'est pas couplé au type interne.
- `comme_son` retourne `Option` pour laisser place à de futures variantes sans casser
  les adaptateurs ; aujourd'hui une seule variante existe.

## 3. Types réutilisés

- `Sfx` et `Snd` (`fanal-protocol`) : identifiants sonores existants, inchangés.
- `glam::DVec3` : position neutre déjà utilisée dans la file.
- `EtatReseau.sons: Vec<(Sfx, Option<[f64; 3]>, f32)>` : format réseau inchangé.
- La file `Vec`, le plafond 64, `std::mem::take` et l'adaptateur `App::sounds`.
- `EvenementSon::volume` conserve les valeurs historiques (0,5 / 0,7 / 0,8 / 0,35…),
  sans nouveau bornage à l'émission.

## 4. Types volontairement non créés

- **Notification** (`toast`) : la file `Game.toast: Vec<(String, f32)>` et
  `Game::say`/`say_duree` existent déjà et ne sont pas modifiées ; une variante
  `Notification` viendra quand le chemin sera réellement migré (pas de type inutilisé).
- **Particule** : `Particle` est déjà une donnée neutre dans `game.rs` ; la convertir
  en événement toucherait le RNG partagé et `part_geo` (voir
  `docs/P31-E3-AUDIT-SIMULATION-CLIENT.md` §4).
- **Ambiance (`Mood`)** : reste dans `audio.rs` ; sa neutralisation est proposée pour
  E3-C.
- **Système générique** (bus, ECS, files multiples, sérialisation d'événements).
- **Message réseau ou sauvegarde** contenant `EvenementSimulation`.

## 5. Chemin de gameplay sélectionné

**Pose et casse de bloc** (`Game::place`, `Game::break_block`), déjà couvertes par le
test de caractérisation E2 `game::tests::pose_casse_et_bornes_de_placement_en_survie`.
C'est le chemin le plus simple : deux événements, un seul appel `sound()` chacun, aucune
dépendance à l'interface, au réseau ou au disque.

### Comportement avant modification (relevé par lecture et test E2)

- `Game.sound(s, at, vol)` poussait `(s, at, vol)` dans `Game.sfx` si `len < 64`.
- `place` : refus précoce (`placement` renvoie `None`, ou bloc actionnable sans clic
  neuf) → aucune mutation, aucun son. Succès : `geste_neuf`, `geste_note`, `put`,
  porte double éventuelle, puis `sound(Sfx::Place(def(st).snd), Some(q + 0.5), 0.7)`,
  `spend()`, `refleter_pose`. En créatif, `spend` ne consomme pas mais le son est émis.
- `break_block(p, s)` : `chips(p, s, 22, None)`, `put` (eau pour algue/corail, 0 sinon),
  `sound(Sfx::Break(def(s).snd), Some(p + 0.5), 0.8)`, puis effets (foyer, porte,
  support, butin, usure, feuilles). Un bloc absent émet quand même `Break` (comportement
  existant, non changé).
- `App::sounds` : `std::mem::take(&mut g.sfx)`, ignore tous les sons si un menu est
  affiché (la file est quand même vidée), sinon calcule la position relative à l'œil
  avec l'orientation `yaw` et appelle `audio.play(f, rel, v, 0.5 * mood.cave)`.

### Comportement après modification

- Identique, à ceci près que l'élément de file est
  `EvenementSimulation::Son(EvenementSon { son, position, volume })`.
- `Game::sound` (dans `survie.rs`) pousse ce type avec le même plafond 64.
- `place` et `break_block` n'ont pas été réécrits : ils appellent toujours `sound(…)`
  avec les mêmes arguments et le même ordre d'opérations. Leur signature et leur
  logique de gameplay sont inchangées.
- `App::sounds` consomme la file, applique le même test `menu`, la même formule de
  position relative et les mêmes arguments à `audio.play`. Aucun autre adaptateur
  n'est ajouté ; aucun son n'est joué deux fois.
- Les autres émetteurs (105 appels `.sound`, 17 modules) passent par le même type sans
  modification de leur code ; les deux pushes directs (`survie.rs:211` `Pop`,
  `optique.rs:229` `Phase`) construisent le type directement et gardent leur
  comportement d'origine (pas de contrôle de plafond, comme avant).

## 6. Adaptateur client

`App::sounds` (`src/app.rs`, ~l. 550-581) est le seul adaptateur de sons :

```rust
for ev in std::mem::take(&mut g.evenements) {
    let Some(son) = ev.comme_son() else { continue };
    if menu { continue; }
    let rel = son.position.map(|p| { /* rotation par yaw, comme avant */ });
    self.audio.play(son.son, rel, son.volume, 0.5 * self.mood.cave);
}
```

Aucun changement de `audio.rs`, de la banque sonore, du mélangeur ou de `Mood`.
L'adaptateur n'est pas testable sans carte son/fenêtre ici ; il est vérifié par
compilation, clippy et revue de code (formule recopiée à l'identique).

## 7. Comportement serveur

- `fanal-server` n'appelle jamais `App::sounds` : la file `evenements` s'accumule
  comme l'ancienne file `sfx`, avec le même plafond de 64 dans `sound()` et
  l'application d'instantané. Au-delà, `sound()` ignore les nouveaux sons ; les deux
  pushes directs n'ont pas de plafond (comportement inchangé).
- Aucune initialisation de rendu, d'audio ou de fenêtre n'est ajoutée. Le serveur ne
  consomme pas les événements ; ce n'est pas une fuite mémoire non bornée (Vec plafonnée
  pour `sound()`/invité, éléments `Copy`).
- Bilan des 6 exécutions headless : compteurs Renderer/audio/fenêtre à 0/0/0.
- `fanal-server` reste compilé et lié à `wgpu`, `winit` et `cpal` (paquet `fanal`).

## 8. Comportement invité

- L'hôte construit `EtatReseau.sons` par `filter_map` sur `evenements` ; chaque élément
  redevient le tuple exact `(son, position.map(to_array), volume)`. Le JSON et la
  taille de l'instantané ne changent pas.
- L'invité, dans `appliquer_etat`, garde exactement le même filtre : ajout si
  `evenements.len() < 64 && v.is_finite()`, avec `v.clamp(0.0, 2.0)`, dans l'ordre reçu.
- Les invités ne reçoivent pas les événements produits localement par leur propre
  client (ils ne simulent pas le monde) ; ils reçoivent ceux de l'hôte par
  l'instantané, comme avant.
- Test ajouté : `invite_recoit_les_sons_en_evenements_neutres_bornes` (volume `NaN`
  ignoré, `5.0` borné à `2.0`, position et ordre conservés, file vidée par `take`).

## 9. Gestion des événements, allocations, duplication, perte

- **File** : `pub evenements: Vec<EvenementSimulation>` dans `Game`, vidée par
  `std::mem::take` côté client (comportement préexistant de `sfx`). `take` laisse un
  `Vec` vide sans capacité : la première poussée de l'image suivante réalloue si un son
  est produit. C'est la même allocation qu'avant (aucune régression introduite) ; une
  optimisation future (`drain(..)`) n'a pas été faite dans ce lot.
- **Taille** : chaque événement est `Copy` (pas de `String`, `Box` ni `Vec`) ; la
  variante sonore contient un `Sfx`, un `Option<DVec3>` et un `f32`. Aucune allocation
  par événement en dehors de la croissance de la file.
- **Duplication** : un seul appel `sound()` par action ; test de pose valide et de
  casse valide qui vérifie `len() == 1` et l'identifiant exact. Les refus n'émettent rien.
- **Perte** : le plafond 64 et le filtre `menu` (vidage sans lecture) sont ceux
  d'avant. Le passage par `filter_map` sur l'instantané ne perd aucun élément tant que
  la seule variante est `Son` ; toute future variante devra être traitée explicitement
  (le `filter_map` l'ignorerait côté réseau, ce qui est documenté comme point d'attention).
- **Ordre** : conservé (Vec, push en queue, `take` en tête, test dédié).

## 10. Fichiers touchés par E3

- Créés : `src/evenements_simulation.rs`, `docs/P31-E3-REFERENCE.md`,
  `docs/P31-E3-AUDIT-SIMULATION-CLIENT.md`, `docs/P31-E3-EVENEMENTS-NEUTRES.md`,
  `docs/P31-PLAN-CHECKPOINT-GIT.md`.
- Modifiés : `src/game.rs` (champ, `etat_reseau`, `appliquer_etat`, tests),
  `src/survie.rs` (`sound`, push `Pop`), `src/optique.rs` (push `Phase`),
  `src/app.rs` (adaptateur `sounds`), `src/tests.rs` (scénarios robot adaptés au type),
  `src/lib.rs` (module + doc), `docs/ARCHITECTURE.md`,
  `docs/PREPARATION-FANAL-CORE.md`.
- Non modifiés : `Cargo.toml`, `Cargo.lock`, `crates/fanal-world`,
  `crates/fanal-protocol`, `src/reseau.rs`, `src/audio.rs`, `src/render.rs`.

## 11. Tests ajoutés (5) et conservés

| Test | Fichier | Ce qu'il protège |
|---|---|---|
| `evenements_simulation::tests::evenement_son_conserve_identifiant_position_et_volume` | `src/evenements_simulation.rs` | construction, identifiant `Sfx`, position `Some`/`None`, volume, égalité |
| `evenements_simulation::tests::file_evenements_conserve_ordre_et_se_vide_au_take` | `src/evenements_simulation.rs` | ordre de 3 événements, paramètres, vidage par `std::mem::take` |
| `game::tests::pose_et_casse_emettent_un_evenement_son_neutre_unique` | `src/game.rs` | refus sans événement, pose valide = 1 `Place` (position, 0,7), refus joueur = 0, casse = 1 `Break` (position, 0,8), créatif = son sans consommation |
| `game::tests::file_evenements_plafonnee_a_64_et_videe_par_le_client` | `src/game.rs` | 70 appels → 64, paramètres conservés, `take` vide la file, nouvelle poussée acceptée |
| `game::tests::invite_recoit_les_sons_en_evenements_neutres_bornes` | `src/game.rs` | instantané invité : `NaN` ignoré, volume borné à 2, position/ordre, vidage |

- Tests existants : 200 actifs avant E3, **205 actifs après** (93 lib + 11 monde_p31c4
  + 6 protocole + 1 c3 + 1 c4 + 4 serveur_dedie + 23 launcher + 53 fanal-protocol
  + 13 fanal-world), 0 échec, 5 ignorés (inchangés). Aucun test supprimé ni affaibli ;
  les tests E2 qui lisaient `.sfx` ont été adaptés à `.evenements` (mêmes assertions).
- Échecs en cours de développement et corrections :
  1. conflit de noms Rust entre le constructeur `EvenementSimulation::son(...)` et
     l'accesseur `son(&self)` (E0592) → accesseur renommé `comme_son` ;
  2. test de pose : le premier refus utilisait la roche sur une face qui plaçait en
     réalité au-dessus du bloc → refus par objet non plaçable (`BAIES`), puis roche ;
  3. clippy `field_reassign_with_default` dans le test invité → initialisation par
     littéral `EtatReseau { sons: …, ..Default::default() }`.
- Validation finale : tous codes 0 (voir §12).

## 12. Validation finale (exécutée)

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | — |
| `cargo check --workspace --locked --all-targets` | 0 | 0 avertissement |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | 0 avertissement |
| `cargo clippy --workspace --locked --all-targets -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --workspace --locked --all-targets --features robot -- -D warnings` | 0 | 0 avertissement |
| `cargo clippy --locked -p fanal-launcher --all-targets -- -D warnings` | 0 | 0 avertissement |
| `cargo test --workspace --locked` | 0 | 205 actifs, 0 échec, 5 ignorés |
| `cargo test -p fanal-world --locked` | 0 | 13 |
| `cargo test -p fanal-protocol --locked` | 0 | 53 |
| `cargo test -p fanal-launcher --locked` | 0 | 23 |
| `cargo test --locked --test protocole` | 0 | 6 |
| `cargo test --locked --test serveur_dedie` | 0 | 4 |
| `cargo test --locked --test monde_p31c4` | 0 | 11 |
| `cargo test --locked --test sauvegarde_p31c3` | 0 | 1 + 2 ignorés |
| `cargo test --locked --test sauvegarde_p31c4` | 0 | 1 + 2 ignorés |
| `cargo build --workspace --release --locked` | 0 | — |
| `cargo build --release --locked --features robot` | 0 | — |
| `FANAL_P31C3_REF=… reference_p31c3_relire -- --ignored` | 0 | copie relue |
| `FANAL_P31C4_REF=… reference_p31c4_relire -- --ignored` | 0 | copie relue |
| `sha256sum` des originaux C3/C4 (avant/après) | 0 (`diff` vide) | originaux inchangés |
| `diff -r` copies / originaux C3 et C4 | 1 (attendu) | voir §15 |
| `bench_monde` release ×3 (`--ignored`) | 0 | 3 runs |
| Serveur : 3 créations + 3 rechargements (rayon 4, 10 s, 0 invité) | 0 | 6 runs |
| `fanal --bench` (robot) | 0 | mesures sans GPU |

Durée du script de validation final : 86 s. Détail par cible non exhaustif
(identique à E2) ; versions : `rustc/cargo 1.101.0`.

## 13. Benchmarks avant/après (headless, pas des FPS)

Conditions : même VM Linux, release, 3 exécutions avant (P3.1-E2 final) et 3 après
(P3.1-E3), médianes des 3 exécutions. **Ce lot n'est pas une optimisation : aucun gain
n'est revendiqué.** Les écarts sont du bruit de VM partagée.

**`bench_monde`** (mêmes paramètres fixes du test) :

| Mesure | Avant (E2) | Après (E3) |
|---|---:|---:|
| Génération P50 / P95 / P99 (µs) | 3 302,53 / 8 679,13 / 11 905,53 | 2 833,19 / 7 846,53 / 16 840,12 |
| Maillage P50 / P95 / P99 (µs) | 1 117,07 / 1 442,87 / 1 583,70 | 1 097,58 / 1 578,81 / 1 712,83 |
| `get` P50 / P95 (µs) | 8,21 / 8,60 | 5,52 / 5,59 |
| `set` P50 / P95 (µs) | 0,11 / 0,15 | 0,09 / 0,13 |
| Chargement rayon 2 (ms) | 90,43 | 112,51 |
| Sauvegarde P50 (ms) | 3,36 | 3,85 |
| Rechargement P50 (ms) | 130,07 | 143,26 |
| RSS (Mio) | 33,10 | 29,90 |

Compteurs de maillage identiques : 970 quads / 485 coupés / 0 phase / 2 240 détail /
3 328 fluff / 1 240 eau.

**Serveur** (`p31c3`, rayon 4, 10 s, 0 invité, `--sans-upnp`, 3 créations + 3
rechargements, médianes) :

| Mesure | Création avant | Création après | Rechargement avant | Rechargement après |
|---|---:|---:|---:|---:|
| Chargement (ms) | 181 | 195 | 201 | 177 |
| Démarrage (ms) | 185 | 200 | 202 | 177 |
| Ticks / TPS / rattrapages | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 | 1 199 / 119,9 / 0 |
| Tick moy / P50 / P95 / P99 / max (µs) | 53,1 / 38 / 82 / 385 / 2 794 | 46,8 / 23 / 62 / 116 / 2 119 | 61,6 / 40 / 85 / 196 / 3 707 | 46,3 / 36 / 80 / 118 / 2 057 |
| Instantanés (nb, moy µs, max µs) | 299 / 8,8 / 60 | 299 / 9,6 / 386 | 299 / 9,8 / 203 | 299 / 9,3 / 61 |
| Sauvegarde et arrêt (ms) | 62,5 | 63,0 | 62,8 | 62,9 |
| Sauvegarde seule moy (ms) | 2,3 | 2,8 | 2,6 | 2,8 |
| CPU (s) | 1,41 | 1,53 | 1,43 | 1,36 |
| RSS max (Mio) | 68,6 | 67,9 | 68,6 | 67,3 |
| Colonnes / maillées / registre | 137 / 0 / 0 o | 137 / 0 / 0 o | 137 / 0 / 0 o | 137 / 0 / 0 o |
| Dépendances graphiques initialisées | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 | 0 / 0 / 0 |

**`fanal --bench`** (robot, 1 exécution) : tailles inchangées — instantané 4 joueurs
31 356 o, joueur seul 1 100 o, `monde.json` 3 099 o, banc F 2 822 040 o UDP /
2 822 866 o TCP+UDP, 91 messages, 826 o TCP, 0 repli, 90 instantanés acceptés.
Banc E : 1 joueur moy/P50/P95/P99/max 0,006/0,006/0,012/0,019/0,048 ms (avant
0,009/0,006/0,015/0,039/1,986) ; 4 joueurs 0,009/0,009/0,016/0,028/0,050 ms (avant
0,012/0,009/0,018/0,029/1,577). Sérialisation hôte 83,6/234,0 µs (avant 83,0/240,5) ;
désérialisation invitée 185,2/369,9 µs (avant 191,4/266,3). Sauvegarde `monde.json`
moyenne 2,01 / 2,93 / 5,56 / 12,96 ms pour 0/1/9/25 colonnes (avant 2,78 / 5,29 /
7,01 / 14,61). Aucune sauvegarde > 100 ms dans `fanal --bench` ; voir aberrants §14.

- Si une file d'événements est ajoutée : elle est ici **réutilisée**, pas nouvelle.
  Aucun compteur d'événements produits/consommés n'est instrumenté dans le jeu (coût
  disproportionné) ; les tests vérifient 1 événement par action réussie, 0 par refus,
  ordre et plafond. Aucune croissance mémoire non bornée (file plafonnée à 64 pour
  `sound()`/invité, éléments `Copy`).

## 14. Valeurs aberrantes et incidents

- `bench_monde` run 1 : sauvegarde max **404,60 ms** (moyenne 139,97 ms) contre 3,59–7,82 ms
  de P50 ; run 3 : génération max 29 025,52 µs et maillage max 4 418,41 µs ; run 2 :
  génération P99 16 840,12 µs. Ces pics ne sont pas attribués au lot (aucun code de
  génération/maillage/sauvegarde modifié).
- Serveur création run 3 : **1 196 ticks**, 2 rattrapages, tick max 11 266 µs et
  instantané max 940 µs (VM partagée) ; les médianes restent à 1 199 ticks et 0
  rattrapage. Aucun run E3 n'a été écarté ; tous les runs sont comptés.
- E2 avait aussi des pics (génération max 22 624 µs, tick max 8 972 µs à E2/E1).

## 15. Compatibilité des sauvegardes et du protocole

- **Sauvegardes** : `Meta` et `World`/`Store` non modifiés ; format `monde.json` et
  `.fnl` inchangé. Tests `monde_p31c4` (11), `sauvegarde_p31c3` (1 + 2 ignorés),
  `sauvegarde_p31c4` (1 + 2 ignorés) verts.
- Références C3/C4 : originaux intacts (SHA-256 avant = après) ; copies
  `/tmp/p31e3-c3-copie` et `/tmp/p31e3-c4-copie` relues et resauvegardées code 0.
  - C3 : `monde.json` et `regions/r.0.0.fnl` identiques ; `monde.json.bak` ajouté.
  - C4 : `monde.json`, `r.0.-1.fnl`, `r.-1.0.fnl` identiques ; `monde.json.bak` ajouté ;
    `regions/r.0.0.fnl` diffère en octets **mais** est identique à la copie produite
    par E2 (même ordre de colonnes non garanti par le format), et le test de relecture
    compare le contenu décodé (succès). Ce n'est pas une différence de contenu.
  - Limite : seules ces deux références sont disponibles ; aucune compatibilité
    universelle n'est affirmée.
- **Protocole** : `VERSION_PROTOCOLE = 2` inchangé, `crates/fanal-protocol` non
  modifié, `MessageHote`/`MessageInvite` non modifiés. `EtatReseau.sons` garde son
  type JSON exact (testé côté protocole et via `instantane_synchronise_tout_le_monde`
  adapté au type interne). Tests `protocole` 6 et `fanal-protocol` 53 verts. Test
  serveur dédié (4) vert : création, deux invités headless, sauvegarde/rechargement,
  échec de sauvegarde.

## 16. Tests graphiques, Windows, dépendances

- Tests graphiques : **impossibles** (VM sans `DISPLAY`, `WAYLAND_DISPLAY`,
  `/dev/dri`, Xvfb, Vulkan). Aucun rendu vu, aucun son entendu ; `App::sounds` n'est
  validé que par compilation/clippy et revue de code.
- Windows : **impossible** (VM Linux). Checklist Windows courte :
  1. `cargo run --release --locked --features robot` ou le binaire livré ; créer un monde.
  2. Se déplacer, casser un bloc : un seul son de casse, aucun doublon.
  3. Poser un bloc depuis la barre d'objets : un seul son de pose, objet consommé en
     survie, non consommé en créatif ; pose refusée silencieuse.
  4. Ouvrir l'inventaire, fabriquer, poser un coffre, déposer/reprendre (son `Pop` au
     ramassage).
  5. Écouter les autres sons (pas, créatures, néf, carillon, tonnerre) et vérifier
     l'ambiance (`Mood`).
  6. Sauvegarder, quitter, recharger : blocs, sac, coffre, fourneau intacts.
  7. Héberger, rejoindre avec un second client : les sons de l'hôte arrivent chez
     l'invité (pose/casse), sans double lecture ; couper le son côté client ne bloque
     pas la partie.
  8. Vérifier qu'aucun son n'est joué dans les menus (comportement existant), et que
     les toasts/particules n'ont pas changé.
- Dépendances Cargo : `crates/fanal-world` et `crates/fanal-protocol` non modifiés ;
  `Cargo.toml`/`Cargo.lock` non modifiés par E3 (mtime antérieur au lot) ; 0 dépendance
  ajoutée. `cargo tree --locked --prefix none` (lignes uniques triées) après =
  `fanal` 177, `fanal-world` 27, `fanal-protocol` 14, `fanal-launcher` 164 : identique
  à l'avant. `fanal-server` reste une cible du paquet `fanal` : `wgpu 24.0.5`,
  `winit 0.30.13`, `cpal 0.15.3` restent liés (non résolu par ce lot).
  `evenements_simulation.rs` n'importe que `fanal_protocol::Sfx` et `glam::DVec3`.
- Tailles des binaires release :

| Binaire | E2 | E3 | Écart |
|---|---:|---:|---:|
| `fanal` std | 14 399 192 o | 14 399 664 o | +472 o |
| `fanal-server` std | 3 271 280 o | 3 271 640 o | +360 o |
| `fanal` robot | 15 147 392 o | 15 146 928 o | −464 o |
| `fanal-server` robot | 3 294 592 o | 3 295 024 o | +432 o |

## 17. Limites et prochaines étapes

- Les événements couvrent uniquement les **sons**. Les toasts, particules, effets
  réseau et géométrie restent dans leur forme actuelle.
- `Game::frame` et `nef_geo` gardent des dépendances `Renderer` ; `meteo` importe
  encore `render::Sky` (réexport de `env::Sky`) ; `mood()` retourne `audio::Mood`.
- Les cycles `game ↔ …` listés dans l'audit ne sont pas supprimés ; seul le typage de
  la file de sons et le module neutre sont ajoutés.
- Prochain lot recommandé : **P3.1-E3-C** — neutraliser `Mood` (type neutre consommé
  par `App`/`audio`), remplacer `render::Sky` par `env::Sky` dans `meteo`, et extraire
  les méthodes de géométrie pures (`part_geo`, `mob_geo`, `meteo_geo`, `celeste_geo`,
  `phare_geo`, etc.) vers un adaptateur client sans toucher au gameplay.
