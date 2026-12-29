# P3.1-E3-C2 — Neutralisation de `Mood`

Date : 29 décembre 2026. Dépôt `RudyOfficiel/Fanal-Voxel`, branche
`freebuff/0ceeca78f8d957b64a5c1200`, HEAD `182aa75a50d8586e134281c6ac0a4fe0cb3e1ea5`.
Aucun commit, push, reset, nettoyage, changement de branche ni crate créée.

## 1. Architecture réelle avant

- `Mood` est défini dans `src/audio.rs` (structure de 14 champs `f32`, dérivations
  `Clone, Copy, Default, Debug`, aucun `serde`).
- `src/mobs.rs` importe `crate::audio::Mood` dans `Game::mood(&self)` : la simulation
  dépend du module audio (et donc de `cpal` à la compilation du même module).
- `src/audio.rs` importe `use crate::mobs::*;` pour ses tables de sons : cycle
  `audio ↔ mobs`.
- `src/app.rs` stocke `mood: crate::audio::Mood` et lit `self.mood.cave` pour le
  paramètre `wet` de `audio.play`.
- `src/tools.rs` (robot) utilise `use crate::audio::*;` et construit quatre `Mood`
  littéraux pour `--sons`.

```mermaid
flowchart LR
  SIM[Simulation / mobs] <-->|"mobs → audio::Mood ; audio → mobs::*"| AUDIO[Audio]
  APP[App client] --> AUDIO
  AUDIO --> CPAL[cpal]
```

## 2. Audit de `Mood`

`Mood` ne contient que des `f32`. Il n'a ni méthode, ni constructeur dédié, ni
sérialisation, ni présence dans les sauvegardes ou le protocole. `Default` vaut
`0.0` pour les 14 champs. L'audit E3 indiquait « 15 champs » par erreur de comptage ;
le relevé réel de cette mission en compte **14**.

| Élément | Définition actuelle | Responsabilité | Destination proposée | Risque |
|---|---|---|---|---|
| `day` | `1.0 - env::sky(time).night` | jour/nuit (musique, oiseaux) | `Mood` neutre | faible : formule et temps inchangés |
| `wind` | altitude, vitesse du joueur, ouverture, lumière du ciel | vent | `Mood` neutre | faible |
| `forest` | biome (`Foret`/`Pinede` 1, `Prairie`/`Landes` 0,65, `Ocean` 0, autres 0,2) × ouvert × ciel | forêt, oiseaux | `Mood` neutre | faible |
| `water` | 40 échantillons d'`EAU` autour du joueur, `min(1, wet/16) × 0,8` | eau | `Mood` neutre | faible |
| `cave` | profondeur sous `surf.h` × (1 − ciel) | grotte, réverbération, morceaux | `Mood` neutre | faible |
| `ink` | `Meta::ink()` (marée d'encre, pluie, phares), ouverture, `warded` (× 0,15), hauteur | encre | `Mood` neutre | faible |
| `under` | `pl.eye_water as u8 as f32` | filtre sous l'eau | `Mood` neutre | faible |
| `volume` | 0 par défaut ; écrit par `App::sounds` depuis `set.volume` (× 0,6 en pause) | volume global | `Mood` neutre | faible |
| `music` | 0 par défaut ; `App::sounds` : `set.music × (chant.vif > 0 ? 0 : 1)` | musique | `Mood` neutre | faible |
| `menu` | 0 par défaut ; `App::sounds` : 1 dans les menus | ambiance de menu | `Mood` neutre | faible |
| `danger` | Léviathan → 1 ; créatif → 0 ; sinon `clamp((14 − distance)/9, 0, 1)` | tension | `Mood` neutre | faible |
| `engine` | `helm` et vitesse du néf : `0,3 + min(0,7, vitesse/21)` | moteur | `Mood` neutre | faible |
| `bright` | `sky_light(q) / 15` | pluie, oiseaux | `Mood` neutre | faible |
| `rain` | `sky.rain × open` | pluie | `Mood` neutre | faible |

Producteurs : `Game::mood(&self)` dans `src/mobs.rs` (seul calcul de gameplay) ;
`App::sounds` ajoute `volume`, `music` et le remplacement de menu ; `Audio::muet`/
`Mixer::new` partent de `Default` ; `src/tools.rs` construit des ambiances de test.
Consommateurs : `Mixer` (`m`, `to`, `Cmd::Mood`), `Audio::mood`, `render` (test),
`App.mood.cave` pour `wet = 0,5 × cave`, `tools.rs`. Aucun RNG n'est consommé :
`Game::mood` prend `&self`, et le test vérifie que `g.rng.0`, `g.time`, `pl.pos`,
`pl.vel`, `mobs.len()`, `evenements.len()` et le bloc interrogé sont inchangés.

## 3. Module neutre choisi

`src/ambiance_simulation.rs` (déclaré `pub mod ambiance_simulation;` dans `src/lib.rs`).
Il ne contient que la définition de `Mood` et ses tests ; **aucun import**, donc aucune
dépendance vers `audio`, `render`, `cpal`, `wgpu`, `winit`, l'interface ou `App`.
Justification : `Mood` n'est pas un événement (il reste hors d'`evenements_simulation`),
le nom français suit `etat_partie.rs`, `entree_simulation.rs`,
`evenements_simulation.rs`, et une crate entière serait disproportionnée pour un type
de 14 `f32`.

`src/audio.rs` conserve un **réexport temporaire documenté** :
`pub use crate::ambiance_simulation::Mood;` pour les chemins historiques
`crate::audio::Mood` (utilisés par `src/tools.rs` via `use crate::audio::*;`).
`src/mobs.rs` et `src/app.rs` importent directement
`crate::ambiance_simulation::Mood`. Les tests de caractérisation de `src/game.rs`
utilisent aussi le type neutre.

## 4. Adaptateur audio et comportement client

- `App::sounds` garde exactement les mêmes formules : position relative avec `yaw`,
  volume `son.volume`, `wet = 0,5 * self.mood.cave`, remplacement menu
  (`day: 0.7, wind: 0.10, menu: 1.0`), `volume` et `music`, puis `audio.mood(m)`.
- `Audio` et `Mixer` gardent tous leurs champs et calculs (`day`, `menu`, `cave`,
  `wind`, `water`, `rain`, `bright`, `forest`, `ink`, `danger`, `engine`, `music`,
  `under`, `volume`).
- Aucun test n'ouvre de périphérique audio (`Audio::muet` non utilisé dans les
  nouveaux tests ; le test de réexport ne fait que manipuler le type).
- Vérifié par compilation, tests unitaires et lecture de code ; **non vérifié à
  l'écoute réelle** (pas de périphérique audio dans la VM).

## 5. Dépendances avant / après

Recherche après modification : `crate::audio` apparaît encore dans `src/app.rs`
(adaptateur client), `src/serveur.rs` (compteur `sorties_ouvertes`), `src/tools.rs`
(rendu WAV de test), `src/audio.rs` ; **aucune occurrence dans `src/mobs.rs`,
`src/game.rs` (hors tests remplacés), `src/survie.rs`, `src/ambiance_simulation.rs`,
`src/evenements_simulation.rs`, `src/etat_partie.rs`, `src/entree_simulation.rs`,
`src/player.rs`, `src/joueur.rs`**. `mobs.rs` contient zéro import `audio`.

```mermaid
flowchart LR
  SIM[Simulation: game, mobs] --> MOOD[ambiance_simulation::Mood]
  APP[App client] --> MOOD
  APP --> AUDIO[audio::Audio]
  AUDIO --> MOOD
  AUDIO --> CPAL[cpal]
  AUDIO -->|"tables de sons (unidirectionnel)"| MOBS[mobs::*]
```

Le cycle `audio ↔ mobs` est supprimé. L'arête unidirectionnelle `audio → mobs`
(tables de sons) reste, hors périmètre de ce sous-lot. `serveur.rs` garde son import
de compteurs `audio`, sans initialisation.

## 6. Tests de caractérisation et valeurs

Test `game::tests::mood_caracterisation_conserve_les_valeurs` introduit **avant** le
déplacement, exécuté vert avant puis après sur les mêmes empreintes à 6 décimales.
Empreinte de base (jour, plateforme, sans créature, météo calme, `time = DAY/2`) :

```
day=1.000000 wind=0.502444 forest=0.650000 water=0.000000 cave=0.000000 ink=0.000000
under=0.000000 volume=0.000000 music=0.000000 menu=0.000000 danger=0.000000
engine=0.000000 bright=1.000000 rain=0.000000
```

| Scénario | Écart vérifié par rapport à la base |
|---|---|
| nuit (`time = 0`) | `day=0.000000` (le ciel de la plateforme reste `bright=1.0`) |
| pluie (`sky.rain = 0.75`) | `rain=0.750000` |
| créature hostile à 8 blocs | `danger=0.666667` |
| mode créatif avec créature | `danger=0.000000` |
| aquatique (tête sous l'eau, eau autour) | `water=0.800000`, `under=1.000000` |
| souterrain (25 blocs sous la surface, toit de roche) | `wind=0, forest=0, cave=1.000000, bright=0` |
| moteur (néf, barre 10,5 blocs/s, `helm=Some(0)`) | `engine=0.800000` |
| Léviathan en créatif | `danger=1.000000` |
| marée d'encre à minuit, plateforme basse | `day=0`, `wind=0.094267`, `forest=0.452833`, `ink=0.407325`, `bright=0.533333` |
| même scène avec un phare à proximité | `ink=0.052527` |
| même scène avec `meta.encre = 2` | `ink=0.000000` |

Chaque scénario vérifie aussi : toutes les valeurs finies, bornes (`day/cave/under/
danger/bright/ink ∈ [0,1]`, `water ∈ [0,0,8]`, autres ≥ 0), déterminisme de deux
appels successifs, absence de mutation et de consommation RNG. Le scénario « menu »
et les réglages `volume`/`music` appartiennent à `App::sounds` (client non exécutable
sans interface) : vérifiés par lecture de code seulement.

Tests ajoutés (4 au total) :
- `game::tests::mood_caracterisation_conserve_les_valeurs` ;
- `ambiance_simulation::tests::{mood_par_defaut_est_nul, champs_conserves_copie_et_debug}` ;
- `audio::tests::reexport_mood_est_le_type_neutre` (identité de type, aucun son ouvert).

## 7. Limites et suite

- `audio.rs` importe toujours `mobs::*` (tables de sons) ; `render::Sky` et
  `meteo.rs` ne sont pas modifiés ; aucune géométrie (`*_geo`, `frame`, `nef_geo`) ni
  particule n'est déplacée ; pas de variante `Notification`/`Particule`.
- `tools.rs` garde le réexport `audio::Mood` ; le retrait du réexport viendra avec le
  nettoyage des tables de sons de `audio.rs`.
- Prochain lot recommandé : **P3.1-E3-C3** — supprimer `audio → mobs::*` (tables de
  sons explicites) et remplacer `render::Sky` par `env::Sky` dans `meteo`, puis
  extraire la géométrie pure vers un adaptateur client.
