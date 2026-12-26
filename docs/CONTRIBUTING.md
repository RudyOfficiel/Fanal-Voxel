# Contribuer à FANAL

Merci de vouloir aider ! Ce guide explique comment préparer une modification. Pour l'installation et les commandes, voir la section « Développer » du [README](../README.md#développer) ; pour comprendre le code, voir [ARCHITECTURE.md](ARCHITECTURE.md).

## Avant de commencer

- Le projet est sous licence **MIT** (`LICENSE`). En proposant une modification, vous acceptez qu'elle soit publiée sous cette licence.
- Lisez [TODO.md](TODO.md) : les chantiers P0 et P1 sont les plus utiles.
- Le code, les commentaires et les messages de commit sont en **français**.

## Mettre en place le projet

1. Installer Rust stable et, sous Windows, les outils de compilation MSVC (voir le README).
2. Compiler : `cargo build --release --locked`.
3. Lancer : `target\release\fanal.exe` (ou `cargo run --release`).
4. Pour les tests : `cargo build --release --locked --features robot`, puis `--test <scénario>` avec `FANAL_MONDES` vers un dossier jetable.

## Vérifications avant d'envoyer une modification

| Commande | Ce qu'elle vérifie | État actuel |
|---|---|---|
| `cargo fmt --all --check` | formatage | passe |
| `cargo clippy --locked -- -D warnings` | pièges classiques, jeu livré | passe |
| `cargo clippy --locked --features robot -- -D warnings` | idem avec les outils de test | passe |
| `cargo test --locked` | tests unitaires sans GPU (sauvegardes, écrans de chargement, crédits) | passe (11 tests) |
| `cargo build --release --locked --features robot` puis `FANAL_MONDES=… fanal.exe --test nef` | scénario de fumée (utilisé par la CI de publication) | passe sous Windows avec carte graphique (ou `FANAL_API=logiciel`) |

- La CI (`.github/workflows/ci.yml`) rejoue formatage, Clippy et tests sans GPU sur chaque pull request et sur `main` : Ubuntu pour le formatage, Clippy et `cargo test`, Windows pour `cargo test --release` (sauvegardes répétées) et `cargo build --release`. Une pull request doit être verte.
- Corrigez au moins les nouveaux avertissements que vous introduisez.
- Si votre changement touche un comportement couvert par un scénario, lancez-le (liste dans [TESTS.md](TESTS.md)) et dites-le dans votre message.
- Les lints conservés volontairement sont déclarés avec leur raison : `too_many_arguments` dans `Cargo.toml`, `dead_code` pour les identifiants de blocs et l'atlas, `cfg_attr(not(feature = "robot"), allow(dead_code))` dans `src/main.rs` pour le code réservé aux outils de test.
- Le dépôt est formaté avec `cargo fmt` : lancez-le avant d'envoyer.

## Conventions de code

- **Langue** : identifiants, commentaires et textes affichés en français (`Game`, `World`, `Sec`, `Stack`, `Truelle`…). Gardez ce style.
- **Style** : le dépôt suit `cargo fmt` (rustfmt par défaut, 100 colonnes) et Clippy reste propre avec `-D warnings`. Ne mélangez pas un autre style.
- **Commentaires** : expliquez le *pourquoi* (une règle de jeu, une contrainte de rendu), pas le *comment*. Les en-têtes `//!` en tête de fichier décrivent le rôle du module : tenez-les à jour.
- **Ajout de champ dans `Meta`** (`src/game.rs`) : mettez `#[serde(default)]` pour que les anciens mondes se chargent encore, et pensez à `Game::save`. Le scénario `anciens` relit et réécrit tous les mondes de `FANAL_MONDES`.
- **Nouveau bloc** : `src/blocks.rs` (identifiant et métadonnées sur 16 bits), puis maillage (`src/mesh.rs`) et rendu au besoin. Vérifiez le catalogue créatif (`items::all`) : le scénario `batir` refuse les doublons.
- **Nouveau réglage** : `Settings` dans `src/app.rs` (sérialisé dans `reglages.json`).
- **Nouvelle créature** : `src/mobs.rs` (comportement) et `src/sculpt.rs` / `src/models.rs` (modèle voxel).
- **Texte affiché** : il est en français dans le code ; l'interface passe par `ui.rs` et l'atlas.

## Ajouter un test

Deux familles de tests :

- **Tests unitaires sans GPU** (`#[cfg(test)]` dans `src/save.rs`, `src/game.rs`, `src/chargement.rs` et `src/credits.rs`) : format des régions, refus des colonnes abîmées, mise de côté `.corrompu`, remplacement atomique répété, copie de secours `monde.json.bak`, progression et textes des écrans de chargement, noms cités par les crédits. Lancez-les avec `cargo test --locked` ; ils tournent aussi sous Windows dans la CI.
- **Scénarios du robot** (`src/tests.rs`), avec le rendu actif. Pour en ajouter un :

1. écrire une fonction `fn mon_scenario(b: &mut Bot)` qui crée un monde (`Game::create("Essai …", "fanal", …)`), appelle `b.a.play(g)` puis `b.load()` ;
2. vérifier chaque point avec `b.check("description", condition)` ;
3. ajouter la branche `"mon_scenario" => mon_scenario(b),` dans `tests::run` (`src/tests.rs`) ;
4. compléter le tableau des scénarios dans [TESTS.md](TESTS.md).

Un test doit être déterministe (mêmes graines, mêmes gestes), dire ce qu'il mesure dans son message et laisser un dossier propre dans `FANAL_MONDES`.

## Commits

- Un commit par sujet. Message court en français, à l'impératif ou au présent, comme l'historique existant (« Importe FANAL v1.0.3… », « Corrige… »).
- Expliquez pourquoi dans le corps du message si ce n'est pas évident.
- Ne commitez pas `target/`, `mondes/`, les photos ou les journaux de plantage (déjà dans `.gitignore`).

## Signaler un bug

Indiquez : la version (`Cargo.toml`), le système et la carte graphique, ce que vous faisiez, ce que vous attendiez, ce qui s'est passé. Joignez `mondes/plantage.log` et, si possible, une capture (F2). Un moyen de reproduire avec un scénario du robot est idéal.
