# Tests et robot

FANAL a deux familles de tests : des **tests unitaires sans GPU** (`#[test]`, section « Tests unitaires ») et des **scénarios joués par un robot**, à travers les mêmes entrées que le joueur (clavier et souris simulés). Ces derniers passent par `App::tick` et `Renderer::draw`, donc par le vrai code du jeu, avec le rendu actif.

## Comment ça marche

- Les scénarios vivent dans `src/tests.rs` (`tests::run`) et les outils dans `src/tools.rs`. Les deux ne sont compilés qu'avec la fonctionnalité `robot` (`cargo build --features robot`).
- `Bot` (`src/tools.rs`) possède le `Renderer`, l'`App` et le compteur de vérifications. Ses méthodes `hold`, `press`, `look_at`, `mouse`, `click_ui`… remplissent un `Input` (`src/input.rs`) et avancent le temps simulé.
- `b.check("message", condition)` imprime `[ok]` ou `[ÉCHEC]`, incrémente le compteur, et le programme rend le code de sortie 1 s'il y a au moins un échec. Le résumé final est `N vérifications, M échec(s)`.
- `FANAL_MONDES` doit pointer vers un dossier jetable : sans cette variable, le harnais refuse de démarrer. Les scénarios y créent leurs mondes.
- Il faut un adaptateur graphique. Sous Windows sans carte, `FANAL_API=logiciel` force DirectX 12 avec l'adaptateur logiciel (c'est ce que fait la CI). Sous Linux, pas d'équivalent prévu.
- Les scénarios qui créent des mondes laissent leurs dossiers dans `FANAL_MONDES` : le scénario `anciens` relit ensuite tous les mondes présents. Utilisez un dossier vide au départ et supprimez-le après.
- Vitesse : `Bot::skim` saute le dessin 19 images sur 20 ; le singe l'active. Les autres scénarios dessinent chaque image sauf en mode logiciel.

## Commandes

```sh
cargo build --release --locked --features robot
```

Sous PowerShell :

```powershell
$env:FANAL_MONDES = "$env:TEMP\mondes-essai"
target\release\fanal.exe --test nef          # un scénario
target\release\fanal.exe --test singe42       # singe aléatoire, 45 s, graine 42
```

Sous `cmd.exe` : `set FANAL_MONDES=%TEMP%\mondes-essai`. Sous Linux : `./target/release/fanal --test nef`.

La CI de PR (`.github/workflows/ci.yml`) exécute `cargo fmt --all --check`, Clippy (avec et sans `robot`) et `cargo test --locked` sous Ubuntu, et `cargo test --locked --release` + `cargo build --release --locked` sous Windows. La CI de publication (`.github/workflows/paquets.yml`) n'exécute que `nef`, sur tag `v*` ou lancement manuel.

## Tests unitaires (sans GPU)

```sh
cargo test --locked
```

Onze tests, dans `src/save.rs`, `src/game.rs`, `src/chargement.rs` et `src/credits.rs` ; aucun adaptateur graphique n'est nécessaire. Ils tournent sous Linux et sous Windows dans la CI de PR. Ce qu'ils couvrent :

- écriture atomique répétée d'un même fichier et remplacement répété d'un fichier existant (le cas de chaque sauvegarde sous Windows) ;
- aller-retour `Store` sur dix tours (deux régions, écriture, relecture fraîche) ;
- région abîmée (tronquée, mauvais en-tête, colonne hors région) : mise de côté `.corrompu`, ancien `.corrompu` remplacé proprement ;
- colonne illisible (zlib invalide, étiquette de section inconnue, flux tronqué, octets en trop) : refus, colonne retirée de la région, fichier réécrit immédiatement sans elle, bonne colonne conservée ;
- décodage strict : `Uni`, `Dense` avec remplissage nul, refus d'un flux quelconque ;
- `list_worlds_dans` : monde sain listé, `monde.json` abîmé restauré depuis `monde.json.bak`, monde sans copie ignoré et signalé, journal `plantage.log` ;
- écrans de chargement (`src/chargement.rs`) : la barre ne recule jamais, ne se remplit ni sans travail ni avant la durée minimale, atteint 100 % puis le fondu se termine ; les textes et le genre suivent le but (lancement, création, ouverture) ;
- écran de crédits (`src/credits.rs`) : les textes citent RudyOfficiel, nait-mp4, FreeBuff et Claude, ainsi que les outils libres (Rust, wgpu, winit, cpal, serde, flate2, png).

## Éprouver la mémoire vidéo

`FANAL_ARENE_ESSAI=1` (PowerShell : `$env:FANAL_ARENE_ESSAI = "1"`) réduit les réserves GPU initiales des arènes à 64 entrées : chaque scène déclenche alors leur croissance par copie côté carte. Un échec d'allocation s'afficherait par une ligne `rendu : …` et un toast « Rendu : … » ; un scénario réussi sans ligne `rendu :` prouve que la croissance a fonctionné. Testé sous Linux avec llvmpipe (Vulkan logiciel, processeur) : `--test base` et `--test nef` passent, sans incident.

## Les 25 scénarios nommés

| Nom | Ce qu'il vérifie (aperçu) |
|---|---|
| `base` | Marche, collisions contre un mur, saut, pose d'un escalier, éclairage d'une lanterne. |
| `survie` | Récolte de troncs à la main, minage de roches, usure de la pioche, fonte au fourneau, faim apaisée en mangeant. |
| `betes` | Peuplement initial, moutelle apprivoisée avec des baies, combat à l'épée, fuite, butin. |
| `phare` | Distance du premier phare, marches en pierre de veille absentes sans lumière puis présentes avec le fanal, rallumage aux éclats de luminite, recul de l'encre. |
| `nef` | Le Cœur soulève la construction, aucun objet ni créature invisible, montée, vol, marche sur le pont en vol. |
| `temps` | Météo déterministe (pluie), un toit arrête la pluie, la pluie abaisse l'encre. |
| `carnet` | Un tronc fait avancer le carnet, J ouvre/ferme le carnet et la carte se dessine, pousses devenues arbres, épave ranimée par deux éclats. |
| `levi` | Dard qui solidifie un pont de voile, rôdeurs abattus, charge du Léviathan brisée par les torches, défaite du Léviathan, aube immédiate. |
| `partie` | Journée complète : planches, établi et pioche fabriqués à la souris, trajet jusqu'au terrain choisi, refuge, nuit passée à l'abri. |
| `grotte` | Les quatre milieux souterrains existent autour du départ, rien ne pend dans le vide, lianes qui éclairent et tombent, roche ardente (accroupi). |
| `batir` | Catalogue créatif sans doublon, truelle (nombre annoncé, mur monté d'un rang, limite de la réserve, accroupi). |
| `rayon` | Lentille posée et orientée, rayon du soleil de midi, rayon d'une torche, pierre de veille solide à distance qui borne le rayon, coupure par un corps. |
| `hameau` | Hameau éteint sans habitant, rallumage des lampadaires et retour des habitants, promenade, troc (refus sans le prix, puis échange). |
| `mer` | Barque posée sur l'eau, embarquement, cinq secondes de rame, rameur assis, lampe de proue, temples noyés. |
| `photo` | L'œil du mode photo avance sans bouger le corps ni l'heure, les flèches changent l'heure, portée et arrêt au sol. |
| `equerre` | Pose de l'équerre, reflet d'un escalier en face, croix en deux clics, limite de la réserve. |
| `chant` | Pose et accord du carillon, **U** annule la pose et rend le bloc, mur de truelle annulé d'un coup, rayon qui traverse les carillons. |
| `gobe` | Le gobe-lueur avale une torche, son ventre éclaire, il recrache quand on frappe, il s'attache à qui l'offre et suit. |
| `celeste` | Fabrication de deux lanternes (torche, deux fibres, bâton), lâcher au clic, montée, arrêt sous un plafond. |
| `anciens` | Relit tous les mondes créés dans `FANAL_MONDES`, vérifie position, inventaire, jour, blocs façonnés, et l'absence d'écart après réécriture. |
| `touches` | Réassignation des commandes : tout remettre en place ne laisse rien, après sept changements chaque action a sa touche, clic puis touche change une commande. |
| `credits` | Écran de crédits : les textes citent RudyOfficiel, nait-mp4, FreeBuff et Claude ; « Crédits » du menu titre ouvre l'écran, Échap y revient ; « Crédits » de la pause, Échap, bouton « Retour », puis « Reprendre ». |
| `coop` | Bouton « Multijoueur » du menu titre (écran d'attente, Échap et « Retour », aucun monde solo créé) ; puis deux joueurs sur la même machine : solo intact (un joueur, marche), ajout d'un deuxième joueur, sacs, main, santé et faim séparés, outils séparés (gestes, minage, truelle, optique, chant, plan), monde partagé (planche posée par le joueur 1 vue par le joueur 0), puis sauvegarde et rechargement de l'hôte seul. |
| `vitrail` | Pose et rotation du miroir, rayon coudé, second miroir vers le ciel, vitrail garance qui teint le rayon et brûle une bête. |
| `chargement` | Écrans de chargement : lancement réel (barre monotone jusqu'à 100 %, étapes, tenue, fondu) vers la scène du menu, création d'un monde, « Échap », « Sauvegarder et quitter » puis « Reprendre » depuis le titre (écran de chargement d'ouverture, joueur replacé). |
| `singe` + nombre | `singe1`, `singe42`… : 45 s de gestes aléatoires (touches, clics, molette), voyages, sauvegardes, reprises, morts ; rien ne doit planter. |

Chaque scénario crée ses propres mondes, sauf `anciens` qui relit tous les mondes présents dans `FANAL_MONDES` : pour le lancer, il faut donc avoir créé des mondes avant (ou lancer la suite dans l'ordre). `nef` est le scénario de fumée autonome utilisé par la CI.

## Autres outils de la compilation `robot`

Toutes les options se donnent au binaire compilé avec `robot` ; une option inconnue rend le code 2.

| Option | Effet |
|---|---|
| `--fenetre` | Essai automatique en vraie fenêtre : crée un monde à 2 s, marche, prend une capture à 11 s, quitte à 11,5 s. |
| `--perf` | Parcourt le monde en vol à pleine vitesse ; imprime les centiles des durées d'image, du processeur et de l'envoi de dessin, et la mémoire privée (Windows). |
| `--capture <fichier.png>` | Fabrique une image reproductible d'une scène (`--graine`, `--heure`, `--pos`, `--regard`, `--size`, `--hud`, `--survie`…). |
| `--menu <fichier.png>` | Capture un écran de menu (`--ecran titre\|creer\|reglages\|commandes\|credits\|multijoueur\|mondes`). |
| `--chargement <fichier.png>` | Capture un écran de chargement (`--genre demarrage\|creation\|ouverture`, `--nom`, `--avancement`, `--temps`, `--size`). |
| `--sons <dossier>` | Écrit les sons synthétisés en WAV (vérification de niveau). |
| `--icones <fichier.png>` | Écrit l'atlas de l'interface. |
| `--carte <fichier.png>` | Carte du monde (1 pixel = 4 blocs) pour une graine. |
| `--biomes`, `--ruines` | Analyse la répartition des biomes ou des ruines pour une graine (`--graine`). |
| `--test <nom>` | Lance un scénario (voir ci-dessus). |

Les options de `--capture` (`--plateau`, `--lentilles`, `--betes`, `--nef`, `--chant`, `--equerre`, `--vitraux`, `--celestes`, `--rebati`, `--levi`, `--phare`, `--barque`, `--pluie`, `--foudre`…) servent à mettre en scène les captures du README ; voir `src/tools.rs:174` et suivants.

## Bonnes pratiques pour un nouveau scénario

- Partez d'un dossier `FANAL_MONDES` vide et d'une graine fixe (`"fanal"`), utilisez `Game::create("Essai …", "fanal", …)`.
- Réglez `g.meta.tips = 6` pour ne pas être gêné par les conseils de départ, et utilisez `crate::tests::arena` pour aplanir le terrain si besoin.
- Faites des vérifications mesurées avec des bornes tolérantes (comme les scénarios existants) plutôt que des égalités fragiles sur des flottants.
- Pour une logique pure et isolable (format, sauvegarde, calcul), préférez un `#[test]` sans GPU dans le module concerné : il tourne sous Linux et Windows dans la CI de PR.
- Terminez par un `b.check` qui résume ce qui compte, et supprimez le monde créé si le scénario ne doit pas nourrir `anciens`.
