# FANAL

**Survie et construction en voxels, à la première personne. Ici, la lumière est une matière.**

Site officiel : <https://rudyofficiel.github.io/Fanal-Voxel/> — présentation animée, captures du jeu et bouton pour installer le launcher dans sa dernière version.

![Veillée sous les lanternes célestes](captures/v0.21.0-lanternes.png)

*Les lanternes célestes éclairent la nuit au-dessus d'un hameau relevé. La lumière n'est pas qu'un décor : elle repousse l'encre, compose certains blocs et commande des ponts.*

Chaque nuit, une **marée d'encre** monte du sol et efface ce qu'elle touche. La lumière la repousse, mais elle fait surtout mieux que cela : elle **compose** la matière. La *pierre de veille* n'est solide que dans la lumière ; la *pierre d'ombre* n'est solide que dans le noir. Une torche déplacée ouvre une porte, une lanterne éteinte retire un pont, un rayon bien dirigé construit à distance. Une *lentille* projette jusqu'à 24 blocs la lumière posée dans son dos ; un *miroir* coude ce rayon ; un *vitrail* le teinte et change son effet. Et une construction bâtie autour d'un *cœur de nef* s'envole.

FANAL est un jeu original écrit en **Rust** avec **wgpu** (Vulkan ou DirectX 12). Le moteur, les textures, les icônes, la police, les créatures, les sons et l'interface sont produits par le code de ce dépôt. Aucun élément d'un autre jeu n'est utilisé. Cette contrainte explique une grande partie du projet : chaque objet visible ou audible est dessiné, sculpté ou synthétisé par le programme, ce qui rend le jeu autonome et reproductible.

## Sommaire

- [Installer](#installer)
- [Le launcher FANAL](#le-launcher-fanal)
- [Site web](#site-web)
- [Interface et premiers pas](#interface-et-premiers-pas)
- [Commandes](#commandes)
- [Une première journée](#une-première-journée)
- [Le monde et la lumière](#le-monde-et-la-lumière)
- [La nef](#la-nef)
- [Les hameaux et le carnet](#les-hameaux-et-le-carnet)
- [Sous terre](#sous-terre)
- [La mer](#la-mer)
- [Multijoueur : l'état actuel](#multijoueur--létat-actuel)
- [Développer et tester](#développer-et-tester)
- [Où sont les sauvegardes](#où-sont-les-sauvegardes)
- [Documentation et limites connues](#documentation-et-limites-connues)

## Installer

| | Télécharger | Installer |
|---|---|---|
| **Windows** 10/11, 64 bits | [Fanal-Windows.exe](../../releases/latest/download/Fanal-Windows.exe) | Ouvrir le fichier et suivre l'installateur. Aucun droit d'administrateur requis. |
| **Windows portable** | `Fanal-<version>-windows-x64.zip` dans la release | Décompresser le dossier où vous voulez et lancer `Fanal.exe`. |

Le jeu n'a pas de signature payante chez Microsoft, d'où un avertissement possible au premier lancement : *Informations complémentaires* → *Exécuter quand même*. L'installateur installe le jeu dans `%LOCALAPPDATA%\Programs\Fanal`.

Chaque release fournit aussi `Fanal-Launcher-Windows.exe` (le launcher séparé décrit ci-dessous), un ZIP portable par version, un fichier `versions.json` (liste des versions, notes, taille et SHA-256 du ZIP, plus la version du launcher) et `Fanal-site-<version>.zip` (copie du site statique). Le launcher et les outils s'appuient sur ce manifeste ; il est mis à jour automatiquement par la CI à chaque tag `v*`.

Le [site du jeu](https://rudofficiel.github.io/Fanal-Voxel/) installe le launcher en un clic : son bouton **Installer le launcher** pointe toujours vers la dernière release publiée (`releases/latest`), sans modification du site.

Mondes, réglages et photos sont conservés lors des mises à jour et après désinstallation, dans `%LOCALAPPDATA%\Programs\Fanal\mondes` (ou `mondes\` à côté de `Fanal.exe` s'il est lancé sans installation).

> **In English**: FANAL is a first-person voxel survival and building game where light is a building material. Download the Windows installer above (Windows 10/11 only). If a warning appears on first launch, choose *More info → Run anyway*. The game's text is in French; keys follow their position, so WASD works on a US keyboard.

Le lien de téléchargement pointe vers la dernière release GitHub. Hors de GitHub, utiliser la page [Releases](https://github.com/RudyOfficiel/Fanal-Voxel/releases) du dépôt.

## Le launcher FANAL

`Fanal-Launcher-Windows.exe` est un programme séparé du jeu, dans le même thème (nuit d'encre, laiton, phare et police pixel). Il n'y a aucun compte en ligne : tout reste sur le PC. Au démarrage, la fenêtre mesure 800×450 (redimensionnable, 640×360 au minimum) et aucun terminal ne s'ouvre : les commandes réseau et le jeu sont lancés sans fenêtre de console. Le jeu et le launcher affichent leur icône FANAL dans la barre de titre et la barre des tâches Windows. L'icône FANAL est aussi intégrée aux fichiers `Fanal.exe` et `Fanal-Launcher-Windows.exe` : l'Explorateur et les raccourcis l'affichent. Depuis la version 0.3.0, l'interface est un rail de navigation à gauche (marque, onglets Jouer / Actualités / Profils, profil actif) et un contenu à plat sur fond nuit, traversé par un seul faisceau de phare discret.

- **Profils locaux** : chaque profil a un nom, une couleur et, en option, un code PIN de 4 à 8 chiffres. Le PIN est stocké salé et haché (SHA-256) ; il protège l'accès au profil sur ce PC, ce n'est pas un mot de passe fort. Un profil peut être verrouillé à la main.
- **Mondes séparés** : chaque profil possède son dossier `profils\<id>\mondes`. Au lancement, le launcher transmet ce dossier au jeu avec la variable `FANAL_MONDES`.
- **Actualités** : l'onglet Actualités lit `actualites.json` et garde une copie locale pour lire hors ligne. Le bouton **Actualiser** (ou F5) relit les fichiers du dépôt.
- **Versions** : l'onglet Jouer liste les versions publiées dans `versions.json` (titre, date, notes) et reconnaît celles déjà installées. **Installer** télécharge le ZIP portable, vérifie sa taille et son SHA-256, puis l'extrait dans `versions\<version>\Fanal.exe`. **Jouer** lance la version choisie avec le profil actif.
- **Mises à jour** : toutes les heures, comme au lancement et avec **Actualiser** (F5), le launcher relit `versions.json` et compare la dernière version publiée au jeu installé (« Jeu à jour · vX » ou « Jeu : vX disponible »). Si le bloc `launcher` annonce une version plus récente que celle du launcher, celui-ci télécharge `Fanal-Launcher-Windows.exe` en arrière-plan dans `maj\`, vérifie sa taille et son SHA-256, puis affiche un bandeau avec le bouton **Redémarrer et installer**. Un processus aide caché (`--maj-installer`) attend la fin du launcher, remplace l'ancien exécutable par le nouveau et relance le launcher ; si la copie échoue, il rouvre le nouvel exécutable depuis `maj\`. Les versions 0.2.x ne se mettent pas à jour seules : il faut installer une dernière fois la 0.3.0 depuis le site ou la release.
- **Sauvegarde automatique** : quand un profil change de version, ses mondes sont d'abord copiés dans `sauvegardes\<id>\<horodatage>-v<ancienne>-vers-v<nouvelle>\`.

Le dossier de données est `%LOCALAPPDATA%\FanalLauncher` sous Windows (surcharge possible avec `FANAL_LAUNCHER_DOSSIER`). Il contient `profils.json`, `profils\`, `versions\`, `sauvegardes\`, `cache\` et `maj\` (téléchargement de la mise à jour du launcher). Le code source du launcher est dans `launcher/` : `cargo build --release --locked -p fanal-launcher`. Ses captures d'écran hors fenêtre se font avec `--capture fichier.png --ecran creation|profils|pin|jouer|actualites|maj`.

Limites actuelles : le launcher vise Windows 10/11 64 bits. La mise à jour automatique (téléchargement GitHub, remplacement de l'exécutable puis relance) a été vérifiée par tests unitaires, compilation et captures hors écran, mais pas encore exécutée sur un vrai PC Windows avec un vrai téléchargement GitHub ; elle reste à confirmer. Le launcher n'est pas signé (avertissement SmartScreen possible).

## Site web

Le site du jeu est publié à l'adresse <https://rudofficiel.github.io/Fanal-Voxel/> par GitHub Pages. Il vit dans `site/`, dans le même dépôt : un site statique (HTML, CSS, JavaScript) sans dépendance ni ressource externe, dans le thème du jeu (nuit d'encre, laiton, crème, police pixel, panneaux à coins dorés).

- **Accueil animé** : la capture des lanternes célestes, une parallaxe, des lanternes qui montent (canvas) et la marée d'encre.
- **Présentation** : le jeu et sa jauge d'encre, la lumière avec une scène que la lanterne du pointeur éclaire, le monde en cinq tableaux (dont le coopératif local illustré par une capture actuelle), une galerie de dix captures du README avec visionneuse, le launcher et une **FAQ** de neuf questions dépliables (compte, configuration, SmartScreen, mise à jour du launcher, multijoueur local et en ligne, sauvegardes, désinstallation, jeu hors ligne, bugs).
- **Bouton « Installer le launcher »** : il pointe sur `releases/latest/download/Fanal-Launcher-Windows.exe`, donc toujours sur la dernière version publiée. Quand l'API GitHub répond, la page affiche le numéro de version et la date de publication, et pointe directement sur les fichiers de cette release ; sinon, le lien `latest` reste valable.
- **Police pixel** : `outils/site/police.py` fabrique `site/assets/fanal-pixel.ttf` depuis `src/font.rs` (mêmes glyphes et accents que le jeu, sans dépendance). `outils/site/images.py` prépare les WebP, l'image de partage et les icônes depuis `captures/`.
- **Contrôles et publication** : `python3 outils/site/verifier.py` vérifie les ressources locales, les ancres, les liens du launcher, la présence de la FAQ (au moins six questions) et la fraîcheur de la police ; la CI le lance dans le job `qualite`. `.github/workflows/pages.yml` vérifie puis déploie `site/` sur GitHub Pages à chaque changement de `site/` sur `main`, ou à la main. Chaque release joint aussi une copie du site (`Fanal-site-<version>.zip`, fabriquée par `outils/paquets/site_zip.py`). Le mouvement réduit et l'absence de JavaScript sont pris en charge (contenu lisible, animations coupées).

## Interface et premiers pas

L'interface est volontairement sobre : des panneaux bleu nuit bordés d'un filet de laiton, une police pixel dessinée par le jeu et des boutons qui réagissent au survol. Le menu sert à la fois de porte d'entrée et de rappel du ton du jeu : derrière lui, le **panorama** est un vrai monde voxel vivant, éclairé par une fin de journée.

### Le menu principal

![Menu principal de FANAL v1.0.7](captures/v1.0.7-menu.png)

*Le menu principal : « Nouveau monde », l'entrée « Multijoueur » en dessous, puis « Mondes », « Réglages / Quitter » et « Crédits ». La version du jeu est rappelée en bas à gauche.*

- **Nouveau monde** ouvre la création d'un monde solo : c'est le parcours normal pour jouer.
- **Multijoueur** ouvre le menu du jeu en commun : **Créer un serveur** (« Héberger », avec l'option PVP) ou **Rejoindre** l'hôte d'une partie, en réseau local ou par Internet. **Le monde solo reste solo** (voir [Multijoueur : réseau local et Internet](#multijoueur--réseau-local-et-internet)).
- **Mondes** liste les mondes déjà enregistrés avec une vignette, le jour courant et le temps de jeu. Il permet de reprendre, de supprimer (avec confirmation) ou de créer un monde.
- **Réglages** règle l'image, le son, la souris, le champ de vision et les touches.
- **Crédits** affiche la conception, les remerciements, les outils libres et la mention du jeu original.
- **Quitter** ferme le jeu proprement ; les parties en cours sont enregistrées par les écrans qui les quittent.

S'il existe au moins un monde, un bouton de reprise (avec le nom du monde) apparaît au-dessus de « Nouveau monde » et rouvre directement le monde le plus récent.

### Créer un monde

![Écran de création d'un monde](captures/v1.0.7-creation.png)

*Création d'un monde : nom, graine facultative et choix entre Survie et Créatif.*

Le nom sert au dossier de sauvegarde et à la liste des mondes. La **graine** est un texte ou un nombre : laissée vide, elle est tirée au hasard ; renseignée, elle donne toujours le même monde pour une version donnée. C'est utile pour partager un lieu, refaire une exploration ou tester.

Deux modes existent :

- **Survie** : le joueur commence les mains vides. Il récolte, fabrique ses outils, mange, respire sous l'eau et craint la marée d'encre. C'est le mode prévu pour découvrir les règles.
- **Créatif** : tous les blocs sont disponibles dans le sac, le vol est débloqué (**F**) et la santé comme la faim restent pleines. C'est le mode de construction libre et de photographie.

Le choix du mode ne change pas le monde : seul le comportement du joueur diffère. Un monde créé en Survie n'est pas « bloqué » par cette étiquette, mais son équilibre est pensé pour la Survie.

L'écran propose aussi des **options de monde** (cases à bascule sur deux colonnes), fixées à la création et enregistrées dans le monde : **Paisible** (aucune bête hostile), **Difficile** (faim plus rapide, encre plus haute, davantage de bêtes), **Marée d'encre douce** ou **Sans marée d'encre**, **Journées plus courtes** (le temps avance 1,4 fois plus vite), **Mort définitive** (le bouton de la mort rend au menu au lieu de ranimer) et **Sans ruines ni phares** (monde vierge, sans vestiges, hameaux ni phares générés). Paisible et Difficile s'excluent ; tout est désactivé par défaut.

### L'écran de chargement

![Écran de chargement au lancement](captures/v1.0.7-chargement.png)

*L'écran de chargement : la scène du phare, le logo, la barre de laiton et une astuce. La barre suit le vrai travail, pas une minuterie décorative.*

L'écran de chargement existe pour une raison précise : un monde voxel ne peut pas être joué tant que les colonnes autour du joueur ne sont pas générées, éclairées et maillées. Plutôt que de figer le jeu sans explication, FANAL affiche ce travail sous la forme d'une barre qui **ne recule jamais** et qui attend aussi la synthèse de la banque de sons, faite dans un fil séparé. La durée minimale et le court fondu de sortie évitent qu'un chargement très rapide ne fasse clignoter l'écran. Trois cas utilisent le même écran : le lancement du jeu, la création d'un monde (avec son nom) et l'ouverture d'un monde existant.

### Réglages et confort

![Écran des réglages](captures/v1.0.7-reglages.png)

*Les réglages : champ de vision, souris, vue, finesse, volume, musique, ombres, synchro verticale, plein écran, commandes, balancement et taille d'interface.*

Chaque réglage est enregistré dans `reglages.json` dès qu'il change. Les commandes sont accessibles depuis **Réglages → Commandes** : cliquer sur une action puis presser une touche la réassigne ; si la touche servait ailleurs, les deux actions **s'échangent** pour éviter les doublons. Les touches sont lues par leur **position physique** : un joueur sur clavier français utilise ZQSD, un joueur sur clavier américain utilise WASD, sans configuration.

Le champ de vision et la sensibilité de la souris sont réglables, ainsi que la distance de vue (en blocs), la finesse de l'interface, le volume des bruits et de la musique, les ombres, la synchronisation verticale, le plein écran, le balancement de la vue en marchant et la taille de l'interface. Le jeu propose aussi un mode photo complet (voir plus bas).

## Commandes

| Touche | Effet |
|---|---|
| ZQSD, Espace, Maj, Ctrl | marcher, sauter, s'accroupir, courir |
| Clic gauche | casser, frapper |
| Clic droit | poser, ouvrir, manger, tirer au lance-lueur, prolonger à la truelle |
| Clic du milieu | prendre en main le bloc visé |
| 1 à 9, molette | choisir un objet |
| E | sac et artisanat |
| J | carnet : étapes, carte, album, chant |
| R | forme du bloc : dalle, escalier, pente, pilier… |
| L | allumer ou éteindre le fanal porté |
| U | annuler la dernière pose (reflets et truelle compris) |
| G | jeter l'objet tenu |
| F | voler (mode créatif) |
| V, C, T | nef : prendre la barre, amarrer, changer de vue |
| P | mode photo |
| F1, F2, F3, F11 | affichage, photo, informations, plein écran |

Toutes ces touches, sauf les fonctions réservées à la souris et les touches système, se changent dans **Réglages → Commandes**. L'annulation **U** garde les derniers gestes en mémoire ; elle est vidée à la fermeture du monde, pour ne pas rappeler une pose disparue.

## Une première journée

1. **Trouver du bois.** Gardez le clic gauche sur un tronc. Le sac (**E**) transforme le bois en planches, bâtons, établi, puis pioche. Une pioche en bois suffit pour la roche tendre ; le reste demande mieux.
2. **Descendre sous terre.** Creusez : moellon, houille, cuivre. Un fourneau et des torches suffisent pour la première nuit. Le fourneau transforme le minerai en lingot et cuit la nourriture ; il faut du combustible.
3. **Préparer la nuit.** Murez-vous, éclairez-vous ou prenez de la hauteur avant le crépuscule. L'échelle violette à droite de l'écran montre jusqu'où monte l'encre. La lumière repousse l'encre ; rester dans le noir trop longtemps ronge la santé.
4. **Suivre la boussole.** Le lendemain, les tours de la boussole indiquent les phares. Quatre **éclats de luminite** rallument un phare ; chaque phare éveillé devient un refuge, repousse l'encre à 96 blocs et sert d'étape de voyage.

Trois phares rallumés attirent quelque chose. Le jeu ne le dit pas dès le début : c'est au joueur de comprendre que la lumière qu'il rallume a un prix.

## Le monde et la lumière

### Lire le HUD et la boussole

![Boussole et HUD en jeu](captures/v1.6.0-boussole.png)

*Le ruban de boussole en haut : verre fumé à pointes effacées, liserés de laiton, graduations tous les 5°, 15° et 45°, points cardinaux, icônes de phares et de point de retour, étiquette avec le nom et la distance du prochain phare éteint, flèche au bord quand il sort du ruban. En bas, la barre d'objets ; en haut à droite, la minimap.*

La boussole n'est pas un simple ornement : c'est l'outil de navigation principal. Elle indique **où est le nord** et, surtout, **où sont les phares**. Un phare éteint proche apparaît avec son icône et, sous le ruban, son nom et sa distance ; quand il approche du bord, une flèche indique le côté où tourner. Un phare allumé change d'icône et de couleur, le point de retour du joueur est marqué par une petite maison turquoise, et les graduations tous les 5° aident à se repérer même sans phare en vue.

![Grande carte](captures/v1.6.0-carte.png)

*La grande carte ouverte avec **M** : 512 blocs de côté autour du joueur, relief ombré, eau, phares, départ et flèche du joueur ; l'heure du monde s'affiche dessous.*

Le reste du HUD reste discret pour ne pas masquer le monde : minimap en haut à droite (**M** ouvre la grande carte), barre d'objets en bas, santé, faim, souffle et jauge d'encre quand elles changent. Les informations de débogage s'affichent avec **F3**, et **F1** masque l'interface pour les captures.

### Composer avec la lumière

La lumière est une matière : chaque bloc réagit à elle d'une façon prévisible. Cette règle unique explique presque tout le système de construction.

- **Pierre de veille** : solide éclairée, traversable dans le noir. **Pierre d'ombre** : l'inverse, solide dans le noir et traversable éclairée.
- **Lentille** : posée, elle vise où vous regardez (accroupi, elle vous vise). Elle s'allume dès que son dos reçoit une lumière forte : torche, lanterne, braise, autre rayon, soleil ou fanal porté. Le rayon parcourt jusqu'à 24 blocs, solidifie la pierre de veille, chasse l'encre et se coupe dès qu'un corps le traverse.
- **Veilleuse** : s'allume seule à la tombée du jour. Derrière une lentille, elle commande un pont ou une porte qui n'existe que la nuit.
- **Miroir** : coude un rayon à angle droit et lui rend toute sa portée. Clic droit pour le tourner (six orientations) ; posé accroupi, il renvoie vers le haut.
- **Vitraux** : le soleil peint leurs couleurs au sol, et un rayon qui en traverse un change de nature. **Garance** : il brûle les bêtes. **Mousse** : il fait pousser blé, arbres et baies. **Azur** : il vous porte, dans les airs comme dans les coudes. Un pas de côté pour descendre, Maj pour redescendre un puits vertical.
- **Carillon** : une impulsion parcourt chaque rayon, une case par temps, six par seconde, et fait sonner les carillons qu'elle traverse. Clic droit : note plus haute ; **R** : plus basse (quinze notes). La couleur du rayon choisit le timbre (lamelle, corde grave, flûte, cristal), sa longueur arrondie à quatre temps fait la boucle, et tous les rayons jouent ensemble. Les moutelles dansent.
- **Équerre du bâtisseur** : reflète tout ce que vous posez ou cassez à moins de 24 blocs (un coffre ou un fourneau se reflète, mais ne se casse qu'un à la fois). Clic droit dessus : est-ouest, nord-sud, ou en croix (quatre blocs d'un clic). Les reflets consomment leurs blocs ; l'aperçu bleu montre où ils iront.
- **Truelle** : prolonge d'un clic toute la face visée, jusqu'à 32 blocs puisés dans le sac ; accroupi, elle se limite à une rangée.
- **Cœur de nef** : fait voler ce qui l'entoure (voir [La nef](#la-nef)).

![Rayons de lumière et vitraux](captures/v0.15.0-rayons.png)

*Un réseau de lentilles et de miroirs : les rayons traversent les vitraux, éclairent les volumes et composent la pierre de veille à distance. Le joueur peut ainsi construire sans être sur place.*

L'intérêt de ces règles est qu'elles se combinent : un couloir, une lentille et trois pierres de veille au sol font une trappe qui ne s'ouvre que si quelqu'un traverse le rayon ; un puits vertical se remonte avec un miroir accroupi et un vitrail azur ; un carillon peut servir d'alarme ou de porte musicale. Rien n'est scripté : c'est le même calcul de lumière qui décide de la solidité, de l'éclairage et du son.

### Météo et ciel

La météo est déduite de la graine : averses, orages avec éclairs et tonnerre retardé par la distance, neige en altitude, sols mouillés, flaques, arc-en-ciel après la pluie. La pluie ne décore pas seulement le ciel : elle **lave l'encre** et abaisse la marée. Un toit arrête la pluie au-dessus du joueur, ce qui donne un abri réel aux constructions.

## La nef

![Nef en vol](captures/v0.5.0-nef.png)

*Une nef soulevée par son Cœur d'aéronef, vue depuis l'extérieur avec **T**. Les blocs façonnés qui la composent restent modifiables.*

Le **Cœur d'aéronef** posé sur une construction soulève tous les blocs façonnés qui la composent, jusqu'à 2 400 : planches, pierre taillée, verre, laine, tuiles, coffres et fourneaux avec leur contenu. Une fois en vol, on pilote (**V** pour prendre la barre), on lâche la barre pour marcher sur le pont, on vire par quarts de tour et on amarre (**C**) pour rendre les blocs au monde. La nef est volontairement construite avec les mêmes blocs que le reste : elle n'est pas un véhicule séparé, mais une **propriété du monde**. C'est ce qui permet de la modifier en vol, d'y ranger des coffres et d'en faire un refuge mobile.

Les **épaves de nef** sont des vestiges de ce système : deux éclats de luminite raniment leur cœur et permettent de décoller dès le premier jour, sans avoir tout construit soi-même.

## Les hameaux et le carnet

![Hameau relevé](captures/v0.20.0-hameau-apres.png)

*Un hameau rallumé et reconstruit par ses habitants : maisons réparées, lampadaires allumés, cultures et paysage vivant.*

Les hameaux sont vides et leurs lampadaires éteints. Le clic droit rallume une lanterne, ou vous pouvez en reposer une au sommet du poteau. Quand **tous** les lampadaires sont allumés, trois habitants reviennent, l'encre n'approche plus et un clic droit sur l'un d'eux ouvre le **troc** : vivres, forge, optique ou cartes, quatre échanges par offre et par jour.

Un hameau rallumé se **rebâtit** : de jour, ses habitants remettent une pierre toutes les sept secondes environ, porte et lanterne comprises. Le chantier avance aussi en votre absence et pendant votre sommeil, ce qui rend le hameau utile sans obliger le joueur à rester sur place. Ce que vous avez posé dans une maison reste à vous. Une fois le hameau achevé, ses habitants lâchent chaque soir des **lanternes célestes**.

La lanterne céleste se fabrique aussi (une torche, deux fibres, un bâton : deux lanternes). Clic droit : elle monte à 46 blocs et veille dix minutes, visible de très loin, de quoi retrouver un refuge. Sous un plafond, elle s'y arrête, éclaire et tient l'encre à distance.

Le **carnet du veilleur** (**J**) sert de fil rouge : quatorze étapes, du premier arbre aux trois phares, et une carte qui se dessine là où vous passez, avec les phares, hameaux, caveaux, épaves et nefs découverts. Il évite de donner un objectif unique : le joueur choisit ce qu'il veut explorer, mais le carnet garde une trace de ses découvertes.

### Le carnet : album, balises et carillons

Le carnet a quatre onglets : **Étapes**, **Carte**, **Album** et **Chant**.

- **Album** : liste les photos PNG de `mondes/photos` (de la plus récente à la plus ancienne), affiche un aperçu 224×126 et permet de naviguer (‹ ›), de **Supprimer** la photo ou de l'**Encadrer** dans le monde. « Encadrer » vise un mur ou le sol à moins de 6 blocs, consomme un bloc **Cadre photo** (établi : 2 planches, 1 verre) et pose le cadre ; le nom de la photo est conservé avec le cadre dans `monde.json`. Le cadre affiche pour l'instant la même marine de nuit : projeter l'image choisie sur le bloc reste à faire.
- **Carte** : en plus des lieux découverts, elle affiche les **balises** (points orange). **B** active le champ de nom, **Poser** (ou Entrée) ajoute une balise à la position du joueur, **Suppr.** retire la dernière (64 balises au plus).
- **Chant** : un **composeur de carillons** de seize temps (0,32 s par temps). Un clic sur une case passe à la note suivante, un clic droit au silence ; quatre timbres (Clair, Garance, Mousse, Azur). **Écouter** rejoue la grille avec les sons du carillon, **Effacer** la vide ; **Partager** écrit le code `FANAL-MEL-1-<timbre>-<16 notes>` dans `mondes/melodie.txt` et **Charger** le relit.

### Bâtir son propre phare

Le **foyer** se fabrique à l'établi (8 briques de roche, 2 éclats de luminite, 1 lentille) ou se prend au catalogue créatif. Posé comme un bloc, un clic droit avec 4 éclats de luminite l'éveille : il repousse l'encre à 96 blocs, devient un point de voyage et s'ajoute aux phares allumés. C'est au joueur de bâtir sa tour, ses vitraux et sa lentille autour.

## Sous terre

![Milieux souterrains](captures/v0.9.0-dessous.png)

*Une salle souterraine et ses concrétions : la lumière des lianes, des lampignons et des géodes transforme les cavernes en milieux à part entière.*

Sous la surface, les cavernes ont quatre **milieux** : jardins de lampignons géants sous des **lianes luisantes** couleur laiton, **géodes** d'améthyle, coulées de **roche ardente** qui brûlent qui s'y attarde debout (accroupi, on passe), salles à **concrétions** et piliers. Six blocs nouveaux se rapportent pour bâtir, et les matériaux locaux obligent à s'adapter : on n'a pas toujours du bois sous la main.

Le **gobe-lueur** avale les torches qu'il aperçoit et son ventre s'allume. Frappez-le : il les recrache et détale. Offrez-lui trois torches (ou une lueur en bocal) : il vous suit partout et remplace le fanal, pierres de veille et marée d'encre comprises. C'est une récompense pour qui accepte de partager sa lumière plutôt que de la garder.

## La mer

![Barque sur l'eau](captures/v0.13.0-barque.png)

*La barque à rames, sa lampe de proue et la mer au coucher du soleil. La rame demande de regarder où l'on va et de gérer son souffle.*

- **Barque** (établi : 10 planches, 4 bâtons, 1 torche) : clic droit sur l'eau pour la poser, clic droit dessus pour embarquer. Avancer et reculer pour ramer, côtés pour virer, Ctrl pour forcer l'allure, Maj pour descendre, clic gauche pour la reprendre. Sa lampe de proue remplace le fanal.
- **Temples noyés** : une rotonde engloutie tous les 260 blocs environ en pleine mer, avec un coffre et des **évents** autour desquels on respire. L'évent se fabrique aussi : de quoi vivre sous l'eau.

La mer n'est pas qu'une frontière : c'est un autre terrain de jeu. La barque permet de longer les côtes et d'atteindre les temples, et les événements sous-marins donnent un but à l'exploration aquatique, sans supprimer la tension du souffle.

## Multijoueur : réseau local et Internet

FANAL propose un **multijoueur coopératif**, de 2 à 4 joueurs, sur le réseau local ou par Internet. Il s'utilise depuis le bouton **Multijoueur** du menu titre :

- **Créer un serveur** ouvre l'écran **Héberger** : on choisit un nouveau monde ou un monde sauvegardé, on coche ou décoche l'option **PVP** (cochée par défaut), puis le serveur écoute sur le port 7777 en TCP et en UDP. Si la box accepte UPnP, le jeu ouvre le port sur la box (TCP et UDP) et affiche l'adresse publique à donner aux amis (par exemple `82.64.1.20:7777`) ; sinon il affiche l'adresse publique et le port à rediriger ;
- **Rejoindre** ouvre l'écran **Rejoindre** : on saisit l'adresse de l'hôte (locale comme `192.168.1.20:7777`, publique, ou `127.0.0.1:7777` pour deux parties sur la même machine), puis on clique sur **Rejoindre**. L'écran de chargement laisse place à la partie dès que le monde reçu est prêt. Sur le réseau local, le bouton **Chercher** détecte les hôtes ;
- **Échap** ou **Retour** revient au menu précédent. Le monde solo n'est jamais touché par ces écrans : il reste strictement solo (mêmes sauvegardes, mêmes scénarios).

**L'hôte fait autorité.** Il garde le monde, l'heure, les blocs et la sauvegarde ; il avance la simulation à pas fixe (`1/120 s`) pour tous les joueurs. L'invité n'a pas d'autorité : il envoie ses entrées (déplacements, regard, clics, choix d'objet) et reçoit l'état des joueurs et les blocs modifiés. Les messages fiables (arrivée, monde initial, blocs) passent par TCP ; les entrées et les instantanés d'état passent par UDP. Si l'UDP ne passe pas chez un invité (réseau filtré), ses entrées et les instantanés prennent automatiquement le relais par TCP, sur la connexion déjà ouverte. L'hôte apprend l'adresse UDP réelle de l'invité derrière sa box à son premier paquet. Tout est écrit avec `std::net`, `serde_json` et un client UPnP minimal, sans nouvelle dépendance.

Ce qui est synchronisé aujourd'hui : les avatars et leurs déplacements, les sacs et objets tenus, la santé, la faim, le souffle, l'heure, les phares et les blocs cassés ou posés ; aussi les créatures et les bêtes, les conteneurs (coffres et fourneaux ouverts, avec état local numéroté et acquitté par l'hôte), les néfs et leur position, les lentilles et carillons, les chantiers, les hameaux, les objectifs et les drapeaux, les objets au sol et leur ramassage par les invités, les barques et la rame des invités, le Léviathan et ses lumières, les dards, les lanternes célestes, les cadres photo, les équerres, les braises, les lieux découverts, les sons et les raisons de mort. Le **PVP** permet de blesser et tuer les autres joueurs (armure et répit de 0,45 s comme en solo) ; l'invité mort voit « Rallumer » et renaît chez l'hôte. L'invité charge le monde autour de sa position ; un bloc modifié avant son arrivée dans le rayon chargé de l'hôte lui est envoyé à l'accueil. Seul l'hôte sauvegarde : un invité ne crée ni ne modifie jamais de monde.

Ce qui **n'existe pas encore**, et les limites : pas de serveur relais public — derrière une box sans UPnP, il faut rediriger le port 7777 en TCP et en UDP vers l'ordinateur de l'hôte et autoriser FANAL dans le pare-feu Windows, et en CGNAT (adresse publique partagée) il faut passer par un réseau virtuel privé (Tailscale, ZeroTier) ; les particules ne sont pas synchronisées ; les créatures hostiles et le Léviathan ciblent le joueur hôte ; le monde est chargé autour du joueur hôte seulement ; pas de chat. Le scénario robot `multi` (52 vérifications) relie deux robots — et un troisième invité — dans le même processus sur `127.0.0.1`, avec conteneurs, créatures, néfs, carillons, chantiers, objets au sol, PVP, mort et renaissance, barque, Léviathan et découverte d'hôte, et vérifie aussi « Créer un serveur » depuis l'écran Héberger ; le scénario `coop` garde la séparation locale des joueurs et le menu. Les détails du protocole et des limites sont dans [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

![Écran Multijoueur](captures/v1.4.3-multijoueur.png)

*L'écran Multijoueur : héberger un monde ou rejoindre un hôte, en local ou par Internet.*

## Développer et tester

### Prérequis

- **Rust stable** (édition 2021) avec Cargo. Les versions des bibliothèques sont fixées par `Cargo.lock` : compilez avec `--locked`.
- **Windows 10/11 64 bits** avec une carte graphique compatible Vulkan ou DirectX 12 : c'est la cible du jeu (l'installateur et la CI ne construisent que pour Windows). Sous Windows, il faut les outils de compilation MSVC (Visual Studio Build Tools, charge de travail « Développement Desktop en C++ »).
- **Sous Linux**, la compilation demande le paquet `libasound2-dev` (pour le son). macOS n'est plus pris en charge.

### Compiler et lancer

```sh
cargo build --release --locked
```

L'exécutable est écrit dans `target/release/fanal.exe` sous Windows. Pour lancer le jeu :

```sh
target\release\fanal.exe
```

ou, sans quitter le dépôt : `cargo run --release`. En release, l'exécutable est purement fenêtré (pas de console) et la bibliothèque C est liée statiquement (`.cargo/config.toml`) : il démarre sur un Windows neuf. En debug (`cargo run`), la console reste ouverte et affiche les messages.

Les outils de test n'existent que dans une compilation avec la fonctionnalité `robot` (voir ci-dessous) : le jeu livré ne les contient pas. La CI de publication vérifie même qu'un texte repère du robot est absent de l'exécutable installé.

### Lancer les tests

Les tests sans carte graphique se lancent avec `cargo test --locked` (sauvegardes : format des régions, refus des colonnes abîmées, remplacement atomique répété, restauration de `monde.json.bak` ; écrans de chargement : progression monotone, textes, fondu ; crédits : noms et outils cités).

Les autres tests sont des **scénarios joués par un robot**, à travers les mêmes entrées que le joueur (clavier et souris simulés). Il faut une carte graphique, ou sous Windows `FANAL_API=logiciel` pour forcer DirectX 12 avec l'adaptateur logiciel, et un dossier de mondes jetable.

```sh
cargo build --release --locked --features robot
```

Sous PowerShell :

```powershell
$env:FANAL_MONDES = "$env:TEMP\mondes-essai"
target\release\fanal.exe --test nef
```

Sous `cmd.exe`, remplacez la première ligne par `set FANAL_MONDES=%TEMP%\mondes-essai`. Sans `FANAL_MONDES`, le harnais refuse de démarrer : il ne doit jamais écrire dans vos vrais mondes.

Chaque scénario affiche ses vérifications (`[ok]` ou `[ÉCHEC]`), puis `N vérifications, M échec(s)`, et rend le code de sortie 0 si tout passe.

Scénarios disponibles pour `--test` : `base`, `survie`, `betes`, `phare`, `nef`, `temps`, `carnet`, `levi`, `partie`, `grotte`, `batir`, `rayon`, `hameau`, `mer`, `photo`, `equerre`, `chant`, `gobe`, `celeste`, `anciens`, `credits`, `coop`, `multi`, `contenu`, `chargement`, `touches`, `vitrail`, et `singe` suivi d'un nombre (`singe1`, `singe42`…) pour un singe au clavier qui joue au hasard, voyage, sauvegarde et reprend.

Autres outils de la compilation `robot` : `--fenetre` (essai automatique en vraie fenêtre), `--perf` (durées d'image et mémoire), `--capture fichier.png` (image reproductible), `--menu fichier.png --ecran titre|creer|reglages|commandes|credits|multijoueur|heberger|rejoindre|mondes` (capture d'un menu), `--chargement fichier.png` (aperçu d'un écran de chargement : `--genre demarrage|creation|ouverture`, `--nom`, `--avancement`, `--temps`), `--sons`, `--icones`, `--carte`, `--biomes`, `--ruines`. La CI de PR (`.github/workflows/ci.yml`) vérifie le formatage, Clippy, les tests sans GPU sous Linux et Windows, et le site (`python3 outils/site/verifier.py`) ; la CI de publication (`.github/workflows/paquets.yml`) n'exécute que `nef`, sur tag `v*` ou lancement manuel. Le site est déployé sur GitHub Pages par `.github/workflows/pages.yml`.

Pour en savoir plus : [docs/TESTS.md](docs/TESTS.md) décrit le harnais, les 27 scénarios, les options et les bonnes pratiques ; [docs/CONTRIBUTING.md](docs/CONTRIBUTING.md) donne les conventions de code et la liste des vérifications avant envoi.

### Comprendre le code

Le cœur du jeu est dans `src/game.rs` (`Game`, `Meta`, la boucle de mise à jour), `src/joueur.rs` (`Joueur`, l'état d'un joueur), `src/world.rs` et `src/gen.rs` (monde voxel et génération), `src/render.rs` et `src/shaders/` (rendu wgpu), `src/app.rs` (écrans, HUD, entrées), puis une série de modules par domaine (`survie.rs`, `mobs.rs`, `nef.rs`, `optique.rs`, `chant.rs`, `hameaux.rs`, `barque.rs`, `leviathan.rs`, et `tests.rs` pour les scénarios du robot). `Frame` est le contrat entre la logique et le rendu, ce qui permet de simuler le jeu sans fenêtre pour les tests et les captures. Pour une visite guidée et les raisons de chaque choix : [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Où sont les sauvegardes

Toutes les données du joueur vivent dans un seul dossier, décidé dans cet ordre :

1. le dossier indiqué par la variable `FANAL_MONDES`, si elle est définie ;
2. sinon, sous Windows, `mondes\` à côté de l'exécutable : `target\release\mondes\` pour une compilation locale, ou `mondes\` à côté de `Fanal.exe` si le jeu est lancé sans installation ;
3. une fois installé, `%LOCALAPPDATA%\Programs\Fanal\mondes`.

Contenu :

- un sous-dossier par monde, avec `monde.json` (état, inventaire, position), sa copie de secours `monde.json.bak` et `regions\r.X.Z.fnl` (colonnes modifiées, compressées) ;
- `reglages.json` (réglages et touches) ;
- `photos\` (images enregistrées avec **F2** ou en mode photo, consultables dans l'onglet Album du carnet) ;
- `melodie.txt` (dernière mélodie partagée par le composeur de carillons) ;
- `plantage.log` (dernier plantage, erreur de démarrage ou incident de sauvegarde, écrit à côté des mondes).

Si un enregistrement échoue (disque plein, dossier en lecture seule), le jeu le signale à l'écran et dans `plantage.log`. Un fichier de région abîmé est mis de côté en `.corrompu` ; un `monde.json` abîmé est restauré depuis `monde.json.bak`. Un monde dont le `monde.json` est illisible sans copie de secours est ignoré et signalé, plutôt que d'effacer des constructions en silence.

Pour repartir de zéro : fermez le jeu et supprimez ce dossier (ou videz le dossier de `FANAL_MONDES`).

## Documentation et limites connues

- [Architecture](docs/ARCHITECTURE.md) — modules, monde voxel, rendu, sauvegarde, boucle de jeu et état du multijoueur.
- [Tests et robot](docs/TESTS.md) — harnais `robot`, les 27 scénarios, outils en ligne de commande.
- [Contribuer](docs/CONTRIBUTING.md) — conventions de code, vérifications avant envoi, commits.
- [TODO](docs/TODO.md) — feuille de route et défauts connus, par priorité.
- [Glossaire](docs/GLOSSAIRE.md) — termes du jeu et du code.
- [Rapport d'analyse](RAPPORT-ANALYSE.md) — audit complet du dépôt (points forts, risques, priorités).

![Écran de crédits](captures/v1.0.7-credits.png)

*L'écran de crédits, accessible depuis le menu titre et la pause.*

### Limites connues

- Les sons sont synthétisés et mesurés (niveau, justesse), mais personne ne les a encore écoutés : le volume se règle dans les Réglages.
- Les rayons suivent les axes et ne traversent pas l'eau ; un miroir montre le ciel, pas la scène.
- Les habitants rebâtissent depuis la façade et ne dorment pas ; une lanterne céleste ne compose pas la pierre de veille.
- Les boutons de la souris ne se réassignent pas. L'annulation (**U**) oublie les gestes à la fermeture du monde.
- Les options de monde sont choisies à la création et ne se modifient plus ensuite. Le bloc Cadre photo garde le nom de la photo dans le monde mais affiche encore la même marine de nuit ; projeter l'image choisie sur le bloc reste à faire. La mélodie du composeur est une grille personnelle de seize temps, distincte des carillons posés dans le monde.
- Le multijoueur se joue à 2 à 4, en réseau local ou par Internet : l'hôte ouvre le port 7777 TCP et UDP sur sa box en UPnP quand c'est possible, sinon il faut le rediriger (ou passer par un réseau virtuel privé comme Tailscale ou ZeroTier ; pas de serveur relais public). Le PVP se coche à la création du serveur. Avatars, blocs, créatures, conteneurs, néfs, carillons, chantiers, progression des hameaux, objets au sol, barques, Léviathan, dards, ciel, cadres, sons et morts sont synchronisés ; les particules ne le sont pas, et l'hôte ne charge le monde qu'autour de son propre joueur. Le bouton « Chercher » détecte les hôtes du réseau local (scénario `multi`).
- Testé sur une seule machine : Windows 11, GeForce RTX 4060. Les essais automatisés tournent aussi sous Linux avec llvmpipe (Vulkan logiciel). En cas de perte de la carte graphique, le jeu affiche un message, sauvegarde la partie et se ferme proprement ; il ne recrée pas encore le moteur de rendu à chaud.

Ce que chaque version a apporté : [VERSIONS.md](VERSIONS.md).
