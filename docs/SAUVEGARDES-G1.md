# Audit des sauvegardes et politique de version — lot G1

Lot G1 de la feuille de route autonome, validé le 31 décembre 2026. C'est un lot
d'**audit et de décision** : aucun code de jeu, aucun format de sauvegarde, aucune
trame et aucun message du protocole V2 ne changent. Il fixe les règles de version
pour G2 (fixtures durables) et G3 (écriture robuste et mesure).

## 1. Périmètre et méthode

- Code relu : `src/game.rs` (`list_worlds`, `list_worlds_dans`, `Game::open`,
  `Game::save`), `src/etat_partie.rs` (`Meta`, `Beast`, `Drop`),
  `crates/fanal-world/src/save.rs` (`Store`, `ecrire_atomique`, `remplacer`,
  `FANALRG1`), `src/profil_joueur.rs` (`ProfilJoueur`, `VERSION_PROFIL`,
  `lire_profil`, `ecrire_profil`), `src/joueur.rs` (sauvegarde des profils),
  `src/serveur.rs` (résolution du monde et code de sortie), `crates/fanal-client/src/app.rs`
  (liste et sauvegarde des mondes).
- Tests relus et ciblés : `etat_partie::tests`, `profil_joueur::tests`,
  `fanal-world::save::tests`, `game::tests::liste_des_mondes_et_recuperation`,
  `joueur::tests`, `tests/meta_p31f3.rs`, `tests/sauvegarde_p31c3.rs`,
  `tests/sauvegarde_p31c4.rs`, `tests/serveur_dedie.rs`.
- Hors périmètre : `reglages.json` (préférences du client, lot K1), `plantage.log`
  (journal), `versions.json` (manifeste de release), le protocole V2 (F1–F6).

## 2. Inventaire des fichiers persistants

| Fichier (dans `<monde>/` sauf mention) | Rôle | Format / version | Écriture | Secours / reprise |
|---|---|---|---|---|
| `monde.json` | Monde et joueur 0 (hôte ou propriétaire) | JSON objet, 52 clés, `Meta` ; `version` = version du jeu (ex. `1.7.1`), pas une version de format | `Game::save` : `serde_json::to_vec_pretty` + `ecrire_atomique` | `monde.json.bak` |
| `monde.json.bak` | Dernier `monde.json` lisible | Même format, octets de l'ancien fichier | `Game::save` avant de remplacer `monde.json`, si l'ancien parse comme `Meta` | Restauré dans `monde.json` par `list_worlds_dans` |
| `monde.json.tmp` | Temporaire d'écriture atomique | Même format | `ecrire_atomique` (`File::create`, `write_all`, `sync_all`) puis `remplacer` | Supprimé par un renommage réussi ; peut rester après un échec |
| `regions/r.X.Z.fnl` | Blocs modifiés d'une région de 16×16 colonnes | Binaire `FANALRG1` (en-tête 8 octets, puis `(i32 x, i32 z, i32 n, n octets zlib)` par colonne) | `Store::flush` : `ecrire_atomique` par région modifiée | Pas de `.bak` ; fichier illisible mis de côté en `.corrompu` |
| `regions/r.X.Z.corrompu` | Archive d'une région illisible | Octets du fichier refusé | `Store::charger` via `remplacer` | Écrasé si une autre corruption survient pour la même région |
| `regions/r.X.Z.fnl.tmp` | Temporaire d'écriture d'une région | Format `FANALRG1` | `ecrire_atomique` | Même remarque que `monde.json.tmp` |
| `joueurs/<uuid>.json` | Profil d'un joueur réseau (invité ou serveur dédié) | JSON objet, 15 clés, `version: 1` (`VERSION_PROFIL`) | `ecrire_profil` (`ecrire_atomique`) depuis `Game::save` ou `SessionHote` (déconnexion) | `joueurs/<uuid>.json.bak` |
| `joueurs/<uuid>.json.bak` | Version précédente lisible du profil | Même format, 15 clés | `ecrire_profil` avant de remplacer le fichier principal | Repris par `lire_profil` si le principal est illisible, puis restauré |
| `joueurs/<uuid>.json.tmp` | Temporaire d'écriture du profil | Même format | `ecrire_atomique` | Supprimé par un renommage réussi |
| `monde.json.bak.tmp`, `joueurs/<uuid>.json.bak.tmp` | Temporaires d'écriture des copies `.bak` | Même format que le `.bak` | `ecrire_atomique` | Même remarque que les autres `.tmp` |
| `plantage.log` (racine des mondes) | Journal texte des incidents | Texte ajouté en fin de fichier | `journaliser_dans` (erreurs de sauvegarde, récupération `.bak`) | Aucun ; simple trace |

Un monde solo ne crée pas `joueurs/`. Un invité (`RoleJeu::Invite`) n'écrit jamais
de sauvegarde. Chemin des régions : `r.X.Z.fnl` où `X = chunk_x >> 4` et `Z =
chunk_z >> 4` ; les coordonnées stockées dans le fichier sont celles des colonnes
(`x >> 5`, `z >> 5` côté `World`, soit `(x >> 4, z >> 4)` en région).

## 3. Formats et règles actuelles

### 3.1 `monde.json` (`Meta`)

- Défini dans `src/etat_partie.rs`, `#[derive(Serialize, Deserialize, Clone)]` et
  `#[serde(default)]` au niveau du conteneur. 52 clés verrouillées par
  `CLES_META`/`TYPES_META` et par `tests/meta_p31f3.rs`.
- Champs absents : les champs sans attribut reprennent `Meta::default()` ; les champs
  marqués `#[serde(default)]` reprennent le défaut de leur type. Cas notable :
  `pvp` absent vaut `false` (défaut de `bool`) alors que `Meta::default().pvp`
  vaut `true` ; c'est verrouillé par `meta_champs_manquants_inconnus_et_invalides`.
- Champ inconnu : accepté et ignoré par serde (aucun `deny_unknown_fields`). Une
  valeur `null` ou d'un mauvais type sur une clé connue fait échouer la lecture de
  tout le fichier.
- `version` : `String` égale à `env!("CARGO_PKG_VERSION")` à la création et réécrite
  par `Game::save` avec la version courante. C'est une information de diagnostic sur
  la dernière version du jeu qui a sauvegardé, **pas une version de format** ; aucun
  code ne branche sur cette chaîne aujourd'hui.
- `fresh` : marqueur de création ; `Game::open` le consomme (position d'apparition)
  puis le remet à `false`. `meta.inv` est ramené à 36 piles à l'ouverture.
- Écriture pretty (ordre des clés = ordre des champs de `Meta`) ; l'ordre de `vu`
  (`FxHashSet`) n'est pas déterministe, et `Game::save` met à jour les champs depuis
  l'état vivant (joueur 0, coffres, fourneaux, bêtes, barques, néfs, etc.) avant
  sérialisation.

### 3.2 Régions `FANALRG1`

- Codec dans `crates/fanal-world/src/save.rs`. En-tête exact `FANALRG1` ; chaque
  entrée : `x: i32 LE`, `z: i32 LE`, `n: i32 LE`, `n` octets zlib.
- Lecture stricte : en-tête inconnu, fichier tronqué, `n < 0`, dépassement de
  longueur ou colonne hors de la région (`(x >> 4, z >> 4) != région`) refusent le
  fichier. Les colonnes sont ensuite décodées par `decode` : sections `Uni` (0) ou
  `Dense` (1), taille exactement attendue, 128 teintes, aucun octet en trop ; la
  bombe zlib est bornée par `.take(limite + 1)` (`bombe_zlib_refusee`).
- Fichier refusé : `Store::charger` le renomme en `r.X.Z.corrompu` (écrase un
  `.corrompu` antérieur), signale l'erreur et repart d'une région vide ; les blocs
  modifiés de cette région sont perdus, le terrain de base est régénéré depuis la
  graine. Pas de `.bak` de région.
- Colonne illisible dans un fichier valide : retirée de la carte en mémoire, région
  marquée sale et réécrite immédiatement, erreur signalée, colonne régénérée.
- Écriture : `Compression::fast()`, `HashMap` des colonnes ; pour une région à
  plusieurs colonnes, l'ordre des entrées dans le fichier n'est pas garanti (les
  tests comparent le contenu décodé, pas les octets). Pour une colonne unique,
  l'écriture est déterministe.
- Tout en-tête autre que `FANALRG1` est traité comme corrompu (y compris un futur
  `FANALRG2`).

### 3.3 Profils `joueurs/<uuid>.json`

- `ProfilJoueur` dans `src/profil_joueur.rs`, `#[serde(default)]`, 15 clés :
  `version`, `id`, `nom`, `pos`, `yaw`, `pitch`, `inv`, `sel`, `equipped`, `hp`,
  `food`, `air`, `lit`, `deaths`.
- `version` : `u32`, `VERSION_PROFIL = 1`. Champ absent → défaut du conteneur (1) ;
  `version: 0` explicite → normalisé à 1 ; `version > VERSION_PROFIL` →
  `RefusLecture::VersionFuture` : `lire_profil` rend `None` sans essayer `.bak`, et
  `ecrire_profil` refuse d'écraser un fichier principal de version future (erreur
  remontée, fichier conservé).
- `id` : UUID canonique validé (`normaliser_identite`) ; le chemin n'est jamais
  construit depuis une chaîne non validée (`chemin_profil` rend `None`). Un fichier
  dont l'`id` diffère de l'identité demandée est illisible.
- Taille limitée à 256 Kio (`TAILLE_MAX_PROFIL`) et fichier régulier exigé.
- Assainissement à la lecture et à l'écriture (`assainir`) : 36 piles max, piles
  inconnues ou hors limites vidées, équipement restreint aux manteaux et fanaux
  valides, `hp` dans `1..=20` (mort → 20 au point de repli), `food` `0..=20`, `air`
  `0..=12`, `sel` ≤ 8, angles finis et bornés, `deaths` conservé.
- Écriture : `ecrire_atomique` ; le `.bak` reçoit l'ancien fichier principal
  seulement s'il est lisible, de version ≤ `VERSION_PROFIL` et de même `id`. Si le
  principal est illisible, `lire_profil` reprend le `.bak`, le réécrit dans le
  principal et rend le profil ; si les deux sont illisibles ou futurs, le profil est
  ignoré (nouveau joueur) sans écrasement.

### 3.4 Écriture atomique

- `ecrire_atomique(dst, data)` : écrit `<dst>.tmp`, `sync_all`, puis `remplacer`.
- `remplacer(tmp, dst)` : jusqu'à 5 renommages avec attentes croissantes (15, 30, 45,
  60 ms, pour les antivirus/indexeurs Windows), puis repli sur une copie qui écrase
  `dst` et supprime `tmp`. Une erreur de création, d'écriture, de `sync_all` ou de
  remplacement remonte à l'appelant ; un `.tmp` peut alors rester sur le disque.
- Pas de `sync` du dossier parent après le renommage : la garantie « jamais de
  fichier à moitié écrit » couvre le contenu, pas une coupure de courant au mauvais
  instant.

## 4. Chemin d'écriture et gestion des erreurs

`Game::save` (`src/game.rs`) :

1. sort immédiatement si `role == RoleJeu::Invite` ;
2. met à jour `meta` depuis le joueur 0 et les collections du monde (`time`, `pos`,
   `inv`, `drops`, `chests`, `furnaces`, `mobs`, `nefs`, `barques`, `deaths`, etc. ;
   joueur 0 mort → `meta.pos = meta.spawn`), puis `meta.version` = version courante ;
3. `world.save_all()` → `Store::flush` de chaque région sale, erreurs récupérées par
   `prendre_erreurs()` ;
4. si `dir` existe : copie de l'ancien `monde.json` en `monde.json.bak` s'il parse
   comme `Meta`, puis écriture pretty du nouveau `monde.json` ; lui-même via
   `ecrire_atomique` ;
5. `sauvegarder_profils_reseau()` : un `joueurs/<uuid>.json` par joueur réseau actif
   (création de `joueurs/` seulement dans ce cas) ;
6. `derniere_sauvegarde_ok = erreurs.is_empty()`, chaque erreur est journalisée
   (`plantage.log`), un toast « Sauvegarde impossible : … » est émis, puis
   `autosave = 0` et la durée est enregistrée dans `Game.stats`.

Conséquences : les erreurs sont cumulées et jamais masquées ; le serveur dédié rend
un code de sortie 1 si `derniere_sauvegarde_ok` est faux
(`serveur_dedie_sauvegarde_en_echec_renvoie_code_1`). Une erreur de région n'empêche
pas l'écriture de `monde.json` ni celle des profils ; une erreur de profil n'empêche
pas celle du monde. La région en échec reste sale et sera retentée au prochain
`save`.

## 5. Chemin de lecture et récupération

- **Client** (`App`) : liste via `list_worlds()` → `list_worlds_dans(root())`. Pour
  chaque dossier : `monde.json` est lu ; s'il est illisible ou absent, `monde.json.bak`
  est lu, puis réécrit atomiquement dans `monde.json` et signalé dans
  `plantage.log` (« monde « X » récupéré depuis monde.json.bak ») ; sans les deux, le
  monde est ignoré et signalé. Un fichier `.tmp` résiduel n'est pas nettoyé.
  `Game::open` reçoit ensuite le `Meta` déjà lu : il ne relit pas `monde.json`.
- **Serveur dédié** : par nom de monde, `resoudre_monde` passe par `list_worlds()`
  (donc `.bak`). Par dossier explicite (`--monde /chemin`), il lit directement
  `monde.json` avec `serde_json` et échoue si le fichier est illisible ou absent,
  **sans** essayer `monde.json.bak` (constat C3 ci-dessous).
- **Régions** : chargement paresseux dans `Store::get` ; un fichier illisible est mis
  de côté en `.corrompu` (voir 3.2), une colonne illisible est retirée et régénérée.
- **Profils** : `accueillir_joueur_reseau` calcule l'identité et appelle `lire_profil`
  (`.bak` repris si besoin, version future ignorée) ; la sauvegarde se fait à la
  déconnexion et dans `Game::save`.

## 6. Compatibilité démontrée aujourd'hui

- `tests/sauvegarde_p31c3.rs` et `tests/sauvegarde_p31c4.rs` : création d'un monde
  réel, aller-retour sac/coffres/fourneaux/néfs/blocs, relecture-resauvegarde sans
  changement du contenu des régions pour C4 (qui a des régions à plusieurs colonnes).
- Les deux tests de référence ignorés (`reference_p31c3_*`, `reference_p31c4_*`)
  attendent `FANAL_P31C3_REF` / `FANAL_P31C4_REF`. Depuis F3, les références sont
  **recréées** à partir du checkpoint F2 `a4d4997` (empreintes SHA-256 dans
  `docs/JOUEURS-PERSISTANTS-F3.md` §11) ; ce ne sont pas des sauvegardes historiques
  antérieures au dépôt, et ces dossiers `/tmp` ne sont pas durables (à reprendre en
  G2).
- `tests/meta_p31f3.rs` : création réelle en 1.7.1, 52 clés, `monde.json.bak` après
  seconde sauvegarde, `list_worlds`.
- `etat_partie::tests` : 52 clés/types/ordre, valeurs par défaut exactes, ancien JSON
  minimal, champs manquants (un par un), champ inconnu ignoré, valeurs nulles ou
  typées incorrectement refusées, JSON exact de `Drop`/`Beast`/`Stack`/`Celeste`.
- `fanal-world::save::tests` : écriture atomique répétée, remplacement répété d'un
  fichier existant, `Store` aller-retour, région abîmée mise de côté en `.corrompu`,
  décodage `Uni`/`Dense`, colonne illisible retirée et disque réécrit, bombe zlib
  refusée.
- `profil_joueur::tests` : identité/UUID, aller-retour + `.bak`, reprise après
  corruption + assainissement + version future refusée sans écrasement, identité ou
  chemin invalides refusés.
- `joueur::tests` : sauvegarde d'un invité par identité, 52 clés de `monde.json`,
  aucun dossier `joueurs/` en solo, slot réutilisé sans héritage, sauvegarde à la
  déconnexion (mort → spawn), échec d'écriture de profil signalé et sauvegarde en
  échec. `session::tests` et `serveur_dedie` : profil d'invité écrit par un vrai
  serveur, copie antérieure relue, sauvegarde en échec → code 1.
- Limites de preuve : aucune sauvegarde antérieure à P3.1-C3 n'est disponible ; pas
  d'exécution Windows/GPU réelle ; les références `/tmp` ne sont pas dans le dépôt.

## 7. Constats de l'audit

| # | Constat | Effet | Traitement |
|---|---|---|---|
| C1 | `Meta.version` est la version du jeu, pas une version de format ; aucune règle ne refuse qu'une version plus ancienne rouvre et réécrive un `monde.json` plus récent (les champs inconnus sont alors perdus en silence et `version` est réécrite). | Perte possible de champs futurs si l'écriture additive est utilisée pour des données essentielles. | Règle R2 ci-dessous ; garde de version (refus d'écrasement d'un monde plus récent) à ajouter et tester en G3. |
| C2 | Un en-tête de région autre que `FANALRG1` (ex. futur `FANALRG2`) est déplacé en `.corrompu` puis la région est réécrite en `FANALRG1` au prochain `save`. | Un ancien jeu détruirait une région d'un format futur au lieu de la refuser. | Règle R3 : pas de nouveau magic sans garde de compatibilité ; durcissement et test en G3. |
| C3 | Le serveur dédié avec `--monde <dossier>` lit `monde.json` directement sans essayer `monde.json.bak`, contrairement au client et au serveur par nom (`list_worlds`). | Un `monde.json` abîmé avec un `.bak` sain ne démarre pas en mode dossier explicite. | À corriger en G3 (reprise `.bak` + test dédié). |
| C4 | `ecrire_atomique` ne synchronise pas le dossier parent ; un `.tmp` peut rester après un échec de création/écriture/remplacement. | Garantie limitée en cas de coupure de courant ; fichiers temporaires orphelins. | Mesure/robustesse en G3 (nettoyage `.tmp`, synchronisation dossier si disponible). |
| C5 | `Game::save` écrit `monde.json` même si une région ou un profil a échoué (les erreurs sont toutes remontées et `derniere_sauvegarde_ok` est faux). | Sauvegarde partielle possible ; pas silencieuse, mais l'ordre n'est pas transactionnel. | Documenté ; pas de changement de format ; évaluation en G3. |
| C6 | `FANALRG1` multi-colonnes : ordre des entrées non garanti (`HashMap`) ; `vu` dans `monde.json` non ordonné (`FxHashSet`). | Deux sauvegardes peuvent différer à l'octet sans différer de contenu. | G2 : comparer le contenu canonique (colonnes triées, `vu` trié) ou figer un format de fixture. |
| C7 | `monde.json` n'a pas de borne de taille à la lecture (un profil est limité à 256 Kio) ; `r.X.Z.corrompu` est unique et écrasé à chaque nouvelle corruption. | Consommation mémoire sur fichier énorme ; historique de corruption limité. | Durcissement à évaluer en G3. |
| C8 | Le serveur dédié garde le joueur 0 placeholder dans `Meta`/`monde.json`. | Aucun impact invité ; format solo inchangé. | Décision R6 : maintenu. |

## 8. Politique de version (décisions G1)

### R1 — Principe général

Les formats actuels sont des contrats : `monde.json` (schéma à 52 clés),
`FANALRG1` (régions) et `joueurs/<uuid>.json` (`VERSION_PROFIL = 1`). Aucun ne
change sans un lot dédié qui met à jour ce document, les verrous de tests, les
fixtures (G2) et prouve la relecture des anciens fichiers. Une version de format
n'est jamais confondue avec une version du jeu ni avec `VERSION_PROTOCOLE` (2,
inchangé).

### R2 — `monde.json`

- **Format = schéma JSON à 52 clés** (pas de numéro de format séparé). Les 52 noms,
  types et sens restent stables.
- **Évolution compatible** : ajout d'un champ **facultatif** avec `#[serde(default)]`
  uniquement si son absence n'empêche pas de comprendre le monde. Le verrou
  `CLES_META`/`TYPES_META` et les fixtures doivent être mis à jour dans le même lot ;
  une version ancienne ignore le champ inconnu mais **le perd en resauvegardant** :
  un champ porteur d'état essentiel n'est donc pas une évolution compatible par
  ajout.
- **Évolution incompatible** : renommage, suppression, changement de type ou de sens
  d'une clé, ou champ essentiel sans valeur par défaut sûre → nouveau format (nouveau
  fichier ou marqueur de format explicite) avec lecture de l'ancien et migration ;
  ne jamais réinterpréter les 52 clés existantes.
- **`version`** : reste la version du jeu qui a écrit le fichier (diagnostic,
  réécrite à chaque sauvegarde). Elle ne sert pas à décider du format. Une garde
  contre l'écrasement d'un monde écrit par une version plus récente (refus de
  sauvegarde, message clair, fichier conservé) est décidée comme durcissement G3,
  sans changement de format.
- **Champs inconnus** : ignorés à la lecture (comportement serde actuel) ; pas de
  `deny_unknown_fields`.

### R3 — Régions `FANALRG1`

- `FANALRG1` est le magic **et** la version 1 du format binaire. La disposition
  (en-tête + entrées `x, z, n, données zlib`, sections `Uni`/`Dense`, teintes) est
  figée.
- Il n'y a pas d'extension additive possible sans changer le magic. Toute évolution
  incompatible passe par un nouveau magic (ex. `FANALRG2`), lu en plus de
  `FANALRG1`, avec migration explicite (réécriture complète ou conservation de
  l'ancien fichier), jamais par une réinterprétation des octets existants.
- Avant qu'un nouveau magic puisse être livré, les versions déjà publiées doivent
  être protégées (aujourd'hui elles classent tout magic inconnu en `.corrompu`) :
  soit un contrôle de version en amont refuse d'ouvrir le monde, soit le nouveau
  format utilise un autre nom de fichier. Tant que cette garde n'existe pas, aucun
  changement de format de région n'est autorisé (C2, G3).
- Pas de `.bak` de région ; la récupération reste la mise de côté `.corrompu` et la
  régénération depuis la graine, avec perte des modifications de la région ou de la
  colonne concernée.

### R4 — Profils `joueurs/<uuid>.json`

- `version` (`VERSION_PROFIL = 1`) est une **version de format** numérique.
- Ajout compatible : champ facultatif avec `#[serde(default)]`, l'ancien lecteur
  l'ignore ; il garde la version 1 seulement si la perte du champ n'affecte pas
  l'état essentiel du joueur. Sinon, ou pour tout changement incompatible :
  `VERSION_PROFIL` est incrémenté, `lire_fichier` migre les versions antérieures, et
  les anciennes versions refusent déjà les versions futures (`lire_profil` rend
  `None`, `ecrire_profil` refuse, fichier conservé).
- L'identité et le chemin restent validés (UUID canonique) ; un fichier futur n'est
  jamais écrasé par le `.bak`.

### R5 — Protocole réseau

La politique des sauvegardes est indépendante du protocole V2 :
`VERSION_PROTOCOLE = 2`, messages, trames et JSON réseau restent inchangés. Une
future évolution de `Meta` envoyé dans `Bienvenue` devra vérifier qu'elle ne casse
pas ce message (même règle d'ajout facultatif / version de protocole dédiée).

### R6 — Joueur 0 du serveur dédié

Le placeholder joueur 0 est **maintenu** dans `Meta`/`monde.json` (`joueur 0`
inactif côté serveur). Le retirer changerait le format à 52 clés et la sauvegarde
solo/hôte ; les joueurs réseau restent dans `joueurs/<uuid>.json`. La question
laissée ouverte par F3 est ainsi tranchée : pas de retrait en G1.

### R7 — Fixtures et preuves (pour G2)

- G2 doit créer des fixtures **durables dans le dépôt** (pas `/tmp`) avec provenance
  documentée : date, commit/checkpoint générateur, graine/options, SHA-256 des
  octets. Couvrir au minimum : une référence C3 (une colonne), une référence C4
  (plusieurs colonnes/régions), un `monde.json` minimal ancien (champs récents
  absents), un profil valide et un profil de version future.
- Les tests lisent des **copies** de fixtures, jamais les originaux, et comparent
  le contenu canonique (colonnes triées, `vu` trié) quand l'ordre n'est pas garanti
  (C6). Un `.bak` ajouté par une sauvegarde sur copie est attendu.

### R8 — Liste de contrôle pour tout futur changement de format

1. Lot dédié et justification écrite dans ce document.
2. Identifier la version : `VERSION_PROFIL` incrémenté, nouveau magic de région, ou
   nouveau fichier/marqueur pour `monde.json` (jamais un changement silencieux).
3. Lecture des anciens fichiers et migration testées ; fichier d'origine conservé
   (`.bak` ou copie).
4. Refus explicite des versions futures sans écrasement (C1/C2 corrigés en G3 avant
   tout bump de région).
5. Fixtures et tests de compatibilité mis à jour ; protocole V2 vérifié inchangé si
   `Meta` ou le réseau sont concernés.
6. Mise à jour de `SAUVEGARDES-G1.md`, `ARCHITECTURE.md`, `PROGRESSION-AUTONOME.md`,
   `ROADMAP-AUTONOME.md` et `REPRISE-AUTONOME.md`.

## 9. Suite (G2 et G3)

- **G2 — fixtures durables** : créer et versionner les fixtures ci-dessus (R7),
  documenter leur provenance et leurs empreintes, ajouter les tests qui les lisent
  sans dépendre de `/tmp` ni de variables d'environnement manuelles.
- **G3 — écriture robuste et mesure** : corriger C1 (garde de version), C2 (futur
  magic de région), C3 (`.bak` avec `--monde <dossier>`), C4 (nettoyage `.tmp`,
  synchronisation du dossier parent), évaluer C5/C7 ; mesurer durée et taille des
  sauvegardes dans les mêmes conditions que les bancs existants (`bench.rs`,
  `bench_monde`) ; tester les échecs et reprises. Aucun format ne doit changer sans
  suivre R8.

## 10. Validation de G1

Aucun code n'a été modifié pour G1 (seuls les documents changent) : les formats
`monde.json` (52 clés), `FANALRG1`, `joueurs/<uuid>.json` et le protocole V2 restent
identiques. Tests ciblés relancés le 31 décembre 2026, tous verts :

- `etat_partie::tests` : 8 passés ; `profil_joueur::tests` : 4 passés ;
  `game::tests::liste_des_mondes_et_recuperation` : 1 passé ; `joueur::tests` :
  8 passés ; `fanal-world::save::tests` : 7 passés ;
- `tests/meta_p31f3.rs` : 1 passé ; `tests/sauvegarde_p31c3.rs` : 1 passé, 2 ignorés
  (outils manuels) ; `tests/sauvegarde_p31c4.rs` : 1 passé, 2 ignorés ;
  `tests/serveur_dedie.rs` : 5 passés.
- Les tests de référence ignorés n'ont pas été relancés (G2 remplace ces références
  `/tmp` par des fixtures durables) ; pas d'exécution Windows/GPU réelle.
