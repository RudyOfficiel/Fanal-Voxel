# G2 — Fixtures durables de sauvegarde (provenance documentée)

**Statut** : VALIDE (31 décembre 2026). Lot G2 de la feuille de route autonome
(`docs/ROADMAP-AUTONOME.md`). Aucun format de sauvegarde, aucun code de production,
aucun protocole et aucun shader ne sont modifiés : le lot ajoute deux sauvegardes de
référence versionnées dans le dépôt, un test d'intégration automatique et la présente
documentation de provenance.

**Intégration** : commit G2 `9c48805`, rejoué sur `origin/main` (`8147c6b`, v1.7.1) le
31 décembre 2026, puis publié dans la release technique **v1.7.2** (paquet 1.7.2).
Aucun contenu des fixtures n'est modifié par ce rejeu.

## 1. État avant G2

- `tests/sauvegarde_p31c3.rs` et `tests/sauvegarde_p31c4.rs` vérifient l'aller-retour
  d'une sauvegarde créée à la volée. Leurs tests `reference_p31c3_creer`,
  `reference_p31c3_relire`, `reference_p31c4_creer` et `reference_p31c4_relire` sont
  ignorés par défaut : ils écrivent ou relisent une référence **hors du dépôt**, via
  `FANAL_P31C3_REF` / `FANAL_P31C4_REF`.
- Les références utilisées pendant F2/F3 avaient été recréées le 30 décembre 2026 dans
  `/tmp` ; aucun fichier de sauvegarde n'était conservé dans le dépôt (voir
  `docs/P31-PLAN-CHECKPOINT-GIT.md` : « aucune fixture binaire interne »).
- Les tests unitaires verrouillaient déjà le JSON de `Meta` (`src/etat_partie.rs`),
  `monde.json` créé par le jeu (`tests/meta_p31f3.rs`) et le codec des régions
  (`crates/fanal-world/src/save.rs`), mais aucune sauvegarde complète versionnée n'était
  relue automatiquement à chaque `cargo test`.

## 2. Fixtures livrées

Deux dossiers de sauvegarde complets sont ajoutés sous `tests/fixtures/`. Ils suivent
exactement le format existant d'un monde : `monde.json` (JSON `Meta` à 52 clés, version
`1.7.0`) et `regions/r.X.Z.fnl` (en-tête `FANALRG1`, colonnes zlib par région).

| Dossier | Monde | Graine | Position / apparition | Régions | Colonnes | Taille totale |
|---|---|---|---|---|---|---|
| `tests/fixtures/sauvegarde_p31c3/` | `Sauvegarde P3.1-C3` | `7` | `[8.5, 100.0, 8.5]` | 1 : `r.0.0.fnl` | 1 : `(0, 0)` | 20 098 octets |
| `tests/fixtures/sauvegarde_p31c4/` | `Sauvegarde P3.1-C4` | `1560805983` (`seed_from("fanal")`) | `[48.5, 92.0, -85.5]` (au-dessus du foyer du premier phare) | 3 : `r.-1.0.fnl`, `r.0.-1.fnl`, `r.0.0.fnl` | 4 : `(-1, 0)`, `(1, -3)`, `(0, 0)`, `(1, 1)` | 63 903 octets |

### 2.1 Référence C3 — une région, une colonne

- `monde.json` : 6 983 octets, 52 clés, `version = "1.7.0"`, `pvp = true`, `fresh = false`,
  `sel = 1`, `hp = 20.0`, `food = 20.0`.
- Blocs modifiés : `(9, 100, 9)` verre, `(10, 100, 9)` terre, `(11, 100, 9)` brique,
  `(8, 100, 10)` coffre, `(8, 100, 11)` fourneau.
- Sac (36 cases) : baies ×12, planche d'aubier ×7, outil de rang 1 d'usure 37, lingot de
  cuivre ×64 (case 35) ; équipement : manteau de fibre, fanal.
- Coffre `(8, 100, 10)` : 27 cases, planche d'aubier ×9 (case 0), lingot de cuivre ×3
  (case 5), houille ×17 (case 26).
- Fourneau `(8, 100, 11)` : cuivre brut ×5, houille ×2, lingot de cuivre ×1 ; `burn`
  12,5, `burn_max` 80,0, `cook` 2,25.
- Néf en vol à `[20.0, 108.0, 20.0]` : 3 blocs (cœur, planche d'aubier, verre), 1 coffre
  (éclat ×4), 1 fourneau (fer brut ×2, houille ×1, cuisson 0,5).
- `regions/r.0.0.fnl` : 13 115 octets ; colonne `(0, 0)`, données zlib de 13 095 octets,
  contenu décompressé de 262 432 octets (sections `Uni`/`Dense` et 128 teintes).

### 2.2 Référence C4 — trois régions, quatre colonnes, structure générée

- `monde.json` : 6 994 octets, 52 clés, `version = "1.7.0"`, `pvp = true`, `fresh = false`,
  `sel = 1`, `hp = 20.0`, `food = 20.0`.
- Structure générée : le premier phare de la graine `fanal` est en `(48, 90, -86)`
  (colonne `(1, -3)`) ; son foyer (`FOYER`) est vérifié après relecture.
- Huit blocs modifiés dans quatre colonnes et trois régions : `(5, 110, 5)` verre,
  `(6, 110, 5)` terre, `(5, 110, 6)` brique, `(-10, 110, 10)` verre, `(-11, 110, 10)` terre,
  `(60, 110, -74)` brique, `(40, 110, 40)` terre, `(40, 110, 41)` verre.
- Coffre `(5, 111, 5)` et fourneau `(6, 111, 5)` : mêmes contenus que C3 ; sac,
  équipement et néf identiques à C3. Le registre différentiel P2.1 reconstruit après
  relecture compte 10 entrées (8 blocs + coffre + fourneau).
- `regions/r.-1.0.fnl` : 13 284 octets ; colonne `(-1, 0)`, zlib 13 264 octets, décompressé
  262 432 octets.
- `regions/r.0.-1.fnl` : 17 988 octets ; colonne `(1, -3)`, zlib 17 968 octets, décompressé
  327 968 octets (contenu de la colonne du phare).
- `regions/r.0.0.fnl` : 25 637 octets ; deux colonnes, `(1, 1)` (zlib 13 022 octets) puis
  `(0, 0)` (zlib 12 583 octets), chacune de 262 432 octets décompressés.

## 3. Provenance

### 3.1 Origine exacte

- **Date de génération** : 31 décembre 2026 (VM Linux x86_64, Ubuntu 24.04.5, 2 vCPU,
  3 Gio de RAM, sans GPU ni ALSA).
- **Code** : commit `1ffa072` (« Corrige le nom d'étape YAML de la CI et documente la
  release v1.7.0 »), branche `freebuff/ff20db03b8559143c296332e`, paquet `fanal` **1.7.0**.
  Aucun code de sauvegarde, de monde, de protocole ou de rendu n'a été modifié pour le lot.
- **Chaîne d'outils** : `cargo 1.101.0 (6b5fa4792 2026-12-16)`,
  `rustc 1.101.0 (4fe83d837 2026-12-22)`, `rustfmt 1.12.0`, `clippy 0.1.101`.
- **Générateur** : les deux tests manuels ignorés existants, sans aucune retouche des
  fichiers produits :

```sh
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p tests/fixtures
FANAL_P31C3_REF="$PWD/tests/fixtures/sauvegarde_p31c3" \
  cargo test --locked --test sauvegarde_p31c3 reference_p31c3_creer -- --ignored --exact
FANAL_P31C4_REF="$PWD/tests/fixtures/sauvegarde_p31c4" \
  cargo test --locked --test sauvegarde_p31c4 reference_p31c4_creer -- --ignored --exact
```

Résultats : code 0 pour chaque commande, `1 passed; 0 failed; 2 filtered out` (C3 en
0,71 s, C4 en 5,20 s). Les dossiers de sortie n'existaient pas avant la commande.

### 3.2 Rapport aux références F3

Ce sont des **références reproductibles du format 1.7.0**, pas des sauvegardes
historiques d'une version publiée antérieure : aucune sauvegarde antérieure au dépôt
n'est disponible dans l'environnement (même limite que dans
`docs/P31-F3-DECOUPLAGE-META.md` § 11.1). Comparaison mesurée avec les empreintes F3 :

- `sauvegarde_p31c3/monde.json` et `sauvegarde_p31c4/monde.json` sont identiques octet
  pour octet aux références F3 (`6f5a601d…0c21` et `573a07f4…6fbc`), à un détail près :
  `"version": "1.7.0"` remplace `"version": "1.6.0"` (même longueur, donc mêmes tailles
  de 6 983 et 6 994 octets). Après cette substitution, les SHA-256 recalculés sont
  exactement ceux du document F3.
- `sauvegarde_p31c3/regions/r.0.0.fnl` (`aa10881d…6b7`), `sauvegarde_p31c4/regions/r.-1.0.fnl`
  (`dbba0d0f…563c`) et `sauvegarde_p31c4/regions/r.0.-1.fnl` (`d3e32a31…c925`) sont
  identiques octet pour octet aux références F3.
- `sauvegarde_p31c4/regions/r.0.0.fnl` porte les mêmes colonnes et les mêmes données
  compressées que la référence F3, mais **l'ordre des deux colonnes dans le fichier
  n'est pas garanti** : `Store::flush` itère une `HashMap`. La fixture versionnée a
  l'ordre `(1, 1)` puis `(0, 0)` (`d94b0e30…849d`, déjà relevé en E4-C) ; trois
  régénérations successives ont donné l'ordre `(0, 0)` puis `(1, 1)` (`d6ac33f1…55e7`,
  relevé en F3). Le contenu par colonne est identique ; les tests comparent le contenu
  indexé par coordonnées, jamais l'ordre des octets de ce fichier.

La stabilité de `monde.json` et des régions à une colonne a été vérifiée par trois
régénérations successives de C4 dans `/tmp` (mêmes SHA-256 à chaque fois).

### 3.3 Limites de provenance

- Fixtures créées par le code 1.7.0 du dépôt, pas par un binaire de release publié.
- Elles ne remplacent pas une politique de version (lot G1) ni les mesures d'écriture
  robuste (lot G3) : ce sont des références de lecture et de compatibilité.
- Champs non exercés par ces deux fixtures (vides ou par défaut) : objets au sol, bêtes,
  barques, mélodies, cadres, balises, `Drop.v` ignoré. Ils restent couverts par les tests
  unitaires JSON de `src/etat_partie.rs`.

## 4. Empreintes SHA-256 des fichiers versionnés

| Fichier | Taille (octets) | SHA-256 |
|---|---:|---|
| `tests/fixtures/sauvegarde_p31c3/monde.json` | 6 983 | `e9ebd390a08d9e939ab94b575ae91860b4b74db2e23884ea7880f49051d52828` |
| `tests/fixtures/sauvegarde_p31c3/regions/r.0.0.fnl` | 13 115 | `aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7` |
| `tests/fixtures/sauvegarde_p31c4/monde.json` | 6 994 | `8c4fe1944be863966490547fec4b0f88bc0205f459081476767e24ab7922f894` |
| `tests/fixtures/sauvegarde_p31c4/regions/r.-1.0.fnl` | 13 284 | `dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c` |
| `tests/fixtures/sauvegarde_p31c4/regions/r.0.-1.fnl` | 17 988 | `d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925` |
| `tests/fixtures/sauvegarde_p31c4/regions/r.0.0.fnl` | 25 637 | `d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d` |

La même liste, avec les commandes de génération, se trouve dans
`tests/fixtures/PROVENANCE.md`. Les empreintes sont recopiées dans la constante
`FICHIERS_C3` / `FICHIERS_C4` de `tests/fixtures_g2.rs` : toute modification, même d'un
octet, d'une fixture fait échouer le test.

`.gitattributes` marque `*.fnl binary` pour que les octets des régions ne subissent
aucune conversion de fin de ligne sur un poste Windows.

## 5. Tests automatiques ajoutés (`tests/fixtures_g2.rs`)

Trois tests actifs, sans variable d'environnement et sans `#[ignore]`. Ils lisent les
fixtures depuis `CARGO_MANIFEST_DIR/tests/fixtures`, travaillent toujours sur une copie
dans un dossier temporaire et vérifient à la fin que la fixture d'origine est intacte.

1. `fixtures_durables_empreintes_provenance_et_colonnes` : liste exacte des fichiers de
   chaque fixture (aucun `monde.json.bak`, `.tmp` ou `.corrompu`), SHA-256 épinglés,
   `monde.json` à 52 clés et version `1.7.0`, `Meta` relu, en-tête `FANALRG1`, colonnes
   rattachées à leur région et sans doublon, noms, graines, positions, équipement et
   ensembles de colonnes attendus (`(0, 0)` pour C3 ; `(-1, 0)`, `(1, -3)`, `(0, 0)` et
   `(1, 1)` pour C4, position au-dessus du foyer du premier phare).
2. `fixture_c3_relue_verifiee_et_stable` : copie de C3, ouverture avec `Game::open`
   (rayon 1), vérification des blocs, du sac, de l'équipement, du coffre, du fourneau et
   de la néf, sauvegarde, contrôle de `monde.json.bak` identique octet pour octet au
   `monde.json` de la fixture, absence de temporaire ou de fichier en quarantaine,
   contenu des régions inchangé, `monde.json` sauvegardé à la version courante, seconde
   relecture sans écriture.
3. `fixture_c4_relue_verifiee_et_stable` : même parcours pour C4 (rayon 4, quatre
   colonnes), avec en plus le foyer du phare généré et le registre P2.1 reconstruit
   (`diff_entrees() == 10`).

Le SHA-256 est calculé par une petite fonction locale au fichier de test (aucune
dépendance ajoutée), d'abord vérifiée sur les vecteurs connus de la chaîne vide et de
`"abc"`.

Lorsqu'une copie est sauvegardée, `monde.json` de la copie passe à la version du paquet
courant (`env!("CARGO_PKG_VERSION")`, `1.7.2` pour la release) ; la fixture versionnée
garde `version = "1.7.0"` et n'est jamais modifiée.

Les quatre outils manuels ignorés existants (`reference_p31c3_creer`,
`reference_p31c3_relire`, `reference_p31c4_creer`, `reference_p31c4_relire`) restent
inchangés et disponibles pour créer ou relire une référence externe.

## 6. Régénération (procédure)

Une fixture durable ne se modifie pas à la main. Pour la régénérer à l'identique, partir
du commit de provenance dans un worktree séparé (pour conserver `"version": "1.7.0"`),
puis recopier les dossiers produits :

```sh
git worktree add /tmp/fanal-g2 1ffa072
cd /tmp/fanal-g2
export PATH="$HOME/.cargo/bin:$PATH"
rm -rf /tmp/g2-ref && mkdir -p /tmp/g2-ref
FANAL_P31C3_REF=/tmp/g2-ref/sauvegarde_p31c3 \
  cargo test --locked --test sauvegarde_p31c3 reference_p31c3_creer -- --ignored --exact
FANAL_P31C4_REF=/tmp/g2-ref/sauvegarde_p31c4 \
  cargo test --locked --test sauvegarde_p31c4 reference_p31c4_creer -- --ignored --exact
cp -r /tmp/g2-ref/sauvegarde_p31c3 /tmp/g2-ref/sauvegarde_p31c4 tests/fixtures/
sha256sum tests/fixtures/sauvegarde_p31c*/monde.json tests/fixtures/sauvegarde_p31c*/regions/*.fnl
```

Ensuite : reporter les tailles et SHA-256 dans ce document, dans
`tests/fixtures/PROVENANCE.md` et dans `FIXTURES_C3` / `FIXTURES_C4` de
`tests/fixtures_g2.rs`, puis relancer `cargo test --locked --test fixtures_g2`. Attention :
`regions/r.0.0.fnl` de C4 peut sortir avec les colonnes dans l'autre ordre (contenu
identique, SHA-256 différent) ; adopter l'ordre produit et mettre à jour l'empreinte.
Pour une **nouvelle** référence à une version ultérieure, utiliser le commit courant et
nommer un nouveau dossier plutôt que d'écraser une fixture existante.

## 7. Validation exécutée

Environnement : Linux x86_64, 2 vCPU, 3 Gio de RAM, Rust 1.101.0, sans GPU ni ALSA
système. Les tests ciblés ci-dessous compilent le paquet racine `fanal` et `fanal-world`
sans dépendance graphique. Rejeu sur `origin/main` (`8147c6b`) + G2, paquet `fanal`
**1.7.2**, le 31 décembre 2026 :

| Commande | Code | Résultat |
|---|---:|---|
| `cargo test --locked --test fixtures_g2` | 0 | 3 passés, 0 échec, 0 ignoré (10,78 s) |
| `cargo test --locked --test sauvegarde_p31c3 --test sauvegarde_p31c4` | 0 | C3 : 1 passé, 2 ignorés ; C4 : 1 passé, 2 ignorés |
| `cargo test --locked --test protocole` | 0 | 6 passés, 0 échec |
| `cargo test --locked --test meta_p31f3` | 0 | 1 passé, 0 échec |
| `cargo test --locked -p fanal --lib -- --test-threads=1` | 0 | 107 passés, 0 échec |
| `cargo test --locked -p fanal-world` | 0 | 13 passés, 0 échec |
| `cargo test --locked -p fanal-launcher` | 0 | 23 passés, 0 échec |
| `cargo fmt --all -- --check` | 0 | aucun écart |
| `cargo clippy --locked -p fanal --all-targets -- -D warnings` | 0 | aucun avertissement |
| `python3 outils/verifier-serveur.py` | 0 | 25 paquets, interdits absents |
| `python3 outils/site/verifier.py` | 0 | 5 boutons, 10 images, 9 questions FAQ, 127 glyphes |

Non relancés dans cette session : tests du workspace complet (`fanal-client`,
`fanal-render`) faute d'ALSA système et de GPU dans le bac à sable ;
`tests/serveur_dedie.rs` et les scénarios robot, non touchés par le lot. Aucun code de
production n'est modifié par G2 ; pour la release v1.7.2, seuls les numéros de version
(`Cargo.toml`, `crates/fanal-client/Cargo.toml`, `Cargo.lock`) et les tests figés sur la
version courante (`src/etat_partie.rs`, `tests/meta_p31f3.rs`, passés à `1.7.2`)
changent. Le graphe, les binaires et le protocole V2 restent ceux validés aux lots
précédents (`VERSION_PROTOCOLE = 2` inchangé, `monde.json` 52 clés, `FANALRG1`).

## 8. Fichiers ajoutés ou modifiés

- `tests/fixtures/sauvegarde_p31c3/{monde.json, regions/r.0.0.fnl}`
- `tests/fixtures/sauvegarde_p31c4/{monde.json, regions/r.-1.0.fnl, regions/r.0.-1.fnl, regions/r.0.0.fnl}`
- `tests/fixtures/PROVENANCE.md`
- `tests/fixtures_g2.rs`
- `.gitattributes` (ajout de `*.fnl binary`)
- `docs/G2-FIXTURES-DURABLES.md` (ce document)
- `docs/ROADMAP-AUTONOME.md`, `docs/PROGRESSION-AUTONOME.md`, `docs/REPRISE-AUTONOME.md`,
  `docs/ARCHITECTURE.md`, `docs/TESTS.md` (suivi et références)

Commit G2 : `9c48805` (« Ajoute les fixtures durables de sauvegarde (G2) »), rejoué sur
`origin/main` (`8147c6b`, v1.7.1) le 31 décembre 2026, puis publié dans la release
technique **v1.7.2** (`Cargo.toml`, `crates/fanal-client/Cargo.toml` et `Cargo.lock` en
1.7.2, `VERSIONS.md`, `actualites.json`, `outils/paquets/notes.md`).
