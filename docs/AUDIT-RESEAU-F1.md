# Audit réseau réel — lot F1 (30 décembre 2026)

Périmètre : code réel du réseau de FANAL à la base `1ffa072` (release v1.7.0),
sans modification du protocole V2 ni des formats JSON. Lecture complète de
`src/reseau.rs`, `src/session.rs`, `src/serveur.rs`, `src/upnp.rs`, `src/stats.rs`,
`crates/fanal-protocol/src/*.rs`, `tests/protocole.rs`, `tests/serveur_dedie.rs`,
de `src/game.rs` (méthodes réseau) et de `docs/PROTOCOLE-RESEAU.md`.

Statuts employés : **existe** (présent), **fonctionne** (vérifié par test local ou
lecture du code et test), **partiel** (une partie seulement est couverte ou
contrôlée), **manque** (absent avant F2), **à tester** (non vérifiable dans la VM
sans Windows, GPU, deuxième machine ou UPnP réel).

## 1. Inventaire par élément

| Élément | Où | État avant F2 | Constat factuel |
|---|---|---|---|
| Accueil TCP `Bonjour` | `reseau.rs` (`serveur`, `Bonjour`), `tests/serveur_dedie.rs` | existe / fonctionne | Trame JSON encadrée ; `udp == 0` refusé ; nom nettoyé (contrôles retirés, 20 caractères, repli « Joueur N ») ; version différente → `Ferme` motivée sans place attribuée ; partie complète → `Ferme` ; `MAX_JOUEURS = 4`. |
| Délai d'accueil et connexions en attente | `reseau.rs` (`serveur`, `FluxClient`) | **manque** | Aucun délai avant `Bonjour` et aucun plafond de connexions silencieuses ; tampon d'accueil non borné avant F2. Corrigé en F2. |
| Version du protocole | `fanal-protocol` (`VERSION_PROTOCOLE = 2`), `reseau.rs`, tests `version_*`, `bienvenue_*` | existe / fonctionne | Version absente comptée 0 et refusée ; `Bienvenue` sans version refusée ; protocole V2 et JSON inchangés par F1/F2. |
| Identité joueur | `reseau.rs`, `session.rs` | partiel | Identifiant de session attribué par l'hôte, nom décoratif non unique ; aucune identité persistante ni reprise de session : c'est le périmètre F3/F6. Les invités ne sont pas sauvegardés dans `Meta`. |
| TCP : accueil, blocs, états locaux, néfs | `reseau.rs`, `fanal-protocol/trames.rs` | existe / fonctionne | Trames 32 bits de longueur, plafond `TAILLE_MAX_TRAME = 16 Mio` ; trame trop grande ou JSON illisible ferme la session ; compteurs d'octets et de messages. |
| UDP : entrées invité → hôte | `reseau.rs`, `fanal-protocol/entrees.rs` | existe / fonctionne | Port UDP de l'hôte ; paquet `EntreeUdp` avec `id` et `seq` ; source vérifiée : même IP que le TCP, puis adresse exacte apprise du premier paquet légitime (traversée de box). Paquet d'une autre source ou d'un autre joueur ignoré. |
| Repli TCP des entrées et instantanés | `reseau.rs` (`tcp_etat`, `repli_tcp`), tests `tcp_repli_quand_l_udp_ne_passe_pas` | existe / fonctionne | Si l'UDP ne passe pas, l'invité envoie ses entrées en TCP et l'hôte renvoie les instantanés par TCP ; même numéro de séquence et même compteur de rejet. Un instantané de plus de 60 000 octets part aussi par TCP. |
| Séquences d'entrée | `reseau.rs` (`entree_plus_recente`) | existe / fonctionne | Comparaison circulaire (rejette doublon et ancien numéro) ; UDP et repli TCP partagent le même dernier numéro par client. |
| Fréquence des entrées | `reseau.rs` | **manque** | Aucun limiteur par client avant F2 (un invité pouvait envoyer des milliers d'entrées par seconde). Limiteur à fenêtre d'une seconde ajouté en F2 (600 entrées/s/client, UDP et TCP confondus, testé). |
| État local invité (sac, équipement, panneau, conteneur) | `game.rs` (`appliquer_etat_local`), `reseau.rs` (`assainir_conteneur`, `panneau_vers_open`) | partiel | Vérifie type de conteneur, 27 cases, piles via `assainir_pile`, minuteries finies/bornées, équipement manteau/fanal, conteneur ouvert par l'hôte pour ce joueur, bloc présent, conteneur existant, portée ≤ 8 blocs, minuteurs du fourneau conservés. **Manques avant F2** : numéro égal accepté (doublon avec contenu différent), sac > 36 piles tronqué silencieusement, panneau coffre/fourneau sans conteneur non contrôlé. Corrigés en F2. |
| Autorité de l'hôte | `game.rs` (`update_hote`, `update_hote_interne`), `session.rs` (`SessionHote`) | partiel | L'hôte simule le monde, les déplacements, les créatures, le butin, les blocages, la faim, les dégâts, les conteneurs et les fourneaux à partir des entrées ; l'invité propose son état local (sac, équipement, contenu du conteneur qu'il a ouvert) qui est validé avant application. Limite de conception V2 : l'hôte ne peut pas vérifier la provenance des objets que l'invité place dans son propre sac ou dans un conteneur ouvert ; il borne types, quantités, portée et conteneur autorisé. Pas d'anti-triche, pas de droits détaillés. |
| Conteneurs (coffres, fourneaux) | `reseau.rs` (`assainir_conteneur`), `game.rs` | existe / fonctionne | Un seul type par conteneur, 27 cases au plus, piles assainies, minuteries finies et bornées ; à l'ouverture, l'hôte impose le bloc réel, le conteneur existant, le panneau déjà ouvert pour ce joueur et la distance ≤ 8 ; l'invité ne peut pas modifier un conteneur non ouvert. |
| Blocs modifiés | `game.rs` (`recevoir_bloc`, `blocs_modifies`, `appliquer_blocs_attente`), `session.rs` | partiel | L'hôte diffuse les modifications issues de la simulation ; l'invité ne peut pas écrire de bloc directement. Avant F2, `recevoir_bloc` acceptait une hauteur hors `0..H` (écartée plus tard par `World::set`) et des identifiants réservés 97–255 (entrées `Air` par défaut de la table de 256) ; F2 refuse `y` hors hauteur et `id > CADRE` (96). |
| Instantané autoritaire | `game.rs` (`etat_reseau`), `fanal-protocol/etats.rs` | existe / fonctionne | Construit par l'hôte toutes les 33 ms : temps, joueurs, phares, créatures, néfs, conteneurs ouverts, hantises/chantiers, objets, barques, Léviathan et vies, dards, lanternes, cadres, équerres, braises, lieux, sons. Plafonds côté hôte : 64 créatures, 96 objets, 32 barques, 64 dards, 64 sons, 16 joueurs côté invité. |
| Validation de l'instantané côté invité | `game.rs` (`appliquer_etat`) | partiel | Déjà : créatures via `Mob::depuis_reseau`, objets finis et piles assainies (96), dards finis (64), barques/Léviathan via `depuis_reseau`, volume des sons fini et borné (64), joueurs max 16. **Manques avant F2** : positions/angles/valeurs des joueurs non finies non contrôlées, `inv`/`equipped`/`tenue`/`bord` non assainis, conteneurs non assainis, néfs non finies, métadonnées (`levi_vies`, `celestes`, `cadres`, `braises`, `equerres`) non bornées, retour partiel après mutation pour `id > 16`, `ack_local` comparé sans girouette circulaire, sons à position non finie acceptés. Corrigés en F2. Restent non bornées côté client : `phares`, `chantiers`, `habites`, `troc`, `optiques`, `aubes`, `lieux` (confiance à l'hôte, risque mémoire/CPU seulement en cas d'hôte malveillant). |
| Filtre des ticks d'instantané | `fanal-protocol/instantanes.rs`, `reseau.rs`, tests `instantane_*`, `classer_instantane_*` | existe / fonctionne | Doublon, obsolète et nouveau distingués ; client n'applique qu'un tick strictement plus récent (UDP et TCP confondus). |
| Erreurs et fermeture | `reseau.rs`, `session.rs` | partiel | Erreur TCP, trame invalide, JSON invalide, dépassement de trame ou version refusée entraînent la fermeture et un événement de déconnexion ; UDP illisible ignoré. Pas de délai d'inactivité pour un client déjà accueilli, pas de plafond mémoire explicite de `buf_out` TCP (un client qui lit lentement peut accumuler des instantanés de repli) : à traiter en F6. |
| Déconnexion / reconnexion | `reseau.rs` (`a_retirer`, `EvtHote::Deconnexion`), `session.rs`, `tests/serveur_dedie.rs` | partiel | Déconnexion TCP détectée, joueur marqué absent, place libérée ; reconnexion = nouvel accueil avec nouvel identifiant, sans reprise d'inventaire ni jeton ; identité et persistance des invités sont F3/F6. |
| Taille et plafonds | `reseau.rs`, `fanal-protocol`, `game.rs` | existe / fonctionne | Trame 16 Mio ; `Bonjour` 64 Kio (F2) ; 8 connexions en attente (F2) ; 200 000 blocs en attente (retrait du plus ancien) ; 36 piles de sac (F2 refuse au-delà) ; 27 cases de conteneur ; 64 sons ; instantané > 60 000 o par TCP ; entrées 600/s/client (F2) ; tick serveur 120 Hz, instantanés 30 Hz. |
| UPnP et découverte | `upnp.rs`, `reseau.rs` (`MAGIE_DECOUVERTE`) | partiel / à tester | Parsing HTTP/XML d'UPnP testé hors ligne (`reponse_chunked_decodee`, `url_et_balises`, `description_igd_et_service_wan`) ; découverte locale par UDP `FANAL_DECOUVERTE_V1` ; aucune ouverture réelle de box ni test entre deux machines dans la VM. |
| Chiffrement et authentification | — | manque (hors périmètre) | Réseau non chiffré, sans mot de passe ni liste de droits ; seule la source IP/adresse filtre. Documenté dans `RAPPORT-MULTIJOUEUR.md` §10–11 et `docs/PROTOCOLE-RESEAU.md`. |
| Tests de charge réels | — | à tester | Tests locaux en boucle locale (`serveur_dedie` : 2 invités, sauvegarde, déconnexion) ; pas de test longue durée, pas de 4 invités réels simultanés, pas de réseau étendu, pas de Windows ; lots I1/I2 prévus. |

## 2. Validations ajoutées en F2

Aucun changement de protocole V2, de trame, de JSON, de sauvegarde, de shader,
de contrôle ou de gameplay. Fichiers modifiés : `src/game.rs`, `src/reseau.rs`.

### `src/game.rs` — hôte (`appliquer_etat_local`)

- Numéro de séquence strictement plus récent en comparaison circulaire
  (`wrapping_sub as i32 <= 0` refusé) : doublon et ancien état ignorés, passage
  `u32::MAX` → `0` accepté.
- Sac de plus de 36 piles refusé au lieu d'être tronqué silencieusement.
- Panneau `Coffre`/`Fourneau` sans conteneur : bloc réel attendu et portée ≤ 8
  contrôlés (empêche d'ouvrir un panneau arbitraire ou hors portée).
- Tests : `etat_local_borne_taille_sequence_et_panneau` (couvre aussi les refus
  existants via `etat_local_invite_est_valide_par_l_hote`, toujours vert).

### `src/game.rs` — invité (`appliquer_etat`, `recevoir_bloc`)

- `temps` non fini ignoré ; `levi_vies` non finies remises à 0 et bornées ;
  `celestes`, `cadres`, `equerres`, `braises` filtrées/bornées et assainies
  (caractères de contrôle retirés des noms de cadres).
- Joueurs : identifiants ≥ 16 ignorés sans effet de bord ; joueur à position non
  finie ignoré (état précédent conservé) ; coordonnées bornées à ±10⁷ ; `yaw`
  normalisé, `pitch` borné, `sneak`/`hp`/`food`/`air`/`swing` finis et bornés ;
  `tenue` inconnue refusée ; `bord` borné aux barques existantes ; sac via
  `assainir_pile` (36 cases complétées), équipement manteau/fanal conforme,
  `open` converti par `panneau_vers_open`.
- Conteneurs : passés par `assainir_conteneur` (un seul type, 27 cases, piles
  et minuteries valides), les invalides sont ignorés.
- Néfs : positions et rotation finies, coordonnées bornées.
- Sons : position non finie refusée.
- `ack_local` : comparaison circulaire pour le joueur local.
- `recevoir_bloc` : hauteur hors `0..H` et identifiant de bloc réservé
  (`> CADRE`) refusés avant mise en file ou écriture.
- Tests : `instantane_borne_et_filtre_les_donnees_invalides`,
  `instantane_ack_local_circulaire`,
  `recevoir_bloc_refuse_coordonnees_ou_etat_inconnus` (et
  `instantane_synchronise_tout_le_monde` toujours vert).

### `src/reseau.rs` — transport et accueil

- `MAX_CONNEXIONS_EN_ATTENTE = 8` : au-delà, la nouvelle connexion TCP est
  fermée immédiatement.
- `DELAI_BONJOUR = 2 s` : un client qui n'a pas envoyé de `Bonjour` valide est
  fermé à l'expiration.
- `TAILLE_MAX_BONJOUR = 64 Kio` : tampon d'accueil borné avant authentification.
- `LimiteurEntrees` : 600 entrées par seconde et par invité, fenêtre fixe d'une
  seconde, partagé entre UDP et repli TCP ; les entrées en excès sont ignorées
  (le numéro de séquence reste suivi).
- Tests : `limiteur_entrees_borne_la_frequence`,
  `connexions_en_attente_bornees_et_delai_bonjour` (8 connexions muettes + 9e
  refusée + expiration + accueil normal ensuite),
  `bonjour_trop_volumineux_ferme_la_session` (fermeture sous 1 s au-delà de
  64 Kio, avant le délai de 2 s), et
  `udp_hote_refuse_une_autre_source_ou_un_autre_numero` toujours vert.

Chaque validation ajoutée a un test local qui échoue sans elle : les tests
ciblés ci-dessus ont été exécutés avant/après et passent (7 nouveaux tests :
4 dans `game.rs`, 3 dans `reseau.rs`) ; la porte de validation complète est
décrite dans `docs/PROGRESSION-AUTONOME.md`.

## 3. Ce qui reste ouvert après F2

1. **F3** : identité joueur persistante, données des invités séparées et
   sauvegardées, éventuelle reprise de session.
2. **F6** : plafond de `buf_out` TCP et délai d'inactivité des clients
   accueillis, reconnexion avec reprise, tests de robustesse (déconnexions
   brutales, trames partielles, saturation).
3. **Client** : plafonner aussi les listes de métadonnées restantes
   (`phares`, `chantiers`, `habites`, `troc`, `optiques`, `aubes`, `lieux`) et
   ne pas faire confiance à un hôte malveillant pour la taille mémoire.
4. **Hors VM** : UPnP réel, deux machines physiques, Windows, 4 invités réels
   simultanés, mesure de charge longue (I1/I2), validation visuelle/GPU.
