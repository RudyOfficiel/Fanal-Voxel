# Audit d'architecture multijoueur — FANAL v1.6.0

> **But.** Préparer trois modes avec une seule simulation : solo avec serveur intégré, monde solo ouvert au réseau local, et serveur indépendant `FanalServer` sans interface graphique.
>
> **Portée de cette intervention.** Audit du code et proposition d'architecture. Aucun fichier de code n'est modifié. Les lots de développement viennent ensuite.

## Légende

- **[V]** constat vérifié directement dans le code source (fichier et fonction cités).
- **[H]** hypothèse ou ordre de grandeur à confirmer par une mesure.
- **[D]** information documentée (CI, rapports, tests existants) mais non re-exécutée dans cet environnement.

**Limite de cet audit.** Le bac à sable de cette session ne contient pas de chaîne d'outils Rust (`cargo`, `rustc` absents). Je n'ai donc lancé ni compilation, ni Clippy, ni test, ni benchmark. Tous les constats viennent de la lecture statique du code. Les compteurs de tests et les résultats de CI cités viennent des fichiers du dépôt.

---

## 1. Architecture actuelle réellement observée

### 1.1 Vue d'ensemble

- **Un seul paquet binaire**, `fanal` 1.6.0 (`Cargo.toml`), avec un espace de travail qui contient aussi `launcher`. Il n'y a ni `lib.rs` ni bibliothèque publique : tous les modules sont privés dans `src/main.rs` (lignes 5 à 53).
- **Dépendances** (`Cargo.toml`) : `wgpu` 24, `winit` 0.30, `glam` 0.29, `bytemuck`, `pollster`, `png`, `cpal` 0.15, `serde`, `serde_json`, `flate2`, `rustc-hash`. La fonctionnalité `robot` ajoute `tests.rs` et `tools.rs`.
- **Taille** : 44 911 lignes dans `src/*.rs`. Les plus gros fichiers : `tests.rs` 5 739, `app.rs` 3 510, `game.rs` 3 226, `render.rs` 2 463, `mobs.rs` 2 316, `textures.rs` 2 307, `audio.rs` 1 910, `reseau.rs` 1 821.
- **Un seul type `Game`** sert au solo, à l'hôte et à l'invité. Il porte 63 champs `pub` (`src/game.rs`, lignes 205 à 290) et reçoit des méthodes dans **19 fichiers** (`impl Game` dans `album`, `barque`, `carnet`, `celeste`, `chant`, `equerre`, `game`, `gobe`, `hameaux`, `joueur`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `phares`, `retour`, `survie`, `truelle`).

```
main.rs (winit, fenêtre, boucle d'images)
  └─ App (écrans, réglages, interface, session réseau)
       ├─ Game (règles, monde, joueurs, entités, état réseau)
       │    ├─ World (colonnes, tâches de fond) ── gen, mesh, save::Store
       │    ├─ joueurs: Vec<Joueur> (joueur.rs)
       │    └─ modules de contenu (survie, mobs, leviathan, nef, meteo…)
       ├─ Renderer (wgpu) ◄── Game::frame + fonctions *_geo
       ├─ Audio (cpal)    ◄── Game.sfx
       └─ Ui / Atlas (interface 2D)
```

### 1.2 Boucle principale et rendu

- `src/main.rs` : `Main` implémente `ApplicationHandler` de winit. `resumed` crée la fenêtre, la surface et `Renderer::new` (ligne 150), puis `App::new_en_chargement`. `RedrawRequested` (à partir de la ligne 237) calcule `dt`, appelle `w.app.tick(&mut w.r, &self.inp, dt, w, h)` (ligne 310), puis `w.r.draw(...)`.
- `App::tick` (`src/app.rs` ligne 619) prend `&mut Renderer`, lit les événements réseau (`reseau_evenements`, ligne 625), fait avancer les menus ou la partie, construit l'interface et appelle `g.frame(r, fov, hud)` (ligne 863).
- `Game::frame` (`src/game.rs` ligne 1631) prend `&mut Renderer`. Il :
  - vide `world.unloaded`, `world.meshes`, `world.new_tints`, `world.far` vers le `Renderer` (`r.upload`, `r.unload`, `r.upload_tint`, `r.upload_far`) ;
  - demande des tuiles lointaines (`world.want_far`) ;
  - construit la `Frame` de rendu avec la caméra, les entités (`*_geo`), les particules, le ciel, etc. ; il lit `r.rigs` et `r.item_models`.
- `Game::camera` (ligne 1573) et `Game::drop_geo`/`hand` (lignes 1827 et 1883) prennent aussi le `Renderer` ou ses types.

### 1.3 Simulation

- **Pas fixe** : `player.rs` ligne 8, `pub const DT: f32 = 1.0 / 120.0`.
- **Solo** : `App::tick` appelle `g.update(inp_jeu, dt_jeu, sens)` (`game.rs` ligne 681). `update` :
  - lit les erreurs du `Store`, appelle `world.stream(pl.pos.x, pl.pos.z)` et `world.flush_edits()` ;
  - retourne tôt tant que `ready` est faux ;
  - avance le temps, l'auto-sauvegarde (toutes les 60 s, ligne ~704) ;
  - traite clavier/souris ;
  - exécute la physique à pas fixe avec son propre accumulateur `self.acc` (`while self.acc >= DT`, lignes 787 à 823) ;
  - puis appelle, avec le `dt` reçu : `survive`, `sleep_step`, `drops_step`, `drops_pickup_distants`, `furnaces_step`, `mobs_step`, `levi_step`, `darts_step`, `nef_fx`, `meteo_step`, `phares_step`, `carnet_step`, `flow_step`, `random_ticks`, `act`, `truelle_step`, `optique_step`, `chant_step`, `melodie_step`, `hameaux_step`, `feuilles`, `particles`, etc.
- **Hôte** : `Game::update_hote` (`game.rs` ligne 1978) :
  - range les entrées reçues dans `entrees_distantes` ; traite `renaitre` ; fusionne les entrées ;
  - accumule `dt` dans `acc_hote` ; exécute au plus 12 pas de `DT` ;
  - à chaque pas : `self.update(inp, DT, sens)` pour le joueur local et les systèmes du monde, puis `self.pas_distant(i, &inp_i, DT, sens)` pour chaque invité actif ;
  - `pas_distant` (ligne 2045) bascule `self.local = i`, reproduit le traitement des touches, puis appelle `Player::step` sur `joueurs[i].pl` et `survive`, `raycast`, `act`, `truelle_step`, `optique_step`, `chant_step`.
- **Invité** : `Game::update_invite` (`game.rs` ligne 2182) ne simule pas le monde. Il applique les blocs en attente, appelle `world.stream` autour de sa position, `meteo_step`, `optique_invite_step`, `chant_step`, et fixe `alpha = 1.0`.
- **Entités** : `mobs_step` (`mobs.rs` ligne 226) utilise `let here = self.pl.pos;` et `world.blocs_simulation()`. Les créatures tournent autour du joueur local du `Game` (le joueur 0 chez l'hôte). Le Léviathan, les barques, les néfs, les poussières et `meteo` suivent la même logique : méthodes `impl Game` dans leurs fichiers.

### 1.4 Multijoueur actuel

Il n'existe pas de module « serveur » ou « client » séparé. Le réseau est réparti ainsi :

| Élément | Fichier | Rôle réel |
|---|---|---|
| `Hote`, `serveur()`, `FluxClient` | `src/reseau.rs` (lignes 667 à 1053) | Transport : écoute TCP+UDP, accueil, trames, files d'envoi. |
| `Invite`, `client()` | `src/reseau.rs` (lignes 1055 à 1300) | Transport : sockets TCP/UDP de l'invité, envoi des entrées, lecture des messages. |
| `upnp::ouvrir/fermer` | `src/upnp.rs` | Ouverture du port sur la box et IP publique. |
| Orchestration hôte | `src/app.rs` : `heberger` 2125, `App::tick` 797-825 | Choix du monde, PVP, envoi des blocs du journal, des néfs, des instantanés. |
| Orchestration invité | `src/app.rs` : `tenter_rejoindre` 2186, `demarrer_invite` 2200, `reseau_evenements` 2235, `synchroniser_invite` 526 | Connexion, accueil, application des messages, envoi de l'état local. |
| État protocolaire dans la simulation | `src/game.rs` : `role`, `absents`, `entrees_distantes`, `seqs_invites`, `seq_invite_local`, `noms`, `acc_hote`, `blocs_attente`, `tick_reseau` | La simulation contient des champs propres au réseau. |
| Messages et sérialisation | `src/reseau.rs` | `EntreeJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, `Bonjour`, trames `[u32][JSON]`. |

Déroulement observé :

1. **Héberger** : `App::heberger(g, port)` passe `g.role = Hote`, copie `App.pvp_hote` dans `Meta.pvp`, active `world.journaliser` et démarre `Hote::demarrer_nomme(port, nom)` (port 7777 depuis l'interface ; 0 pour les essais). Un fil `fanal-hote` exécute `serveur()`. Un fil `fanal-upnp` est lancé dès que le port n'est pas 0.
2. **Rejoindre** : `App::tenter_rejoindre` appelle `Invite::connecter(adresse, "Joueur")`. Le nom est **codé en dur** à « Joueur » (`app.rs` ligne 2190). Le client envoie `Bonjour { nom, udp }`.
3. **Accueil** : le serveur attribue un numéro libre entre 1 et 3, envoie `EvtHote::Connexion`. `App::reseau_evenements` prépare `MessageHote::Bienvenue { id, meta, modifs, temps }` (copie complète de `Meta`, blocs modifiés par `Game::blocs_modifies`) et `Nefs`. L'invité exécute `demarrer_invite` : `Game::open(None, meta, rayon)` sans dossier, `role = Invite`, `local = id`, puis chargement des colonnes autour de lui.
4. **En jeu, hôte** : `App::tick` appelle `g.update_hote(...)`, envoie les blocs du journal (`Bloc` ou `Blocs`), la géométrie des néfs si elle a changé (`Nefs`), puis toutes les 0,033 s `h.envoyer_etat(&g.etat_reseau())`.
5. **En jeu, invité** : `App::tick` appelle `g.update_invite(dt)`, construit `EntreeJoueur::depuis_input(inp)` et l'envoie à chaque image (`Invite::envoyer_entree`). `synchroniser_invite` compare l'état local (sac, équipement, panneau, conteneur) à `reference_invite` et envoie `EtatLocal` en TCP si besoin.
6. **Fermeture** : `Hote` envoie `Ferme` et retire la redirection UPnP ; l'invité ne sauvegarde jamais (`Game::save` sort si `role == Invite`), l'hôte sauvegarde.

### 1.5 Sauvegarde

- `save::Store` (`src/save.rs`) : régions de 16×16 colonnes, fichier `regions/r.X.Z.fnl`, magie `FANALRG1`, zlib par colonne, lecture stricte, mise de côté `.corrompu`, écriture atomique `tmp` + `remplacer`.
- `Meta` (`src/game.rs` lignes 26 à 120) est écrit dans `monde.json` par `Game::save` (ligne 562) : il contient **à la fois** les données du monde (graine, heure, phares, coffres, fourneaux, bêtes, options, etc.) **et** l'état du joueur 0 (position, sac, équipement, santé, faim, morts). Copie de secours `monde.json.bak`.
- `Game::save` appelle `world.save_all()` (qui met en mémoire les colonnes modifiées puis `store.flush()`) et écrit `monde.json`.
- `World::stream` (`world.rs` ligne 404) décharge les colonnes hors rayon ; une colonne modifiée est d'abord remise dans `Store` via `put`. Un invité a un `Store` sans dossier (`Store::new(None)`).
- `save::root()` lit `FANAL_MONDES`, sinon le dossier `mondes` à côté de l'exécutable.

### 1.6 Tests existants

- **44 tests unitaires** dans `src/*.rs` (comptés par `#[test]`) : `reseau.rs` 8, `game.rs` 9, `save.rs` 7, `app.rs` 4, `upnp.rs` 3, `chargement.rs` 3, `carte.rs` 2, `chant.rs` 2, `mobs.rs` 2, `carnet.rs` 1, `credits.rs` 1, `phares.rs` 1, `world.rs` 1. 23 tests dans `launcher/`. **[D]**
- **Scénarios robot** : `coop` (20 vérifications), `multi` (52 vérifications), `base`, `contenu`, `nef`, etc. dans `src/tests.rs`. `multi` (`tests.rs` ligne 1844) crée deux puis trois `App` avec chacun leur `Renderer` (`bot_reseau`, ligne 1809) et communique en TCP/UDP réel sur `127.0.0.1`.
- **CI** (`.github/workflows/ci.yml`) : `cargo fmt --all --check`, Clippy avec et sans `robot`, `cargo test --locked` (sans GPU) sous Linux et Windows, puis un job `fumee-robot` sous Xvfb qui lance `coop`, `base`, `multi`, `contenu` avec `FANAL_MONDES` jetable. **[D]**

---

## 2. Points forts

1. **L'autorité de l'hôte est déjà le bon modèle.** L'invité n'envoie que des entrées ; l'hôte rejoue chaque joueur avec le même code que le joueur local (`pas_distant`). Le serveur indépendant pourra reprendre ce modèle sans le réinventer.
2. **Pas de dépendance réseau lourde** : `std::net` + `serde_json`, trames préfixées par leur longueur. UPnP et la lecture de l'IP publique sont écrits à la main (`upnp.rs`).
3. **Traversée de box déjà pensée** : adresse UDP réelle apprise au premier paquet (`serveur`, `FluxClient.udp`), rejet des autres sources, repli TCP automatique (`tcp_etat`, `udp_actif`, `MessageInvite::Entree`, `MessageHote::Etat`).
4. **Anti-doublon des entrées** : numéro `seq` unique par entrée, partagé entre UDP et repli TCP, filtré par `entree_plus_recente`.
5. **Validation défensive côté hôte** : `assainir_entree`, `ConteneurReseau::assainir`, `appliquer_etat_local` (bornes, types, portée de 8 blocs, conteneur ouvert par l'hôte), listes bornées dans `appliquer_etat` et `Mob::depuis_reseau`.
6. **Sauvegarde solide** : écriture atomique, `.bak`, format de région strict, refus des bombes zlib, quarantaine des fichiers corrompus, tests dédiés.
7. **Génération déterministe par graine** : le monde se reconstruit à l'identique ; seules les colonnes modifiées sont stockées.
8. **`Joueur` déjà séparé du monde** (`joueur.rs`) avec `Game.joueurs` et `Game.local` ; le solo reste compatible par `Deref`.
9. **Sons déjà découplés de la simulation** : les règles empilent des `Sfx` dans `Game.sfx` (`survie.rs` ligne 69), `App::sounds` les joue via `Audio`. `Audio::bank()` et `Mixer` sont du calcul pur, `cpal` n'est ouvert que dans `Audio::open`.
10. **Tests existants utiles** : unités sans GPU (dont 8 sur le réseau et 9 sur la simulation) et scénarios de bout en bout sur `127.0.0.1` avec vrais sockets.

---

## 3. Problèmes vérifiés

Chaque constat est marqué **[V]**. Les numéros `B` sont bloquants pour l'objectif « serveur indépendant », `I` importants, `M` mineurs.

### 3.1 Bloquants pour un serveur indépendant

**B1 — Un seul binaire, pas de bibliothèque, pas de séparation client/serveur. [V]**
`Cargo.toml` ne déclare qu'un paquet binaire `fanal` (plus `launcher`). `src/main.rs` déclare tous les modules en privé. Un binaire serveur séparé compilerait aujourd'hui `wgpu`, `winit`, `cpal`, `render.rs`, `app.rs`, `audio.rs`, `textures.rs` et tout le reste. Il n'existe aucun point d'entrée sans fenêtre.

**B2 — La simulation dépend du rendu. [V]**
- `src/game.rs` importe `render::{Camera, EInst, Frame, Renderer, EV}` (ligne 11). `Game::frame` (1631), `drop_geo` (1827) et `hand` (1883) prennent `&mut Renderer` ou `&Renderer`.
- `Game` contient des champs réservés à la vue : `parts`, `oeil`, `expo`, `open_s`, `balance`, `particules`, `entites_pct`, `lamps`, `near_lamps`, `lamps`, `far_cut`, etc.
- 19 fichiers portent des `impl Game`. Les fonctions de géométrie de vue y sont mélangées aux règles : `barque_geo`, `celeste_geo`, `chant_geo`, `equerre_geo`, `levi_geo`, `dart_geo`, `meteo_geo`, `mob_geo`, `gardien_geo`, `joueurs_geo`, `avatar_geo`, `nef_geo`, `optique_geo`, `phare_geo`, `truelle_geo` (plus `part_geo`, `select_geo`, `drop_geo`, `hand` dans `game.rs`).
- 14 modules de contenu importent `crate::render::{EV, EInst}` rien que pour construire ces géométries (`barque`, `celeste`, `chant`, `equerre`, `game`, `leviathan`, `meteo`, `mobs`, `nef`, `optique`, `phares`, `truelle`, plus `carnet` et `env`).
- `env.rs` retourne `render::Sky` ; `models.rs`, `sculpt.rs` et `textures.rs` génèrent des sommets/textures pour le rendu.

Conséquence : `Game::update`, `update_hote` et `pas_distant` ne peuvent pas être compilés sans la moitié graphique du jeu.

**B3 — L'interface modifie directement l'état de jeu. [V]**
- `src/inv.rs` implémente `BagUi` (interface) et écrit directement dans `g.inv`, `g.equipped`, `g.chests`, `g.furnaces` (`BagUi::quick`, `BagUi::cell`, `BagUi::craft` ligne 618). Il importe `crate::app::slot` et `crate::ui::*`.
- `src/carnet.rs` : `impl BagUi` (ligne 179), `carnet`, `album_page`, `etapes` ; `album_preparer` (ligne 206) appelle `Renderer::ui_patch` (ligne 233).
- `src/hameaux.rs` : `impl BagUi { troc }` (ligne 450) modifie l'échange et l'inventaire.
- `src/carte.rs` et `src/chargement.rs` importent `ui::*` et dessinent.
- Ces opérations (déposer, prendre, fabriquer, échanger) passent par l'interface du client, pas par une commande validée par le serveur.

**B4 — L'ordonnanceur réseau est dans `App`. [V]**
`App::tick` (`app.rs` 619) est le seul endroit qui :
- appelle `reseau_evenements()` (625) ;
- draine `world.journal` et envoie `Bloc`/`Blocs` (801-818) ;
- compare la géométrie des néfs et envoie `Nefs` (821-838) ;
- appelle `g.update_hote` puis `h.envoyer_etat(&g.etat_reseau())` toutes les 0,033 s (806-843) ;
- côté invité, appelle `envoyer_entree` à chaque image et `synchroniser_invite()` (930).

`Hote` n'est qu'une boucle de sockets. Il n'existe ni horloge serveur, ni compteur TPS, ni boucle de tick sans rendu. La simulation de l'hôte avance au rythme des images du client hôte.

**B5 — Le monde n'est chargé qu'autour d'un seul joueur. [V]**
- `Game::update` appelle `world.stream(self.pl.pos.x, self.pl.pos.z)` (ligne 692) ; `update_invite` autour de `self.pl.pos` (ligne 2189).
- `World::stream` (`world.rs` 404) n'a qu'un centre. Il n'y a ni liste de tickets par joueur, ni envoi de chunks par le réseau.
- La distance d'affichage et la distance de simulation de l'hôte viennent des réglages de **son** client : `App::tick` écrit `g.world.set_radius(self.set.radius)` et `set_sim_radius(...)` à chaque image (`app.rs` 762-770). Un serveur dédié n'a pas de client pour les fournir.
- Côté invité, le monde est régénéré localement à partir de la graine (`demarrer_invite` → `Game::open(None, meta, …)` → `World::new_mode(meta.seed, …)`), pas envoyé par l'hôte. Seuls les blocs modifiés arrivent (`Bienvenue.modifs`, puis `Bloc`/`Blocs`).
- `Game::blocs_modifies` (2333) ne parcourt que les colonnes chargées et prêtes de l'hôte.

**B6 — Les créatures et le Léviathan visent le joueur hôte. [V]**
`mobs_step` (`mobs.rs` 226-233) prend `here = self.pl.pos` (le joueur `local`, soit 0 chez l'hôte) pour limiter la simulation et choisir les cibles. Les invités voient les créatures et peuvent les frapper, mais les créatures ne les poursuivent pas. Un serveur dédié n'a pas de joueur hôte.

### 3.2 Problèmes importants

**I1 — Aucune version de protocole. [V]**
`Bonjour { nom, udp }` (`reseau.rs` ligne 530) ne porte aucun numéro de version. Les messages inconnus ou illisibles sont ignorés en silence : côté serveur `if let Ok(m) = serde_json::from_slice::<MessageInvite>` (931), côté invité `Err(_) => {}` sur `MessageHote` (1245). Un client et un serveur de versions différentes échouent sans message clair, ou se désynchronisent partiellement.

**I2 — L'ordre des instantanés n'est pas contrôlé. [V]**
`EtatReseau.tick` est rempli par `Game::etat_reseau` (`game.rs` 2365, 2479) et vérifié par les tests de transport, mais `Game::appliquer_etat` (2519) ne le lit jamais. Un instantané UDP retardé, ou un instantané TCP de repli arrivé après un instantané UDP plus récent, peut écraser un état plus récent (positions, santé, inventaire).

**I3 — Aucune prédiction ni interpolation côté invité. [V]**
- `Game::update_invite` fixe `alpha = 1.0` (2185).
- `nef.rs::joueurs_geo` et `avatar_geo` utilisent `a = 1.0` quand `role == Invite` (lignes 354-357, 373-376).
- La caméra utilise `self.alpha` : pour l'invité, elle saute donc à chaque instantané, environ 30 fois par seconde.
- `EtatJoueur.prev` existe et figure dans l'instantané, mais n'est pas utilisé pour interpoler chez l'invité.

**I4 — Instantanés complets et entrées sans plafond de fréquence. [V]**
- `EtatReseau` (`reseau.rs` 383) sérialise en JSON, **à chaque instantané**, 25 groupes de champs : tous les joueurs avec leur sac complet (`inv: Vec<Stack>`, 36 piles) et leur équipement, tous les mobs proches (64 max), les néfs, les conteneurs ouverts, phares, chantiers, hameaux, troc, optiques, aubes, objets au sol (96 max), barques, Léviathan, dards, lanternes célestes, cadres, équerres, braises, lieux, sons. Il n'y a ni delta, ni numéro de révision par groupe, ni filtrage par joueur autre que les limites de distance sur les mobs et les objets.
- L'invité appelle `envoyer_entree` à **chaque image** (`App::tick`), même si rien n'a changé et même à 144 FPS ou plus. Le message part en UDP, et aussi en TCP si `udp_actif()` est faux.
- Aucune mesure de taille ni de débit n'existe dans le dépôt. **[H]** la taille réelle d'un instantané est à mesurer.
- Un instantané dont le JSON dépasse 60 000 octets part par TCP (`reseau.rs` 832-843) ; le commentaire de `docs/ARCHITECTURE.md` qui dit « n'est pas envoyé » est contredit par le code et par la section « Repli TCP » du même document. **[V]**

**I5 — L'autorité sur les inventaires est structurelle, pas transactionnelle. [V]**
- L'invité envoie `EtatLocalInvite { seq, inv, equipped, open, conteneur }` (sac complet).
- `Game::appliquer_etat_local` (2208) vérifie la forme : sac de 36 piles, équipement autorisé, conteneur assaini, conteneur réellement ouvert par l'hôte pour ce joueur, bloc présent, joueur à 8 blocs au plus.
- `items::assainir_pile` (`items.rs` 91) accepte **tout** objet valide (`valide(id)`) jusqu'à sa pile maximale. Rien ne vérifie que les objets du sac viennent d'une action simulée par l'hôte.
- Conséquence : un client modifié peut s'ajouter des objets valides, ou changer le contenu d'un coffre ou d'un fourneau qu'il a ouvert. Pour un serveur public, l'autorité sur les inventaires et les conteneurs n'est donc pas complète.

**I6 — Ni identité, ni permissions, ni liste blanche. [V]**
- Aucun champ d'identité durable dans `Bonjour` ; le serveur attribue un numéro libre entre 1 et 3 (`serveur`, lignes 909 à 925), réutilisé après déconnexion.
- `App::tenter_rejoindre` envoie toujours le nom `"Joueur"` (`app.rs` 2190) : tous les invités portent le même nom dans `g.noms`, donc les messages « X a été tué par Y » sont ambigus.
- Aucun mot de passe, aucun chiffrement, aucune liste blanche, aucun rôle opérateur. Le seul filtre est l'adresse IP de la connexion TCP et la validation des messages.

**I7 — Aucune reconnexion. [V]**
`Invite` ne se reconnecte jamais. Une fermeture de l'hôte (`MessageHote::Ferme`), une erreur TCP ou une perte de connexion envoie `EvtInvite::Ferme` et `App` referme la session (`reseau_evenements`, `fermer = true`). Aucun jeton de session, aucun délai de grâce, aucune reprise de l'état du joueur.

**I8 — Robustesse des connexions. [V]**
- `serveur()` accepte toute connexion TCP (`clients.push(...)`) sans plafond du nombre de clients en attente de `Bonjour` ni délai de handshake.
- `TAILLE_MAX = 16 * 1024 * 1024` par trame ; `buf_in` peut accumuler jusqu'à la taille annoncée avant de compléter une trame.
- Après `Bonjour`, un message invalide est ignoré sans fermer la connexion.
- Le message d'accueil `Bienvenue` contient une copie complète de `Meta` et **tous** les blocs modifiés (`Game::blocs_modifies`). **[H]** le temps de préparation et la taille sur un grand monde ne sont pas mesurés.
- Aucun limiteur de débit : un invité peut envoyer autant de TCP ou d'UDP qu'il veut. La boucle serveur est mono-fil et non bloquante avec une pause de 1 ms (`reseau.rs` 1047).

**I9 — Sauvegarde synchrone dans la boucle et stockage invité en mémoire. [V]**
- `Game::update` déclenche `self.save()` quand `autosave > 60.0` (ligne ~704). `Game::save` appelle `world.save_all()` (compression zlib des colonnes modifiées + `store.flush()`), puis écrit `monde.json`. Tout se fait sur le fil de la boucle : sur un serveur, cela bloquerait les ticks.
- `Game::save` est lié au joueur 0 (`self.joueurs.first()`), pas à une liste de joueurs.
- Côté invité, `World::stream` remet toute colonne modifiée déchargée dans `self.store.put(...)` (ligne 458). Or `Store::put` insère dans `regions` même quand `dir` vaut `None` (`save.rs` 198-212), et `Store::flush` ne vide rien sans dossier. Les colonnes reçues puis déchargées restent donc compressées en mémoire jusqu'à la fin de la session. **[V]** le chemin existe ; **[H]** son ampleur réelle n'est pas mesurée.

**I10 — `World` est orienté rendu. [V]**
- `World::new_mode` (`world.rs` 170) crée `available_parallelism().saturating_sub(4).clamp(2, 12)` ouvriers (lignes 178-181) : on réserve 4 cœurs au rendu, ce qui n'a pas de sens sur un serveur.
- Les tâches `Job::Mesh` et `Job::Far` vivent dans `World` (`world.rs` 63-70, 553-605). `World::stream` demande un maillage dès qu'une section est sale (lignes 528-541). Or `world.meshes` n'est vidé que par `Game::frame` (1636). Sans rendu, la file de géométries grossit et le processeur maaille pour rien.
- `World` importe `crate::mesh` (`world.rs` ligne 4), qui construit des sommets pour le rendu.

**I11 — Deux accumulateurs de pas fixe imbriqués, cadences différentes solo/hôte. [V]**
- `update_hote` possède `acc_hote` et exécute `self.update(inp, DT, sens)` jusqu'à 12 fois par image (`game.rs` 2000-2040).
- `Game::update` possède en plus `self.acc` et refait sa propre boucle `while self.acc >= DT` (787-823), puis appelle les systèmes non physiques avec le `dt` reçu.
- En solo, `update` est appelé une fois par image avec le `dt` de l'image (borné à 0,1 s) : la physique est à 120 Hz, mais `survive`, `mobs_step`, `drops_step`, `furnaces_step`, `meteo_step`, `act`, etc. avancent au `dt` de l'image.
- Chez l'hôte, `update` est appelé avec `dt = DT = 1/120` à chaque sous-pas : ces mêmes systèmes avancent à 120 Hz fixes, jusqu'à 12 fois par image.
- Le comportement du jeu peut donc différer entre solo et hôte (rythme de la faim, des fourneaux, des créatures, des tickets aléatoires), et la charge d'une image peut varier fortement. **[V]** code ; **[H]** ampleur exacte à mesurer.

**I12 — Configuration serveur absente. [V]**
- `reseau.rs` : `PORT_DEFAUT = 7777`, `MAX_JOUEURS = 4`, `TAILLE_MAX` sont des constantes de compilation (lignes 26 à 30).
- `Hote::demarrer_nomme(port, nom)` lance toujours UPnP si `port != 0` (lignes 681-718). Impossible de le désactiver.
- Le nom du serveur est celui du monde (32 caractères), sans description, message d'accueil, ni réglage de distance de vue/simulation.
- Il n'existe ni fichier de configuration, ni console administrative, ni liste blanche, ni journal de modération.

**I13 — État du joueur 0 confondu avec le monde. [V]**
`Meta` mélange monde et joueur 0 ; `Game::save` écrit `joueurs[0]` dans `Meta`. Les joueurs 1 à 3 ne sont pas sauvegardés. Un serveur dédié n'a pas de joueur 0 permanent. `App::heberger` écrit aussi `g.meta.pvp = self.pvp_hote` (2132), donc héberger un monde existant peut modifier son réglage PVP sauvegardé.

**I14 — `winit::keyboard::KeyCode` dans la simulation et le protocole. [V]**
`reseau.rs` (ligne 24), `game.rs` (23), `nef.rs` (17), `carnet.rs` (12), `inv.rs` (10), `input.rs` (3), `mobs.rs` (843, via `touches::nom`) utilisent `KeyCode` de winit. La simulation et les entrées ne sont pas exprimées en intentions neutres ; un serveur sans fenêtre dépendrait quand même des types de winit.

**I15 — Tests multijoueurs dépendants du rendu et manques ciblés. [V]**
- `coop` et `multi` exigent `App` et `Renderer` (`tests.rs` 1809-1840). Ils tournent sous Xvfb dans le job `fumee-robot` de la CI, pas dans `cargo test`.
- Aucun test pour : version de protocole différente, instantané périmé ou réordonné, perte de paquets, latence, reconnexion, redémarrage d'un serveur avec joueurs, refus par liste blanche, serveur sans GPU, conflit de modification sur le même bloc, deux joueurs sur le même coffre, limite de taille des messages.
- Aucun benchmark de simulation, de tick serveur, de réseau ou de sauvegarde. `--perf` (`tools.rs` 884-960) mesure une image complète du client solo (logique + dessin), pas le TPS ni le réseau.

**I16 — Noms de joueurs et quelques finitions. [V]**
- Le nom « Joueur » codé en dur (I6) ; sinon, un nom vide deviendrait « Joueur N ».
- Le menu pause de l'hôte n'affiche l'adresse que dans la pause ; il n'existe ni liste de serveurs, ni état en ligne, ni nombre de joueurs affiché, ni bouton « Ouvrir au multijoueur » pour un solo.
- Le serveur accepte uniquement `Bonjour` puis les messages du protocole ; aucune requête de statut (nom, joueurs, version) n'existe pour une liste de serveurs (seule la découverte LAN renvoie `AnnonceHote { nom, port }`).

### 3.3 Ce qui dépend du rendu, de l'audio ou de la fenêtre (inventaire)

| Dépendance | Modules / fonctions concernés |
|---|---|
| **GPU / wgpu** | `render.rs` (tout `Renderer`, `Arena`, pipelines), `main.rs` (surface), `app.rs` (`&mut Renderer` dans `tick`, `tick_chargement`, `garder_vue`, `coquille`), `game.rs` (`frame`, `drop_geo`, `hand`, `camera` via types de `render`), `nef.rs::nef_geo`, `carnet.rs::album_preparer` (`ui_patch`), `tools.rs`, `tests.rs` (`bot_reseau`). |
| **Types de rendu (simples données)** | `EV`, `EInst`, `UV`, `Camera`, `Frame`, `Sky` dans `render.rs` ; utilisés par `env.rs`, `ui.rs`, 14 modules de contenu, `models.rs`, `sculpt.rs`, `chant.rs`, `celeste.rs`, `equerre.rs`, etc. |
| **Fenêtre / winit** | `main.rs` (fenêtre, événements, curseur), `input.rs` (`KeyCode`), `touches.rs` (`Key`, `KeyCode`, `NamedKey`), `app.rs`, `game.rs`, `reseau.rs`, `nef.rs`, `inv.rs`, `carnet.rs`, `mobs.rs` (nom de touche). |
| **Interface 2D** | `ui.rs`, `font.rs`, `carte.rs`, `chargement.rs`, `inv.rs`, `carnet.rs`, `hameaux.rs` (`impl BagUi`), `app.rs` (menus, HUD). |
| **Audio / cpal** | `audio.rs` : `cpal` uniquement dans `Audio::open` ; `bank()` et `Mixer` sont du calcul pur. `app.rs` joue les `Sfx` et calcule `Mood` ; `mobs.rs::mood` renvoie un `audio::Mood`. |
| **Génération de ressources graphiques (CPU)** | `textures.rs`, `models.rs`, `sculpt.rs`, `mesh.rs`. |
| **Sans rendu ni audio** | `blocks.rs`, `items.rs`, `noise.rs`, `gen.rs`, `ruins.rs`, `save.rs`, `player.rs`, `joueur.rs`, `upnp.rs`, `reseau.rs` (types et sockets), `world.rs` (sauf `mesh`), `survie.rs` (sauf `Sfx` défini ici), `meteo.rs` (simulation), etc. Mais leurs imports transitifs tirent `render`/`winit`/`ui`. |

### 3.4 Ce qui peut être partagé entre client et serveur

- **Règles et types purs** : `blocks.rs`, `items.rs` (recettes, `Ing`, `craft`, `give`, `take`, `count`, `assainir_pile`, `max_stack`, `fuel`, `smelt`), `noise.rs`, `env.rs` (cycle du jour), `Sfx`, `Open`, `Furnace`, `Stack`.
- **Physique du joueur** : `player.rs` (`Player::step`, `sweep`, `raycast`, `phase_solid`) ne dépend que de `World` et de `blocks`. Extrayable derrière un petit trait d'accès au monde, puis réutilisable par le client pour la prédiction locale.
- **Monde et sauvegarde** : `world.rs` (colonnes, lumière), `gen.rs`, `ruins.rs`, `save.rs` (format de région, `Store`). Le serveur les possède ; le client peut garder le format de colonne pour son cache local et son maillage.
- **Protocole** : types de messages, trame, version, validation d'entrée.
- **Rendu** : uniquement `fanal-render` et la construction de la vue dans `fanal-client`.
- **Audio** : uniquement le client ; le serveur ne produit que des événements `Sfx` (déjà le cas).

### 3.5 Risques de duplication de logique (état actuel et cible)

- `Game` contient déjà deux boucles de pas fixe (`update` et `update_hote`) qui se ressemblent sans être identiques. À ne pas tripler avec une troisième boucle serveur.
- Les fonctions de géométrie (`*_geo`) sont dans les modules de règles : si on les copie côté client sans les déplacer, toute évolution de règle devra être répercutée deux fois.
- Les recettes et règles d'inventaire vivent dans `items.rs`, mais l'interface `inv.rs` refait des choix de placement, de priorité (coffre, fourneau) et de fabrication. En passant à des commandes serveur, ces règles doivent vivre une seule fois, côté `fanal-core`/`fanal-server`.
- Le raisonnement « monde chargé autour de `pl.pos` » est répété dans `update`, `update_invite`, `stream`, `random_ticks`, `blocs_modifies`, `mobs_step`. La notion de ticket par joueur doit être unique et partagée.
- Le futur client solo (serveur intégré) et le client réseau ne doivent pas avoir deux codes de session : une seule interface côté client (`SessionLocale` / `SessionDistante`), même protocole logique.

---

## 4. Hypothèses restant à confirmer

| # | Hypothèse | Comment la vérifier |
|---|---|---|
| H1 | Taille d'un `EtatReseau` JSON en jeu réel (taille typique et pire cas : 4 joueurs, 64 mobs, 96 objets, inventaires pleins) et débit par client à 10/20/30/60 Hz. | Banc de mesure : construire un état représentatif, sérialiser, rapporter octets et ms. |
| H2 | Coût CPU d'un pas de simulation à 120 Hz pour 1 à 4 joueurs, et effet des deux accumulateurs imbriqués. | Micro-bench sans GPU de `update`, `update_hote`, `pas_distant` ; profilage par sous-système. |
| H3 | Débit d'entrées réel : un paquet par image à 60/144/240 FPS (octets/s, paquets/s, coût de fusion côté hôte). | Compter les messages émis/reçus dans un banc réseau en boucle locale. |
| H4 | Part réelle du maillage et de la génération dans le temps de chargement et dans la charge des ouvriers. | Instrumenter `World::stream`, `Job::Gen`, `Job::Light`, `Job::Mesh`. |
| H5 | Durée de `Game::save` / `world.save_all` selon le nombre de colonnes modifiées ; pic de latence ressenti par les invités si elle bloque la boucle. | Chronométrer `save()` dans un banc, avec 0/100/1000 colonnes modifiées. |
| H6 | Croissance réelle de la mémoire d'un invité (colonnes modifiées déchargées conservées par `Store` sans dossier). | Mesurer la RSS d'un invité qui explore longtemps un monde modifié. |
| H7 | Taille de `Bienvenue` (Meta + `blocs_modifies`) sur un grand monde ; risque de gel à l'accueil. | Générer un monde avec beaucoup de modifications, mesurer la construction et la trame. |
| H8 | Effet réel de l'ordre/retard des paquets sur Internet (UDP et repli TCP mélangés) et fréquence des régressions visibles. | Simulateur de latence/perte avec le banc réseau. |
| H9 | Coût de `serde_json` à la sérialisation d'un instantané dans le fil serveur et au parsing chez l'invité. | Chronométrer `to_vec` et `from_slice` sur des tailles réelles. |
| H10 | Comportement sur deux machines physiques (Windows, box avec et sans UPnP, pare-feu, CGNAT). | Essais réels : hors du bac à sable. |
| H11 | Le 120 Hz de la physique est-il nécessaire au ressenti, ou 60/30 Hz suffisent-ils ? | Matrice de fréquences avec le banc, plus les scénarios robot pour vérifier les distances et sauts. |
| H12 | Un client peut-il réellement abuser d'`EtatLocalInvite` (objets donnés, coffre modifié) ? | Test d'intégration avec un client brut qui envoie un `EtatLocalInvite` forgé. |
| H13 | Compatibilité des anciens `monde.json` avec un futur format additif. | Jeu de fichiers de référence (v1.4, v1.6) relu par les tests. |

---

## 5. Architecture cible adaptée à Fanal

Le découpage suit les six responsabilités demandées. Il reprend les noms de modules actuels et ne renomme pas les types de jeu sans nécessité : `Game` peut rester le nom du type de simulation dans `fanal-server`, `Joueur`, `World`, `Meta`, `Store`, `EntreeJoueur` et `EtatReseau` gardent leur nom.

### 5.1 Les crates

| Crate | Responsabilité | Contenu (modules actuels ou nouveaux) | Ne doit jamais dépendre de |
|---|---|---|---|
| **`fanal-core`** | Types et règles communs, sans entrées/sorties. | `blocks`, `items` (Stack, recettes, `assainir_pile`, `craft`, `give`, `take`, `count`), `noise`, `env` (+ type `Sky` sorti de `render`), `Sfx`, `Open`, `Furnace`, constantes (`DT_PHYSIQUE` = 1/120, limites), `Intention`/`Touche` (entrées neutres, remplace `winit::KeyCode` hors fenêtre), `physique` (`player.rs` derrière un trait `MondeVoxel` : `get`, `loaded`, `block_light`, `sky_light`). | `World`, `wgpu`, `winit`, `cpal`, `serde_json` (sauf types sérialisables). |
| **`fanal-world`** | Chunks, génération, persistance. | `world` (colonnes, lumière, ouvriers `Gen`/`Light` uniquement), `gen`, `ruins`, `save` (`Store`, régions `FANALRG1`, écriture atomique), `Meta`/`MetaMonde`, `tickets` (nouveau : rayons par joueur). | rendu, interface, réseau, audio. |
| **`fanal-protocol`** | Messages, trame, version, limites. | Types extraits de `reseau.rs` : `EntreeJoueur`, `BlocReseau`, `PanneauReseau`, `ConteneurReseau`, `EtatLocalInvite`, `EtatJoueur`, `EtatReseau`, `MessageHote`, `MessageInvite`, `Bonjour` (+ `proto`, `uuid`, `version_jeu`), `AnnonceHote` enrichie. Nouveaux : messages de statut, de chunks, de commandes, de deltas. `VERSION_PROTOCOLE`, encodage/décodage, bornes. | simulation, `Game`, `World`, rendu. |
| **`fanal-server`** | Simulation autoritaire, sans rendu. | Simulation : `Game` (partie règles), `joueur`, `survie`, `mobs`, `leviathan`, `barque`, `nef`, `optique`, `chant`, `meteo`, `hameaux` (règles), `equerre`, `truelle`, `phares`, `retour`, `celeste`, `gobe`. Nouveaux : `serveur` (boucle de tick, sessions, TPS), `tickets` (chargement par joueur), `persistance` (sauvegarde planifiée, fichiers joueurs), `reseau` (serveur TCP/UDP, remplace `Hote` et l'orchestration de `App`), `upnp` (optionnel), `config` (TOML), `console`, `permissions` (rôles, liste blanche, bannissements). | `fanal-render`, `fanal-client`, `wgpu`, `winit`, `cpal`, `ui`. |
| **`fanal-client`** | Application graphique, interface, session, prédiction. | `app`, `input`, `touches`, `ui`, `font`, `chargement`, `carte`, `inv` (interface), `carnet` (interface + album), `hameaux` (interface de troc), `album`, `audio`, `reseau` client (`Invite` adapté), `session` (locale ou distante), `prediction`, `interpolation`, `etat_vue`, `geo` (toutes les fonctions `*_geo`, `frame`, `camera`, `hand`, `drop_geo`), `liste_serveurs`. | — (c'est le sommet applicatif). |
| **`fanal-render`** | Rendu et ressources graphiques. | `render`, shaders WSGL, `textures`, `models`, `sculpt`, `mesh` (construction CPU des maillages et types de sommets), `EV`, `EInst`, `Frame`, `Camera`, `UV`. | `fanal-server`, `winit`, `cpal`, règles de jeu. |

Le binaire racine `fanal` (`src/main.rs`) devient mince : il assemble `fanal-client` et, pour le solo et le LAN, `fanal-server` en bibliothèque. Le binaire `FanalServer` est fourni par la crate `fanal-server` (cible `[[bin]] name = "fanal-server"`).

Notes d'adaptation :

- `mesh.rs` quitte `World`. `World` ne garde que `Gen` et `Light` ; le client demande les maillages (et les tuiles lointaines) avec ses propres files. C'est ce qui permet au serveur de ne jamais mailler.
- `player.rs` peut rester dans `fanal-server` dans un premier temps, puis passer dans `fanal-core` quand la prédiction client sera faite. Le trait `MondeVoxel` évite de dupliquer `Player::step`.
- Les `impl Game` dispersés ne posent pas de problème tant qu'ils restent dans `fanal-server`. Seules les fonctions `*_geo`, l'interface et l'audio partent dans `fanal-client`.
- Les noms de modules actuels sont conservés : `survie.rs`, `mobs.rs`, etc. Un `git mv` par lot suffit.

### 5.2 Garantie « serveur sans fenêtre, sans GPU, sans audio »

- **Compilation** : `fanal-server` ne dépend ni de `fanal-render`, ni de `fanal-client`, ni de `wgpu`, `winit`, `cpal`. La règle se vérifie en CI par `cargo tree -p fanal-server` (aucun de ces noms) et par une compilation sur une image Linux sans `libasound2-dev`, sans X11 ni Wayland.
- **Exécution** : `FanalServer` ne crée aucun `EventLoop`, aucune surface, aucun `Renderer`, aucun `cpal::Stream`. Son point d'entrée lit la configuration, ouvre le monde, lance la boucle de tick et la console, puis attend un signal d'arrêt.
- **Test de fumée** : lancer `fanal-server --config <fichier> --check` sans `DISPLAY`, sans `WAYLAND_DISPLAY`, sans carte son, et vérifier qu'il répond ; puis le lancer pour de vrai sur un port éphémère et connecter un client de test sans interface.
- **Audio** : le serveur ne fait que produire des `Sfx` dans les instantanés ; il ne synthétise rien. `audio.rs` reste dans `fanal-client`.

### 5.3 Autorité du serveur et fluidité du client

| Domaine | Aujourd'hui (vérifié) | Cible |
|---|---|---|
| Position et état des joueurs | Hôte autoritaire ; invité sans prédiction. | Serveur autoritaire. Le client envoie des `Intention` (déplacement, regard, actions), plafonnées au rythme du tick. Le client prédit son propre déplacement avec `fanal-core::physique`, garde les intentions non acquittées et corrige à l'acquittement. Les autres joueurs sont interpolés. |
| Blocs | Hôte autoritaire ; journal → `Bloc`/`Blocs` ; accueil par `blocs_modifies`. | Serveur autoritaire. Le serveur envoie les chunks autour de chaque joueur et les changements de blocs avec un numéro de révision de colonne. Le client applique ; une pose prédite est annulée si le serveur la refuse. |
| Entités | Hôte simule ; cibles = joueur hôte ; liste de 64 mobs proches de n'importe quel joueur. | Serveur simule ; cibles = joueur actif le plus pertinent ; envoi filtré par joueur (distance de simulation). |
| Inventaires | Hôte simule les actions ; mais le client envoie son sac complet et l'hôte le valide seulement sur la forme. | Commandes serveur : `Deplacer`, `Deposer`, `Prendre`, `Fabriquer`, `Equiper`, `Jeter`, `Manger`… Le serveur vérifie coût, place, portée et refait l'opération. Le client n'envoie jamais un sac complet. |
| Conteneurs | Le contenu est dans les instantanés ; l'invité modifie le conteneur ouvert localement et envoie le conteneur complet. | Le serveur tient le contenu et un numéro de révision par conteneur. Ouverture/fermeture explicites. Modifications par commandes ; tous les joueurs qui regardent le même conteneur reçoivent la mise à jour. |
| Objets au sol | Hôte simule et ramasse pour chaque joueur actif. | Identique, côté serveur ; envoi filtré par distance et par joueur. |
| Santé, mort, renaissance | Hôte autoritaire ; demande `renaitre` répétée 0,8 s. | Serveur autoritaire ; commande `Renaître` acquittée. Règles de mort définitive respectées. |
| Temps et météo | Hôte avance ; invité reçoit `temps` et fait tourner sa météo locale. | Serveur autoritaire pour l'heure ; la météo visuelle reste calculée à partir de la graine et de l'heure si elle est déterministe, sinon le serveur envoie l'état. |
| Sauvegardes | Hôte seul, toutes les 60 s, synchrone ; joueur 0 seulement. | Serveur seul ; planificateur de sauvegarde (intervalle configurable, asynchrone ou hors tick), joueurs réseau dans `joueurs/<uuid>.json`, arrêt propre avec sauvegarde. |
| Permissions | Aucune. | Rôles : console (tout), opérateur (`op`), joueur. Liste blanche, bannissements, commandes réservées. Vérifiées côté serveur, jamais côté client. |

**Fluidité du client (à prévoir, sans promesse de gain avant mesure) :**

- **Interpolation** : le client garde un petit tampon des derniers instantanés horodatés par `tick` et affiche les entités distantes avec un retard d'un tick environ (par exemple 50 à 100 ms). Il extrapole brièvement (100 à 150 ms) si un instantané manque. Les champs `prev`/`pos` existent déjà.
- **Prédiction locale** : le client applique ses propres intentions avec la même physique que le serveur et stocke les intentions non acquittées. À chaque instantané, il compare la position autoritaire au tick acquitté ; en cas d'écart, il applique une correction douce ou replace puis rejoue les intentions non acquittées.
- **Réconciliation** : le serveur ajoute à chaque instantané le dernier `seq` d'intention appliqué (distinct de `seq_invite` qui concerne l'état local). Le client jette les intentions acquittées.
- **Blocs et inventaires** : pas de prédiction au départ (on affiche le résultat validé) ; plus tard, pose optimiste avec annulation si refus.
- **Rythme d'envoi** : une intention par tick serveur (20 à 30 par seconde), en fusionnant les impulsions entre deux envois avec `fusionner`, au lieu d'un paquet par image.

### 5.4 Réseau cible

On **conserve** : TCP + UDP sur le même port, la trame `[longueur u32][charge]`, TCP pour le fiable, UDP pour le fréquent, l'adresse UDP apprise, UPnP, le repli TCP automatique, le filtrage par source, le dédoublonnage par `seq`, la bascule des instantanés lourds vers TCP, les contrôles de forme.

On **ajoute ou change** :

| Sujet | État actuel | Cible |
|---|---|---|
| Version | Absente. | `VERSION_PROTOCOLE` dans `Bonjour` et dans les annonces ; refus explicite en français : « Version du protocole incompatible (serveur X, client Y). » ; `version_jeu` informative. |
| Séquences | `seq` par entrée ; `seq_invite` pour l'état local. | Ajouter `tick` serveur aux instantanés et `dernier_seq_entree` par joueur (acquittement des intentions). Comparaison circulaire (comme `entree_plus_recente`). |
| Messages obsolètes | Non filtrés. | Le client ignore tout instantané dont `tick` est antérieur ou égal au dernier appliqué (UDP et TCP de repli confondus). |
| Pertes | UDP non fiable ; repli TCP après 0,8 s sans instantané. | Instantanés perdus : l'interpolation compense ; au-delà d'un seuil, le client demande un instantané complet (`DemandeEtat`). Entrées perdues : la dernière intention complète remplace les précédentes ; les impulsions sont fusionnées. |
| Taille | Trame max 16 Mio ; seuil UDP 60 000 octets ; JSON complet. | Plafonds par type de message ; rejet propre avant allocation excessive ; compression zlib (déjà présente via `flate2`) pour les gros messages fiables (chunks, accueil) ; mesure obligatoire avant de choisir un encodage binaire. |
| Délais de connexion | TCP 3 s ; pas de délai de handshake. | Délai de handshake (par exemple 10 s), plafond de connexions en attente, délai de lecture après connexion. |
| Reconnexion | Aucune. | Jeton de session (UUID client + secret), délai de grâce, reprise des données du joueur, message clair sinon. |
| Synchronisation initiale | `Bienvenue` = `Meta` complet + `blocs_modifies` ; chunks générés par le client avec la graine. | Résumé du monde, point d'apparition, puis chunks autour du joueur (priorité par distance, compression, révision). La graine reste un secours pour le solo intégré. |
| Synchronisation différentielle | Aucune. | Deltas par instantané avec `base_tick` et retour à un état complet si la base est trop ancienne. Envoi d'inventaire seulement quand il change ; listes globales seulement sur changement (compteurs de révision). |
| Chunks pertinents uniquement | Le client génère tout ; l'hôte n'envoie que les blocs modifiés. | Tickets par joueur : vue (`distance_vue`), simulation (`distance_simulation`). Envoi des colonnes/sections dans le rayon de vue, déchargement à distance. |
| Blocs | `Bloc`/`Blocs` du journal, sans révision. | `BlocModifie { x, y, z, état, révision }` ; le client garde la dernière révision par colonne ; les modifications d'un chunk non chargé attendent ou arrivent avec le chunk. |
| Validation des inventaires | Structurelle seulement (`EtatLocalInvite`). | Commandes transactionnelles validées par le serveur ; le client ne peut pas s'attribuer d'objets. |
| Consommation réseau | Inconnue. | Mesurée par client : octets/s montants et descendants, paquets/s, taille des instantanés, avec budget validé par test. |
| Client défectueux | Ignoré ou fermé partiellement. | Limiteur de débit par client, plafond de messages en attente, journal des infractions, fermeture avec raison en français, aucune panique sur entrée invalide. |

**Tests avec latence, perte et déconnexions simulées** : introduire une couche `TransportSimule` (ou un proxy local) qui enveloppe les sockets ou la boucle serveur et applique un profil : délai fixe + gigue, perte x %, duplication y %, réordonnancement, coupure puis retour. Le même banc sert au protocole actuel et au futur serveur. On vérifie : convergence vers le même état, pas de double application d'une intention, pas de régression visuelle sous 150 ms de latence et 3 % de perte, reprise après coupure. Ces tests tournent sans GPU et sans interface.

### 5.5 Modes de fonctionnement et format de sauvegarde

Les trois modes utilisent le même type `Serveur` de `fanal-server` :

| Mode | Composition | Réseau | Sauvegarde |
|---|---|---|---|
| Solo avec serveur intégré | Binaire `fanal` : `fanal-client` + `Serveur` en mémoire dans le même processus. | Aucune socket. | Même `Store` + `monde.json` que maintenant. |
| Monde solo ouvert au LAN | Même `Serveur`, avec la façade réseau TCP/UDP activée (bouton « Ouvrir au multijoueur » dans la pause). | Écoute sur `0.0.0.0:port` ; UPnP en option. | Même monde que le solo, sans conversion. |
| `FanalServer` | Binaire sans interface : `fanal-server`, configuration TOML, console, pas de client. | Écoute TCP/UDP ; UPnP désactivé par défaut, activable. | Même format de monde ; joueurs dans `joueurs/`. |

**Format de sauvegarde partagé (proposition additive, compatible avec l'existant) :**

- Le format des régions `FANALRG1` ne change pas.
- `monde.json` reste **inchangé** : il contient le monde et le joueur 0 (solo ou propriétaire). Les versions antérieures continuent de lire les mondes solo.
- Nouveau dossier `joueurs/<uuid>.json` dans le dossier du monde, pour les joueurs réseau (invités et joueurs d'un serveur dédié) : identité, nom, position, orientation, sac, équipement, santé, faim, souffle, morts, statistiques. Écriture atomique et `.bak` comme le reste.
- Un serveur dédié utilise `monde.json` pour les métadonnées du monde (sans joueur 0) et `joueurs/` pour tous les joueurs. À l'ouverture d'un monde solo hébergé, le joueur 0 reste le propriétaire ; les invités sont dans `joueurs/`.
- `Meta.pvp` et les options de monde restent dans `monde.json`. Règle de priorité à fixer : les options de monde (créatif, paisible, difficile, encre, jours courts, mort définitive, sans ruines) sont fixées à la création ; le serveur refuse ou signale une configuration TOML contradictoire. `pvp` reste modifiable par le serveur (et par l'écran Héberger pour le LAN), sans écraser silencieusement le monde.

### 5.6 Configuration TOML et console administrative

Fichier `fanal-server.toml` (à côté de l'exécutable ou passé par `--config`). Exemple :

```toml
[serveur]
nom = "Le phare de Fanal"
description = "Serveur détendu, PvP interdit"
port = 7777
max_joueurs = 4
message_bienvenue = "Bienvenue sur le phare !"
distance_vue = 11          # en chunks
distance_simulation = 8    # en chunks
sauvegarde_auto = 300      # secondes ; 0 = manuelle
liste_blanche = true
upnp = false
version_min = "1.6.0"      # version de jeu acceptée au minimum (information + refus)

[jeu]
mode = "survie"            # survie | creatif (nouveau monde uniquement)
difficulte = "normale"     # paisible | normale | difficile (nouveau monde uniquement)
pvp = false
```

- Aucune dépendance TOML n'existe aujourd'hui. Deux choix : un lecteur TOML minimal écrit à la main (sections, clés, chaînes, entiers, booléens, tableaux de chaînes, commentaires) avec tests ; ou l'ajout de la crate `toml` après accord. Le plan privilégie le lecteur minimal pour respecter la règle « aucune dépendance nouvelle ».
- Validation stricte : port entre 1 et 65535 (ou 0 pour essai), `max_joueurs` dans [1, 4] tant que `MAX_JOUEURS` reste 4, distances bornées, valeurs inconnues signalées, erreurs en français, code de sortie non nul avec `--check`.
- Liste blanche et opérateurs : `liste-blanche.json`, `operateurs.json` (UUID ou nom, normalisés), ou sections dédiées du même dossier. Bannissements avec échéance dans `bannis.json`.
- **Console** (entrée standard, un fil dédié qui pousse des commandes dans une file lue par la boucle serveur) : `aide`, `statut` (TPS, joueurs, mémoire), `liste`, `dire <message>`, `expulser <joueur>`, `bannir <joueur> [durée]`, `pardon <joueur>`, `op <joueur>`, `deop <joueur>`, `liste-blanche ajouter|retirer|liste <joueur>`, `sauvegarder`, `arreter`. Chaque commande a un test unitaire de lecture ; les droits sont vérifiés.
- **Gestion des versions** : `VERSION_PROTOCOLE` pour la compatibilité binaire ; `version_jeu` (lue dans `Cargo.toml`) pour l'information et l'annonce ; `version_min` facultative. Le serveur annonce sa version dans la réponse de statut ; le client refuse une version de protocole différente avec un message clair.

### 5.7 Performances : mesurer avant de changer

**État actuel [V]** : `DT = 1/120` (`player.rs`), hôte qui rattrape jusqu'à 12 pas par image (`update_hote`), instantané toutes les 0,033 s, boucle hôte dépendante des images du client, aucune métrique TPS, aucun benchmark serveur. `--perf` (`tools.rs` 884) chronomètre une image complète (logique + dessin) du client solo, sans séparer simulation, génération, maillage, réseau, rendu, ni sans GPU distinct.

**Aucune optimisation n'est proposée ici.** Le plan de mesure précède toute modification de fréquence ou de format.

Bancs à créer (lot P2), exécutables sans GPU sauf le banc de rendu :

1. **Simulation** : monde plat ou normal, 1 à 4 joueurs, 2 000 pas ; mesurer `update`, `update_hote`, `pas_distant` (médiane, 95e, 99e, max) et par sous-système (`world.stream`, `flush_edits`, `survive`, `mobs_step`, `drops_step`, `act`, `haut`). Sortie : ms par pas et pas par seconde tenables.
2. **Réseau** : construire des états représentatifs (1 et 4 joueurs, 0 puis 64 mobs, 0 puis 96 objets, sacs pleins, toutes les listes remplies), sérialiser/désérialiser, rapporter la taille JSON, la taille par groupe de champs, les ms, puis le débit par client à 10/20/30/60 instantanés par seconde et le débit d'entrées à 30/60/144/240 images par seconde.
3. **Génération et lumière** : ms par colonne pour `Gen` et `Light`, mise à l'échelle de 2 à 12 ouvriers.
4. **Maillage** : ms par section (`mesh::build`) et taille mémoire de `world.meshes` si personne ne consomme.
5. **Sauvegarde** : durée de `Game::save` pour 0, 100, 1 000 colonnes modifiées ; pic sur un tick de serveur.
6. **Bout en bout LAN** : 1 hôte + 3 invités en boucle locale, avec `TransportSimule` (0 ms puis 50/100/150 ms de latence, 0 puis 3 % de perte) ; mesurer TPS, durée de tick, bande passante par client, CPU, RAM, FPS client (séparément), latence d'affichage.

Matrice à comparer, seulement après ces mesures : fréquence de physique 120 / 60 / 30 / 20 Hz × fréquence d'instantané 30 / 20 / 15 / 10 Hz ; et découplage recommandé entre **tick serveur** (par exemple 20 ou 30 Hz) et **sous-pas de physique** (plusieurs sous-pas par tick si 120 Hz reste nécessaire). Ne jamais confondre FPS du client et TPS du serveur : le TPS se mesure par `duree_tick` et par le nombre de ticks exécutés par seconde sur le serveur, pas par les images affichées. Les résultats seront consignés dans un fichier versionné (commit, processeur, système, options de compilation) pour être reproductibles.

### 5.8 Interface multijoueur cible

- **Écran « Multijoueur »** : entrées « Liste des serveurs », « Connexion directe », « Chercher sur le réseau local », « Créer un serveur / Ouvrir au LAN ».
- **Liste de serveurs enregistrés** : fichier `serveurs.json` à côté des réglages (`save::root()`), avec nom, adresse, port, description facultative. Ajout, modification, suppression, actualisation. Chaque ligne affiche : nom, adresse, état (en ligne / hors ligne / version incompatible), joueurs (n/max), ping ou délai, message d'accueil court.
- **Statut** : nouveau message de protocole `Statut { nom, description, joueurs, max, version_proto, version_jeu, motd }`, demandé en UDP avec délai court (par exemple 800 ms) et relancé par le bouton « Actualiser ». Sans réponse : « hors ligne ».
- **LAN** : `chercher_hotes` renvoie en plus le statut ; « Chercher » remplit la liste ou le champ de connexion directe.
- **Connexion directe** : bouton « Connexion directe » depuis le menu ou la liste ; saisie de l'adresse ; `normaliser_adresse` existant ; messages d'erreur en français.
- **Messages d'erreur** : « Adresse vide. Exemple : 192.168.1.20:7777. », « Adresse invalide : … », « Connexion refusée. », « Délai dépassé. », « Version du protocole incompatible (serveur X, client Y). », « Serveur complet (4/4). », « Vous n'êtes pas sur la liste blanche. », « Vous êtes banni jusqu'à … », « Connexion perdue. », « L'hôte a fermé la partie. », « Aucun hôte trouvé sur le réseau local. ».
- **Menu pause en solo** : bouton « Ouvrir au multijoueur ». Il active le serveur intégré et la façade réseau, affiche l'adresse locale et publique comme aujourd'hui, puis propose « Fermer au multijoueur ». En LAN et en serveur dédié, le bouton n'est pas affiché. Créer le serveur en pause ne recharge pas le monde.
- **Robots** : nouveaux écrans `serveurs`, `connexion` dans `--menu --ecran …` ; tests de `serveurs.json` (ajout, modification, suppression, adresse invalide, fichier abîmé).

---

## 6. Schéma des dépendances

### 6.1 Actuel (simplifié)

```
                      ┌──────────────────────────────────────────┐
                      │            binaire fanal                 │
                      └────────────────────┬─────────────────────┘
                                           │
                    ┌──────────────────────┼──────────────────────────┐
                    ▼                      ▼                          ▼
                 main.rs (winit) ◄──────► app.rs ──────► ui.rs ─────► render::UV
                                           │
              ┌────────────────────────────┼───────────────────────────────┐
              ▼                            ▼                               ▼
        game.rs (simulation,          Renderer (wgpu)                 Audio (cpal)
        vue, état réseau) ◄────────►  Frame, EV, EInst, Camera
           │  ▲    │  ▲
           │  │    │  └─────────────── reseau.rs (Hote/Invite) ◄── winit::KeyCode
           │  │    │                       │  ▲
           │  │    │                       ▼  │
           ▼  │    ▼                    upnp.rs
        world.rs │  modules de contenu (survie, mobs, leviathan, nef, meteo, hameaux,
           │     │  barque, optique, chant, equerre, truelle, phares, retour, celeste, gobe)
           │     │      │
           │     │      ├─► render::{EV,EInst} (fonctions *_geo)
           │     │      ├─► inv::BagUi / ui::* (carnet, hameaux)
           │     │      ├─► models, textures, sculpt
           │     │      └─► winit::KeyCode
           ▼     │
      gen, mesh, save::Store ◄── world.rs (mesh::MeshOut, Job::Mesh / Far)
```

Cycles vérifiés dans le code actuel : `game` ↔ `reseau` (`game.rs` importe `reseau::*` ; `reseau.rs` importe `game::Meta` et appelle `Game::etat_reseau`) ; `nef` ↔ `reseau` (`nef.rs` importe `reseau::RoleJeu` ; `reseau.rs` importe `nef::NefS`) ; `mobs` → `reseau::MobReseau` ; `game` → `world` et `world` ne dépend pas de `game` ; `audio` → `mobs` (pour `Mood`) ; `inv` ↔ `app` (`app::slot`). Ces cycles sont acceptés dans une crate unique, mais interdisent une découpe directe en crates sans déplacer d'abord les types partagés.

### 6.2 Cible

```
                         ┌────────────────┐
                         │   fanal-core   │  blocks, items, Stack, recettes, Sfx,
                         │  (sans E/S)    │  Env/Sky, Touche/Intention, physique joueur
                         └───▲────────▲───┘
                             │        │
              ┌──────────────┘        └───────────────┐
              │                                       │
     ┌────────┴─────────┐                   ┌─────────┴────────┐
     │   fanal-world    │                   │ fanal-protocol   │
     │ chunks, gen,     │                   │ messages, trame, │
     │ lumière, save,   │                   │ version, limites │
     │ Store, tickets   │                   └────┬────────┬────┘
     └───▲─────────▲────┘                        │        │
         │         │                             │        │
         │    ┌────┴─────────────────────────────┴──┐     │
         │    │            fanal-server             │     │
         │    │ simulation autoritaire, serveur TCP/│     │
         │    │ UDP, config TOML, console, droits,  │     │
         │    │ persistance, ticket de chunks       │     │
         │    │  (binaire FanalServer, sans rendu)  │     │
         │    └────▲───────────────────────▲────────┘     │
         │         │ (intégré en solo/LAN) │              │
         │         │                       │              │
         │    ┌────┴───────────────────────┴──────────────┴────┐
         │    │                 fanal-client                    │
         │    │ app, menus, ui, audio, session, prédiction,    │
         │    │ interpolation, géométrie de vue, serveurs.json,│
         │    │ sockets client                                 │
         │    └───────────────────────▲────────────────────────┘
         │                            │
         │                   ┌────────┴─────────┐
         └───────────────────┤   fanal-render   │  wgpu, shaders, textures, modèles,
                             │                  │  mesh CPU, EV/EInst/Frame/Camera
                             └──────────────────┘

     Binaire racine `fanal` = fanal-client + fanal-server (solo et LAN).
     Binaire `fanal-server`  = fanal-server seul.
     `launcher` : inchangé, indépendant.
```

Règles de dépendance à vérifier en CI :

- `fanal-server` n'atteint jamais `wgpu`, `winit`, `cpal`, `fanal-render`, `fanal-client`.
- `fanal-core` n'atteint ni `std::net`, ni `wgpu`, ni `winit`, ni `cpal`, ni le disque.
- `fanal-world` n'atteint ni le réseau, ni le rendu, ni l'interface.
- `fanal-render` n'atteint pas `fanal-server`.
- Aucun cycle entre crates.

---

## 7. Plan de migration détaillé

Chaque lot est petit, compilable, réversible (un commit ou une petite série), et se termine par : formatage, Clippy (avec et sans `robot`), tests unitaires, tests du launcher, et selon le lot les scénarios robot. Le code `robot` et les scénarios existants restent verts à chaque lot.

| Lot | Contenu | Fichiers principaux | Tests / critères de sortie | Risque |
|---|---|---|---|---|
| **P0** | Cet audit. | `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` | Revue. | Nul. |
| **P1** | **Protocole versionné et instantanés ordonnés** (détail en section 10). | `reseau.rs`, `docs/ARCHITECTURE.md`, tests | Version incompatible refusée avec message ; instantané plus ancien ignoré ; tests existants verts. | Faible. |
| **P2** | **Bancs de mesure de référence** sans GPU : simulation, taille/sérialisation des instantanés, génération/lumière, sauvegarde, simulation de latence/perte. | nouveau module de banc sous `robot` ou cible de test dédiée, `docs/PERF.md` | Sorties chiffrées reproductibles, enregistrées avec commit/processeur/options. Aucun comportement changé. | Faible. |
| **P3** | **Passage en bibliothèque** : `src/lib.rs` + `src/main.rs` mince ; modules exposés ; `robot` reste sur le binaire `fanal`. | `Cargo.toml`, `src/lib.rs`, `src/main.rs` | Mêmes tests, mêmes scénarios, binaires identiques. | Faible. |
| **P4** | **Extraction `fanal-core`** : `blocks`, `items`, `noise`, `env` (+ `Sky`), `Sfx`, `Open`, `Furnace`, constantes, `Touche`/`Intention`, physique derrière `MondeVoxel`. Ré-exports temporaires dans la crate racine pour ne pas toucher tous les imports. | nouveaux `crates/fanal-core/*`, `src/lib.rs` | Tests `items`/`blocks` existants + tests de recettes + test de lecture d'un vieux `monde.json`. Aucune dépendance graphique. | Moyen (toucher à `items`/`blocks` très utilisés). |
| **P5** | **Extraction `fanal-world`** : `world`, `gen`, `ruins`, `save` ; **sortir le maillage de `World`** (files `Mesh`/`Far` déplacées côté client) ; nombre d'ouvriers paramétrable ; `Store` lecture seule sans accumulation mémoire pour l'invité. | `crates/fanal-world/*`, `game.rs`, `mesh.rs` | Tests `save.rs` et `world.rs` existants + test « aucun travail de maillage demandé sans client » + test du nombre d'ouvriers. Scénarios `base`, `coop`. | Moyen à élevé (streaming partagé). |
| **P6** | **Extraction `fanal-protocol`** : types de messages, trame, version, validation ; casser les cycles `game` ↔ `reseau`, `nef` ↔ `reseau`, `mobs` → `reseau` (conversions `vers_reseau`/`depuis_reseau` déplacées côté serveur ou client). | `crates/fanal-protocol/*`, `reseau.rs` | Aller-retour de chaque message, refus des trames invalides, tests réseau existants. | Moyen. |
| **P7** | **Sortir la vue et l'interface de `Game`** en trois sous-lots : 7a géométrie (`frame`, `camera`, `*_geo`, `hand`, `drop_geo`) vers le client ; 7b interface (`BagUi`, `carnet`, `hameaux`, `carte`, `chargement`) vers le client et remplacement des écritures directes par des **commandes** appliquées par la simulation ; 7c `Mood` audio calculé côté client. | 15 modules de contenu, `inv.rs`, `carnet.rs`, `hameaux.rs`, `carte.rs`, `app.rs`, `game.rs` | Scénarios `coop`, `multi`, `contenu`, `base`, `nef` verts ; nouveaux tests de commandes d'inventaire (déplacement, fabrication, coffre, fourneau, troc). | Élevé (le plus large) ; découper en commits. |
| **P8** | **`fanal-server`** : boucle autoritaire sans rendu, sessions, ticks, TPS, tickets de chunks par joueur, envoi de chunks, sauvegarde planifiée, fichiers `joueurs/<uuid>.json`, configuration TOML, console, liste blanche, opérateurs, bannissements, arrêt propre. Binaire `FanalServer`. | `crates/fanal-server/*`, `src/main.rs` | Tests sans GPU : connexion, déconnexion, blocs, conflits, inventaires, conteneurs, mort/renaissance, sauvegarde/redémarrage, plusieurs joueurs, versions différentes, liste blanche, config, console, absence de `wgpu`/`winit`/`cpal` dans `cargo tree`. | Élevé. |
| **P9** | **`fanal-client` et `fanal-render`** : session locale (serveur intégré) ou distante (TCP/UDP), prédiction/interpolation/réconciliation, interface liste de serveurs, connexion directe, statut en ligne, bouton « Ouvrir au multijoueur ». | `crates/fanal-client/*`, `crates/fanal-render/*`, `src/main.rs` | Scénarios robot existants + nouveaux scénarios interface serveurs et connexion ; test solo identique ; test deux processus. | Élevé. |
| **P10** | **Réseau avancé et réglages fins** : deltas d'instantanés, compression des chunks, plafonds de fréquence, limites par client, reconnexion, tests de latence/perte, choix des fréquences après mesures, encodage compact si les mesures le justifient. | `fanal-protocol`, `fanal-server`, `fanal-client`, bancs | Campagne de mesures avant/après, tests de robustesse, budget de bande passante. | Moyen, piloté par les chiffres. |

Ordre de dépendance : P1 et P2 peuvent être faits dans n'importe quel ordre ; P3 → P4 → P5 → P6 → P7 → P8 → P9 → P10. P1 peut être livré tout de suite, avant le découpage.

---

## 8. Risques de régression

| Risque | Pourquoi | Réduction |
|---|---|---|
| Casser les sauvegardes existantes | `Meta` mélange monde et joueur 0 ; `monde.json` et `FANALRG1` sont lus par les versions publiées. | Format additif (`joueurs/`), tests avec des fichiers de référence, `.bak` conservé, aucune modification du codec de région. |
| Casser le solo en le faisant passer par un serveur intégré | Le solo utilise aujourd'hui `Game::update` directement ; un détour asynchrone changerait le ressenti et les tests. | Garder `Game::update` comme cœur ; le mode solo appelle le même `Serveur` en mémoire sur le fil principal ; tests de comparaison avant/après. |
| Changer le rythme de simulation sans le vouloir | Deux accumulateurs imbriqués ; le passage à un tick serveur 20/30 Hz modifie la cadence des systèmes non physiques. | Mesurer d'abord (P2) ; séparer tick serveur et sous-pas physique ; scénarios robot et tests de distances ; ne changer `DT` que sur preuves chiffrées. |
| Perdre des interactions en déplaçant l'interface | `inv.rs`, `carnet.rs`, `hameaux.rs` modifient directement l'état (sac, coffres, fourneaux, troc). | Commandes explicites avec tests unitaires ; scénarios `contenu`, `multi` et `coop` rejoués après chaque sous-lot. |
| Introduire une faille ou un crash avec un mauvais client | Nouveaux messages, deltas, commandes. | Validation centralisée dans `fanal-protocol`, limites, tests de messages malformés, pas d'`unwrap` sur données réseau. |
| Régression UPnP / réseau Windows | UPnP dépend des box ; pas de test réel entre deux machines. | Garder `upnp.rs` intact, option pour le désactiver, tests d'essais manuels recensés, message clair si échec. |
| Doublons de logique entre solo et serveur | Le futur serveur intégré et le serveur dédié pourraient diverger. | Un seul type `Serveur` dans `fanal-server` ; le client ne contient aucune règle. |
| Poids de la compilation et lenteur de CI | Six crates, plus de cibles. | Découper progressivement ; garder `--locked` ; vérifier `cargo tree` ; CI par crate pertinente. |
| Perte du mode `robot` | `tests.rs` et `tools.rs` dépendent de presque tout. | Garder la fonctionnalité `robot` sur le binaire `fanal` et l'étendre aux tests d'intégration ; vérifier qu'elle n'entre jamais dans le jeu livré (déjà contrôlé par `paquets.yml`). |
| Baisse de performance par sérialisation ou sur-envoi | Nouveaux deltas, compression, etc. | Mesures P2 avant/après ; aucun changement de format sans chiffres. |
| Dépendances systèmes du serveur | Aujourd'hui `wgpu`/`cpal` tirent Vulkan/ALSA sous Linux. | `fanal-server` sans ces crates ; build CI sans `libasound2-dev` ni Xvfb pour le serveur. |
| Launcher impacté | Le launcher lance `Fanal.exe` et gère les mondes par dossier. | Aucun changement du format des mondes ni de `FANAL_MONDES` ; le launcher n'est pas touché avant un lot dédié (télécharger `FanalServer`). |

---

## 9. Premiers tests à créer

À ajouter dans cet ordre. Les quatre premiers lots de tests ne demandent ni GPU ni interface.

1. **Version de protocole** : un client qui annonce une version différente reçoit `Ferme` avec un message clair, sans `Connexion` ; un client de la bonne version est accepté. (Test de `reseau.rs` avec sockets locaux, sur le modèle de `udp_hote_refuse_une_autre_source_ou_un_autre_numero`.)
2. **Instantané obsolète** : le client applique le tick 10 puis ignore le tick 9 ; cas du bouclage de `u32`. (Fonction pure `etat_plus_recent`, plus un test de bout en bout.)
3. **Ordre et pertes simulés** : suite de ticks 1, 3, 2, 3, 5 livrée dans le désordre et avec doublons ; l'état final correspond au tick 5 et chaque tick n'est appliqué qu'une fois.
4. **Limites de trame** : longueur annoncée supérieure à `TAILLE_MAX` refusée sans allocation ; trame tronquée puis fermée ; JSON invalide après `Bonjour` sans panique.
5. **Délai de handshake et plafond de connexions** : un client TCP silencieux est fermé après le délai ; les connexions en attente sont plafonnées et les numéros de joueurs ne fuient pas.
6. **Serveur complet et libération d'un numéro** : un cinquième joueur reçoit « Partie complète » ; après déconnexion d'un invité, son numéro est réutilisable.
7. **Validation des commandes d'inventaire** (après le lot P7) : déplacement, dépôt, retrait, fabrication, équipement, coffre, fourneau, troc ; cas refusés (objet inconnu, pile trop grande, hors de portée, conteneur non ouvert, coût manquant). Test explicite qu'un client qui s'attribue un objet sans commande valide est refusé.
8. **Deux joueurs sur le même bloc / même coffre** : ordre déterministe chez le serveur, même état final chez tous les clients, aucune duplication d'objet.
9. **Sauvegarde et redémarrage** : pose de blocs, coffre, fourneau, sac d'un invité, mort ; sauvegarde ; arrêt ; réouverture ; mêmes blocs, mêmes contenus, même joueur (avec identité).
10. **Simulation sans GPU** : `Game`/`Serveur` sans `Renderer`, 1 à 4 joueurs, 600 pas fixes ; vérifier positions, santé, ramassage, fourneau, créature ; test de non-régression de comportement avant/après un changement de cadence.
11. **Latence, perte, duplication, réordonnancement** : via `TransportSimule` ; 50/100/150 ms de délai, 3 % de perte, coupure et retour. Critères : convergence, pas de double application, reprise sous un délai borné.
12. **Reconnexion** : coupure propre et coupure brutale ; délai de grâce ; le joueur retrouve son état ; mauvais jeton refusé.
13. **Compatibilité des sauvegardes** : un `monde.json` et une région de la v1.6 (ou plus anciens) se relisent ; un monde avec `joueurs/` se rouvre ; le format solo reste lisible par une version antérieure.
14. **Configuration TOML** : valeurs par défaut, valeurs invalides (port, bornes, inconnues), fichier absent, `--check` avec code de sortie ; liste blanche et opérateurs (casse, normalisation) ; commandes de console et permissions.
15. **Statut de serveur et liste** : `Statut` sans et avec latence ; liste `serveurs.json` (ajout, modification, suppression, fichier abîmé) ; messages d'erreur français.
16. **Sans environnement graphique** : test CI qui compile et lance `fanal-server` sans `DISPLAY`, sans X11, sans ALSA, et vérifie qu'aucun moteur de rendu ni flux audio n'est créé (et que `cargo tree -p fanal-server` ne contient ni `wgpu`, ni `winit`, ni `cpal`).
17. **Bande passante** : test qui sérialise un état représentatif et vérifie un budget (par exemple taille d'instantané ≤ seuil) et le débit à la fréquence retenue.
18. **Scénarios robot existants** conservés (`coop`, `multi`, `base`, `contenu`, `nef`) et étendus à deux processus (vrai serveur + client) quand P8/P9 seront prêts.

---

## 10. Premier petit lot de modifications recommandé

**Lot P1 — Protocole versionné et instantanés ordonnés.**

C'est le plus petit lot utile : il corrige deux défauts réels vérifiés (I1 et I2), il prépare directement le serveur indépendant et les clients de versions différentes, et il ne touche ni à la simulation ni au rendu.

### Contenu

1. Dans `src/reseau.rs` :
   - ajouter `pub const VERSION_PROTOCOLE: u16 = 2;` (valeur initiale du nouveau protocole) ;
   - ajouter `proto: u16` à `Bonjour` (avec `#[serde(default)]` pour qu'une trame sans ce champ vaille version 0 et soit refusée) ;
   - dans `Invite::connecter`, envoyer `proto: VERSION_PROTOCOLE` dans `Bonjour` ;
   - dans `serveur()`, après lecture de `Bonjour` : si `b.proto != VERSION_PROTOCOLE`, envoyer `MessageHote::Ferme { raison: format!("Version du protocole incompatible (serveur {VERSION_PROTOCOLE}, client {}).", b.proto) }` et fermer la connexion, sans envoyer `EvtHote::Connexion` ;
   - dans `client()` : suivre le dernier `tick` d'instantané appliqué (`Option<u32>`), avec une fonction pure `etat_plus_recent(dernier: &mut Option<u32>, tick: u32) -> bool` (comparaison circulaire comme `entree_plus_recente`) ; ignorer tout `EtatReseau` (UDP **et** TCP `MessageHote::Etat`) dont le tick n'est pas strictement plus récent. Le premier instantané est toujours accepté.
2. Dans `src/reseau.rs` (bloc de tests) :
   - `bonjour_version_incompatible_refuse` : client TCP brut avec `proto` faux ; attend `MessageHote::Ferme` contenant « Version du protocole incompatible » ; vérifie qu'aucun `EvtHote::Connexion` n'arrive.
   - `instantane_plus_ancien_ignore` : test de la fonction pure (10 puis 9 ignoré, 11 accepté, passage `u32::MAX` → 0) et test de bout en bout avec `Hote` et `Invite` : envoi des ticks 10 puis 9, seul 10 (et suivants) est remonté.
3. Mettre à jour `docs/ARCHITECTURE.md` (section « Rôles et protocole » : version, ordre des instantanés ; corriger la phrase « n'est pas envoyé » en « part par TCP ») et `RAPPORT-MULTIJOUEUR.md` (même précision). Pas d'autre changement de code.

### Fichiers touchés

- `src/reseau.rs`
- `docs/ARCHITECTURE.md`
- `RAPPORT-MULTIJOUEUR.md`

### Commandes de vérification à lancer au moment du lot

```bash
cargo fmt --all --check
cargo check --locked --all-targets
cargo check --locked --all-targets --features robot
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --locked --all-targets --features robot -- -D warnings
cargo clippy --locked --all-targets -p fanal-launcher -- -D warnings
cargo test --locked
cargo test --locked -p fanal-launcher
# Si un adaptateur graphique est disponible (llvmpipe ou Xvfb) :
FANAL_MONDES=$(mktemp -d) cargo run --release --locked --features robot -- --test multi
```

Ces commandes n'ont **pas** été exécutées dans cette session (pas de chaîne d'outils Rust). Elles le seront au lot P1 et leurs résultats réels seront rapportés.

### Retour arrière

Un seul commit suffit à revenir en arrière. Les deux côtés du protocole sont compilés ensemble dans le même binaire ; aucun fichier de sauvegarde n'est concerné.

### Suite immédiate

Le lot P2 (bancs de mesure sans GPU) vient ensuite, avant toute modification de fréquence de simulation ou de réseau. Puis P3 (passage en bibliothèque) ouvre la voie aux crates.
