# Rapport pour ChatGPT — Le multijoueur de FANAL

Ce document explique comment fonctionne le multijoueur de FANAL, version 1.6.0. Il est écrit pour être collé dans ChatGPT comme contexte. Il ne demande rien et ne propose pas de plan : il décrit le code tel qu'il est. Les termes techniques sont expliqués au premier emploi, et un glossaire se trouve à la fin.

## Résumé en neuf lignes

- FANAL se joue à **2 à 4 joueurs** dans le même monde, sur le **réseau local** ou **par Internet**.
- Il n'y a **ni compte, ni serveur central, ni serveur relais**. Un joueur héberge la partie sur son ordinateur ; les autres se connectent directement à lui.
- L'**hôte fait autorité** : il garde le monde, le temps, les créatures, les blocs et la sauvegarde. Les invités envoient seulement leurs entrées (déplacements, regard, clics) et affichent ce que l'hôte envoie.
- Deux canaux partagent le port **7777** : **TCP** pour les messages fiables (arrivée, monde initial, blocs), **UDP** pour les messages rapides (entrées et instantanés d'état).
- Si l'UDP ne passe pas chez un invité, tout bascule automatiquement par **TCP**, sur la même connexion.
- Pour Internet, l'hôte ouvre le port sur sa box avec **UPnP** quand c'est possible, et lit son adresse IP publique. Un invité derrière sa propre box est joint grâce à l'adresse d'où part son premier paquet UDP.
- Le réseau est écrit **sans bibliothèque externe** : `std::net` et `serde_json` suffisent. UPnP et la lecture de l'IP publique sont écrits à la main.
- Il n'y a **pas de chiffrement**, **pas de chat**, **pas de serveur relais public**, et seul l'hôte sauvegarde.
- Un **serveur dédié expérimental** (`fanal-server`, lot P3) peut ouvrir un monde et héberger sans fenêtre, sans rendu ni audio ; il utilise le même protocole 2 et les mêmes sauvegardes. Les caisses graphiques restent compilées (non initialisées) tant que les crates séparées ne sont pas créées.

## 1. Où vit le code

| Fichier | Rôle |
|---|---|
| `src/reseau.rs` | Tout le réseau : constantes, types de messages, serveur de l'hôte, client de l'invité, découverte des hôtes, validation des entrées, tests unitaires. Environ 2 500 lignes. |
| `src/stats.rs` | Compteurs de performance (lot P2) : `StatsReseau` (octets TCP/UDP, messages, instantanés acceptés/obsolètes/doublons, tailles, durées de sérialisation et désérialisation, replis TCP, joueurs connectés) et `StatsSim` (durée des ticks, TPS effectif, pas, instantanés construits, sauvegardes, entités, joueurs, colonnes, blocs modifiés). |
| `src/bench.rs` | Bancs de performance P2, sans GPU ni fenêtre (`fanal --bench`, fonctionnalité `robot`). Détail et résultats dans `docs/PERFORMANCES-MULTIJOUEUR.md`. |
| `src/upnp.rs` | Ouverture et fermeture du port sur la box (UPnP), lecture de l'adresse IP publique. Environ 380 lignes. |
| `src/app.rs` | Écrans « Multijoueur », « Héberger » et « Rejoindre », démarrage et arrêt des sessions, comparaison de l'état local de l'invité ; depuis P3, la branche hôte (événements, entrées, blocs, néfs, instantanés) délègue à `SessionHote`. |
| `src/session.rs` | `SessionHote` (lot P3) : orchestration de l'hôte partagée par `App` et `fanal-server` (démarrage, événements réseau, entrées, journal de blocs, néfs, instantanés, sauvegarde, arrêt). |
| `src/serveur.rs`, `src/bin/fanal_server.rs` | Serveur dédié expérimental (lot P3) : options, monde sans maillage, boucle monotone 120 Hz, signaux, bilan. Voir `docs/SERVEUR-DEDIE.md`. |
| `src/lib.rs`, `src/lancement.rs` | Bibliothèque commune (lot P3) : expose les modules existants sans les déplacer ; la boucle winit quitte `main.rs` pour `lancement.rs` et `src/main.rs` se limite à `fanal::lancer()`. |
| `src/game.rs` | Simulation : `update_hote`, `pas_distant`, `update_invite`, `appliquer_etat`, `appliquer_etat_local`, `recevoir_bloc`, `etat_reseau`, `blocs_modifies`, et le viseur PVP `joueur_vise`. |
| `src/joueur.rs` | État d'un joueur et liste des joueurs : `assurer_joueur`, `accueillir_joueur_reseau`, `sauvegarder_profil_joueur`, `sauvegarder_profils_reseau`, `retirer_joueur_reseau`, `actif`. |
| `src/profil_joueur.rs` | Profils persistants des joueurs réseau (lot F3) : identité UUID dérivée du nom, lecture/écriture atomique de `joueurs/<uuid>.json` avec `.bak`, assainissement. |
| `src/survie.rs` | `blesser_joueur` (dégâts PVP) et `renaitre_joueur` (renaissance d'un invité). |
| `src/input.rs` | `Input` : touches tenues et pressées, regard de la souris, clics, molette. C'est la source de `EntreeJoueur`. |
| `src/world.rs` | `World` : colonnes de blocs, génération, journal des modifications de blocs. |
| `src/tests.rs` | Scénarios du robot `coop` (20 vérifications) et `multi` (52 vérifications), dont un réseau local réel entre deux et trois robots. |
| `docs/ARCHITECTURE.md` | Section « Multijoueur » : le même fonctionnement, résumé en quatre pages. |

Tous les modules sont déclarés dans `src/lib.rs` depuis P3 (`src/main.rs` se limite à `fanal::lancer()`). `reseau` et `upnp` sont appelés uniquement par `SessionHote`, `App`, `Hote` et `Invite` : le reste du jeu ne touche jamais aux sockets.

## 2. Les trois rôles

L'énumération `RoleJeu` vaut :

- `Solo` : partie normale, sans réseau. Le jeu appelle `Game::update` comme avant. Le chemin solo est resté strictement identique.
- `Hote` : le joueur qui a cliqué sur « Créer un serveur ». C'est lui qui possède le monde. Sa machine écoute sur un port (7777 par défaut) et fait tourner la simulation pour tout le monde.
- `Invite` : un joueur qui s'est connecté à l'hôte. Sa machine ne simule pas le monde. Elle envoie ses entrées et applique ce que l'hôte envoie.

Les joueurs sont numérotés de 0 à 3. Le numéro 0 est toujours l'hôte. Les invités prennent les numéros libres de 1 à 3. `MAX_JOUEURS = 4` compte l'hôte et les trois invités.

Un joueur absent est marqué `absent = true` dans `Game.absents`. Son numéro reste réservé tant que la partie dure : un nouvel invité prend le premier numéro libre. `Game.actif(i)` dit si un joueur est présent.

## 3. Le parcours du joueur

Depuis le menu titre :

1. **Multijoueur** ouvre `Screen::Multiplayer`. Deux boutons : « Créer un serveur » et « Rejoindre ». Le texte rappelle « Locale ou Internet. 2 à 4 joueurs. ».
2. **Créer un serveur** ouvre `Screen::Heberger` :
   - on choisit « nouveau monde » ou un monde sauvegardé (boutons Précédent / Suivant) ;
   - une case **PVP** s'active ou se désactive (activée par défaut) ; ce choix est copié dans `Meta.pvp` au démarrage réel du serveur ;
   - le port 7777 est rappelé à l'écran ;
   - le bouton « Créer un serveur » lance le chargement du monde (`Chargement::monde`, genres `Creation` ou `Ouverture`), puis, dès que le monde est prêt, `App::heberger(g, port)` démarre le serveur.
3. **Rejoindre** ouvre `Screen::Rejoindre` :
   - un champ reçoit l'adresse de l'hôte (40 caractères au plus). Valeur par défaut : `127.0.0.1:7777` ;
   - `Entrée` ou le bouton « Rejoindre » appelle `App::tenter_rejoindre()` ;
   - le bouton « Chercher » appelle `chercher_hotes(7777)`, remplit le champ avec la première adresse trouvée, et affiche « Aucun hôte trouvé sur le réseau local. » s'il n'y a rien ;
   - un message (`App.multi_msg`) affiche l'état ou l'erreur.

En jeu :

- L'hôte voit un toast « Serveur local : 192.168.1.20:7777 » au démarrage. Quand UPnP ou la lecture de l'IP publique a répondu, un second toast reste 12 secondes : « Ouvert sur Internet : 82.64.1.20:7777 (UPnP). » ou « IP publique : 82.64.1.20:7777 — ouvrez le port 7777 TCP et UDP sur la box (UPnP indisponible). ».
- La pause de l'hôte affiche « Serveur : adresse » sous les boutons. L'adresse est l'adresse publique si elle est connue, sinon l'adresse locale.
- La pause de l'invité propose « Quitter la partie » au lieu de « Sauvegarder et quitter ». Échap ferme la session.
- Un invité qui rejoint pendant que l'hôte est en jeu passe par le même écran de chargement (`Chargement::monde(But::Ouverture, nom du monde)`).
- Si l'hôte ferme, chaque invité reçoit `Ferme { raison: « L'hôte a fermé la partie. » }` et revient au menu titre avec le message.
- Si la partie est complète, l'hôte répond `Ferme { raison: « Partie complète (4 joueurs au maximum). » }`.

## 4. Le démarrage d'une partie, étape par étape

### Côté hôte

`Hote::demarrer_nomme(port, nom)` dans `src/reseau.rs` :

1. `lier(port)` ouvre un `TcpListener` et un `UdpSocket` sur `0.0.0.0` et sur **le même port**. Avec le port 0 (essais), le code essaie jusqu'à 32 ports éphémères pour trouver un port libre en TCP et en UDP.
2. Les deux sockets passent en mode non bloquant.
3. Deux canaux sont créés : `CmdHote` (fil principal vers serveur) et `EvtHote` (serveur vers fil principal).
4. Un fil nommé `fanal-hote` exécute `serveur(...)`.
5. L'adresse locale affichée est `ip_locale()` + « : » + port. `ip_locale()` ouvre un socket UDP, le « connecte » à `8.8.8.8:80` sans rien envoyer, et lit l'adresse de l'interface choisie par le système. Cet appel ne produit aucun trafic. Sans route, il rend `127.0.0.1`.
6. Si le port n'est pas 0, un second fil `fanal-upnp` appelle `upnp::ouvrir(port)` et renvoie son résultat par le canal `Hote.upnp`. Le jeu n'attend jamais ce résultat pour commencer.

`App::heberger(g, port)` :

1. Démarre `Hote` avec le nom du monde (32 caractères au plus).
2. Passe `g.role = RoleJeu::Hote`, copie `App.pvp_hote` dans `Meta.pvp`.
3. Prépare `g.noms[0] = "Joueur 1"`, `g.absents`, `g.entrees_distantes`.
4. Active le journal des blocs : `g.world.journaliser = true` et vide `g.world.journal`.
5. Replace la partie sur l'écran `Play`.

Le serveur répond aussi aux recherches d'hôte en UDP (voir la section 8).

### Côté invité

`Invite::connecter(adresse, nom)` :

1. `normaliser_adresse` transforme le texte saisi en adresse complète. Sont acceptés : `192.168.1.20`, `192.168.1.20:7777`, `82.64.1.20:7777`, un nom de domaine, `localhost`, `127.0.0.1:port`. Sans port, le port 7777 est ajouté. Une adresse vide ou invalide donne un message clair.
2. Un socket UDP local est ouvert sur `0.0.0.0:0`. Le système choisit un port libre ; c'est le port UDP annoncé à l'hôte.
3. Un `TcpStream` se connecte à l'hôte avec un délai de 3 secondes. En cas d'échec, le message est « Connexion à … impossible : … ».
4. L'invité envoie une première trame TCP `Bonjour { nom, udp: port_local, proto: VERSION_PROTOCOLE }`. Le nom est coupé à 20 caractères. `proto` vaut 2 (version du protocole, `src/reseau.rs`).
5. Un fil nommé `fanal-invite` exécute `client(...)`, qui lit le TCP et l'UDP et écrit les messages fiables.

### L'accueil

Quand le serveur reçoit `Bonjour` :

1. Il vérifie que `udp` n'est pas 0. Un `Bonjour` illisible, ou avec `udp == 0`, ferme la connexion sans message.
2. Il vérifie la version du protocole : si `proto` diffère de `VERSION_PROTOCOLE` (un champ absent vaut 0, cas des clients v1.6), il envoie `Ferme` avec la raison « Version du protocole incompatible (serveur 2, client X). Mettez FANAL à jour des deux côtés. » et ferme la connexion. Aucune place n'est attribuée et aucune `Connexion` n'est annoncée.
3. Il cherche un numéro libre entre 1 et 3. S'il n'y en a pas, il envoie `Ferme` « Partie complète ».
4. Il nettoie le nom : il retire les caractères de contrôle et garde 20 caractères. Un nom vide devient « Joueur N ».
5. Il envoie `EvtHote::Connexion { id, nom }` au fil principal.
6. Il retient pour ce client l'adresse IP de la connexion TCP avec le **port UDP 0** (voir la section 9).

Dans `App::reseau_evenements`, sur `EvtHote::Connexion` :

1. `g.assurer_joueur(id)` crée la fiche du joueur si besoin et le marque présent. Le nouveau joueur apparaît sur l'axe X à 1,4 × son numéro du point de départ de l'hôte.
2. Le nom est enregistré dans `g.noms[id]`.
3. L'hôte construit `MessageHote::Bienvenue { id, meta, modifs, temps, proto }` :
   - `meta` est une copie complète de `Meta` (nom, graine, mode créatif, heure, options, piliers de progression, etc.), avec `fresh = false` ;
   - `modifs` vient de `Game::blocs_modifies()` : pour chaque colonne modifiée et entièrement prête (`Stage::Lit`), l'hôte compare ses blocs à la génération de base (`world.gen.column`) et envoie chaque bloc différent sous forme `BlocReseau { x, y, z, s }` ;
   - `temps` est l'heure de l'hôte ;
   - `proto` est `VERSION_PROTOCOLE` (2). Chez l'invité, une `Bienvenue` dont `proto` diffère (ou vaut 0 pour un hôte antérieur) n'est pas appliquée : `client(...)` émet `EvtInvite::Ferme` avec le même message d'incompatibilité et s'arrête.
4. L'hôte envoie aussi `MessageHote::Nefs { nefs }` : la géométrie complète des néfs (blocs, coffres, fourneaux).
5. Il ajoute `(id, nom)` à `Hote.joueurs` et affiche le toast « X rejoint la partie. ».

Côté invité, sur `EvtInvite::Bienvenue`, `App::demarrer_invite` :

1. Ouvre `Game::open(None, meta, rayon)` : pas de dossier de sauvegarde.
2. Passe `g.role = RoleJeu::Invite`, `g.local = id`, crée les joueurs jusqu'à `id` et les marque présents.
3. Fixe `g.time = temps`.
4. Applique chaque bloc de `modifs` avec `recevoir_bloc`.
5. Passe par l'écran de chargement, puis en jeu.

Pendant ce temps, `Game::update_invite` charge les colonnes du monde autour de la position de l'invité. La génération est déterministe à partir de la graine contenue dans `Meta` : l'invité fabrique donc le même terrain que l'hôte, sans recevoir les blocs non modifiés.

## 5. Le protocole

### Deux canaux, un seul port

- **TCP** (fiable, ordonné) : arrivée d'un invité, accueil, blocs modifiés, géométrie des néfs, fermeture. C'est aussi le canal de secours quand l'UDP ne passe pas.
- **UDP** (rapide, sans garantie) : entrées des invités (une par image envoyée) et instantanés de l'hôte (environ toutes les 33 ms).

Tout passe par le même numéro de port, en TCP et en UDP. C'est ce qui rend la redirection sur la box simple : un seul port à ouvrir, dans les deux protocoles.

### Format des trames TCP

Une trame est : `[4 octets : longueur en petit-boutiste][JSON UTF-8 de cette longueur]`.

- La longueur maximale est `TAILLE_MAX = 16 * 1024 * 1024` octets (16 Mio). Au-delà, `trame` refuse et `extraire_trame` renvoie « trame trop grande ».
- Le JSON vient de `serde_json`. Les messages `MessageHote` et `MessageInvite` sont des énumérations étiquetées par le champ `"t"`.
- Les messages UDP sont du JSON brut, un message par datagramme.

### Les messages

| Sens | Canal | Message | Contenu |
|---|---|---|---|
| Invité → hôte | TCP, première trame | `Bonjour` | `nom`, `udp` (port UDP local), `proto` (version du protocole ; absent = 0). |
| Hôte → invité | TCP | `MessageHote::Bienvenue` | `id`, `meta`, `modifs` (blocs modifiés), `temps`, `proto` (version du protocole ; absent = 0). |
| Hôte → invité | TCP | `MessageHote::Bloc(BlocReseau)` | Un bloc modifié : `x`, `y`, `z`, `s` (bloc sur 16 bits). |
| Hôte → invité | TCP | `MessageHote::Blocs { blocs }` | Plusieurs blocs modifiés, envoyés en un lot. |
| Hôte → invité | TCP | `MessageHote::Nefs { nefs }` | Géométrie complète des néfs (`NefS`). Envoyée à l'accueil, puis à chaque changement de géométrie. |
| Hôte → invité | TCP | `MessageHote::Ferme { raison }` | Fin de session, avec le texte à afficher. |
| Hôte → invité | TCP | `MessageHote::Etat(Box<EtatReseau>)` | Repli : instantané complet quand l'UDP ne convient pas. |
| Invité → hôte | TCP | `MessageInvite::EtatLocal(EtatLocalInvite)` | `seq`, `inv` (36 piles), `equipped` (2 piles), `open` (panneau ouvert), `conteneur` éventuel. |
| Invité → hôte | TCP | `MessageInvite::Entree(EntreeUdp)` | Repli : entrée quand l'UDP de l'hôte ne répond plus. |
| Invité → hôte | UDP | `EntreeUdp { id, seq, entree }` | Entrée du joueur pour ce pas. |
| Hôte → invité | UDP | `EtatReseau` | Instantané complet de l'état du monde. |

Un avertissement sur la taille : un datagramme UDP ne peut pas dépasser 65 507 octets. L'hôte n'envoie un instantané par UDP que si son JSON fait **60 000 octets ou moins**. Au-delà, il passe par TCP sous forme de `MessageHote::Etat`.

### `EntreeJoueur` : ce qu'un invité envoie

`EntreeJoueur` vit dans `crates/fanal-protocol/src/entrees.rs` depuis P3.1-C2 (réexportée par `src/reseau.rs`). Elle est construite depuis l'entrée neutre `EntreeSimulation` par la fonction libre `entree_depuis_commandes` de `src/reseau.rs` (ex-`EntreeJoueur::depuis_commandes`, lot P3.1-A ; le client convertit `Input` en `EntreeSimulation` par `Input::commandes()`) :

- `avant` : +1 (W) ou −1 (S) ; `cote` : +1 (D) ou −1 (A) ;
- `saut` (Espace tenu), `saut_presse` (Espace vient d'être pressé) ;
- `accroupi` (Maj gauche tenu), `courir` (Ctrl gauche tenu) ;
- `gauche`, `droite` (boutons de souris tenus), `gauche_pressee`, `droite_pressee`, `milieu_presse` ;
- `molette` : mouvement de la molette pendant l'image ;
- `regard` : `[dx, dy]`, mouvement brut de la souris ;
- `case` : 0 à 8 si une touche de 1 à 9 vient d'être pressée, sinon −1 ;
- `lacher` (G), `allumer` (L), `annuler` (U), `forme` (R), `vol` (F) ;
- `renaitre` : vrai quand l'invité mort demande à revenir.

Deux notions importantes :

- **État tenu** : `effacer_impulsions()` remet à zéro les impulsions (clics, touches qui viennent d'être pressées, molette, regard, case, `renaitre`) et garde l'état tenu (touches maintenues, boutons maintenus, accroupi, course). `tenue()` rend cette copie.
- **Fusion** : plusieurs entrées peuvent arriver avant que l'hôte ne fasse un pas fixe. `fusionner()` garde l'état tenu, les directions et la case de la plus récente, additionne le regard et la molette (bornés à ±4000 et ±10), et garde les impulsions des deux entrées (OU logique).

`entree_vers_commandes(&e)` (`src/reseau.rs`, ex-`EntreeJoueur::vers_commandes`) reconstruit une `EntreeSimulation` à partir d'une `EntreeJoueur` (mêmes règles : `saut_presse` gardé seulement si `saut` est tenu, `case` bornée à 0..=8 ; les actions absentes du protocole restent fausses). C'est ainsi que l'hôte rejoue l'entrée d'un invité avec le même code que le joueur local. `effacer_impulsions`, `tenue` et `fusionner` restent des méthodes d'`EntreeJoueur` dans `fanal-protocol`.

### `EtatReseau` : ce que l'hôte envoie

`Game::etat_reseau()` construit un instantané complet (`tick`, `temps`) :

- **`joueurs`** : pour chaque joueur actif, un `EtatJoueur` :
  `id`, `pos`, `prev` (position au pas précédent, pour l'interpolation), `yaw`, `pitch`, `sel` (case choisie de 0 à 8), `hp`, `food`, `air`, `lit` (fanal allumé), `inv` (sac), `equipped` (manteau et fanal), `swing` (geste de la main), `sneak`, `tenue` (objet tenu), `open` (panneau ouvert : sac, établi, coffre, fourneau, phare, carnet, troc), `seq_invite` (acquittement de l'état local de l'invité), `bord` (barque occupée), `mort` (raison de la mort, vide si vivant).
- **`phares`** : liste des phares allumés.
- **`mobs`** : créatures à moins de 90 blocs d'un joueur actif, triées par distance, **64 au plus**. Chaque `MobReseau` porte l'espèce `k`, la variante `var`, la position, l'orientation, la vie, l'apprivoisement, l'état, l'animation, les dégâts, la taille, l'humidité, le sol, la maison.
- **`nefs`** : position, position précédente et orientation de chaque néf.
- **`conteneurs`** : pour chaque coffre ou fourneau ouvert par un joueur actif, le contenu complet (`pos`, `coffre` ou `fourneau`).
- **`chantiers`**, **`habites`**, **`troc`**, **`goals`**, **`flags`** : progression des hameaux, chantiers et objectifs.
- **`optiques`**, **`aubes`** : lentilles, veilleuses et appareils d'aube.
- **`drops`** : objets au sol à moins de 48 blocs d'un joueur actif, **96 au plus**.
- **`barques`** : position, orientation, vitesse, rameurs, amplitude, flottaison, houle.
- **`levi`** et **`levi_vies`** : le Léviathan (tête, vitesse, chemin du corps, phase, mâchoire, éclairs, segments disparus, orientation, âge) et ses vies restantes.
- **`dards`** : projectiles en vol.
- **`celestes`** : lanternes célestes (départ, heure du lâcher, hauteur).
- **`cadres`** : cadres photo posés (position, nom du fichier).
- **`equerres`**, **`braises`** : équerres et braises.
- **`lieux`** : lieux découverts (carnet).
- **`sons`** : bruitages de la dernière image de l'hôte (effet, position éventuelle, volume).

Depuis P3.1-C3, le détail des types est dans `crates/fanal-protocol/src/` : `Stack` et `Furnace` (`objets.rs`), `Snd` et `Sfx` (`sons.rs`), `NefS` et entités réseau (`entites.rs`), `ConteneurReseau` (`conteneurs.rs`), `EtatReseau`, `EtatJoueur`, `DropReseau`, `EtatLocalInvite` (`etats.rs`), `MessageInvite` (`messages.rs`). `src/reseau.rs` les réexporte ; `src/items.rs`, `src/survie.rs`, `src/blocks.rs` et `src/nef.rs` réexportent leurs types. `MessageHote`, `Bonjour`, `RoleJeu`, `Meta` et les validations restent dans `fanal`.

### `EtatLocalInvite` : les changements propres à l'invité

Un invité peut manipuler son sac, déplacer des objets dans un coffre ou un fourneau ouvert et fermer un panneau. Ces gestes se font localement dans l'interface. L'invité compare alors son état local à la dernière référence (`App.reference_invite`) et, s'il a changé, envoie `MessageInvite::EtatLocal` en TCP avec un numéro `seq` croissant.

L'hôte applique ce message avec `Game::appliquer_etat_local(id, etat)` (voir la section 7) et renvoie dans chaque instantané le numéro acquitté (`seq_invite` de ce joueur). L'invité garde son état optimiste tant que l'acquittement est inférieur à son numéro envoyé (`ack_local >= seq_invite_local`). Il ne renvoie jamais à l'hôte les changements qui viennent de l'hôte : la comparaison avec `reference_invite` l'en empêche.

## 6. La boucle de jeu

À chaque image, `App::tick` commence par `self.reseau_evenements()`. Cette lecture ne bloque jamais : elle vide les canaux d'événements avec `try_recv`. Elle a lieu avant le retour spécial de l'écran de chargement, donc elle fonctionne aussi pendant `Screen::Loading`. Depuis P3, la branche hôte délègue à `SessionHote::evenements(g)` (`src/session.rs`), partagée avec `fanal-server`.

### Hôte : `Game::update_hote`

`SessionHote::tick(g, inp_jeu, dt_jeu, dt, sens)` (appelé par `App::tick`, et par `fanal-server` avec `inp = None` et `dt_sim = dt_reseau = DT`) appelle `g.update_hote(inp, dt_sim, sens, &entrees)`.

1. Les entrées reçues des invités sont rangées dans `Game.entrees_distantes[i]`. Si une entrée contient `renaitre`, l'hôte appelle `renaitre_joueur(i)` (seulement si le joueur est mort, actif et différent de l'hôte). Sinon, l'entrée est fusionnée avec l'entrée en attente.
2. Le temps écoulé est ajouté à `acc_hote` (borné à 0,1 s). La boucle exécute des **pas fixes** `DT = 1/120 s` tant que `acc_hote >= DT`, avec **12 pas au plus** par image. Si la limite de 12 est atteinte, `acc_hote` est remis à 0.
3. À chaque pas :
   - l'hôte et les systèmes du monde avancent avec `self.update` : l'entrée complète au premier pas, puis `EntreeSimulation::tenue` (sans impulsions) aux pas suivants ;
   - chaque invité actif avance avec `self.pas_distant(i, &inp_i, DT, sens)`.
4. `pas_distant` bascule temporairement `self.local = i`, applique le regard, le choix de case, la molette, l'utilisation de la barque, l'annulation, l'accord, la forme, le fanal, le lâcher d'objet, le vol, puis appelle `Player::step` sur le joueur `i` et exécute `survive`, le rayon de visée (`raycast`), `act`, `truelle_step`, `optique_step` et `chant_step`. Ensuite, il remet `self.local` à sa valeur d'origine. **Un invité joue donc exactement avec le code du joueur local**, sur son propre `Joueur`.
5. Les impulsions d'un invité (clic, touche qui vient d'être pressée) ne servent qu'au premier pas. `effacer_impulsions()` les efface ensuite de l'entrée stockée.
6. `alpha = acc_hote / DT`, borné entre 0 et 1, sert à interpoler l'affichage entre deux pas.

Pourquoi un pas fixe ? Parce qu'une physique à pas variable donnerait des sauts et des collisions différents selon la fréquence d'image (60 Hz, 144 Hz…). Le pas fixe rend les déplacements reproductibles. C'est aussi ce qui permet aux tests du robot de vérifier une distance parcourue au centième près.

### Hôte : envoi des changements

Après `update_hote`, `SessionHote::tick` (appelé par `App::tick` ou par `fanal-server`) :

1. **Blocs** : vide `g.world.journal` (rempli par `World::set` à chaque pose ou casse de bloc) et l'envoie à tous en TCP : `Bloc` s'il n'y en a qu'un, `Blocs` sinon. L'hôte reçoit donc aussi dans le journal les blocs posés ou cassés par un invité, car le geste de l'invité a été simulé par l'hôte.
2. **Néfs** : calcule la signature de la géométrie des néfs (sans la position, qui passe déjà dans l'instantané). Si elle a changé depuis le dernier envoi, il envoie `Nefs` à tous en TCP.
3. **Instantané** : toutes les 0,033 s (`net_t`), il appelle `g.etat_reseau()` et `h.envoyer_etat(&etat)`. Le fil serveur envoie le JSON :
   - par UDP à l'adresse apprise de chaque invité, si elle est connue (port non nul), si le client n'est pas en repli TCP et si le JSON fait 60 000 octets ou moins ;
   - sinon par TCP (`MessageHote::Etat`), sur la connexion de l'invité.

### Invité : `Game::update_invite`

`App::tick` appelle `g.update_invite(dt_jeu)` :

- il avance `clock` et fixe `alpha = 1.0` (la position vient des instantanés, sans interpolation locale) ;
- il applique les blocs en attente (`appliquer_blocs_attente`) ;
- il charge les colonnes du monde autour de sa position (`world.stream`) et vide les modifications de blocs locales (`world.flush_edits`) ;
- il met à jour `ready` quand le rayon de chargement est prêt ;
- il avance la météo, l'optique des appareils reçus et le chant des carillons reçus (`optique_invite_step`, `chant_step`).

Il ne simule ni le temps, ni les créatures, ni les joueurs, ni les objets au sol.

Ensuite, `App::tick` construit l'entrée de l'invité :

- `crate::reseau::entree_depuis_commandes(&inp.commandes())` si le jeu est actif (écran `Play`, aucun panneau ouvert, pas de mode photo, pas de pause) ;
- sinon une entrée vide ;
- `renaitre` vaut vrai si l'écran de mort a été validé (`renaissance_invite > 0`) et que la vie est à 0.

Il l'envoie par `Invite::envoyer_entree(id, &e)` : toujours en UDP, et aussi en TCP (`MessageInvite::Entree`) avec le même numéro de séquence quand les instantanés UDP de l'hôte ne sont plus reçus depuis plus de 0,8 s (`udp_actif()`).

Enfin, en fin d'image et sur l'écran `Play`, `App::synchroniser_invite()` envoie `EtatLocal` si l'état local a changé (section 5).

### Réception des événements

`App::reseau_evenements` traite, sans bloquer :

- côté hôte : le résultat UPnP (`Hote.upnp`), puis `EvtHote::Connexion`, `EvtHote::Entree`, `EvtHote::Message`, `EvtHote::Deconnexion` ;
  - `Entree` : l'entrée est fusionnée dans `App.entrees_reseau` si cet invité a déjà une entrée en attente, sinon ajoutée ;
  - `Message::EtatLocal` : `g.appliquer_etat_local(id, &etat)` ;
  - `Deconnexion` : `g.retirer_joueur_reseau(id)` marque le joueur absent et libère son entrée ; toast « X a quitté la partie. » ;
  - les entrées de repli TCP arrivent par `EvtHote::Entree`, pas par `EvtHote::Message` (`MessageInvite::Entree` y est ignoré).
- côté invité : `EvtInvite::Bienvenue` (`demarrer_invite`), `Bloc` / `Blocs` (`recevoir_bloc`), `Nefs` (`appliquer_nefs`), `Etat` (`appliquer_etat`), `Ferme` (fermeture de la session et retour au menu).
  - dans `client(...)`, un `EtatReseau` n'est remonté que si son `tick` est strictement plus récent que le dernier accepté (`instantane_plus_recent`), qu'il arrive par UDP ou par TCP. Un doublon (même tick reçu deux fois) ou un instantané en retard est ignoré.
  - après `appliquer_etat`, l'invité met à jour `reference_invite` seulement s'il n'a pas de changement local en attente d'envoi.

## 7. Qui décide quoi

### L'autorité de l'hôte

Tout ce qui est vrai dans la partie vient de l'hôte : position, orientation, santé, faim, souffle, inventaire, pose et casse de blocs, fabrication, cuisson, ramassage d'objets, créatures, Léviathan, barques, néfs, dégâts, morts. L'invité n'écrit jamais la vérité : il demande par ses entrées, et l'hôte renvoie le résultat.

Quand un invité tient W, c'est l'hôte qui déplace son `Joueur` avec `Player::step`. L'invité voit ensuite la nouvelle position dans l'instantané. Quand un invité clique pour poser une planche, c'est l'hôte qui calcule le rayon de visée, retire la planche de l'inventaire du joueur `i` et appelle `World::set`. Le bloc part ensuite à tous par le journal.

### Les blocs

- Chez l'hôte, `World.journaliser` est vrai. Chaque `World::set` empile `(x, y, z, s)` dans `World.journal`. `App::tick` vide ce journal et l'envoie à tous les invités en TCP.
- À l'accueil, `Bienvenue.modifs` contient tous les blocs modifiés des colonnes modifiées et prêtes de l'hôte (`Game::blocs_modifies`).
- Chez l'invité, `Game::recevoir_bloc(b)` :
  - si la colonne du bloc est prête (`Stage::Lit`), il appelle `world.set(x, y, z, s)` ;
  - sinon, il place le bloc dans `blocs_attente` (au plus 200 000). `appliquer_blocs_attente`, appelé à chaque image par `update_invite`, réessaie.
- L'invité charge autour de sa propre position. Un bloc modifié arrive donc toujours, mais il peut attendre sa colonne.

### Sac, équipement, panneaux et conteneurs

- Les gestes d'interface de l'invité (déplacer des objets dans son sac ou dans un conteneur ouvert) modifient son état local. `App::synchroniser_invite` l'envoie dans `EtatLocalInvite`, avec un numéro `seq`.
- L'hôte applique ce message seulement si `seq` est au moins égal au dernier numéro appliqué pour ce joueur (`seqs_invites[id]`) — un message plus ancien est ignoré, un message rejoué n'a pas d'effet supplémentaire.
- L'hôte vérifie tout avant d'appliquer (`Game::appliquer_etat_local`) :
  - le numéro de joueur est valide, le joueur est actif et différent de l'hôte (0) ;
  - le sac a au plus 36 piles, chaque pile est connue et bornée (`items::assainir_pile`) ; un sac incomplet est complété à 36 cases vides ;
  - l'équipement contient au plus deux piles : un manteau connu (de `MANTEAU_F` à `MANTEAU_R`) ou rien, un fanal (`FANAL` ou `GRAND_FANAL`) ou rien ;
  - le conteneur éventuel est assaini par `reseau::assainir_conteneur` (ex-`ConteneurReseau::assainir`, lot P3.1-C3) : un seul type (coffre **ou** fourneau), 27 cases au plus pour un coffre, piles connues et bornées, minuteries finies et bornées (`burn_max <= 1000`, `burn <= burn_max`, `cook <= COOK`) ;
  - le conteneur doit être **exactement** celui que l'hôte a ouvert pour ce joueur (`self.joueurs[id].open == open`), au même endroit et du bon type de bloc (coffre ou fourneau), le bloc doit exister dans le monde, le conteneur doit exister dans `chests` ou `furnaces`, et le joueur doit être à 8 blocs ou moins du centre du conteneur ;
  - pour un fourneau, les minuteurs de combustion et de cuisson restent ceux de l'hôte : l'invité ne peut pas accélérer une cuisson.
- Si une seule vérification échoue, tout le message est ignoré.
- En retour, l'hôte met `seq_invite` de ce joueur dans l'instantané. L'invité utilise `ack_local >= seq_invite_local` pour décider s'il accepte les champs de son propre joueur venant de l'hôte (`sel`, `inv`, `equipped`, `open`) et le contenu de son conteneur ouvert. Tant que l'acquittement n'est pas arrivé, il garde son état optimiste.
- L'hôte envoie aussi le contenu des conteneurs ouverts par n'importe quel joueur dans chaque instantané (`EtatReseau.conteneurs`), pour que tous les invités voient un coffre ouvert par l'hôte. Chez le destinataire, `appliquer_etat` remplace le contenu local du coffre ou du fourneau, minuteurs compris pour le fourneau ; ces valeurs viennent de l'hôte.

### Objets au sol

- L'hôte seul simule les objets au sol et décide qui les ramasse : `drops_pickup_distants` et `drops_pickup` travaillent pour chaque joueur actif.
- L'instantané envoie les 96 objets les plus proches à moins de 48 blocs (`DropReseau`).
- L'invité les affiche ; quand l'hôte les ramasse, le sac de l'invité change dans l'instantané suivant.

### Combat PVP

- `Meta.pvp` est réglé à la création du serveur (case de l'écran « Héberger »). L'hôte le copie dans le monde hébergé et le transmet dans `Bienvenue` (`meta`).
- À chaque pas, quand le joueur local a fait un clic gauche (`inp.lmb_p`) et que `Meta.pvp` est vrai, `Game::act` appelle `joueur_vise()` :
  - cherche un autre joueur actif, vivant, dans l'axe du regard, dans la portée d'un coup (au plus 3,8 blocs) et avant le bloc visé ;
  - la portée est la distance du bloc visé, plafonnée à 3,8 blocs.
- `Game::blesser_joueur(cible, dmg, de)` dans `src/survie.rs` refuse si `Meta.pvp` est faux. Sinon, il bascule `local` vers la cible, applique `hurt(dmg, Some(de), « Tué par un autre joueur. »)`, puis remet `local`. Si la cible meurt, un toast annonce « X a été tué par Y. » avec les noms de `Game.noms`. Les dégâts passent par le même `hurt` que les autres blessures : le mode créatif et la mort définitive sont respectés, et l'armure et le répit de 0,45 s s'appliquent.
- Un clic droit, un coup ou un objet tenu passent par les mêmes règles que contre les créatures (`items::attack`).

### Mort et renaissance d'un invité

- L'hôte est le seul à faire renaître. Chez l'invité mort, le bouton « Rallumer » de l'écran de mort met `App.renaissance_invite = 0.8`. Tant que ce compteur est positif et que la vie est à 0, chaque entrée porte `renaitre = true`. La demande est donc répétée pendant 0,8 s pour résister à une perte de paquet.
- Chez l'hôte, `update_hote` voit `renaitre` et appelle `renaitre_joueur(i)`. Celui-ci vérifie `i != 0`, `actif(i)` et `hp <= 0`, bascule `local` vers `i`, appelle `respawn()` (retour au point de départ `Meta.spawn`, 20 de santé, 20 de faim, 12 de souffle) et remet `local`.
- L'invité mort voit la raison de sa mort dans `EtatJoueur.mort` (par exemple « Tué par un autre joueur. »).

### La sauvegarde

- Seul l'hôte sauvegarde. `Game::save` s'arrête immédiatement si `role == RoleJeu::Invite`. L'invité n'a pas de dossier de monde (`Game::open(None, meta, …)`) et ne crée jamais de fichier de monde.
- L'hôte sauvegarde le joueur 0 dans `Meta` (`monde.json`, format solo actuel, 52 clés) et le monde dans ses régions (`FANALRG1`). Ces formats ne changent pas.
- Depuis le lot F3, chaque joueur réseau a son profil dans `joueurs/<uuid>.json` dans le dossier du monde : identité, nom, position, orientation, sac (36 cases), équipement, santé, faim, souffle, fanal allumé et compteur de morts. L'écriture est atomique et conserve l'ancienne version lisible dans `<uuid>.json.bak` ; un fichier principal illisible est repris depuis `.bak`. Un monde solo ne crée pas de dossier `joueurs/`.
- L'identité est un UUID déterministe dérivé du nom réseau nettoyé (`profil_joueur::identite_depuis_nom`), car le protocole V2 ne transporte que `nom` dans `Bonjour`. Un invité qui revient avec le même nom retrouve sa position, son sac, son équipement et ses jauges ; un autre nom dans le même slot repart neuf. Limites : deux homonymes partagent un profil, un changement de nom crée un nouveau profil, et il n'y a pas encore de jeton de reconnexion (F6).
- Le profil est écrit à la déconnexion (`SessionHote::evenements`, avant `retirer_joueur_reseau`) et par `Game::save` (sauvegarde manuelle, autosave, arrêt de l'hôte ou du serveur dédié) pour chaque joueur réseau actif. Un échec d'écriture de profil est journalisé, annoncé et met `derniere_sauvegarde_ok` à faux.
- Les sorties de partie (pause, mort définitive) n'écrivent rien pour l'invité. Détail du format et des tests : `docs/JOUEURS-PERSISTANTS-F3.md`.

### Les avatars

`nef.rs::joueurs_geo` dessine les avatars des autres joueurs avec le même rig que le joueur local (`avatar_geo`), en sautant le joueur local et les joueurs absents. Chez l'invité, `alpha = 1.0` : la position vient directement de l'instantané.

## 8. Réseau local : découverte et adresses

- **Découverte** : `chercher_hotes(port)` ouvre un socket UDP, active la diffusion, envoie le texte `FANAL_DECOUVERTE_V1` à `255.255.255.255:port` et à `127.0.0.1:port`, puis écoute 350 ms. Chaque réponse est lue comme `AnnonceHote { nom, port }` ; l'adresse rendue est `adresse source de la réponse : port annoncé`. Les doublons sont retirés.
- **Réponse du serveur** : dans le fil `fanal-hote`, quand un datagramme UDP reçu vaut exactement `FANAL_DECOUVERTE_V1`, le serveur répond avec `AnnonceHote { nom, port }` à l'expéditeur.
- **Adresse de l'hôte** : `ip_locale()` donne l'adresse de l'interface qui sort sur le réseau (méthode décrite en section 4). L'hôte l'affiche avec le port.
- **Normalisation** : `normaliser_adresse` accepte une IP avec ou sans port, un nom résolu par le système, et ajoute `:7777` si le port manque. Les messages d'erreur sont en français (« Adresse vide. Exemple : 192.168.1.20:7777. », « Adresse invalide : … »).

## 9. Internet : UPnP, IP publique, traversée des boxes et repli TCP

### UPnP (ouverture automatique du port)

`src/upnp.rs` écrit UPnP IGD à la main, avec `std::net` seulement. Tout se fait dans le fil `fanal-upnp` lancé par `Hote::demarrer_nomme` quand le port n'est pas 0.

1. **Découverte SSDP** : envoie un `M-SEARCH` UDP à `239.255.255.250:1900` pour trois cibles (`InternetGatewayDevice:1`, `InternetGatewayDevice:2`, `upnp:rootdevice`), deux fois chacune. Il écoute 1,2 s et recueille les en-têtes `LOCATION` sans doublon.
2. **Description** : pour chaque `LOCATION`, un `GET` HTTP simple lit le XML (délai de 2 s en lecture et en écriture). La réponse peut être découpée en morceaux (`Transfer-Encoding: chunked`) : `dechunker` la reconstitue.
3. **Choix du service** : `controler_depuis_xml` cherche un service `WANIPConnection` ou `WANPPPConnection`, lit son `controlURL`, construit l'URL de contrôle avec l'hôte et le port de la description. `ip_vers` donne l'adresse locale de l'interface qui parle à la box.
4. **Ouverture** : `ajouter` appelle en SOAP `AddPortMapping` pour **TCP**, puis pour **UDP** :
   - port externe = port interne = port du jeu ;
   - client interne = adresse locale de l'ordinateur ;
   - description « FANAL » ;
   - bail permanent (0). Si la box refuse (erreur SOAP 725), le code redemande avec un bail de 604 800 s (une semaine).
5. **IP publique** : `GetExternalIPAddress` lit l'adresse dans la réponse SOAP. Si UPnP échoue, `ip_publique_http` essaie `http://api.ipify.org/` puis `http://ifconfig.me/ip`.
6. **Résultat** : `upnp::ouvrir(port)` rend `ResultatOuvrir { ip_publique: Option<String>, port_ouvert: bool }`. `port_ouvert` est vrai seulement si **TCP et UDP** sont ouverts tous les deux.
7. **Affichage** : le résultat arrive par le canal `Hote.upnp`. `App::reseau_evenements` garde `adresse_publique = « ip:port »` et affiche le toast de 12 s décrit dans la section 3.
8. **Fermeture** : quand `Hote` est détruit (`Drop`), un fil `fanal-upnp-fermer` appelle `upnp::fermer(port)`, qui envoie `DeletePortMapping` pour TCP et UDP. La fermeture du jeu n'attend pas ce fil.

### Traversée de la box de l'invité (NAT)

L'hôte n'a pas besoin de rediriger de port chez l'invité. Le mécanisme repose sur le NAT classique :

1. À la connexion TCP, l'hôte retient l'adresse IP de l'invité avec le **port UDP 0**. Tant que le port est 0, l'hôte envoie les instantanés de cet invité par TCP.
2. L'invité envoie son premier paquet UDP `EntreeUdp`. Sa box a traduit l'adresse source : l'hôte voit l'adresse publique de la box de l'invité et le port que la box a ouvert pour cette sortie.
3. Le serveur accepte ce paquet seulement si son IP source est égale à l'IP de la connexion TCP de ce joueur (`f.id == Some(m.id) && f.udp.ip() == src.ip()`). Ce premier paquet valide fixe l'adresse définitive : `f.udp = src`.
4. Les paquets suivants du même invité doivent venir **exactement** de cette adresse (même IP, même port). Tout autre paquet est ignoré.
5. L'hôte envoie les instantanés UDP à cette adresse apprise, pas au port annoncé dans `Bonjour`. La box de l'invité accepte la réponse de l'hôte vers l'adresse d'où son propre paquet est parti : c'est la règle normale du NAT pour le trafic sortant.

Si l'invité est sur le réseau local, le même mécanisme fonctionne sans box : l'adresse apprise est simplement son IP locale et son port UDP.

### Repli TCP

- Chez l'invité, `udp_actif()` est vrai si un instantané UDP est arrivé depuis moins de 800 ms. Dans le cas contraire, `envoyer_entree` envoie l'entrée **par UDP et aussi par TCP** (`MessageInvite::Entree`), avec le **même numéro de séquence**.
- Chez l'hôte, quand une entrée de repli TCP arrive pour ce joueur, il marque `f.tcp_etat = true` et traite l'entrée. Ensuite, `envoyer_etat` lui envoie les instantanés par TCP (`MessageHote::Etat`) au lieu de l'UDP.
- Dès qu'un paquet UDP valide arrive de cet invité, l'hôte remet `tcp_etat = false` et reprend l'UDP. Chez l'invité, `udp_actif()` redevient vrai et les entrées repartent en UDP seul.
- Une même entrée peut arriver deux fois (UDP puis TCP, ou l'inverse). Le numéro de séquence unique et `entree_plus_recente` (comparaison circulaire sur `dernier_seq`) garantissent qu'elle n'est appliquée qu'une fois. Sinon, un regard, un clic ou une renaissance seraient comptés deux fois.
- Le fil `fanal-invite` vide toutes les commandes en attente à chaque tour et ne bloque jamais. Le fil `fanal-hote` fait de même avec `CmdHote`.

### Ce qui manque pour Internet

- **Pas de serveur relais public.** Sans UPnP, l'hôte doit rediriger le port 7777 en TCP **et** en UDP vers son ordinateur sur sa box, et autoriser FANAL dans le pare-feu Windows.
- **CGNAT** (adresse publique partagée par plusieurs abonnés) : la redirection ne sert à rien. Il faut un réseau virtuel privé (Tailscale, ZeroTier) entre les joueurs ; il se comporte alors comme un réseau local.
- **Pas de chiffrement ni d'authentification** : quiconque connaît l'adresse et le port peut tenter de se connecter avec un nom. Toute la protection repose sur la validation des données par l'hôte.

## 10. Contrôles et sécurité

Le réseau n'est pas chiffré. En revanche, l'hôte n'applique jamais une donnée venue d'un invité sans contrôle.

| Contrôle | Où | Ce qui est vérifié |
|---|---|---|
| Taille des trames TCP | `trame`, `extraire_trame` | 16 Mio au plus ; une trame trop grande ferme la session. |
| Source UDP | `serveur` | L'entrée doit venir de l'IP TCP de l'invité, puis exactement de l'adresse apprise. Le numéro de joueur doit exister et être connecté. |
| Numéro de séquence | `entree_plus_recente` | Une entrée plus ancienne est ignorée ; la même entrée reçue deux fois n'est appliquée qu'une fois. |
| Valeurs d'entrée | `assainir_entree` | `avant` et `cote` bornés à ±1 ; `regard` à ±4000 et `molette` à ±10 ; valeurs non finies (NaN, infini) remises à 0. |
| État local | `appliquer_etat_local` | Numéro strictement plus récent (comparaison circulaire, doublon refusé) ; sac de 36 piles au plus (au-delà refusé), équipement, panneau, conteneur : type, taille, piles connues et bornées, manteau et fanal conformes, panneau coffre/fourneau adossé à un bloc réel et proche (≤ 8), conteneur ouvert par l'hôte pour ce joueur, bloc présent, conteneur existant, joueur à 8 blocs au plus ; minuteurs du fourneau gardés par l'hôte. |
| Conteneur | `reseau::assainir_conteneur` | Un seul type, coffre de 27 cases au plus, piles connues, minuteries finies et bornées. |
| Instantané côté invité | `appliquer_etat` | Listes bornées : 64 créatures, 96 objets, 32 barques, 64 dards, 64 sons, 16 joueurs (id ≥ 16 ignoré sans mutation partielle) ; temps fini ; `ack_local` circulaire ; joueurs : position/prev finies (sinon joueur ignoré), coordonnées bornées, angles et jauges finis/bornés, `tenue` connue, `bord` borné aux barques, sac via `assainir_pile` (36 cases), équipement manteau/fanal conforme ; conteneurs via `assainir_conteneur` ; néfs et sons à valeurs finies ; `levi_vies`, `celestes`, `cadres`, `equerres`, `braises` assainies/bornées. Les créatures invalides sont refusées (`Mob::depuis_reseau`). Listes restantes (`phares`, `chantiers`, `habites`, `troc`, `optiques`, `aubes`, `lieux`) encore non bornées côté client. |
| Blocs reçus | `recevoir_bloc` | Hauteur `0..H` et identifiant de bloc `≤ CADRE` (les identifiants réservés 97–255 sont refusés). |
| Accueil et fréquence | `serveur` | 8 connexions TCP en attente au plus (`MAX_CONNEXIONS_EN_ATTENTE`), 9e fermée ; `Bonjour` exigé sous 2 s (`DELAI_BONJOUR`) ; tampon d'accueil 64 Kio au plus ; 600 entrées/s/client au plus (`LimiteurEntrees`, fenêtre fixe d'une seconde, UDP et repli TCP confondus). |
| Source des instantanés | `client` | Un paquet UDP n'est accepté que s'il vient exactement de l'adresse de l'hôte (`src == cible`). |
| Nom | `serveur` | Caractères de contrôle retirés, 20 caractères au plus, nom vide remplacé par « Joueur N ». |
| Profils joueurs | `profil_joueur` | `joueurs/<uuid>.json` : UUID canonique validé (nom de fichier sûr, jamais de traversée), taille ≤ 256 Kio, version future ignorée et écriture refusée sans écrasement, identité du fichier = identité demandée, piles/équipement/angles/jauges/position assainis, `.bak` repris si le fichier principal est illisible ; écriture atomique puis `.bak`. |
| Accueil | `serveur` | `Bonjour` illisible ou `udp == 0` : connexion fermée. Version du protocole différente : `Ferme` avec raison claire, sans place attribuée. Partie complète : `Ferme`. |
| Ordre des instantanés | `client` | Seul un `tick` strictement plus récent que le dernier accepté est appliqué (UDP et TCP confondus). |

Les tests unitaires de `src/reseau.rs` couvrent ces points : `conteneur_assaini_ou_refuse` (adapté à `assainir_conteneur`), `entree_reseau_assainie`, `udp_hote_refuse_une_autre_source_ou_un_autre_numero`, `udp_hote_retient_l_adresse_reelle_derriere_une_box`, `tcp_repli_quand_l_udp_ne_passe_pas`, `limiteur_entrees_borne_la_frequence`, `connexions_en_attente_bornees_et_delai_bonjour`, `bonjour_trop_volumineux_ferme_la_session`, ainsi que, depuis les lots P1 et P2, la version du protocole (`version_protocole_incompatible_refusee`, `version_absente_comptee_comme_zero`, `bienvenue_sans_version_refusee`), le filtre des ticks (`instantane_plus_recent_garde_l_ordre`, `instantane_obsolete_ou_en_double_ignore`, `classer_instantane_distingue_doublon_et_obsolete`) et les compteurs (`statistiques_reseau_comptent_octets_instantanes_et_repli`). Le test de fusion vit dans `fanal-protocol` (`entrees::tests`, depuis P3.1-C2). Ceux de `src/game.rs` couvrent `etat_local_invite_est_valide_par_l_hote`, `etat_local_borne_taille_sequence_et_panneau`, `instantane_synchronise_tout_le_monde`, `instantane_borne_et_filtre_les_donnees_invalides`, `instantane_ack_local_circulaire`, `recevoir_bloc_refuse_coordonnees_ou_etat_inconnus`, `pvp_reglable_et_renaissance_des_invites` et `stats_sim_comptent_tick_etat_et_sauvegarde` ; `src/stats.rs` en ajoute 4. Depuis F3, `profil_joueur::tests` en ajoute 4 (`identite_stable_derivee_du_nom_et_uuid_valide`, `profil_aller_retour_atomique_et_bak`, `profil_corrompu_reprend_le_bak_et_assainit`, `profil_invalide_ou_identite_invalide_refuses`), `joueur::tests` 4 (`sauvegarde_solo_sans_joueurs_garde_52_cles`, `invite_sauvegarde_et_recharge_par_identite`, `profil_sauvegarde_a_la_deconnexion_et_mort_au_spawn`, `echec_ecriture_profil_marque_sauvegarde_en_echec`), `session::tests` 1 (`session_accueille_et_sauvegarde_le_profil_d_un_invite`) et `serveur_dedie` 1 (`serveur_dedie_sauvegarde_le_profil_d_un_invite`). Total actuel : 267 tests actifs dans le workspace (dont 107 tests unitaires dans `fanal`, 53 dans `fanal-protocol` et 5 dans `serveur_dedie`), 5 ignorés ; détail et limites dans `docs/AUDIT-RESEAU-F1.md` et `docs/JOUEURS-PERSISTANTS-F3.md`.

## 11. Limites connues

- **Pas de serveur relais public** : une box sans UPnP, un pare-feu strict ou du CGNAT demandent une redirection manuelle ou un réseau virtuel privé.
- **Pas de chat.**
- **Pas de liste de droits détaillée** : tous les invités peuvent ouvrir les coffres et utiliser les ateliers comme l'hôte.
- **Pas de chiffrement ni de mot de passe** : seule l'adresse sert de filtre.
- **Particules non synchronisées** : les bruitages le sont (`sons` dans l'instantané), pas les particules.
- **Créatures hostiles et Léviathan** : ils prennent pour cible le joueur de l'hôte. Les invités les voient et peuvent les frapper, mais les créatures ne les poursuivent pas encore.
- **Chargement autour de l'hôte seulement** : l'hôte ne charge les colonnes qu'autour de son propre joueur. Un invité très éloigné charge le monde autour de lui-même pour l'afficher, mais ses modifications ne sont fiables que dans la zone chargée par l'hôte (sinon la colonne de l'hôte peut être déchargée).
- **Sauvegarde** : le joueur 0 (hôte) reste dans `Meta` (`monde.json`, 52 clés) ; les joueurs réseau sont dans `joueurs/<uuid>.json` (lot F3). L'identité étant dérivée du nom en protocole V2, deux homonymes partagent un profil, un changement de nom crée un nouveau profil, et il n'existe ni jeton de reconnexion ni reprise après coupure (F6). Un serveur dédié conserve le joueur 0 inactif dans `Meta` pour la compatibilité et écrit les joueurs réseau dans `joueurs/`.
- **Serveur dédié** : prototype P3 sans fichier de configuration ni console ; le joueur 0 (hôte) y reste immobile ; les caisses graphiques restent compilées mais ne sont pas initialisées (voir `docs/SERVEUR-DEDIE.md`).
- **Taille de l'instantané** : au-delà de 60 000 octets, un instantané part par TCP. Un instantané très lourd ralentit le repli. Mesure P2 : 31 356 octets pour un instantané représentatif à 4 joueurs (64 créatures, 96 objets, listes), soit 919 Kio/s à 30 Hz par invité ; le seuil de 60 000 octets est dépassé vers 32 à 64 joueurs (scénarios exploratoires, hors limite actuelle de 4 joueurs).
- **Essais réels non faits par l'auteur** : les tests automatisés relient deux et trois robots dans le même processus, sur `127.0.0.1`. Les essais entre deux machines physiques, avec une vraie box et UPnP, restent à faire.

## 12. Tests

- **Scénario `multi`** (52 vérifications, `src/tests.rs`) : deux robots puis un troisième invité, chacun avec son `Renderer` et son `App`, reliés par TCP et UDP réels sur `127.0.0.1` avec un port éphémère. Il couvre : écrans « Héberger » et « Rejoindre », case PVP, saisie d'adresse, accueil TCP, autorité de l'hôte, pas fixe, entrées UDP, regard et pose de l'invité, blocs de l'hôte, objets au sol et ramassage, PVP activé et désactivé, mort et renaissance de l'invité, barque, Léviathan et ses vies, lanterne céleste, cadre photo, sauvegarde de l'hôte seul, départ de l'invité, découverte des hôtes, et le parcours « Créer un serveur » par l'interface avec PVP désactivé.
- **Scénario `coop`** (20 vérifications) : séparation de deux joueurs, accès par `joueurs[i]`, sauvegarde de l'hôte, écrans Multijoueur, Héberger et Rejoindre, retours, annulation.
- **Tests unitaires** sans GPU : voir la section 10. Ils testent aussi le découpage des réponses HTTP `chunked` d'UPnP (`reponse_chunked_decodee`), la lecture d'URL et de balises XML (`url_et_balises`) et le choix du service WAN (`description_igd_et_service_wan`) dans `src/upnp.rs`.
- **Lot P3** : 6 nouveaux tests unitaires sans GPU (`session::tests` 1, `serveur::tests` 5) et 1 test d'intégration (`tests/serveur_dedie.rs`) qui lance le vrai binaire `fanal-server` sans `DISPLAY` et connecte `Invite` (sans `Renderer`). Total : 67 tests unitaires + 1 test d'intégration (`cargo test --locked`, code 0), 23 tests du launcher. Les scénarios `multi` et `coop` n'ont pas été exécutés ici (pas de serveur X ni de Vulkan).

Commande : `cargo test --locked` pour les tests unitaires ; scénarios du robot avec la fonctionnalité `robot` et un dossier `FANAL_MONDES` jetable.

## 13. Pistes déjà identifiées (non faites)

Ces points sont dans `docs/TODO.md` et dans la section « Limites » du README. Aucun n'est commencé.

- Chat court entre joueurs.
- Créatures hostiles et Léviathan qui ciblent aussi les invités ; chargement du monde autour des invités côté hôte.
- Serveur relais public pour les box sans UPnP et le CGNAT.
- Synchronisation des particules.
- Liste de droits détaillée des invités.
- Sauvegarde de tous les joueurs.
- Essais réels sur Windows entre deux machines (carte intégrée, mise à jour automatique du launcher, UPnP sur une vraie box, partie en ligne à deux).

## 14. Mesures de performance (lot P2)

Le lot P2 ajoute des compteurs sans effet sur le jeu : `Hote.stats` et `Invite.stats` (`StatsReseau`, atomiques) et `Game.stats` (`StatsSim`). Ils comptent les octets TCP et UDP, les messages, les instantanés acceptés, obsolètes et doublons (via `classer_instantane`, même filtre que P1), leur taille et leurs durées de sérialisation et de désérialisation, les replis TCP, les joueurs connectés, la durée des ticks, le TPS effectif, les pas, la construction des instantanés, les sauvegardes, les entités, les joueurs, les colonnes et le journal de blocs. Aucun affichage dans le jeu.

Les bancs se lancent sans GPU avec `cargo run --release --locked --features robot -- --bench` (option `--rapide`). Ils mesurent la sérialisation, la désérialisation, le filtrage des ticks, la construction réelle des instantanés, la simulation de l'hôte sans rendu, la sauvegarde, et un échange réel en boucle locale entre un hôte et un invité.

Résultats marquants (machine virtuelle 4 vCPU, profil release ; détail, tableaux et limites dans `docs/PERFORMANCES-MULTIJOUEUR.md`) :

- simulation de l'hôte très légère : P50 de 7 µs (1 joueur) à 14 µs (4 joueurs) par tick, soit moins de 0,2 % d'un cœur à 120 Hz ;
- instantané représentatif à 4 joueurs : 31 356 octets, sérialisation P50 90,5 µs, désérialisation P50 184,3 µs, 919 Kio/s par invité à 30 Hz (soit environ 22,6 Mbit/s montants pour 3 invités, calculé) ;
- filtrage des ticks : moins de 8 ns par appel ;
- `Game::blocs_modifies()` à chaque accueil : 11,8 à 21,2 ms pour une colonne modifiée (100 blocs), indépendamment du nombre de blocs, car chaque colonne modifiée est balayée en entier ; `Bienvenue` pèse 1,58 Mo pour 50 000 blocs ;
- sauvegarde : 3,4 ms sans colonne modifiée, 21,9 ms en moyenne pour 25 colonnes modifiées ;
- la taille des instantanés croît d'environ 1 050 à 1 090 octets par joueur ; au-delà de 60 000 octets (vers 32 à 64 joueurs avec une scène chargée), ils passent par TCP.

## 15. Lot P3 — bibliothèque, `SessionHote` et serveur dédié

Le lot P3 prépare la séparation entre le client graphique et la simulation, sans nouvelle crate, sans nouvelle dépendance, sans changement du protocole (version 2) ni du format des sauvegardes, et sans commit. Détail complet : `docs/SERVEUR-DEDIE.md` ; architecture : `docs/ARCHITECTURE.md` ; mesures : `docs/PERFORMANCES-MULTIJOUEUR.md` §20.

- **Bibliothèque** : `src/lib.rs` expose tous les modules existants en `pub mod` (aucun fichier déplacé) et réexporte `lancement::lancer`. `src/main.rs` devient `fn main() { fanal::lancer(); }` ; la boucle winit part dans `src/lancement.rs`, inchangée. `tests`, `tools` et `bench` restent réservés à la fonctionnalité `robot`.
- **`SessionHote`** (`src/session.rs`) : porte l'orchestration de l'hôte sortie de `App` (démarrage avec ou sans UPnP, `Bienvenue`, entrées, états locaux, déconnexions, `update_hote`, journal de blocs, signature des néfs, instantané toutes les 33 ms, sauvegarde, arrêt). Elle emprunte `&mut Game` à l'appelant : `App` et `fanal-server` partagent le même code, sans duplication. `App` délègue la branche hôte ; ses champs `entrees_reseau`, `net_t` et `nefs_envoyees` disparaissent.
- **Mode sans maillage** : `World.maillage = false` (`World::desactiver_maillage()`) coupe `request_mesh`, `want_far` et les files de maillage/teintes de `stream` ; une colonne est prête dès `Stage::Lit`. La lumière et la génération restent actives.
- **`fanal-server`** (`src/serveur.rs`, `src/bin/fanal_server.rs`, second `[[bin]]` du paquet) : options `--monde`, `--creer`, `--graine`, `--port` (défaut 7777, 0 = libre), `--nom`, `--pvp`, `--rayon` (2 à 18), `--sans-upnp`, `--duree`, `--aide` ; codes 0 (succès, aide, arrêt), 1 (exécution), 2 (usage). Boucle à horloge monotone de 120 ticks/s (pas fixe 1/120 s, sommeil borné, 12 ticks de rattrapage au plus puis saut du retard), instantanés 30 Hz, sauvegarde héritée de `Game`, arrêt par Ctrl-C/SIGTERM (Unix testé, Windows non testé) ou `--duree`, bilan final.
- **Indépendance graphique** : à l'exécution, `fanal-server` n'initialise ni fenêtre, ni `Renderer`, ni audio, et ne maille rien (compteurs à 0 dans le bilan ; essais sans `DISPLAY`). À la compilation, `wgpu`, `winit` et `cpal` restent dans le paquet : ce point est le chantier P3.1 (crates `fanal-protocol`, `fanal-world`, `fanal-core`, `fanal-client`/`fanal-render`).
- **Tests exécutés** (VM Linux, codes réels) : `cargo fmt --all -- --check` 0 ; `cargo check --locked --all-targets` et avec `--features robot` 0 ; `cargo clippy --locked --all-targets -- -D warnings` et avec `--features robot` 0 ; `cargo test --locked` 0 (67 tests unitaires + 1 test d'intégration) ; `cargo test --locked reseau::tests` 0 (15) ; `cargo test --locked -p fanal-launcher` 0 (23) ; tests P2.1 `registre_des_blocs_modifies` 0 (5) ; `cargo test --locked --test serveur_dedie` 0 (1) ; `cargo build --release --locked --features robot`, `--bin fanal-server` et `--bins` 0 ; `./target/release/fanal --bench` 0 ; cinq exécutions réelles de `fanal-server` sans `DISPLAY` (dont durée, port 7777 par défaut et SIGINT) 0.
- **Mesures serveur** (rayon 11, 10 s, hôte immobile, sans invité) : prêt en 386 à 553 ms (72 à 75 colonnes), 577 colonnes chargées ensuite, 119,3 à 119,9 ticks/s réels, tick P50 71 à 77 µs, P99 1,8 à 2,1 ms, 4 à 5 ticks sautés pendant le chargement, 298 instantanés en 10 s, sauvegarde 3,4 à 13,3 ms, RSS max 269 à 270 Mio. À rayon 4 : 0 tick sauté, P50 45 à 57 µs, 137 colonnes, 65 à 73 Mio. Comparaison avec P2 : `docs/PERFORMANCES-MULTIJOUEUR.md` §20.5 (scénarios différents, pas de régression mesurable).
- **Non vérifié ici** : client graphique fenêtré connecté au serveur, deux joueurs réels, Windows (signaux compris), UPnP réel, scénarios `multi`/`coop` du robot. `fanal-server` reste un prototype : pas de configuration fichier, pas de console, sauvegarde synchrone, chargement autour du joueur 0 seulement.
- **Suite** : P3.1 ciblé sur les crates séparées pour retirer `wgpu`/`winit`/`cpal` de la compilation du serveur, découplage de `SessionHote` du type `Input` de winit, puis configuration, sauvegarde asynchrone et validation avec un vrai client graphique.

## 16. Lot P3.1-A — entrée neutre et validation du serveur

Le lot P3.1-A découple l'entrée de simulation de winit sans changer le protocole (version 2), les sauvegardes, les fréquences, la physique ni le gameplay, et sans créer de crate. Détail et mesures : `docs/SERVEUR-DEDIE.md` §12 ; architecture : `docs/ARCHITECTURE.md`.

- **Type neutre** `EntreeSimulation` (`src/entree_simulation.rs`) : directions, saut, accroupi, course, boutons et impulsions souris, molette, regard, case et actions, sans aucun type winit. `tenue()` garde l'état tenu et efface impulsions, regard, molette, case et actions ; `case_valide()` borne la case à 0..=8.
- **Conversion client** : `Input` (`src/input.rs`) reste le type winit du client graphique (menus, inventaire, carnet, harnais robot) ; `Input::commandes()` le traduit en `EntreeSimulation` une fois par image dans `App::tick`, sans allocation.
- **Simulation et session** : `Game::update`, `update_hote`, `pas_distant`, `nef::helm_keys`, `barque::barque_act` et `SessionHote::tick` prennent `Option<&EntreeSimulation>` ou `&EntreeSimulation`. Le serveur dédié passe `None` ; l'hôte sans entrée locale joue quand même les entrées distantes.
- **Réseau** : `EntreeJoueur::depuis_commandes` et `vers_commandes` remplacent `depuis_input` / `vers_input` ; `src/reseau.rs` n'importe plus winit.
- **Références winit restantes côté simulation** : plus aucune dans `game.rs`, `nef.rs`, `mobs.rs`, `barque.rs`, `session.rs`, `serveur.rs`, `reseau.rs` ni `entree_simulation.rs` depuis P3.1-B1 (§17). `touches.rs` (configuration clavier), `input.rs`, `app.rs`, `carnet.rs`, `inv.rs`, `lancement.rs` et les outils `robot` gardent les touches physiques côté client. Les caisses `wgpu`, `winit` et `cpal` restent compilées dans le paquet `fanal` (`cargo tree -p fanal -i winit` : `winit v0.30.13 └── fanal v1.6.0`).
- **Sauvegarde du serveur** : `Game.derniere_sauvegarde_ok` est mis à jour par `Game::save` ; `fanal-server` renvoie 0 avec « Monde sauvegardé » si la sauvegarde finale réussit, sinon 1 avec « Sauvegarde en échec ».
- **Tests** : 82 tests unitaires à la fin de P3.1-A (dont 3 pour `EntreeSimulation`, 4 pour `Input::commandes`, 2 de conversion réseau, 4 dans `game.rs`, 2 dans `session.rs`) et 3 tests d'intégration `serveur_dedie` (cycle complet, deux invités headless distincts et déconnexion, sauvegarde en échec → code 1) ; P3.1-B1 porte le total à 86 tests unitaires (§17). `reseau::tests` 17 réussis ; `fanal-launcher` 23 réussis ; `fanal --bench` (fonctionnalité `robot`) code 0. Le client graphique n'a pas été testé dans la VM (pas de X/Wayland ni Vulkan).
- **Mesures serveur** (release, sans `DISPLAY`) : rayon 11, 10 s, 0 invité : 1199 ticks, 119,9 TPS, 0 sauté, P50 61 à 66 µs, P99 131 à 140 µs, RSS max 306 à 308 Mio ; rayon 4, 10 s : P50 30 µs, P99 84 µs, sauvegarde 3,1 ms, RSS 67,7 Mio ; rayon 4 avec un invité réseau headless (7 s) : 1439 ticks en 12 s, 119,9 TPS, P50 29 µs, RSS 77,3 Mio, 210 instantanés reçus par l'invité. Compteurs graphiques, audio, fenêtre et maillage à 0 partout. Aucun gain de performance n'est revendiqué.
- **Limites restantes** : validation graphique et Windows à faire ; dépendances graphiques encore compilées dans le paquet ; libellés de touches winit dans le chemin de simulation.

## 17. Lot P3.1-B1 — commandes de jeu neutres et cartographie

P3.1-B1 retire les dernières références directes à winit de la logique de simulation, sans changer le protocole (version 2), les sauvegardes, les contrôles, la physique ni le rendu.

- **Types neutres** (`src/entree_simulation.rs`) : `CommandeJeu` (`Amarrer`, `Barre`, `Allumer`) désigne une commande de gameplay dont l'indication cite une touche ; `LibellesCommandes` porte les libellés (`C`, `V`, `L` par défaut ; libellé vide ou blanc → défaut) et produit les trois phrases d'indication d'avant P3.1-B1 via `indication(CommandeJeu)`. Aucun type winit, wgpu ou cpal.
- **Client** : `touches::libelles_commandes()` lit les touches publiées (`nom(KeyC)`, `nom(KeyV)`, `nom(KeyL)`). `App` injecte le résultat dans `Game.libelles` à chaque ouverture/création de partie (`play`, `panorama`, création, ouverture, hébergement, hôte, invité) et après une réassignation ou un changement publié (`touches::publier` renvoie désormais un booléen). `Inv` et `App` gardent leurs libellés d'interface via `touches::nom`.
- **Simulation** : `game.rs` (`Amarrez la nef (…)`), `nef.rs` (`Barre lâchée …`) et `mobs.rs` (`Fanal soufflé ! …`) appellent `self.libelles.indication(...)` ; `game.rs`, `nef.rs` et `mobs.rs` n'importent plus winit. Le serveur dédié garde les libellés par défaut. Le test d'équivalence `Input::commandes()` a été déplacé de `game.rs` vers `input.rs`.
- **Cartographie** : nouveau document `docs/DEPENDANCES-MOTEUR.md` (inventaire des dépendances, graphe Mermaid, cycles réels, propositions `fanal-protocol`, `fanal-world`, `fanal-core`, `fanal-client`, ordre d'extraction et recommandation pour P3.1-C1 : noyau autonome du protocole d'abord).
- **Tests** : 86 tests unitaires (dont 5 dans `entree_simulation.rs`, 5 dans `input.rs`, 1 dans `touches.rs`, 4 dans `game.rs`) et 3 tests d'intégration `serveur_dedie`, tous verts ; `reseau::tests` 17, `fanal-launcher` 23, `fanal --bench` (avec `robot`) code 0. Mesures serveur : rayon 4 et 11 sans invité, rayon 4 avec un invité headless ; compteurs graphiques, audio, fenêtre et maillage à 0 ; chiffres plus bruités qu'en P3.1-A (charge de la VM), aucun gain ni régression revendiqué.
- **Limites** : client graphique et Windows non testés ; `wgpu`, `winit`, `cpal` toujours compilés dans le paquet ; dépendances de présentation restantes dans les modules de simulation (`render::EInst`/`EV`/`Sky`, `models`, `carnet`, `ui`, `audio::Mood`) documentées pour les lots suivants.

## 18. Lot P3.1-C1 — crate `fanal-protocol`

P3.1-C1 crée la première crate interne du workspace, `crates/fanal-protocol`, avec le noyau réseau autonome choisi en option D. Aucun format, message, transport ni sauvegarde ne change.

- **Workspace** : `Cargo.toml` ajoute `crates/fanal-protocol` aux membres et une dépendance de chemin dans `fanal` ; `Cargo.lock` ajoute seulement le paquet `fanal-protocol 0.1.0` (mêmes versions `serde 1.0.230` et `serde_json 1.0.157`). `crates/fanal-protocol/Cargo.toml` ne dépend que de `serde` (derive) et `serde_json`.
- **Éléments déplacés** : `VERSION_PROTOCOLE = 2`, `PORT_DEFAUT = 7777`, `MAX_JOUEURS = 4`, `BlocReseau`, `InstantaneIgnore`, `classer_instantane`, `instantane_plus_recent`, `trame`, `extraire_trame` (limite 16 Mio). Structure : `lib.rs`, `constantes.rs`, `bloc.rs`, `instantanes.rs`, `trames.rs`.
- **Réexports** : `reseau.rs` réexporte les constantes et `BlocReseau` (`pub`), `classer_instantane` et `instantane_plus_recent` (`pub(crate)`, ce dernier sous `robot` pour `bench.rs`) ; `stats.rs` réexporte `InstantaneIgnore`. Les appels existants (`game`, `session`, `serveur`, `app`, `bench`, tests) gardent leurs chemins.
- **Laissés dans `reseau.rs`** : `RoleJeu` (rôle de partie non sérialisé, reporté), les messages complexes (`EntreeJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, etc., qui dépendent de `Meta`, `Stack`, `Open`, `Furnace`, `Sfx`, `NefS` ou `EntreeSimulation`), le transport TCP/UDP, la découverte, l'adaptation et les statistiques. `fanal-server` dépend toujours de `fanal` : `winit`, `wgpu` et `cpal` restent compilés et liés.
- **Compatibilité** : `VERSION_PROTOCOLE` reste 2 ; `BlocReseau` sérialise toujours `{"x":…,"y":…,"z":…,"s":…}` ; trames et filtrage d'instantanés gardent leur logique exacte ; tests de non-régression et tests d'intégration `tests/protocole.rs` (2) vérifient les réexports et les trames.
- **Tests** : `fanal-protocol` 15 tests ; `fanal` 84 tests unitaires (dont `reseau::tests` 15) ; `tests/protocole.rs` 2 ; `tests/serveur_dedie.rs` 3 ; `fanal-launcher` 23. `cargo test --workspace --locked` code 0. `cargo tree -p fanal-protocol -i winit` (idem `wgpu`, `cpal`) : code 101, paquet absent du graphe de la crate.
- **Validation serveur** : `fanal-server --aide` code 0 ; scénario rayon 4 (création puis rechargement, 10 s chacun) sans `DISPLAY` : code 0, sauvegarde et rechargement OK, 137 colonnes, 0 maillée, compteurs Renderer/audio/fenêtre à 0 ; `tests/serveur_dedie.rs` couvre deux invités headless, les instantanés et la déconnexion. Tailles release : `fanal` 14 343 584 octets, `fanal-server` 3 235 024 octets (contre 14 341 856 et 3 239 504 avant). Aucun gain de performance revendiqué (VM chargée).
- **Documentation** : nouveau `docs/PROTOCOLE-RESEAU.md` ; mises à jour de `docs/ARCHITECTURE.md`, `docs/DEPENDANCES-MOTEUR.md`, `docs/SERVEUR-DEDIE.md`.
- **Limites** : client graphique, Windows et UPnP réel non testés ; CI non modifiée (elle lance encore `cargo test --locked` sur le paquet racine, à passer à `--workspace` pour inclure `fanal-protocol`).

## 19. Lot P3.1-C2 — extension de `fanal-protocol`

P3.1-C2 étend la crate interne `fanal-protocol` aux messages réseau primitifs, sans changer le protocole (version 2), les formats JSON/TCP/UDP, les sauvegardes, le gameplay ni les fréquences, et sans créer d'autre crate.

- **Types déplacés** : `EntreeJoueur` (structure et méthodes `effacer_impulsions`, `tenue`, `fusionner`), `EntreeUdp`, `PanneauReseau` (enum seul), `MobReseau`, `NefReseau`, `BarqueReseau`, `LeviReseau`, `DardReseau`. Nouveaux modules : `entrees.rs`, `panneaux.rs`, `entites.rs` ; `lib.rs` les réexporte à plat. `fanal-protocol` ne dépend toujours que de `serde` et `serde_json`.
- **Conversions côté `fanal`** : les méthodes qui dépendent du jeu deviennent quatre fonctions libres publiques dans `src/reseau.rs` : `entree_depuis_commandes` et `entree_vers_commandes` (`EntreeSimulation`), `panneau_depuis_open` et `panneau_vers_open` (`Open`, `glam::IVec3`). `game.rs`, `app.rs` et les tests sont adaptés ; les imports `crate::reseau::EntreeJoueur`, `EntreeUdp`, `PanneauReseau`, entités restent valables par réexports.
- **Visibilité et compatibilité** : `EntreeJoueur` garde ses 20 champs publics, son ordre JSON et `#[serde(default)] renaitre` ; `EntreeUdp` garde ses champs privés avec `EntreeUdp::new(id, seq, entree)`, `id()`, `seq()`, `entree()`, `into_entree()` ; `PanneauReseau` et les cinq entités gardent champs, types, variantes, attributs `serde`, défauts et dérivations. `VERSION_PROTOCOLE = 2` inchangé.
- **Laissés dans `fanal`** : `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`, `EtatJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, `Bonjour`, `RoleJeu`, l'assainissement, le transport, la découverte et UPnP (dépendances `Stack`, `Open`, `Furnace`, `Sfx`, `NefS`, `Meta`, `glam`). Le cycle `game` ↔ `reseau` est réduit mais pas supprimé.
- **CI** : `.github/workflows/ci.yml` couvre désormais tout le workspace (`cargo fmt --all -- --check`, `cargo check --workspace --locked --all-targets` avec et sans `robot`, `cargo clippy --workspace --locked --all-targets -- -D warnings` avec et sans `robot`, `cargo test --workspace --locked`, et `--workspace --locked --release` sous Windows) ; les validations launcher, fumée robot et site sont conservées.
- **Tests** : `fanal-protocol` 28 tests (dont 13 nouveaux : entrées 6, panneaux 2, entités 5), `fanal` 83 tests unitaires (dont `reseau::tests` 14 et conversions 2), `tests/protocole.rs` 4, `tests/serveur_dedie.rs` 3, `fanal-launcher` 23 ; total 141, tous verts. Tests de dépendances : `-i fanal`, `-i glam`, `-i winit`, `-i wgpu`, `-i cpal` renvoient le code 101 attendu (paquets absents du graphe).
- **Serveur et sauvegarde** : sans `DISPLAY`, création (`--creer`, graine `p31c2`, rayon 4, 10 s) et rechargement code 0 (1199 ticks chacun, 137 colonnes, compteurs graphiques/audio/fenêtre à 0) ; copie d'une sauvegarde créée avant le lot relue puis sauvegardée sans toucher l'originale, code 0 ; `tests/serveur_dedie.rs` couvre deux invités headless, les instantanés, la déconnexion et l'échec de sauvegarde (code 1).
- **Mesures** : VM chargée, benchmarks et temps de compilation non comparables aux mesures en cache de C1 ; aucun gain ni régression revendiqué. Tailles release standard : `fanal` 14 352 720 octets, `fanal-server` 3 214 392 octets. Détail : `docs/PROTOCOLE-RESEAU.md`, `docs/DEPENDANCES-MOTEUR.md` §9, `docs/SERVEUR-DEDIE.md` §12.
- **Limites et suite** : client graphique, Windows, UPnP réel et vrai réseau multi-machines non testés ; `wgpu`, `winit`, `cpal` toujours compilés dans `fanal-server`. Prochain lot P3.1-C3 proposé : types bas `Stack`, `Furnace`, `Snd`/`Sfx`, `NefS` puis messages `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`, `EtatJoueur`, `MessageInvite`, `EtatReseau` dans le noyau, avant `Meta`/`MessageHote` ; puis `fanal-world` et `fanal-core`.

## 20. Lot P3.1-C3 — extraction des objets et messages réseau

P3.1-C3 déplace dans `fanal-protocol` les données sérialisables neutres et les messages dont les dépendances sont désormais dans la crate, sans changer le protocole (version 2), les messages JSON/TCP/UDP, les sauvegardes, le gameplay ni les fréquences, et sans créer d'autre crate.

- **Types de base déplacés** : `Stack` (avec `new`, `empty`, `take`), `Furnace`, `Snd`, `Sfx`, `NefS`. **Messages déplacés** : `ConteneurReseau`, `EtatLocalInvite`, `DropReseau`, `EtatJoueur`, `EtatReseau`, `MessageInvite`. Nouveaux modules `objets.rs`, `sons.rs`, `conteneurs.rs`, `etats.rs`, `messages.rs` ; `NefS` rejoint `entites.rs` ; `lib.rs` réexporte tout à plat. Toujours `serde` et `serde_json` seulement. Aucun DTO séparé : les types sont identiques, pas copiés.
- **Méthodes et validation** : `Stack::fits` quitte le type et devient la fonction libre `items::fits(&Stack, &Stack)` (appelants `items.rs`, `inv.rs` adaptés) ; `ConteneurReseau::assainir` devient `reseau::assainir_conteneur(&ConteneurReseau)` (appelants `game.rs` et 7 tests `reseau.rs` adaptés). `assainir_entree`, `assainir_pile`, `max_stack`, recettes, `COOK`, `furnaces_step`, `Nef::load`/`store`, physique des néfs et lecture audio réelle restent dans `fanal`. Une désérialisation réussie ne vaut pas validation.
- **Réexports et visibilité** : `reseau.rs` réexporte publiquement les 6 nouveaux messages (18 noms au total) ; `items.rs`, `survie.rs`, `blocks.rs`, `nef.rs` réexportent leurs types. `reseau.rs` importe `Stack`, `Furnace`, `NefS` directement de `fanal-protocol` et n'importe plus `nef` : le cycle `reseau` ↔ `nef` disparaît ; le cycle `game` ↔ `reseau` reste via `Meta`, `assainir_conteneur`, `RoleJeu` et les conversions. `MessageHote`, `Bonjour`, `RoleJeu`, `Meta`, `Drop`, `Open`, `EntreeSimulation`, transport, découverte, UPnP et statistiques restent dans `fanal`.
- **Compatibilité** : `VERSION_PROTOCOLE = 2` ; champs, ordre JSON, variantes, attributs `serde`, défauts et dérivations inchangés. Tests JSON exacts par module, messages complets `MessageInvite`, `MessageHote::Nefs`, `MessageHote::Etat`, et tailles JSON des bancs identiques (31 356 octets pour l'instantané représentatif à 4 joueurs ; 2 822 040 octets UDP au banc F).
- **Sauvegarde de référence** : monde avec blocs modifiés, sac, équipement, coffre de 27 cases, fourneau et néf, créé avant modification (`/tmp/p31c3-reference-original`, copie intacte). Après le lot : relecture de la copie, vérification, seconde sauvegarde, seconde relecture ; code 0 et empreintes SHA-256 identiques (`monde.json` `6f5a601d…`, `r.0.0.fnl` `aa10881d…`), original inchangé. Test permanent : `tests/sauvegarde_p31c3.rs`.
- **Tests** : `fanal-protocol` 53 (+25), `fanal` 83, `tests/protocole.rs` 6 (+2), `tests/sauvegarde_p31c3.rs` 1 (+2 ignorés), `serveur_dedie` 4 (+1 : copie antérieure et inventaire d'invité renvoyé dans l'instantané), `fanal-launcher` 23 ; total 170 réussis, 0 échec. Échecs transitoires corrigés : `Default` supposé sur `EtatLocalInvite`, assertions trop strictes sur des variantes unitaires Serde, variante `Fourneau` mal écrite dans un JSON de test.
- **Serveur et mesures** : 3 créations et 3 rechargements headless rayon 4, graine `p31c3`, 10 s, code 0, 137 colonnes, 0 maillée, compteurs graphiques/audio/fenêtre 0/0/0. Médianes création : 1199 ticks, 119,9 TPS, 0 sauté, P50 64 µs, P99 1007 µs, 299 instantanés, sauvegarde 68,4 ms ; rechargement : 1197 ticks, 119,6 TPS, 2 ticks sautés, P50 71 µs, P99 1066 µs, 299 instantanés. La VM était bruitée (un rechargement à max 35 640 µs) : aucun gain ni régression revendiqué. Tailles release standard : `fanal` 14 364 984 octets, `fanal-server` 3 219 120 ; avec `robot` : 15 104 112 et 3 261 656. `cargo tree -p fanal-protocol --locked` reste à 17 lignes / 12 paquets ; `-i fanal/glam/winit/wgpu/cpal` renvoient 101 (absents).
- **Limites et suite** : client graphique, Windows, UPnP réel et vrai réseau multi-machines non testés ; `wgpu`, `winit`, `cpal` toujours compilés dans `fanal-server`. Prochain lot recommandé : P3.1-C4, préparation de `fanal-world` (séparer `gen`/`ruins`, `mesh`/`optique::normale`, `world`/`save`) avant `fanal-core` et le serveur sans caisses graphiques.

## 21. Lot P3.1-C4 — préparation de `fanal-world`

P3.1-C4 prépare l'extraction de `fanal-world` sans créer la crate, sans changer le protocole (version 2), les sauvegardes, le gameplay ni les résultats de génération et de maillage.

- **Verdict B** : aucun cycle bloquant ne subsiste pour l'ensemble monde fermé (`blocks`, `noise`, `geometrie`, `coque`, `section`, `gen`, `ruins`, `mesh`, `save`, `world`), mais l'extraction n'est pas « très limitée » ; elle est proposée en P3.1-D. Détail complet : [docs/PREPARATION-FANAL-WORLD.md](docs/PREPARATION-FANAL-WORLD.md).
- **Modules neutres créés** : `src/geometrie.rs` (`DIRECTIONS`, `normale` ; 3 tests), `src/section.rs` (`Sec`, `Secs`, `secs`, `li`, `SEC`, `NS`), `src/coque.rs` (`turn_state`, `spin`, `esquisse`), `src/butin.rs` (`loot`).
- **Cycles supprimés** : `world` ↔ `mesh` et `world` ↔ `save` (`mesh` et `save` importent `section`) ; `mesh → optique → render` (`geometrie::normale`) ; `ruins → game`, `ruins → nef`, `ruins → items` (`coque`, `geometrie`, `butin`). Seul `gen` ↔ `ruins` reste, classé 5 (même future crate).
- **Réexports** : `world` réexporte `section::{li, secs, Sec, Secs, NS, SEC}` ; `optique` réexporte `geometrie::{normale, SENS}` ; `game::DIRS` réexporte `geometrie::DIRECTIONS` ; `nef` réexporte `coque::{esquisse, spin, turn_state}`. `ruins::loot` devient `butin::loot` sans réexport dans `ruins` (seul appelant `phares.rs` adapté).
- **Génération, maillage, butin** : empreintes FNV-1a 64 bits relevées avant le lot et épinglées dans `tests/monde_p31c4.rs` (37 colonnes sur 5 graines + 3 sans ruines, 2 maillages de sections, 2 petits volumes, 14 tirages de butin) : identiques après. Phare `[-1791, 80, -1809]` traversant deux colonnes vérifié.
- **Monde et différentiel P2.1** : aucune écriture directe hors `World::set` dans le code de production ; tests de lecture, écriture, remplacement, suppression, coordonnées négatives, limites de colonnes et de hauteur, écriture répétée, retour à l'état initial, sauvegarde et rechargement du registre.
- **Sauvegarde de référence P3.1-C4** : `tests/sauvegarde_p31c4.rs` et `/tmp/p31c4-reference-original` (4 colonnes modifiées, 3 régions, 8 blocs, coffre, fourneau, foyer de phare). Copie intacte relue, vérifiée, resauvegardée, relue : code 0, empreintes SHA-256 identiques, original intact.
- **Tests** : `fanal` 86 (+3), `tests/monde_p31c4.rs` 11, `tests/protocole.rs` 6, `tests/sauvegarde_p31c3.rs` 1 (+2 ignorés), `tests/sauvegarde_p31c4.rs` 1 (+2 ignorés), `tests/serveur_dedie.rs` 4, `fanal-launcher` 23, `fanal-protocol` 53 ; **185 tests actifs réussis, 0 échec, 5 ignorés**. `fmt`, `check` et `clippy` avec/sans `robot` : code 0 ; builds release standard et `robot` : code 0.
- **Serveur headless** : en plus de `tests/serveur_dedie.rs` (deux invités `Invite` réseau réels en boucle locale, instantanés, déconnexion, sans `DISPLAY`), 3 créations et 3 rechargements (graine `p31c3`, rayon 4, 10 s) code 0, 137 colonnes, 0 maillée, compteurs graphiques/audio/fenêtre 0/0/0.
- **Mesures** : `bench_monde` ×3 et `fanal --bench` exécutés ; compteurs de géométrie et tailles JSON identiques. VM bruitée : aucun gain de performance revendiqué. Tailles release standard : `fanal` 14 363 360 o, `fanal-server` 3 224 240 o ; `robot` : 15 089 736 o et 3 256 176 o.
- **Limites** : client graphique, GPU, Windows, UPnP réel, vrai réseau multi-machines et GitHub Actions réelle non testés. Aucun commit, aucun push, aucun changement de branche.

## 22. Lot P3.1-D — création et extraction de `fanal-world`

P3.1-D crée la crate `crates/fanal-world` et y déplace le monde voxel, sans changer le protocole (version 2), les sauvegardes, le gameplay, la génération ni le maillage. Aucun commit, aucun push.

- **Crate et modules** : `crates/fanal-world` (membre du workspace, dépendance de chemin de `fanal`) contient `blocks`, `coque`, `gen`, `geometrie`, `mesh`, `noise`, `ruins`, `save`, `section`, `world` (6 435 lignes + `lib.rs`). `fanal` les réexporte (`pub use fanal_world::{…}`) : les anciens chemins `fanal::world::…`, `fanal::gen::…`, `fanal::mesh::…` restent valables avec la même identité de types. `butin`, `game`, `render`, `audio`, `reseau`, `session`, `serveur`, `nef`, `optique`, `phares` restent dans `fanal`. Le cycle `gen ↔ ruins` reste interne à la crate.
- **Dépendances** : `fanal-world` ne dépend que de `fanal-protocol` (`Snd`), `bytemuck`, `flate2`, `glam`, `rustc-hash` et `std` ; `cargo tree -p fanal-world --locked` code 0, aucune trace de `wgpu`, `winit`, `cpal` ni `fanal`. Les recherches inverses `-p fanal-world -i wgpu/winit/cpal/fanal/render/audio/items/nef/optique` renvoient 101 (« did not match any packages »), alors que `-p fanal -i wgpu/winit/cpal/fanal-world` renvoient 0 : absence du graphe confirmée, pas erreur de configuration. `fanal-server` est une cible binaire du paquet `fanal` (pas un paquet) : `fanal` dépend toujours de `wgpu`, `winit`, `cpal`, donc le serveur les compile et les lie encore.
- **Étapes** : D1 `blocks`, `noise`, `geometrie`, `coque` ; D2 `gen`, `ruins`, `section` (qui importe `gen::{CS, H}`) ; D3 `mesh` (+ `bytemuck`, +2 tests internes) ; D4 `save` (+ `flate2`) ; D5 `world`. Validations intermédiaires : fmt/check/clippy std et robot code 0, tests 185 puis 187 réussis. Échec clippy corrigé en D3 : `too_many_arguments` n'était dérogé que dans le `Cargo.toml` racine ; la section `[lints.clippy]` est reprise dans `fanal-world`.
- **Visibilité et API** : seul ajout, `Column::modifications(&self) -> &[(u32, State)]`, utilisé par `game.rs` (`blocs_modifies`) ; `Column.diff` reste `pub(crate)` dans `fanal-world`. Aucun autre élargissement. Réexports existants conservés (`optique::{normale, SENS}`, `game::DIRS`, `nef::{esquisse, spin, turn_state}`, `world::{li, secs, Sec, Secs, NS, SEC}`). `crates/fanal-protocol`, `tests/` et `launcher/` inchangés.
- **Compatibilité** : `tests/monde_p31c4.rs` 11 verts (empreintes FNV-1a de génération, maillage et butin identiques, phare multi-colonnes, différentiel P2.1) ; `DV` vérifié (16 octets, alignement 2, décalages 0/6/8/10/12/14/15, aller-retour `bytemuck`) ; références P3.1-C3 et P3.1-C4 relues et resauvegardées sur copies (code 0, SHA-256 identiques, originaux intacts) ; nouvelles références créées après extraction identiques octet pour octet aux originales ; `VERSION_PROTOCOLE = 2` et `tests/protocole.rs` 6 verts.
- **Tests** : `fanal-world` 13 (11 déplacés + 2 ajoutés), `fanal` 75 (86 − 11), `tests/monde_p31c4.rs` 11, `tests/protocole.rs` 6, `tests/sauvegarde_p31c3.rs` 1 (+2 ignorés), `tests/sauvegarde_p31c4.rs` 1 (+2 ignorés), `tests/serveur_dedie.rs` 4, `fanal-launcher` 23, `fanal-protocol` 53 : **187 tests actifs réussis, 0 échec, 5 ignorés**. `fmt`, `check`, `clippy` avec/sans `robot` : code 0 ; builds release standard et `robot` : code 0. Outils ignorés exécutés : `reference_p31c3_creer/relire`, `reference_p31c4_creer/relire`, `bench_monde` (release ×3).
- **Serveur et invités headless** : `tests/serveur_dedie.rs` reste à 4 tests verts (vrai binaire sans `DISPLAY` ni `WAYLAND_DISPLAY`, vrais clients réseau `Invite` en boucle locale, deux invités headless simultanés, instantanés, déconnexion, code 0) ; ce ne sont pas des clients graphiques ni deux machines. 3 créations et 3 rechargements headless (`--graine p31c3 --rayon 4 --duree 10`, 0 invité) codes 0.
- **Mesures** : `bench_monde` 3 avant / 3 après, compteurs et différentiel identiques (970 quads, 485 cut, 2 240 detail, 3 328 fluff, 1 240 water ; 1 024 entrées / 8 192 o) ; P50 médians avant → après : génération 4 633 → 4 259 µs, maillage 1 857 → 1 569 µs, `get` 10,94 → 6,76 µs, `set` 0,14 → 0,10 µs, sauvegarde 13,75 → 6,38 ms, rechargement 249 → 193 ms, RSS 27,8 → 32,3 Mio. `fanal --bench` : tailles JSON identiques (31 356 o, 2 822 040 o UDP). Serveur : création 284/291 ms, 120,0 TPS, 8,4 ms, 66,8 Mio, 2,40 s ; rechargement 279/280 ms, 120,0 TPS, 18,4 ms, 67,3 Mio, 2,33 s (avant : 307/318 ms, 120,0 TPS, 10,1 ms, 67,8 Mio, 2,59 s ; rechargement 490/492 ms, 119,6 TPS, 6,4 ms, 67,9 Mio, 3,41 s). VM bruitée : aucun gain ni régression revendiqué. Tailles release standard : `fanal` 14 398 712 o (+35 352), `fanal-server` 3 268 528 o (+44 288) ; `robot` : 15 151 456 o (+61 720) et 3 301 776 o (+45 600).
- **Limites** : client graphique, GPU, Windows, UPnP réel, vrai réseau multi-machines et GitHub Actions réelle non testés ; `wgpu`, `winit`, `cpal` restent liés dans `fanal-server` ; augmentation de taille des binaires mesurée (crate séparée sans LTO). Détail : [docs/EXTRACTION-FANAL-WORLD.md](docs/EXTRACTION-FANAL-WORLD.md). Prochain lot recommandé : P3.1-E `fanal-core`.

## Glossaire

- **Hôte** : le joueur dont l'ordinateur fait tourner le serveur et la simulation. Numéro 0.
- **Invité** : un joueur connecté à l'hôte. Numéros 1 à 3.
- **TCP** : protocole fiable et ordonné. Ce qui est envoyé arrive en entier et dans l'ordre. Utilisé pour l'arrivée, le monde initial, les blocs et le repli.
- **UDP** : protocole rapide sans garantie. Un paquet peut se perdre ou arriver en double. Utilisé pour les entrées et les instantanés.
- **Trame** : un message TCP précédé de sa longueur sur 4 octets.
- **Instantané** : l'état complet du monde envoyé par l'hôte environ 30 fois par seconde (`EtatReseau`).
- **Entrée** : les actions d'un joueur pour une image (`EntreeJoueur` : touches, souris, clics).
- **Pas fixe** : la physique avance par tranches de 1/120 s, quel que soit le nombre d'images par seconde.
- **Autorité** : le droit de décider de l'état vrai. Ici, l'hôte seul l'a.
- **UPnP** : un ensemble de règles qui permettent à un programme de demander à la box d'ouvrir un port et de lire l'IP publique. Ici : SSDP pour trouver la box, HTTP pour lire sa description, SOAP pour ouvrir le port.
- **Box** : le routeur qui relie le réseau local à Internet.
- **NAT** : la traduction d'adresses faite par la box. Une machine du réseau local n'a pas d'adresse publique ; la box réécrit ses paquets sortants et accepte les réponses vers l'adresse d'où le paquet est parti.
- **IP publique** : l'adresse de la box vue depuis Internet.
- **CGNAT** : quand plusieurs abonnés partagent une même IP publique. Une redirection de port chez soi ne fonctionne alors pas.
- **Redirection de port** : une règle de la box qui envoie un port public vers un ordinateur du réseau local.
- **SSDP / SOAP** : deux protocoles utilisés par UPnP. SSDP sert à trouver la box ; SOAP sert à lui donner des ordres.
- **Acquittement** : le numéro `seq` renvoyé par l'hôte pour dire quel état local d'invité il a appliqué.
- **Robots** : les scénarios de test automatiques de `src/tests.rs` (fonctionnalité `robot`). Chaque robot a son propre `App` et son propre `Renderer`.
