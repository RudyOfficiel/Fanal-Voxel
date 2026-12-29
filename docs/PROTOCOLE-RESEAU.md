# Protocole réseau : noyau `fanal-protocol` (lots P3.1-C1 à P3.1-C3)

Ce document décrit la crate interne `fanal-protocol`, créée au lot P3.1-C1 puis étendue
aux lots P3.1-C2 et P3.1-C3, et ce qui reste volontairement dans `src/reseau.rs`. Voir
aussi [DEPENDANCES-MOTEUR.md](DEPENDANCES-MOTEUR.md) pour la cartographie complète.

## 1. Rôle de `fanal-protocol`

`fanal-protocol` est le noyau réseau autonome de FANAL. Il regroupe les constantes, les
types de données sérialisables neutres (piles, fourneaux, sons, géométrie des néfs), les
messages réseau, le filtrage des instantanés et le cadrage des trames TCP. Il ne dépend ni
de la simulation, ni du client graphique, ni de l'audio, ni de `glam`, ni des sockets, ni
des sauvegardes.

Emplacement : `crates/fanal-protocol/`, membre du workspace Cargo à côté de `launcher` et
du paquet racine `fanal`. Version interne `0.1.0`, édition 2021, `publish = false`.

## 2. Responsabilités de la crate

- Définir les valeurs stables du protocole (`VERSION_PROTOCOLE = 2`, port et joueurs).
- Représenter les données réseau sérialisables : `BlocReseau`, `Stack`, `Furnace`, `Snd`,
  `Sfx`, `NefS`, `EntreeJoueur`, `EntreeUdp`, `PanneauReseau`, `MobReseau`, `NefReseau`,
  `BarqueReseau`, `LeviReseau`, `DardReseau`, `ConteneurReseau`, `EtatLocalInvite`,
  `DropReseau`, `EtatJoueur`, `EtatReseau`, `MessageInvite`.
- Porter les primitives sans règle de jeu : `Stack::new`, `Stack::empty`, `Stack::take`,
  `EntreeJoueur::effacer_impulsions`, `::tenue`, `::fusionner`, `EntreeUdp::new` et ses
  accesseurs.
- Décider si un instantané reçu est plus récent, en double ou obsolète.
- Encoder et extraire les trames TCP (longueur `u32` little-endian + JSON, limite 16 Mio).

Elle ne fait **pas** :

- la simulation, les collisions, la physique des néfs, les recettes, la fabrication, la
  cuisson ni la gestion réelle des inventaires ou des fourneaux ;
- la validation métier : `assainir_conteneur`, `assainir_pile`, `assainir_entree`,
  `items::fits`, `max_stack`, `COOK`, `furnaces_step` restent dans `fanal` ;
- les conversions qui dépendent du jeu (`entree_depuis_commandes`,
  `entree_vers_commandes`, `panneau_depuis_open`, `panneau_vers_open`,
  `Nef::load`, `Nef::store`) ;
- le transport TCP/UDP, la découverte, UPnP, les statistiques, les sauvegardes, le rendu
  ou l'audio réel.

Une désérialisation réussie ne vaut jamais validation : le serveur et l'hôte continuent
d'appliquer les règles de `fanal`. Ce document ne constitue pas un audit de sécurité.

## 3. Éléments contenus et API publique

Tous les éléments sont réexportés à la racine de la crate (`fanal_protocol::…`), et les
modules sont publics.

| Élément | Module | Rôle |
|---|---|---|
| `VERSION_PROTOCOLE: u16 = 2` | `constantes` | version annoncée par `Bonjour.proto` et `Bienvenue.proto` |
| `PORT_DEFAUT: u16 = 7777` | `constantes` | port TCP et UDP par défaut de l'hôte |
| `MAX_JOUEURS: usize = 4` | `constantes` | nombre maximal de joueurs |
| `BlocReseau { x, y, z, s }` | `bloc` | bloc modifié |
| `Stack { id: u16, n: u16, d: u16 }` | `objets` | pile d'objets ; `new`, `empty`, `take` |
| `Furnace { s: [Stack; 3], burn, burn_max, cook }` | `objets` | données d'un fourneau |
| `Snd` (11 variantes) | `sons` | matière sonore |
| `Sfx` (23 variantes) | `sons` | bruitage demandé par la simulation |
| `EntreeJoueur` (20 champs publics) | `entrees` | entrées d'un joueur ; `#[serde(default)] renaitre` |
| `EntreeJoueur::effacer_impulsions`, `::tenue`, `::fusionner` | `entrees` | impulsions et fusion avant un même pas |
| `EntreeUdp` (champs privés) | `entrees` | paquet d'entrée ; `new`, `id`, `seq`, `entree`, `into_entree` |
| `PanneauReseau` (8 variantes) | `panneaux` | panneau ouvert ; sans `Open` ni `glam` |
| `NefS { pos, blocks, chests, furnaces }` | `entites` | géométrie complète d'une néf |
| `MobReseau` (18 champs publics) | `entites` | créature vue par les invités |
| `NefReseau { pos, prev, turn }` | `entites` | position d'une néf |
| `BarqueReseau` (7 champs, 5 avec `#[serde(default)]`) | `entites` | barque vue par les invités |
| `LeviReseau` (10 champs, `turn` et `age` avec `#[serde(default)]`) | `entites` | Léviathan et son chemin |
| `DardReseau { p, v }` | `entites` | projectile visible |
| `ConteneurReseau { pos, coffre, fourneau }` | `conteneurs` | contenu échangé d'un coffre ou d'un fourneau |
| `EtatLocalInvite { seq, inv, equipped, open, conteneur }` | `etats` | état local d'un invité (TCP) |
| `DropReseau { p, s, age }` | `etats` | objet au sol vu par les invités |
| `EtatJoueur` (19 champs) | `etats` | état complet d'un joueur dans un instantané |
| `EtatReseau` (25 champs) | `etats` | instantané autoritaire complet |
| `MessageInvite` (`EtatLocal`, `Entree`) | `messages` | messages fiables de l'invité vers l'hôte |
| `InstantaneIgnore { Obsolete, Doublon }` | `instantanes` | raison d'ignorer un instantané |
| `classer_instantane`, `instantane_plus_recent` | `instantanes` | filtrage des ticks |
| `TAILLE_MAX_TRAME: usize = 16 * 1024 * 1024` | `trames` | taille maximale du JSON d'une trame |
| `trame`, `extraire_trame` | `trames` | cadrage TCP `[longueur u32 LE][JSON]` |

Détails des types déplacés en P3.1-C3 (mêmes champs, ordre, types, attributs et
dérivations qu'avant) :

- `Stack` : `#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]`,
  `d` avec `#[serde(default)]`. Seules les primitives `new`, `empty`, `take` suivent le
  type ; la règle de fusion `fits` reste dans `fanal::items::fits`.
- `Furnace` : `#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]` et
  `#[serde(default)]` sur la structure ; `COOK` et la progression restent dans `survie`.
- `Snd` : `#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]`.
- `Sfx` : `#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]` ; contient
  `Snd` dans certaines variantes, sans dépendance audio.
- `NefS` : `#[derive(Serialize, Deserialize, Clone, Default)]` uniquement (ni `Debug` ni
  `PartialEq`, comme avant), aucun `#[serde(default)]` : les quatre champs sont
  obligatoires en JSON. La physique et `Nef::load`/`store` restent dans `nef.rs`.
- `ConteneurReseau` : `coffre` et `fourneau` avec `#[serde(default)]` ; la structure est
  seule dans le protocole, la validation devient `fanal::reseau::assainir_conteneur`.
- `EtatLocalInvite` : chaque champ avec `#[serde(default)]` ; pas de `Default` dérivé
  (comme avant).
- `DropReseau` : `age` avec `#[serde(default)]` ; `p` et `s` obligatoires.
- `EtatJoueur` : `open`, `seq_invite`, `bord`, `mort` avec `#[serde(default)]` ; les
  autres champs sont obligatoires ; ni `PartialEq` ni `Default`.
- `EtatReseau` : `#[derive(Clone, Debug, Default, Serialize, Deserialize)]` et
  `#[serde(default)]` au niveau de la structure ; les 25 champs sont publics.
- `MessageInvite` : `#[serde(tag = "t")]`, variantes `EtatLocal(EtatLocalInvite)` et
  `Entree(EntreeUdp)`.

Aucun DTO séparé (`StackReseau`, etc.) n'a été créé : comme les types sont neutres après
retrait des règles métier, un déplacement direct du même type garde l'identité de type et
évite des conversions inutiles.

## 4. Éléments volontairement laissés dans `fanal`

- **`MessageHote`** : contient `Bienvenue { meta: Box<Meta>, … }` ; `Meta` porte de
  nombreux champs de jeu et de sauvegarde, et `survie::Drop` contient `glam::Vec3`
  (`#[serde(skip)]`). Le déplacer forcerait `Meta`/`Drop`/`glam` dans le protocole.
- **`Meta`, `Drop`, `Open`, `EntreeSimulation`** : types du jeu et de la sauvegarde.
- **`RoleJeu`** (`Solo`, `Hote`, `Invite`) : non sérialisé, lié au rôle de partie.
- **`Bonjour`** : message privé de transport TCP (`String`/`u16`).
- **Transport, découverte, UPnP, statistiques** : `Hote`, `Invite`, `EvtHote`,
  `EvtInvite`, `HoteVu`, `chercher_hotes`, `normaliser_adresse`, `ip_locale`,
  `MAGIE_DECOUVERTE`, `refus_version`, boucles `serveur`/`client`, `upnp`, `StatsReseau`,
  `StatsSim`.
- **Conversions et primitives métier restées dans `fanal`** :
  - `reseau::entree_depuis_commandes`, `reseau::entree_vers_commandes`
    (`EntreeSimulation`) ;
  - `reseau::panneau_depuis_open`, `reseau::panneau_vers_open` (`Open`, `glam::IVec3`) ;
  - `reseau::assainir_conteneur`, `reseau::assainir_entree`, `items::assainir_pile`,
    `items::fits`, `items::max_stack`, `survie::COOK`, `survie::furnaces_step` ;
  - `nef::Nef::load`, `nef::Nef::store`, physique et déplacement des néfs.
- **Réexports** : `reseau.rs` réexporte publiquement `BarqueReseau`, `BlocReseau`,
  `ConteneurReseau`, `DardReseau`, `DropReseau`, `EntreeJoueur`, `EntreeUdp`,
  `EtatJoueur`, `EtatLocalInvite`, `EtatReseau`, `LeviReseau`, `MessageInvite`,
  `MobReseau`, `NefReseau`, `PanneauReseau`, `MAX_JOUEURS`, `PORT_DEFAUT`,
  `VERSION_PROTOCOLE` ; `items.rs` réexporte `Stack` ; `survie.rs` réexporte `Furnace` et
  `Sfx` ; `blocks.rs` réexporte `Snd` ; `nef.rs` réexporte `NefS`. Les chemins
  `crate::items::Stack`, `crate::survie::Furnace`, `crate::reseau::EtatReseau`, etc.
  restent valables.
- **Changements d'API internes assumés** (méthodes devenues fonctions libres, car on ne
  peut pas ajouter de méthode inhérente à un type d'une autre crate) :
  - `Stack::fits(&self, &Stack)` → `items::fits(&Stack, &Stack)` ; appelants adaptés :
    `items.rs` (`give`, `room`) et `inv.rs` (2 appels) ;
  - `ConteneurReseau::assainir(&self)` → `reseau::assainir_conteneur(&ConteneurReseau)` ;
    appelants adaptés : `game.rs` (`appliquer_etat_local`) et les 7 appels des tests
    `reseau.rs`. L'API publique de la bibliothèque `fanal` change pour ces deux noms ;
    aucune API externe de jeu ou de protocole n'est modifiée.

## 5. Graphe des dépendances (après P3.1-C3)

```mermaid
flowchart TD
    FANAL[fanal] --> PROTO[fanal-protocol]
    FANAL --> SERDE[(serde, serde_json)]
    FANAL --> AUTRES[(wgpu, winit, cpal, glam, ...)]
    RESEAU[reseau.rs] --> PROTO
    RESEAU --> META[game::Meta]
    RESEAU --> REGLES[items::assainir_pile<br/>survie::Open, COOK]
    RESEAU --> ADAPT[entree_depuis_commandes<br/>entree_vers_commandes<br/>panneau_depuis_open<br/>panneau_vers_open]
    ADAPT --> ENTREE[entree_simulation]
    ADAPT --> SURVIE[survie::Open, glam::IVec3]
    GAME[game] --> PROTO
    ITEMS[items] --> PROTO
    SURVIE2[survie] --> PROTO
    BLOCKS[blocks] --> PROTO
    NEF[nef] --> PROTO
    NEF --> RESEAU
    PROTO --> SERDE
    PROTO -. aucun lien interne Fanal .-> X[Game, World, Renderer, App,<br/>winit, wgpu, cpal, glam, sockets, UPnP, audio]
    LAUNCHER[fanal-launcher] --> SERDE
```

Modules internes de `fanal-protocol` (aucun cycle) :

```mermaid
flowchart TD
    LIB[lib.rs] --> CONST[constantes]
    LIB --> BLOC[bloc]
    LIB --> OBJ[objets<br/>Stack, Furnace]
    LIB --> SONS[sons<br/>Snd, Sfx]
    LIB --> ENTREES[entrees]
    LIB --> PANNEAUX[panneaux]
    LIB --> ENTITES[entites<br/>NefS + entités réseau]
    LIB --> CONTENEURS[conteneurs]
    LIB --> ETATS[etats]
    LIB --> MESSAGES[messages]
    LIB --> INST[instantanes]
    LIB --> TRAMES[trames]
    ENTITES --> OBJ
    CONTENEURS --> OBJ
    ETATS --> ENTITES
    ETATS --> CONTENEURS
    ETATS --> OBJ
    ETATS --> PANNEAUX
    ETATS --> SONS
    MESSAGES --> ETATS
    MESSAGES --> ENTREES
```

`fanal-protocol` ne dépend que de `serde` (avec `derive`) et `serde_json`. Son arbre
complet (`cargo tree -p fanal-protocol --locked`, 17 lignes, 12 paquets uniques) est
inchangé depuis P3.1-C2 :

```text
fanal-protocol v0.1.0
├── serde v1.0.230
│   ├── serde_core v1.0.230
│   └── serde_derive v1.0.230
│       ├── proc-macro2 v1.0.107
│       │   └── unicode-ident v1.0.27
│       ├── quote v1.0.47
│       └── syn v3.0.10
│           ├── proc-macro2 v1.0.107
│           ├── quote v1.0.47
│           └── unicode-ident v1.0.27
└── serde_json v1.0.157
    ├── itoa v1.0.19
    ├── memchr v2.8.4
    ├── serde_core v1.0.230
    └── zmij v1.0.23
```

`cargo tree -p fanal-protocol --locked -i winit` (idem `wgpu`, `cpal`, `glam`, `fanal`)
échoue avec le code 101 et le message `package ID specification ... did not match any
packages` : ces caisses ne sont pas dans le graphe de `fanal-protocol`. Ce n'est pas une
erreur fonctionnelle.

## 6. Versionnement du protocole

- `VERSION_PROTOCOLE = 2` reste inchangé. Les lots P3.1-C1, P3.1-C2 et P3.1-C3 ne
  changent aucun message, aucun nom JSON, aucune variante, aucun attribut `serde`.
- Historique : version 1 implicite (pas de champ `proto`) ; version 2 = version annoncée
  des deux côtés et instantanés obsolètes ignorés chez l'invité.
- Règle : augmenter la version dès qu'un message change de forme ou de sens. Toute
  modification de champ, de nom de variante, de type ou de cadrage est interdite sans
  changement de version et décision explicite.

## 7. Gestion des instantanés

`classer_instantane(dernier, tick)` utilise une comparaison circulaire sur `u32` :
`None` accepte, même tick = `Doublon`, écart négatif = `Obsolete`, sinon accepté.
`instantane_plus_recent` n'écrit `dernier = Some(tick)` que si le tick est accepté ; le
retour à zéro après `u32::MAX` est accepté. Un écart de 2^31 est classé obsolète dans les
deux sens (comportement actuel conservé).

## 8. Gestion des trames TCP

Format inchangé : 4 octets de longueur en `u32` little-endian, suivis du JSON UTF-8. La
longueur maximale du JSON est `TAILLE_MAX_TRAME = 16 * 1024 * 1024` (16 Mio), hors
en-tête. Messages d'erreur inchangés : `"message trop long"` (encodage) et
`"trame trop grande"` (longueur annoncée au-delà de la limite). Règles d'`extraire_trame` :
moins de 4 octets ou trame incomplète → `Ok(None)` sans modifier le tampon ; trame
complète → `Ok(Some(données))` retirées du tampon ; longueur zéro → `Ok(Some(Vec::new()))` ;
longueur hors limite → `Err("trame trop grande")` sans modifier le tampon ; le contenu
JSON n'est pas analysé par `extraire_trame`.

## 9. Règles de compatibilité

- Aucun changement de `VERSION_PROTOCOLE` (2), `PORT_DEFAUT` (7777), `MAX_JOUEURS` (4).
- Tous les types réseau gardent leurs champs, types, ordre JSON, variantes, attributs
  `serde` et valeurs par défaut. Les tests de la crate comparent le JSON exact des types
  et des messages complets (`MessageInvite`, `MessageHote::Nefs`, `MessageHote::Etat`).
- `EtatReseau` reste entièrement facultatif en JSON (`{}` donne l'état par défaut) ;
  `NefS` garde ses quatre champs obligatoires ; `Stack` garde `id` et `n` obligatoires et
  `d` facultatif ; `MessageInvite` garde l'étiquette `"t"`.
- Les tailles JSON mesurées par `fanal --bench` sont identiques avant et après sur tous
  les profils (instantané représentatif à 4 joueurs : 31 356 octets ; total UDP du banc F :
  2 822 040 octets ; 2 822 866 octets TCP + UDP). Les sauvegardes créées avant le lot se
  relisent à l'identique (voir §10).
- `reseau.rs`, `items.rs`, `survie.rs`, `blocks.rs`, `nef.rs` conservent les chemins
  d'import existants par réexports. Aucun changement de transport, de fréquence, de
  connexion, de message ou de sauvegarde.

## 10. Procédure de tests

```bash
cargo fmt --all -- --check
cargo check --workspace --locked --all-targets
cargo check --workspace --locked --all-targets --features robot
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo clippy --workspace --locked --all-targets --features robot -- -D warnings
cargo test --workspace --locked
cargo test --locked -p fanal-protocol
cargo test --locked -p fanal-launcher
cargo test --locked --test serveur_dedie
cargo test --locked --test protocole
cargo test --locked --test sauvegarde_p31c3
cargo tree -p fanal-protocol --locked
```

Filtres utiles pour le protocole : `cargo test --locked -p fanal-protocol objets::tests`,
`sons::tests`, `entites::tests`, `conteneurs::tests`, `etats::tests`, `messages::tests`,
`entrees::tests`, `panneaux::tests`, `instantanes::tests`, `trames::tests`.

Résultats de P3.1-C3 : **53 tests** dans `fanal-protocol` (constantes 1, `BlocReseau` 3,
instantanés 4, trames 7, entrées 6, panneaux 2, entités 8 dont 3 pour `NefS`, objets 6,
sons 3, conteneurs 3, états 7, messages 3) ; **83 tests** unitaires dans `fanal` (dont
`reseau::tests` 14 et `tests_entree_simulation` 2, inchangés) ; **6 tests** d'intégration
`tests/protocole.rs` (2 nouveaux : identité des types/`items::fits` et messages complets
TCP/UDP) ; **1 test** `tests/sauvegarde_p31c3.rs` (+ 2 tests ignorés pour créer/relire une
référence externe) ; **4 tests** `serveur_dedie` (nouveau : copie antérieure et inventaire
d'invité) ; **23 tests** `fanal-launcher`. Total workspace : **170 tests réussis**, 0
échec, 2 ignorés (outils manuels de référence).

Échecs transitoires corrigés pendant le lot : `EtatLocalInvite::default()` supposé à tort
(le type ne dérive pas `Default`, comme avant) ; deux assertions trop strictes sur des
formes JSON de variantes unitaires que Serde accepte (`{"Stone":null}`) remplacées par des
formes réellement invalides ; une variante `PanneauReseau::Fourneau` mal écrite dans un
JSON de test manuel. Aucun test n'échoue dans la validation finale.

## 11. Limites actuelles

- `wgpu`, `winit` et `cpal` restent des dépendances de `fanal` et sont liés dans
  `fanal-server` : `fanal-protocol` n'y change rien.
- `MessageHote`, `Meta`, `Drop`, `RoleJeu`, `Bonjour`, le transport, la découverte, UPnP,
  les statistiques, les conversions et les validations restent dans `fanal`.
- Le cycle `game` ↔ `reseau` persiste via `game::Meta`, les appels de `game` à
  `reseau::assainir_conteneur` et les types de messages réexportés. En revanche
  `reseau.rs` n'importe plus `nef` (`NefS` vient de `fanal-protocol`) : le cycle
  `reseau` ↔ `nef` est supprimé ; il reste l'arête simple `nef` → `reseau::RoleJeu`.
- `reseau.rs` importe encore `items` (`assainir_pile`), `survie` (`Open`, `COOK`),
  `game::Meta`, `entree_simulation`, `glam::IVec3` pour les conversions : ces dépendances
  sont métier ou transport, pas des données du protocole.
- La compatibilité graphique et Windows n'est pas testée dans la VM. Les scénarios serveur
  tournent sans `DISPLAY` avec les compteurs graphiques, audio, fenêtre et maillage à 0.

## 12. Ajouter un futur type réseau

1. Vérifier que le type ne dépend que de primitives, de `serde` et de types déjà présents
   dans `fanal-protocol` (sinon garder le type dans `fanal` ou créer une conversion).
2. Le placer dans le module adapté (`objets`, `sons`, `entites`, `conteneurs`, `etats`,
   `messages`, ou un nouveau module non vide), avec les mêmes attributs `serde` que le
   format existant ; ne pas y mettre de règle de jeu ni de validation.
3. Le réexporter à plat dans `lib.rs`, puis dans `reseau.rs` ou le module `fanal`
   d'origine si les appelants utilisent déjà ce chemin.
4. Ajouter des tests : JSON exact (ordre compris), aller-retour, valeurs par défaut,
   champs obligatoires absents, limites, variantes, données invalides représentatives,
   message complet si le type est un message.
5. Garder conversions et validation côté `fanal`, adapter tous les appelants si une
   méthode devient une fonction libre, et documenter le changement.
6. Ne changer `VERSION_PROTOCOLE` que si le format sur le fil change réellement ; sinon
   vérifier que les tailles JSON et les anciens messages restent identiques. Lancer les
   commandes du §10 et mettre à jour ce document et `DEPENDANCES-MOTEUR.md`.

## 13. Suite recommandée

Les types candidats de P3.1-C3 sont traités. `MessageHote` dépend de `Meta`, qui mélange
sauvegarde, gameplay et `glam::Vec3` : forcer son déplacement dans `fanal-protocol`
placerait des données du jeu dans le protocole. Le prochain lot recommandé est donc
**P3.1-C4 : préparation de `fanal-world`** (séparer `blocks`, `gen`/`ruins`, `world`,
`save`, `mesh` et `optique::normale`, sans rendu ni winit), avant `fanal-core` puis le
binaire serveur sans `wgpu`/`winit`/`cpal`. Aucun de ces chantiers n'est commencé dans ce
lot.
