# Glossaire de FANAL

Les mots du jeu et ceux du code se ressemblent souvent, mais pas toujours. Ce glossaire donne une définition courte, et surtout **ce que le terme implique en jeu ou dans le dépôt**. Il est rangé en quatre parties : le jeu, la lumière et la construction, l'exploration, l'interface et le code.

![Boussole et HUD](../captures/v1.6.0-boussole.png)

*Le HUD en jeu : ruban de boussole (verre fumé et laiton) en haut, minimap en haut à droite, barre d'objets en bas. Les termes de ce glossaire renvoient à ce que le joueur voit et à ce que le code manipule.*

## Le jeu

| Terme | Définition | Pourquoi c'est important |
|---|---|---|
| **FANAL** | Nom du jeu, et de l'objet porté qui éclaire le joueur. | Le titre vient de ce fanal : la lumière est à la fois l'outil, la ressource et le thème. |
| **Veilleur** | Nom des anciens bâtisseurs du monde, dont il reste les phares, caveaux, autels et épaves. « Carnet du veilleur » vient de là. | Il donne une origine au monde sans imposer de scénario : les vestiges se découvrent en explorant. |
| **Monde** | Une partie sauvegardée : un dossier avec `monde.json` et `regions/`. | Un monde est identifié par son nom et sa graine ; on peut en créer plusieurs. |
| **Graine** | Texte ou nombre qui détermine la génération procédurale (relief, biomes, grottes, ruines, météo). | Même graine = même monde pour une version donnée ; c'est ce qui rend les captures et les tests reproductibles. |
| **Survie** | Mode de jeu où l'on commence les mains vides : santé, faim, souffle, artisanat, encre. | C'est l'équilibre de référence ; les règles de lumière et de construction sont pensées pour ce mode. |
| **Créatif** | Mode où tous les blocs sont disponibles, où l'on vole (**F**) et où santé et faim restent pleines. | Même monde, autre façon de jouer : construire librement et photographier. |
| **Journée** | Cycle jour/nuit (et météo) rythmé par l'horloge du monde. | La nuit fait monter l'encre et active les veilleuses ; la journée est le temps de l'exploration et du chantier. |
| **Marée d'encre** | Nappe d'encre qui monte du sol à la nuit et ronge ce qu'elle touche. Sa hauteur se lit sur l'échelle violette du HUD. | C'est l'horloge de survie : elle oblige à s'éclairer, se surélever ou s'abriter, et donne un rythme à la journée. |
| **Encre** | Matière sombre hostile. Le contact prolongé ronge la santé ; la lumière la repousse ; la pluie la lave. | Elle relie le thème (« la lumière est une matière ») aux règles : lumière = sécurité, eau = répit. |
| **Fanal** | Lanterne portée par le joueur (**L** pour l'allumer ou l'éteindre). | Source de lumière mobile, assez forte pour les lentilles, les pierres de veille et la marée d'encre. |

## La lumière et la construction

La règle commune est simple : **la lumière n'éclaire pas seulement, elle décide de la solidité, de la pousse et du mouvement**. Chaque objet ci-dessous en est une application.

| Terme | Définition | Pourquoi c'est important |
|---|---|---|
| **Pierre de veille** | Bloc solide seulement lorsqu'il est éclairé ; traversable dans le noir. | Elle transforme une source de lumière en porte, pont ou plancher. On la pose/casse à distance avec des rayons. |
| **Pierre d'ombre** | Bloc solide dans le noir, traversable lorsqu'il est éclairé. | L'inverse de la pierre de veille : éteindre une lumière ouvre un passage, une torche le ferme. |
| **Lentille** | Bloc optique qui vise dans la direction du regard (ou le joueur, accroupi) et émet un rayon dès que son dos reçoit une lumière forte ; portée de 24 blocs. | C'est le cœur du système optique : elle déplace l'effet d'une lumière à distance et se coupe si un corps traverse le rayon. |
| **Miroir** | Bloc qui renvoie un rayon à angle droit et lui rend toute sa portée ; clic droit pour le tourner (six orientations), accroupi pour viser le haut. | Il permet de couder un pont de lumière, de contourner un mur ou de remonter un puits. |
| **Rayon** | Trajet rectiligne de la lumière entre une source, une lentille, un miroir, un vitrail et ce qu'elle touche. Il avance d'une case par temps pour le carillon. | Le rayon n'est pas qu'un effet : il solidifie la pierre de veille, repousse l'encre, brûle ou porte selon la couleur du vitrail et transporte le son du carillon. |
| **Vitrail** | Bloc coloré (garance, mousse, azur) qui peint la lumière du soleil au sol et teinte un rayon qui le traverse. | Chaque couleur donne un pouvoir : brûler (garance), faire pousser (mousse), porter (azur). C'est la « programmation » visuelle du jeu. |
| **Veilleuse** | Bloc qui s'allume seul à la tombée du jour. | Derrière une lentille, elle commande un pont ou une porte qui n'existe que la nuit. |
| **Carillon** | Bloc sonore traversé par un rayon ; clic droit monte la note, **R** la baisse (quinze notes). Le timbre vient de la couleur du rayon, la boucle de sa longueur. | Il transforme un réseau de lumière en instrument : alarme, porte musicale, ou simple plaisir de bâtir un mécanisme qui joue. |
| **Équerre du bâtisseur** | Bloc qui reflète toute pose ou casse à moins de 24 blocs dans deux directions ou en croix (clic droit). Les reflets consomment leurs blocs ; l'aperçu bleu les montre. | Elle sert à bâtir des symétries sans y penser, et à casser un mur symétriquement. |
| **Truelle** | Objet qui prolonge d'un clic la face visée jusqu'à 32 blocs puisés dans le sac (une rangée si accroupi). | Elle réduit la répétition des grands chantiers ; l'aperçu montre l'étendue avant de poser. |
| **Plan de pose** | Aperçu bleu des blocs qui seront posés par la truelle, l'équerre ou un reflet. | Il rend les outils collectifs prévisibles et évite les mauvaises surprises. |
| **Cœur de nef** | Bloc qui soulève les blocs façonnés qui l'entourent, jusqu'à 2 400, avec leur contenu (coffres, fourneaux). Aussi appelé **Cœur d'aéronef**. | Il transforme une construction immobile en véhicule sans mécanique séparée : la nef reste faite des mêmes blocs que le monde. |
| **Forme** | Variante géométrique d'un bloc (**R**) : dalle, escalier, pente, pilier… | Elle permet de sculpter sans multiplier les blocs et reste stockée dans les métadonnées du bloc. |

## L'exploration, les lieux et les créatures

| Terme | Définition | Pourquoi c'est important |
|---|---|---|
| **Phare** | Tour des Veilleurs, éteinte au départ. Quatre **éclats de luminite** la rallument. Un **foyer** constructible (établi : 8 briques de roche, 2 éclats, 1 lentille) s'allume de la même façon et devient un phare personnel. | Un phare allumé repousse l'encre à 96 blocs, devient un refuge et une étape de la boussole. Trois phares éveillés attirent le Léviathan. |
| **Éclat de luminite** | Fragment trouvé dans les ruines et les coffres, nécessaire pour rallumer un phare (4) ou animer le cœur d'une épave (2). | C'est la ressource rare qui pousse à explorer plutôt qu'à rester près du point de départ. |
| **Boussole** | Ruban en haut de l'écran : nord, graduations tous les 5°, icônes de phares, point de retour, nom et distance du prochain phare éteint, flèche au bord. | C'est la carte d'orientation permanente : le monde est grand, les phares sont les seuls repères fixes. |
| **Hameau** | Village en ruine dont tous les lampadaires sont éteints. Rallumés, les habitants reviennent, l'encre n'approche plus et le troc s'ouvre. | C'est un objectif local, une récompense et un centre d'échanges : un lieu qui change grâce au joueur. |
| **Troc** | Échange auprès d'un habitant : vivres, forge, optique ou cartes, quatre échanges par offre et par jour. | Il évite le tout-artisanat pour les objets non essentiels et donne une raison de revenir au hameau. |
| **Chantier** | Reconstruction automatique du hameau : une pierre toutes les sept secondes environ de jour, porte et lanterne comprises. | Le hameau guérit même quand le joueur n'est pas là ; le résultat reste visible et donne un sentiment d'évolution du monde. |
| **Lanterne céleste** | Lanterne volante lâchée par les hameaux achevés chaque soir ; fabricable (torche, deux fibres, bâton). Elle monte à 46 blocs, veille dix minutes et tient l'encre à distance. | C'est à la fois un feu d'artifice, un refuge vertical et un moyen de retrouver un lieu de loin. |
| **Nef** | Construction façonnée soulevée par un Cœur de nef. On la pilote (**V**), on l'amarre (**C**), on la regarde de l'extérieur (**T**). | La nef est un refuge mobile et une plateforme de construction ; en vol, elle reste modifiable. |
| **Épave de nef** | Reste de nef échouée ; deux éclats de luminite raniment son cœur. | Elle offre une nef très tôt, en échange d'une exploration risquée. |
| **Caveau / autel** | Vestiges des Veilleurs enterrés ou isolés, gardés ou piégés, contenant coffres et éclats de luminite. | Ce sont les lieux de fouille qui récompensent l'exploration à pied. |
| **Grotte et milieux** | Cavernes souterraines en quatre milieux : jardins de **lampignons** sous **lianes luisantes**, **géodes** d'améthyle, **roche ardente** (brûle debout, passe accroupi), salles à **concrétions** et piliers. | Le sous-sol n'est pas qu'un couloir de minerai : chaque milieu a ses blocs, ses dangers et sa lumière. |
| **Gobe-lueur** | Créature souterraine qui avale les torches et s'allume. Frappée, elle les recrache ; trois torches offertes (ou une lueur en bocal) la font suivre le joueur. | Récompense la curiosité : un compagnon lumineux qui remplace le fanal, pierres de veille et marée comprises. |
| **Moutelle** | Petite créature qui danse quand le carillon joue. | Détail de vie du monde : la musique a un effet visible sur la faune. |
| **Léviathan** | Créature géante qui se manifeste après trois phares rallumés. | C'est la conséquence des actions du joueur : rallumer la lumière attire quelque chose. |
| **Barque** | Embarcation à rames (10 planches, 4 bâtons, 1 torche), avec lampe de proue. | Elle ouvre la mer et les temples noyés ; la rame demande de regarder où l'on va et de gérer son souffle. |
| **Temple noyé** | Rotonde engloutie, environ tous les 260 blocs en pleine mer, avec coffre et **évents**. | Donne un but à l'exploration marine autre que la pêche au paysage. |
| **Évent** | Bloc ou source d'air sous l'eau qui permet de respirer ; fabricable. | Il rend les temples explorables sans apnée infinie, tout en gardant la jauge de souffle comme contrainte. |

## L'interface et le multijoueur

| Terme | Définition | Pourquoi c'est important |
|---|---|---|
| **HUD** | Informations à l'écran en jeu : boussole en haut, barre d'objets en bas, jauges (santé, faim, souffle, encre), messages. **F1** masque l'interface, **F3** affiche les informations de débogage. | Le HUD reste discret pour laisser voir le monde ; chaque élément qui apparaît correspond à une information utile sur-le-champ. |
| **Carnet du veilleur** | Carnet (**J**) à quatre onglets : **Étapes** (quatorze étapes, du premier arbre aux trois phares), **Carte** (lieux découverts et balises), **Album** (photos, encadrement, suppression) et **Chant** (composeur de carillons). | Il donne un fil rouge souple : pas d'objectif unique, mais une trace de ce qui a été vu, construit, photographié et composé. |
| **Album** | Onglet du carnet qui liste les PNG de `mondes/photos`, affiche un aperçu 224×126, permet de supprimer une photo ou de l'encadrer (`src/album.rs`). | Il remet dans le jeu les photos prises avec **F2** et donne un usage aux cadres. |
| **Cadre photo** | Bloc artisanable (2 planches, 1 verre) posé par « Encadrer » sur le mur ou le sol visé ; sa position et le nom de la photo sont gardés dans `Meta.cadres`. | Il matérialise la photo dans le monde ; le bloc affiche pour l'instant une marine de nuit générique. |
| **Balise** | Point nommé posé sur la carte par la touche **B** à la position du joueur (64 au plus), retiré par « Suppr. ». | Elle marque un camp, une mine ou une construction pour s'y retrouver dans un grand monde. |
| **Composeur de carillons** | Onglet **Chant** : grille de seize temps (0,32 s chacun) et quatre timbres (Clair, Garance, Mousse, Azur), avec Écouter, Effacer, Partager et Charger. | Il rend la musique accessible sans calculer de rayons ; le partage passe par `mondes/melodie.txt` et un code `FANAL-MEL-1-…`. |
| **Options de monde** | Cases de l'écran « Nouveau monde » : Paisible, Difficile, Encre douce, Sans encre, Journées plus courtes, Mort définitive, Sans ruines ni phares. | Elles laissent choisir sa pression sans toucher à l'équilibre par défaut ; elles sont fixées à la création (`OptionsMonde`). |
| **Panorama** | Monde voxel affiché derrière le menu titre, généré pour l'occasion. | Le menu montre le vrai jeu plutôt qu'une illustration figée ; le moteur sert aussi de vitrine. |
| **Écran de chargement** | Écran bleu nuit (phare, barre de laiton, astuce, version) affiché au lancement, à la création et à l'ouverture d'un monde. | Il rend visible un vrai travail (colonnes, banque de sons) et sa barre ne recule jamais. |
| **Mode photo** | (**P**) l'œil quitte le corps, vole dans un rayon de 90 blocs autour du joueur, règle champ de vision, heure et exposition, puis capture un PNG. **F2** prend une photo directe. | C'est l'outil de création d'images du jeu ; les captures de la documentation viennent du moteur, pas de retouches. |
| **Crédits** | Écran listant conception et code, remerciements, musique et bruits, textures, police et créatures, outils libres. Accessible depuis le menu titre et la pause. | Il reconnaît les outils et la contrainte d'originalité : tout ce qui est visible est produit par le dépôt. |
| **Multijoueur** | Bouton du menu titre (sous « Nouveau monde ») qui ouvre le menu du réseau local : « Créer un serveur » et « Rejoindre », avec le rappel « Le monde solo reste solo. » | Le multijoueur local est séparé du solo ; le solo n'est jamais modifié par ces écrans. |
| **Hôte** | Le joueur (n° 0) qui possède le monde, la sauvegarde et l'autorité de simulation. Il écoute en TCP et UDP avec `Hote::demarrer_nomme(port, nom)`, répond aux recherches d'hôte et avance tous les joueurs à pas fixe (`update_hote`). | L'autorité de l'hôte simplifie la simulation et la sauvegarde : un seul monde fait foi. |
| **Invité** | Joueur distant (n° 1 à 3) connecté à un hôte avec `Invite::connecter(adresse, nom)`. Il envoie ses entrées (`EntreeJoueur` en UDP) et applique les instantanés et les blocs reçus ; il ne sauvegarde jamais. | L'invité n'a pas d'autorité : son monde et son temps viennent de l'hôte. |
| **Joueur local** | Le joueur contrôlé sur cette machine, désigné par `Game.local` (0 en solo, 0 chez l'hôte, numéro attribué chez l'invité). | Le rendu et les entrées ne s'appliquent qu'à lui ; les autres joueurs sont dessinés comme avatars distants (`joueurs_geo`). |
| **Serveur** | Dans FANAL, l'hôte qui héberge la partie en réseau local (`src/reseau.rs`), pas une machine séparée ni un service en ligne. « Créer un serveur » ouvre l'écran « Héberger » (nouveau monde ou monde sauvegardé, port 7777). | Distinguer ce qui existe vraiment évite les malentendus : le réseau local fonctionne, le jeu en ligne reste dans [TODO.md](TODO.md). |
| **Héberger** | Écran qui choisit le monde à héberger (« Précédent » / « Suivant ») puis « Créer un serveur » : le monde se charge et le serveur écoute en TCP et UDP sur le port 7777. | C'est le point d'entrée de l'hôte ; le monde reste chez lui et les invités s'y connectent. |
| **Rejoindre** | Écran de saisie de l'adresse de l'hôte (par exemple `192.168.1.20:7777`, port 7777 par défaut) ; « Rejoindre » ou `Entrée` ouvre la connexion TCP locale ; « Chercher » détecte les hôtes du réseau local (`chercher_hotes`). | C'est le point d'entrée de l'invité ; `normaliser_adresse` accepte l'adresse avec ou sans port. |
| **Entrée réseau** | `EntreeJoueur` : version sérialisable des entrées (avant/arrière, côté, saut, accroupi, course, regard, clics, molette, case, actions), envoyée en UDP par l'invité et rejouée par l'hôte. | L'hôte seul simule : les invités n'envoient que leurs intentions, jamais leur position. |
| **Instantané d'état** | `EtatReseau` : temps, phares, `EtatJoueur` de chaque joueur actif (position, orientation, sac, santé, faim, souffle, fanal, geste, panneau ouvert, séquence acquittée), créatures et bêtes proches, positions des néfs, conteneurs ouverts, chantiers, hameaux, objectifs, drapeaux, optiques et aubes ; envoyé en UDP par l'hôte environ toutes les 33 ms. | C'est ce qui permet à l'invité de voir les avatars, son sac et le monde vivant sans simuler celui-ci. |
| **État local de l'invité** | `EtatLocalInvite` : sac, équipement, panneau ouvert et conteneur ouvert, numérotés par `seq` et envoyés en TCP seulement quand l'invité les modifie ; l'hôte les applique si `seq` est plus récent et acquitte dans l'instantané. | L'invité garde son état optimiste tant que l'hôte n'a pas acquitté : un vieux message ne peut pas écraser un coffre ou un sac déjà validé. |
| **Pas fixe réseau** | `update_hote` exécute des pas fixes `DT = 1/120 s` pour l'hôte (`Game::update`) et chaque invité actif (`pas_distant`, qui bascule `local`). Les impulsions sont consommées au premier sous-pas puis effacées. | Le même code de mouvement sert à tous les joueurs et le résultat ne dépend pas de la fréquence d'image. |

![Écran Multijoueur](../captures/v1.0.7-multijoueur.png)

*L'écran Multijoueur de la v1.0.7, avant l'ajout des écrans « Héberger » et « Rejoindre » et du réseau local.*

## Le code et les tests

| Terme | Définition | Pourquoi c'est important |
|---|---|---|
| **`Joueur`** | Structure de `src/joueur.rs` qui contient tout l'état d'un joueur : avatar, sac, main, équipement, santé, faim, souffle, encre, minage, truelle, optique, chant, plan du hameau, gestes annulables. | Isoler l'état d'un joueur est la base du multijoueur : `Game` en contient plusieurs et le solo reste compatible. |
| **`Game`** | Structure de `src/game.rs` qui tient l'état vivant d'une partie : monde, `joueurs`, entités, météo, particules, sons, interface locale. Environ 60 champs `pub`. | C'est le centre de la simulation ; son `Deref` vers le joueur actif évite de réécrire le code solo pendant la transition multijoueur. |
| **`Deref` / `DerefMut`** | Redirection automatique des champs du joueur (`g.pl`, `g.inv`, `g.hp`…) vers `joueurs[local]`. | Compatibilité temporaire : pratique aujourd'hui, à ne pas confondre avec un accès explicite `g.joueurs[i]` dans le code multi-joueurs. |
| **`Meta`** | Partie sauvegardée d'un monde, sérialisée en JSON dans `monde.json` : joueur, découvertes, phares, et depuis l'étape 3 balises, cadres photo, mélodie, timbre et options de monde. | Les champs ajoutés portent `#[serde(default)]` pour que les anciens mondes se chargent toujours. |
| **`OptionsMonde`** | Structure de `src/game.rs` qui porte les options de création et pilote `Game::create_opts` : génération (`sans_ruines`), météo (encre), survie (faim, mort définitive), bêtes (paisible, difficile). | Elle centralise des règles qui touchent plusieurs modules sans changer le format des sauvegardes. |
| **`Frame`** | Contrat entre logique et rendu (`src/render.rs`) : caméra, ciel, entités, particules, interface. | Il permet de simuler, capturer et tester sans fenêtre, avec le même code de rendu. |
| **Colonne** | Ensemble des blocs d'une position `(x, z)` sur toute la hauteur (8 sections de 32 blocs, `H = 256`). | C'est l'unité de génération, de lumière et de sauvegarde (`r.X.Z.fnl` couvre 16×16 colonnes). |
| **Section** | Cube de 32×32×32 blocs, soit `Uni(u16)` (une valeur unique) soit `Dense` (32 768 valeurs partagées). | Le format `Uni` économise mémoire et disque sur les zones d'air et de pierre uniformes. |
| **Arène** | Allocateur GPU de `Renderer` (quads, détail, modèles) qui libère à l'unité et grandit au besoin. | Il évite de recréer un tampon à chaque section et gère la mémoire limitée des cartes ; un échec doit toujours être signalé. |
| **`Store`** | Gestionnaire des régions de sauvegarde en mémoire (`src/save.rs`) qui ne réécrit que le nécessaire, de façon atomique. | C'est lui qui protège les constructions contre les coupures et les fichiers abîmés (`.corrompu`, `.bak`). |
| **Pas fixe** | Physique avancée par pas de `1/120 s` (`DT` dans `src/player.rs`), avec interpolation à l'affichage. | Les sauts et collisions donnent le même résultat quel que soit le nombre d'images par seconde. |
| **Shader / WGSL** | Petit programme graphique écrit en WGSL (`src/shaders/`), exécuté par le GPU. | Un shader par rôle (`voxel`, `water`, `scene`, `post`, `ui`…) : le rendu reste modulaire et lisible. |
| **wgpu** | Bibliothèque Rust qui parle à Vulkan et DirectX 12. | Elle permet un seul code de rendu pour Windows et pour les essais Linux. |
| **`robot`** | Fonctionnalité de compilation (`--features robot`) qui ajoute `src/tests.rs` et `src/tools.rs`. | Le jeu livré ne contient pas les outils de test ; la CI vérifie qu'aucun repère du robot n'y figure. |
| **Scénario** | Test de bout en bout joué par le robot à travers la vraie `App` et le vrai rendu (`--test nom`). | Il vérifie des parcours réels (monde, interface, sauvegarde) que des tests unitaires ne verraient pas. |
| **Singe** | Scénario aléatoire (`--test singe42`) qui appuie au hasard sur les touches et voyage, avec une graine reproductible. | Il cherche les plantages et les états incohérents hors des parcours prévus. |
| **`FANAL_MONDES`** | Variable d'environnement qui fixe le dossier des mondes ; **obligatoire** pour le robot. | Elle isole les tests des vrais mondes du joueur et permet des campagnes reproductibles. |
| **`FANAL_API`** | Variable qui force `dx12` ou `logiciel` (DirectX 12 avec adaptateur logiciel) sous Windows. | Elle dépanne un pilote capricieux et fait tourner la CI Windows sans carte graphique. |
| **`FANAL_ARENE_ESSAI`** | Variable qui réduit les réserves initiales des arènes GPU (64 entrées). | Elle éprouve la croissance des arènes sur un petit adaptateur comme llvmpipe. |
| **`reglages.json`** | Fichier JSON des réglages et des touches, à la racine du dossier des mondes. | Il est relu au lancement ; des valeurs inconnues ne doivent pas empêcher le démarrage. |
| **`plantage.log`** | Journal écrit à côté des mondes en cas de panique, d'erreur de démarrage ou d'incident de sauvegarde. | C'est la première pièce à demander dans un rapport de bug au lancement. |
| **llvmpipe** | Rendu logiciel Vulkan utilisé par la CI Linux. | Il permet de lancer certains essais sans GPU, mais ne remplace pas un essai sur une vraie carte. |

Voir aussi : [README](../README.md), [Architecture](ARCHITECTURE.md), [Tests](TESTS.md), [Contribuer](CONTRIBUTING.md) et [Rapport d'analyse](../RAPPORT-ANALYSE.md).
