# FANAL — Performances du multijoueur (lot P2)

Mesures réalisées le 28 décembre 2026 sur FANAL v1.6.0 (base Git `182aa75`), avec le lot P1
(protocole v2 et filtrage des instantanés) et le lot P2 (instrumentation et bancs) appliqués
dans le dossier de travail. **Aucun commit n'a été créé.** Aucune crate n'a été créée, aucun
protocole delta n'a été mis en place, le protocole P1 n'a pas changé.

Dans ce document :

- **mesuré** : lu directement dans une sortie de banc exécuté (section 6) ;
- **calculé** : dérivé d'une mesure par une formule explicite (par exemple taille × fréquence) ;
- **estimé** : extrapolation non vérifiée par une exécution ;
- **lu dans le code** : constat statique, sans mesure.

## 1. État initial

- Dépôt : `RudyOfficiel/Minecraft-Voxels`, branche `freebuff/0ceeca78f8d957b64a5c1200`, base `182aa75`
  (« Passe le jeu en v1.6.0 »).
- Modifications déjà présentes avant P2 (lot P1, non commité) :
  `docs/ARCHITECTURE.md`, `src/app.rs`, `src/reseau.rs` modifiés ;
  `RAPPORT-MULTIJOUEUR.md`, `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` non suivis.
- P1 dans le code : `VERSION_PROTOCOLE = 2`, champ `proto` dans `Bonjour` et `Bienvenue`, refus
  des versions différentes, filtre `instantane_plus_recent` (ticks strictement plus récents,
  UDP et TCP confondus), 13 tests réseau.
- Aucune instrumentation, aucun banc de performance, aucun module `stats` ni `bench` n'existaient.
- Contraintes du lot : pas de crate (`fanal-core`, `fanal-world`, `fanal-protocol`,
  `fanal-server`, `fanal-client`, `fanal-render`), pas de réécriture de `App`, pas de
  `FanalServer`, pas de déplacement massif de fichiers, aucun changement visuel, aucun commit.

## 2. Environnement de mesure

| Élément | Valeur | Source |
|---|---|---|
| Processeur | Intel(R) Xeon(R) E-2386G CPU @ 3.50GHz | `/proc/cpuinfo` |
| Processeurs disponibles | 4 (vCPU) | `available_parallelism` et `nproc` |
| Mémoire | 8 126 624 kB (~7,75 Gio) | `/proc/meminfo` |
| Noyau | Linux 7.0.0-38-generic x86_64 | `uname -srm` |
| Système | Ubuntu 24.04.5 LTS | `/etc/os-release` |
| Disque du dossier | ext4, 32 Gio, 4,8 Gio utilisés | `df -hT .` |
| Chaîne Rust | rustc 1.101.0 (4fe83d837 2026-12-22), cargo 1.101.0 | `rustc --version`, `cargo --version` |
| Profil Cargo | `release` (profil par défaut de `Cargo.toml`) | en-tête du banc |
| GPU / affichage | aucun (banc sans `Renderer`, sans fenêtre, sans audio) | code de `src/tools.rs` |

C'est une **machine virtuelle partagée**. D'autres charges du bac à sable provoquent des
préemptions visibles sur les moyennes, P95, P99 et Max (par exemple 3,5 ms pour sérialiser
1,3 Kio dans une exécution). Les **P50** sont stables et servent de référence ; les moyennes
sont données pour la comparaison avec les temps réels, avec les plages inter-exécutions
(section 8.9). Quatre exécutions complètes du banc release ont été faites (durées 54 s, 34 s,
39 s, 23 s), toutes avec le code de sortie 0 ; trois avant un nettoyage Clippy sans effet sur
les mesures, une après (sortie brute de la section 6).

## 3. Méthodologie

### Solution retenue, sans Criterion

Criterion n'a pas été ajouté. Raisons : le projet tient à un jeu de dépendances minimal et
verrouillé (`--locked` dans la CI), aucun banc n'existait, et Criterion apporte peu ici :
les opérations mesurées durent de quelques nanosecondes à quelques centaines de microsecondes,
et le besoin est de comparer des tailles d'entrée (1 à 64 joueurs) avec des sorties stables
(taille JSON, P50, P95, P99). Un banc maison déterministe, dans `src/bench.rs`, suffit, ne
modifie pas `Cargo.toml`/`Cargo.lock` et reste derrière la fonctionnalité `robot` existante.

### Lancement et absence de GPU

- `fanal --bench` est intercepté dans `tools::run` **avant** `Renderer::instance()`.
  Aucune fenêtre, aucun périphérique Vulkan, aucun son n'est créé.
- Commande complète : `cargo run --release --locked --features robot -- --bench`
  (ou `./target/release/fanal --bench`). Option `--rapide` : itérations réduites, pour un
  essai rapide (non utilisé pour les chiffres).
- Sortie directe en tableaux Markdown, un en-tête rappelle profil Cargo, CPU, mémoire et mode.
- Horloge : `std::time::Instant` (monotone). Résumés : minimum implicite (non affiché), moy,
  P50, P95, P99 (rang le plus proche), Max ; les percentiles du banc maison sont calculés
  sur la série triée complète. Pour `StatsSim`, les percentiles ne sont fournis qu'à partir de
  100 mesures (anneau préalloué de 4 096 échantillons).

### Bancs exécutés

| Banc | Objet | Entrées | Itérations | Remarques |
|---|---|---|---|---|
| A | Sérialisation `serde_json::to_vec(&EtatReseau)` | 3 profils × 7 tailles (1, 2, 4, 8, 16, 32, 64 joueurs) | 200 mesures + 20 d'échauffement par point | états synthétiques |
| B | Désérialisation `from_slice::<EtatReseau>` des mêmes octets | idem A | 200 par point | contenu relu vérifié avant mesure |
| C | Filtrage `instantane_plus_recent` | ordre, désordonnés (LCG), doublons, passage `u32::MAX → 0` | 1 000 000 appels (2 000 000 pour doublons) par cas | déterministe |
| D | Construction réelle `Game::etat_reseau` et `Game::blocs_modifies` | 1 à 64 joueurs ; 0 ou 64 créatures + 96 objets + listes ; 0 à 50 000 blocs modifiés | 200 par point (10 pour les blocs) | vraie `Game`, sans `frame()` |
| E | Simulation hôte `Game::update_hote` | 1 à 64 joueurs, `DT = 1/120 s`, rayon 4 | 1 500 ticks par ligne (750 appels à 60 images/s) | vraie `Game`, sans rendu |
| Sauvegarde | `Game::save` | 0, 1, 9, 25 colonnes modifiées (64 blocs chacune) | 8 sauvegardes par point | disque temporaire |
| F | Réseau réel en boucle locale | 1 hôte, 1 invité, UDP, 30 instantanés/s, 4 joueurs représentatif | 90 instantanés en 2,97 s | `Hote` et `Invite` réels |

### Profils synthétiques A/B

Trois remplissages des inventaires de chaque joueur, plus les listes globales identiques pour
les profils « représentatif » et « rempli » :

| Profil | Inventaire de chaque joueur | Listes globales |
|---|---|---|
| joueurs vides | 36 cases vides, 2 cases d'équipement (`MANTEAU_F`, `FANAL`) | vides |
| représentatif | 20 piles de 16 objets parmi 39 identifiants valides (`items::valide`, `items::assainir_pile` vérifiés) | 12 phares, 64 `MobReseau` (5 espèces), 2 néfs, 2 conteneurs (coffre 20 piles + fourneau), 4 chantiers, 6 habités, 4 trocs, 8 optiques, 3 aubes, 96 `DropReseau`, 1 barque, Léviathan (chemin de 24 points, 5 vies), 4 dards, 3 célestes, 3 cadres, 4 équerres, 3 braises, 16 lieux, 6 sons |
| rempli | 36 piles à la quantité maximale | idem représentatif |

### Banc D, E et sauvegarde : vraies parties

- **D (`etat_reseau`)** : `Game::open(None, Meta { seed: seed_from("fanal-banc-p2"), fresh: true, .. }, 2)`,
  une partie neuve par tableau. Joueurs ajoutés par `assurer_joueur` (écart 1,4 bloc).
  Tableau 1 sans entité ni liste ; tableau 2 avec 64 créatures (`Game::spawn`, 5 espèces),
  96 objets au sol (`Game::drops`) et les listes `Meta` du profil représentatif. Aucun appel à
  `Game::frame()`. Les temps de construction sont mesurés seuls (la sérialisation JSON est
  faite hors mesure).
- **D (`blocs_modifies`)** : `Game::open(None, Meta { seed: "fanal-banc-blocs", fresh: true }, 1)`,
  une colonne réelle chargée (`Stage::Lit`), modifications par `World::set` dans cette colonne
  (0, 100, 1 000, 10 000, 50 000 positions distinctes), puis `blocs_modifies()` et
  sérialisation de `MessageHote::Bienvenue` (avec `Meta` et `proto: 2`).
- **E** : partie neuve par ligne, graine `"fanal-banc-sim"`, rayon 4, chargement sans rendu
  (`world.stream` jusqu'à `ready_radius > radius && !world.busy()`, files `meshes`, `far`,
  `new_tints`, `unloaded` vidées), `role = RoleJeu::Hote`, joueurs `1..n` ajoutés, hôte et
  invités en marche avant (`KeyW` tenu / `EntreeJoueur { avant: 1 }`). Un appel hors mesure,
  remise à zéro des compteurs, puis 1 500 appels `update_hote(Some(&inp), DT, 1.0, &entrees)`.
  Tableau complémentaire à 60 images/s : `dt = 1/60 s` (deux pas fixes de 1/120 s par appel),
  750 appels. Les 8 à 64 joueurs dépassent `MAX_JOUEURS = 4` (lu dans `src/reseau.rs`) : ils
  sont **exploratoires** et ne représentent pas une capacité supportée.
- **Sauvegarde** : partie neuve sur dossier temporaire, graine `"fanal-banc-save"`, rayon 4,
  puis 0, 1, 9, 25 colonnes modifiées (64 blocs par colonne). Une sauvegarde d'échauffement
  (fichiers déjà créés) précède les 8 mesures. `monde.json` seul est mesuré en taille (les
  régions sont écrites par `Store::put`/`flush`).
- **F** : `Hote::demarrer_nomme(0, "Banc P2")`, un `Invite::connecter`, `Bienvenue` avec
  `proto: 2`, une entrée UDP pour apprendre l'adresse, puis 90 envois
  `hote.envoyer_etat(&etat)` espacés de 33 ms avec l'état représentatif à 4 joueurs et des
  `tick` successifs. Compteurs lus par `Hote.stats.resume()` et `Invite.stats.resume()`.

### Reproductibilité

Toutes les entrées sont déterministes (graines fixes, LCG pour le mélange du banc C, aucun
aléatoire système). Les tailles et les compteurs sont identiques d'une exécution à l'autre.
Seuls les temps varient avec la charge de la machine virtuelle.

### Distinction mesuré / calculé / estimé

- mesuré : temps, tailles, compteurs, débits de la section 6 et du banc F ;
- calculé : débits « taille × fréquence » (banc A), pourcentages de temps processeur, débits
  « 3 invités » (section 8) ;
- estimé : coût de `blocs_modifies` avec plusieurs colonnes modifiées (seule une colonne a été
  mesurée), effet d'un protocole delta ;
- lu dans le code : contenu d'`EtatReseau`, cadence de 0,033 s, sauvegarde automatique à 60 s,
  limite de 60 000 octets, `MAX_JOUEURS = 4`, dépendances de `World`/`Game`.

## 4. Instrumentation ajoutée

### Réseau : `StatsReseau` (`src/stats.rs`)

Champ `pub stats: Arc<StatsReseau>` sur `Hote` et `Invite`. Compteurs atomiques `u64`
(`Ordering::Relaxed`, suffisant pour des compteurs de rapport sans synchronisation métier).
Aucun verrou, aucune allocation, aucun affichage dans les boucles réseau. `resume()` rend une
copie figée `ResumeReseau`.

| Champ de `ResumeReseau` | Définition exacte | Où c'est compté |
|---|---|---|
| `tcp_envoyes` / `tcp_recus` | octets réellement écrits/lus sur le socket TCP, préfixe de longueur 4 octets compris | `serveur` (hôte), `client` (invité) |
| `udp_envoyes` / `udp_recus` | octets du datagramme UDP renvoyés par `send_to` / `recv_from` | `serveur`, `client`, `envoyer_entree` |
| `msg_envoyes` | trame TCP mise en file (y compris `Ferme`, `Bienvenue`, `Bloc(s)`, `Nefs`, `Etat` TCP) + datagramme UDP émis (instantané, entrée, réponse de découverte) | `serveur`, `client`, `envoyer_entree` |
| `msg_recus` | trame TCP extraite (toutes) + datagramme UDP décodé (`EntreeUdp`, `Annonce`, découverte, `EtatReseau` valide) | `serveur`, `client` |
| `inst_acceptes` | `EtatReseau` retenu par `classer_instantane` (UDP ou TCP) | invité (`client`) |
| `inst_obsoletes` | `EtatReseau` de tick strictement plus ancien que le dernier accepté (comparaison circulaire) | invité |
| `inst_doublons` | `EtatReseau` de même tick que le dernier accepté | invité |
| `inst_octets_min` / `max` / `moyen` | taille JSON de l'instantané **accepté** (sans préfixe TCP ; une `MessageHote::Etat` par TCP porte en plus `"t":"Etat"`) | invité |
| `deser_nb`, `deser_ns_moyen`, `deser_ns_max` | durée de `serde_json::from_slice::<EtatReseau>` pour chaque instantané **accepté** (`Instant`, ns) | invité |
| `serie_nb`, `serie_ns_moyen`, `serie_ns_max` | durée de `serde_json::to_vec` de l'instantané dans `CmdHote::Etat` (tous les instantanés sérialisés, même si aucun invité n'est éligible) | fil serveur |
| `replis_tcp` | passage de `FluxClient.tcp_etat` de faux à vrai causé par une entrée TCP (compté une fois par repli, pas à chaque entrée en repli) | fil serveur |
| `etats_tcp_lourds` | instantané de plus de 60 000 octets envoyé par TCP, compté par invité destinataire | fil serveur |
| `joueurs_connectes` | incrémenté quand un numéro de joueur est attribué (après contrôle de version et de place), décrémenté au retrait du client | fil serveur |

Précisions :

- Un paquet UDP valide mais ignoré (doublon, obsolète) met quand même à jour l'horodatage
  `dernier_udp` : l'UDP est prouvé fonctionnel, indépendamment du filtre.
- Les octets et tailles sont ceux du JSON réellement échangé ; les tailles min/max/moyenne ne
  portent que sur les instantanés acceptés (les rejetés n'ont pas de taille comptée).
- `serie` ne mesure pas la sérialisation de `Bienvenue` (mesurée seulement par le banc D) ni
  celle des entrées (`EntreeUdp`, comptées en octets et messages).
- Le filtre P1 a été refactoré en `classer_instantane(dernier, tick) -> Option<InstantaneIgnore>`,
  utilisé par `instantane_plus_recent` (même comportement booléen qu'avant). Aucun changement
  de protocole.

### Simulation : `StatsSim` (`src/stats.rs`)

Champ `pub stats: StatsSim` sur `Game` (non sauvegardé, sans effet sur les règles).

| Champ de `ResumeSim` | Définition |
|---|---|
| `ticks` | appels de haut niveau : `Game::update_hote` chez l'hôte, `Game::update` en solo |
| `tick_moy/min/max/p50/p95/p99_us` | durée en µs de ces appels, mesurée par `Instant` autour de l'appel ; P50/P95/P99 seulement si au moins 100 mesures |
| `tps_effectif` | `(ticks − 1) / durée écoulée entre le premier et le dernier tick)` ; 0 si moins de 2 ticks |
| `pas_nb`, `pas_moy/min/max_us` | appels de `Game::update` : un par pas fixe chez l'hôte, un par image en solo |
| `pas_par_seconde` | `pas_nb / durée écoulée entre le premier et le dernier tick` |
| `etat_nb`, `etat_moy/max_us` | appels de `Game::etat_reseau` (construction complète de l'instantané) |
| `sauvegarde_nb`, `sauvegarde_moy/max_us` | appels de `Game::save` (hôte ou solo ; jamais pour un invité) |
| `entites` | créatures vivantes (`dead == 0.0`) au dernier tick |
| `joueurs` | joueurs actifs (`Game::actif`) au dernier tick |
| `chunks` | colonnes chargées (`world.cols.len()`) au dernier tick |
| `blocs_journal` | entrées du journal de blocs (`world.journal.len()`) au dernier tick |

Points d'accroche : `Game::update` et `Game::update_hote` sont devenus des enveloppes minces
autour de `update_interne` / `update_hote_interne` (mêmes corps). Un appel `update` en solo
compte à la fois comme tick et comme pas (l'image est le pas). `etat_reseau` et `save` sont
chronométrés par `Instant` au début et à la fin. `StatsSim::reinitialiser()` remet tout à zéro
(utilisé par les bancs). Aucune allocation dans les boucles critiques : l'anneau de
percentiles est préalloué (4 096 entrées) ; les compteurs sont des entiers.

### Ce qui n'a pas été implémenté

- **Taux de perte UDP** : non identifiable sans numéro de séquence sur les instantanés
  (l'instantané porte un `tick`, mais un paquet perdu ne laisse aucune trace côté invité ;
  `envoyés − acceptés` côté hôte mélange pertes, rejets et absence d'adresse UDP). Documenté,
  pas ajouté au protocole.
- **Ventilation par type de message** : seuls les totaux messages/octets sont comptés.
- **Débit par invité** : `StatsReseau` est global à l'hôte ; le détail par invité demanderait
  un compteur par `FluxClient` (non nécessaire pour P2).
- **Temps d'envoi socket** : `send_to`/`write` ne sont pas chronométrés séparément.
- **Affichage** : les compteurs ne sont affichés nulle part dans le jeu (aucun changement
  visuel) ; ils sont lus par les bancs et les tests via `.stats.resume()`.

### Tests ajoutés

- `stats::tests` (4) : percentiles et anneau, cumul réseau (octets, tailles, durées), ticks et
  TPS, relevés et réinitialisation.
- `reseau::tests` (2 nouveaux, 15 au total) : `classer_instantane_distingue_doublon_et_obsolete`
  et `statistiques_reseau_comptent_octets_instantanes_et_repli` (connexion réelle sur
  `127.0.0.1`, 3 instantanés acceptés, 3 rejetés dont au moins un doublon et un obsolète,
  octets TCP/UDP, tailles min < max, un seul repli UDP→TCP compté, joueurs connectés 1 puis 0).
- `game::tests` (1 nouveau) : `stats_sim_comptent_tick_etat_et_sauvegarde`.

## 5. Fichiers modifiés

État `git status --short` à la fin du lot (aucun commit) :

| Fichier | Statut | Rôle dans P2 |
|---|---|---|
| `src/stats.rs` | nouveau | `StatsReseau`, `ResumeReseau`, `StatsSim`, `ResumeSim`, `Echantillons`, `Duree`, `InstantaneIgnore`, 4 tests |
| `src/bench.rs` | nouveau (derrière `feature = "robot"`) | bancs A à F, `--bench`, `--rapide`, sorties Markdown |
| `src/reseau.rs` | modifié (P1 + P2) | `classer_instantane`, champs `stats`, compteurs dans `serveur` et `client`, `envoyer_entree`, 2 tests ; P1 inchangé |
| `src/game.rs` | modifié | champ `stats`, enveloppes `update`/`update_hote`, chronométrage `etat_reseau`/`save`, 1 test |
| `src/main.rs` | modifié | `mod stats;`, `#[cfg(feature = "robot")] mod bench;` |
| `src/tools.rs` | modifié | aiguillage `--bench` avant `Renderer::instance()` |
| `src/app.rs` | modifié (P1 uniquement) | `proto` dans `Bienvenue` |
| `docs/PERFORMANCES-MULTIJOUEUR.md` | nouveau | ce document |
| `docs/ARCHITECTURE.md` | modifié (P1 + note P2) | version du protocole, note sur `stats` et `--bench` |
| `RAPPORT-MULTIJOUEUR.md` | non suivi, mis à jour (P1 + P2) | description du multijoueur, section mesures P2 |
| `docs/AUDIT-ARCHITECTURE-MULTIJOUEUR.md` | non suivi (P0) | inchangé |

Aucune modification de `Cargo.toml`, `Cargo.lock`, des sauvegardes (`src/save.rs`), du launcher
(`launcher/`), des commandes ou des contrôles. Aucune crate créée, aucun fichier déplacé.
`cargo fmt` a reformaté les fichiers déjà touchés par P1/P2 (dont `src/reseau.rs`).

## 6. Résultats bruts

### Commandes des bancs

| Commande | Code de sortie | Résultat |
|---|---|---|
| `cargo run --locked --features robot -- --bench --rapide` | 0 | essai de fumée en profil debug (temps non exploitables), 4 profils × 7 tailles, tous les bancs exécutés |
| `cargo build --release --locked --features robot` | 0 | binaire release |
| `./target/release/fanal --bench` (4 exécutions : 54 s, 34 s, 39 s, 23 s) | 0 pour chacune | sortie identique en tailles et compteurs |

### Sortie brute de l'exécution finale (`./target/release/fanal --bench`, profil release, 23 s, code 0)

Texte intégral, sans retouche :

```text
# Bancs P2 — FANAL multijoueur (sans GPU)

- Profil Cargo : release
- Processeurs disponibles : 4
- Processeur : Intel(R) Xeon(R) E-2386G CPU @ 3.50GHz
- Mémoire : 8126624 kB
- Mode : complet

Les états `EtatReseau` des bancs A, B, C et de la ventilation sont synthétiques. Les bancs D (`etat_reseau`, blocs modifiés), E, sauvegarde et F utilisent une vraie `Game` sans rendu.

## Banc A — sérialisation complète (`serde_json::to_vec(&EtatReseau)`, JSON)

| Profil | Joueurs | Octets JSON | Kio | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs | Mo/s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| joueurs vides | 1 | 1365 | 1.3 | 200 | 2.1 | 2.1 | 2.1 | 2.2 | 2.3 | 663 |
| représentatif | 1 | 28085 | 27.4 | 200 | 55.9 | 41.6 | 109.8 | 172.0 | 209.8 | 503 |
| rempli | 1 | 28117 | 27.5 | 200 | 69.4 | 40.7 | 110.0 | 729.4 | 2072.3 | 405 |
| joueurs vides | 2 | 2406 | 2.3 | 200 | 3.7 | 3.6 | 3.9 | 4.1 | 11.4 | 652 |
| représentatif | 2 | 29179 | 28.5 | 200 | 96.0 | 43.5 | 103.6 | 1173.8 | 2114.5 | 304 |
| rempli | 2 | 29240 | 28.6 | 200 | 101.8 | 81.4 | 192.0 | 302.9 | 1078.2 | 287 |
| joueurs vides | 4 | 4495 | 4.4 | 200 | 15.0 | 13.9 | 15.1 | 30.8 | 118.2 | 300 |
| représentatif | 4 | 31356 | 30.6 | 200 | 144.2 | 90.5 | 386.7 | 1344.0 | 2443.1 | 217 |
| rempli | 4 | 31490 | 30.8 | 200 | 119.4 | 92.5 | 122.1 | 530.7 | 2421.4 | 264 |
| joueurs vides | 8 | 8663 | 8.5 | 200 | 28.8 | 26.9 | 39.1 | 56.7 | 89.5 | 300 |
| représentatif | 8 | 35724 | 34.9 | 200 | 146.4 | 104.8 | 153.3 | 1259.0 | 3355.6 | 244 |
| rempli | 8 | 36013 | 35.2 | 200 | 110.8 | 105.0 | 127.1 | 168.6 | 390.0 | 325 |
| joueurs vides | 16 | 17013 | 16.6 | 200 | 55.4 | 52.0 | 78.9 | 88.7 | 123.3 | 307 |
| représentatif | 16 | 44462 | 43.4 | 200 | 150.9 | 134.3 | 184.4 | 409.6 | 818.6 | 295 |
| rempli | 16 | 45039 | 44.0 | 200 | 149.3 | 132.0 | 173.9 | 477.0 | 1590.5 | 302 |
| joueurs vides | 32 | 33725 | 32.9 | 200 | 106.8 | 103.5 | 120.1 | 136.8 | 284.9 | 316 |
| représentatif | 32 | 61929 | 60.5 | 200 | 267.8 | 188.2 | 561.8 | 1530.9 | 3259.3 | 231 |
| rempli | 32 | 63118 | 61.6 | 200 | 281.0 | 189.2 | 723.7 | 1704.3 | 2426.0 | 225 |
| joueurs vides | 64 | 67110 | 65.5 | 200 | 294.2 | 211.8 | 685.3 | 1351.6 | 2502.7 | 228 |
| représentatif | 64 | 96862 | 94.6 | 200 | 328.9 | 295.2 | 381.2 | 916.3 | 2305.0 | 295 |
| rempli | 64 | 99236 | 96.9 | 200 | 314.9 | 301.2 | 373.8 | 486.7 | 861.3 | 315 |

Débit montant par invité **calculé** à partir des tailles mesurées (profil représentatif), en Kio/s :

| Joueurs | Taille (octets) | 10 Hz | 20 Hz | 30 Hz | 60 Hz |
|---:|---:|---:|---:|---:|---:|
| 1 | 28085 | 274.3 | 548.5 | 822.8 | 1645.6 |
| 2 | 29179 | 285.0 | 569.9 | 854.9 | 1709.7 |
| 4 | 31356 | 306.2 | 612.4 | 918.6 | 1837.3 |
| 8 | 35724 | 348.9 | 697.7 | 1046.6 | 2093.2 |
| 16 | 44462 | 434.2 | 868.4 | 1302.6 | 2605.2 |
| 32 | 61929 | 604.8 | 1209.6 | 1814.3 | 3628.7 |
| 64 | 96862 | 945.9 | 1891.8 | 2837.8 | 5675.5 |

## Banc B — désérialisation complète (`serde_json::from_slice::<EtatReseau>`)

| Profil | Joueurs | Octets JSON | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs | Mo/s |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| joueurs vides | 1 | 1365 | 200 | 9.1 | 8.9 | 9.7 | 16.2 | 25.6 | 150 |
| représentatif | 1 | 28085 | 200 | 196.4 | 170.3 | 223.9 | 704.8 | 1715.6 | 143 |
| rempli | 1 | 28117 | 200 | 175.8 | 164.8 | 222.8 | 320.2 | 338.8 | 160 |
| joueurs vides | 2 | 2406 | 200 | 17.4 | 16.3 | 17.5 | 35.6 | 147.3 | 138 |
| représentatif | 2 | 29179 | 200 | 183.5 | 173.4 | 223.5 | 302.9 | 402.9 | 159 |
| rempli | 2 | 29240 | 200 | 198.6 | 173.5 | 306.0 | 700.8 | 900.6 | 147 |
| joueurs vides | 4 | 4495 | 200 | 53.3 | 29.7 | 53.6 | 170.9 | 3966.7 | 84 |
| représentatif | 4 | 31356 | 200 | 250.1 | 184.3 | 206.2 | 2313.9 | 4465.2 | 125 |
| rempli | 4 | 31490 | 200 | 253.0 | 189.8 | 485.5 | 1711.4 | 2658.4 | 124 |
| joueurs vides | 8 | 8663 | 200 | 67.6 | 58.4 | 100.2 | 291.7 | 521.5 | 128 |
| représentatif | 8 | 35724 | 200 | 299.6 | 213.9 | 304.3 | 2353.7 | 4333.9 | 119 |
| rempli | 8 | 36013 | 200 | 368.1 | 215.0 | 1155.6 | 3039.2 | 4584.0 | 98 |
| joueurs vides | 16 | 17013 | 200 | 162.4 | 108.7 | 373.6 | 1719.0 | 2115.5 | 105 |
| représentatif | 16 | 44462 | 200 | 378.9 | 267.3 | 906.0 | 1732.1 | 4183.1 | 117 |
| rempli | 16 | 45039 | 200 | 309.2 | 273.0 | 427.3 | 1166.2 | 1314.9 | 146 |
| joueurs vides | 32 | 33725 | 200 | 379.5 | 223.0 | 1042.0 | 2481.5 | 3323.3 | 89 |
| représentatif | 32 | 61929 | 200 | 1055.4 | 398.5 | 4532.6 | 6535.3 | 8887.6 | 59 |
| rempli | 32 | 63118 | 200 | 525.2 | 392.2 | 1368.9 | 2573.1 | 2855.2 | 120 |
| joueurs vides | 64 | 67110 | 200 | 619.3 | 442.9 | 1915.7 | 2662.7 | 4538.2 | 108 |
| représentatif | 64 | 96862 | 200 | 631.2 | 325.1 | 2352.6 | 3869.5 | 6410.4 | 153 |
| rempli | 64 | 99236 | 200 | 758.2 | 327.6 | 3014.8 | 5372.2 | 5889.4 | 131 |

Contrôle : chaque état relu a le bon nombre de joueurs, de créatures et d'objets au sol (vérifié avant la mesure).

## Banc C — filtrage des instantanés (`instantane_plus_recent`)

| Cas | Appels | Acceptés | Durée totale | ns / appel |
|---|---:|---:|---:|---:|
| ordre | 1000000 | 1000000 | 0.88 ms | 0.88 |
| désordonnés | 1000000 | 350 | 0.92 ms | 0.92 |
| doublons (chaque tick deux fois) | 2000000 | 1000000 | 2.92 ms | 1.46 |
| passage u32::MAX → 0 | 1000000 | 1000000 | 0.86 ms | 0.86 |

## Banc D — construction réelle d'un instantané (`Game::etat_reseau`, sans rendu)

Monde réel : graine « fanal-banc-p2 », rayon 2, aucun appel à `Game::frame`.
Joueurs ajoutés par `assurer_joueur` (1,4 bloc d'écart entre deux joueurs).

### sans créature, sans objet au sol, sans liste globale

| Joueurs demandés | Joueurs émis | Créatures émises | Objets émis | Octets JSON | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 0 | 0 | 1376 | 200 | 0.2 | 0.2 | 0.2 | 0.2 | 0.3 |
| 2 | 2 | 0 | 0 | 2415 | 200 | 0.3 | 0.2 | 0.2 | 0.3 | 13.8 |
| 4 | 4 | 0 | 0 | 4493 | 200 | 0.3 | 0.3 | 0.3 | 0.3 | 0.4 |
| 8 | 8 | 0 | 0 | 8713 | 200 | 0.6 | 0.6 | 0.7 | 0.8 | 1.0 |
| 16 | 16 | 0 | 0 | 17104 | 200 | 1.7 | 1.4 | 2.0 | 2.7 | 27.3 |
| 32 | 32 | 0 | 0 | 33944 | 200 | 3.0 | 2.9 | 3.7 | 4.6 | 4.7 |
| 64 | 64 | 0 | 0 | 67634 | 200 | 6.2 | 6.0 | 6.7 | 8.2 | 22.5 |

### avec 64 créatures, 96 objets au sol et listes globales

| Joueurs demandés | Joueurs émis | Créatures émises | Objets émis | Octets JSON | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 64 | 96 | 27341 | 200 | 5.5 | 5.2 | 5.8 | 13.9 | 24.1 |
| 2 | 2 | 64 | 96 | 28380 | 200 | 5.9 | 5.6 | 6.3 | 16.9 | 30.4 |
| 4 | 4 | 64 | 96 | 30458 | 200 | 6.2 | 6.0 | 6.6 | 7.9 | 26.2 |
| 8 | 8 | 64 | 96 | 34678 | 200 | 7.3 | 7.0 | 7.8 | 13.4 | 32.5 |
| 16 | 16 | 64 | 96 | 43069 | 200 | 10.3 | 9.6 | 14.0 | 30.7 | 33.9 |
| 32 | 32 | 64 | 96 | 59909 | 200 | 70.0 | 13.2 | 20.6 | 336.4 | 7018.6 |
| 64 | 64 | 64 | 96 | 93599 | 200 | 35.9 | 21.7 | 31.9 | 236.9 | 1283.9 |

### Accueil d'un invité : blocs modifiés (`Game::blocs_modifies` + `MessageHote::Bienvenue`)

Blocs modifiés dans une seule colonne réelle chargée (32×32×256) ; `Bienvenue` contient `Meta` + ces blocs.

| Blocs modifiés | `blocs_modifies()` moy µs | P95 µs | Max µs | Modifs émises | `Bienvenue` octets | Sérialisation moy µs |
|---|---:|---:|---:|---:|---:|---:|
| 0 | 0.1 | 0.8 | 0.8 | 0 | 1612 | 2.6 |
| 100 | 11818.1 | 16071.3 | 16071.3 | 100 | 4701 | 7.3 |
| 1000 | 6287.2 | 9218.2 | 9218.2 | 1000 | 33171 | 43.8 |
| 10000 | 6942.5 | 9753.4 | 9753.4 | 10000 | 317295 | 321.3 |
| 50000 | 5028.7 | 6365.3 | 6365.3 | 50000 | 1580071 | 3735.1 |

### Ventilation des tailles — instantané synthétique représentatif, 4 joueurs, 31356 octets

| Composant | Octets JSON | Part du total |
|---|---:|---:|
| mobs (64) | 15074 | 48.1 % |
| drops (96) | 8406 | 26.8 % |
| joueurs (4) | 4373 | 13.9 % |
| conteneurs | 999 | 3.2 % |
| levi | 587 | 1.9 % |
| lieux | 273 | 0.9 % |
| sons (6) | 189 | 0.6 % |
| phares | 161 | 0.5 % |
| dards | 157 | 0.5 % |
| nefs | 124 | 0.4 % |
| barques | 107 | 0.3 % |
| optiques | 86 | 0.3 % |
| troc | 84 | 0.3 % |
| chantiers | 82 | 0.3 % |
| celestes | 81 | 0.3 % |
| cadres | 76 | 0.2 % |
| habites | 75 | 0.2 % |
| braises | 47 | 0.1 % |
| equerres | 43 | 0.1 % |
| aubes | 31 | 0.1 % |
| levi_vies | 31 | 0.1 % |

Somme des composants : 31086 octets ; instantané complet : 31356 octets (l'écart vient des clés JSON et des séparateurs). Dont un joueur seul : 1100 octets.

## Banc E — simulation réelle de l'hôte (`Game::update_hote`, sans rendu)

Partie neuve par ligne : graine « fanal-banc-sim », rayon 4, apparition naturelle des créatures, joueur hôte et invités en marche avant, pas fixe DT = 1/120 s, un pas par appel (`dt = DT`). Les 8..64 joueurs dépassent `MAX_JOUEURS = 4` : mesures exploratoires.

| Joueurs | Joueurs actifs | Itérations | Tick moy ms | P50 ms | P95 ms | P99 ms | Max ms | TPS effectif | Pas/s | Entités | Colonnes | Journal blocs |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 1500 | 0.017 | 0.007 | 0.020 | 0.043 | 3.110 | 58384.4 | 58423.3 | 19 | 137 | 0 |
| 2 | 2 | 1500 | 0.015 | 0.011 | 0.032 | 0.096 | 0.731 | 67821.9 | 67867.2 | 19 | 137 | 0 |
| 4 | 4 | 1500 | 0.027 | 0.014 | 0.032 | 0.197 | 3.665 | 37417.8 | 37442.8 | 19 | 137 | 0 |
| 8 | 8 | 1500 | 0.051 | 0.020 | 0.049 | 0.921 | 4.659 | 19716.9 | 19730.1 | 24 | 137 | 0 |
| 16 | 16 | 1500 | 0.036 | 0.027 | 0.049 | 0.126 | 2.260 | 27757.0 | 27775.5 | 19 | 137 | 0 |
| 32 | 32 | 1500 | 0.048 | 0.041 | 0.080 | 0.121 | 1.627 | 20836.5 | 20850.4 | 29 | 137 | 0 |
| 64 | 64 | 1500 | 0.177 | 0.119 | 0.212 | 2.187 | 7.030 | 5698.6 | 5702.4 | 19 | 137 | 0 |

### Appels d'hôte à 60 images/s (`dt = 1/60 s` : deux pas fixes par appel)

| Joueurs | Joueurs actifs | Itérations | Appel moy ms | P50 ms | P95 ms | P99 ms | Max ms | TPS effectif | Pas/s | Entités | Colonnes |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 750 | 0.016 | 0.015 | 0.027 | 0.059 | 0.139 | 60963.4 | 122089.5 | 19 | 137 |
| 4 | 4 | 750 | 0.053 | 0.023 | 0.055 | 0.851 | 3.717 | 18940.6 | 37931.8 | 19 | 137 |

## Sauvegarde complète (`Game::save` : colonnes modifiées + `monde.json`)

Partie neuve sur disque temporaire : graine « fanal-banc-save », rayon 4, 64 blocs modifiés par colonne. Chaque mesure suit une sauvegarde d'échauffement (fichiers déjà créés).

| Colonnes modifiées | Sauvegardes | Moy ms | P95 ms | Max ms | `monde.json` octets |
|---|---:|---:|---:|---:|---:|
| 0 | 8 | 3.37 | 4.70 | 4.70 | 3099 |
| 1 | 8 | 6.67 | 9.87 | 9.87 | 3099 |
| 9 | 8 | 10.47 | 15.76 | 15.76 | 3099 |
| 25 | 8 | 21.94 | 27.37 | 27.37 | 3099 |

## Banc F — réseau réel en boucle locale (1 hôte, 1 invité, UDP, 30 instantanés/s)

Instantané synthétique représentatif à 4 joueurs envoyé par `Hote::envoyer_etat` (UDP), ticks successifs, 90 envois espacés de 33 ms. Durée réelle : 2.97 s.

| Mesure | Valeur |
|---|---:|
| Instantanés émis | 90 |
| Instantanés acceptés / obsolètes / doublons | 90 / 0 / 0 |
| Octets UDP émis par l'hôte | 2822040 |
| Octets UDP reçus par l'invité | 2822040 |
| Octets TCP reçus par l'invité (accueil) | 826 |
| Octets totaux émis par l'hôte (TCP + UDP) | 2822866 |
| Octets totaux reçus par l'invité (TCP + UDP) | 2822866 |
| Taille d'instantané min / moyenne / max (octets) | 31356 / 31356.0 / 31356 |
| Sérialisation hôte : moyenne / max (µs) | 145.8 / 2033.3 |
| Désérialisation invitée : moyenne / max (µs) | 241.3 / 1735.9 |
| Débit montant moyen (hôte → invité) | 927.9 Kio/s |
| Messages émis par l'hôte | 91 |
| Replis UDP → TCP | 0 |
```

Les trois exécutions précédentes ont donné les mêmes tailles et compteurs (par exemple :
90/90 instantanés acceptés, 2 822 040 octets UDP, 31 356 octets d'instantané, 350 acceptés
sur 1 000 000 en désordre) ; seuls les temps ont varié (section 8.9).

## 7. Tableaux comparatifs

Tous les chiffres de cette section viennent de l'exécution finale (section 6), sauf mention
« plage » qui donne le minimum et le maximum observés sur les quatre exécutions complètes.
Les temps sont en microsecondes (µs) sauf indication.

### 7.1 Banc A — sérialisation, profil représentatif (mesuré)

| Joueurs | Octets JSON | P50 µs | Moy µs | P50 : plage 4 exécutions | Débit 30 Hz par invité (calculé) |
|---:|---:|---:|---:|---:|---:|
| 1 | 28 085 | 41,6 | 55,9 | 39,4 – 48,4 | 823 Kio/s |
| 2 | 29 179 | 43,5 | 96,0 | 43,5 – 58,5 | 855 Kio/s |
| 4 | 31 356 | 90,5 | 144,2 | 47,6 – 90,5 | 919 Kio/s |
| 8 | 35 724 | 104,8 | 146,4 | 54,3 – 104,8 | 1 047 Kio/s |
| 16 | 44 462 | 134,3 | 150,9 | 69,1 – 134,3 | 1 303 Kio/s |
| 32 | 61 929 | 188,2 | 267,8 | 95,2 – 188,2 | 1 814 Kio/s |
| 64 | 96 862 | 295,2 | 328,9 | 157,5 – 296,4 | 2 838 Kio/s |

Tailles des deux autres profils (mesurées, identiques à chaque exécution) :

| Joueurs | joueurs vides (octets) | rempli (octets) |
|---:|---:|---:|
| 1 | 1 365 | 28 117 |
| 2 | 2 406 | 29 240 |
| 4 | 4 495 | 31 490 |
| 8 | 8 663 | 36 013 |
| 16 | 17 013 | 45 039 |
| 32 | 33 725 | 63 118 |
| 64 | 67 110 | 99 236 |

Sérialisation du profil « joueurs vides » (P50 µs, exécution finale) : 2,1 (1 j), 3,6 (2 j),
13,9 (4 j), 26,9 (8 j), 52,0 (16 j), 103,5 (32 j), 211,8 (64 j).

### 7.2 Banc B — désérialisation, profil représentatif (mesuré)

| Joueurs | Octets JSON | P50 µs | Moy µs | P50 : plage (3 exécutions) |
|---:|---:|---:|---:|---:|
| 1 | 28 085 | 170,3 | 196,4 | 82,8 – 170,3 |
| 2 | 29 179 | 173,4 | 183,5 | 132,0 – 173,7 |
| 4 | 31 356 | 184,3 | 250,1 | 171,8 – 186,6 |
| 8 | 35 724 | 213,9 | 299,6 | 213,9 – 238,0 |
| 16 | 44 462 | 267,3 | 378,9 | 149,6 – 289,0 |
| 32 | 61 929 | 398,5 | 1 055,4 | 398,5 – 1 517,7 |
| 64 | 96 862 | 325,1 | 631,2 | 325,1 – 1 132,4 |

Profil « joueurs vides » (P50 µs, exécution finale) : 8,9 (1 j), 16,3 (2 j), 29,7 (4 j),
58,4 (8 j), 108,7 (16 j), 223,0 (32 j), 442,9 (64 j).

### 7.3 Banc C — filtrage des ticks (mesuré)

| Cas | Appels | Acceptés | Durée totale | ns / appel | Plage ns/appel (4 exécutions) |
|---|---:|---:|---:|---:|---:|
| ordre | 1 000 000 | 1 000 000 | 0,88 ms | 0,88 | 0,88 – 2,41 |
| désordonnés | 1 000 000 | 350 | 0,92 ms | 0,92 | 0,75 – 3,11 |
| doublons (chaque tick deux fois) | 2 000 000 | 1 000 000 | 2,92 ms | 1,46 | 0,42 – 1,46 |
| passage `u32::MAX → 0` | 1 000 000 | 1 000 000 | 0,86 ms | 0,86 | 0,81 – 7,76 |

### 7.4 Banc D — construction réelle de `EtatReseau` (mesuré)

Partie réelle, rayon 2, aucun rendu. P50 / moy µs (exécution finale) ; plage P50 sur 3 exécutions.

| Joueurs | Sans entité : octets | Sans entité : P50 | Avec 64 créatures, 96 objets, listes : octets | Avec : P50 | Avec : moy | Avec : P50 plage |
|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 376 | 0,2 | 27 341 | 5,2 | 5,5 | 4,7 – 9,7 |
| 2 | 2 415 | 0,2 | 28 380 | 5,6 | 5,9 | 5,0 – 10,1 |
| 4 | 4 493 | 0,3 | 30 458 | 6,0 | 6,2 | 5,4 – 11,0 |
| 8 | 8 713 | 0,6 | 34 678 | 7,0 | 7,3 | 6,0 – 12,5 |
| 16 | 17 104 | 1,4 | 43 069 | 9,6 | 10,3 | 8,3 – 25,6 |
| 32 | 33 944 | 2,9 | 59 909 | 13,2 | 70,0 | 12,2 – 23,0 |
| 64 | 67 634 | 6,0 | 93 599 | 21,7 | 35,9 | 19,1 – 36,8 |

Sans entité, moy µs : 0,2 (1 j), 0,3 (2 j), 0,3 (4 j), 0,6 (8 j), 1,7 (16 j), 3,0 (32 j),
6,2 (64 j). Les compteurs « Joueurs émis », « Créatures émises » et « Objets émis » valaient
exactement le nombre demandé (64 créatures et 96 objets dans le second tableau).

### 7.5 Banc D — accueil d'un invité : blocs modifiés (mesuré)

Résultats **P2, avant le lot P2.1** (ancienne méthode : balayage complet + `gen.column`).
La méthode actuelle (registre par colonne) et ses mesures sont en §19.

Colonne réelle unique (32×32×256), exécution finale :

| Blocs modifiés | `blocs_modifies()` moy | P95 | Max | `Bienvenue` octets | Sérialisation `Bienvenue` moy |
|---:|---:|---:|---:|---:|---:|
| 0 | 0,1 µs | 0,8 µs | 0,8 µs | 1 612 | 2,6 µs |
| 100 | 11 818,1 µs | 16 071,3 µs | 16 071,3 µs | 4 701 | 7,3 µs |
| 1 000 | 6 287,2 µs | 9 218,2 µs | 9 218,2 µs | 33 171 | 43,8 µs |
| 10 000 | 6 942,5 µs | 9 753,4 µs | 9 753,4 µs | 317 295 | 321,3 µs |
| 50 000 | 5 028,7 µs | 6 365,3 µs | 6 365,3 µs | 1 580 071 | 3 735,1 µs |

Plages sur 3 exécutions (moy `blocs_modifies()`) : 100 blocs 11,8 – 21,2 ms ; 1 000 blocs
6,3 – 11,9 ms ; 10 000 blocs 5,2 – 8,8 ms ; 50 000 blocs 5,0 – 6,3 ms.

### 7.6 Ventilation d'un instantané représentatif à 4 joueurs (mesuré)

31 356 octets au total. Somme des composants : 31 086 octets (l'écart de 270 octets vient des
clés JSON et séparateurs).

| Composant | Octets | Part |
|---|---:|---:|
| mobs (64) | 15 074 | 48,1 % |
| drops (96) | 8 406 | 26,8 % |
| joueurs (4) | 4 373 | 13,9 % |
| conteneurs (2) | 999 | 3,2 % |
| levi | 587 | 1,9 % |
| lieux (16) | 273 | 0,9 % |
| sons (6) | 189 | 0,6 % |
| phares (12) | 161 | 0,5 % |
| dards (4) | 157 | 0,5 % |
| nefs (2) | 124 | 0,4 % |
| barques (1) | 107 | 0,3 % |
| optiques (8) | 86 | 0,3 % |
| troc (4) | 84 | 0,3 % |
| chantiers (4) | 82 | 0,3 % |
| celestes (3) | 81 | 0,3 % |
| cadres (3) | 76 | 0,2 % |
| habites (6) | 75 | 0,2 % |
| braises (3) | 47 | 0,1 % |
| equerres (4) | 43 | 0,1 % |
| aubes (3) | 31 | 0,1 % |
| levi_vies | 31 | 0,1 % |

Un joueur seul (sac de 20 piles, équipement) : 1 100 octets.

### 7.7 Banc E — simulation hôte (mesuré)

Exécution finale, `DT = 1/120 s`, 1 500 ticks par ligne, partie neuve par ligne, rayon 4.
« Joueurs actifs » est le compteur `StatsSim.joueurs` au dernier tick.

| Joueurs | Actifs | Tick moy ms | P50 ms | P95 ms | P99 ms | Max ms | TPS effectif | Pas/s | Entités | Colonnes |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 0,017 | 0,007 | 0,020 | 0,043 | 3,110 | 58 384,4 | 58 423,3 | 19 | 137 |
| 2 | 2 | 0,015 | 0,011 | 0,032 | 0,096 | 0,731 | 67 821,9 | 67 867,2 | 19 | 137 |
| 4 | 4 | 0,027 | 0,014 | 0,032 | 0,197 | 3,665 | 37 417,8 | 37 442,8 | 19 | 137 |
| 8 | 8 | 0,051 | 0,020 | 0,049 | 0,921 | 4,659 | 19 716,9 | 19 730,1 | 24 | 137 |
| 16 | 16 | 0,036 | 0,027 | 0,049 | 0,126 | 2,260 | 27 757,0 | 27 775,5 | 19 | 137 |
| 32 | 32 | 0,048 | 0,041 | 0,080 | 0,121 | 1,627 | 20 836,5 | 20 850,4 | 29 | 137 |
| 64 | 64 | 0,177 | 0,119 | 0,212 | 2,187 | 7,030 | 5 698,6 | 5 702,4 | 19 | 137 |

Plages P50 (4 exécutions) : 1 j 0,006 – 0,014 ms ; 4 j 0,010 – 0,020 ms ; 64 j
0,087 – 0,150 ms. Plages de la moyenne : 1 j 0,017 – 0,029 ms ; 4 j 0,027 – 0,041 ms ;
64 j 0,177 – 0,231 ms. Le journal de blocs (`blocs_journal`) valait 0 à chaque ligne.

Appels à 60 images/s (`dt = 1/60 s`, deux pas fixes par appel, 750 appels) :

| Joueurs | Actifs | Appel moy ms | P50 ms | P95 ms | P99 ms | TPS effectif | Pas/s | Entités | Colonnes |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 1 | 0,016 | 0,015 | 0,027 | 0,059 | 60 963,4 | 122 089,5 | 19 | 137 |
| 4 | 4 | 0,053 | 0,023 | 0,055 | 0,851 | 18 940,6 | 37 931,8 | 19 | 137 |

### 7.8 Sauvegarde complète (`Game::save`) (mesuré)

Exécution finale, 8 sauvegardes par point, disque temporaire ext4 :

| Colonnes modifiées | Moy ms | P95 ms | Max ms | `monde.json` octets | Plage moy (4 exécutions) |
|---:|---:|---:|---:|---:|---:|
| 0 | 3,37 | 4,70 | 4,70 | 3 099 | 3,0 – 10,1 |
| 1 | 6,67 | 9,87 | 9,87 | 3 099 | 3,8 – 13,7 |
| 9 | 10,47 | 15,76 | 15,76 | 3 099 | 8,6 – 22,1 |
| 25 | 21,94 | 27,37 | 27,37 | 3 099 | 17,2 – 59,7 |

### 7.9 Banc F — réseau réel en boucle locale (mesuré)

Identique sur les quatre exécutions : 90 instantanés émis, 90 acceptés, 0 obsolète,
0 doublon, 2 822 040 octets UDP émis et reçus, 826 octets TCP reçus à l'accueil,
2 822 866 octets TCP+UDP, 91 messages émis par l'hôte, 0 repli TCP, taille 31 356 octets
(min = moyenne = max), débit montant 927,9 Kio/s, durée réelle 2,97 s.

| Mesure | Exécution finale | Plage (4 exécutions) |
|---|---:|---:|
| Sérialisation hôte : moyenne | 145,8 µs | 145,8 – 807,5 µs |
| Sérialisation hôte : max | 2 033,3 µs | 2 033,3 – 22 817,5 µs |
| Désérialisation invitée : moyenne | 241,3 µs | 241,3 – 839,4 µs |
| Désérialisation invitée : max | 1 735,9 µs | 1 735,9 – 22 171,1 µs |

## 8. Analyse des résultats

### 8.1 Simulation (banc E)

La simulation de l'hôte est **très légère** à l'échelle testée. En P50, un tick coûte 7 µs à
1 joueur, 14 µs à 4 joueurs, 119 µs à 64 joueurs (mesuré). À 120 Hz, cela représente
**calculé** 0,8 ms/s (0,08 % d'un cœur) à 1 joueur, 1,7 ms/s (0,17 %) à 4 joueurs et
14,3 ms/s (1,4 %) à 64 joueurs. Même avec la moyenne (177 µs à 64 joueurs), on reste à
21 ms/s (2,1 %). Le débit maximal mesuré (TPS effectif) va de 5 699 à 67 822 appels/s selon
le nombre de joueurs, très au-dessus des 120 ticks/s nécessaires.

Le coût par invité supplémentaire est d'environ **calculé** 1,7 µs par pas
((119 − 7) / 63 à 64 joueurs, P50), ce qui est cohérent avec un pas de physique simple
(marcher vers l'avant, sans interaction). Les appels à 60 images/s montrent que deux pas
fixes par appel doublent le nombre de pas par seconde (122 089 pas/s à 1 joueur) sans
changer la nature du coût.

Limite de lecture : les invités ne font que marcher et sauter éventuellement ; ils ne
minaient pas, ne posaient pas de blocs, n'ouvraient pas de conteneurs et ne combattaient pas.
Les grands Max (3 à 7 ms) viennent du bruit de la machine virtuelle et non de la simulation.

### 8.2 Sérialisation et désérialisation (bancs A et B)

- La taille croît **linéairement** avec le nombre de joueurs : profil représentatif, de
  28 085 octets (1 j) à 96 862 octets (64 j), soit environ **1 092 octets par joueur**
  (calculé : (96 862 − 28 085) / 63). Le banc D réel donne la même pente : 1 052 octets par
  joueur ((67 634 − 1 376) / 63).
- La sérialisation croît aussi : P50 41,6 µs (1 j) → 295,2 µs (64 j). Le profil « joueurs
  vides » coûte 2,1 µs (1,3 Kio) → 211,8 µs (65,5 Kio) : le coût P50 suit la taille.
- La désérialisation est plus chère que la sérialisation : P50 170,3 µs (1 j) → 325,1 µs
  (64 j) pour le profil représentatif, 8,9 µs → 442,9 µs pour le profil vide. À taille
  égale (4 joueurs, 31 356 octets), P50 désérialisation 184,3 µs contre 90,5 µs en
  sérialisation (mesuré).
- À 30 Hz (cadence réelle des instantanés, lue dans `src/app.rs` : `net_t >= 0.033`),
  la sérialisation représente **calculé** 2,7 ms/s (0,27 % d'un cœur) à 4 joueurs et
  8,9 ms/s (0,9 %) à 64 joueurs en P50 ; la désérialisation chez l'invité 5,5 ms/s (0,55 %)
  à 4 joueurs et 9,8 ms/s (1 %) à 64 joueurs. Ce n'est pas un goulot d'étranglement CPU.
- Le banc F confirme ces chiffres avec de vrais sockets : sérialisation hôte moyenne
  145,8 µs (contre 144,2 µs au banc A pour le même état), désérialisation invitée moyenne
  241,3 µs (contre 250,1 µs au banc B).

### 8.3 Filtrage des instantanés (banc C)

Le contrôle coûte moins de 8 ns par appel sur les quatre exécutions (0,4 à 7,8 ns). En
« désordonnés », 350 appels sur 1 000 000 sont acceptés : c'est le comportement attendu,
seuls les nouveaux maxima d'une fenêtre mélangée passent. Le passage `u32::MAX → 0` accepte
les 1 000 000 d'appels sans erreur (comparaison circulaire). Le filtre est négligeable
devant les 40 à 300 µs de sérialisation.

### 8.4 Construction des instantanés (banc D)

- `etat_reseau()` sans entité : 0,2 µs (1 j, 0,5 % du coût de sérialisation) à 6,0 µs
  (64 j, 2,0 %).
- Avec 64 créatures, 96 objets et les listes globales : 5,2 µs (1 j, 12,5 % de la
  sérialisation) à 21,7 µs (64 j, 7,4 %) P50. Le surcoût fixe des entités et listes en taille
  est de 25 965 octets (27 341 − 1 376 à 1 joueur, mesuré). En temps de construction, il est
  de 5 µs environ à 1 joueur.
- La construction parcourt toutes les créatures et tous les objets pour chaque joueur actif
  (calcul de distance minimum, lu dans `src/game.rs`) : le coût passe de 5,2 µs (1 j) à
  21,7 µs (64 j), ce qui reste très faible, mais cette partie grandit avec le produit
  « entités × joueurs ».

### 8.5 Analyse des instantanés complets (§7 du brief)

**Quelles données sont envoyées à chaque instantané ?** (lu dans `src/game.rs`,
`Game::etat_reseau`) : `tick`, `temps` ; pour chaque joueur actif un `EtatJoueur` complet
(`id`, `pos`, `prev`, `yaw`, `pitch`, `sel`, `hp`, `food`, `air`, `lit`, `inv` (36 piles),
`equipped` (2 piles), `swing`, `sneak`, `tenue`, `open`, `seq_invite`, `bord`, `mort`) ;
`phares` ; `mobs` (créatures à moins de 90 blocs, 64 au plus, triées par distance) ; `nefs` ;
`conteneurs` (contenu complet des coffres et fourneaux ouverts par un joueur actif) ;
`chantiers`, `habites`, `troc`, `goals`, `flags` ; `optiques`, `aubes` ; `drops` (objets à
moins de 48 blocs, 96 au plus) ; `barques` ; `levi` et `levi_vies` ; `dards` ; `celestes` ;
`cadres` ; `equerres`, `braises` ; `lieux` ; `sons` de la dernière image.

**Quelles données sont répétées inutilement ?** (lu dans le code + mesures de ventilation) :

1. Les listes issues de `Meta` sont **clonées en entier à chaque instantané**, sans test de
   changement : `phares`, `chantiers`, `habites`, `troc`, `optiques`, `aubes`,    `cadres`, `equerres`, `braises`, `lieux`. Dans le profil représentatif, elles pèsent ensemble
   958 octets (3,1 % du total), mais une grande carte avec beaucoup de lieux, phares ou
   chantiers augmente ce poids sans aucune modification.
2. Le **sac complet (36 piles) et l'équipement de chaque joueur** sont renvoyés à chaque
   instantané, y compris ceux des autres joueurs et les cases vides. Dans le profil
   représentatif, `joueurs (4)` pèse 4 373 octets dont 1 100 octets pour un joueur ; les
   36 cases du tableau `inv` sont toujours présentes, vides comprises.
3. Les **conteneurs ouverts** renvoient leur contenu complet à chaque instantané (999 octets
   pour un coffre de 20 piles + un fourneau).
4. Les **créatures** renvoient tout leur état d'animation à chaque instantané (64 créatures :
   15 074 octets, soit 48,1 % du total) et les **objets au sol** tout leur état (96 objets :
   8 406 octets, 26,8 %).
5. Les champs `prev` (position au pas précédent) des joueurs et des néfs sont redondants avec
   l'instantané précédent (faible poids).
6. Le **même instantané complet est sérialisé une fois puis envoyé à chaque invité** (lu dans
   `CmdHote::Etat`) : la bande passante est multipliée par le nombre d'invités, sans coût de
   sérialisation supplémentaire.

**La taille augmente-t-elle linéairement avec le nombre de joueurs ?** Oui (mesuré) : voir
8.2, environ 1 050 à 1 090 octets par joueur, avec un socle fixe d'environ 26 Ko pour les
entités et listes du profil représentatif.

**Quel est le coût des entités ?** (mesuré) 64 créatures + 96 objets + listes = 25 965 octets
à 1 joueur (27 341 − 1 376), soit 95,0 % du profil à 1 joueur ; 25 965 octets à 64 joueurs
(93 599 − 67 634), soit 27,7 %. En construction : +5 µs à 1 joueur, +15,7 µs à 64 joueurs
(P50 21,7 contre 6,0 µs) ; en sérialisation, le coût suit la taille.

**Quel est le coût des blocs modifiés ?** (mesuré) `blocs_modifies()` est dominé par un
**balayage complet de chaque colonne modifiée prête** (32×32×256 = 262 144 blocs, plus
`gen.column` pour la colonne de base) : 11,8 à 21,2 ms pour 100 blocs modifiés dans une
colonne, 5,0 à 6,3 ms pour 50 000 blocs dans la même colonne (le temps ne dépend donc pas du
nombre de blocs modifiés, mais du nombre de colonnes balayées). `Bienvenue` pèse 1 612 octets
(0 bloc) à 1 580 071 octets (50 000 blocs), soit ~31 octets par bloc, et sa sérialisation
passe de 2,6 µs à 3,7 ms. `App::reseau_evenements` appelle `blocs_modifies()` sur le fil
principal à chaque connexion d'invité (lu dans le code).

**Quelles données pourraient devenir incrémentales ?**

- sac, équipement, case choisie, état local d'un joueur (déjà couverts dans l'autre sens par
  `EtatLocalInvite` avec numéro de séquence et acquittement) ;
- listes `Meta` statiques (phares, lieux, chantiers, habités, troc, optiques, aubes, cadres,
  équerres, braises) : envoi à l'accueil puis événements ou numéro de révision ;
- contenu des conteneurs ouverts : seulement quand il change ;
- créatures et objets au sol : suivi par identifiant stable, position et état d'animation
  seuls, avec resynchronisation complète périodique ;
- bruitages : déjà événementiels de fait (dernière image), à garder ainsi ;
- positions : `pos` seule suffit, `prev` peut être déduit du tick précédent côté invité.

**Quelles données devraient rester complètes ?**

- l'accueil (`Bienvenue` : `Meta`, blocs modifiés, état initial), qui sert aussi de
  resynchronisation ;
- l'état de jeu critique du joueur (position, orientation, santé, faim, souffle, mort,
  renaissance) au moins périodiquement, pour résister à une perte UDP et à une dérive ;
- une **image clé complète périodique** (par exemple toutes les quelques secondes) reste
  nécessaire pour un protocole différentiel sur UDP.

**Quels seraient les risques d'une synchronisation par delta ?**

- UDP ne garantit ni l'arrivée ni l'ordre : un delta perdu désynchronise durablement sans
  acquittement ni image clé ; il faut un numéro de base par client, des acquittements, un
  rattrapage et des images clés ;
- un invité qui rejoint, qui se reconnecte ou qui change de zone a besoin d'une image
  complète ;
- le débogage et la validation deviennent plus difficiles (dérive silencieuse d'un champ) ;
- la validation de sécurité côté invité (bornes, piles connues, coordonnées finies) doit
  s'appliquer aussi aux deltas ;
- le protocole change : `VERSION_PROTOCOLE` doit passer à 3, ce qui exclut les clients v2 ;
- le coût CPU par client (suivi des acquittements, des identifiants d'entités) augmente côté
  hôte.

**Quelles optimisations devraient attendre après P3 ?** Le protocole delta complet, un format
binaire ou compressé, la gestion d'intérêt par client, l'envoi événementiel des listes
`Meta`, la réduction du contenu des instantanés et l'adaptation de la fréquence. Elles
touchent le protocole ou l'architecture de session ; les faire avant P3 serait à refaire.

### 8.6 Réseau réel (banc F)

Sur boucle locale, 90 instantanés sur 90 arrivent, aucun doublon, aucun obsolète, aucun
repli TCP. 2 822 040 octets UDP = 90 × 31 356 exactement (mesuré). À 33 ms de cadence
(30,3 Hz réels), le débit est de 927,9 Kio/s pour un invité avec le profil représentatif à
4 joueurs (mesuré). **Calculé** pour un hôte avec 3 invités (le maximum supporté) :
3 × 919 Kio/s ≈ 2,7 Mio/s ≈ 22,6 Mbit/s montants en continu. En pratique, ce débit n'est pas
nécessairement atteint si la scène est moins chargée : un état réel à 4 joueurs sans entité
pèse 4 493 octets (banc D), soit 132 Kio/s par invité à 30 Hz (**calculé**).

### 8.7 Accueil et blocs modifiés

*Analyse P2, avant le lot P2.1 ; voir §19 pour la méthode et les mesures actuelles.*

Le coût de `blocs_modifies()` ne dépend pas du nombre de blocs modifiés dans la colonne,
mais du nombre de colonnes modifiées prêtes (une par défaut ici). **Estimé** : avec
50 colonnes modifiées, le balayage prendrait 50 × 5 à 21 ms ≈ 0,25 à 1 s à chaque connexion.
C'est le seul poste mesuré qui dépasse une image (16,7 ms à 60 images/s) de façon nette, et
il s'exécute sur le fil principal de l'hôte (lu dans `src/app.rs`). La sérialisation de
`Bienvenue` reste secondaire (3,7 ms pour 50 000 blocs), mais le message atteint 1,58 Mo.

### 8.8 Sauvegarde

`Game::save` coûte 3,4 ms sans colonne modifiée et 21,9 ms en moyenne pour 25 colonnes
modifiées (17 à 60 ms selon les exécutions ; mesuré). `Game::update` déclenche `save()`
tous les 60 s de temps de jeu (`autosave > 60.0`, lu dans `src/game.rs`), sur le fil de la
boucle. Pour un hôte humain, c'est un à-coup isolé ; pour un serveur dédié à 120 Hz, c'est
un blocage de la boucle de simulation à traiter (P3 ou après).

### 8.9 Variabilité entre exécutions

La taille des états, les compteurs et les nombres d'instantanés sont identiques sur les
quatre exécutions. Les temps varient à cause des préemptions de la machine virtuelle
partagée : par exemple, P50 de sérialisation à 64 joueurs (représentatif) 157,5 / 280,6 /
296,4 / 295,2 µs ; P50 de tick hôte à 64 joueurs 0,119 / 0,150 / 0,087 / 0,119 ms ; P50 de
`blocs_modifies()` pour 100 blocs 14,0 / 21,2 / 11,8 ms (trois exécutions mesurées) ;
sauvegarde 25 colonnes 17,2 à 59,7 ms. Les moyennes et les queues (P95, P99, Max) sont les
plus sensibles : un pic de 3,5 ms sur une sérialisation de 1,3 Kio a été observé. Les
conclusions reposent sur les P50 et sur les tailles, qui sont stables.

## 9. Limites expérimentales

- **États synthétiques (A, B, ventilation)** : les volumes d'inventaire, de créatures, de
  listes et de conteneurs sont choisis pour être représentatifs d'une partie en cours, mais
  ce ne sont pas des captures de parties réelles.
- **Banc E simplifié** : les invités ne font que marcher ; pas de minage, pose, fabrication,
  conteneurs, combat, PVP, mort, barque, Léviathan actif. Les créatures apparaissent selon
  la simulation réelle (19 à 29 entités selon la ligne). La durée mesurée est de 12,5 s de
  jeu par ligne (1 500 ticks), après chargement initial du monde et sans sauvegarde
  automatique déclenchée.
- **Pas de rendu ni d'audio** : aucun coût GPU, aucun `Game::frame`, aucune fenêtre ; les
  mesures ne disent rien du coût de rendu.
- **Banc D** : monde de rayon 2 pour `etat_reseau`, rayon 1 pour `blocs_modifies` ; une
  seule colonne modifiée pour les blocs ; 64 créatures et 96 objets placés à la main.
- **Pas de réseau réel étendu** : le banc F est sur `127.0.0.1` (boucle locale, sans perte,
  sans latence, sans NAT, sans Internet). Les débits « 3 invités » et « 10 à 60 Hz » sont
  calculés, pas mesurés sur un vrai réseau.
- **Pas de perte UDP simulée** : le banc F ne produit aucune perte (90/90 reçus).
- **Machine virtuelle partagée** : 4 vCPU, charge extérieure non contrôlée ; moyennes, P95,
  P99 et Max sont gonflés par des préemptions. Les chiffres ne sont pas transposables tels
  quels à un autre matériel.
- **Disque** : sauvegarde sur le système de fichiers ext4 du bac à sable, caches chauds
  (sauvegarde d'échauffement avant mesure) ; les temps d'écriture réels sur un autre disque
  peuvent différer.
- **Profils Cargo** : seul `release` est exploitable ; l'essai debug `--rapide` n'est qu'un
  test de fumée.
- **8 à 64 joueurs** : au-delà de `MAX_JOUEURS = 4`, les scénarios sont exploratoires et
  utilisent `assurer_joueur` directement ; le jeu ne permet pas ces parties aujourd'hui.
- **Sauvegarde** : seuls `monde.json` et 0 à 25 colonnes modifiées sont mesurés ; le nombre
  de régions, leur taille réelle et la compression ne sont pas détaillés ici.
- **Instrumentation** : le chronométrage des enveloppes `update`/`update_hote` et les
  compteurs atomiques font partie des temps mesurés (surcoût non isolé).

## 10. Principaux goulots d'étranglement identifiés

Classés par importance pour la suite (FanalServer, plus de joueurs, Internet) :

1. **Instantané complet périodique : bande passante** (mesuré + calculé). 28 085 à
   96 862 octets par instantané selon le profil et le nombre de joueurs ; à 30 Hz, 823 Kio/s
   à 2 838 Kio/s par invité (profil représentatif), soit 22,6 Mbit/s montants pour 3 invités
   à 4 joueurs (calculé). Limite dure : au-delà de 60 000 octets, l'instantané quitte l'UDP et
   part en TCP (banc A : profil représentatif à 32 joueurs = 61 929 octets ; banc D réel :
   32 joueurs avec 64 créatures + 96 objets + listes = 59 909 octets, 64 joueurs = 93 599
   octets). C'est le principal obstacle à la montée en joueurs et au jeu sur Internet.
2. **`Game::blocs_modifies()` à chaque accueil** (mesuré). 11,8 à 21,2 ms pour une colonne
   modifiée contenant 100 blocs, indépendamment du nombre de blocs ; proportionnel au nombre
   de colonnes modifiées prêtes (estimé : 0,25 à 1 s pour 50 colonnes). Exécuté sur le fil
   principal à chaque connexion ; `Bienvenue` atteint 1,58 Mo pour 50 000 blocs.
3. **Sauvegarde synchrone sur la boucle** (mesuré). 21,9 ms en moyenne pour 25 colonnes
   modifiées (17 à 60 ms selon les exécutions), déclenchée tous les 60 s de jeu par
   `Game::update`. À traiter pour un serveur sans fenêtre à 120 Hz.
4. **Sérialisation / désérialisation JSON** (mesuré, secondaire aujourd'hui). 41,6 à
   295,2 µs (sérialisation) et 170,3 à 325,1 µs (désérialisation) par instantané P50, soit
   0,3 à 1 % d'un cœur à 30 Hz. La désérialisation est 2 à 3 fois plus chère que la
   sérialisation à taille égale ; elle est payée par chaque invité, pas par l'hôte.
5. **Construction du snapshot** (mesuré, négligeable). 0,2 à 6,0 µs sans entité, 5,2 à
   21,7 µs avec entités et listes.
6. **Simulation** (mesuré, non goulot). P50 de 7 à 119 µs par tick (1 à 64 joueurs),
   capacité 5 699 à 67 822 ticks/s ; très loin des 120 Hz nécessaires. À revérifier avec des
   invités qui interagissent (minage, pose, combat).
7. **Filtrage des ticks** (mesuré, négligeable). Moins de 8 ns par appel.

## 11. Recommandations classées par priorité

1. **Priorité 1 — réduire le coût par accueil (`blocs_modifies`)** : conserver par colonne
   la liste des positions modifiées (ou un différentiel précalculé) au lieu de balayer
   262 144 blocs et de régénérer la colonne de base à chaque invité. Bénéfice mesurable :
   faire passer l'accueil de 5 à 21 ms par colonne modifiée à quelques microsecondes.
   Nécessite de vérifier le format de sauvegarde (aucune modification de format n'est
   nécessaire si le différentiel est reconstruit au chargement d'une colonne modifiée).
2. **Priorité 1 — mesurer en conditions réelles la bande passante** : utiliser
   `Hote.stats` (banc F, instrumentation P2) dans une vraie partie à 2–4 joueurs, sur LAN
   puis Internet, pour confirmer les débits calculés (919 Kio/s par invité à 30 Hz avec le
   profil représentatif) et le taux de repli TCP (`etats_tcp_lourds`, `replis_tcp`).
3. **Priorité 2 — protocole plus léger (après P3)** : delta pour les joueurs, listes
   `Meta`, conteneurs, créatures et objets, avec image clé périodique ; éventuellement
   format binaire/compressé à évaluer par mesure. À faire dans une crate `fanal-protocol`
   avec tests et passage de `VERSION_PROTOCOLE` à 3.
4. **Priorité 2 — sauvegarde non bloquante pour le serveur** : écriture hors de la boucle
   de simulation (copie ou double tampon), ou au minimum un budget par tick, avec mesure de
   la latence de tick pendant l'écriture.
5. **Priorité 3 — fréquence d'envoi réglable** : 30 Hz est codé en dur (`0.033` dans
   `src/app.rs`) ; rendre la fréquence configurable et la mesurer (débit contre réactivité)
   une fois le serveur dédié en place. Ne pas changer la valeur à l'aveugle.
6. **Priorité 3 — compléter les mesures** : perdre des paquets volontairement (proxy UDP),
   tester des invités qui interagissent, mesurer la latence aller-retour perçue.

## 12. Optimisations à réaliser maintenant

Au sens « avant P3, sans changement de protocole » :

- **`blocs_modifies()`** : suppression du balayage complet par colonne (voir priorité 1).
  C'est la seule optimisation à la fois mesurée comme coûteuse (5 à 21 ms) et sans impact
  protocole. Elle demande de stocker le différentiel par colonne ; à faire avec un test
  dédié (0, 100, 50 000 blocs, plusieurs colonnes) et le banc D existant comme garde-fou.
- **Rien d'autre n'est justifié immédiatement** : la simulation, le filtrage, la construction
  et la sérialisation sont largement dans le budget d'une image à 4 joueurs. Réduire la
  fréquence des instantanés ou leur contenu modifierait le comportement et le protocole sans
  mesure en conditions réelles.

## 13. Optimisations à reporter après P3

- Protocole delta complet (joueurs, listes, conteneurs, créatures, objets) avec image clé
  périodique et `VERSION_PROTOCOLE` 3.
- Format de sérialisation plus compact (binaire) ou compression, après comparaison mesurée
  avec le JSON actuel.
- Gestion d'intérêt par invité (n'envoyer que ce qui est utile à chaque joueur) et
  éventuellement fréquence réduite pour les entités lointaines.
- Envoi événementiel des listes `Meta` inchangées.
- Suppression des champs redondants (`prev`, inventaires complets des autres joueurs).
- Sauvegarde asynchrone (si elle n'a pas été faite avant).
- Maillage désactivable dans `World` en mode serveur (aujourd'hui les ouvriers calculent
  des maillages même sans `Renderer` ; le banc a dû vider les files `meshes` et `far`), afin
  que le serveur sans fenêtre n'y consacre pas de CPU.

## 14. Conditions nécessaires pour créer FanalServer

### Ce qui est déjà vrai aujourd'hui (mesuré par les bancs D, E et sauvegarde)

- `Game::open`, `Game::update`, `Game::update_hote`, `Game::etat_reseau`, `Game::blocs_modifies`,
  `Game::save`, `Hote` et `Invite` fonctionnent **sans `Renderer`, sans fenêtre, sans audio et
  sans GPU**. Le banc E exécute 1 500 ticks d'hôte réels sans jamais appeler `Game::frame`.
- `fanal --bench` montre qu'un point d'entrée sans rendu est possible : l'aiguillage se fait
  dans `tools::run` avant `Renderer::instance()`.
- La simulation de l'hôte tient très largement 120 Hz (P50 7 à 119 µs par tick).

### Ce qui manque (lu dans le code)

- **Une boucle de session hôte sans fenêtre** : aujourd'hui c'est `App::tick` qui orchestre
  `reseau_evenements()`, `update_hote`, l'envoi du journal de blocs, la signature des néfs et
  l'envoi de l'instantané toutes les 33 ms, avec le rythme des images winit. Il faut extraire
  cette logique dans une structure (par exemple `SessionHote`) sans dépendance à `App`, à la
  souris, au clavier ou à l'écran.
- **Une horloge de serveur** : `update_hote` avance par pas fixes de 1/120 s, mais c'est
  l'appelant qui fournit `dt` à chaque image. Le serveur doit cadence lui-même ses pas
  (horloge monotone, sommeil jusqu'à l'échéance, rattrapage borné à 12 pas comme
  `update_hote`).
- **Un mode sans maillage** : `World` lance des ouvriers qui génèrent et maillent les
  colonnes dès qu'elles sont demandées (`world.meshes`, `world.far`) ; le banc a vidé ces
  files. Un serveur doit charger et simuler les colonnes sans produire de maillages.
- **La gestion des entrées sans `winit`** : `Game::update_hote` prend un `Option<&Input>` de
  l'hôte (sans objet pour un serveur dédié : `None` ou une entrée neutre) et des
  `EntreeJoueur` pour les invités ; `Input` et `KeyCode` viennent de `winit` (types
  seulement). Il faudra décider si le serveur garde ces types ou une entrée neutre.
- **L'arrêt propre** : sur signal (Ctrl-C, SIGTERM), arrêter `Hote`, prévenir les invités,
  sauvegarder, fermer. `Hote` et `Game::save` existent ; l'ordonnancement reste à écrire.
- **L'accueil** : `Bienvenue` est construit dans `App::reseau_evenements` (copie de `Meta`,
  `blocs_modifies`, `Nefs`) ; cette logique doit vivre dans `SessionHote`.
- **Les options de lancement** : monde à ouvrir (dossier de sauvegarde), port, nom, PVP,
  sauvegarde automatique.

### « Ne crée pas de fenêtre » et « ne dépend plus des bibliothèques graphiques »

Ce sont deux étapes distinctes :

1. **Ne crée pas de fenêtre ni de son à l'exécution** : dans le paquet actuel, un binaire
   `fanal-server` peut appeler `Game` et `Hote` sans jamais créer d'`EventLoop` winit, de
   `Renderer` wgpu ni de flux cpal. C'est ce que fait déjà le banc. Mais le binaire reste
   lié aux bibliothèques graphiques (wgpu, winit, cpal sont compilées et liées dans le même
   paquetage, et `main.rs` déclare encore `render`, `audio`, `app`).
2. **Ne dépend plus des bibliothèques graphiques à la compilation** : il faut sortir la
   simulation, le monde, le protocole et le serveur dans des crates sans `wgpu`, `winit` ni
   `cpal` (par exemple `fanal-core`, `fanal-world`, `fanal-protocol`, `fanal-server`), le
   binaire du jeu (`fanal`) et `fanal-client`/`fanal-render` dépendant seuls de ces crates
   pour l'affichage et l'audio. Alors `cargo tree -p fanal-server` ne montre plus aucune
   dépendance graphique, et le serveur peut être compilé sur une machine sans Vulkan ni ALSA.

## 15. Risques de régression

- **Instrumentation dans les chemins chauds** : `Game::update` et `Game::update_hote` sont
  devenus des enveloppes ; elles ajoutent deux `Instant::now()` par tick et un parcours des
  entités/joueurs pour les compteurs (inclus dans les mesures, coût non isolé). `Game::update`
  en solo compte désormais un tick et un pas ; aucun changement de logique de jeu.
- **Champ `stats` sur `Game`, `Hote`, `Invite`** : non sérialisé, non affiché, sans effet sur
  les règles ; un oubli d'initialisation serait refusé à la compilation (littéral `Game`
  unique).
- **Compteurs atomiques `Relaxed`** : cohérents pour un rapport, pas pour une décision de jeu ;
  les tests vérifient les compteurs après stabilisation. `joueurs_connectes` est incrémenté à
  l'attribution d'un numéro et décrémenté uniquement pour un client qui avait un numéro : pas
  de déséquilibre attendu.
- **Refactor du filtre** : `classer_instantane` et `instantane_plus_recent` conserve le même
  comportement booléen ; les 15 tests réseau (dont les tests P1 et le test de compteurs)
  passent.
- **Banc F et test réseau** : dépendent de ports éphémères et de `127.0.0.1` ; le test
  `statistiques_reseau_comptent_octets_instantanes_et_repli` a été lancé 3 fois de suite avec
  succès. Le classement doublon/obsolète dépend de l'ordre d'arrivée UDP/TCP ; le test vérifie
  le total (3 rejetés) et la présence d'au moins un doublon et d'un obsolète, pas un compte
  figé par type.
- **Compatibilité protocole** : `VERSION_PROTOCOLE` reste 2, `Bonjour`/`Bienvenue` inchangés,
  sauvegardes inchangées (`src/save.rs` non modifié). Un client ou hôte P1 reste compatible.
- **Fonctionnalité `robot`** : `src/bench.rs` n'est compilé que derrière `feature = "robot"` ;
  `tools::run` aiguille `--bench` avant toute création de `Renderer`. Sans `robot`, une
  invocation `fanal --bench` n'est pas reconnue comme un cas spécial (la fonctionnalité n'est
  pas activée) : c'est voulu.
- **`assert!` sur les identifiants d'objets du banc** : si la table d'objets change, le banc
  s'arrête avec un message clair ; les tests ne sont pas concernés.
- **Documentation** : `RAPPORT-MULTIJOUEUR.md` et `docs/ARCHITECTURE.md` décrivent le
  multijoueur existant ; les ajouts P2 sont limités à une note de mesures et à ce document.

## 16. Vérifications exécutées

Toutes exécutées dans le dossier de travail, avec les variables d'environnement de la chaîne
d'outils (ALSA locale). Les journaux sont disponibles dans `/tmp/p2-*.log` de la session.

| Commande | Code de sortie | Résultat |
|---|---:|---|
| `cargo fmt --all -- --check` | 0 | aucun écart |
| `cargo check --locked --all-targets` | 0 | aucune erreur |
| `cargo check --locked --all-targets --features robot` | 0 | aucune erreur |
| `cargo clippy --locked --all-targets -- -D warnings` | 0 | aucun avertissement |
| `cargo clippy --locked --all-targets --features robot -- -D warnings` | 0 | 5 erreurs Clippy corrigées dans `src/bench.rs` (`sort_by_key`, conversions inutiles, `let` sur `sleep`), puis 0 |
| `cargo test --locked` | 0 | 56 réussis, 0 échec |
| `cargo test --locked reseau::tests` | 0 | 15 réussis, 0 échec |
| `cargo test --locked -p fanal-launcher` | 0 | 23 réussis, 0 échec |
| `cargo run --locked --features robot -- --bench --rapide` | 0 | essai de fumée debug, tous les bancs exécutés |
| `cargo build --release --locked --features robot` | 0 | binaire release |
| `./target/release/fanal --bench` | 0 | quatre exécutions complètes (54 s, 34 s, 39 s, 23 s) |

Non exécutés dans cet environnement : scénarios du robot (`multi`, `coop`, etc.) et essais
avec fenêtre, faute de serveur d'affichage et de pilote Vulkan (même limite que pour P1).
Aucun test n'est présenté comme réussi s'il n'a pas été lancé.

## 17. Préparation du lot P3

> **Mise à jour P3 :** les étapes 1 à 4 sont réalisées (bibliothèque, `SessionHote`, mode sans maillage, binaire `fanal-server`) ; l'étape 5 (crates séparées) reste à faire. Mesures P3 : §20 ; mode d'emploi : `docs/SERVEUR-DEDIE.md`.

Objectif de P3 : créer `src/lib.rs`, alléger `main.rs`, extraire une session hôte sans
fenêtre, isoler la simulation de l'interface, préserver le multijoueur, créer un premier
binaire `fanal-server` qui ne crée ni fenêtre ni audio, puis retirer les bibliothèques
graphiques de sa compilation. Étape par étape, avec un point de contrôle après chacune :

**Étape 0 — gel des mesures.** Conserver la sortie de `./target/release/fanal --bench`
(base de comparaison) et `/tmp/verifs-p2.sh` adapté en script de vérification P3. Aucun
changement de comportement ni de protocole pendant P3 (hors corrections explicitement
listées).

**Étape 1 — `src/lib.rs`, `main.rs` allégé, sans déplacement de fichiers.**
- Créer `src/lib.rs` avec les déclarations `pub mod` des modules actuels (dont `app`,
  `render`, `audio`, `tools`, `reseau`, `game`, `world`, etc.) et y déplacer le code
  d'orchestration aujourd'hui dans `main.rs` (fonction `pub fn lancer()` ou équivalent).
- `src/main.rs` devient un mince binaire : `fn main() { fanal::lancer() }`.
- Les chemins internes `crate::...` des modules fonctionnent à l'identique puisque le
  paquetage expose une bibliothèque `fanal` ; le binaire reste compilé avec les mêmes
  fonctionnalités par défaut.
- Contrôle : mêmes tests (56 + 23), mêmes sorties de banc, aucun changement de fichier de
  sauvegarde. Le binaire `fanal` dépend encore de wgpu/winit/cpal (crates inchangées).

**Étape 2 — session hôte sans fenêtre (`SessionHote`).**
- Extraire de `App` les champs et méthodes propres à l'hôte : `Game`, `Hote`, entrées
  distantes en attente, noms, `net_t`, `pvp`, traitement des événements réseau
  (`Connexion` → `assurer_joueur`, `Bienvenue` avec `Meta` + `blocs_modifies` + `Nefs`,
  `Entree`, `EtatLocal`, `Deconnexion`), avancement (`update_hote`), envoi du journal de
  blocs (`Bloc`/`Blocs`), signature des néfs, envoi de l'instantané toutes les 33 ms (ou
  cadence configurable), sauvegarde.
- `App::tick` délègue à `SessionHote::tick(dt, inp_hote)` pour les mêmes effets visibles
  qu'aujourd'hui : le mode hébergé par l'interface ne change pas.
- Ajouter une méthode de boucle autonome `SessionHote::boucle()` cadencée par horloge
  monotone (pas fixe 1/120 s, sommeil jusqu'à l'échéance, 12 pas au plus par réveil) qui
  n'appelle jamais `Renderer`, `App` ni winit.
- Contrôle : tests `multi`/`coop` (si environnement graphique disponible) et tests unitaires,
  banc E inchangé.

**Étape 3 — simulation isolée de l'interface.**
- Vérifier que `Game::update_hote`, `Game::update` (hôte/solo), `etat_reseau`,
  `blocs_modifies`, `save` n'appellent aucun code de rendu. Ajouter un mode sans maillage à
  `World` (drapeau dans `World::new_mode`/`Game::open`) pour que les ouvriers ne calculent
  pas `meshes`/`far` quand `Renderer` n'existe pas ; le banc E pourra alors ne plus vider
  les files.
- Découpler la liste de bruitages (`sfx`) : `Game` la remplit, le serveur la transmet dans
  l'instantané, le client la joue ; déjà le cas, à préserver.
- Contrôle : banc E avec et sans maillage (coût du chargement hors boucle), tests inchangés.

**Étape 4 — premier binaire `fanal-server` (dans le paquetage actuel).**
- Ajouter `[[bin]] name = "fanal-server" path = "src/bin/fanal_server.rs"` (même paquet,
  même `Cargo.toml`, aucune nouvelle dépendance).
- Arguments minimaux : `--monde <nom>` (ou dossier de sauvegarde), `--port <n>` (7777 par
  défaut, 0 pour essai), `--nom <texte>`, `--sans-upnp` ; refus explicite si le monde
  n'existe pas.
- Déroulé : ouvrir `Store::root()`/`Game::open(Some(dir), meta, rayon)` avec le mode sans
  maillage, attendre que le monde soit prêt, créer `Stream`/`Hote::demarrer_nomme(port, nom)`
  (sans UPnP si demandé), lancer `SessionHote::boucle()`, installer un gestionnaire Ctrl-C
  (drapeau atomique) qui arrête la boucle, envoie `Arreter` à `Hote` (donc `Ferme` aux
  invités), sauvegarde et quitte.
- Ce binaire **ne crée ni fenêtre, ni renderer, ni audio** : il peut tourner sur un serveur
  Linux sans affichage (à vérifier par un essai réel avec un client sur une autre machine).
- Contrôle de non-régression : `fanal` (jeu) inchangé, tests inchangés, `fanal-server`
  démarre, accepte un invité P1 (protocole 2), sauvegarde, s'arrête et redémarre sur le même
  monde sans perte (blocs compris).

**Étape 5 — retrait des dépendances graphiques de la compilation du serveur.**
- Créer les crates dans l'ordre : `fanal-protocol` (types réseau, message, `classer_instantane`,
  `StatsReseau`, `VERSION_PROTOCOLE` ; dépend de `serde`, `serde_json`) ; `fanal-world`
  (blocs, generation, `World`, `Store`, sauvegarde) ; `fanal-core` (items, joueur, mobs,
  survie, `Game`, `StatsSim` ; dépend de `fanal-world` et `fanal-protocol` ; aucune
  dépendance à `winit`, `wgpu`, `cpal`) ; `fanal-server` (binaire, dépend de `fanal-core`
  et `fanal-protocol`) ; le jeu `fanal` (binaire) et éventuellement `fanal-client` /
  `fanal-render` gardent `winit`, `wgpu`, `cpal` et dépendent de `fanal-core`.
- Le point délicat est `winit::keyboard::KeyCode` dans `Input`/`Game` (types seulement) :
  soit `fanal-core` accepte une dépendance de types sans fenêtre, soit le serveur utilise une
  entrée neutre dérivée (par exemple `EntreeJoueur` seulement, l'hôte recevant `None`).
  Décider à l'étape 2 selon l'ampleur réelle.
- Contrôle : `cargo tree -p fanal-server` sans `wgpu`, `winit`, `cpal`, `alsa` ; compilation
  de `fanal-server` sur une machine sans ALSA ni Vulkan ; tests des crates ; parité des
  sorties de banc (le même `--bench` peut appeler `fanal_core` directement).

**Étape 6 — après P3 seulement.** Protocole delta (version 3), format binaire/compressé,
sauvegarde asynchrone, fréquence d'instantané configurable, gestion d'intérêt par client,
optimisation de `blocs_modifies` (si elle n'a pas été faite avant).

**Correction à intégrer tôt (P3 ou mini-lot C) :** `blocs_modifies()` par différentiel par
colonne (section 12), car le balayage complet coûte 5 à 21 ms par colonne modifiée à chaque
accueil et ce coût serait encore plus visible dans un serveur dédié.

## 18. Recommandation finale

**B — passer directement à P3**, avec la correction `blocs_modifies` traitée comme
première tâche de P3 (ou dans un mini-lot C réduit à ce seul point si l'on veut que P3 reste
uniquement structurel).

Arguments :

1. **Aucun goulot CPU immédiat dans le jeu à 4 joueurs.** Simulation : P50 7 à 14 µs par
   tick (banc E), soit moins de 0,2 % d'un cœur à 120 Hz. Filtrage : moins de 8 ns par
   appel. Construction d'instantané : 5 à 6 µs avec entités. Sérialisation : 90,5 µs P50 à
   4 joueurs, soit 0,27 % d'un cœur à 30 Hz (calculé). Désérialisation : 184,3 µs P50,
   0,55 % d'un cœur chez l'invité (calculé). Optimiser ces postes avant P3 n'apporterait
   rien de visible.
2. **Les vrais problèmes mesurés sont architecturaux ou protocolaires.**
   - La bande passante des instantanés complets (919 Kio/s par invité à 30 Hz avec le profil
     représentatif, 22,6 Mbit/s montants pour 3 invités, calculé ; seuil de 60 000 octets
     dépassé entre 32 et 64 joueurs) exige un changement de protocole (delta, image clé,
     liste événementielle) qui doit être conçu et testé **après** l'extraction des crates,
     pas dans le monolithe actuel. Le brief interdit d'ailleurs un protocole delta complet
     en P2.
   - La sauvegarde synchrone (22 ms pour 25 colonnes) et l'absence de boucle de tick sans
     fenêtre sont précisément ce que P3 doit résoudre pour `FanalServer`.
3. **P3 apporte la structure qui rend les optimisations mesurables et sûres** : une
   `SessionHote` sans fenêtre, un binaire `fanal-server` sans rendu, des crates séparées
   permettant de tester le protocole seul, et l'instrumentation P2 déjà en place
   (`StatsReseau`, `StatsSim`, `--bench`) pour comparer avant/après.
4. **C (mini-lot correctif) se justifie seulement pour `blocs_modifies`.** Le balayage
   complet (11,8 à 21,2 ms pour une colonne modifiée, estimé 0,25 à 1 s pour 50 colonnes)
   est un défaut localisé, sans changement de protocole, qui pénalise déjà l'accueil d'un
   invité. S'il est préféré hors de P3, ce lot C doit se limiter à ce point (et
   éventuellement à la sauvegarde non bloquante), sans toucher au protocole ni à l'interface.
5. **A (optimiser immédiatement) n'est pas justifié** par les mesures : les seuls postes
   coûteux (bande passante des instantanés, delta, liste `Meta`) impliqueraient une
   réécriture du protocole avant le refactoring, avec un risque de régression élevé et un
   travail à refaire dans les crates.

En résumé : **P3 maintenant**, avec en tête de liste `blocs_modifies`, le mode sans maillage
pour le serveur, et l'utilisation des compteurs P2 pour mesurer la suite.

## 19. P2.1 — suivi différentiel des blocs modifiés (mesuré)

Le lot P2.1 remplace le balayage complet de `Game::blocs_modifies()` par un cache par
colonne. Les sections 7.5, 8.7, 10, 11 et 18 gardent les mesures **avant** (P2) ; ce qui
suit est **après**. Aucun commit n'a été créé.

### 19.1 Fonctionnement

- `Column.diff: Vec<(u32, State)>` : positions modifiées de la colonne, triées par index
  `y << 10 | z << 5 | x` (même ordre que le balayage y, z, x), avec le bloc naturel.
- **Mise à jour** : `World::set` est le seul chemin d'écriture des blocs d'une colonne
  chargée ; il tient `diff` dans la même opération que `blocks` (recherche dichotomique :
  insertion si la position n'était pas encore modifiée, retrait si le nouveau bloc est le
  bloc naturel). `modified` reste monotone (une colonne modifiée puis revenue à la nature
  reste marquée à sauvegarder, comme avant).
- **Initialisation** : colonne neuve → `diff` vide. Colonne chargée depuis le `Store` →
  `diff` reconstruit dans l'ouvrier de génération (`Job::Gen`, hors fil principal) en
  comparant les blocs à `gen.column`, puis remplacé avec `blocks` dans `Done::Gen`.
- **Invalidation / reconstruction** : `Done::Gen` remplace atomiquement `blocks`, `modified`
  et `diff` ; il n'y a pas d'autre invalidation. Changement de rayon ou déchargement : la
  colonne est retirée avec son cache ; au retour, elle est relue du `Store` et reconstruite.
- **Vérification** : `Game::blocs_modifies_reference()` (ancien corps, sous
  `#[cfg(any(test, feature = "robot"))]`) sert aux tests et aux bancs ; aucun appel en
  production.
- **Sauvegarde** : format inchangé (`Store` écrit toujours la colonne complète compressée
  par région) ; aucune migration.
- **Mémoire** : une entrée = 8 octets (`(u32, u16)`) ; capacité d'un `Vec` au plus ~2× la
  longueur ; borne dure 262 144 entrées par colonne = 2 Mio (colonne entièrement modifiée).
  `World::diff_entrees()` et `World::diff_octets()` (capacité allouée) servent aux tests et
  au banc.

### 19.2 Tests (`src/game.rs`, 5 tests, sans GPU)

`registre_des_blocs_modifies_cas_simples` (aucune modification, un bloc, même valeur
réécrite, modifications répétées, retour à la nature, plusieurs blocs),
`registre_des_blocs_modifies_plusieurs_colonnes` (4 colonnes, ordre y/z/x, mémoire),
`registre_des_blocs_modifies_survit_au_dechargement_et_a_la_sauvegarde` (déchargement →
`Store` en mémoire → rechargement, puis `save` → nouvelle partie → rechargement disque),
`registre_des_blocs_modifies_grande_colonne` (10 000 blocs, cohérence et mémoire),
`registre_des_blocs_modifies_accueil_multijoueur` (accueil : `Bienvenue` aller-retour JSON,
`recevoir_bloc` avant chargement → `blocs_attente`, puis application). Chaque test compare
`blocs_modifies()` à `blocs_modifies_reference()` (égalité exacte, même ordre).

### 19.3 Banc comparatif

Commande : `cargo build --release --locked --features robot` puis
`./target/release/fanal --bench` (3 exécutions complètes, code 0, ~13 s chacune).
Méthode : partie réelle (graine `fanal-banc-blocs`, rayon 2), `attendre_monde` (monde prêt
et **ouvriers inactifs**), même partie pour les deux méthodes, échauffement 10 % (au moins
2 appels), 10 itérations mesurées pour l'ancienne méthode et 500 pour le registre.
`gen.column` seul (base de la colonne centrale) : P50 3 065 / 3 155 / 3 440 µs sur les
3 exécutions. `Bienvenue` (taille, sérialisation) et mémoire : 5 itérations.

**Exécution 1 (brute, en µs) :**

| Cas | Col. | Blocs | It. anc. | Anc. moy | Anc. P50 | Anc. P95 | Anc. min | Anc. max | It. reg. | Reg. moy | Reg. P50 | Reg. P95 | Reg. min | Reg. max |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 bloc | 0 | 0 | 10 | 0,1 | 0,1 | 0,1 | 0,1 | 0,1 | 500 | 0,09 | 0,08 | 0,12 | 0,07 | 5,55 |
| 1 bloc | 1 | 1 | 10 | 3 197,6 | 3 174,0 | 3 303,6 | 3 163,2 | 3 303,6 | 500 | 0,09 | 0,09 | 0,09 | 0,08 | 2,74 |
| 100 blocs | 1 | 100 | 10 | 3 194,6 | 3 180,5 | 3 266,1 | 3 167,6 | 3 266,1 | 500 | 0,48 | 0,46 | 0,50 | 0,44 | 4,55 |
| 1 000 blocs | 1 | 1 000 | 10 | 3 235,5 | 3 217,8 | 3 287,0 | 3 211,8 | 3 287,0 | 500 | 2,82 | 2,79 | 2,92 | 2,65 | 9,72 |
| 10 000 blocs | 1 | 10 000 | 10 | 3 258,6 | 3 239,3 | 3 340,7 | 3 221,4 | 3 340,7 | 500 | 21,50 | 21,52 | 22,14 | 20,70 | 26,17 |
| 50 000 blocs | 1 | 50 000 | 10 | 3 389,5 | 3 310,6 | 3 771,0 | 3 265,0 | 3 771,0 | 500 | 112,84 | 110,20 | 123,76 | 108,92 | 173,26 |
| 9 col. × 200 blocs | 9 | 1 800 | 10 | 43 804,7 | 41 270,1 | 61 191,6 | 40 499,4 | 61 191,6 | 500 | 4,36 | 4,13 | 4,37 | 4,03 | 32,79 |

**Charge utile, registre, préparation (identiques sur les 3 exécutions sauf la sérialisation) :**

| Cas | Modifs émises | `Bienvenue` octets | Sérialisation `Bienvenue` P50 µs (exéc. 1) | Entrées du registre | Mémoire du registre (octets) | Préparation `World::set` ms |
|---|---:|---:|---:|---:|---:|---:|
| 0 bloc | 0 | 1 612 | 2,2 | 0 | 0 | 0,00 |
| 1 bloc | 1 | 1 641 | 2,3 | 1 | 32 | 0,00 |
| 100 blocs | 100 | 4 701 | 5,4 | 100 | 1 024 | 0,01 |
| 1 000 blocs | 1 000 | 33 171 | 32,8 | 1 000 | 8 192 | 0,07 |
| 10 000 blocs | 10 000 | 317 295 | 300,2 | 10 000 | 131 072 | 2,30 |
| 50 000 blocs | 50 000 | 1 580 071 | 1 524,1 | 50 000 | 524 288 | 58,09 |
| 9 col. × 200 blocs | 1 800 | 55 729 | 57,8 | 1 800 | 18 432 | 0,12 |

**Plages de P50 sur les 3 exécutions (µs, mesuré) :**

| Cas | Ancienne méthode | Registre | Gain P50 (exéc. 1, calculé) |
|---|---:|---:|---:|
| 0 bloc | 0,1 – 0,1 | 0,08 – 0,10 | — (sous la µs) |
| 1 bloc | 3 174 – 3 513 | 0,09 – 0,11 | ×36 483 (sous la µs) |
| 100 blocs | 3 181 – 3 423 | 0,45 – 0,46 | ×6 899 |
| 1 000 blocs | 3 218 – 3 336 | 2,59 – 2,79 | ×1 155 |
| 10 000 blocs | 3 239 – 3 467 | 21,05 – 21,78 | ×151 |
| 50 000 blocs | 3 221 – 3 474 | 110,20 – 112,51 | ×30 |
| 9 col. × 200 blocs | 41 270 – 44 530 | 4,10 – 4,20 | ×9 988 |

Les tailles de `Bienvenue` sont identiques à celles de P2 (1 580 071 octets pour 50 000
blocs) : le protocole et le contenu du message n'ont pas changé. La préparation cumulée
de 50 000 `World::set` (insertion triée, jusqu'à 50 000 entrées dans un `Vec`) prend 58 à
62 ms ; c'est le coût de la construction d'un quart de colonne par un joueur, pas celui de
l'accueil. Pic isolé sur l'exécution 3 (registre, 50 000 blocs, max 21 204 µs, moy 209 µs) :
bruit de la VM partagée, P50 stable à 110,6 µs.

### 19.4 Pourquoi P2 annonçait 5 ms pour 50 000 blocs et 12 à 21 ms pour 100 blocs

Dans le banc P2, le temps de `blocs_modifies()` ne dépendait presque pas du nombre de blocs
modifiés : il valait `gen.column` + balayage de 262 144 blocs + `push` des blocs modifiés,
soit ~3 ms quel que soit le nombre de blocs (le `push` de 50 000 éléments ajoute ~0,1 ms).
L'ancien banc n'avait **ni échauffement ni attente des ouvriers** : il ouvrait la partie en
rayon 1 et n'attendait que la colonne centrale (`loaded(x0, z0)`), alors que la file de
l'ouvrier contenait encore la génération, l'éclairage et le maillage des 34 autres
colonnes. Le cas « 100 blocs », mesuré en premier juste après cette attente partielle, a
été chronométré pendant que les ouvriers travaillaient sur les 4 vCPU ; les cas « 10 000 »
et « 50 000 », mesurés plus tard, une fois la file vidée, ont été chronométrés au calme
(~5–6 ms, avec seulement 10 itérations sans échauffement). L'inversion 100 → 50 000 est
donc un **effet de l'ordre des mesures et de l'activité des ouvriers**, pas une propriété de
l'algorithme. Le nouveau banc le confirme : avec les ouvriers inactifs et un échauffement,
l'ancienne méthode est plate (3,17 à 3,47 ms P50 de 0 à 50 000 blocs, `gen.column` seul
= 3,06 à 3,44 ms), et le registre croît avec le nombre de blocs (0,08 µs → 110 µs).
L'ancien journal P2 ne traçait pas l'activité des ouvriers : c'est l'explication la plus
cohérente avec les mesures, pas une preuve directe de l'état des ouvriers à ce moment-là.

### 19.5 Limites

- VM partagée (4 vCPU Xeon E-2386G, 8 Gio, Linux 7.0, rustc 1.101.0) : P95 et max gonflés
  par le bruit ; le P50 est la valeur de référence. Durées en µs, non reproductibles au dixième.
- Ancienne méthode : 10 itérations seulement (coût ~3 ms) ; registre : 500 itérations.
- « Mémoire du registre » = somme des capacités `Vec` (`capacity × 8`), hors en-tête et
  fragmentation de l'allocateur ; mesurée sur le monde du banc (rayon 2), pas sur 50 colonnes.
- Cas « plusieurs colonnes » : 9 colonnes × 200 blocs dans un monde neuf (graine
  `fanal-banc-blocs-multi`), pas 50 colonnes ; `gen.column` × 9 domine l'ancienne méthode.
- Pas de mesure de l'accueil réseau complet avec rendu (scénario robot `multi` non
  exécutable ici : pas de serveur X ni de Vulkan) ; le protocole n'a pas changé et les
  tests unitaires couvrent le contenu de `Bienvenue` et `recevoir_bloc`.
- Pas de test Windows dans cet environnement.

## 20. P3 — serveur dédié headless (mesuré)

Le lot P3 ajoute la bibliothèque `src/lib.rs`, `SessionHote` (`src/session.rs`), le mode
sans maillage (`World.maillage = false`) et le binaire `fanal-server` dans le paquet
existant (aucune crate, aucune dépendance, aucun changement de protocole ni de format de
sauvegarde). **Avant P3, aucune boucle hôte sans fenêtre n'existait** : le seul chemin
hôte passait par `App`, `winit` et `Renderer`, impossibles à lancer dans ce bac à sable
(pas de serveur X ni de Vulkan). Il n'y a donc pas de « avant » mesuré pour le serveur :
les comparaisons ci-dessous opposent des scénarios **différents** et sont signalées comme
telles.

### 20.1 Méthode

- VM partagée 4 vCPU (Xeon E-2386G), 8 Gio, Linux, rustc 1.101.0 ; binaire
  `cargo build --release --locked --bin fanal-server` ; `DISPLAY` et `WAYLAND_DISPLAY`
  retirés ; `FANAL_MONDES=/tmp/fanal-p3-mondes` ; `--port 0 --sans-upnp --duree …`.
- Un seul hôte (joueur 0) immobile, aucun invité connecté, 2 tâches de fond
  (`(4 − 4).clamp(2, 12)`). Graine `p3-mesure` (runs 1 à 4) ou `fanal-banc-sim` (run 5,
  même graine que le banc E) ; rayon 11 (défaut) ou 4.
- Cinq exécutions, une par scénario, sans répétition : les chiffres sont des mesures
  isolées sur VM partagée (le bruit de la VM gonfle P95, P99 et max).
- Journaux : `/tmp/p3-serveur-1.log` à `/tmp/p3-serveur-5.log`.

### 20.2 Démarrage et chargement (mesuré)

| Run | Scénario | Chargement jusqu'à prêt | Colonnes prêtes / totales | Démarrage complet |
|---:|---|---:|---:|---:|
| 1 | création, rayon 11, 10 s | 526 ms | 75 / 577 | 552 ms |
| 2 | rechargement du même monde, rayon 11, 10 s | 386 ms | 73 / 577 | 386 ms |
| 3 | même monde par dossier, rayon 4, 10 s | 325 ms | 75 / 137 | 326 ms |
| 4 | rechargement, rayon 11, 20 s | 535 ms | 72 / 577 | 536 ms |
| 5 | création graine `fanal-banc-sim`, rayon 4, 10 s | 553 ms | 72 / 137 | 575 ms |

« Prêt » = rayon 2,5 autour de l'hôte entièrement éclairé (maillage désactivé) ; le reste
du rayon (577 colonnes à rayon 11) se charge en arrière-plan pendant la boucle
(75 → 489 colonnes à 5 s → 577 à 10 s pour le run 1). Le temps de démarrage est dominé
par l'attente de ces ~73 premières colonnes (génération ou lecture du `Store`) ; aucun
élément graphique n'est créé.

### 20.3 Boucle, ticks et instantanés (mesuré)

| Run | Durée | Ticks | TPS réel | Tick moy | P50 | P95 | P99 | Max | Ticks sautés | Instantanés | Instantané moy / max |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 10,01 s | 1 195 | 119,4 | 160,2 µs | 77 µs | 333 µs | 2 054 µs | 10 914 µs | 4 | 298 | 11,2 / 223 µs |
| 2 | 10,01 s | 1 194 | 119,3 | 148,9 µs | 71 µs | 176 µs | 1 844 µs | 28 751 µs | 5 | 298 | 10,4 / 1 130 µs |
| 3 | 10,00 s | 1 199 | 119,9 | 59,2 µs | 45 µs | 82 µs | 522 µs | 4 229 µs | 0 | 299 | 5,1 / 31 µs |
| 4 | 20,01 s | 2 393 | 119,6 | 132,3 µs | 72 µs | 155 µs | 1 810 µs | 14 580 µs | 5 | 598 | 11,7 / 2 428 µs |
| 5 | 10,01 s | 1 194 | 119,3 | 131,3 µs | 57 µs | 212 µs | 1 108 µs | 42 401 µs | 5 | 298 | 28,7 / 3 314 µs |

- TPS réel : 119,3 à 119,9 (cible 120). Les ticks sautés (0 à 5 sur 1 194 à 2 393) et
  les pics de 4 à 42 ms arrivent pendant le chargement de fond des colonnes (rayon 11)
  ou sur une préemption de la VM ; le mécanisme de rattrapage (12 pas au plus, sinon saut)
  absorbe le retard. Run 4, relevés intermédiaires : à 5 s 119,1 ticks/s (596 ticks,
  P50 73 µs, 458 colonnes), à 10 s 119,4 (1 195 ticks, P50 72 µs, 577 colonnes), à 15 s
  119,5 (1 794 ticks, P50 71 µs, 577 colonnes).
- Instantanés : 298 à 299 par 10 s, 598 en 20 s = 29,8 à 29,9 par seconde (cible 30 Hz),
  construits même sans invité connecté.
- P50 du tick : 45 à 77 µs, soit 0,5 à 0,9 % du budget d'un tick de 8,33 ms (calculé).

### 20.4 CPU, mémoire, sauvegarde (mesuré)

| Run | CPU processus (durée) | RSS max (initiale) | Sauvegarde moy / max | Sauvegarde et arrêt | Colonnes chargées | Colonnes maillées | Renderer / audio / fenêtre |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 1 | 15,89 s (10 s) | 269,1 Mio (24,8) | 13,3 / 13,3 ms | 73,6 ms | 577 | 0 | 0 / 0 / 0 |
| 2 | 12,02 s (10 s) | 270,0 Mio (24,5) | 3,4 / 3,4 ms | 63,6 ms | 577 | 0 | 0 / 0 / 0 |
| 3 | 2,36 s (10 s) | 64,6 Mio (25,0) | 6,0 / 6,0 ms | 66,1 ms | 137 | 0 | 0 / 0 / 0 |
| 4 | 15,23 s (20 s) | 269,4 Mio (23,3) | 8,9 / 8,9 ms | 69,3 ms | 577 | 0 | 0 / 0 / 0 |
| 5 | 4,42 s (10 s) | 73,4 Mio (27,8) | 46,3 / 46,3 ms | 106,5 ms | 137 | 0 | 0 / 0 / 0 |

- CPU : temps CPU du processus (`/proc/self/stat`). À rayon 11, il inclut la génération
  et l'éclairage en arrière-plan des 577 colonnes (et le reliquat d'activité après) : à
  rayon 4, 2,36 à 4,42 s de CPU pour 10 s, chargement des 137 colonnes compris. Ce n'est
  pas un repos à 100 % : la boucle dort jusqu'à chaque échéance (sommeil borné à 20 ms).
- Mémoire : RSS max (`VmHWM`) ; l'essentiel est le monde en mémoire (577 colonnes à
  rayon 11, sans maillages ni GPU), pas le serveur réseau.
- Sauvegarde : une seule sauvegarde finale par exécution (le seuil de sauvegarde
  automatique est 60 s de temps simulé, non atteint ici) ; `Sauvegarde et arrêt` ajoute
  l'arrêt de l'hôte et l'attente de 60 ms du fil réseau. Les 3,4 à 46,3 ms varient avec les
  régions écrites par le `Store` et le bruit de la VM (le run 5 a 0 position modifiée mais
  une première sauvegarde de région plus coûteuse).
- Compteurs graphiques : `Renderer 0 instance(s), 0 moteur(s) · audio 0 sortie(s) ·
  fenêtre 0 boucle(s)` sur les 5 runs ; 0 colonne maillée sur les 5 runs.
- Registre des blocs : 0 à 2 positions modifiées (simulation), 32 octets par position.

### 20.5 Comparaison prudente avec P2 / P2.1

- **Banc E (P2, boucle chaude)** : 1 joueur, rayon 4, P50 8 à 10 µs et moyenne 14 à 15 µs
  par appel d'`update_hote` (deux exécutions du même jour : 10 µs puis 8 µs de P50 ;
  `/tmp/p3-bench.log`, `/tmp/p3-bench-2.log`) contre 45 à 57 µs de P50 et 59 à 131 µs de
  moyenne pour le tick complet du serveur aux runs 3 et 5 (rayon 4). **Scénarios
  différents** : le banc enchaîne 1 500 ticks sans dormir (données chaudes) et ne mesure
  que `update_hote` ; le serveur mesure en temps réel le tick complet (journal de blocs,
  signature des néfs, instantané un tick sur quatre, envoi par canal, sommeil de 8,3 ms
  entre les ticks, ouvriers de fond, VM partagée). L'écart d'environ ×5 sur le P50 n'est
  pas une régression : les deux restent sous 1 % du budget de 8,33 ms.
- **Instantané (banc D, P2)** : 5 à 6 µs en P50 avec entités ; le serveur mesure une
  moyenne de 5,1 µs au run 3 (rayon 4, calme) et de 10,4 à 28,7 µs aux autres runs ; ces
  moyennes sont tirées par des pics isolés (max 3 314 µs au run 5), bruit de la VM.
- **`blocs_modifies` (P2.1)** : non sollicité par ces runs (0 à 2 positions modifiées,
  aucun accueil d'invité) ; les mesures P2.1 restent la référence.
- **Réseau** : aucun invité connecté dans ces runs (0 message) ; le test d'intégration
  `tests/serveur_dedie.rs` vérifie l'accueil et un instantané, sans mesure de débit.
- **Avant / après** : temps de démarrage, CPU et mémoire « avant P3 » non mesurables ici
  (pas de serveur autonome avant P3).

### 20.6 Limites

- Un seul hôte immobile, zéro invité, une exécution par scénario, VM partagée : P95, P99
  et max sont instables (max de 42,4 ms au run 5, 5 ticks sautés, aucune erreur).
- Pas de test avec client graphique, ni deux joueurs réels, ni Windows, ni UPnP.
- Les caisses `wgpu`, `winit` et `cpal` restent compilées (0 initialisée) ; leur coût
  mémoire et binaire n'est pas isolé.
- La RSS max inclut les 577 colonnes du rayon 11 (269 à 270 Mio) : elle ne représente ni
  un rayon plus grand, ni plusieurs joueurs, ni un client connecté.

## 21. Mise à jour après P3.1-C4 (préparation de `fanal-world`)

Le lot P3.1-C4 déplace des types et fonctions neutres (`section`, `geometrie`, `coque`,
`butin`) sans changer les algorithmes de génération, de maillage, de simulation, de
sauvegarde ni de réseau. Les mesures ci-dessous sont indicatives : la VM est bruitée et
la charge varie entre les exécutions ; **aucun gain n'est revendiqué**.

### 21.1 Banc monde (`tests/bench_monde.rs`, release, 3 exécutions après, 1 avant)

Graine `fanal`, rayon 2 pour le chargement, mêmes conditions qu'avant le lot.

| Mesure | Avant | Après (3 exécutions) |
|---|---|---|
| Génération colonne, P50 | 4 188 µs | 4 218 / 4 622 / 4 220 µs |
| Génération colonne, P95 | 12 108 µs | 8 421 / 11 332 / 9 661 µs |
| Génération colonne, max | 15 809 µs | 16 770 / 21 849 / 20 627 µs |
| Maillage section (0,0), P50 | 1 593 µs | 1 561 / 1 628 / 1 531 µs |
| Maillage section (0,0), P95 | 2 993 µs | 2 274 / 2 466 / 1 761 µs |
| Quads / cut / phase / detail / fluff / water | 970 / 485 / 0 / 2 240 / 3 328 / 1 240 | identiques aux 3 exécutions |
| Sommets quads / detail / indices partagés | 5 820 / 6 808 / 8 730 | identiques |
| Chargement monde rayon 2 | 156,78 ms | 132,24 / 229,67 / 116,85 ms |
| `get` 1 000 blocs, P50 / P99 | 10,92 / 19,02 µs | 6,68 / 13,70 ; 10,92 / 18,91 ; 10,02 / 18,01 µs |
| `set` 1 024 blocs, P50 / max | 0,14 / 6,96 µs | 0,10 / 7,45 ; 0,14 / 9,67 ; 0,13 / 9,65 µs |
| Différentiel après 1 024 écritures | 1 024 entrées / 8 192 o | 1 024 entrées / 8 192 o |
| Retour à l'état initial | 0 entrée, 0,121 ms | 0 entrée, 0,086 / 0,122 / 0,116 ms |
| Sauvegarde monde, P50 | 17,67 ms | 9,03 / 6,46 / 5,57 ms |
| Rechargement monde, P50 | 241,59 ms | 228,15 / 189,02 / 179,93 ms |
| RSS | 29,3 Mio | 32,5 / 27,4 / 29,5 Mio |

Contrôle de lecture : somme 208 400 identique. Les compteurs de géométrie sont inchangés.

### 21.2 Banc existant (`fanal --bench`, release, code 0)

Les tableaux A à F gardent les mêmes tailles JSON (banc A représentatif 4 joueurs :
31 356 octets ; banc F : 90 instantanés, 2 822 040 octets UDP, 2 822 866 octets TCP+UDP).
Banc E, 1 joueur, 1 500 ticks : P50 0,007 ms avant/après, P95 0,021 → 0,017 ms, P99 0,058
→ 0,030 ms, max 57,161 → 1,451 ms ; 4 joueurs : P50 0,010 ms avant/après, P95 0,025 →
0,023 ms, P99 0,081 → 0,051 ms, max 5,838 → 6,156 ms. Appels à 60 images/s : 1 joueur
P50 0,015 ms avant/après ; 4 joueurs P50 0,020 ms avant/après. Banc F : sérialisation hôte
moyenne 1 260,4 → 156,8 µs (max 25 643 → 2 172 µs), désérialisation invitée 813,4 →
239,3 µs (max 22 638 → 796 µs). Ces écarts ne sont pas attribuables au lot (code de
simulation inchangé, VM partagée).

### 21.3 Serveur dédié (3 créations + 3 rechargements, graine `p31c3`, rayon 4, 10 s)

Médianes après : création chargement 269 ms, démarrage 278 ms, 119,9 TPS, sauvegarde 5,2 ms,
RSS 68,5 Mio, CPU 2,10 s ; rechargement chargement 274 ms, démarrage 275 ms, 119,6 TPS,
sauvegarde 4,9 ms, RSS 68,0 Mio, CPU 2,29 s. Avant : création 278 ms / 286 ms / 118,4 TPS /
6,7 ms / 68,3 Mio / 2,68 s ; rechargement 280 ms / 281 ms / 119,9 TPS / 6,7 ms / 66,5 Mio /
2,28 s. Aucun gain ni régression revendiqué.

### 21.4 Tailles des binaires et limites

| Binaire | Avant | Après | Écart |
|---|---:|---:|---:|
| `fanal` release standard | 14 364 984 o | 14 363 360 o | −1 624 o |
| `fanal-server` release standard | 3 219 120 o | 3 224 240 o | +5 120 o |
| `fanal` release `robot` | 15 104 112 o | 15 089 736 o | −14 376 o |
| `fanal-server` release `robot` | 3 261 656 o | 3 256 176 o | −5 480 o |

Écarts de liaison sans signification fonctionnelle. Limites : pas de client graphique, pas
de GPU, pas de test Windows, UPnP réel ni réseau multi-machines ; CI GitHub Actions non
exécutée. Détail : [PREPARATION-FANAL-WORLD.md](PREPARATION-FANAL-WORLD.md).

## 22. Mise à jour après P3.1-D (crate `fanal-world`)

Le lot P3.1-D déplace le monde voxel dans `crates/fanal-world` sans changer les
algorithmes, le format de sauvegarde, le protocole ni le rendu. **Aucun gain n'est
revendiqué** : la VM est partagée et les écarts sont du même ordre que la dispersion
habituelle.

### 22.1 Banc monde (`tests/bench_monde.rs`, release, 3 exécutions avant / 3 après)

Graine `fanal`, rayon 2 pour le chargement, mêmes conditions.

| Mesure (médiane des 3 runs) | Avant | Après |
|---|---:|---:|
| Génération colonne, P50 | 4 633 µs | 4 259 µs |
| Génération colonne, P95 / P99 / max | 10 492 / 21 335 / 21 335 µs | 11 632 / 15 444 / 15 444 µs |
| Maillage section (0,0), P50 | 1 857 µs | 1 569 µs |
| Maillage section (0,0), P95 / P99 / max | 4 876 / 5 690 / 5 690 µs | 1 798 / 3 371 / 3 371 µs |
| Quads / cut / phase / detail / fluff / water | 970 / 485 / 0 / 2 240 / 3 328 / 1 240 | identiques aux 3 runs |
| Sommets quads / detail / indices partagés | 5 820 / 6 808 / 8 730 | identiques |
| Chargement monde rayon 2 | 168,4 ms | 137,5 ms |
| `get` 1 000 blocs, P50 / P95 / P99 / max | 10,94 / 12,60 / 23,92 / 33,02 µs | 6,76 / 8,38 / 25,80 / 60,73 µs |
| `set` 1 024 blocs, P50 / P95 / P99 / max | 0,14 / 0,19 / 0,29 / 11,89 µs | 0,10 / 0,13 / 0,19 / 8,42 µs |
| Différentiel après 1 024 écritures | 1 024 entrées / 8 192 o | 1 024 entrées / 8 192 o |
| Retour à l'état initial | 0 entrée, 0,121 ms | 0 entrée, 0,122 ms |
| Sauvegarde monde, P50 / P99 / max | 13,75 / 15,90 / 15,90 ms | 6,38 / 7,43 / 7,43 ms |
| Rechargement monde, P50 / max | 248,70 / 256,91 ms | 193,02 / 202,18 ms |
| RSS | 27,8 Mio | 32,3 Mio |

P50 des 3 runs : génération avant 5 736 / 4 633 / 4 633 µs, après 4 259 / 4 106 /
4 955 µs ; maillage avant 1 908 / 1 857 / 1 748 µs, après 1 569 / 1 566 / 1 592 µs ;
rechargement avant 254 / 239 / 249 ms, après 199 / 169 / 193 ms. Contrôle de lecture :
somme 208 400 identique.

### 22.2 Banc existant (`fanal --bench`, release robot, code 0)

Tailles identiques : instantané représentatif 4 joueurs 31 356 octets ; banc F 90
instantanés, 2 822 040 octets UDP, 2 822 866 octets TCP+UDP ; `monde.json` 3 099 octets.
Banc E, 1 joueur, 1 500 ticks : P50 0,007 ms avant/après, P95 0,017 → 0,016 ms, P99
0,030 → 0,026 ms, max 1,451 → 0,058 ms ; 4 joueurs P50 0,010 ms avant/après. Banc F :
sérialisation hôte moyenne 156,8 → 118,5 µs, désérialisation invitée 239,3 → 246,1 µs.
Écarts non attribuables au lot (code de simulation inchangé, VM partagée). La sortie
« avant » est celle du lot P3.1-C4 sur les mêmes sources, car `--bench` exige la
fonctionnalité `robot`.

### 22.3 Serveur dédié (3 créations + 3 rechargements, graine `p31c3`, rayon 4, 10 s)

Médianes après — création : chargement 284 ms, démarrage 291 ms, 120,0 TPS, sauvegarde
8,4 ms, RSS 66,8 Mio, CPU 2,40 s ; rechargement : 279 ms, 280 ms, 120,0 TPS, sauvegarde
18,4 ms (runs 128,7 / 18,4 / 6,0 ms), RSS 67,3 Mio, CPU 2,33 s. Avant — création :
307 / 318 ms, 120,0 TPS, 10,1 ms, 67,8 Mio, 2,59 s ; rechargement : 490 / 492 ms,
119,6 TPS, 6,4 ms, 67,9 Mio, 3,41 s. Tous les codes sont 0 ; 75 à 78 colonnes chargées,
0 maillée, compteurs graphiques/audio/fenêtre/maillage 0/0/0/0.

### 22.4 Tailles des binaires et limites

| Binaire | Avant | Après | Écart |
|---|---:|---:|---:|
| `fanal` release standard | 14 363 360 o | 14 398 712 o | +35 352 o |
| `fanal-server` release standard | 3 224 240 o | 3 268 528 o | +44 288 o |
| `fanal` release `robot` | 15 089 736 o | 15 151 456 o | +61 720 o |
| `fanal-server` release `robot` | 3 256 176 o | 3 301 776 o | +45 600 o |

L'augmentation est mesurée : crate séparée, profil release sans LTO. Limites : pas de
client graphique, pas de GPU, pas de test Windows, UPnP réel ni réseau multi-machines ;
CI GitHub Actions non exécutée. Détail :
[EXTRACTION-FANAL-WORLD.md](EXTRACTION-FANAL-WORLD.md).
