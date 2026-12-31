# Journal de progression autonome — FANAL

Preuves concises des lots exécutés. Les logs complets restent hors dépôt (dans
`/tmp/fanal-mission/` de la session). Environnement de commande :

```bash
export PATH="$HOME/.cargo/bin:$PATH" \
  PKG_CONFIG_PATH="$HOME/.local/alsa-pc" \
  LD_LIBRARY_PATH="$HOME/.local/alsa/usr/lib/x86_64-linux-gnu"
```

## A0/A1 — Reprise et checkpoint F4 (30 décembre 2026)

- **État Git initial** : branche `freebuff/0ceeca78f8d957b64a5c1200`, HEAD
  `9605e8e4b3d1b398fedfc9fd95a022b47d4de4da` (P3.1-F3) ; 1 fichier modifié
  (`docs/ARCHITECTURE.md`), 1 non suivi (`docs/P31-F4-SEPARATION-CLIENT-SERVEUR.md`) ;
  index vide ; `git diff --check` code 0 ; aucun autre fichier non suivi.
- **Contenu relu** : diff `docs/ARCHITECTURE.md` (3 insertions, 2 suppressions), document F4
  (1088 lignes, 26 sections). Aucun code de production concerné.
- **Commit local** : `d693c6a` — « Documente la séparation client/serveur (P3.1-F4) »,
  2 fichiers, 1091 insertions, 2 suppressions. Aucun push.
- **Outils** : Rust 1.101.0 ; `rustfmt` 1.12.0 et `clippy` 0.1.101 installés via
  `rustup component add rustfmt clippy` (composants de la chaîne locale).

## A2 — Baseline (en cours)

- `cargo fetch --locked` : code 0 (dépendances téléchargées depuis le registre).
- `cargo check --workspace --locked --all-targets` (avec F5 déjà appliqué) :
  code 0, 18,33 s, aucun avertissement.
- Tests de référence initiaux (avant mission) : 242 actifs, 5 ignorés.

## P3.1-F5 — Compteurs neutres et imports du serveur — VALIDE

- **Objectif** : retirer `serveur.rs` des modules `audio`, `render`, `lancement`.
- **Fichiers modifiés** : `crates/fanal-core/src/compteurs.rs` (nouveau, 4 compteurs
  `AtomicU32` : `instances_creees/instance_creee`, `moteurs_crees/moteur_cree`,
  `sorties_ouvertes/sortie_ouverte`, `fenetres_creees/fenetre_creee`),
  `crates/fanal-core/src/lib.rs` (module + doc), `src/compteurs.rs` (nouveau module de
  compatibilité et réexports), `src/lib.rs` (déclaration + doc),
  `src/render.rs`, `src/audio.rs`, `src/lancement.rs` (statiques supprimées, réexports
  des anciens chemins, incréments via `crate::compteurs`), `src/serveur.rs` (imports
  `audio`/`lancement`/`render` retirés ; usage de `crate::compteurs`).
- **Texte du bilan** : inchangé (`Renderer … instance(s), … moteur(s) · audio … sortie(s) ·
  fenêtre … boucle(s)`).
- **Commandes et résultats** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo clippy --workspace --locked --all-targets -- -D warnings` : code 0.
  - `cargo test --locked -p fanal-core` : code 0, 19 passed, 0 failed.
  - `cargo test --locked --test serveur_dedie` : code 0, 4 passed, 0 failed (15,00 s).
  - `cargo test --locked --lib compteurs` : code 0, 1 passed (`compteurs::tests::…`).
- **Graphe** : `serveur.rs` n'importe plus `audio`/`render`/`lancement` (contrôle par
  lecture des imports) ; aucun autre changement de dépendance.
- **Limites** : pas de nouvelle mesure d'exécution headless dans ce lot (les tests
  `serveur_dedie` couvrent création, sauvegarde, rechargement et deux invités).
- **Commit local** : `fed59848c0d0144b4c27a0d62e609cf46050e77a` — « Neutralise les compteurs de
  diagnostic du serveur (P3.1-F5) », 8 fichiers, 136 insertions, 43 suppressions.
  Aucun push.
- **Prochain lot** : P3.1-F6.

## P3.1-F6 — Frontière de présentation de `Game` — VALIDE

- **Objectif** : sortir caméra, trame visuelle et géométrie de modèle de `game.rs`,
  `nef.rs` et `carnet.rs` vers un module de vue temporaire `src/vue.rs`.
- **Fichiers** : `src/vue.rs` (nouveau : `camera`, `frame`, `drop_geo`, `hand`,
  `held_key`, `nef_geo`, `album_preparer`, 1 test CPU), `src/game.rs` (méthodes retirées,
  import `render` retiré, `journaliser`/`part_geo`/`select_geo` `pub(crate)`),
  `src/nef.rs` (`nef_geo` retiré, import `render` retiré, `Nef.dirty` `pub(crate)`,
  imports `EInst`/`Mat4` retirés), `src/carnet.rs` (`album_preparer` retiré),
  `src/app.rs` (2 appels `vue::frame`, 1 `vue::album_preparer`), `src/tools.rs`
  (1 appel `vue::frame`), `src/lib.rs` (`pub mod vue`).
- **Comportement** : corps, formules, ordre des transferts GPU et géométries identiques ;
  aucun changement de protocole, sauvegarde, shader, contrôle ou gameplay.
- **Commandes et résultats** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo check --workspace --locked --all-targets` : code 0.
  - `cargo check --workspace --locked --all-targets --features robot` : code 0.
  - `cargo test --workspace --locked` : code 0, 245 actifs (113 lib `fanal`, 19
    `fanal-core`, 1 `meta_p31f3`, 11 `monde_p31c4`, 6 `protocole`, 1+2 ignorés C3,
    1+2 ignorés C4, 4 `serveur_dedie`, 23 launcher, 53 protocol, 13 world, 0+1 ignoré
    bench), 0 échec, 5 ignorés.
  - `cargo test --workspace --locked --features robot` : code 0, mêmes comptes.
  - `cargo clippy --workspace --locked --all-targets -- -D warnings` : code 0.
- **Graphe** : imports directs de `render` : 8 → 5 (`app`, `lancement`, `tests`,
  `tools`, `vue`) ; `game`, `nef`, `carnet`, `serveur` n'en ont plus.
- **Limites** : aucune exécution graphique (pas de GPU/écran) ; la trame visuelle n'est
  pas testable sans `Renderer` ; seul `camera` est caractérisé en CPU. Les tests
  `*_geo` existants restent verts.
- **Commit local** : `58939cce79529a0b573295465d285c910bc707bd` — « Sort la présentation
  de Game vers le module vue (P3.1-F6) », 7 fichiers, 525 insertions, 460 suppressions.
  Aucun push.
- **Prochain lot** : P3.1-G1.

## P3.1-G1/G2 — Extraction de `fanal-render` — VALIDE

- **Objectif** : créer la crate de rendu sans dépendance vers `fanal`, avec
  réexports de compatibilité.
- **Inventaire G1** : `src/render.rs` et `src/textures.rs` ne dépendent que de
  `fanal-world` (`blocks`, `gen`, `mesh`, `world`, `noise`), `fanal-core`
  (`geometrie_types`, `env`, `compteurs`), `wgpu`, `glam`, `bytemuck`, `rustc-hash`,
  `png`, `pollster` ; 8 shaders WGSL embarqués ; aucun test avant G3.
- **Changements** : `crates/fanal-render/{Cargo.toml, src/lib.rs, src/render.rs,
  src/textures.rs, src/shaders/*.wgsl}` ; `Cargo.toml` racine (membre + dépendance +
  feature `robot` déléguée) ; `Cargo.lock` (+15 lignes uniquement) ; `src/render.rs` et
  `src/textures.rs` deviennent des réexports de compatibilité. Shaders déplacés à
  contenu identique (SHA-256 avant/après égaux). Feature `robot` propre à
  `fanal-render`, lints Clippy `too_many_arguments = "allow"` repris.
- **Commandes et résultats** :
  - `cargo check -p fanal-render --locked` : code 0.
  - `cargo check --workspace --locked --all-targets` (std et `robot`) : code 0.
  - `cargo clippy --workspace --locked --all-targets -- -D warnings` (std et `robot`) :
    code 0.
  - `cargo test --workspace --locked` (std et `robot`) : 245 actifs, 0 échec, 5 ignorés.
  - `cargo tree -p fanal-render --locked` : aucun `fanal`, `winit`, `cpal`, `alsa-sys`.
- **Limites** : aucun rendu réel (pas de GPU) ; `fanal-server` reste lié via `fanal`.
- **Commit local** : `855425e6e9d1fffc0dd9dba0dedd928313ca9694` — « Extrait le rendu
  dans la crate fanal-render (P3.1-G1/G2) », 19 fichiers, 4916 insertions,
  4756 suppressions. Aucun push.
- **Prochain lot** : P3.1-G3.

## P3.1-G3 — Tests CPU du rendu extrait et validation graphique — VALIDE

- **Tests ajoutés** dans `crates/fanal-render` : `camera_dir_et_vue_deterministes`,
  `globals_layout_gpu` (960 o, alignement 16, décalages `offset_of!`), `png_aller_retour_et_reduction`,
  `mips_deterministes_et_dimensions`, `texel_borne_et_periodique`.
- **Document** : `docs/VALIDATION-GRAPHIQUE.md` (prérequis, commandes, 15 scénarios
  client, scénarios robot CI, protocole de mesure, cases NON EXÉCUTÉ).
- **Commandes et résultats** : `cargo test -p fanal-render --locked` 5 passés (0,26 s) ;
  `cargo fmt --all -- --check`, check workspace (std/robot), clippy workspace
  (std/robot) : code 0 ; `cargo test --workspace --locked` et `--features robot` :
  250 actifs, 0 échec, 5 ignorés.
- **Limites** : aucun test GPU/visuel/Windows ; document de validation fourni.
- **Commit local** : `43286187909ccad73635e44b4b4359f8d6990c5d` — « Ajoute les tests CPU
  du rendu extrait et la validation graphique (P3.1-G3) », 5 fichiers. Aucun push.
- **Prochain lot** : P3.1-H1.

## P3.1-H0 — Progression du carnet et géométrie CPU découplée — VALIDE

- **Objectif** : retirer les dépendances de la simulation vers le carnet UI et les
  textures avant l'extraction du client.
- **Changements** : `src/etapes.rs` (`CASE`, `PAS`, `ORDRE`, drapeaux, `Game::{flag, done,
  pas_actif, goal, carnet_step, reveal}` + test `carnet_sans_ruines_masque_les_etapes_
  impossibles`) ; `carnet` réexporte les constantes et ne garde que le panneau ;
  `hameaux::troc` (`impl BagUi`) déplacé dans `inv.rs` avec `VOIR_PHARE`, `VOIR_EPAVE`,
  `paroles` rendus publics ; `src/icones.rs` reçoit `models::{icon, iso}` ; `models`
  n'importe plus `textures` ; modules de simulation passés à `crate::etapes::<drapeau>`.
- **Validation** : `cargo fmt --all -- --check` 0 ; check workspace (std + robot) 0 ;
  clippy workspace (std + robot) 0 ; tests workspace std et robot : 250 passés,
  0 échec, 5 ignorés.
- **Limite** : `models`/`sculpt` restent dans `fanal` (CPU) ; aucun test visuel.
- **Commit local** : `a289fc43ffe5ef24c65f2f620b3e0be708fc295b` — « Isole la progression et
  découple la géométrie des textures (P3.1-H0) », 15 fichiers. Aucun push.

## P3.1-H1/H2 — Préparation et extraction de `fanal-client` — VALIDE

- **H1 (inventaire)** : frontière client = `app`, `audio`, `carnet` (panneau), `carte`,
  `chargement`, `credits`, `font`, `icones`, `input`, `inv`, `lancement`, `touches`, `ui`,
  `vue`, `main.rs`, `tests`/`tools` (`robot`) ; `models`/`sculpt` et méthodes `*_geo`
  restent dans `fanal` (CPU sans dépendance graphique). Décisions et matrice complète :
  `docs/P31-H1-H2-FANAL-CLIENT.md`.
- **H2 (mise en œuvre)** : crate `crates/fanal-client` (lib + `[[bin]] fanal`), 16 modules
  déplacés par `git mv`, 462 chemins `crate::…` réécrits, `src/render.rs` et
  `src/textures.rs` (réexports) supprimés, visibilités élargies (`Game::{libelles,
  journaliser, part_geo, select_geo}`, `Nef::{dirty, mesh}`), shims `fanal-core` limités à
  `fanal`/`fanal-core`, test `tests_compat` dans `fanal-client`, `Cargo.toml` racine
  (membre client, `default-members = [".", "crates/fanal-client"]`, retrait de
  `fanal-render`, `wgpu`, `winit`, `cpal`, `pollster`, `png`, `flate2`), `Cargo.lock`
  (+paquet `fanal-client`, dépendances de `fanal` réduites, aucune version tierce
  changée). Outillage : `launcher/src/ui.rs` → `crates/fanal-client/src/font.rs`,
  `include!` d'`icone_fenetre.rs` ajusté, `outils/site/{police,verifier}.py` mis à jour.
- **Validation** : fmt 0 ; check workspace std + robot 0 ; clippy workspace std + robot
  0 ; tests workspace std et robot 250 passés, 0 échec, 5 ignorés ; `cargo tree -p fanal
  --locked --depth 1` = `bytemuck`, `fanal-core`, `fanal-protocol`, `fanal-world`, `glam`,
  `rustc-hash`, `serde`, `serde_json` ; `cargo tree -p fanal -i wgpu|winit|cpal|alsa-sys|
  fanal-render` → code 101 ; site : 127 glyphes, OK.
- **Commit local** : `3b6968ec910d55d84b7e0a25a4645da7f170cc02` — « Extrait le client
  graphique dans la crate fanal-client (P3.1-H2) », 32 fichiers. Aucun push.
- **Limites** : client non exécuté (pas de GPU/écran/audio) ; Windows non testé.

## P3.2-A/B/C — Serveur indépendant : graphe, binaire, exécution headless — VALIDE

- **P3.2-A (graphe)** : `cargo tree -p fanal --locked -i wgpu|winit|cpal|alsa-sys|
  fanal-render` → code 101 ; le paquet `fanal` (simulation + monde + protocole +
  serveur) n'a plus aucune dépendance graphique ni audio réelle.
- **P3.2-B (binaire)** : `env -u PKG_CONFIG_PATH -u LD_LIBRARY_PATH cargo build
  --release --locked --bin fanal-server` → code 0 en 17,35 s sans ALSA ; binaire
  **2 566 128 octets** ; `ldd` : `linux-vdso`, `libgcc_s`, `libm`, `libc`, `ld-linux`
  seulement ; `nm -C` : 0 symbole `wgpu|winit|cpal|alsa` ; `strings` : 0 ligne ; build
  release par défaut (client + serveur via `default-members`) : code 0 en 91 s, `fanal`
  = **14 563 664 octets**.
- **P3.2-C (exécution)** : création headless réelle (`--creer --graine h2 --port 0
  --sans-upnp --duree 3`, sans `DISPLAY`/`WAYLAND_DISPLAY`/ALSA) → code 0, 359 ticks en
  3,00 s (119,7 TPS, 0 sauté), sauvegarde 172,9 ms, 577 colonnes, 0 maillée, compteurs
  `Renderer 0/0, audio 0, fenêtre 0`, RSS max 259,2 Mio ; rechargement 3 s → code 0,
  359 ticks (119,7 TPS), sauvegarde 178,3 ms, RSS max 258,5 Mio ; `--aide` OK ; tests
  `serveur_dedie` 4 passés dans la suite workspace.
- **Limites** : `models`/`sculpt`/`*_geo` restent compilés dans `fanal` (CPU) ; client
  non exécuté graphiquement ; Windows non testé ; mesures sur VM 4 vCPU chargée.
- **Prochain lot** : Phase F1 — audit réseau réel, puis F2.

## L1a — Verrou automatique du graphe serveur — VALIDE (partiel L1)

- **Objectif** : empêcher le retour accidentel de `wgpu`, `winit`, `cpal`, `alsa-sys`,
  `fanal-render`, `png` ou `pollster` dans le graphe de `fanal`.
- **Changements** : `outils/verifier-serveur.py` interroge `cargo tree -p fanal --locked
  --prefix none` (graphe Cargo réel, pas une recherche textuelle) et échoue si une caisse
  interdite est présente ; étape « Serveur sans dépendance graphique » ajoutée au job
  `qualite` de `.github/workflows/ci.yml`.
- **Validation locale** : `python3 outils/verifier-serveur.py` → code 0 (25 paquets,
  interdits absents). `outils/site/verifier.py` → code 0 (127 glyphes). Exécution distante de la
  CI non vérifiée (pas d'accès GitHub).
- **Reste L1** : scripts de build/paquets et validation YAML complète des workflows.

## Release v1.7.0 — préparation et publication (30 décembre 2026)

- **Fusion `origin/main`** (`6c58a34`) dans la branche : conflits `app.rs` et `game.rs`
  résolus en gardant HEAD (le patch v1.6.0 de main est identique à `182aa75`) ; apporte
  `versions.json` 1.6.0 et le correctif README. Commit `af529c4`.
- **Préparation** (`3ffba73`) : paquet racine et `fanal-client` en **1.7.0** (`Cargo.lock`
  local uniquement), `crates/fanal-client/build.rs` pour la ressource d'icône Windows
  (`../../outils/paquets/icone.ressource.rs`), `VERSIONS.md`, `actualites.json` et
  `outils/paquets/notes.md` pour v1.7.0, tests de version par défaut alignés sur 1.7.0.
- **Validation locale** : `cargo fmt --all -- --check` 0 ; `cargo check --workspace --locked
  --all-targets` 0 ; tests workspace livré et `--features robot` : 250 passés, 0 échec,
  5 ignorés (std et robot) ; Clippy livré et robot 0 ; `outils/verifier-serveur.py` 0 ;
  `outils/site/verifier.py` 0 ; `cargo build --release --locked` 0 (`fanal` 14 564 568 o,
  `fanal-server` 2 566 168 o).
- **Publication** : branche `freebuff/0ceeca78f8d957b64a5c1200` poussée ; `main` et tag
  `v1.7.0` avancés à `3ffba73` via l'API GitHub (le push git CLI n'a pas d'identifiants) ;
  le tag a déclenché le workflow `Paquets` (run 52797602444).
- **Correctif CI** : le nom d'étape non quoté `Tests sans GPU (workspace : ...)` en
  `ci.yml#L78` rendait le workflow invalide (échec au démarrage, 0 job) ; nom quoté et
  workflows validés avec PyYAML. Les runs CI des 16:53 et 17:00 sur la branche/tag
  restent des échecs de démarrage sans effet sur la release.
- **État réel de la publication (30 décembre 2026, vérifié via GitHub à 17:52 UTC)** :
  commit `1ffa072` poussé sur la branche, `main` et le tag `v1.7.0` (synchronisés par
  l'API GitHub) ; release **v1.7.0** publiée manuellement (id `504260036`, URL
  `https://github.com/RudyOfficiel/Fanal-Voxel/releases/tag/v1.7.0`, non brouillon,
  `make_latest=true`, notes de `outils/paquets/notes.md`) mais **sans asset**
  (`assets: []`) : les exécutions `Paquets` du tag (run `52800597607`), le dispatch sur
  `v1.7.0` (run `52804243811`) et `Contrôles` sur `main` (run `52800596346`) sont
  toutes restées en file d'attente, sans runner attribué. Le workflow n'a donc pas
  encore construit les binaires Windows/ZIP ni mis à jour `versions.json` (encore
  1.6.0 sur `main`) ; `main` et le tag sont laissés à `1ffa072` pour permettre un
  fast-forward du workflow s'il démarre. Windows n'étant pas disponible dans la VM,
  les assets ne peuvent pas être fabriqués localement.

## F1 — Audit réseau réel — VALIDE (30 décembre 2026)

- **Périmètre** : lecture complète de `src/reseau.rs`, `src/session.rs`, `src/serveur.rs`,
  `src/upnp.rs`, `src/stats.rs`, `crates/fanal-protocol/src/*.rs`, `tests/protocole.rs`,
  `tests/serveur_dedie.rs`, des méthodes réseau de `src/game.rs` et de
  `docs/PROTOCOLE-RESEAU.md` ; aucun changement de code pendant l'audit.
- **Livrable** : `docs/AUDIT-RESEAU-F1.md` — inventaire classé (existe / fonctionne /
  partiel / manque / à tester) pour accueil TCP, version, identité, TCP/UDP, framing
  16 Mio, séquences/ticks, snapshots, entrées, blocs, conteneurs, entités, timeouts,
  déconnexion/reconnexion, erreurs, tailles, UPnP/découverte et limites de conception.
- **Manques prioritaires identifiés pour F2** : plafond et délai des connexions en
  attente, limiteur de fréquence des entrées, doublon d'état local accepté, sac > 36
  tronqué, panneau coffre/fourneau sans conteneur non contrôlé, validation partielle de
  l'instantané côté invité (joueurs, néfs, conteneurs, métadonnées, `ack_local`),
  `recevoir_bloc` acceptant hauteur hors monde et identifiants réservés.
- **Hors protocole V2** : aucun type, champ, ordre JSON, trame, sauvegarde, shader,
  contrôle ou gameplay modifié.

## F2 — Autorité serveur et validation des entrées — VALIDE (30 décembre 2026)

- **Fichiers modifiés** : `src/reseau.rs`, `src/game.rs` (+ ce journal, l'audit F1,
  `ROADMAP`, `REPRISE` et `RAPPORT-MULTIJOUEUR.md` §10).
- **Hôte (`game.rs::appliquer_etat_local`)** : séquence strictement plus récente en
  comparaison circulaire (`wrapping_sub as i32 <= 0` refusé, passage
  `u32::MAX` → `0` accepté, doublon refusé même à contenu différent) ; sac > 36 piles
  refusé au lieu d'être tronqué ; panneau `Coffre`/`Fourneau` sans conteneur validé
  contre le bloc réel et la portée ≤ 8 blocs.
- **Invité (`game.rs::appliquer_etat`, `recevoir_bloc`)** : temps fini ; `ack_local`
  circulaire ; joueurs : id ≥ 16 ignoré sans mutation partielle, position/prev finies
  (joueur ignoré sinon), coordonnées bornées, angles et jauges finis/bornés, `tenue`
  connue, `bord` borné aux barques, sac via `assainir_pile` (36 cases), équipement
  manteau/fanal conforme ; conteneurs via `assainir_conteneur` ; néfs finies et bornées ;
  sons à position finie ; métadonnées `levi_vies`, `celestes`, `cadres`, `equerres`,
  `braises` assainies/bornées ; blocs : hauteur `0..H` et identifiant `<= CADRE`
  exigés (refus des identifiants réservés 97–255, qui retombaient sur des entrées `Air`
  par défaut de la table de 256, pas de panique).
- **Transport (`reseau.rs`)** : `MAX_CONNEXIONS_EN_ATTENTE = 8` (9e connexion fermée),
  `DELAI_BONJOUR = 2 s` (client muet fermé), `TAILLE_MAX_BONJOUR = 64 Kio`,
  `LimiteurEntrees` à fenêtre fixe d'une seconde : 600 entrées/s/client maximum,
  partagé UDP et repli TCP (excédent ignoré, séquence toujours suivie).
- **Nouveaux tests (7)** : `game::tests::etat_local_borne_taille_sequence_et_panneau`,
  `game::tests::instantane_borne_et_filtre_les_donnees_invalides`,
  `game::tests::instantane_ack_local_circulaire`,
  `game::tests::recevoir_bloc_refuse_coordonnees_ou_etat_inconnus`,
  `reseau::tests::limiteur_entrees_borne_la_frequence`,
  `reseau::tests::connexions_en_attente_bornees_et_delai_bonjour`,
  `reseau::tests::bonjour_trop_volumineux_ferme_la_session`. Les tests
  existants `etat_local_invite_est_valide_par_l_hote`, `instantane_synchronise_tout_le_monde`
  et `udp_hote_refuse_une_autre_source_ou_un_autre_numero` restent verts.
- **Validation finale (VM Linux, 30 décembre 2026)** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo test --workspace --locked` : **257 passés, 0 échec, 5 ignorés** (98 lib
    `fanal` dont 7 nouveaux, 19 `fanal-core`, 53 `fanal-protocol`, 23 launcher,
    22 client, 13 `fanal-world`, 5 `fanal-render`, 4 `serveur_dedie`, 11
    `monde_p31c4`, 6 `protocole`, 1 `meta_p31f3`, 1+2 ignorés `sauvegarde_p31c3`,
    1+2 ignorés `sauvegarde_p31c4`, 1 ignoré `bench_monde`) ;
  - `cargo test --workspace --locked --features robot` : même résultat (257 passés,
    0 échec, 5 ignorés).
  - `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` : code 0 ;
    idem avec `--features robot` : code 0.
  - `python3 outils/verifier-serveur.py` : code 0 (25 paquets, interdits absents) ;
    `python3 outils/site/verifier.py` : code 0 (127 glyphes, 5 boutons, 10 images,
    9 questions FAQ, 2100 Ko).
- **Limites / suite** : protocole V2 et JSON inchangés ; les listes client restantes
  (`phares`, `chantiers`, `habites`, `troc`, `optiques`, `aubes`, `lieux`), le plafond
  `buf_out` TCP, le délai d'inactivité des clients accueillis, l'identité persistante,
  la reconnexion et les essais réels (UPnP, deux machines, Windows, charge) restent
  ouverts (F3, F6, I1/I2, hors VM). Détail : `docs/AUDIT-RESEAU-F1.md` §3.

## F3 — Identité joueur et données persistantes séparées — VALIDE (30 décembre 2026)

- **Décision de format** (`docs/JOUEURS-PERSISTANTS-F3.md`) : `monde.json` (52 clés,
  joueur 0) et `FANALRG1` restent inchangés ; les joueurs réseau sont dans
  `<monde>/joueurs/<uuid>.json`, écriture atomique `save::ecrire_atomique` puis `.bak`.
  Un monde solo ne crée pas de dossier `joueurs/` ; un ancien monde sans ce dossier
  s'ouvre sans conversion.
- **Identité** : le protocole V2 n'est pas modifié (`Bonjour` = `nom`, `udp`, `proto`).
  `profil_joueur::identite_depuis_nom` dérive un UUID déterministe (forme v5, FNV-1a
  128 bits) du nom nettoyé (sans contrôle, ≤ 20 caractères, sans bords, insensible à la
  casse). Limites documentées : homonymes = même profil, changement de nom = nouveau
  profil, ni secret ni jeton de reconnexion (F6).
- **Code** : nouveau module `src/profil_joueur.rs` (`ProfilJoueur` : version, id, nom,
  pos, yaw, pitch, inv 36, sel, equipped, hp, food, air, lit, deaths ; `lire_profil`,
  `ecrire_profil`, `chemin_profil`, reprise `.bak`, refus des versions futures sans
  écrasement, assainissement piles/équipement/jauges/angles/position, identité validée
  contre traversée de chemin). `src/joueur.rs` ajoute `accueillir_joueur_reseau`
  (slot réinitialisé, identité dérivée du nom, profil chargé), `sauvegarder_profil_joueur`
  et `sauvegarder_profils_reseau` ; `Game::save` écrit les profils actifs et intègre
  leurs erreurs à `derniere_sauvegarde_ok`. `src/session.rs` accueille via
  `accueillir_joueur_reseau` et sauvegarde à la déconnexion avant `retirer_joueur_reseau`.
  Le serveur dédié partage `SessionHote` et écrit dans `joueurs/` du monde ; le joueur 0
  inactif reste dans `Meta` pour compatibilité (retrait à décider en G1).
- **Nouveaux tests (10)** :
  - `profil_joueur::tests::identite_stable_derivee_du_nom_et_uuid_valide`,
    `profil_aller_retour_atomique_et_bak`,
    `profil_corrompu_reprend_le_bak_et_assainit`,
    `profil_invalide_ou_identite_invalide_refuses` ;
  - `joueur::tests::sauvegarde_solo_sans_joueurs_garde_52_cles`,
    `invite_sauvegarde_et_recharge_par_identite`,
    `profil_sauvegarde_a_la_deconnexion_et_mort_au_spawn`,
    `echec_ecriture_profil_marque_sauvegarde_en_echec` ;
  - `session::tests::session_accueille_et_sauvegarde_le_profil_d_un_invite` ;
  - `serveur_dedie_sauvegarde_le_profil_d_un_invite` (vrai processus
    `fanal-server`, inventaire d'un invité réel sauvegardé).
- **Validation finale (VM Linux, 30 décembre 2026)** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo check --workspace --locked --all-targets` et avec `--features robot` : code 0.
  - `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` : code 0 ;
    idem avec `--features robot` : code 0.
  - `python3 outils/verifier-serveur.py` : code 0 ; `python3 outils/site/verifier.py` :
    code 0 (127 glyphes, 5 boutons, 10 images, 9 questions FAQ, 2100 Ko).
  - **std** : les 267 tests actifs sont verts par sous-ensembles (0 échec, 5 ignorés) :
    lib `fanal` **107 passés** (`--lib -- --test-threads=1`, dont 9 nouveaux), autres
    crates **135 passés** (`--workspace --exclude fanal` : 22 client, 19 `fanal-core`,
    23 launcher, 53 `fanal-protocol`, 5 `fanal-render`, 13 `fanal-world`), intégrations
    `fanal` **25 passés** (`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6,
    `sauvegarde_p31c3` 1, `sauvegarde_p31c4` 1 seul, `serveur_dedie` 5 en
    `--test-threads=1` dont 1 nouveau) ; 5 ignorés (2+2 sauvegardes, 1 bench).
  - **robot** : les 267 tests actifs sont verts par sous-ensembles (0 échec, 5
    ignorés) : lib `fanal` **107 passés** (`--features robot --lib --
    --test-threads=1`), autres crates **135 passés** (`--features robot --exclude
    fanal`), intégrations `meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6,
    `sauvegarde_p31c3` 1, `sauvegarde_p31c4` 1 seul (vert au 3e essai ciblé après deux
    dépassements de son délai interne de 30 s sous charge VM) et `serveur_dedie` 5
    (`--test-threads=1`).
  - **Note d'environnement** : la charge CPU de la VM a fait dépasser les délais
    internes de 30 s aux tests de génération de colonnes lancés en parallèle
    (`serveur_dedie`, `sauvegarde_p31c4`). Les relances ciblées et séquentielles
    passent comme détaillé ; aucune assertion n'a été affaiblie ni aucun test
    désactivé. Une exécution complète en une seule commande reste tributaire de la
    charge de la VM.
- **Limites / suite** : identité dérivée du nom sans champ protocole (F6 pour une
  identité opaque et la reconnexion), homonymes et changement de nom, statistiques
  limitées à `deaths` faute d'autres compteurs par joueur, joueur 0 du serveur dédié
  encore dans `Meta` (G1), colonnes autour de chaque joueur (F4), synchronisation
  mesurée (F5), essais réels UPnP/deux machines/Windows/charge non faits.

## Release v1.7.0 — publiée avec ses 5 assets (30 décembre 2026)

- **Contexte** : release `v1.7.0` (id `504260036`) créée manuellement le 30 décembre ;
  les runs `Paquets` (`52800597607`, tag `v1.7.0` sur `1ffa072`) et `Contrôles`
  (`52800596346`, `main` sur `1ffa072`) étaient restés `queued` sans runner.
- **Déblocage** : les deux runs se sont exécutés et sont `success` (20:50–20:51 UTC).
  Le workflow `Paquets` a construit, essayé et publié les paquets Windows puis mis à
  jour `versions.json`.
- **Assets publiés par `github-actions[bot]`** (release non brouillon, dernière
  release, 5 fichiers) :
  - `Fanal-Windows.exe` : 4 704 940 o, sha256 `6ad55820c86792a275b14e10326ac2b87793072a6f34f6309f663e7dad5d6604` ;
  - `Fanal-Launcher-Windows.exe` : 6 556 160 o, sha256 `9ddf44a7b9801ef7c3e3c324530c6c218f331f4e3cd843121ab86d3c9bbd239b` ;
  - `Fanal-1.7.0-windows-x64.zip` : 3 977 665 o, sha256 `f0f0dca697f8ddc4f2bc827fd7b64a57a727c8e1b1d67120d888898b5c0733f8` ;
  - `Fanal-site-1.7.0.zip` : 2 035 517 o, sha256 `77f9bd922c8c162ae4eb8d3165653f2380e9d3d5a976169b37b22158d47282b1` ;
  - `versions.json` : 30 175 o, sha256 `0caec49683675e816e44c19226d5f9fb337c294061baee7ad105cdafd13cc689`.
- **Manifeste** : `main` passe à `d9d5d0c` (« Met à jour versions.json pour v1.7.0 »,
  `github-actions[bot]`), 12 versions, entrée 1.7.0 en tête (`size` et `sha256` du ZIP
  conformes au digest GitHub) et bloc `launcher` 0.3.1 pointant sur `v1.7.0`.
- **Vérifications** : `versions.json` retéléchargé depuis la release (1.7.0, 12
  versions) ; les 5 assets sont `uploaded`, taille et digest contrôlés ; le tag
  `v1.7.0` reste sur `1ffa072` et `main` sur `d9d5d0c`. Aucun test de jeu Windows
  réel (pas de Windows/GPU dans la VM) ; les paquets publiés sont ceux du workflow
  Windows, aucun paquet local n'a été publié.
- **Suite** : lots F1/F2/F3 sur la branche de mission (non fusionnés dans `main`),
  puis F4.

## Optimisation petits PC sans carte graphique — release v1.7.1 (31 décembre 2026)

- **Demande du joueur** : optimiser le jeu pour les petits PC sans carte graphique,
  puis committer, pousser et publier la release 1.7.1.
- **Rendu adapté à la carte** (`crates/fanal-render/src/render.rs`) :
  - `ClasseCarte` (`Dediee`, `Integree`, `Logiciel`) et `classe_carte(nom, type)` :
    type wgpu complété par le nom de l'adaptateur (llvmpipe, softpipe, lavapipe,
    swiftshader, software, basic render, warp → logiciel ; IntegratedGpu, VirtualGpu,
    Intel UHD/HD/Iris, Radeon Graphics, Vega, Mali, Adreno, Apple, VMware, VirtualBox,
    Parallels → intégrée ; sinon dédiée) ;
  - `msaa_pour` : 1 échantillon sur petit PC au lieu de 4 ; `ombres_pour` : cartes
    d'ombre 1024 au lieu de 2048 ; `flou_pour` : 4 niveaux de flou au lieu de 6 ;
    carte dédiée inchangée (MSAA 4, ombres 2048, flou 6) ;
  - chemin sans MSAA : la scène est rendue directement dans sa texture résolue
    (`ms` = vue de `scene`, `resolve_target` absent, `StoreOp::Store` au lieu de
    `Discard`), nouvelle passe de lecture de profondeur `depth_res1` avec le petit
    shader `DEPTH_SIMPLE_WGSL` (`texture_depth_2d`), nouveau binding `bgl_ms1` ;
  - repli logiciel automatique : si `request_adapter` échoue, second essai avec
    `force_fallback_adapter = true` (`PowerPreference::LowPower`) avant l'erreur
    définitive ;
  - aucun shader existant modifié, aucun changement de tampon `Globals`.
- **Réglages client** (`crates/fanal-client/src/app.rs`) :
  - `Settings::appliquer_petit_pc` (8 chunks, 6 simulation, finesse 75 %, ombres et
    transparences non, particules réduites, entités 75 %, 60 FPS max, FPS réduits
    inactif) et `appliquer_qualite_normale` (valeurs graphiques d'origine) ;
  - `Settings::charger_pour_carte` : premier lancement sans `reglages.json` → profil
    léger sur carte intégrée/logicielle, réglages d'origine sur carte dédiée ; un
    fichier existant n'est jamais modifié ;
  - page Graphismes : boutons « Profil petit PC » et « Qualité normale » (panneau
    196 unités) ; F3 affiche `MSAA n`.
- **Nouveaux tests (3)** : `render::tests::classes_de_carte_et_reglages_petit_pc`,
  `render::tests::shader_de_profondeur_valide_avec_et_sans_msaa` (analyse + validation
  Naga via `wgpu::naga`), `app::tests::profil_petit_pc_applique_et_personnalisations_gardees`,
  plus une extension de `app::tests::reglages_json_abime_est_borne` (choix au premier
  lancement, fichier existant respecté).
- **Version et notes** : paquet racine et `fanal-client` en **1.7.1** (`Cargo.lock`
  aligné), `VERSIONS.md` (entrée v1.7.1, 44 versions), `actualites.json`
  (`v1.7.1-petits-pc`), `outils/paquets/notes.md` (FR + EN), `docs/PETITS-PC.md`.
  Launcher inchangé (0.3.1).
- **Validation locale (VM Linux, 31 décembre 2026)** :
  - `cargo fmt --all -- --check` : code 0.
  - `cargo check --workspace --locked --all-targets` et avec `--features robot` : code 0.
  - `cargo clippy --workspace --locked --all-targets --quiet -- -D warnings` : code 0 ;
    idem avec `--features robot` : code 0.
  - `python3 outils/verifier-serveur.py` : code 0 ; `python3 outils/site/verifier.py` :
    code 0.
  - **std** : 270 tests actifs verts par sous-ensembles (0 échec, 5 ignorés) : lib
    `fanal` 107, client 23, `fanal-core` 19, launcher 23, `fanal-protocol` 53,
    `fanal-render` 7, `fanal-world` 13, intégrations 25 (`meta_p31f3` 1,
    `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 + 2 ignorés,
    `sauvegarde_p31c4` 1 + 2 ignorés, `serveur_dedie` 5) ; 1 ignoré `bench_monde`.
  - **robot** : mêmes 270 tests actifs verts par sous-ensembles (0 échec, 5 ignorés).
- **Limites** : aucun GPU, écran ni Windows dans la VM ; le gain réel en FPS et
  l'exécution graphique du chemin sans MSAA ne sont pas vérifiés localement (les
  workflows distants `Paquets` et la fumée robot de la CI les exercent).
- **Publication (vérifiée via GitHub le 31 décembre 2026)** : `origin/main` (`d9d5d0c`,
  `versions.json` 1.7.0) fusionné dans la branche (`965df5c`), commit d'optimisation
  `1752fc1`, branche poussée ; tag **`v1.7.1`** créé sur `965df5c` via l'API GitHub.
  Le workflow `Paquets` (run **52946887229**, event `push`, tag `v1.7.1`) est
  **`success`** : job `windows` vert (essai robot `fanal.exe --test nef`, tests du
  launcher, compilation release, installateur Inno Setup, installation puis lancement
  du jeu installé 45 s sans plantage, ZIP portable vérifié) et job `publier-windows`
  vert. La release **v1.7.1** est publiée (id **505213398**,
  https://github.com/RudyOfficiel/Fanal-Voxel/releases/tag/v1.7.1, non brouillon,
  dernière release) **avec ses 5 assets** :
  - `Fanal-Windows.exe` : 4 717 778 o, sha256 `cf65c0771eb3df6341d60ec52990ad0ed59510eee7967cd8cdf2844d4bde3b63` ;
  - `Fanal-Launcher-Windows.exe` : 6 556 160 o, sha256 `cdf974ec3e0f5e963773d35d064a6a188f3983e8aca8ed9f79ab5500d3002037` ;
  - `Fanal-1.7.1-windows-x64.zip` : 4 002 886 o, sha256 `41c0b7b7d281414a0aa3d74b88edc69ae12e664e292e1bef03a648d2dbb5f61a` ;
  - `Fanal-site-1.7.1.zip` : 2 035 517 o, sha256 `473b7b6f87f0b3e793f0963af37554f57dd28e6cc274874ababbeb2cef800951` ;
  - `versions.json` : 32 672 o, sha256 `cdcf7d7de01169054ec813c0ae514be5e96bffc53ef687d9133c5158a8e95289`.
- **Manifeste** : le workflow pousse `main` à **`8147c6b`** (« Met à jour
  versions.json pour v1.7.1 », `github-actions[bot]`, parent `965df5c`) ; 13 versions,
  entrée **1.7.1** en tête (titre « Plus léger sur les petits PC sans carte
  graphique », ZIP taille et sha256 conformes au digest GitHub) et bloc `launcher`
  0.3.1 sur `v1.7.1`. Le `versions.json` de la release est identique à celui de
  `main`. Les 5 URLs répondent (HTTP 200, tailles conformes). Aucun run `Contrôles`
  n'est déclenché par ce push (fait avec `GITHUB_TOKEN`), mais `Paquets` a exécuté
  les contrôles Windows, le robot et la vérification du site. Aucune exécution
  graphique locale possible (pas de GPU/écran/Windows dans la VM) ; le gain FPS réel
  reste non mesuré.
- **Suite** : F4 (inchangé) ; `main` et le tag `v1.7.1` portent désormais F1 à F3 et
  l'optimisation petits PC.

## F4 — Chargement des colonnes autour de plusieurs joueurs — VALIDE (31 décembre 2026)

- **Objectif** : corriger le constat B5 de `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` —
  `update_interne` ne chargeait les colonnes qu'autour du joueur local ; un invité
  éloigné était simulé dans le vide par `pas_distant` (et un profil F3 lointain
  reproduisait le cas). Charger autour de chaque joueur actif, rayon borné, coût
  mesuré, sans toucher aux formats de sauvegarde, au protocole V2, aux shaders, aux
  contrôles ni au gameplay.
- **Code** :
  - `crates/fanal-world/src/world.rs` : `stream(px, pz)` délègue à
    `stream_autour(&[(px, pz)])` (mono-centre identique) ; `stream_autour(centres)`
    dédoublonne les centres en chunks (premier = centre principal pour `charge` et
    `ready_radius`), fusionne les `ordre_colonnes(radius)` avec priorité par distance
    au centre le plus proche, cache `ordre_multi` (recalcul si chunks ou rayon
    changent), décharge seulement hors de `radius + 5` de tous les centres ;
    `CENTRES_MAX = 8` ; `BilanStream` + `avancer_colonne` factorisent le traitement
    d'une colonne sans changer les seuils `inflight` ni les priorités ;
  - `src/joueur.rs` : `Game::centres_chargement()` = joueur local puis chaque autre
    joueur actif (non absent), borné par `MAX_JOUEURS` ; côté `RoleJeu::Invite`, un
    seul centre ;
  - `src/game.rs` : `update_interne` appelle `stream_autour(&centres_chargement())` ;
    `pas_distant` ignore un joueur distant dont la colonne n'est pas `Lit` (il reste à
    sa position au lieu de tomber dans le vide) ; `update_invite`, `session`,
    `serveur`, `reseau` inchangés ; `monde.json` (52 clés), `FANALRG1`,
    `joueurs/<uuid>.json`, protocole V2, shaders, contrôles et gameplay inchangés.
- **Tests ajoutés (4 actifs + 1 outil ignoré)** :
  - `fanal-world::world::tests::stream_autour_charge_deux_centres_eloignes_et_decharge_les_anciens`
    (deux centres à 40 chunks, borne de la réunion, dédoublonnage même chunk,
    déchargement du centre parti) ;
  - `tests/chargement_f4.rs` : `hote_charge_autour_de_deux_joueurs_eloignes_et_decharge_apres_depart`,
    `profil_eloigne_est_charge_a_l_accueil_et_le_joueur_tient_debout`,
    `solo_et_invite_gardent_un_seul_rayon_de_chargement` et l'outil ignoré
    `bench_chargement_multi_centres`.
- **Coût mesuré (release, VM Linux 4 cœurs, 2 ouvriers, maillage désactivé, graine 7,
  centres espacés de 64 chunks, processus neuf par ligne, 31 décembre 2026)** :
  - R=2 : 69 colonnes / 326 ms / 0,9 µs par appel au repos pour 1 centre ; 138 / 561 ms /
    2,1 µs pour 2 ; 276 / 1 315 ms / 4,4 µs pour 4 (RSS après 34,0 / 55,5 / 120,6 Mio) ;
  - R=4 : 137 colonnes / 787 ms / 1,7 µs pour 1 centre ; 274 / 1 390 ms / 3,6 µs pour
    2 ; 548 / 3 091 ms / 8,9 µs pour 4 (RSS après 65,6 / 113,7 / 241,6 Mio) ;
  - soit environ 0,43 Mio RSS par colonne chargée et un coût linéaire en nombre de
    centres ; au pire 4 × 577 = 2 308 colonnes à R=11 (4 joueurs éloignés) contre 577
    en solo ; valeurs indicatives (VM bruyante), aucun FPS ni GPU mesuré.
- **Validation locale** : `cargo fmt --all -- --check` 0 ; `cargo check --workspace
  --locked --all-targets` et `--features robot` 0 ; `cargo clippy --workspace --locked
  --all-targets --quiet -- -D warnings` std et robot 0 ; `outils/verifier-serveur.py`
  0 ; `outils/site/verifier.py` 0 ; **std** 274 tests actifs verts par sous-ensembles
  (`--test-threads=1`) : lib `fanal` 107, client 23, `fanal-core` 19, launcher 23,
  `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14, intégrations 28
  (`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 + 2 ignorés,
  `sauvegarde_p31c4` 1 + 2 ignorés, `serveur_dedie` 5, `chargement_f4` 3 + 1 ignoré) ;
  0 échec, 6 ignorés (dont `bench_monde`) ; **robot** : mêmes 274 tests actifs verts
  (0 échec, 6 ignorés).
- **Limites / suite** : même rayon pour tous (réglages de l'hôte ou `--rayon`),
  `ready`/`charge` sur le centre principal, coût jusqu'à 4× si joueurs éloignés, pas de
  transfert de chunks (F5), créatures et Léviathan toujours ciblés sur l'hôte (B6),
  colonnes en vol déchargées au tour suivant, pas de GPU/écran/Windows. Détail :
  `docs/CHARGEMENT-MULTIJOUEURS-F4.md` ; prochain lot : F5.

## F5 — Synchronisation des chunks et des instantanés — VALIDE (31 décembre 2026)

- **Objectif** : mesurer puis corriger les écarts relevés par les audits et P2 —
  `Bienvenue.modifs` envoyait toutes les colonnes modifiées chargées à chaque invité
  et rien n'arrivait pour une colonne lointaine chargée après l'accueil ; chaque
  invité recevait le même instantané complet (entités de toutes les zones,
  conteneurs de tous) ; `appliquer_etat` n'avait pas de garde-fou de tick côté
  simulation. Sans changer le protocole V2, les formats de sauvegarde, les shaders,
  les contrôles ni le gameplay.
- **Code** :
  - `src/game.rs` : `blocs_colonne` (lecture d'une colonne modifiée prête, même ordre
    que `blocs_modifies_reference`) ; `colonnes_modifiees_autour(pos, rayon)` filtre
    les colonnes modifiées `Lit` dans `dx²+dz² <= rayon²` et `blocs_modifies_autour`
    en donne les blocs ; `construire_etat_reseau(pour)` filtre créatures (< 90 blocs,
    64 max) et objets au sol (< 48 blocs, 96 max) sur la position d'un invité actif et
    ne garde que le conteneur qu'il a ouvert (joueurs, listes globales, `sons`
    inchangés ; `None` ou joueur inactif = comportement complet d'avant) ;
    `etat_reseau()` inchangé, `etat_reseau_pour(id)` et `etats_reseau_pour(ids)` (un
    seul incrément de tick par émission) ; `recevoir_etat` refuse tout tick égal ou
    ancien via `classer_instantane` et mémorise `dernier_tick_etat` (privé, non
    sauvegardé) ; `appliquer_etat` reste brut ;
  - `src/session.rs` : `colonnes_synchronisees: Vec<FxHashSet<(i32, i32)>>` ;
    `Bienvenue.modifs` limité aux colonnes chargées autour de l'invité à l'accueil ;
    `synchroniser_colonnes(g)` envoie à chaque tick par `Bloc`/`Blocs` fiables les
    colonnes modifiées nouvellement chargées autour de chaque invité (une seule fois
    par colonne, ensemble vidé à la déconnexion/reconnexion) ; à 30 Hz :
    `envoyer_etat(&g.etat_reseau())` sans invité, sinon
    `envoyer_etats_pour(&g.etats_reseau_pour(&ids))` ;
  - `src/reseau.rs` : `Hote::envoyer_etats_pour`, `CmdHote::EtatsPour`, `diffuser_etat`
    factorise l'envoi existant (UDP, repli TCP, TCP > 60 000 o, `StatsReseau`,
    `serie_ns` par sérialisation, retour immédiat si cible absente) ;
    `VERSION_PROTOCOLE = 2` et messages/JSON inchangés ;
  - `crates/fanal-client/src/app.rs` : `EvtInvite::Etat` passe par
    `g.recevoir_etat(&e)` et ne met à jour `reference_invite` que si l'état est
    accepté ; `monde.json` (52 clés), `FANALRG1`, `joueurs/<uuid>.json`, `src/serveur.rs`,
    shaders, contrôles et gameplay inchangés.
- **Tests ajoutés (6 actifs + 1 outil ignoré)** :
  - `src/game.rs` : `recevoir_etat_ignore_obsolete_et_doublon`,
    `instantanes_filtres_par_joueur_et_meme_tick`,
    `blocs_modifies_filtres_autour_d_une_position` ;
  - `src/reseau.rs` : `etats_par_joueur_vont_au_bon_invite` (deux vrais invités en
    boucle locale, aucune fuite croisée) ;
  - `tests/synchro_f5.rs` :
    `hote_synchronise_les_colonnes_d_une_zone_lointaine_apres_l_accueil`,
    `instantanes_filtres_par_joueur_envoyes_aux_invites`, plus l'outil ignoré
    `bench_synchro_f5`.
- **Mesures (release, VM Linux 4 cœurs, maillage désactivé, graine 7, rayon 2,
  4 joueurs espacés de 64 chunks, 16 créatures et 24 objets par joueur, 200 itérations)**:
  - instantané par émission pour 3 invités : 87 909 o (complet × 3) → 32 101 o
    (10 710 / 10 701 / 10 690), −63,5 % ; débit à 30 Hz 2 575,5 → 940,5 Kio/s ;
    construction 5,9 µs (1 état) → 5,1 µs (3 états) ; sérialisation 44,7 µs (1 état) →
    46,3 µs (3 états) ; 64 créatures / 96 objets par état complet contre 16 / 24 par
    état filtré ;
  - accueil `Bienvenue.modifs` : 40 blocs (8 colonnes) → 10 blocs (−75 %), 1 216 →
    311 o, construction 12,2 µs (`blocs_modifies`) → 2,3 µs (`blocs_modifies_autour`),
    scan `colonnes_modifiees_autour` 0,5 µs/appel ;
  - lecture : gain réseau net sur les instantanés (le coût de sérialisation par état
    reste presque constant, JSON à 25 clés) et sur l'accueil ; valeurs indicatives
    (VM bruyante, boucle locale, pas de GPU).
- **Validation locale** : `cargo fmt --all -- --check` 0 ; `cargo check --workspace
  --locked --all-targets` et `--features robot` 0 ; `cargo clippy --workspace --locked
  --all-targets --quiet -- -D warnings` std et robot 0 ; `outils/verifier-serveur.py`
  0 ; `outils/site/verifier.py` 0 ; **std** 280 tests actifs verts par sous-ensembles
  (`--test-threads=1`) : lib `fanal` 111, client 23, `fanal-core` 19, launcher 23,
  `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14, intégrations 30
  (`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 + 2 ignorés,
  `sauvegarde_p31c4` 1 + 2 ignorés, `serveur_dedie` 5, `chargement_f4` 3 + 1 ignoré,
  `synchro_f5` 2 + 1 ignoré) ; 0 échec, 7 ignorés (dont `bench_monde`,
  `bench_chargement_multi_centres`, `bench_synchro_f5`) ; **robot** : mêmes 280 tests
  actifs verts (0 échec, 7 ignorés).
- **Limites / suite** : pas de protocole delta ni binaire (V2 et JSON inchangés,
  listes globales et `sons` non filtrés, pas de gain CPU de sérialisation) ; pas de
  transfert du terrain généré (l'invité régénère avec la graine, seuls les blocs
  modifiés sont synchronisés) ; même rayon pour tous ; suivi `colonnes_synchronisees`
  en mémoire de session ; créatures et Léviathan toujours ciblés sur l'hôte (B6) ; pas
  de test deux machines/GPU/Windows. Détail : `docs/SYNCHRO-MULTIJOUEURS-F5.md` ;
  prochain lot : F6.

## F6 — Déconnexion, reconnexion et robustesse réseau — VALIDE (31 décembre 2026)

- **Objectif** : fermer les points ouverts de `docs/AUDIT-RESEAU-F1.md` §3 et
  `docs/JOUEURS-PERSISTANTS-F3.md` — plafond de `buf_out` TCP, délai d'inactivité des
  clients accueillis, reconnexion avec reprise, tests locaux de robustesse
  (déconnexions brutales, trames partielles, saturation) — sans toucher au protocole
  V2, aux formats de sauvegarde, aux shaders, aux contrôles ni au gameplay.
- **Décision protocole** : V2 strictement inchangé (`VERSION_PROTOCOLE = 2`, mêmes
  messages et JSON, `Bonjour` sans jeton) ; l'identité reste l'UUID dérivé du nom
  (F3) ; la reconnexion avec reprise recharge `joueurs/<uuid>.json` dans le nouveau
  numéro attribué.
- **Code** :
  - `src/reseau.rs` : `DELAI_INACTIVITE = 30 s` — un invité accueilli sans octets TCP
    lus ni paquet UDP légitime (même source apprise) depuis le délai reçoit `Ferme`
    « Déconnecté pour inactivité. » puis `EvtHote::Deconnexion` (profil sauvegardé par
    `SessionHote`) ; les clients non accueillis gardent le délai `Bonjour` de 2 s ;
    `PLAFOND_BUF_OUT = 1 Mio` — `pousser_sortie(f, t, plafond)` refuse d'ajouter une
    trame qui ferait dépasser le plafond à un tampon non vide, marque le client
    `sature` et le ferme sans bloquer les autres (une trame seule plus grande passe
    quand le tampon est vide ; une trame valide fait au plus 16 Mio) ; même plafond
    côté invité (`EvtInvite::Ferme("Connexion perdue : tampon d'envoi saturé.")`) ;
    `ContexteHote { evts, nom, port, stats, delai_inactivite, plafond_buf_out }` et
    `serveur_avec(tcp, udp, cmd, ctx)` (le serveur de production délègue avec les
    constantes) ; `diffuser_etat` reçoit le plafond ; côté client, une fin TCP
    (`Ok(0)`) est signalée après le traitement des trames déjà lues pour ne pas perdre
    un `Ferme` motivé (inactivité, arrêt) ;
  - `src/session.rs` : purge des entrées en attente à `Connexion` et `Deconnexion`
    (`self.entrees.retain`), `EvtHote::Entree` ignoré si `g.role != RoleJeu::Hote`
    ou `!g.actif(id)` ;
  - `src/profil_joueur.rs` : `appliquer_a` remet `pl.peak = pos.y`, `ground = false`
    et `smooth_y = 0.0` avec la position reprise ; sans cela, le joueur créé près de
    l'hôte puis téléporté à son ancienne position produisait un `Ev::Land` de plusieurs
    blocs (« Une chute de trop. ») et mourait à la reconnexion (bug réel trouvé par le
    test d'intégration F6) ;
  - `crates/fanal-client/src/app.rs` : côté invité, `tick_chargement` envoie chaque
    image `EntreeJoueur::default()` comme signe de vie pour que le délai d'inactivité
    de l'hôte ne ferme pas un long chargement ;
  - inchangés : `src/etat_partie.rs` (`Meta`, `monde.json` 52 clés), `FANALRG1`,
    `joueurs/<uuid>.json`, `src/serveur.rs`, protocole V2, shaders, contrôles et
    gameplay.
- **Tests ajoutés (4 actifs)** :
  - `reseau::tests::client_inactif_ferme_apres_delai_et_activite_le_garde_en_vie`
    (délai réduit à 450 ms : entrées régulières gardent en vie plus de 3 × le délai ;
    sans trafic, `Ferme` motivée, `Deconnexion` et place libérée) ;
  - `reseau::tests::client_lent_sature_buf_out_et_est_ferme` (plafond réduit à
    16 Kio : un client TCP qui ne lit pas est fermé, l'autre invité continue de
    recevoir ses trames) ;
  - `reseau::tests::trames_partielles_reassemblees_et_coupure_en_cours_de_trame`
    (`Bonjour` et entrée de repli TCP tronqués puis réassemblés, coupure au milieu
    d'une trame, place libérée et nouvel invité accueilli) ;
  - `tests/reseau_f6.rs::reconnexion_avec_un_autre_numero_reprend_profil_et_zone`
    (hôte réel, `Alpha`/`Beta`/`Gamma`, bloc modifié lointain reçu par `Alpha`, coupure
    brutale, profil relu sur disque, reconnexion d'`Alpha` avec le numéro 3, sac,
    santé, faim, morts, position, bloc renvoyé et instantané à 4 joueurs ; relancé
    6 fois de suite en `--features robot` : 6/6 verts).
- **Validation locale** : `cargo fmt --all -- --check` 0 ; `cargo check --workspace
  --locked --all-targets` et `--features robot` 0 ; `cargo clippy --workspace --locked
  --all-targets --quiet -- -D warnings` std et robot 0 ; `outils/verifier-serveur.py`
  0 ; `outils/site/verifier.py` 0 ; **std** 284 tests actifs verts par sous-ensembles
  (`--test-threads=1`) : lib `fanal` 114, client 23, `fanal-core` 19, launcher 23,
  `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 14, intégrations 31
  (`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3` 1 + 2 ignorés,
  `sauvegarde_p31c4` 1 + 2 ignorés, `serveur_dedie` 5, `chargement_f4` 3 + 1 ignoré,
  `synchro_f5` 2 + 1 ignoré, `reseau_f6` 1) ; 0 échec, 7 ignorés (dont `bench_monde`,
  `bench_chargement_multi_centres`, `bench_synchro_f5`) ; **robot** : mêmes 284 tests
  actifs verts (0 échec, 7 ignorés).
- **Limites / suite** : identité dérivée du nom (homonymes partagent un profil, pas de
  secret ni de jeton, nom GUI inchangé) ; constantes de production 30 s / 1 Mio non
  testées en durée réelle ; pas de test deux machines/UPnP réel/GPU/Windows. Détail :
  `docs/DECONNEXION-RECONNEXION-F6.md` ; prochain lot : G1.

## G1 — Audit des sauvegardes et politique de version — VALIDE (31 décembre 2026)

- **Objectif** : auditer tous les fichiers et formats de sauvegarde, leurs chemins
  d'écriture/lecture, leurs secours et leurs risques, puis fixer une politique de
  version pour G2 (fixtures durables) et G3 (écriture robuste et mesure), sans
  casser les formats existants ni le protocole V2. Lot documentaire : **aucun code de
  jeu, aucun test, aucun format, aucune trame ne changent**.
- **Audit (`docs/SAUVEGARDES-G1.md`)** :
  - inventaire de `monde.json` (52 clés, `Meta`, `serde_json` pretty, `version` =
    version du jeu, `#[serde(default)]`), `monde.json.bak`, `.tmp`, régions
    `regions/r.X.Z.fnl` (`FANALRG1` : en-tête 8 octets + `(i32 x, z, n, zlib)` par
    colonne, `Uni`/`Dense`, 128 teintes, refus stricts, `.corrompu`, pas de `.bak`),
    profils `joueurs/<uuid>.json` (`VERSION_PROFIL = 1`, 15 clés, assainissement,
    `.bak`, version future refusée sans écrasement, taille 256 Kio) et `plantage.log` ;
  - chemins d'écriture (`Game::save` : monde, régions, `.bak`, `monde.json`, profils ;
    erreurs cumulées, toast, `derniere_sauvegarde_ok`, code 1 du serveur) et de
    lecture (`list_worlds_dans` puis `.bak` et restauration ; `Store::get` paresseux ;
    `lire_profil` puis `.bak`) ; écriture atomique (`ecrire_atomique` : `.tmp`,
    `sync_all`, jusqu'à 5 renommages puis copie, sans sync du dossier parent) ;
  - compatibilité démontrée par les tests existants (C3/C4, `meta_p31f3`,
    `etat_partie::tests`, `fanal-world::save::tests`, `profil_joueur::tests`,
    `joueur::tests`, `serveur_dedie`) ; références C3/C4 recréées en F3 dans `/tmp`,
    non durables.
- **Constats C1–C8** : C1 `Meta.version` non garde de format (perte silencieuse de
  champs inconnus si une ancienne version resauvegarde un monde plus récent) ; C2
  futur magic de région classé `.corrompu` puis réécrit ; C3 `fanal-server --monde
  <dossier>` sans reprise `.bak` contrairement à `list_worlds` ; C4 pas de sync du
  dossier parent et `.tmp` résiduel possible après échec ; C5 sauvegarde partielle
  non transactionnelle mais toujours signalée ; C6 ordre non déterministe des régions
  multi-colonnes (`HashMap`) et de `vu` (`FxHashSet`) ; C7 pas de borne de taille pour
  `monde.json` et un seul `.corrompu` par région ; C8 placeholder joueur 0 du serveur
  dédié.
- **Politique R1–R8** : R1 formats = contrats, jamais confondus avec la version du jeu
  ni `VERSION_PROTOCOLE` ; R2 `monde.json` = schéma 52 clés, évolution additive et
  facultative uniquement (`#[serde(default)]`, verrou et fixtures mis à jour dans le
  même lot), champ essentiel ou rupture → nouveau fichier/format avec migration,
  `version` = version du jeu de diagnostic, garde d'écrasement d'un monde plus récent
  décidée pour G3 ; R3 `FANALRG1` figé, tout changement par nouveau magic lu en plus
  de l'ancien, jamais avant une garde contre `.corrompu` (G3) ; R4 profils versionnés
  par `VERSION_PROFIL = 1`, ajout compatible ou incrément avec migration ; R5
  protocole V2 indépendant et inchangé ; R6 joueur 0 placeholder du serveur dédié
  **maintenu** (question F3 tranchée) ; R7 fixtures G2 durables avec provenance et
  comparaison canonique ; R8 liste de contrôle en 6 points pour tout changement futur.
- **Validation ciblée** (31 décembre 2026, tous verts) : `etat_partie::tests` 8,
  `profil_joueur::tests` 4, `game::tests::liste_des_mondes_et_recuperation` 1,
  `joueur::tests` 8, `fanal-world::save::tests` 7, `meta_p31f3` 1,
  `sauvegarde_p31c3` 1 (+2 ignorés), `sauvegarde_p31c4` 1 (+2 ignorés),
  `serveur_dedie` 5. Les tests de référence ignorés (dossiers `/tmp`) ne sont pas
  relancés : G2 les remplace par des fixtures durables.
- **Limites / suite** : fixtures `/tmp` non durables (G2) ; constats C1–C5/C7 à traiter
  en G3 ; pas de Windows/GPU réel. Détail : `docs/SAUVEGARDES-G1.md` ; prochain lot :
  G2.
