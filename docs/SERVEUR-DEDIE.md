# Serveur dédié `fanal-server` (prototype, lot P3)

`fanal-server` est un **premier prototype expérimental** de serveur sans fenêtre pour FANAL
1.6.0. Il vit dans le paquet Cargo existant (`[[bin]] name = "fanal-server"`, source
`src/bin/fanal_server.rs`), sans nouvelle crate et sans nouvelle dépendance. Aucun commit
n'a été créé pour ce lot.

Ce qu'il fait réellement : ouvrir ou créer un monde, l'écouter sur un port (protocole 2),
simuler les joueurs à 120 ticks/s avec une horloge monotone, envoyer les instantanés à
30 Hz, accepter les invités du client FANAL, enregistrer les modifications de blocs,
sauvegarder, s'arrêter proprement (Ctrl-C, SIGTERM ou durée). Depuis P3.1-H2 et P3.2
(30 décembre 2026), il ne dépend plus de `wgpu`, `winit`, `cpal`, `png`, `pollster` ni de
`fanal-render` : voir §2 et `docs/P31-H1-H2-FANAL-CLIENT.md`. Ce qu'il ne fait pas
encore : se configurer par fichier, offrir une console d'administration, authentifier
ou chiffrer (inchangé depuis P1).

Depuis le lot P3.1-A, la simulation et `SessionHote` ne dépendent plus du type `Input`
de winit : l'entrée locale est une `EntreeSimulation` neutre (`src/entree_simulation.rs`),
le serveur passe toujours `None`, et un échec de sauvegarde à l'arrêt renvoie le code 1
(voir §12).

## 1. Objectif

Préparer la séparation entre le client graphique (`fanal`) et la simulation :

- rendre la logique accessible depuis une bibliothèque (`src/lib.rs`) ;
- regrouper l'orchestration de l'hôte dans `SessionHote` (`src/session.rs`), partagée par
  `App` (client graphique) et le serveur dédié, sans dupliquer la logique ;
- exécuter une session hôte sans fenêtre, sans `Renderer`, sans Vulkan et sans audio ;
- conserver le client graphique, le solo, le multijoueur intégré, les sauvegardes et le
  protocole tels quels.

## 2. Niveau réel d'indépendance graphique

| Élément | Compilé dans le paquet | Initialisé par `fanal-server` | Preuve |
|---|---|---|---|
| Fenêtre (`winit`) | non dans `fanal` ; oui dans `fanal-client` (P3.1-H2) | **non** | `cargo tree -p fanal -i winit` → 101 ; bilan : `fenêtre 0 boucle(s)` |
| Rendu (`wgpu`, `Renderer`, shaders) | non dans `fanal` ; `fanal-render` + `fanal-client` (`models`/`sculpt` CPU restent dans `fanal`, P3.1-H2) | **non** (0 instance, 0 moteur) | `cargo tree -p fanal -i wgpu` → 101 ; bilan : `Renderer 0 instance(s), 0 moteur(s)` |
| Audio (`cpal`) | non dans `fanal` ; oui dans `fanal-client` (`audio.rs`) | **non** | `cargo tree -p fanal -i cpal` → 101 ; bilan : `audio 0 sortie(s)` |
| Maillage des sections | oui (`fanal-world`) | **non** (désactivé) | `World::desactiver_maillage()` ; bilan : `0 colonne(s) maillée(s)` |
| Génération, lumière, simulation, sauvegarde, réseau | oui | oui | monde chargé, ticks, sauvegarde et accueil vérifiés (voir §10) |

- **Mise à jour P3.1-H2/P3.2 (30 décembre 2026).** Les caisses `wgpu`, `winit`, `cpal`,
  `png`, `pollster` et `fanal-render` ne font plus partie du graphe de `fanal`
  (`cargo tree -p fanal -i <caisse>` → code 101). Le binaire `fanal-server` (release
  Linux, construit sans ALSA en 17,35 s) fait **2 566 128 octets** ; `ldd` ne liste que
  `linux-vdso`, `libgcc_s`, `libm`, `libc` et `ld-linux` ; `nm`/`strings` ne trouvent aucun
  symbole `wgpu`/`winit`/`cpal`/`alsa`. Création et rechargement headless réels (3 s
  chacun, sans `DISPLAY` ni ALSA) : code 0, 359 ticks (119,7 TPS, 0 sauté), compteurs
  `Renderer 0/0, audio 0, fenêtre 0`, 577 colonnes, 0 maillée. Détail :
  `docs/P31-H1-H2-FANAL-CLIENT.md`. Les mesures historiques ci-dessous (P3.1-C2 : serveur
  3 214 392 o, client 14 352 720 o, caisses compilées dans le paquet) décrivent l'état
  antérieur à H2 et ne s'appliquent plus au binaire actuel.
- **Bibliothèques système.** `ldd target/release/fanal-server` (Linux) ne liste que
  `linux-vdso`, `libgcc_s`, `libm`, `libc` et `ld-linux` : ni Vulkan, ni X11/Wayland, ni
  ALSA. Ce n'est pas une preuve suffisante à elle seule (`wgpu` charge Vulkan
  dynamiquement), mais elle est cohérente avec les compteurs à zéro et avec l'absence de
  `DISPLAY` dans les essais.
- **Mode sans maillage.** `World.maillage = false` : `request_mesh` et `want_far` ne font
  rien ; `stream` ne place plus ni maillages, ni tuiles lointaines, ni teintes à envoyer ;
  une colonne est prête dès `Stage::Lit` (la barre de chargement n'attend plus le
  maillage). La **lumière est conservée** : la simulation s'en sert (créatures, pousses,
  vérifications de jeu) et elle n'a pas été retirée sans preuve. La génération, les
  collisions, les entités, les blocs, le journal, les sauvegardes et le réseau sont
  inchangés.
- **Résidus.** L'extraction `fanal-world`, `fanal-core`, `fanal-protocol`, `fanal-render`
  et `fanal-client` est faite : `fanal-server` est indépendant du moteur graphique à la
  compilation et à l'exécution. `models`, `sculpt`, `meteo_geo`, `mobs_geo`, `nef_geo` et
  les méthodes `*_geo` restent dans `fanal` comme géométrie CPU sans dépendance
  graphique ; leur déplacement éventuel vers `fanal-client` est un nettoyage ultérieur.

## 3. Compilation

```sh
# serveur seul, sans la fonctionnalité robot
cargo build --release --locked --bin fanal-server
# vérification de tous les binaires sans robot
cargo build --release --locked --bins
# client graphique avec les bancs (nécessaire pour fanal --bench)
cargo build --release --locked --features robot
```

Résultats mesurés (Linux, VM 4 vCPU) : `--bin fanal-server` code 0 (62 s),
`--features robot` code 0 (59 s), `--bins` code 0. `Cargo.lock` est inchangé.

## 4. Démarrage

Le dossier des mondes suit les règles du jeu (`save::root()`) : `FANAL_MONDES` s'il est
défini, sinon `mondes/` à côté des données du jeu. `--monde` accepte un nom de la liste
des mondes ou un dossier contenant `monde.json`.

Exemples réellement exécutés sans `DISPLAY` ni `WAYLAND_DISPLAY` (VM Linux, code 0) :

```sh
export FANAL_MONDES=/tmp/fanal-p3-mondes
./target/release/fanal-server --monde "Mesure P3" --creer --graine p3-mesure \
    --port 0 --sans-upnp --duree 10
./target/release/fanal-server --monde "Mesure P3" --port 0 --sans-upnp --duree 10
./target/release/fanal-server --monde /tmp/fanal-p3-mondes/mesure_p3 --rayon 4 \
    --port 0 --sans-upnp --duree 10
timeout --preserve-status -s INT 3 ./target/release/fanal-server \
    --monde "Mesure P3" --port 0 --sans-upnp        # arrêt propre, code 0
```

Sortie type du premier essai (extraits) :

```
Monde : « Mesure P3 » — /tmp/fanal-p3-mondes/mesure_p3
Chargement du monde : 526 ms · 75 colonnes chargées · maillage désactivé
Écoute : TCP + UDP sur le port 42043 — adresse locale 10.90.127.238:42043 (protocole 2, 4 joueurs au maximum)
Cadence : 120 ticks/s (pas fixe 1/120 s, horloge monotone) · instantanés 30 Hz · sauvegarde auto 60 s
Rendu : désactivé (ni fenêtre, ni Renderer, ni audio, ni maillage) · UPnP : désactivé
Démarrage complet : 552 ms
...
Arrêt : durée demandée atteinte.
Bilan du serveur :
- Boucle : 1195 ticks en 10.01 s · 119.4 ticks/s · 4 rattrapage(s) abandonné(s) (4 tick(s) sauté(s))
- Tick d'hôte (simulation + réseau) : moy 160.2 µs · P50 77 µs · P95 333 µs · P99 2054 µs · max 10914 µs
- Instantanés : 298 construits · moy 11.2 µs · max 223 µs
- Sauvegarde et arrêt : 73.6 ms · 1 sauvegarde(s) · moy 13.3 ms · max 13.3 ms
- Réseau : 0 joueur(s) connecté(s) · 0 message(s) envoyé(s) · 0 reçu(s) · ...
- Monde : 577 colonnes chargées · 0 colonne(s) maillée(s) · registre : 1 position(s) modifiée(s) (32 octets)
- Dépendances graphiques initialisées : Renderer 0 instance(s), 0 moteur(s) · audio 0 sortie(s) · fenêtre 0 boucle(s)
- Processus : CPU 15.89 s · mémoire résidente max 269.1 Mio (initiale 24.8 Mio)
- Monde sauvegardé : /tmp/fanal-p3-mondes/mesure_p3
```

La ligne `[ 5.0 s]` (puis toutes les 5 s) donne le TPS, la moyenne et le P50 du tick, le
nombre de colonnes chargées et la mémoire résidente. Le joueur 0 (hôte) reste à sa
position d'apparition sans entrées ; les invités occupent les places 1 à 3.

## 5. Options disponibles

Toutes les options ci-dessous sont réellement analysées par `serveur::analyser_arguments`
et figurent dans `fanal-server --aide` :

| Option | Effet | Défaut | Remarques |
|---|---|---|---|
| `--monde <nom\|dossier>` | monde à ouvrir ou à créer | obligatoire | nom de `Game::list_worlds()` ou dossier avec `monde.json` |
| `--creer` | crée le monde dans le dossier des mondes | non | refuse un monde existant (code 2) |
| `--graine <texte>` | graine du monde créé | aléatoire si vide | texte ou nombre, hachés comme dans le jeu |
| `--port <n>` | port TCP et UDP d'écoute | `7777` | `0` = port libre choisi par le système |
| `--nom <texte>` | nom annoncé de l'hôte | nom du monde | visible par les invités |
| `--pvp <on\|off>` | autorise les dégâts entre joueurs | `on` | copié dans `Meta.pvp` |
| `--rayon <n>` | rayon de chargement en chunks | `11` | 2 à 18 |
| `--sans-upnp` | n'ouvre pas le port sur la box | non | sans cette option et hors port 0, UPnP est tenté |
| `--duree <s>` | arrêt propre après ce nombre de secondes | illimité | décimal accepté (ex. `1.2`) |
| `--aide`, `-h` | affiche l'aide | — | code 0 |

Codes de sortie mesurés : `0` succès (y compris `--aide` et arrêt demandé) ; `2` erreur
d'usage, monde introuvable, `--creer` sur un monde existant, option inconnue, port hors
bornes (vérifiés : sans argument, monde absent, création sur monde existant, option
inconnue, port 70000) ; `1` erreur d'exécution (échec de chargement, port déjà pris,
sauvegarde impossible). Depuis P3.1-A, un échec de la sauvegarde finale affiche
`Sauvegarde en échec : …`, écrit le détail sur la sortie d'erreur et renvoie 1 (vérifié
par `serveur_dedie_sauvegarde_en_echec_renvoie_code_1`) ; auparavant le serveur annonçait
« Monde sauvegardé » et renvoyait 0 malgré l'échec.

## 6. Boucle de tick

- **Fréquence** : pas fixe `DT = 1/120 s`, identique à la physique existante
  (`player.rs`). Le serveur appelle un pas par réveil :
  `SessionHote::tick(g, None, DT, DT, 1.0)` (`update_hote` + journal des blocs + néfs +
  instantané toutes les 33 ms).
- **Horloge monotone** : `std::time::Instant`, échéance `prochain += DT`. Le serveur
  dort jusqu'à l'échéance (`sleep` borné à 20 ms), donc il ne tourne pas en boucle chaude
  et ne consomme pas 100 % d'un cœur au repos (mesuré : 2,36 s de CPU pour 10 s à
  rayon 4, chargement compris ; 12 à 16 s à rayon 11, génération des 577 colonnes
  comprise).
- **Retard** : au réveil, il exécute jusqu'à 12 pas en retard ; au-delà, il abandonne le
  retard et recale l'échéance sur l'instant présent (`prochain = maintenant + DT`), en
  comptant les ticks sautés. Pas de spirale de rattrapage. En 10 s : 0 tick sauté à
  rayon 4, 4 à 5 sautés à rayon 11 pendant le chargement de fond (pics de 11 à 43 ms,
  TPS réel 119,3 à 119,9).
- **Dérive** : chaque échéance est recalculée depuis l'horloge monotone, jamais depuis le
  nombre de ticks ; il n'y a pas d'accumulation de `dt` flottant côté serveur.
- **Instantannés** : toutes les `PERIODE_INSTANTANE = 0,033 s` de temps transmis (soit
  environ 30 Hz ; mesuré : 298 à 299 instantanés en 10 s). La cadence n'est pas encore
  configurable.
- **Tâches de fond** : la génération et l'éclairage des colonnes restent dans les
  ouvriers de `World` (2 à 12 tâches), comme dans le client ; le fil principal applique
  les résultats. Le chargement initial ne bloque que jusqu'à `rayon 2,5` autour de
  l'hôte (72 à 75 colonnes prêtes en 325 à 553 ms) ; le reste du rayon (577 colonnes à
  rayon 11) se charge en arrière-plan pendant la boucle.
- **Sauvegarde** : synchrone, héritée de `Game` (toutes les 60 s de temps simulé et à
  l'arrêt) ; elle n'est pas asynchrone. Mesurée : 3,4 à 46,3 ms selon les colonnes
  modifiées et le bruit de la VM.
- **Instrumentation** : `Game.stats` (P2) fournit les ticks (moyenne, P50, P95, P99, max),
  les pas, les instantanés, les sauvegardes, le TPS et les colonnes ; le serveur ajoute
  le compteur de ticks sautés et les relevés CPU/RSS (`/proc/self/stat` et
  `/proc/self/status` sous Linux ; absents ailleurs).

## 7. Fichiers de sauvegarde utilisés

Aucun nouveau format : le serveur utilise `Game::open`, `Game::create` et `Game::save`.

- `mondes/<dossier>/monde.json` : `Meta` (joueur 0, heure, options…), écriture atomique
  `.tmp` + `sync_all` + remplacement ; copie de secours `monde.json.bak`.
- `mondes/<dossier>/regions/r.X.Z.fnl` : régions de 16×16 colonnes modifiées (format
  binaire zlib `FANALRG1` inchangé, écrit via `Store`).
- `plantage.log` à la racine des données en cas d'incident.
- Le chemin exact est affiché au démarrage (`Monde : « … » — <dossier>`).

Test d'intégration réalisé : création par le serveur → modification d'un bloc hors
serveur → sauvegarde → arrêt → redémarrage → accueil d'un client `Invite` → le bloc
modifié est présent dans `Bienvenue` → nouvel arrêt. Voir §10.

## 8. Procédure d'arrêt

- **Ctrl-C (SIGINT) ou SIGTERM** sous Unix : le gestionnaire de signaux (`signal`, FFI
  `extern "C"`, sans dépendance) pose un drapeau atomique ; la boucle termine le tick en
  cours, journalise `Arrêt : signal d'arrêt (Ctrl-C / SIGTERM).`, sauvegarde le monde,
  détruit l'hôte (les invités reçoivent `Ferme`), attend 60 ms que le fil réseau envoie
  le message, puis quitte avec le code 0. Vérifié avec `timeout --preserve-status -s INT
  3` : code 0, `Monde sauvegardé` affiché.
- **`--duree <s>`** : même chemin, raison `Arrêt : durée demandée atteinte.` (code 0).
- **Sous Windows** : `SetConsoleCtrlHandler` est installé par le même module, mais n'a
  pas pu être testé ici.

## 9. Limitations connues du prototype

- Les caisses `wgpu`, `winit`, `cpal` restent compilées (voir §2) ; le binaire pèse
  ~3,2 Mo et embarque du code inutilisé.
- Le joueur 0 (hôte) reste immobile à l'apparition : le serveur n'a ni console, ni
  commandes en jeu. Le monde n'est chargé qu'autour de ce joueur (limite existante du
  multijoueur) : un invité très éloigné n'est pas couvert.
- Un seul serveur par monde (pas de verrou de dossier) ; la sauvegarde est synchrone ;
  la cadence des instantanés est fixe (30 Hz).
- Pas d'UPnP avec `--port 0` ; UPnP n'a pas été essayé ici (pas de box ni de réseau
  public dans le bac à sable). `--sans-upnp` a été utilisé pour tous les essais.
- Pas de fichier de configuration, pas de démon/systemd, pas de journalisation fichier
  (stdout uniquement), pas de rotation de journaux.
- Protocole 2 inchangé : pas de chiffrement, pas d'authentification, pas de chat, pas de
  reconnexion avancée, 4 joueurs au maximum. Les invités ne sont pas sauvegardés
  (seul le joueur 0 l'est, comme avant).
- Les statistiques du bilan sont cumulées depuis le démarrage : les pics de la phase de
  chargement de fond (rayon 11) gonflent P99 et max.
- Essais non réalisés : client graphique fenêtré connecté au serveur, deux joueurs
  réels, Windows, vraie box UPnP. Voir §10.

## 10. Validation locale

| Commande | Ce qu'elle vérifie | Résultat mesuré |
|---|---|---|
| `cargo test --locked --lib serveur` | 5 tests unitaires : options/aide/erreurs, monde introuvable, monde par dossier, monde sans maillage | 5 réussis |
| `cargo test --locked --lib session` | 3 tests unitaires : démarrage/PVP/journal, tick sans entrée locale et pause, tick avec entrée locale (déplacement) | 3 réussis |
| `cargo test --locked --lib reseau::tests` | 14 tests réseau (transport, messages, assainissement) ; le test de fusion est dans `fanal-protocol`, les conversions dans `tests_entree_simulation` (2 tests) | 14 réussis |
| `cargo test --locked -p fanal-protocol` | 53 tests du noyau réseau (constantes 1, `BlocReseau` 3, instantanés 4, trames 7, entrées 6, panneaux 2, entités 8, objets 6, sons 3, conteneurs 3, états 7, messages 3) | 53 réussis |
| `cargo test --locked --test serveur_dedie` | 4 tests d'intégration : cycle complet (création, modification d'un bloc, sauvegarde, redémarrage, client `Invite` réel, `Bienvenue`, instantané) ; deux invités réseau headless distincts et déconnexion ; sauvegarde en échec → code 1 ; copie antérieure rechargée avec inventaire d'invité renvoyé dans l'instantané | 4 réussis |
| `cargo test --workspace --locked` | 83 tests unitaires `fanal` + 53 `fanal-protocol` + 6 intégration `protocole` + 1 `sauvegarde_p31c3` (+2 ignorés) + 4 `serveur_dedie` + 23 `fanal-launcher` (170 réussis) | code 0 |
| `./target/release/fanal-server --aide` | aide complète | code 0 |
| Essais manuels sans `DISPLAY` (§4) | démarrage, écoute TCP+UDP locale, bilan, compteurs graphiques à 0, SIGINT | codes 0 |

Catégories, sans les confondre :

- **Test unitaire** : `serveur::tests`, `session::tests` (sans binaire ni client).
- **Test d'intégration** : `tests/serveur_dedie.rs` (binaire réel + `Invite` réel en
  boucle locale).
- **Test de transport réseau** : les échanges TCP et UDP réels sur `127.0.0.1` faits par
  le test d'intégration (connexion, `Bienvenue`, entrées, instantané).
- **Test avec client simulé** : `Invite` est le type réseau du jeu, piloté sans `App` ni
  `Renderer` ; ce n'est pas un faux client.
- **Test avec client graphique réel** : **non fait** (pas de serveur X/Wayland ni de
  Vulkan dans le bac à sable). À faire sur une machine avec écran :
  lancer le serveur, puis dans FANAL : Multijoueur → Rejoindre → `127.0.0.1:7777`
  (ou l'adresse affichée), vérifier l'arrivée, le déplacement, la pose d'un bloc, la
  sauvegarde et l'arrêt.
- **Test avec deux joueurs réels** : **non fait**.
- **Windows** : **non testé**.

## 11. Prochaines étapes (lot P3.1 proposé)

1. **Crates séparées** pour retirer les caisses graphiques de la compilation du serveur :
   `fanal-protocol` (noyau constantes/`BlocReseau`/objets/sons/entrées/panneaux/entités/
   conteneurs/états/`MessageInvite`/instantanés/trames : **fait en P3.1-C1 à C3**, voir
   `docs/PROTOCOLE-RESEAU.md` ; `MessageHote`, `Meta`, `RoleJeu`, validation et transport
   restent dans `reseau.rs`), `fanal-world` (`blocks`, `gen`, `noise`, `world`, `save`, `mesh` hors
   rendu), `fanal-core` (`game`, `joueur`, `player`, `mobs`, `survie`, `items`, `inv`,
   `session`, `stats` simulation), puis `fanal-render` / `fanal-client` pour `app`,
   `render`, `audio`, `ui`, `lancement`.
2. **Découplage de l'entrée** (`Input` de winit → `EntreeSimulation` neutre) : **fait
   en P3.1-A** (§12). Reste à passer `fanal-server` en binaire d'une crate serveur sans
   `wgpu`/`winit`/`cpal` (P3.1-B/D).
3. **Configuration serveur** minimale (fichier clé=valeur ou options), cadence
   d'instantanés réglable, journal fichier.
4. **Sauvegarde asynchrone** (copie de la sauvegarde : 3 à 46 ms mesurées) et verrou de
   dossier pour un seul serveur par monde.
5. **Chargement autour des invités** et sauvegarde de tous les joueurs (chantiers déjà
   identifiés dans `RAPPORT-MULTIJOUEUR.md`).
6. **Validation réelle** : client graphique connecté, deux machines, Windows, UPnP.

## 12. Lot P3.1-A — entrée neutre et validation du serveur

Le lot P3.1-A ne change ni le protocole (version 2), ni le format des sauvegardes, ni les
fréquences, ni la physique, ni le gameplay, et ne crée aucune crate.

- **Type neutre** : `src/entree_simulation.rs` définit `EntreeSimulation`, sans aucun
  type winit : directions `avant` et `cote` (−1 à 1), `saut` et `saut_presse`,
  `accroupi` et `accroupi_presse`, `courir`, boutons et impulsions souris (`gauche`,
  `droite`, `gauche_pressee`, `droite_pressee`, `milieu_presse`), `molette`, `regard`
  (`[f32; 2]`), `case` (`Option<u8>`), actions (`lacher`, `allumer`, `annuler`, `forme`,
  `vol`, `barre`, `amarrer`, `sortir`). `tenue()` garde l'état tenu et efface impulsions,
  regard, molette, case et actions ; `case_valide()` borne la case à 0..=8.
- **Frontière client** : `Input` (`src/input.rs`) reste le type du client graphique
  (touches winit, texte, souris) pour les menus, l'inventaire, le carnet et le harnais
  robot. `Input::commandes()` le traduit en `EntreeSimulation` ; `App::tick` l'appelle
  une fois par image, sans allocation.
- **Simulation** : `Game::update`, `update_hote`, `pas_distant`, `nef::helm_keys`,
  `barque::barque_act` et `SessionHote::tick` prennent `Option<&EntreeSimulation>` ou
  `&EntreeSimulation`. Le serveur passe `None` ; un hôte sans entrée locale joue quand
  même les entrées distantes.
- **Réseau** : `EntreeJoueur::depuis_commandes` et `vers_commandes` remplacent
  `depuis_input` et `vers_input` (devenues les fonctions libres `entree_depuis_commandes`
  et `entree_vers_commandes` en P3.1-C2) ; `src/reseau.rs` n'importe plus winit. `vers_commandes`
  garde `saut_presse = saut && saut_presse` et borne `case` à 0..=8, comme l'ancien
  chemin.
- **Commandes de jeu (P3.1-B1)** : les trois indications qui citaient une touche
  (`game.rs` pour C, `nef.rs` pour V, `mobs.rs` pour L) passent par `CommandeJeu` et
  `LibellesCommandes` (`src/entree_simulation.rs`), sans type winit. Le client injecte
  les libellés configurés dans `Game.libelles` ; le serveur garde les défauts `C`, `V`,
  `L`. `game.rs`, `nef.rs`, `mobs.rs`, `barque.rs`, `session.rs`, `serveur.rs`,
  `reseau.rs` et `entree_simulation.rs` n'importent plus winit. Seuls les modules client
  (`touches.rs`, `input.rs`, `app.rs`, `carnet.rs`, `inv.rs`, `lancement.rs`, outils et
  tests `robot`) gardent `KeyCode`/winit. Détail : `docs/DEPENDANCES-MOTEUR.md`.
- **Compilation** : `Cargo.toml` est inchangé (`wgpu`, `winit`, `cpal` restent des
  dépendances du paquet `fanal`) ; `cargo tree -p fanal -i winit` (idem `wgpu`, `cpal`)
  montre toujours `winit v0.30.13 └── fanal v1.6.0`. Le retrait complet de la compilation
  est le lot P3.1-B/D.
- **Sauvegarde** : `Game.derniere_sauvegarde_ok` retient le résultat de `Game::save` ; à
  l'arrêt, `fanal-server` affiche « Monde sauvegardé » et renvoie 0 si vrai, sinon
  « Sauvegarde en échec », un message sur la sortie d'erreur et le code 1.

### Mesures après modification (release Linux, VM 4 vCPU, sans `DISPLAY`)

| Scénario | Durée | Ticks | TPS réel | Sautés | P50 / P95 / P99 / max | Sauvegarde | RSS max | CPU | Graphique / audio / fenêtre / maillage |
|---|---:|---:|---:|---:|---|---:|---:|---:|---|
| Rayon 11, création, 0 invité | 10 s | 1199 | 119,9 | 0 | 61 / 100 / 140 / 3113 µs | 6,9 ms | 306,5 Mio | 7,21 s | 0 / 0 / 0 / 0 |
| Rayon 11, rechargement, 0 invité | 10 s | 1199 | 119,9 | 0 | 66 / 101 / 131 / 1633 µs | 2,3 ms | 308,4 Mio | 6,64 s | 0 / 0 / 0 / 0 |
| Rayon 4, création, 0 invité | 10 s | 1199 | 119,9 | 0 | 30 / 59 / 84 / 2036 µs | 3,1 ms | 67,7 Mio | 1,33 s | 0 / 0 / 0 / 0 |
| Rayon 4, 1 invité headless (7 s, parti à 7,0 s) | 12 s | 1439 | 119,9 | 0 | 29 / 58 / 73 / 2006 µs | 2,2 ms | 77,3 Mio | 1,39 s | 0 / 0 / 0 / 0 |

L'invité headless est un petit client temporaire hors dépôt, compilé avec la bibliothèque
`fanal` (`Invite`, `EntreeJoueur`) : il a reçu `Bienvenue` (id 1) et 210 instantanés
(2 joueurs au plus) ; le serveur a échangé 213 messages (TCP 11 643 o émis / 399 o reçus,
UDP 2 123 643 o émis / 67 461 o reçus). Ces chiffres ne sont pas comparés à ceux de P3
comme un gain : les scénarios et le bruit de la VM diffèrent (P3 : P50 45 µs à rayon 4,
71 à 77 µs à rayon 11). Aucun gain de performance n'est revendiqué.

### Mesures après P3.1-B1 (même méthode, release Linux, sans `DISPLAY`)

| Scénario | Durée | Ticks | TPS réel | Sautés | P50 / P95 / P99 / max | Sauvegarde | RSS max | CPU | Graphique / audio / fenêtre / maillage |
|---|---:|---:|---:|---:|---|---:|---:|---:|---|
| Rayon 4, création, 0 invité | 10 s | 1184 | 118,4 | 12 | 62 / 401 / 4089 / 17005 µs | 15,8 ms | 68,0 Mio | 2,78 s | 0 / 0 / 0 / 0 |
| Rayon 11, création, 0 invité | 10 s | 1194 | 119,3 | 4 | 81 / 215 / 2216 / 16190 µs | 8,9 ms | 309,9 Mio | 15,90 s | 0 / 0 / 0 / 0 |
| Rayon 11, rechargement, 0 invité | 10 s | 1181 | 118,0 | 16 | 81 / 347 / 3611 / 84192 µs | 2,9 ms | 309,7 Mio | 13,49 s | 0 / 0 / 0 / 0 |
| Rayon 4, 1 invité headless (7 s, parti à 7,1 s) | 12 s | 1425 | 118,7 | 12 | 62 / 207 / 3070 / 20100 µs | 69,2 ms | 68,8 Mio | 3,87 s | 0 / 0 / 0 / 0 |

Ces chiffres sont plus bruités que ceux de P3.1-A (la VM a connu des pics de charge :
plus de ticks sautés, sauvegarde à 69 ms dans le scénario avec invité, P99 plus haut).
Aucun gain ni régression de performance n'est attribué à P3.1-B1 : le chemin chaud de
simulation n'a pas changé, seuls trois libellés de message et leur injection ont bougé.
L'invité headless a reçu 207 instantanés ; le serveur a échangé 209 messages envoyés /
196 reçus (TCP 1800 o émis / 399 o reçus, UDP 2 148 707 o émis / 66 432 o reçus).

### Validation après P3.1-C1 (release Linux, sans `DISPLAY`)

Scénario rayon 4, graine `p31c1`, `--duree 10` : création (code 0, 1187 ticks, 118,6 TPS,
P50 57 µs, P95 740 µs, P99 4805 µs, max 19 080 µs, 296 instantanés, sauvegarde 7,9 ms,
1 sauvegarde, 137 colonnes, 0 maillée, compteurs 0/0/0, 76,1 Mio RSS) puis rechargement
du même monde (code 0, 1159 ticks, 115,8 TPS, P50 66 µs, P95 1241 µs, P99 8983 µs,
max 37 145 µs, 289 instantanés, sauvegarde 10,1 ms, 137 colonnes, compteurs 0/0/0).
La VM était chargée (ticks sautés, P99 élevé) : aucun gain ni régression n'est attribué à
P3.1-C1. Les tests `serveur_dedie` couvrent la connexion de deux invités headless, les
instantanés et la déconnexion (§10).

Non testé ici : client graphique fenêtré, deux clients graphiques, Windows, UPnP réel.
Le client graphique reste à vérifier manuellement (voir §10 et la procédure Windows).

### Validation après P3.1-C2 (release Linux, sans `DISPLAY`)

Scénario rayon 4, graine `p31c2`, `--duree 10`, 0 invité :

- **Création** (`--creer`, code 0) : 1199 ticks, 119,9 TPS, 0 tick sauté, tick moy
  101,9 µs (P50 62, P95 195, P99 1102, max 4127 µs), 299 instantanés, sauvegarde et arrêt
  64,2 ms (1 sauvegarde, 4,0 ms), 137 colonnes, 0 maillée, registre 0 position / 0 octet,
  compteurs graphiques/audio/fenêtre 0/0/0, CPU 4,36 s, RSS max 86,4 Mio (initiale
  40,2 Mio), chargement 618 ms, démarrage complet 631 ms.
- **Rechargement** du même monde (code 0) : 1199 ticks, 119,9 TPS, 0 sauté, tick moy
  102,8 µs (P50 63, P95 155, P99 1277, max 5475 µs), 299 instantanés, sauvegarde et arrêt
  77,2 ms (1 sauvegarde, 17,0 ms), 137 colonnes, 0 maillée, registre 0/0, compteurs
  0/0/0, CPU 3,90 s, RSS max 85,5 Mio (initiale 36,5 Mio), chargement 504 ms, démarrage
  complet 504 ms.
- **Compatibilité sauvegarde antérieure** : le dossier `/tmp/p31c2-avant` créé avant le
  lot a été copié dans `/tmp/p31c2-compat` (l'original n'a pas été modifié) ;
  `fanal-server --monde c2 --rayon 4 --duree 2` sur la copie : code 0, chargement 548 ms,
  239 ticks en 2,00 s, 119,5 TPS, 0 sauté, P50 64 µs, max 6754 µs, sauvegarde 68,8 ms,
  137 colonnes, 0 maillée, compteurs 0/0/0, RSS max 85,8 Mio.
- **Invités headless** : `tests/serveur_dedie.rs` (3 tests, 20,72 s) passe : cycle complet
  avec `Invite` réel, deux invités distincts et déconnexion, sauvegarde en échec → code 1.

La VM était chargée pendant ces mesures (pics de charge, ticks P99 plus élevés que dans
les lots précédents) : aucun gain ni régression de performance n'est attribué à P3.1-C2,
qui ne change ni la simulation ni le transport. Non testé ici : client graphique fenêtré,
Windows, UPnP réel, vrai réseau multi-machines.

### Validation après P3.1-C3 (release Linux, sans `DISPLAY`)

Graine `p31c3`, rayon 4, `--duree 10`, 0 invité, trois créations et trois rechargements
(codes 0). Médianes (les valeurs individuelles et les extrêmes sont dans
`docs/DEPENDANCES-MOTEUR.md` §10) :

- **Création** (`--creer`) : 1199 ticks, 119,9 TPS, 0 tick sauté, tick moy 96,8 µs (P50 64,
  P95 152, P99 1007, max 4079 µs), 299 instantanés, sauvegarde et arrêt 68,4 ms (1
  sauvegarde), 137 colonnes, 0 maillée, registre 0/0, compteurs graphiques/audio/fenêtre
  0/0/0, CPU 2,68 s (médiane), RSS max 67,3 Mio, chargement 296 ms, démarrage complet
  306 ms.
- **Rechargement** : 1197 ticks, 119,6 TPS, 2 ticks sautés, tick moy 99,9 µs (P50 71,
  P95 150, P99 1066, max 6273 µs), 299 instantanés, sauvegarde et arrêt 72,0 ms, 137
  colonnes, 0 maillée, compteurs 0/0/0, CPU 2,80 s, RSS max 67,4 Mio, chargement 310 ms,
  démarrage 311 ms.
- **Avant P3.1-C3** (une mesure, mêmes paramètres) : création 1199 ticks, 119,9 TPS,
  0 sauté, tick moy 74,2 µs (P50 60, P95 107, P99 237, max 5174 µs), 299 instantanés,
  sauvegarde et arrêt 74,3 ms, RSS 68,7 Mio, CPU 2,06 s ; rechargement 1195 ticks, 119,4
  TPS, 2 ticks sautés, tick moy 72,0 µs (P50 64, P95 114, P99 168, max 2447 µs), 298
  instantanés, sauvegarde et arrêt 100,1 ms, RSS 67,6 Mio, CPU 2,62 s. La VM a connu des
  pics de charge pendant les mesures après (troisième rechargement : max 35 640 µs, P99
  1541 µs) : ces chiffres ne démontrent ni gain ni régression ; le chemin de simulation
  n'a pas changé.
- **Sauvegarde de référence** : monde avec blocs modifiés, sac, équipement, coffre de 27
  cases, fourneau et néf créé avant le lot (`/tmp/p31c3-reference-original`, copie intacte).
  La copie est relue, vérifiée, resauvegardée puis relue une seconde fois : code 0 et
  empreintes SHA-256 finales identiques aux empreintes initiales ; l'original n'est pas
  modifié. Un test permanent (`tests/sauvegarde_p31c3.rs`) refait ce cycle sur un monde
  temporaire.
- **Invités headless et copie antérieure** : `tests/serveur_dedie.rs` passe avec 4 tests
  (25,64 s) : les 3 scénarios précédents plus `serveur_dedie_copie_anterieure_et_inventaire_invite`
  (le serveur rouvre une copie prise avant modification de l'original ; un client `Invite`
  réel envoie `MessageInvite::EtatLocal` avec une pile de baies et retrouve cet inventaire
  dans l'instantané `EtatReseau`).

Non testé ici : client graphique fenêtré, deux clients graphiques, Windows, UPnP réel, vrai
réseau multi-machines.

### Validation après P3.1-C4 (release Linux, sans `DISPLAY`)

Graine `p31c3`, rayon 4, `--duree 10`, 0 invité, trois créations et trois rechargements
(codes 0), compteurs graphiques/audio/fenêtre 0/0/0, 137 colonnes, 0 maillée, registre
0 position / 0 octet. Médianes après — **création** (`--creer`) : chargement 269 ms,
démarrage 278 ms, 119,9 TPS, sauvegarde et arrêt 5,2 ms (1 sauvegarde),
RSS max 68,5 Mio, CPU 2,10 s ; **rechargement** : chargement 274 ms, démarrage 275 ms,
119,6 TPS, sauvegarde et arrêt 4,9 ms, RSS max 68,0 Mio, CPU 2,29 s. Avant (mêmes
paramètres) : création chargement 278 ms, démarrage 286 ms, 118,4 TPS, sauvegarde 6,7 ms,
RSS 68,3 Mio, CPU 2,68 s ; rechargement chargement 280 ms, démarrage 281 ms, 119,9 TPS,
sauvegarde 6,7 ms, RSS 66,5 Mio, CPU 2,28 s. La VM est bruitée : ces chiffres ne
démontrent ni gain ni régression ; le chemin de simulation n'a pas changé.

- **Sauvegarde de référence P3.1-C4** : monde à quatre colonnes modifiées dans trois
  régions (`r.-1.0.fnl`, `r.0.-1.fnl`, `r.0.0.fnl`) avec 8 blocs modifiés (coordonnées
  positives et négatives), coffre, fourneau et foyer de phare, créé avant le lot
  (`/tmp/p31c4-reference-original`, copie intacte). La copie est relue, vérifiée,
  resauvegardée puis relue : code 0, empreintes SHA-256 identiques, original inchangé.
  Test permanent : `tests/sauvegarde_p31c4.rs` (1 test, 2 outils ignorés).
- **Invités headless** : en plus des scénarios précédents, `tests/serveur_dedie.rs` reste à
  4 tests verts (22,85 s) ; `serveur_dedie_deux_invites_headless_et_deconnexion` utilise
  deux clients `Invite` **réseau réels** (TCP/UDP en boucle locale, sans `Renderer` ni
  fenêtre), reçoit les instantanés contenant les deux invités, déconnecte Alpha et vérifie
  que Beta reste servi ; code de sortie 0. Ce ne sont pas des clients graphiques ni deux
  machines distinctes.
- **Limites inchangées** : `wgpu`, `winit`, `cpal` restent compilés et liés dans
  `fanal-server` (0 initialisé à l'exécution) ; client graphique, Windows, UPnP réel et
  vrai réseau multi-machines non testés. Détail de la préparation `fanal-world` :
  [PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md).

## 22. Lot P3.1-D — extraction de `fanal-world`

- **Crate créée** : `crates/fanal-world` contient le monde voxel (`blocks`, `coque`, `gen`,
  `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world`) ; `fanal` la réexporte
  aux anciens chemins. Le serveur continue de consommer `Game`, `World`, `save` et
  `fanal-protocol` sans changement de code ; seul `src/game.rs` lit le cache des
  modifications par `Column::modifications()`.
- **Dépendances** : `fanal-world` ne dépend que de `fanal-protocol`, `bytemuck`, `flate2`,
  `glam`, `rustc-hash` et `std` ; ni `wgpu`, ni `winit`, ni `cpal`, ni `fanal`. En
  revanche `fanal-server` reste une cible binaire du paquet `fanal`, qui dépend toujours de
  `wgpu`, `winit` et `cpal` : elles sont compilées et liées, mais non initialisées
  (compteurs à 0 dans le bilan). Leur retrait demande `fanal-core` puis `fanal-render`.
- **Validation** : `cargo fmt`, `check`, `clippy` (std et `robot`) code 0 ;
  `cargo test --workspace --locked` code 0 avec **187 tests actifs, 0 échec, 5 ignorés**.
  `tests/serveur_dedie.rs` reste à 4 tests verts (vrai binaire `fanal-server` sans
  `DISPLAY`, vrais clients `Invite` réseau headless en boucle locale, deux invités
  simultanés, instantanés, déconnexion, code 0). `tests/protocole.rs` 6, `fanal-protocol`
  53 : protocole v2 et formats réseau inchangés.
- **Sauvegardes** : références P3.1-C3 et P3.1-C4 relues et resauvegardées sur copie, code 0,
  empreintes SHA-256 identiques, originaux intacts ; nouvelles références identiques octet
  pour octet. Le format des régions (zlib, 16×16 colonnes, écriture atomique, quarantaine
  `.corrompu`) et le comportement d'erreur du serveur (`prendre_erreurs`, code 1) ne
  changent pas.
- **Serveur headless après le lot** : 3 créations et 3 rechargements (graine `p31c3`,
  rayon 4, 10 s, 0 invité) codes 0 ; médianes création chargement 284 ms, démarrage 291 ms,
  120,0 TPS, sauvegarde 8,4 ms, RSS 66,8 Mio, CPU 2,40 s ; rechargement 279 ms, 280 ms,
  120,0 TPS, sauvegarde 18,4 ms (un run à 128,7 ms), RSS 67,3 Mio, CPU 2,33 s. Avant :
  création 307/318 ms, 120,0 TPS, 10,1 ms, 67,8 Mio, 2,59 s ; rechargement 490/492 ms,
  119,6 TPS, 6,4 ms, 67,9 Mio, 3,41 s. VM bruitée : aucun gain ni régression revendiqué.
- **Limites inchangées** : client graphique, GPU, Windows, UPnP réel, vrai réseau
  multi-machines et GitHub Actions réelle non testés. Détail :
  [EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md).
