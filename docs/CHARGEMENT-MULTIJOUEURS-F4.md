# Chargement des colonnes autour de plusieurs joueurs — lot F4

Date : 31 décembre 2026. Branche `freebuff/0ceeca78f8d957b64a5c1200`, base v1.7.1
(`71df6fe`). Suite de F1 (audit réseau), F2 (validations) et F3 (profils persistants).

## 1. Objectif et constat

L'audit (`docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md`, §3.1 B5) relevait que
`Game::update_interne` appelait `World::stream` avec la position du seul joueur local
(`self.pl.pos`). Un invité éloigné de l'hôte n'avait donc ni colonnes, ni blocs, ni
lumière autour de lui, et `Game::pas_distant` rejouait sa physique dans un monde vide
(chute dans le vide) tant que l'hôte ne s'approchait pas. Le serveur dédié
(`fanal-server`) avait le même défaut pour ses invités. Avec F3, un profil enregistré
loin de l'hôte reproduisait le cas dès la reconnexion.

But F4 : charger les colonnes autour de chaque joueur actif, avec un rayon borné et
un coût mesuré, sans changer les formats de sauvegarde (`monde.json` 52 clés,
`FANALRG1`, `joueurs/<uuid>.json`), le protocole V2, les shaders, les contrôles ni le
gameplay.

## 2. Changements

### 2.1 `crates/fanal-world/src/world.rs`

- `World::stream(px, pz)` délègue à `stream_autour(&[(px, pz)])` : avec un seul
  centre, l'ordre précalculé (`order`, `ordre_colonnes`) et les seuils restent
  exactement ceux d'avant, donc le solo, l'invité et les tests existants ne changent
  pas.
- `World::stream_autour(centres: &[(f32, f32)])` :
  - centres convertis en chunks et dédoublonnés (ordre conservé ; le premier est le
    centre principal) ;
  - ordre fusionné : union des `ordre_colonnes(radius)` de chaque centre, chaque
    colonne une seule fois, priorité par distance au centre le plus proche ; le cache
    `ordre_multi` n'est recalculé que quand les chunks des centres ou le rayon
    changent (`ordre_multi_cle`, `ordre_multi_rayon`) ;
  - une colonne n'est déchargée que si elle sort du rayon élargi (`radius + 5`) de
    **tous** les centres ;
  - `charge` et `ready_radius` restent calculés pour le centre principal (écran de
    chargement, `Game::ready`, attente du serveur) ;
  - `CENTRES_MAX = 8` borne le nombre de centres (défensif ; le protocole limite déjà
    une partie à 4 joueurs).
- `BilanStream` et `World::avancer_colonne` factorisent le traitement d'une colonne
  (génération, lumière, maillage, bilan du centre principal) : seuils `inflight`
  inchangés (24 travaux `Gen`, 16 `Light`, 48 `Mesh`) et mêmes priorités (`n * 4`).

### 2.2 `src/joueur.rs`

- `Game::centres_chargement()` : le joueur local d'abord (centre principal), puis
  chaque autre joueur actif (non absent), dans la limite de `MAX_JOUEURS` (4). Côté
  `RoleJeu::Invite`, seul le joueur local compte : le monde de l'invité est régénéré
  autour de lui.

### 2.3 `src/game.rs`

- `Game::update_interne` remplace `world.stream(self.pl.pos…)` par
  `let centres = self.centres_chargement(); self.world.stream_autour(&centres);`.
  Le solo n'a qu'un centre (comportement identique) ; l'hôte et le serveur dédié en
  ont un par joueur actif.
- `Game::pas_distant` : tant que la colonne du joueur distant n'est pas `Stage::Lit`,
  le pas est ignoré (le joueur reste à sa position) au lieu d'être simulé dans le
  vide. Dès que la colonne est prête, il avance avec son entrée comme avant.
- `Game::update_invite` est inchangé : l'invité charge autour de lui ; le transfert
  de chunks par le réseau reste le lot F5.
- `src/session.rs`, `src/serveur.rs`, `src/reseau.rs` : aucun changement. Le serveur
  dédié passe déjà par `SessionHote::tick` → `Game::update_hote` → `Game::update` →
  `centres_chargement`.

### 2.4 Inchangés

`monde.json` (52 clés), régions `FANALRG1`, `joueurs/<uuid>.json`, messages et trames
du protocole V2, shaders, contrôles, gameplay et `Globals`.

Note comportementale : `Game::blocs_modifies()` (accueil d'un invité) parcourt les
colonnes chargées et prêtes ; avec F4, il couvre aussi les zones modifiées autour des
autres joueurs actifs, sans changer son format.

## 3. Bornes et coût mesuré

- Centres : au plus `MAX_JOUEURS = 4` joueurs actifs (`World` borne en plus à
  `CENTRES_MAX = 8`).
- Aire par centre : `ordre_colonnes(R)` — 45 colonnes (R=1), 69 (R=2), 137 (R=4),
  577 (R=11), 1 321 (R=18).
- Pire cas sans recouvrement (4 joueurs éloignés) : 4 × `ordre_colonnes(R)` colonnes,
  soit 2 308 colonnes à R=11 contre 577 en solo ; des joueurs proches partagent leurs
  colonnes (dédoublonnage). Bornes de rayon : client 5 à 18, serveur `--rayon` 2 à 18.
- Mesure reproductible : `tests/chargement_f4.rs::bench_chargement_multi_centres`
  (ignoré par défaut, `--release`), un processus par ligne, VM Linux 4 cœurs,
  2 ouvriers de génération, maillage désactivé, graine 7, centres espacés de 64 chunks
  (aucun recouvrement) :

| Rayon | Centres | Colonnes | Chargement (ms) | `stream_autour` au repos (µs/appel) | RSS après (Mio) |
|---|---:|---:|---:|---:|---:|
| 2 | 1 | 69 | 326 | 0,9 | 34,0 |
| 2 | 2 | 138 | 561 | 2,1 | 55,5 |
| 2 | 4 | 276 | 1 315 | 4,4 | 120,6 |
| 4 | 1 | 137 | 787 | 1,7 | 65,6 |
| 4 | 2 | 274 | 1 390 | 3,6 | 113,7 |
| 4 | 4 | 548 | 3 091 | 8,9 | 241,6 |

Lecture : colonnes, durée de chargement et mémoire croissent linéairement avec le
nombre de joueurs éloignés (environ 0,43 Mio RSS par colonne chargée dans ce profil) ;
au repos, `stream_autour` coûte moins de 10 µs par appel mesuré jusqu'à 4 centres à
R=4 en release. Les valeurs sont indicatives (VM bruyante) et aucun FPS ni rendu GPU
n'a été mesuré. Commande :

```bash
F4_RAYON=4 F4_CENTRES=4 cargo test --release --locked --test chargement_f4 -- --ignored --nocapture
```

## 4. Tests ajoutés et validation

- `crates/fanal-world/src/world.rs::tests::stream_autour_charge_deux_centres_eloignes_et_decharge_les_anciens` :
  deux centres à 40 chunks ; colonnes des deux centres prêtes, total borné par la
  réunion des deux rayons ; dédoublonnage de deux centres dans le même chunk et
  déchargement des colonnes du centre parti.
- `tests/chargement_f4.rs` (3 tests actifs, 1 outil ignoré) :
  - `hote_charge_autour_de_deux_joueurs_eloignes_et_decharge_apres_depart` : hôte
    réel, joueur 1 à 10 chunks, immobile avant le chargement de sa colonne, colonne
    lointaine égale au terrain généré (`gen.column`), avancée avec son entrée une fois
    prête, colonnes déchargées après `retirer_joueur_reseau` ;
  - `profil_eloigne_est_charge_a_l_accueil_et_le_joueur_tient_debout` : profil F3
    loin de l'hôte → `accueillir_joueur_reseau` applique la position, `pas_distant`
    ne simule pas dans le vide, puis la colonne se charge et le joueur reste au sol
    sur le relief ;
  - `solo_et_invite_gardent_un_seul_rayon_de_chargement` : solo = un seul rayon,
    aucun chargement lointain ; invité = un centre ; hôte = centres bornés par
    `MAX_JOUEURS`.
- **Validation locale (31 décembre 2026)** :
  - `cargo fmt --all -- --check` : code 0 ;
  - `cargo check --workspace --locked --all-targets` et `--features robot` : code 0 ;
  - `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` (std et
    `robot`) : code 0 ;
  - `python3 outils/verifier-serveur.py` : code 0 ; `python3 outils/site/verifier.py` :
    code 0 ;
  - **274 tests actifs verts** en std et en `robot` (0 échec, 6 ignorés), par
    sous-ensembles `--test-threads=1` : lib `fanal` 107, client 23, `fanal-core` 19,
    launcher 23, `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14,
    intégrations 28 : `meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6,
    `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés),
    `serveur_dedie` 5, `chargement_f4` 3 (+1 ignoré) ; 1 ignoré `bench_monde`.

## 5. Limites

- **Même rayon pour tous** : le rayon vient des réglages du client hôte
  (`Settings.radius`, 5 à 18) ou de `--rayon` du serveur (2 à 18) ; le protocole V2
  n'a pas de distance par joueur.
- **Rayon prêt** : `ready`, `charge` et l'écran de chargement restent ceux du centre
  principal ; les autres joueurs chargent en parallèle dans le même ordre fusionné.
- **Coût** : jusqu'à 4× celui du solo quand les joueurs sont éloignés (colonnes,
  mémoire, temps de chargement initial) ; les joueurs proches partagent leurs
  colonnes. La mesure est CPU sans rendu ; ni GPU, ni FPS, ni Windows local.
- **Attente au chargement** : un joueur distant dont la colonne n'est pas prête n'est
  pas simulé ; à l'arrivée d'une connexion lointaine, ce délai correspond au
  chargement de son rayon.
- **Pas de transfert de chunks** : l'invité régénère son monde avec la graine
  (inchangé, lot F5).
- **Créatures et Léviathan** : ils prennent toujours l'hôte pour cible (constat B6 de
  l'audit, hors F4).
- **Déchargement** : une colonne en vol (`Wait`, `Lighting`) n'est pas retirée lors
  d'un départ ; elle l'est au tour suivant, une fois sa tâche terminée (vérifié par
  les tests).
- **Tests réels** : pas de deux clients graphiques ni de deux machines dans la VM ;
  les tests F4 sont unitaires et d'intégration headless (réseau en boucle locale pour
  les tests existants).

## 6. Suite

F5 (synchronisation des chunks et des instantanés, mesurée), puis F6 (déconnexion,
reconnexion, robustesse réseau), G1–G3 (sauvegardes), H/I (benchmarks et charge),
J/K/L (qualité, configuration, CI/distribution), M1 (validation finale).
