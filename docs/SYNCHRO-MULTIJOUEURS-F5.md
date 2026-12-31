# Synchronisation des chunks et des instantanés — lot F5

Date : 31 décembre 2026. Branche `freebuff/0ceeca78f8d957b64a5c1200`, base F4 (`0075c59`,
au-dessus de v1.7.1 `71df6fe`). Suite de F1 (audit réseau), F2 (validations), F3
(profils persistants) et F4 (chargement autour de plusieurs joueurs).

## 1. Objectif et constat

Les mesures P2 (`docs/PERFORMANCES-MULTIJOUEUR.md`) donnaient un instantané complet
d'environ 31 356 octets à 4 joueurs (90,5 µs de sérialisation P50, 919 Kio/s par invité
à 30 Hz) et un `Game::blocs_modifies()` qui balaie toutes les colonnes modifiées
chargées (11,8 à 21,2 ms pour une colonne). L'audit réseau F1 et l'audit
d'architecture multijoueur relevaient trois écarts :

1. **Blocs modifiés (chunks)** : à l'accueil, `Bienvenue.modifs` contenait
   `g.blocs_modifies()`, c'est-à-dire **toutes** les colonnes modifiées chargées sur
   l'hôte, même celles des autres zones. Inverse : un invité dont la zone lointaine
   n'était pas encore chargée sur l'hôte (profil F3 lointain ou déplacement) ne
   recevait jamais les blocs modifiés de cette zone, puisque rien n'est renvoyé après
   l'accueil.
2. **Instantanés** : `Hote::envoyer_etat(&g.etat_reseau())` diffusait le **même**
   instantané complet à tous les invités : créatures (< 90 blocs, 64 max) et objets
   au sol (< 48 blocs, 96 max) de l'ensemble des joueurs actifs, conteneurs ouverts
   par n'importe qui. Un invité recevait donc les entités des zones des autres.
3. **Ordre des instantanés** : le transport (`Invite`) filtrait déjà les ticks
   anciens et doublons, mais `Game::appliquer_etat` appliquait sans garde-fou côté
   simulation ; `App` mettait à jour sa référence dès réception.

But F5 : mesurer d'abord, puis synchroniser les blocs modifiés par zone de joueur et
filtrer les instantanés par invité, avec un garde-fou d'ordre dans `Game`, **sans
changer le protocole V2** (`VERSION_PROTOCOLE = 2`, mêmes messages, mêmes trames,
même JSON `EtatReseau` à 25 clés) ni les formats de sauvegarde (`monde.json` 52 clés,
`FANALRG1`, `joueurs/<uuid>.json`), les shaders, les contrôles ou le gameplay.

## 2. Changements

### 2.1 `src/game.rs`

- `blocs_colonne(cx, cz)` factorise la lecture d'une colonne modifiée prête dans le
  cache `diff` (même ordre y, z, x que `blocs_modifies_reference`) ;
  `blocs_modifies()` garde le même résultat et le même ordre.
- `colonnes_modifiees_autour(pos, rayon)` retourne les colonnes modifiées `Lit`
  dans le rayon `rayon` (chunks) autour de `pos`, avec la convention de `World` :
  `dx² + dz² <= rayon²`, `rayon = g.world.radius` (même rayon pour tous, réglage
  existant). `blocs_modifies_autour(pos, rayon)` en donne la liste de blocs.
- `construire_etat_reseau(pour: Option<usize>)` :
  - pour un invité actif (`Some(i)`), les créatures et les objets au sol sont filtrés
    sur la **position de ce joueur seul** (créatures < 90 blocs, 64 max ; objets
    < 48 blocs, 96 max), et les conteneurs sont **seulement ceux qu'il a ouverts** ;
  - `None` ou un joueur inactif garde le comportement complet d'avant (entités
    proches de tout joueur actif, conteneurs de tous les joueurs actifs) ;
  - les joueurs, les listes globales (`phares`, `chantiers`, `habites`, `troc`,
    `goals`, `flags`, `optiques`, `aubes`, `nefs`, etc.) et les `sons` ne changent
    pas ; le format JSON à 25 clés est identique.
- `etat_reseau()` (complet, inchangé), `etat_reseau_pour(id)` (un joueur) et
  `etats_reseau_pour(ids)` (un état par invité, **un seul** incrément de
  `tick_reseau` par émission, donc même tick pour tous).
- `recevoir_etat(&EtatReseau) -> bool` : garde-fou d'ordre dans la simulation, via
  `reseau::classer_instantane(self.dernier_tick_etat, e.tick)` (comparaison
  circulaire des ticks). Un tick égal ou ancien est ignoré et rend `false` ; un tick
  strictement plus récent est mémorisé dans `dernier_tick_etat` (champ privé non
  sauvegardé) puis appliqué. `appliquer_etat` reste l'application brute.

### 2.2 `src/session.rs`

- `colonnes_synchronisees: Vec<FxHashSet<(i32, i32)>>` : pour chaque joueur, les
  colonnes modifiées déjà envoyées.
- À la connexion (`EvtHote::Connexion`), `Bienvenue.modifs` ne contient plus que les
  blocs modifiés des colonnes chargées autour de l'invité (`colonnes_modifiees_autour`),
  et ces colonnes sont mémorisées.
- `synchroniser_colonnes(g)`, appelé à chaque `SessionHote::tick` : pour chaque
  invité accueilli et actif, envoie par les messages fiables existants
  `MessageHote::Bloc` (un bloc) ou `MessageHote::Blocs` (plusieurs) les colonnes
  modifiées nouvellement chargées autour de lui et pas encore synchronisées. Corrige
  le trou : une colonne lointaine chargée après l'accueil (ou lors d'un déplacement)
  part une seule fois, sans renvoi aux ticks suivants. L'ensemble est vidé à la
  déconnexion et à la reconnexion.
- À chaque émission d'instantané (30 Hz, `PERIODE_INSTANTANE = 0.033`) : sans invité
  accueilli, `envoyer_etat(&g.etat_reseau())` comme avant (les tests de session
  existants voient `etat_nb == 1`) ; sinon `envoyer_etats_pour(&g.etats_reseau_pour(&ids))`
  avec un état filtré par invité et un seul tick.

### 2.3 `src/reseau.rs`

- `Hote::envoyer_etats_pour(&[(u8, EtatReseau)])` ajoute `CmdHote::EtatsPour(Vec<(u8, EtatReseau)>)`
  au canal interne de l'hôte (aucun message réseau nouveau).
- `diffuser_etat(clients, udp, cible: Option<u8>, etat, stats)` factorise l'envoi
  existant (UDP si possible, repli TCP, TCP au-delà de 60 000 octets, compteurs
  `StatsReseau`, sérialisation mesurée par `serie_ns`) ; `CmdHote::Etat` l'appelle
  avec `cible = None`, `EtatsPour` une fois par invité avec `cible = Some(id)` et
  retour immédiat si la cible n'existe plus.
- `VERSION_PROTOCOLE` reste 2 ; `Bienvenue.modifs`, `Bloc`, `Blocs`, `EtatReseau` et
  leurs champs JSON sont inchangés.

### 2.4 `crates/fanal-client/src/app.rs`

- `EvtInvite::Etat(e)` appelle `g.recevoir_etat(&e)` ; la référence locale de
  l'invité (`reference_invite`) n'est mise à jour que si l'état est accepté.

### 2.5 Inchangés

`monde.json` (52 clés), régions `FANALRG1`, `joueurs/<uuid>.json`, protocole V2
(version, messages, JSON), `src/serveur.rs`, `src/etat_partie.rs`, shaders,
contrôles, gameplay, `Globals`, simulation solo.

## 3. Mesures avant/après

Banc reproductible : `tests/synchro_f5.rs::bench_synchro_f5` (ignoré par défaut),
release, VM Linux 4 cœurs, maillage désactivé, graine 7, rayon 2, 4 joueurs actifs
espacés de 64 chunks (4 × 64 chunks), 16 créatures et 24 objets au sol autour de
chacun, 200 itérations. « Avant » = un instantané complet diffusé à chacun des
3 invités (`etat_reseau()` × 3) ; « après » = la somme des 3 instantanés filtrés
(`etats_reseau_pour(&[1, 2, 3])`). Valeurs indicatives, boucle locale sans réseau
physique ni rendu :

| Mesure (par émission, 3 invités) | Avant | Après | Écart |
|---|---:|---:|---:|
| Octets JSON (3 invités) | 87 909 | 32 101 (10 710 / 10 701 / 10 690) | −63,5 % |
| Débit à 30 Hz | 2 575,5 Kio/s | 940,5 Kio/s | −63,5 % |
| Construction (µs) | 5,9 (1 état complet) | 5,1 (3 états filtrés) | ≈ égal |
| Sérialisation JSON (µs) | 44,7 (1 état) | 46,3 (3 états) | +1,6 µs |
| Créatures / objets par état | 64 / 96 | 16 / 24 chacun | filtré par invité |

L'octet et le débit baissent de 63,5 % dans ce scénario (chaque état ne porte plus
que les 16 créatures et 24 objets de sa zone). Le coût CPU ne baisse pas : sérialiser
3 états filtrés coûte environ le même temps qu'un état complet (44,7 → 46,3 µs), le
JSON gardant 25 champs par état ; le gain est réseau. Pour un seul invité ou des
joueurs proches, le gain en octets est plus faible (les zones se recouvrent).

Transferts de blocs modifiés (accueil `Bienvenue.modifs`) : 40 blocs modifiés dans
8 colonnes réparties dans les 4 zones :

| Mesure (accueil d'un invité, rayon 2) | Avant | Après | Écart |
|---|---:|---:|---:|
| Blocs dans `Bienvenue.modifs` | 40 | 10 | −75 % |
| Octets JSON | 1 216 | 311 | −74,4 % |
| Construction (µs) | 12,2 (`blocs_modifies`) | 2,3 (`blocs_modifies_autour`) | −81 % |
| Scan `colonnes_modifiees_autour` (µs/appel) | — | 0,5 | — |

Ici toutes les zones étaient déjà chargées sur l'hôte : le filtre par rayon de
l'invité suffit. Quand la zone d'un invité n'est pas encore chargée à l'accueil,
`Bienvenue.modifs` est vide pour elle et les blocs partent par `Bloc`/`Blocs` une fois
la colonne `Lit` (une seule fois par colonne, coût du scan 0,5 µs par tick et par
invité mesuré ici).

Fréquences : instantanés à 30 Hz (`PERIODE_INSTANTANE = 0.033`), un par invité ;
blocs modifiés à l'accueil (zone déjà chargée) puis une fois par colonne nouvellement
chargée autour d'un invité. Commande :

```bash
cargo test --release --locked --test synchro_f5 -- --ignored --nocapture
```

## 4. Tests ajoutés et validation

- `src/game.rs` (3 tests) :
  - `recevoir_etat_ignore_obsolete_et_doublon` : premier état accepté, doublon et
    ancien refusés sans écraser `time`, tick suivant accepté, passage
    `u32::MAX-1` → `u32::MAX` → `0` (comparaison circulaire), `appliquer_etat` brut ;
  - `instantanes_filtres_par_joueur_et_meme_tick` : 4 joueurs, 20 créatures et
    10 objets par zone, coffre ouvert par le joueur 1, fourneau par le joueur 2 ;
    instantané complet 64 créatures / 40 objets / 2 conteneurs ; `etats_reseau_pour`
    un seul tick, 4 joueurs, 20 créatures et 10 objets proches par invité, un seul
    conteneur (le sien, aucun pour le joueur 3), JSON à 25 clés ; joueur retiré
    (`retirer_joueur_reseau(1)`) → l'état retombe sur le comportement complet
    (60 créatures, 3 zones restantes) ;
  - `blocs_modifies_filtres_autour_d_une_position` : colonne modifiée proche
    retournée par `blocs_modifies_autour` et `colonnes_modifiees_autour` (une
    colonne), vide pour une position lointaine, même total que `blocs_modifies()`,
    rayon nul = colonne exacte.
- `src/reseau.rs` (1 test) :
  - `etats_par_joueur_vont_au_bon_invite` : deux vrais invités « Alpha » et « Beta »
    en boucle locale, `envoyer_etats_pour` avec un état distinct par invité ; chacun
    reçoit le sien et rien de l'autre (aucune fuite croisée).
- `tests/synchro_f5.rs` (2 tests actifs + 1 outil ignoré) :
  - `hote_synchronise_les_colonnes_d_une_zone_lointaine_apres_l_accueil` : bloc
    modifié sauvegardé dans une colonne lointaine, rouverte depuis `monde.json` ;
    l'invité au profil F3 lointain ne reçoit pas ce bloc dans `Bienvenue.modifs`
    (colonne pas encore chargée) mais le reçoit par `Bloc`/`Blocs` dès que l'hôte
    charge la colonne, puis aucun renvoi sur 80 ticks ;
  - `instantanes_filtres_par_joueur_envoyes_aux_invites` : deux invités réels
    « Alpha » et « Beta » à des zones éloignées, 4 créatures et 3 objets près de
    l'hôte, d'Alpha et de Beta ; chaque invité reçoit 3 joueurs, sa position, ses
    4 créatures et ses 3 objets, et aucune entité de la zone de l'autre ;
  - `bench_synchro_f5` (ignoré, outil de mesure manuel ci-dessus).
- **Validation locale (31 décembre 2026)** :
  - `cargo fmt --all -- --check` : code 0 ;
  - `cargo check --workspace --locked --all-targets` et `--features robot` : code 0 ;
  - `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` (std et
    `robot`) : code 0 ;
  - `python3 outils/verifier-serveur.py` : code 0 ; `python3 outils/site/verifier.py` :
    code 0 ;
  - **280 tests actifs verts** en std et en `robot` (0 échec, 7 ignorés), par
    sous-ensembles `--test-threads=1` : lib `fanal` 111, client 23, `fanal-core` 19,
    launcher 23, `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14,
    intégrations 30 : `meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6,
    `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés),
    `serveur_dedie` 5, `chargement_f4` 3 (+1 ignoré), `synchro_f5` 2 (+1 ignoré) ;
    ignorés : 2+2 sauvegardes, `bench_monde`, `bench_chargement_multi_centres`,
    `bench_synchro_f5`.

## 5. Limites

- **Pas de protocole delta ni binaire** : le protocole V2 et le JSON `EtatReseau`
  restent identiques (25 clés par état, listes globales et `sons` non filtrés). Le
  coût de sérialisation par état reste donc presque constant ; le gain mesuré est
  sur les octets réseau, pas sur le CPU.
- **Pas de transfert du terrain généré** : l'invité régénère son monde avec la
  graine ; seuls les blocs modifiés sont synchronisés (à l'accueil dans son rayon,
  puis une fois par colonne chargée autour de lui). Une colonne modifiée hors du
  rayon de l'invité ne lui est pas envoyée tant que sa zone n'est pas chargée autour
  de lui.
- **Même rayon pour tous** : le filtre utilise `g.world.radius` (réglages de l'hôte
  ou `--rayon`), le protocole V2 n'ayant pas de rayon par joueur.
- **Suivi en mémoire de session** : `colonnes_synchronisees` est vidé à la
  déconnexion/reconnexion ; une colonne déjà synchronisée n'est pas renvoyée si elle
  est déchargée puis rechargée (le monde de l'invité conserve ses modifications).
- **Non filtrés** : joueurs, listes globales de métadonnées et `sons` ; les
  conteneurs ne sont envoyés qu'à l'invité qui les a ouverts ; les créatures et le
  Léviathan prennent toujours l'hôte pour cible (constat B6, hors F5).
- **Mesures et tests réels** : boucle locale, un processus, sans GPU, sans écran,
  sans Windows, sans deux machines ni 4 invités graphiques simultanés ; les valeurs
  du banc sont indicatives (VM bruyante) et aucun FPS n'est mesuré.

## 6. Suite

F6 (déconnexion, reconnexion, robustesse réseau, plafond `buf_out`, inactivité,
identité opaque), puis G1–G3 (sauvegardes), H/I (benchmarks et charge), J/K/L
(qualité, configuration, CI/distribution), M1 (validation finale).
