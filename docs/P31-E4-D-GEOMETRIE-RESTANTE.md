# P3.1-E4-D — Neutralisation de la géométrie restante

Lot P3.1-E4-D, 29 décembre 2026. Aucune crate `fanal-core`, `fanal-render` ou `fanal-client` n'est créée ; aucun commit, aucun push, aucun `git add`, aucun reset, aucun clean, aucune suppression. Les lots E3-C3, E4-A/B et E4-C restent présents dans l'arbre de travail.

## 1. Résumé

La géométrie indépendante du rendu de `mobs.rs` et `nef.rs` est déplacée dans deux modules dédiés :

- `src/mobs_geo.rs` : `Game::mob_geo`, `Game::raies` (privée) et `pose` (privée) ;
- `src/nef_geo.rs` : `Nef::mesh` (élargie en `pub(crate)`), `Game::gardien_geo`, `Game::joueurs_geo` et `avatar_geo` (privée).

Les calculs, ordres de traitement, formules, signatures publiques et valeurs sont inchangés. Les anciens appels (`Game::mob_geo`, `Game::gardien_geo`, `Game::joueurs_geo`, `Game::nef_geo`, `Nef::mesh` en interne) restent valides sans réexport supplémentaire : les méthodes restent des méthodes inhérentes de `Game` ou `Nef`. Aucun shader, layout GPU, type `EV`/`EInst`/`UV`, protocole V2 ni format de sauvegarde n'est modifié.

Les fonctions géométriques restantes des autres modules (`truelle`, `equerre`, `celeste`, `chant`, `optique`, `phares`, `leviathan`, `barque`, `game::part_geo`/`select_geo`, `gobe::pose`) sont auditées puis volontairement conservées : elles sont soit déjà publiques et liées à leur module, soit dépendantes de helpers privés ou de `World`/`Game`, et leur déplacement créerait un découpage artificiel ou un risque inutile pour ce lot. Les fonctions mixtes `Game::nef_geo`, `Game::frame`, `Game::drop_geo` et `Game::hand` restent dans leurs modules.

## 2. État Git initial et final

- Branche : `freebuff/0ceeca78f8d957b64a5c1200`.
- HEAD initial et final : `e17bd301c97c06fb5cddd37db1a49856f8892913`.
- Index vide avant et après ; aucun commit, push, add, reset, clean ou suppression.
- État initial E4-D (= fin E4-C) : 21 fichiers suivis modifiés, 5 fichiers non suivis (`docs/P31-E3-C3-DEPENDANCES-NEUTRES.md`, `docs/P31-E4-C-TYPES-GEOMETRIQUES.md`, `docs/P31-E4-DEPENDANCES-SIMULATION-RENDU.md`, `src/geometrie_types.rs`, `src/meteo_geo.rs`), `git diff --check` code 0.
- État final E4-D : mêmes 21 fichiers suivis modifiés, 8 fichiers non suivis (les 5 précédents + `src/mobs_geo.rs`, `src/nef_geo.rs`, ce document), `git diff --check` code 0.
- Fichiers E4-D : `src/mobs.rs` (retrait de 489 lignes et imports), `src/nef.rs` (retrait de 136 lignes et imports), `src/lib.rs` (déclarations `mobs_geo`, `nef_geo`), création de `src/mobs_geo.rs` et `src/nef_geo.rs`, mise à jour de `docs/ARCHITECTURE.md` et ce document. Aucun fichier de `crates/`, `tests/`, `Cargo.toml`, `Cargo.lock` ou `src/shaders/` n'est modifié par E4-D.

## 3. Audit des fonctions examinées

« Calcul seul » signifie : aucune ressource GPU, aucun état de simulation modifié, seule la sortie `out` est mutée. Les références de lignes sont celles de l'état initial E4-D.

| Fonction | Calcul seul ? | Dépend de `Game` | Dépend de `World` | `Renderer`/`Frame`/`Camera`/type graphique | Mutation simulation | Décision | Justification |
|---|---|---|---|---|---|---|---|
| `mobs.rs::mob_geo` (l. 1577–1653) | oui, géométrie de créatures, traits et délégation aux raies | oui (`mobs`, `shots`, `mob_acc`, `entites_pct`, `clock`, `time`, `meta.seed`, `inst`) | indirectement via `Game::inst` (`world.light`) | non ; `cam` est un `DVec3`, `rigs` des `Vec<usize>`, sortie `EInst` | non ; `out` seule mutée | **déplacée** dans `mobs_geo.rs` | aucune dépendance directe au rendu ; code copié à l'identique |
| `mobs.rs::raies` (l. 1654–1728) | oui, orbites déterministes et matrices | oui (`time`, `meta.seed`, `inst`) | indirectement via `Game::inst` | non | non ; `out` seule mutée | **déplacée** dans `mobs_geo.rs` | même raisons ; reste privée dans le module appelant `mob_geo` |
| `mobs.rs::pose` (l. 1741–2068) | oui, matrices de membres par espèce | non directement (`&Mob`, `clock`) | non | non | non | **déplacée** dans `mobs_geo.rs` | aucune dépendance `Game` ; lit `Mob.a`, devenu `pub(crate)` ; `mob_geo` lit `Mob.lift`, devenu `pub(crate)` |
| `nef.rs::Nef::mesh` (l. 147–173) | oui, génération de `Vec<EV>` depuis `lo`/`hi`/`map` | non (`&self: Nef`) | non | non | non | **déplacée** dans `nef_geo.rs`, visibilité `pub(crate)` | utile à `nef.rs::nef_geo` ; signature publique inchangée, seuls `lo`, `hi`, `map` sont lus |
| `nef.rs::Game::gardien_geo` (l. 196–207) | oui, avatar du joueur local | oui (`outside`, `oeil`, `local`, `joueurs`, `avatar_geo`) | non | non | non ; `out` seule mutée | **déplacée** dans `nef_geo.rs` | aucune dépendance graphique ; signature et condition de visibilité inchangées |
| `nef.rs::Game::joueurs_geo` (l. 208–224) | oui, avatars des autres joueurs | oui (`joueurs`, `local`, `role`, `absents` via `actif`, `alpha`, `entites_pct`) | non | non | non ; `out` seule mutée | **déplacée** dans `nef_geo.rs` | aucune dépendance graphique ; boucle et filtres inchangés |
| `nef.rs::avatar_geo` (l. 225–296) | oui, matrices et pièces d'avatar | oui (`role`, `alpha`, `clock`) | non | non | non ; `out` seule mutée | **déplacée** avec ses deux appelantes | reste privée dans `nef_geo.rs` ; aucune fuite de visibilité |
| `nef.rs::Game::nef_geo` (l. 679–736) | non : mixte géométrie/rendu | oui | oui | oui (`Renderer`, `nef_models`, `set_model`, `add_model`) | oui (`dirty`, `model`, `nef_models`, `out`) | **conservée** dans `nef.rs` | adaptateur Renderer ; appelle désormais `Nef::mesh` déplacée sans changement |
| `gobe.rs::pose` (l. 275–325) | oui | non (`&Mob`, `clock`) | non | non | non | **conservée** dans `gobe.rs` | déjà publique et appelée par `mob_geo` ; déplacer séparerait arbitrairement la logique Gobe |
| `game.rs::part_geo` (l. 1357), `select_geo` (l. 1381) | oui, géométrie de sélection/particules | oui | non | non | non ; `out` seule mutée | **conservées** dans `game.rs` | petites méthodes du cœur `Game`, sans Renderer ; extraction non nécessaire ce lot |
| `game.rs::drop_geo` (l. 1680), `hand` (l. 1735) | non | oui | oui | oui (`Renderer`/`Camera`) | oui | **conservées** dans `game.rs` | mélange rendu et état ; adapter à séparer lors d'un lot de rendu |
| `game.rs::frame` (l. 1483) | non | oui | oui | oui (`Renderer`/`Frame`) | oui | **conservée** dans `game.rs` | composition de frame et rendu |
| `truelle.rs::truelle_geo` (l. 181) | oui | oui | non | non | non ; `out` seule mutée | **conservée** | dépend du contexte de `Game` et de helpers locaux ; extraction à évaluer avec les autres `*_geo` |
| `equerre.rs::equerre_geo` (l. 182) | oui | oui | non | non | non ; `out` seule mutée | **conservée** | appelle les helpers privés `equerre`, `tient`, `reflets`, `placement` ; découpage risqué ce lot |
| `celeste.rs::celeste_geo` (l. 138) | oui | oui | non | non | non ; `out` seule mutée | **conservée** | dépend du helper privé `celestes` ; module client déjà sans import direct `render` |
| `chant.rs::chant_geo` (l. 242) | oui | oui | non | non | non ; `out` seule mutée | **conservée** | liée à l'état de chant du module ; aucune dépendance graphique directe |
| `optique.rs::optique_geo` (l. 422), `troncon` (l. 457) | oui | oui | non | non | non ; `out` seule mutée | **conservées** | géométrie et calcul de tronçon liés au module ; séparation reportée |
| `phares.rs::phare_geo` (l. 205) | oui | oui | oui (`world.loaded`) | non | non ; `out` seule mutée | **conservée** | dépend encore de `World` ; pas neutre pour `fanal-core` en l'état |
| `leviathan.rs::levi_geo` (l. 636), `dart_geo` (l. 838) | oui | oui | non | non | non ; `out` seule mutée | **conservées** | dépendent des helpers privés `look`, `girth` et constantes `SEG`, `ORG` ; extraction groupée à prévoir |
| `barque.rs::barque_geo` (l. 385) | oui | oui | non | non | non ; `out` seule mutée | **conservée** | liée à `Barque`/`Game` ; extraction non justifiée isolément ici |

Vérifications de neutralité effectuées par lecture et `rg` : aucune des fonctions déplacées n'importe ou ne nomme `Renderer`, `Frame`, `Camera`, `wgpu`, `winit`, `cpal`, shader ou ressource GPU. `mobs_geo` et `nef_geo` n'importent pas `render` directement (ils atteignent `render` indirectement via `game`/`mobs`/`nef`).

## 4. Fonctions réellement déplacées

- `gobe` reste dans `gobe.rs` ; `mob_geo` continue d'appeler `crate::gobe::pose(m, self.clock)` pour l'espèce GOBE.
- `mobs_geo.rs` contient `impl Game { pub fn mob_geo(...), fn raies(...) }` et `fn pose(...)` ; `mobs.rs` ne contient plus ces fonctions.
- `nef_geo.rs` contient `impl Nef { pub(crate) fn mesh(...) }`, `impl Game { pub fn gardien_geo(...), pub fn joueurs_geo(...), fn avatar_geo(...) }`.
- `mobs.rs` : `Mob.lift` et `Mob.a` passent de privés à `pub(crate)` pour permettre l'accès depuis le module frère `mobs_geo`. Ce n'est pas un changement d'API publique du paquet.
- `nef.rs` : `Nef::mesh` passe de privé à `pub(crate)` pour l'appel depuis `Game::nef_geo` resté dans `nef.rs` ; même signature.
- Aucun calcul, constante, ordre de boucle, matrice, teinte, lumière ou condition de distance n'est modifié.

## 5. Fonctions volontairement conservées

Voir le tableau §3. En résumé :

- restent dans `nef.rs` : `Game::nef_geo` (adaptateur `Renderer`/mutation), et tous les autres procédés de nef ;
- restent dans `game.rs` : `drop_geo`, `hand`, `frame`, `part_geo`, `select_geo` ;
- restent dans leurs modules : `gobe::pose`, `truelle_geo`, `equerre_geo`, `celeste_geo`, `chant_geo`, `optique_geo`/`troncon`, `phare_geo`, `levi_geo`/`dart_geo`, `barque_geo` ;
- aucune dépendance Cargo n'est ajoutée ou retirée ; `geometrie_types` reste le seul module de types neutres.

## 6. Fichiers créés et modifiés par E4-D

| Fichier | Nature |
|---|---|
| `src/mobs_geo.rs` | **créé** : 746 lignes dont 3 tests déplacés ; `mob_geo`, `raies`, `pose` |
| `src/nef_geo.rs` | **créé** : 355 lignes dont 2 tests déplacés ; `Nef::mesh`, `gardien_geo`, `joueurs_geo`, `avatar_geo` |
| `src/mobs.rs` | **modifié** : retrait des fonctions et imports devenus inutiles ; `Mob.lift`/`Mob.a` en `pub(crate)` |
| `src/nef.rs` | **modifié** : retrait de `Nef::mesh`, des trois méthodes d'avatars, des tests et imports devenus inutiles |
| `src/lib.rs` | **modifié** : ajout de `pub mod mobs_geo;` et `pub mod nef_geo;` |
| `docs/ARCHITECTURE.md` | **modifié** : titre des lots et entrée E4-D |
| `docs/P31-E4-D-GEOMETRIE-RESTANTE.md` | **créé** : ce document |

Fichiers E4-D non touchés : `src/render.rs`, `src/geometrie_types.rs`, `src/meteo_geo.rs`, tous les shaders, `Cargo.toml`, `Cargo.lock`, `crates/`, `tests/`, les modules `truelle`, `equerre`, `celeste`, `chant`, `optique`, `phares`, `leviathan`, `barque`, `gobe`, `game`. Les modifications antérieures E3-C3/E4/E4-C de `render.rs`, `game.rs`, `mobs.rs`, `nef.rs`, etc. restent présentes.

## 7. Compatibilité des anciens imports et chemins

- `fanal::mobs::mob_geo` / `Game::mob_geo` : chemin inchangé (méthode inhérente de `Game`, désormais définie dans `mobs_geo.rs`).
- `Game::gardien_geo`, `Game::joueurs_geo` : chemins inchangés, désormais définis dans `nef_geo.rs`.
- `Game::nef_geo` : inchangé dans `nef.rs` ; `src/game.rs` appelle toujours `self.mob_geo`, `self.gardien_geo`, `self.joueurs_geo`, `self.nef_geo` sans modification.
- `Nef::mesh` était privé ; il est maintenant `pub(crate)` et appelé par `nef.rs` sous le même nom.
- `fanal::mobs::{Mob, Shot, St, body, yaw_of, ...}` et `fanal::nef::{Nef, ...}` : inchangés ; `yaw_of` était déjà public.
- `EV`, `EInst`, `UV` et `render::{EV, EInst, UV}` : inchangés (E4-C conservé) ; aucun layout GPU ni shader modifié.
- `fanal::mobs_geo` et `fanal::nef_geo` sont de nouveaux modules publics ; les tests de caractérisation sont déplacés avec le code (`mobs_geo::geo_tests`, `nef_geo::geo_tests`).

## 8. Tests avant/après

Tests existants identifiés : `mobs.rs` contenait 3 tests unitaires ; `nef.rs` n'en contenait aucun ; `tests/` couvre les sauvegardes C3/C4, le monde, le protocole et le serveur. Aucun test ne couvrait les matrices, membres, maillages de nef et avatars.

Cinq tests de caractérisation ont été ajoutés dans les modules avant extraction, exécutés avant déplacement, puis déplacés sans changer leurs assertions (sauf suppression de deux casts `as usize` inutiles signalés par clippy dans les tests d'avatars) :

| Test | Ce qui est verrouillé | Avant extraction | Après extraction |
|---|---|---|---|
| `pose_caracterisation_membres_et_determinisme` | nombre de membres par espèce (MEDUSE 8, VEILLEUR 7, MOUTELLE 9, ECHASSIER 9, LAMPYRE 3, ARGENTINE 2, RODEUR 10, SOUFFLEUR 13, branche `_` CARAPIER 9) ; indices de membres ; déterminisme ; matrice exacte de `pose(MOUTELLE)` ; matrices finies | passé | passé |
| `mob_geo_caracterisation_positions_et_instances` | 100 instances (9 membres MOUTELLE + 1 trait + 90 raies) ; IDs de rigs ; matrices, lumière, teinte exactes du premier membre, du trait et des raies ; déterminisme ; non-mutation de `Game`, `Mob`, `shots` | passé | passé |
| `mob_geo_limites_et_interpolation` | éloignement > `dmax` : seules 90 raies ; `mob_acc` borné à [0,1] (`−5×STEP` = 0, `5×STEP` = 1) ; déplacement interpolé exact | passé | passé |
| `nef_mesh_caracterisation_et_determinisme` | 5 280 sommets `EV`, multiple de 6, premier et dernier sommets exacts, bornes `lo`/`hi` exactes et 418 entrées de `map`, déterminisme, non-mutation | passé | passé |
| `avatars_caracterisation_et_limites` | `gardien_geo` : 6 instances, matrice de retour et premier `EInst` exacts ; `outside=false && oeil=None` → `None` et sortie vide ; `oeil=Some(...)` → visible ; `joueurs_geo` avec un second joueur → 6 instances identiques à `avatar_geo`, joueur local exclu, déterminisme, non-mutation | passé | passé |

Commandes ciblées :

- Avant extraction : `cargo test --locked --lib mobs::geo_tests` → 3 passés, 0 échec ; `cargo test --locked --lib nef::geo_tests` → 2 passés, 0 échec ; `cargo fmt --all -- --check` code 0.
- Après extraction : `cargo test --locked --lib geo_tests` → 5 passés, 0 échec, 111 filtrés ; mêmes 5 tests sous `mobs_geo::geo_tests` et `nef_geo::geo_tests` ; `cargo fmt --all -- --check` code 0.

Suite complète :

| Moment | Commande | Code | Résultat |
|---|---|---:|---|
| Initial E4-D (avant ajout des 5 tests) | `cargo test --workspace --locked` | 0 | 223 passés, 0 échec, 5 ignorés |
| Final E4-D | `cargo test --workspace --locked` | 0 | **228 passés, 0 échec, 5 ignorés** |
| Final E4-D | `cargo test --workspace --locked --features robot` | 0 | **228 passés, 0 échec, 5 ignorés** |

Réconciliation finale : lib `fanal` 116 (111 + 5 nouveaux tests) ; `monde_p31c4` 11 ; `protocole` 6 ; `sauvegarde_p31c3` 1 actif + 2 ignorés ; `sauvegarde_p31c4` 1 actif + 2 ignorés ; `serveur_dedie` 4 ; `fanal-launcher` 23 ; `fanal-protocol` 53 ; `fanal-world` 13 ; soit 116+11+6+1+1+4+23+53+13 = **228 actifs** ; ignorés : `bench_monde` 1 + C3 2 + C4 2 = **5**.

## 9. Résultats complets des commandes finales

Toutes exécutées avec `source /tmp/cargo-env.sh` (logs dans `/tmp/p31e4d-0cee/`) après les dernières modifications source :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | OK, aucun diff de format |
| `cargo check --workspace --locked --all-targets` | 0 | OK |
| `cargo check --workspace --locked --all-targets --features robot` | 0 | OK |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | 0 | OK, aucun avertissement |
| `cargo clippy --workspace --all-targets --locked --features robot -- -D warnings` | 0 | OK, aucun avertissement |
| `cargo test --workspace --locked` | 0 | 228 passés, 0 échec, 5 ignorés |
| `cargo test --workspace --locked --features robot` | 0 | 228 passés, 0 échec, 5 ignorés |
| `cargo build --workspace --locked` | 0 | OK |
| `cargo build --workspace --release --locked` | 0 | OK (`fanal` 14 405 168 octets, `fanal-server` 3 270 992 octets) |

Note de transparence : le premier passage de clippy après extraction a signalé deux `unnecessary_cast` (`usize` → `usize`) dans les tests d'avatars de `nef_geo.rs`. Ces deux casts ont été retirés dans les tests ; aucun code de production n'a dû être corrigé pour clippy. Les vérifications finales ci-dessus sont postérieures à cette correction.

## 10. Compatibilité réseau V2

- `VERSION_PROTOCOLE = 2` et tout `crates/fanal-protocol`, `crates/fanal-world`, `src/reseau.rs`, `src/serveur.rs`, `src/session.rs` sont inchangés (aucun diff dans `crates/`, `tests/`, `Cargo.toml`, `Cargo.lock`).
- `cargo test --locked --test protocole` : 6 passés, 0 échec.
- Le serveur release headless annonce « protocole 2, 4 joueurs au maximum » à l'écoute TCP+UDP.
- Aucun message, champ, ordre JSON, variante ou version de protocole n'est touché par E4-D.

## 11. Compatibilité des sauvegardes

Aucun format de sauvegarde, sérialisation ou fichier de `save`/`etat_partie` n'est modifié.

- **C3** : copie neuve `/tmp/p31e4d-0cee-c3-copie` depuis `/tmp/p31c3-reference-original`. `FANAL_P31C3_REF=... cargo test --locked --test sauvegarde_p31c3 reference_p31c3_relire -- --ignored --nocapture` : code 0, **1 passé, 0 échec, 2 filtrés**. La copie ne diffère de l'original que par l'ajout de `monde.json.bak` ; `monde.json` et `regions/r.0.0.fnl` gardent leurs hashes (`6f5a601d…0c21`, `aa10881d…86b7`). Original intact après le test.
- **C4** : copie neuve `/tmp/p31e4d-0cee-c4-copie` depuis `/tmp/p31c4-reference-original`. `FANAL_P31C4_REF=... cargo test --locked --test sauvegarde_p31c4 reference_p31c4_relire -- --ignored --nocapture` : code 0, **1 passé, 0 échec, 2 filtrés**. La copie ajoute `monde.json.bak` et réécrit `r.0.0.fnl` avec un **ordre de colonnes différent** (même taille 25 637 octets ; les 2 colonnes ont un contenu identique après décodage `FANALRG1`), l'ordre d'écriture des colonnes d'une région n'étant pas garanti (commentaire du test). `monde.json` et les deux autres régions gardent leurs hashes (`573a07f4…6fbc`, `dbba0d0f…2563c`, `d3e32a31…c925`). Original intact après les deux relectures/sauvegardes du test.
- Les tests ordinaires C3/C4 de la suite complète passent également (1 actif chacun, 2 ignorés chacun).
- Non vérifié : aucune autre sauvegarde historique hors de ces deux références n'est validée universellement.

## 12. Résultats du serveur headless

Binaire release `target/release/fanal-server` exécuté sans affichage, avec `FANAL_MONDES=/tmp/p31e4d-0cee/mondes`, monde neuf `e4d` :

- **Création** : `--monde e4d --creer --graine 1102075109 --rayon 4 --duree 2 --sans-upnp --port 44931` → code 0. Bilan : **238 ticks en 2,00 s** (118,9 ticks/s, 1 rattrapage abandonné), 0 colonne maillée, **Renderer 0 instance(s), 0 moteur(s) · audio 0 sortie(s) · fenêtre 0 boucle(s)**, UPnP désactivé, protocole 2, monde sauvegardé (`/tmp/p31e4d-0cee/mondes/e4d`).
- **Rechargement** : `--monde e4d --duree 2 --sans-upnp --port 44932` → code 0. Bilan : **239 ticks en 2,00 s** (119,5 ticks/s, 0 rattrapage abandonné), 0 colonne maillée, mêmes compteurs graphiques/audio/fenêtre à 0, protocole 2, monde sauvegardé.
- Fichiers produits : `monde.json` et `monde.json.bak` dans le dossier du monde. Le test `tests/serveur_dedie.rs` de la suite complète passe (4 tests).
- Il s'agit d'une exécution réelle du serveur headless ; le client graphique et le rendu à l'écran ne sont pas testés.

## 13. Graphe des dépendances avant/après

Méthode : script d'imports de production `src/*.rs` (blocs `#[cfg(test)] mod ...` et commentaires retirés), même méthode que E4-C. Logs : `/tmp/p31e4d-0cee/graphe-apres.log`, référence avant `/tmp/p31e4d-0cee/graphe-avant-reference-e4c.log`. L'état avant E4-D est vérifié par fusion inverse de `mobs_geo` dans `mobs` et `nef_geo` dans `nef` : il redonne exactement les mesures E4-C (54/377/32/22/15).

| Mesure | Avant E4-D | Après E4-D | Variation |
|---|---:|---:|---|
| Modules | 54 | **56** | +2 (`mobs_geo`, `nef_geo`) |
| Arêtes d'imports | 377 | **383** | +6 net |
| SCC | 32 | **34** | +2 (singletons) |
| Grande SCC | 22 modules | **22 modules, mêmes membres** | inchangée |
| Cycles à deux nœuds | 15 | **15, mêmes paires** | inchangés |
| Modules important directement `render` | 8 | **8, mêmes modules** | inchangés |
| Consommateurs directs de `geometrie_types` | 17 | **18** | voir ci-dessous |

Détail des arêtes ajoutées/retirées :

- `mobs` perd `geometrie_types`, `noise`, `sculpt` (3 arêtes) ; `mobs_geo` ajoute `game`, `geometrie_types`, `gobe`, `mobs`, `noise`, `sculpt` (6 arêtes) ; net +3.
- `nef` perd `joueur`, `mesh`, `models`, `reseau`, `sculpt` (5 arêtes) ; `nef_geo` ajoute `game`, `geometrie_types`, `joueur`, `mesh`, `models`, `nef`, `reseau`, `sculpt` (8 arêtes) ; net +3.
- `mobs_geo -> mobs` et `nef_geo -> nef` sont des arêtes retour vers le module d'origine ; `mobs` et `nef` n'importent pas les nouveaux modules (appels par méthodes inhérentes), donc aucun cycle nouveau entre eux.
- `geometrie_types` : `mobs` n'en dépend plus directement, `mobs_geo` et `nef_geo` en dépendent ; `nef` en dépend toujours. Total 17 → 18 consommateurs ; `geometrie_types -> []` reste sans arête sortante.
- `render` : `mobs_geo` et `nef_geo` n'importent pas `render` directement et ne sont pas atteignables depuis `render` (`render -> mobs_geo` faux, `render -> nef_geo` faux, `render -> geometrie_types` vrai, `geometrie_types -> render` faux). Les 8 modules important directement `render` restent `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools`.
- `mobs_geo -> render` et `nef_geo -> render` restent vrais **indirectement** via `game`/`mobs`/`nef` ; ils ne sont donc pas encore extractibles dans `fanal-core` sans découplage de `Game`/`World`.
- Modules neutres : `entree_simulation`, `ambiance_simulation`, `evenements_simulation` ne reçoivent aucune nouvelle arête de `mobs_geo`/`nef_geo` ; seul `geometrie_types` est importé par les deux nouveaux modules.

## 14. Cycles réellement supprimés

**Aucun.** La grande SCC de 22 modules est identique (`album, app, audio, barque, carnet, carte, chant, chargement, equerre, game, gobe, inv, joueur, leviathan, meteo, mobs, nef, optique, retour, session, survie, truelle`) et les 15 cycles à deux nœuds sont les mêmes. `mobs_geo` et `nef_geo` sont des SCC singletons sans chemin de retour depuis `mobs`/`nef` ; ils n'ajoutent ni ne suppriment de cycle. Aucun cycle n'est revendiqué supprimé par E4-D.

## 15. Dépendances graphiques restantes

- Imports directs de `render` dans `src/` : `app`, `carnet`, `game`, `lancement`, `nef`, `serveur`, `tests`, `tools` (8 modules, inchangé).
- `src/nef.rs` garde `Renderer` pour `Game::nef_geo` ; `src/game.rs` garde `render::{Camera, Frame, Renderer}` pour `Game::frame`/rendu ; `app`, `carnet`, `lancement`, `serveur`, `tests`, `tools` gardent leurs dépendances client/rendu.
- `src/mobs_geo.rs` et `src/nef_geo.rs` : **0 import direct de `render`**, 0 `Renderer`/`Frame`/`Camera` ; dépendance indirecte à `render` via `Game`/`mobs`/`nef` toujours présente.
- Cargo : `cargo tree -p fanal --depth 1 --locked` montre toujours `wgpu 24.0.5`, `winit 0.30.13`, `cpal 0.15.3` (avec `bytemuck`, `fanal-protocol`, `fanal-world`, `flate2`, `glam`, `png`, `pollster`, `rustc-hash`, `serde`, `serde_json`) ; `cargo tree -p fanal -i wgpu`, `-i winit` et `-i cpal` donnent chacun `fanal` comme seul parent. Aucune dépendance Cargo ajoutée ou retirée.
- `fanal-server` reste un binaire du paquet `fanal` et donc lié à `wgpu`/`winit`/`cpal` ; les compteurs à 0 du serveur ne prouvent qu'une non-initialisation à l'exécution, pas une indépendance de compilation.

## 16. Limitations de l'environnement et éléments non vérifiés

- **Rendu réel / client graphique** : `DISPLAY` et `WAYLAND_DISPLAY` absents, GPU non testable ; aucun lancement du client, aucune capture, aucune vérification visuelle des créatures, néfs, avatars, shaders ou layouts. Les tests géométriques valident les données (matrices, sommets, limites, déterminisme), pas l'image. **Non vérifié.**
- **Audio** : `/dev/snd` absent ; pas d'écoute ou de sortie réelle. **Non vérifié en exécution réelle.**
- **Réseau multi-joueurs réel, UPnP, Internet, charge 50–100 joueurs, Windows, CI réelle** : non testés. Le serveur headless et les tests locaux `serveur_dedie`/`protocole` sont les seules vérifications réseau.
- **Performances** : aucune optimisation demandée ni mesure de FPS/gain ; les déplacements sont mécaniques et n'ajoutent aucune allocation en production (le code de production déplacé est identique ; seuls les tests allouent).
- Les tests unitaires de `mobs`/`nef` ne remplacent pas une validation visuelle ; aucun benchmark comparatif n'est effectué.

## 17. Prochaine étape recommandée

1. Poursuivre la neutralisation de la géométrie restante dans un lot E4-E dédié, en commençant par les fonctions les plus proches d'un module neutre (`gobe::pose` est déjà séparé ; `truelle_geo`, `celeste_geo`, `chant_geo`, `optique_geo`/`troncon`, `barque_geo`, puis `equerre_geo` et `levi_geo`/`dart_geo` avec leurs helpers privés) et en documentant les dépendances `Game`/`World` restantes (`phare_geo` dépend de `world.loaded`).
2. Ne pas prétendre extraire `mobs_geo`/`nef_geo` dans `fanal-core` avant d'avoir découplé leurs dépendances à `Game`, `Game::inst`/`world.light`, `Joueur`, `Nef`, `mesh`/`models` et `gobe::pose` ; ils restent pour l'instant des modules de géométrie de `fanal` sans dépendance graphique directe.
3. Préparer ensuite un premier `fanal-core` minimal limité aux modules déjà neutres (`entree_simulation`, `ambiance_simulation`, `geometrie_types`, `evenements_simulation`), avec réexports et vérification `cargo tree` qu'aucune dépendance `wgpu`/`winit`/`cpal` n'entre dans le cœur, puis traiter séparément les adaptateurs `Renderer` (`Game::frame`, `nef_geo`, `drop_geo`, `hand`) et `fanal-server`.
