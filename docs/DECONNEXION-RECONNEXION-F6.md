# Déconnexion, reconnexion et robustesse réseau — lot F6

Lot F6 de la feuille de route autonome, validé le 31 décembre 2026. Objectif : traiter
les points laissés ouverts par `docs/AUDIT-RESEAU-F1.md` §3 et `docs/JOUEURS-PERSISTANTS-F3.md`
(plafond de `buf_out` TCP, délai d'inactivité des clients accueillis, reconnexion avec
reprise, tests locaux de robustesse) **sans modifier le protocole V2 ni les formats de
sauvegarde**.

## 1. Décisions

- **Protocole V2 strictement inchangé** : `VERSION_PROTOCOLE = 2`, mêmes messages et
  mêmes JSON (`Bonjour` ne porte toujours que `nom`, `udp`, `proto`). Aucun jeton ni
  identité opaque n'est ajouté. Justification : une identité opaque demanderait un
  champ protocole (évolution V2 → V3) et une authentification, hors périmètre d'un petit
  serveur coopératif sans compte ; l'identité existante dérivée du nom (F3,
  `identite_depuis_nom`, UUID v5 déterministe) suffit pour retrouver le profil
  `joueurs/<uuid>.json` à la reconnexion.
- **Reconnexion avec reprise** : un invité qui se reconnecte avec le même nom obtient un
  nouveau numéro de joueur mais l'hôte recharge son profil (sac, équipement, santé,
  faim, souffle, fanal, morts, position, orientation) via `accueillir_joueur_reseau` ;
  `colonnes_synchronisees` est vidé pour ce numéro, donc les blocs modifiés de sa zone
  sont renvoyés (`Bienvenue.modifs` et/ou `Bloc`/`Blocs`). Les entrées en attente de
  l'ancien occupant sont oubliées.
- **Limites assumées** : pas de secret ni de jeton (un homonyme ou un client malveillant
  peut reprendre le profil d'un autre nom ; deux homonymes partagent un profil) ; un
  changement de nom crée un nouveau profil ; le nom affiché dans l'interface locale de
  l'invité reste « Joueur » (`app.rs`, inchangé) ; un serveur dédié garde le joueur 0
  placeholder dans `Meta` (décision G1).

## 2. Changements de code

### `src/reseau.rs` — transport

- `DELAI_INACTIVITE = 30 s` : un invité **accueilli** (`f.id.is_some()`) sans activité
  depuis plus de 30 s reçoit `Ferme { raison: "Déconnecté pour inactivité." }` puis est
  fermé proprement (`EvtHote::Deconnexion`, donc sauvegarde du profil par
  `SessionHote`). L'activité est : octets TCP lus, paquet UDP légitime (même source
  apprise que `f.udp`), acceptation du `Bonjour`. Les clients non encore accueillis
  restent soumis au délai `Bonjour` de 2 s existant. Un client actif (entrées UDP ou
  TCP régulières) n'est jamais fermé.
- `PLAFOND_BUF_OUT = 1 Mio` : `pousser_sortie(f, t, plafond)` ajoute une trame au
  tampon d'envoi TCP d'un client sauf si le tampon **non vide** dépasserait le plafond ;
  dans ce cas le client est marqué `sature` et fermé sans bloquer les autres (les
  messages suivants pour lui sont ignorés par `CmdHote::Envoyer`, `diffuser_etat`,
  `CmdHote::Etat` et `EtatsPour`). Une trame seule plus grande que le plafond reste
  acceptée quand le tampon est vide (une trame valide fait au plus 16 Mio, notamment un
  `Bienvenue` volumineux).
- Côté **invité** (`client(...)`) : même plafond `PLAFOND_BUF_OUT` sur `buf_out` TCP ;
  si l'hôte ne lit plus et que le tampon dépasserait le plafond, l'invité émet
  `EvtInvite::Ferme("Connexion perdue : tampon d'envoi saturé.")` et s'arrête.
- **Correctif de fin TCP** : une fin de flux (`Ok(0)`) n'est plus signalée avant le
  traitement des trames déjà lues ; le client draine le TCP, applique un éventuel
  `Ferme` motivé (inactivité, arrêt de l'hôte) puis seulement émet le message générique
  « L'hôte a fermé la partie. ». Sans ce correctif, la raison d'un `Ferme` écrit juste
  avant la fermeture pouvait être perdue (course détectée par le test d'inactivité).
- Refactor interne : `ContexteHote { evts, nom, port, stats, delai_inactivite,
  plafond_buf_out }` et `serveur_avec(tcp, udp, cmd, ctx)` ; `serveur(...)` délègue avec
  les constantes de production. `diffuser_etat` reçoit le plafond. Aucun changement de
  trame, de message ni de JSON.

### `src/session.rs` — orchestrateur de l'hôte

- À `EvtHote::Connexion` : `self.entrees.retain(|(j, _)| *j != id as usize)` pour
  qu'une entrée en attente de l'ancien occupant d'un numéro ne s'applique pas au nouveau
  venu.
- À `EvtHote::Deconnexion` : purge des entrées en attente du joueur déconnecté
  (`self.entrees.retain`), en plus de `colonnes_synchronisees` déjà vidé depuis F5.
- `EvtHote::Entree` est ignoré si `g.role != RoleJeu::Hote` ou `!g.actif(id)` (entrée
  tardive d'un joueur déconnecté ou d'un numéro inactif).

### `src/profil_joueur.rs` — reprise sans chute imaginaire

- `ProfilJoueur::appliquer_a` remet `pl.peak = pos.y`, `pl.ground = false` et
  `pl.smooth_y = 0.0` quand il applique une position finie. Le joueur est créé à
  l'accueil près de l'hôte (souvent en hauteur) puis téléporté à la position du profil :
  sans cette remise à zéro, `Player.peak` restait à la hauteur d'accueil et le premier
  pas simulé produisait un `Ev::Land` de plusieurs blocs (« Une chute de trop. »),
  pouvant tuer un invité à la reconnexion. Bug réel découvert par le test d'intégration
  F6 (échec intermittent selon que l'invité avait ou non déjà atterri à l'accueil).

### `crates/fanal-client/src/app.rs` — signe de vie pendant le chargement

- Dans `tick_chargement`, un invité envoie chaque image un
  `EntreeJoueur::default()` (`inv.envoyer_entree(self.id_invite, ...)`), comme pendant
  le jeu : sans cela, un chargement de monde de plus de 30 s (génération de colonnes
  lointaines, VM lente) serait fermé par le délai d'inactivité de l'hôte. Aucun
  changement de protocole (même message `EntreeUdp`/`Entree` existant).

### Inchangés volontairement

`src/etat_partie.rs` (`Meta`, `monde.json` 52 clés), régions `FANALRG1`, format
`joueurs/<uuid>.json`, protocole V2 (`VERSION_PROTOCOLE = 2`, messages et JSON),
`src/serveur.rs`, shaders, contrôles, gameplay, simulation solo, `Globals`.

## 3. Tests ajoutés (4 actifs)

- `src/reseau.rs::tests::client_inactif_ferme_apres_delai_et_activite_le_garde_en_vie` :
  vrai serveur avec délai réduit (450 ms) ; un invité qui envoie ses entrées pendant
  3 × le délai n'est pas fermé ; sans trafic, il reçoit `Ferme` avec une raison
  d'inactivité, `EvtHote::Deconnexion` est émis et la place est libérée.
- `src/reseau.rs::tests::client_lent_sature_buf_out_et_est_ferme` : plafond réduit
  (16 Kio) ; un client TCP brut qui ne lit pas sature `buf_out` et est fermé ; un second
  invité normal continue de jouer et de recevoir ses trames ; la saturation est
  comptée par les statistiques.
- `src/reseau.rs::tests::trames_partielles_reassemblees_et_coupure_en_cours_de_trame` :
  `Bonjour` puis entrée de repli TCP tronqués en morceaux et réassemblés sans perte
  (rien n'est interprété avant la trame complète) ; coupure brutale au milieu d'une
  trame : place libérée proprement et nouvel invité accueilli.
- `tests/reseau_f6.rs::reconnexion_avec_un_autre_numero_reprend_profil_et_zone` :
  hôte réel, invités `Alpha`, `Beta`, `Gamma` en boucle locale ; `Alpha` reçoit le bloc
  modifié de sa zone lointaine, est coupé brutalement (`drop`), son profil est écrit à
  la déconnexion, puis il se reconnecte avec le même nom et reçoit le numéro 3 (seule
  place restante) ; vérifie le sac, la santé, la faim, les morts, la position, le bloc
  modifié renvoyé (`Bienvenue.modifs`/`Bloc`) et l'instantané à 4 joueurs. Le test
  vérifie aussi implicitement qu'aucune chute imaginaire ne tue `Alpha` à la reprise.
  Relancé 6 fois de suite en `--features robot` : 6/6 verts.

Les tests F1–F5 restent verts sans modification de leurs assertions. Aucun test ignoré
n'a été activé ni supprimé.

## 4. Validation locale (31 décembre 2026)

- `cargo fmt --all -- --check` : code 0.
- `cargo check --workspace --locked --all-targets` (std et `--features robot`) : code 0.
- `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` (std et
  robot) : code 0.
- `python3 outils/verifier-serveur.py` : code 0 (graphe serveur sans dépendance
  graphique/audio réelle).
- `python3 outils/site/verifier.py` : code 0.
- Tests par sous-ensembles (`--test-threads=1`), **std et robot** : **284 actifs
  verts, 0 échec, 7 ignorés** :
  - lib `fanal` 114 + client 23 ; `fanal-core` 19, launcher 23, `fanal-protocol` 53,
    `fanal-render` 7, `fanal-world` 14 ;
  - intégrations : `meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6,
    `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés),
    `serveur_dedie` 5, `chargement_f4` 3 (+1 ignoré), `synchro_f5` 2 (+1 ignoré),
    `reseau_f6` 1 ;
  - ignorés : 2+2 sauvegardes, `bench_monde`, `bench_chargement_multi_centres`,
    `bench_synchro_f5`.

## 5. Limites et non-vérifié

- Identité dérivée du nom : homonymes partagent un profil, pas de secret ni de jeton ;
  pas d'authentification. Le protocole V2 reste inchangé.
- Le délai d'inactivité de 30 s et le plafond de 1 Mio sont des constantes de
  production ; les tests les réduisent (450 ms, 16 Kio) pour rester rapides. Un
  chargement client de plus de 30 s est couvert par le signe de vie de `tick_chargement`,
  mais aucun test d'intégration ne simule 30 s réelles.
- Pas de GPU, d'écran, d'audio, de Windows, d'UPnP réel ni de deux machines dans la VM :
  ces scénarios restent non exécutés localement. Les essais de robustesse sont locaux
  (boucle locale, threads réels, sockets réels).
- La saturation teste le plafond du serveur et son non-blocage ; le débit réel sur une
  liaison lente n'est pas mesuré (pas de banc réseau F6 dédié).

## 6. Fichiers touchés

- Nouveaux : `tests/reseau_f6.rs`, `docs/DECONNEXION-RECONNEXION-F6.md`.
- Modifiés : `src/reseau.rs`, `src/session.rs`, `src/profil_joueur.rs`,
  `crates/fanal-client/src/app.rs`, `docs/ARCHITECTURE.md`,
  `docs/PROGRESSION-AUTONOME.md`, `docs/ROADMAP-AUTONOME.md`,
  `docs/REPRISE-AUTONOME.md`.

## 7. Suite

Prochain lot : **G1 — audit des sauvegardes et politique de version** (fixtures G2,
écriture robuste et mesure G3, retrait éventuel du joueur 0 placeholder du serveur dédié).
