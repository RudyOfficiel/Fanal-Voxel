# Contribuer à FANAL

Merci de vouloir améliorer FANAL. Ce guide dit **comment préparer, vérifier et proposer** une modification. Il explique aussi les règles implicites du projet, pour éviter les allers-retours en revue : FANAL est un jeu autonome, tout est généré par le code, et un monde sauvegardé ne doit jamais être cassé par une mise à jour.

![Écran de création d'un monde](../captures/v1.0.7-creation.png)

*Un écran modifié se vérifie avec le jeu et se capture avec l'outil `robot` (`--menu`). Ici, l'écran de création d'un monde en v1.0.7.*

## Avant de commencer

- **Licence** : le projet est publié sous licence MIT (`LICENSE`). En proposant une modification, vous acceptez qu'elle soit publiée sous la même licence.
- **Langue** : le code, les commentaires, les messages et la documentation sont en **français**. Écrivez les identifiants et les messages en français, comme le reste du dépôt (`Game`, `Joueur`, `monde.json`, « Créer un serveur », etc.).
- **Originalité** : n'ajoutez aucun contenu externe (texture, son, police, modèle, icône, texte) venant d'un autre jeu ou d'une banque d'images. Le projet fabrique tout par code ; une ressource externe poserait une question de licence et casserait cette règle.
- **Périmètre** : une proposition = un sujet. Un correctif de sauvegarde et une refonte d'interface dans la même branche sont difficiles à relire et à annuler séparément.

## Mise en place

### Outils nécessaires

1. **Rust stable** (édition 2021) et Cargo. Les versions sont figées dans `Cargo.lock` : compilez toujours avec `--locked`.
2. **Git**.
3. Sous **Windows 10/11 64 bits** (plateforme cible du jeu) : Visual Studio Build Tools, charge de travail « Développement Desktop en C++ », pour l'éditeur de liens MSVC.
4. Sous **Linux** (développement seulement) : le paquet `libasound2-dev` pour `cpal`.
5. macOS n'est plus pris en charge : ne pas ouvrir de demande pour cette cible.

### Récupérer et compiler

```sh
git clone https://github.com/RudyOfficiel/Fanal-Voxel.git
cd Fanal-Voxel
cargo build --release --locked
```

L'exécutable est `target\release\fanal.exe` sous Windows. En développement, `cargo run` suffit ; la console reste ouverte et les messages de débogage s'affichent.

### Version de test avec le robot

Les scénarios et les outils de capture ne sont compilés qu'avec la fonctionnalité `robot` :

```sh
cargo build --release --locked --features robot
```

Le binaire obtenu contient `--test`, `--menu`, `--capture`, etc. Le jeu livré, lui, est compilé **sans** cette fonctionnalité. Ne vous appuyez jamais sur `tools.rs` ou `tests.rs` dans du code de jeu : le jeu ne les verrait pas dans la compilation de publication.

## Vérifications avant d'envoyer

La CI applique ces contrôles. Lancez-les avant de proposer une branche pour gagner du temps.

| Commande | Ce qu'elle vérifie | Quand |
|---|---|---|
| `cargo fmt --all -- --check` | formatage | toute modification de code |
| `cargo clippy --locked -- -D warnings` | avertissements bloqués sans `robot` | toute modification de code |
| `cargo clippy --locked --features robot -- -D warnings` | avertissements bloqués avec `tests.rs` et `tools.rs` | modification des tests, outils ou API partagée |
| `cargo test --locked` | 11 tests unitaires sans GPU | sauvegarde, chargement, crédits, listage des mondes |
| `cargo build --release --locked` | le jeu livré (sans `robot`) compile | avant de conclure |
| `cargo test --locked --release` sous Windows | tests unitaires en optimisé, dont les écritures répétées | si vous touchez à la sauvegarde ou au système de fichiers |
| `FANAL_MONDES=… fanal.exe --test nef` | test de fumée du moteur complet | toute modification du monde, du rendu ou de la partie |
| `python3 outils/site/verifier.py` | fichiers, liens, ressources et police du site | toute modification de `site/`, `outils/site/` ou `src/font.rs` |
| scénarios ciblés (`--test coop`, `--test hameau`, etc.) | la fonctionnalité touchée | selon le tableau ci-dessous |

Sous PowerShell, pour un scénario :

```powershell
$env:FANAL_MONDES = "$env:TEMP\fanal-essai"
target\release\fanal.exe --test coop
```

`FANAL_MONDES` est **obligatoire** pour le robot : il ne doit jamais écrire dans vos vrais mondes.

### Quels scénarios lancer selon la modification ?

| Vous touchez… | Lancez au minimum |
|---|---|
| `src/joueur.rs`, `Deref` de `Game`, sauvegarde du joueur | `coop`, `base`, `partie` |
| `src/reseau.rs`, écrans « Héberger » / « Rejoindre », pas fixe de l'hôte | `multi`, `coop`, `base` |
| `src/world.rs`, `src/gen.rs`, `src/mesh.rs` | `base`, `grotte`, `hameau`, `nef`, `singe7` |
| lumière, lentilles, miroirs, vitraux, équerre | `rayon`, `vitrail`, `equerre`, `chant` |
| bêtes, Léviathan, gobe-lueur, hameaux | `betes`, `levi`, `gobe`, `hameau` |
| mer, barque, temples | `mer` |
| nef, Cœur d'aéronef, épaves | `nef` |
| écrans, crédits, multijoueur, menus | `credits`, `coop`, `multi`, `chargement`, `touches` |
| chargement, sauvegarde | `chargement`, `base`, `coop`, `cargo test --locked` |
| rendu, shaders, arènes | `base`, `nef`, `photo`, et une capture `--capture` ou `--menu` |

La liste complète des scénarios et ce qu'ils couvrent est dans [TESTS.md](TESTS.md).

### Formatage et Clippy : pourquoi c'est bloquant

Le formatage automatique évite les différences de style dans les diffs. Clippy avec `-D warnings` empêche une classe entière de défauts (comparaisons inutiles, copies cachées, boucles dangereuses, `unwrap` suspects) d'entrer dans le dépôt. Le projet est configuré pour être propre **avec et sans** `robot` : sans `robot`, `src/main.rs` autorise les éléments morts réservés aux outils (`#![cfg_attr(not(feature = "robot"), allow(dead_code))]`), mais le reste du code doit rester sans avertissement.

## Où se trouve quoi

| Vous voulez changer… | Fichier(s) | À savoir |
|---|---|---|
| un bloc, sa forme, son étiquette | `src/blocks.rs` (constantes `B_*`), `src/textures.rs` (texture), `src/mesh.rs` (géométrie) | les identifiants de blocs sont écrits dans les sauvegardes : ne réutilisez jamais un identifiant existant pour un autre bloc |
| un objet, une recette, du troc | `src/items.rs`, `src/inv.rs` | gardez les recettes lisibles et vérifiez le prix en jeu |
| une règle de jeu | module du domaine (`survie.rs`, `mobs.rs`, `nef.rs`, `optique.rs`, `chant.rs`, `hameaux.rs`…) via `impl Game` | ne mettez pas d'accès réseau ni de rendu dans la logique |
| un champ de joueur (sac, santé, main…) | `src/joueur.rs` | tout l'état propre à un joueur va dans `Joueur`, pas dans `Game` ; le solo y accède par `Deref`, le multi par `joueurs[i]` |
| un champ sauvegardé | `Meta` dans `src/game.rs`, `Game::save` / `Game::open` | ajoutez `#[serde(default)]` : les anciens `monde.json` doivent continuer à se charger |
| les réglages | `src/app.rs` (`Settings`), écran Réglages | ajoutez une valeur par défaut dans `Default`, et pensez à `reglages.json` existant |
| les touches | `src/touches.rs`, `src/input.rs` | les touches sont lues par position physique ; ne codez pas une lettre en dur |
| un écran ou un bouton | `src/app.rs` (`Screen`), `src/ui.rs` (primitives, thème) | ajoutez un scénario `robot` si l'écran est nouveau (voir `credits`, `coop` et `multi`) |
| le réseau local | `src/reseau.rs`, méthodes réseau de `Game` et `App` | gardez l'hôte comme seule autorité ; `multi` doit passer |
| le menu, une capture | `--menu` dans `src/tools.rs` | une capture de doc se produit avec `robot`, pas avec une image retouchée |
| le site web | `site/` (page, style, script), `outils/site/` (police, images, vérification) | sans dépendance ni ressource externe ; après un changement de `src/font.rs`, relancer `python3 outils/site/police.py` ; après une nouvelle capture, `python3 outils/site/images.py` ; puis `python3 outils/site/verifier.py` |
| l'écran de chargement | `src/chargement.rs` | la barre ne doit jamais reculer ; ajoutez ou adaptez un test unitaire |
| l'audio | `src/audio.rs` | synthèse procédurale ; pas de fichier externe |
| le rendu, un shader | `src/render.rs`, `src/shaders/*.wgsl` | toute allocation GPU passe par les arènes ; un échec doit être signalé, jamais ignorer une section |
| un modèle de créature | `src/sculpt.rs`, `src/models.rs` | voxels de 1/16 de bloc, tout en code |
| la génération | `src/gen.rs`, `src/ruins.rs`, `src/hameaux.rs`, `src/meteo.rs` | doit rester déterministe pour une graine donnée |
| un test ou un scénario | module concerné (`#[cfg(test)]`) pour un test unitaire ; `src/tests.rs` pour un scénario | voir [TESTS.md](TESTS.md) |

Avant d'ajouter une méthode à `Game`, demandez-vous si elle a sa place dans un module existant. Le [TODO.md](TODO.md) note que `Game` et `app.rs` sont déjà très gros : ne les agrandissez pas sans nécessité.

## Conventions de code

### Style général

- `cargo fmt` fait foi. Pas de débat de style en revue.
- Noms en **français** pour les types, méthodes et variables du jeu (`Joueur`, `monde`, `hameau`, `penombre`…), en anglais pour ce qui épouse une API externe (`wgpu`, `winit`).
- Les commentaires expliquent **pourquoi** (une contrainte, un incident passé, une raison de gameplay), pas ce que la ligne fait déjà. Un commentaire utile du dépôt : « pourquoi `save::remplacer` réessaie le renommage ».
- Les messages affichés au joueur sont des phrases courtes, sans jargon technique quand c'est possible. Un incident technique va dans `plantage.log`, un message compréhensible va à l'écran.
- Pas de `unwrap()` sur une entrée de fichier, une donnée de sauvegarde ou une valeur venue du réseau. En cas de donnée invalide, refusez proprement, signalez et continuez si possible.
- Pas de dépendance nouvelle sans raison forte : le projet tient avec peu de bibliothèques et se compile hors ligne (`--offline`). Toute nouvelle dépendance doit être justifiée dans la demande et figée dans `Cargo.lock`.

### Sauvegarde et compatibilité

C'est le point le plus sensible du projet : un joueur peut avoir des dizaines d'heures dans un monde.

- **Ne changez pas le sens d'un champ existant** de `Meta`, d'un identifiant de bloc ou d'un objet. Ajoutez, ne réutilisez pas.
- Tout nouveau champ de `Meta` ou de `Settings` doit supporter l'absence dans un ancien fichier (valeur par défaut de `#[serde(default)]`).
- Le format des régions `r.X.Z.fnl` est strict : le décodeur refuse les octets en trop, les tailles inattendues et les étiquettes inconnues. Ne relâchez pas ces contrôles pour « faire passer » une donnée douteuse ; ajoutez le cas dans les tests.
- Toute écriture passe par un fichier `.tmp`, `sync_all`, puis `save::remplacer` (jamais un `write` direct sur le fichier final).
- Un incident de sauvegarde doit remonter (`Store::prendre_erreurs` → toast + `plantage.log`), pas être avalé par un `let _ = …`.
- Les tests de sauvegarde sont dans `src/save.rs` et `src/game.rs` ; lancez-les sous Windows en release pour les écritures répétées.

### Performance et mémoire GPU

- Le fil principal ne doit pas bloquer : génération, lumière et maillage passent par les `Job` de `world.rs`.
- Toute nouvelle géométrie passe par les arènes de `Renderer` ; ne créez pas un tampon par section sans nécessité.
- Les réserves des arènes ont déjà causé un incident : une allocation qui échoue doit **signaler** et ne jamais laisser une section à moitié insérée. Testez la croissance avec `FANAL_ARENE_ESSAI`.
- Une boucle par image ne doit pas allouer de grandes structures ni parcourir tout le monde : bornez par la distance de chargement ou par un cache.

### Multijoueur (réseau local)

- Le nouvel état propre à un joueur va dans `Joueur` (`src/joueur.rs`), jamais dans `Game`.
- Le code solo peut encore utiliser les champs directs (`g.pl`, `g.inv`…) grâce au `Deref` de `Game` vers le joueur actif. Dans le code explicitement multi-joueurs, utilisez `g.joueurs[i]` ou `g.joueur_mut(i)`.
- L'hôte fait autorité : le monde, le temps, les blocs et la sauvegarde restent chez lui (`update_hote`, `pas_distant`). Un invité (`RoleJeu::Invite`) envoie ses entrées (`EntreeJoueur`) et applique ce que l'hôte envoie (`update_invite`, `recevoir_bloc`, `appliquer_etat`) ; il ne simule jamais le monde et ne sauvegarde jamais (`Game::save` sort tôt).
- Le réseau reste en `std::net` et `serde_json`, sans nouvelle dépendance. TCP porte l'arrivée (`Bonjour`), le monde initial (`Bienvenue`), les blocs et `Ferme` ; UDP porte les entrées et les instantanés d'état. Les fils réseau ne bloquent pas le fil principal : tout passe par des canaux lus par `App::reseau_evenements`.
- Ne mélangez pas la sauvegarde des joueurs 1..3 avec celle de l'hôte tant que le format n'est pas décidé : aujourd'hui `Game::save` écrit le joueur 0 dans `Meta`.
- « Créer un serveur » n'est actif que parce que le scénario `multi` passe : toute modification du réseau ou des écrans multijoueur doit rejouer `multi` (et `coop`). N'ajoutez pas de bouton actif qui n'a pas d'implémentation et de test derrière.

## Ajouter un test

Deux cas :

1. **Règle sans GPU** (format, calcul, progression, texte) → un test unitaire `#[cfg(test)] mod tests` dans le module concerné. Il s'exécute avec `cargo test --locked` sur toutes les machines et dans la CI.
2. **Parcours de jeu** (entrées, rendu, monde, interface) → un scénario dans `src/tests.rs`. Suivez les scénarios voisins (`credits`, `coop`, `multi`, `chargement`, `nef`) : créez un `Bot`, partez d'un monde neuf, simulez les entrées, utilisez `check!` pour nommer chaque vérification, et rendez le bilan.

Règles pour un bon test :

- Il doit **échouer** avant le correctif. Si possible, constatez-le d'abord.
- Il vérifie un comportement observable (bloc, inventaire, position, écran, fichier), pas l'appel interne d'une méthode.
- Il ne dépend pas d'un `sleep` long ni de la vitesse de la machine : attendez une condition ou avancez la simulation.
- Il dit clairement quoi faire en cas d'échec (le message de `check!` décrit l'attendu).
- Si c'est un nouveau scénario, ajoutez-le à [TESTS.md](TESTS.md) et au README.

Un correctif de bug sans test de non-régression a peu de chances d'être accepté, sauf urgence évidente : le dépôt a déjà payé plusieurs fois des régressions que les scénarios auraient attrapées.

## Commits et propositions

### Messages de commit

Le dépôt suit un style simple, en français, au présent :

```
Ajoute le menu Multijoueur et l'écran d'attente
Corrige la restauration de monde.json.bak
Separe l'etat joueur dans Joueur (v1.0.7)
```

- Première ligne : 60 caractères environ, à l'impératif ou au présent (« Ajoute… », « Corrige… »), sans point final.
- Si besoin, un corps court dit **pourquoi**, pas seulement quoi (le « comment » est dans le diff).
- Un commit = un changement cohérent. Ne mélangez pas formatage massif et changement de comportement.
- Ne commitez jamais `target/`, `mondes/`, des fichiers `.tmp`, `.bak` de test, ni les captures temporaires. Les captures de documentation validées vivent dans `captures/` et sont référencées par leur chemin relatif.

### Branche et revue

- Travaillez sur une branche descriptive (`multijoueur-etape-2`, `corrige-truelle`, etc.), pas directement sur `main`.
- Vérifiez que `main` est à jour avant de proposer, et lancez les vérifications du tableau ci-dessus.
- Une proposition doit dire : **ce qui change**, **pourquoi**, **comment cela a été vérifié** (commandes et résultats), et ce qui n'a **pas** pu être vérifié (par exemple un scénario non lancé, un écran non regardé).
- Si la modification change une capture, joignez la nouvelle image ou indiquez le chemin ; si elle change un comportement visible, dites ce que le joueur voit différemment.

## Signaler un bug

Un bon rapport permet de reproduire le défaut :

1. **Version** : elle est en bas à gauche du menu principal (`FANAL 1.1.0`) et dans les propriétés de l'exécutable.
2. **Environnement** : Windows 10 ou 11, carte graphique et pilote, usage ou non de `FANAL_API=logiciel`. Sous Linux, précisez le pilote Vulkan.
3. **Étapes** : ce que vous avez fait, dans l'ordre, en partant si possible d'un monde neuf (nom et graine si ce n'est pas un monde neuf).
4. **Attendu / obtenu** : ce que vous pensiez voir et ce qui s'est produit.
5. **Traces** : `plantage.log` (à la racine des données, à côté de `mondes/`), et si possible une capture (**F2**) ou une image avec **F3** activé.
6. **Sauvegarde** : ne joignez pas votre dossier de mondes complet sans y penser ; un monde peut contenir vos constructions. Un `monde.json` ou une capture ciblée suffit souvent.

Si le jeu ne démarre pas du tout, essayez `FANAL_API=logiciel` sous Windows : cela indique si le pilote graphique est en cause. Le fichier `plantage.log` est écrit au lancement en cas d'échec de périphérique.

## Récapitulatif avant d'envoyer

- [ ] Le changement fait une seule chose, et cette chose est expliquée.
- [ ] `cargo fmt --all -- --check` passe.
- [ ] `cargo clippy --locked -- -D warnings` passe (et avec `--features robot` si concerné).
- [ ] `cargo test --locked` passe.
- [ ] `cargo build --release --locked` passe sans `robot`.
- [ ] Les scénarios ciblés passent avec `FANAL_MONDES` dans un dossier jetable.
- [ ] Les anciens mondes restent lisibles si un champ sauvegardé a changé (valeur par défaut, identifiant stable).
- [ ] Un test ou un scénario couvre le correctif ou la fonctionnalité.
- [ ] La documentation (README, `docs/`, capture) est à jour si le comportement visible change.
- [ ] Aucun fichier temporaire, `target/`, `mondes/` ou capture non validée n'est dans le commit.

Pour les questions de conception, lisez d'abord [ARCHITECTURE.md](ARCHITECTURE.md), [TESTS.md](TESTS.md), [TODO.md](TODO.md) et le [rapport d'analyse](../RAPPORT-ANALYSE.md) ; ils expliquent les contraintes et les compromis déjà assumés.
