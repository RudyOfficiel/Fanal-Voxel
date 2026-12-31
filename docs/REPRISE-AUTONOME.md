# Fiche de reprise autonome — FANAL

Mise à jour après le lot G2 (fixtures durables de sauvegarde), la release v1.7.2 et
l'intégration des lots F1 à F3 et de l'optimisation petits PC (v1.7.1) — 31 décembre
2026. À lire en premier si la session est interrompue.

## 1. Branche

`main` et `freebuff/ff20db03b8559143c296332e` sont alignés sur la release v1.7.2
(poussés sur `origin`). `main` contenait déjà, avant G2 : F1/F2 (`df0823c`), F3
(`4159538`), les docs de release v1.7.0 (`38b80db`), l'optimisation petits PC / v1.7.1
(`1752fc1`), la fusion de `origin/main` (`965df5c`, tag `v1.7.1`) et la mise à jour
`versions.json` 1.7.1 (`8147c6b`). Le lot G2 a été rejoué par-dessus en `9c48805` ; la
préparation de la release v1.7.2 est le commit suivant (voir `git log -4`).

## 2. HEAD et releases

- Release **v1.7.2** : préparée le 31 décembre 2026 (paquets racine et `fanal-client`
  en 1.7.2, notes `VERSIONS.md`/`actualites.json`/`outils/paquets/notes.md`). Le tag
  `v1.7.2` est poussé ; le workflow `Paquets` construit, essaie et publie les paquets
  Windows (5 assets) puis met à jour `versions.json` sur `main`.
- Releases **v1.7.1** (tag `965df5c`) et **v1.7.0** (tag `1ffa072`) : publiées avec
  leurs 5 assets par le workflow `Paquets` ; `versions.json` sur `main` était en 1.7.1
  (`8147c6b`) avant la 1.7.2.
- Lots F1/F2/F3 et optimisation petits PC : inclus dans `main` et dans la 1.7.2.
- Windows, GPU, écran, audio absents de la VM : les paquets Windows officiels sont
  construits par le workflow distant ; aucune exécution réelle du jeu Windows ici.

## 3. État de l'arbre de travail

Propre après le commit de release v1.7.2. Seules les modifications du prochain lot
doivent apparaître dans `git status --short`.

## 4. Dernier lot terminé / validé

- **G2 — Fixtures durables de sauvegarde** (31 décembre 2026) : deux sauvegardes de
  référence du format 1.7.0 sont versionnées dans `tests/fixtures/` :
  `sauvegarde_p31c3` (monde « Sauvegarde P3.1-C3 », graine 7, une région, une colonne)
  et `sauvegarde_p31c4` (monde « Sauvegarde P3.1-C4 », graine `fanal`, quatre colonnes
  sur trois régions, phare généré en `(48, 90, -86)`). Provenance, empreintes SHA-256
  et procédure de régénération dans `docs/G2-FIXTURES-DURABLES.md` et
  `tests/fixtures/PROVENANCE.md`. `tests/fixtures_g2.rs` (3 tests actifs, sans variable
  d'environnement ni ignoré) vérifie liste, empreintes, contenu, sauvegarde sur copie,
  `monde.json.bak`, absence de `.tmp`/`.corrompu`, stabilité des régions et intégrité de
  la fixture d'origine. Aucun code de production, format de sauvegarde, shader ni
  protocole V2 modifié ; aucune dépendance ajoutée. Commit G2 `9c48805`, rejoué sur
  `origin/main` (`8147c6b`).
- **Release v1.7.2** : version technique (G2 + 1.7.1 + 1.7.0), paquets et `Cargo.lock`
  en 1.7.2, notes FR/EN, `VERSIONS.md` (45 versions), `actualites.json`, launcher
  inchangé (0.3.1), tag `v1.7.2` poussé pour le workflow `Paquets`.
- Précédent : F1/F2 (`df0823c`), F3 (`4159538`), optimisation petits PC et release
  v1.7.1 (`1752fc1`, fusion `965df5c`), release v1.7.0 (`1ffa072`) ; détail dans
  `docs/PROGRESSION-AUTONOME.md`, `docs/AUDIT-RESEAU-F1.md`,
  `docs/JOUEURS-PERSISTANTS-F3.md` et `docs/PETITS-PC.md`.

## 5. Lot en cours

Aucun. Prochain lot : **F4 — chargement des chunks autour de plusieurs joueurs**.
G2 a été exécuté hors ordre, avant F4 ; G1 (audit des sauvegardes et politique de
version) et G3 (écriture robuste et mesure des sauvegardes) restent TODO.

## 6. Objectif exact du prochain lot (F4)

Lire `src/game.rs` (`update_hote`, streaming), `src/world.rs`, `src/serveur.rs`,
`tests/serveur_dedie.rs` et `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` §5.2 et §5.7.
Constater que l'hôte ne charge les colonnes qu'autour de son propre joueur ; définir
le chargement autour de chaque joueur actif (rayon borné, coût mesuré) sans casser la
simulation solo, les formats de sauvegarde (`monde.json` 52 clés, `FANALRG1`) ni le
protocole V2. Ajouter des tests avec deux joueurs éloignés et documenter les limites.
Ne pas toucher aux shaders, contrôles ni au gameplay. Mettre à jour
`docs/PROGRESSION-AUTONOME.md`, `ROADMAP` et `REPRISE`.

## 7. Fichiers touchés par G2 et la release v1.7.2

- G2 (commit `9c48805`) : `tests/fixtures/sauvegarde_p31c3/**`,
  `tests/fixtures/sauvegarde_p31c4/**`, `tests/fixtures/PROVENANCE.md`,
  `tests/fixtures_g2.rs`, `docs/G2-FIXTURES-DURABLES.md`, `.gitattributes`
  (`*.fnl binary`), `docs/ARCHITECTURE.md`, `docs/TESTS.md`.
- Release v1.7.2 : `Cargo.toml`, `crates/fanal-client/Cargo.toml`, `Cargo.lock`,
  `VERSIONS.md`, `actualites.json`, `outils/paquets/notes.md`,
  `src/etat_partie.rs` et `tests/meta_p31f3.rs` (tests figés sur la version courante,
  passés à 1.7.2), `docs/G2-FIXTURES-DURABLES.md`, `docs/ROADMAP-AUTONOME.md`,
  `docs/PROGRESSION-AUTONOME.md`, `docs/REPRISE-AUTONOME.md`.
- Inchangés volontairement : le reste de `src/`, `crates/*/src/`, `launcher/`, formats
  `monde.json` (52 clés) et `FANALRG1`, protocole V2, shaders, contrôles, gameplay.

## 8. Tests à relancer

```bash
export PATH="$HOME/.cargo/bin:$PATH" \
  PKG_CONFIG_PATH="$HOME/.local/alsa-pc" \
  LD_LIBRARY_PATH="$HOME/.local/alsa/usr/lib/x86_64-linux-gnu"
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo test --workspace --locked
cargo test --workspace --locked --features robot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo clippy --workspace --locked --all-targets --features robot -- -D warnings
cargo test --locked --test serveur_dedie
cargo test --locked --test fixtures_g2
python3 outils/verifier-serveur.py
python3 outils/site/verifier.py
```

Attendu (référence sur `main` + 3 tests G2) : 273 tests actifs, 0 échec, 5 ignorés
(std et robot) ; scripts code 0. Répartition : lib `fanal` 107, client 23,
`fanal-core` 19, launcher 23, `fanal-protocol` 53, `fanal-render` 7, `fanal-world` 13,
intégrations 28 (`meta_p31f3` 1, `monde_p31c4` 11, `protocole` 6, `sauvegarde_p31c3`
1 + 2 ignorés, `sauvegarde_p31c4` 1 + 2 ignorés, `serveur_dedie` 5, `fixtures_g2` 3) ;
1 ignoré `bench_monde`.
Si la VM est chargée (constaté le 30 et le 31 décembre 2026), les tests de génération
de colonnes peuvent dépasser leurs délais internes de 30 s en parallèle
(`serveur_dedie`, `sauvegarde_p31c4`) : lancer les sous-ensembles avec
`-- --test-threads=1` et relancer seul le test concerné. Commandes de validation
séparées utilisées : `cargo test --locked --lib -- --test-threads=1`,
`cargo test --workspace --locked --exclude fanal`, puis chaque test d'intégration
`cargo test --locked --test <nom>` (idem avec `--features robot`).

## 9. Problèmes connus

- Pas de GPU, pas d'affichage, pas d'audio, pas de Windows : validation visuelle/GPU et
  Windows impossibles localement.
- ALSA système absente : le client Linux exige l'ALSA locale ; le serveur s'en passe.
  Dans le bac à sable de la session du 31 décembre 2026 (soir), l'ALSA locale n'était
  pas installée : seuls les tests ciblés sans ALSA ont été relancés localement.
- `target/` n'est pas conservé entre sessions : recompiler après restauration.
- Limites réseau restantes dans `docs/AUDIT-RESEAU-F1.md` §3 ; limites F3 dans
  `docs/JOUEURS-PERSISTANTS-F3.md` ; limites de l'optimisation petits PC dans
  `docs/PETITS-PC.md` (gain FPS non mesuré, pas de GPU Windows local).
- Fixtures G2 : références reproductibles du format 1.7.0 (aucune sauvegarde
  historique antérieure disponible) ; l'ordre des colonnes de `regions/r.0.0.fnl` de C4
  dépend d'une `HashMap` (comparer le contenu par coordonnées, jamais les octets de ce
  fichier) ; champs non exercés (objets au sol, bêtes, barques, mélodies, cadres,
  balises, `Drop.v`) couverts par les tests JSON de `src/etat_partie.rs`.

## 10. Décisions déjà prises

- F1/F2 : protocole V2, JSON, trames, sauvegardes, shaders, contrôles et gameplay
  inchangés ; chaque validation F2 a un test local dédié.
- F3 : `monde.json` et `FANALRG1` inchangés ; profils dans `joueurs/<uuid>.json` ;
  identité UUID dérivée du nom car le protocole V2 n'a pas de champ d'identité ;
  sauvegarde à la déconnexion et dans `Game::save` ; échec d'écriture = sauvegarde en
  échec. Services et dépendances inchangés.
- v1.7.1 (petits PC) : classement de carte par type wgpu + nom ; sur carte intégrée
  ou logicielle MSAA 1, ombres 1024 et flou 4 niveaux sans toucher aux shaders
  existants ; repli logiciel automatique ; profil léger au premier lancement
  seulement (jamais un `reglages.json` existant) ; boutons de profil dans Graphismes
  qui ne touchent pas aux préférences personnelles ; `monde.json`, `FANALRG1`,
  protocole V2 et gameplay inchangés. `origin/main` est fusionné dans la branche
  avant le tag pour que le workflow puisse pousser `versions.json` sur `main` en
  avance rapide.
- G2 : fixtures durables dans `tests/fixtures/` (`sauvegarde_p31c3`,
  `sauvegarde_p31c4`), provenance et SHA-256 dans `docs/G2-FIXTURES-DURABLES.md`,
  test `tests/fixtures_g2.rs` sans variable d'environnement ; `*.fnl binary` dans
  `.gitattributes` ; comparaison des colonnes par coordonnées ; aucun code de
  production, format ni protocole modifié.
- Release v1.7.2 : version technique (G2 + 1.7.1 + 1.7.0), patch après la 1.7.1 ;
  `VERSIONS.md` fournit le titre et les notes à `versions.py` ; le workflow `Paquets`
  publie les 5 assets et pousse `versions.json` sur `main` ; launcher 0.3.1 inchangé.
- Ne pas modifier `Meta`/`Beast`/`Drop` sans politique de version (G1) ; pas de reset
  destructif, ne pas réécrire l'historique poussé.

## 11. Prochaine commande utile

`git log -8 --oneline && git status --short`, puis lire `docs/ROADMAP-AUTONOME.md` §8,
`docs/G2-FIXTURES-DURABLES.md`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` §5.2 et §5.7,
et ouvrir `src/game.rs`, `src/world.rs`, `src/serveur.rs`.

## 12. Prochaine étape après F4

F5 (synchronisation des chunks/snapshots mesurée), F6 (déconnexion / reconnexion /
robustesse, plafond `buf_out`, inactivité, identité opaque), puis G1 et G3
(sauvegardes : audit et politique de version, écriture robuste et mesures ; G2 fait),
H/I (benchmarks, charge), J/K/L (qualité, config, CI/distribution), M1 (validation
finale et rapport honnête).
