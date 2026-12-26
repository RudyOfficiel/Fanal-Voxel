# FANAL

Survie et construction en voxels, à la première personne. **Ici, la lumière est une matière.**

![Le monde de FANAL](captures/v0.21.0-lanternes.png)

Chaque nuit, une marée d'encre monte du sol et efface ce qu'elle touche. La lumière la repousse, mais elle fait plus que cela : elle **compose** certains blocs. La *pierre de veille* n'est solide qu'éclairée, la *pierre d'ombre* ne l'est que dans le noir. Une torche déplacée ouvre une porte, une lanterne éteinte retire un pont, un dard de lueur en tend un à distance. Une *lentille* projette jusqu'à 24 blocs la lumière posée dans son dos : le rayon solidifie, éclaire, chasse l'encre, et se coupe quand quelqu'un le traverse. Et une construction bâtie autour d'un cœur de nef s'envole.

Jeu original écrit en Rust (rendu wgpu : Vulkan ou DirectX 12). Moteur, textures, icônes, police, créatures, sons et interfaces sont produits par le code de ce dépôt. Aucun élément d'un autre jeu.

## Installer

| | Télécharger | Installer |
|---|---|---|
| **Windows** 10/11, 64 bits | [Fanal-Windows.exe](../../releases/latest/download/Fanal-Windows.exe) | Ouvrir le fichier et suivre l'installateur. Aucun droit d'administrateur requis. |

Le jeu n'a pas de signature payante chez Microsoft, d'où un avertissement possible au premier lancement : *Informations complémentaires* → *Exécuter quand même*.

Mondes, réglages et photos sont gardés lors des mises à jour et après désinstallation, dans `%LOCALAPPDATA%\Programs\Fanal\mondes` (ou `mondes\` à côté de `Fanal.exe` s'il est lancé sans installation).

> **In English**: FANAL is a first-person voxel survival and building game where light is a building material. Download the Windows installer above (Windows 10/11 only). If a warning appears on first launch, choose *More info → Run anyway*. The game's text is in French; keys follow their position, so WASD works on a US keyboard.

## Commandes

Les touches sont lues par leur position : ZQSD sur un clavier français, WASD sur un clavier américain. Toutes se changent dans **Réglages → Commandes** : cliquez sur une touche, pressez la nouvelle ; si elle servait déjà, les deux s'échangent.

| Touche | Effet |
|---|---|
| ZQSD, Espace, Maj, Ctrl | marcher, sauter, s'accroupir, courir |
| Clic gauche | casser, frapper |
| Clic droit | poser, ouvrir, manger, tirer au lance-lueur, prolonger à la truelle |
| Clic du milieu | prendre en main le bloc visé |
| 1 à 9, molette | choisir un objet |
| E | sac et artisanat |
| J | carnet des étapes et carte |
| R | forme du bloc : dalle, escalier, pente, pilier… |
| L | allumer ou éteindre le fanal porté |
| U | annuler la dernière pose (reflets et truelle compris) |
| G | jeter l'objet tenu |
| F | voler (mode créatif) |
| V, C, T | nef : prendre la barre, amarrer, changer de vue |
| P | mode photo |
| F1, F2, F3, F11 | affichage, photo, informations, plein écran |

## Une première journée

1. Gardez le clic gauche sur un tronc. Le sac (E) transforme le bois en planches, bâtons, établi, puis pioche.
2. Creusez : moellon, houille, cuivre. Un fourneau et des torches suffisent pour la première nuit.
3. Murez-vous, éclairez-vous ou prenez de la hauteur avant le crépuscule. L'échelle violette, à droite, montre jusqu'où monte l'encre.
4. Le lendemain, suivez les tours de la boussole : quatre éclats de luminite rallument un phare, et chaque phare éveillé devient un refuge et une étape de voyage.

Trois phares rallumés attirent quelque chose.

## Bâtir avec la lumière

- **Pierre de veille** : solide éclairée, traversable dans le noir. **Pierre d'ombre** : l'inverse.
- **Lentille** : posée, elle vise où vous regardez (accroupi, elle vous vise). Elle s'allume dès que son dos reçoit une lumière forte : torche, lanterne, braise, autre rayon, soleil ou fanal porté.
- **Veilleuse** : s'allume seule à la tombée du jour. Derrière une lentille, elle commande un pont ou une porte qui n'existe que la nuit.
- **Miroir** : coude un rayon à angle droit et lui rend toute sa portée. Clic droit pour le tourner (six orientations) ; posé accroupi, il renvoie vers le haut.
- **Vitraux** : le soleil peint leurs couleurs au sol, et un rayon qui en traverse un change de nature. **Garance** : il brûle les bêtes. **Mousse** : il fait pousser blé, arbres et baies. **Azur** : il vous porte, dans les airs comme dans les coudes. Un pas de côté pour descendre, Maj pour redescendre un puits vertical.
- **Carillon** : une impulsion parcourt chaque rayon, une case par temps, six par seconde, et fait sonner les carillons qu'elle traverse. Clic droit : note plus haute ; R : plus basse (quinze notes). La couleur du rayon choisit le timbre (lamelle, corde grave, flûte, cristal), sa longueur arrondie à quatre temps fait la boucle, et tous les rayons jouent ensemble. Les moutelles dansent.
- Un corps coupe le rayon : une lentille, un couloir et trois pierres de veille au sol font une trappe.
- **Équerre du bâtisseur** : reflète tout ce que vous posez ou cassez à moins de 24 blocs (un coffre ou un fourneau se reflète, mais ne se casse qu'un à la fois). Clic droit dessus : est-ouest, nord-sud, ou en croix (quatre blocs d'un clic). Les reflets consomment leurs blocs ; l'aperçu bleu montre où ils iront.
- **Truelle** : prolonge d'un clic toute la face visée. **Cœur de nef** : fait voler ce qui l'entoure.

## Ramener la vie

Les hameaux sont vides et leurs lampadaires éteints (clic droit pour rallumer une lanterne, ou reposez-en une au sommet du poteau). Tous allumés, trois habitants reviennent, l'encre n'approche plus, et un clic droit sur l'un d'eux ouvre le **troc** : vivres, forge, optique ou cartes, quatre échanges par offre et par jour.

## Les hameaux se relèvent

Un hameau rallumé se rebâtit : de jour, ses habitants remettent une pierre toutes les sept secondes environ, porte et lanterne comprises. Le chantier avance aussi en votre absence et pendant votre sommeil. Ce que vous avez posé dans une maison reste à vous. Une fois le hameau achevé, ses habitants lâchent chaque soir des **lanternes célestes**.

La lanterne céleste se fabrique aussi (une torche, deux fibres, un bâton : deux lanternes). Clic droit : elle monte à 46 blocs et veille dix minutes, visible de très loin, de quoi retrouver un refuge. Sous un plafond, elle s'y arrête, éclaire et tient l'encre à distance.

## Sous terre

Le **gobe-lueur** avale les torches qu'il aperçoit et son ventre s'allume. Frappez-le : il les recrache et détale. Offrez-lui trois torches (ou une lueur en bocal) : il vous suit partout et remplace le fanal, pierres de veille et marée d'encre comprises.

## Prendre la mer

- **Barque** (établi : 10 planches, 4 bâtons, 1 torche) : clic droit sur l'eau pour la poser, clic droit dessus pour embarquer. Avancer et reculer pour ramer, côtés pour virer, Ctrl pour forcer l'allure, Maj pour descendre, clic gauche pour la reprendre. Sa lampe de proue remplace le fanal.
- **Temples noyés** : une rotonde engloutie tous les 260 blocs environ en pleine mer, avec un coffre et des **évents** autour desquels on respire. L'évent se fabrique aussi : de quoi vivre sous l'eau.

## Mode photo

**P** détache l'œil du corps : le monde se fige, la caméra vole librement (jusqu'à 90 blocs), la molette règle la focale, les flèches gauche et droite l'heure du jour, **V** laisse vivre le monde, **F1** cache l'aide, un clic enregistre dans `mondes/photos`. **P** ou Échap rend la main, l'heure revient à sa place.

## Développer

### Prérequis

- **Rust** stable (édition 2021) avec Cargo. Les versions des bibliothèques sont fixées par `Cargo.lock` : compilez avec `--locked`.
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

Les outils de test n'existent que dans une compilation avec la fonctionnalité `robot` (voir ci-dessous) : le jeu livré ne les contient pas.

### Lancer les tests

Les tests sans carte graphique se lancent avec `cargo test --locked` (sauvegardes : format des régions, refus des colonnes abîmées, remplacement atomique répété, restauration de `monde.json.bak` ; écrans de chargement : progression monotone, textes, fondu).

Les autres tests sont des scénarios joués par un robot, à travers les mêmes entrées que le joueur (clavier et souris simulés). Il faut une carte graphique, ou sous Windows `FANAL_API=logiciel` pour forcer DirectX 12 avec l'adaptateur logiciel, et un dossier de mondes jetable.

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

Scénarios disponibles pour `--test` : `base`, `survie`, `betes`, `phare`, `nef`, `temps`, `carnet`, `levi`, `partie`, `grotte`, `batir`, `rayon`, `hameau`, `mer`, `photo`, `equerre`, `chant`, `gobe`, `celeste`, `anciens`, `credits`, `coop`, `chargement`, `touches`, `vitrail`, et `singe` suivi d'un nombre (`singe1`, `singe42`…) pour un singe au clavier qui joue au hasard, voyage, sauvegarde et reprend.

Autres outils de la compilation `robot` : `--fenetre` (essai automatique en vraie fenêtre), `--perf` (durées d'image et mémoire), `--capture fichier.png` (image reproductible), `--chargement fichier.png` (aperçu d'un écran de chargement : `--genre demarrage|creation|ouverture`, `--nom`, `--avancement`, `--temps`), `--sons`, `--icones`, `--carte`, `--biomes`, `--ruines`. La CI de PR (`.github/workflows/ci.yml`) vérifie le formatage, Clippy et les tests sans GPU sous Linux et Windows ; la CI de publication (`.github/workflows/paquets.yml`) n'exécute que `nef`, sur tag `v*` ou lancement manuel.

### Où sont les sauvegardes

Toutes les données du joueur vivent dans un seul dossier, décidé dans cet ordre :

1. le dossier indiqué par la variable `FANAL_MONDES`, si elle est définie ;
2. sinon, sous Windows, `mondes\` à côté de l'exécutable : `target\release\mondes\` pour une compilation locale, ou `mondes\` à côté de `Fanal.exe` si le jeu est lancé sans installation ;
3. une fois installé, `%LOCALAPPDATA%\Programs\Fanal\mondes`.

Contenu :

- un sous-dossier par monde, avec `monde.json` (état, inventaire, position), sa copie de secours `monde.json.bak` et `regions\r.X.Z.fnl` (colonnes modifiées, compressées) ;
- `reglages.json` (réglages et touches) ;
- `photos\` (images enregistrées avec **F2** ou en mode photo) ;
- `plantage.log` (dernier plantage, erreur de démarrage ou incident de sauvegarde, écrit à côté des mondes).

Si un enregistrement échoue (disque plein, dossier en lecture seule), le jeu le signale à l'écran et dans `plantage.log`. Un fichier de région abîmé est mis de côté en `.corrompu` ; un `monde.json` abîmé est restauré depuis `monde.json.bak`.

Pour repartir de zéro : fermez le jeu et supprimez ce dossier (ou videz le dossier de `FANAL_MONDES`).

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — modules, monde voxel, rendu, sauvegarde, boucle de jeu.
- [Tests et robot](docs/TESTS.md) — harnais `robot`, les 25 scénarios, outils en ligne de commande.
- [Contribuer](docs/CONTRIBUTING.md) — conventions de code, vérifications avant envoi, commits.
- [TODO](docs/TODO.md) — feuille de route et défauts connus, par priorité.
- [Glossaire](docs/GLOSSAIRE.md) — termes du jeu et du code.
- [Rapport d'analyse](RAPPORT-ANALYSE.md) — audit complet du dépôt (points forts, risques, priorités).

## Limites connues

- Les sons sont synthétisés et mesurés (niveau, justesse), mais personne ne les a encore écoutés : le volume se règle dans les Réglages.
- Les rayons suivent les axes et ne traversent pas l'eau ; un miroir montre le ciel, pas la scène.
- Les habitants rebâtissent depuis la façade et ne dorment pas ; une lanterne céleste ne compose pas la pierre de veille.
- Les boutons de la souris ne se réassignent pas. L'annulation (U) oublie les gestes à la fermeture du monde.
- Testé sur une seule machine : Windows 11, GeForce RTX 4060. Pas encore de multijoueur jouable : le menu titre a une entrée « Multijoueur » (écran d'attente, création de serveur à venir) et la partie reste solo ; scénario `coop`.

Ce que chaque version a apporté : [VERSIONS.md](VERSIONS.md).
