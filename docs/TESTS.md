# Tests et robot de FANAL

FANAL combine deux familles de tests : des **tests unitaires** rapides, sans carte graphique, et des **scénarios de bout en bout** joués par un robot à travers la vraie application et le vrai moteur de rendu. Ce document explique comment les lancer, ce que chacun couvre, et pourquoi le harnais est conçu ainsi.

![Écran de chargement capturé par l'outil robot](../captures/v1.0.7-chargement.png)

*Un écran de chargement produit par `--chargement` : aucun joueur n'a touché la souris, et pourtant le même code d'affichage que le jeu a dessiné l'image.*

## Pourquoi deux familles de tests ?

Un jeu vidéo échoue rarement sur une fonction pure. Il échoue sur une **combinaison** : une touche qui ne réagit plus dans un menu, une sauvegarde qui perd un coffre, un rayon qui ne solidifie pas la bonne pierre, un écran qui déborde. Tester chaque fonction isolément ne verrait pas ces défauts.

À l'inverse, tout tester de bout en bout coûte cher : il faut une carte graphique et un dossier de mondes jetable. D'où la séparation :

- **Tests unitaires** (`cargo test --locked`) : sans GPU, ils verrouillent les formats et les règles fragiles — lecture/écriture des régions et refus des bombes zlib, relecture des sauvegardes de référence durables (`tests/fixtures/`, lot G2), refus de données abîmées, remplacement atomique, restauration de `monde.json.bak`, progression monotone de l'écran de chargement, textes de crédits, validation réseau côté hôte (conteneurs, entrées, créatures, sources UDP), options de monde, mélodies malformées, réglages bornés et carnet sans ruines.
- **Scénarios robot** (`--features robot`) : avec un adaptateur graphique, ils démarrent une vraie `App`, créent un vrai monde, simulent des touches et des clics, appellent `App::tick` et `Renderer::draw` comme la fenêtre, puis vérifient l'état du jeu.

Cette combinaison donne un bon rapport coût/confiance : ce qui est lent à tester et facile à casser (les sauvegardes) est testé à chaque `cargo test` ; ce qui dépend du rendu et des entrées est testé par des scénarios rejouables.

## Lancer les tests

### Tests unitaires

```sh
cargo test --locked
```

Aucun matériel particulier n'est nécessaire. C'est la commande que la CI lance sous Linux et Windows.

Depuis le lot G2, cette commande relit aussi deux sauvegardes de référence durables versionnées dans `tests/fixtures/` (`sauvegarde_p31c3` et `sauvegarde_p31c4`, format 1.7.0) avec `tests/fixtures_g2.rs` : empreintes SHA-256, contenu, sauvegarde sur copie et stabilité des régions. Leur provenance, leurs limites et la procédure de régénération sont dans [G2-FIXTURES-DURABLES.md](G2-FIXTURES-DURABLES.md).

Le launcher a ses propres tests unitaires (profils et PIN, cache du manifeste et des actualités, relecture de `versions.json` et `actualites.json`, validation du bloc launcher, comparaison des versions, vérification horaire des mises à jour, mise à jour automatique : préparation avec contrôle taille et SHA-256, refus des mauvais paquets, remplacement de l'exécutable avec essais et arguments du processus aide, SHA-256, CRC-32, extraction ZIP rangée et dégonflée, refus du zip-slip, du CRC abîmé, du repère robot et des empreintes fausses, sauvegarde des mondes avant changement de version) :

```sh
cargo test --locked -p fanal-launcher
```

Ses captures d'écran se font sans fenêtre ni carte graphique :

```sh
cargo run -p fanal-launcher -- --capture launcher.png --ecran jouer
```

Écrans : `creation`, `profils`, `pin`, `jouer`, `actualites`, `maj` (bandeau de mise à jour prête, sans téléchargement réel). La capture lit le cache local du dossier du launcher ; `FANAL_LAUNCHER_DOSSIER` permet de pointer sur un dossier jetable.

### Scénarios robot

Les outils ne sont compilés qu'avec la fonctionnalité `robot` :

```sh
cargo build --release --locked --features robot
```

Sous Windows (PowerShell) :

```powershell
$env:FANAL_MONDES = "$env:TEMP\mondes-essai"
target\release\fanal.exe --test nef
```

Sous `cmd.exe` :

```bat
set FANAL_MONDES=%TEMP%\mondes-essai
target\release\fanal.exe --test nef
```

Sans `FANAL_MONDES`, le harnais **refuse de démarrer** : un test ne doit jamais écrire dans les vrais mondes du joueur. Utilisez un dossier vide ou jetable, et supprimez-le entre deux essais si vous voulez un état neuf.

Sous Windows, pour forcer l'adaptateur logiciel DirectX 12 (WARP, « Microsoft Basic Render Driver ») — utile avec un pilote graphique capricieux ou sur une machine d'intégration continue sans GPU dédié :

```powershell
$env:FANAL_API = "logiciel"
target\release\fanal.exe --test nef
```

Cette option demande quand même une session Windows avec DirectX 12 : une machine totalement dépourvue de pile graphique ne peut pas lancer les scénarios. Sous Linux, l'essai automatisé tourne avec llvmpipe (Vulkan logiciel). Les scénarios demandent un adaptateur compatible wgpu, avec assez de mémoire pour les arènes ; `FANAL_ARENE_ESSAI=1` réduit leurs réserves initiales pour éprouver leur croissance sur un petit adaptateur.

Chaque scénario affiche une ligne `[ok]` ou `[ÉCHEC]` par vérification, puis un bilan `N vérifications, M échec(s)`, et rend le code de sortie 0 si tout passe (1 sinon). Un scénario qui panique est un échec.

## Le harnais du robot (`src/tests.rs`)

`Bot` possède un `App` et un `Renderer` hors fenêtre. Il n'ouvre pas de fenêtre visible : le rendu se fait dans la cible habituelle, puis `App::tick` et `Renderer::draw` sont appelés dans le même ordre que dans `main.rs`. Les entrées sont injectées dans `Input` (touches tenues, touches pressées, clics, mouvements de souris) ou appelées directement sur les méthodes publiques de `App` quand c'est plus lisible (par exemple `lancer_creation`).

Les vérifications sont regroupées par une petite fonction `check!(bot, condition, "message")` qui affiche le résultat et incrémente les compteurs. Un scénario n'est pas un test unitaire déguisé : il décrit un **parcours réaliste**, avec des étapes nommées :

- se placer, regarder un bloc, viser une face ;
- cliquer (casser, poser, activer un levier, ouvrir un coffre) ;
- laisser tourner la simulation le temps que la lumière, l'eau, une bête ou un rayon réagisse ;
- vérifier l'état du monde, l'inventaire, les compteurs ou un événement du jeu.

Le rendu est réellement exécuté : un shader cassé, un maillage disparu ou un débordement de tampon font échouer le scénario, pas seulement une assertion de logique. Inversement, les tests ne comparent pas les pixels image par image : ce sont les **invariants de jeu** qui sont vérifiés. Des captures comme `captures/v1.0.7-*.png` sont examinées à la main pour le rendu et l'interface.

Pourquoi ne pas avoir fait un simple test d'intégration sans GPU ? Parce que le rendu fait partie du comportement : `Game::frame` lit l'état, `Renderer::draw` l'affiche, et l'annulation, le mode photo, la capture ou les vignettes traversent tous wgpu. Un faux moteur n'aurait pas attrapé les incidents d'arène ou de dimensions d'écran qui ont déjà eu lieu sur ce projet.

## Les 11 tests unitaires

Ils sont déclarés dans les modules concernés et exécutés par `cargo test --locked`.

| Test (chemin Cargo) | Ce qui est vérifié | Pourquoi c'est fragile |
|---|---|---|
| `save::tests::decode_accepte_unites_et_dense` | le décodeur accepte les sections `Uni` et `Dense` et retrouve leurs valeurs | c'est le contrat de lecture des régions ; une erreur ici abîme tous les mondes |
| `save::tests::colonne_illisible_retiree_et_disque_reecrit` | une colonne refusée est retirée de la région et le fichier est réécrit immédiatement sans elle | une colonne abîmée ne doit pas faire perdre les autres ni être réécrite en boucle |
| `save::tests::region_abimee_mise_de_cote` | un fichier de région illisible est déplacé en `.corrompu` | une donnée abîmée ne doit pas faire planter le chargement ni être écrasée en silence |
| `save::tests::ecriture_atomique_repete` | écriture `.tmp`, `sync_all`, remplacement, répétée un grand nombre de fois | la sauvegarde doit rester lisible même si elle est interrompue ou répétée |
| `save::tests::remplacement_repete_d_un_fichier_existant` | `remplacer` réessaie et se replie sur une copie quand le renommage échoue | sous Windows, un antivirus peut tenir le fichier ouvert |
| `save::tests::store_va_et_vient_repete` | `Store` garde les régions en mémoire, recharge et ne réécrit que le nécessaire, en boucle | c'est le chemin de sauvegarde réel d'une partie |
| `game::tests::liste_des_mondes_et_recuperation` | `list_worlds_dans` : monde sain, monde restauré depuis `monde.json.bak`, monde illisible ignoré, journal écrit | lister les mondes ne doit jamais supprimer ni fabriquer un monde silencieusement |
| `chargement::tests::la_barre_ne_se_remplit_pas_sans_travail_ni_avant_le_temps` | la barre n'avance pas sans travail réel et respecte la durée minimale | la progression doit refléter le chargement, pas une minuterie |
| `chargement::tests::la_barre_ne_recule_jamais_et_finit_par_le_fondu` | la barre est monotone et se termine par la phase de fondu | une barre qui recule ou saute donne une impression de bug |
| `chargement::tests::les_textes_suivent_le_but` | titres, messages et genres (`Demarrage`, `Creation`, `Ouverture`) correspondent au cas affiché | le nom du monde et les messages doivent rester cohérents avec l'écran |
| `credits::tests::les_credits_citent_les_auteurs_et_les_outils` | les crédits citent les auteurs et les outils libres | un outil ou un auteur ne doit pas disparaître d'une réécriture |

La liste exacte se vérifie avec `cargo test --locked -- --list`.

## Les 27 scénarios nommés

Pour lister les vérifications d'une famille, le nom du scénario se passe après `--test`. Le « singe » (`singe`, suivi d'un nombre) n'est pas compté dans les 27 : c'est un essai aléatoire.

| Scénario | Ce qu'il vérifie | Dernier relevé connu |
|---|---|---|
| `base` | socle : démarrage, création d'un monde, minage, pose, sac, sauvegarde et relecture | 14/14 |
| `survie` | faim, santé, dégâts, mort et réapparition, manger, souffle | — |
| `betes` | bêtes : apparition, poursuite, fuite, dégâts du joueur et des bêtes, mort | — |
| `phare` | éclats de luminite, rallumage du phare, zone protégée de 96 blocs, boussole | — |
| `nef` | Cœur d'aéronef, blocs façonnés emportés, pilotage, vue extérieure, amarrage, épave | 13/13 |
| `temps` | cycle jour/nuit, météo, pluie qui lave l'encre, orages, neige | — |
| `carnet` | étapes du carnet, carte, lieux découverts | — |
| `levi` | Léviathan, apparition après trois phares, fuite, dégâts | — |
| `partie` | boucle de jeu complète : journée, nuit, encre, sauvegarde, reprise | — |
| `grotte` | cavernes et milieux souterrains, roche ardente, accroupi, concrétions | — |
| `batir` | formes (dalle, escalier, pente, pilier), orientation, casse | — |
| `rayon` | lentilles, miroirs, portée de 24 blocs, pierre de veille, encre, eau qui coupe le rayon | — |
| `hameau` | rallumage des lampadaires, retour des habitants, troc, reconstruction, lanternes célestes | 13/13 |
| `mer` | barque, rames, souffle, temple noyé, évent, respiration | — |
| `photo` | mode photo, vol de l'œil, capture PNG, retour au corps | — |
| `equerre` | équerre du bâtisseur : reflet des poses et des casses, orientation, mode croix, aperçu, blocs consommés | — |
| `chant` | carillons, notes, rayons, timbres, boucle et synchronisation | — |
| `gobe` | gobe-lueur : torches avalées, frappé, offrande, suivi et remplacement du fanal | — |
| `celeste` | lanterne céleste : montée, plafond, durée, fabrication, refuges | — |
| `anciens` | vestiges des Veilleurs (caveaux, autels, épaves) et leurs trésors | 2/2 |
| `credits` | écran de crédits : ouverture depuis le menu et la pause, noms, outils, mention, retour | 7/7 |
| `coop` | séparation de deux joueurs (`Joueur`), accès par `joueurs[i]`, sauvegarde de l'hôte, écrans Multijoueur, Héberger et Rejoindre, retours, annulation | 20/20 |
| `contenu` | étape 3 : options de monde dans l'écran de création et leurs effets, album photo (liste, aperçu, suppression, encadrement), balises de carte, composeur de carillons, phare bâti | 19/19 |
| `multi` | réseau local à deux robots sur `127.0.0.1` : écrans Héberger et Rejoindre (dont la case PVP), saisie d'adresse, accueil TCP, autorité de l'hôte, pas fixe, entrées UDP, regard et pose de l'invité, blocs de l'hôte, objets au sol, PVP activé/désactivé, mort et renaissance de l'invité, barque et Léviathan, sauvegarde de l'hôte seul, départ de l'invité, hébergement par l'interface avec PVP désactivé | 52/52 |
| `chargement` | écran de chargement : progression, création, ouverture, sortie vers le jeu | 10/10 |
| `touches` | lecture des touches par position, réassignation, échange quand la touche est déjà prise | — |
| `vitrail` | vitraux : garance brûle, mousse fait pousser, azur porte, couleurs au sol | — |

*« — » signifie qu'aucun nombre n'est figé dans ce document : lancez le scénario pour obtenir le relevé du jour, le nombre de vérifications peut augmenter avec le code.*

Ce que ces scénarios prouvent, au-delà d'une liste de fonctions :

- **Le monde réagit vraiment** : les rayons sont testés sur la solidité réelle des blocs, pas seulement sur un compteur ; la nef est testée en vol puis amarrée ; la pluie est testée sur l'encre.
- **Les interfaces sont atteignables** : `credits`, `coop` et `multi` cliquent les boutons depuis le menu titre, vérifient les écrans, le contenu et les retours (Échap ou « Retour »). Un bouton dessiné mais non cliquable échouerait.
- **La sauvegarde de l'hôte tient** : `coop` crée deux joueurs distincts, modifie l'inventaire du second et vérifie qu'elle ne déborde pas sur le premier, puis que le joueur 0 est bien celui écrit dans `Meta`. `multi` vérifie qu'un invité ne sauvegarde jamais et que l'hôte, lui, sauvegarde et liste son monde.
- **Le réseau local fonctionne pour de vrai** : `multi` ouvre une vraie connexion TCP et des échanges UDP entre deux `App` dans le même processus (deux `Renderer`), avec un port éphémère et `127.0.0.1`.
- **Les captures restent reproductibles** : les options `--menu` et `--chargement` réutilisent le même rendu, ce qui permet de régénérer les captures de la documentation sans lancer le jeu à la main.

### Le singe

`--test singe42` (ou `singe`, `singe1`, `singe7`…) lance un singe au clavier : il appuie au hasard sur les touches de jeu, saute, marche, mine, pose, ouvre le sac, voyage, sauvegarde, quitte et reprend. Le nombre affiché après `singe` est la graine : il rend la partie reproductible. Le singe ne vérifie pas des règles précises : il cherche des **plantages** et des incohérences (un NaN dans la position, un état impossible) que les scénarios ciblés ne prévoient pas.

## Scénarios `coop` et `multi`

![Écran Multijoueur](../captures/v1.0.7-multijoueur.png)

*L'écran « Multijoueur » de la v1.0.7, avant l'ajout des écrans « Héberger » et « Rejoindre » aujourd'hui vérifiés par `coop` et `multi`.*

Le scénario `coop` (20 vérifications) a été ajouté avec la séparation de l'état joueur en v1.0.7, puis étendu à l'étape 2. Il vérifie notamment :

1. `Game` démarre avec un joueur local, `local == 0`, le joueur 0 est accessible par `joueur(0)` ;
2. `ajouter_joueur()` crée un second `Joueur` distinct (positions, inventaires, santés séparés) ;
3. modifier le sac du joueur 1 ne change pas celui du joueur 0 ;
4. `Deref` / `DerefMut` (accès solo `g.pl`, `g.inv`, `g.hp`) désignent bien le joueur local ;
5. la sauvegarde (`Game::save`) écrit le joueur 0 (l'hôte) dans `Meta`, et non le joueur 1 ;
6. depuis le menu titre, « Multijoueur » ouvre le menu, puis « Créer un serveur » ouvre « Héberger » (avec « Retour ») et « Rejoindre » ouvre « Rejoindre » ;
7. Échap et « Retour » ramènent au menu précédent ou au menu titre ;
8. aucun monde n'est créé ni modifié par ce parcours ; le jeu solo reste intact.

Le scénario `multi` (52 vérifications) teste le **réseau local réel** avec deux robots dans le même processus — plus un troisième invité en fin de parcours : l'hôte et les invités ont chacun leur `Renderer` et leur `App`, et toutes les communications passent par TCP et UDP sur `127.0.0.1` avec un port éphémère. Il vérifie :

1. les écrans « Héberger » et « Rejoindre » et la saisie de l'adresse au clavier ;
2. l'accueil d'un invité : rôle `Invite`, joueur n° 1, même graine et même nom, présence du bloc posé avant la connexion, monde non sauvegardé côté invité ;
3. les instantanés UDP : l'invité voit l'hôte et son propre avatar, avec le même temps que l'hôte ;
4. l'autorité de l'hôte : quand l'invité tient **W**, son avatar avance chez l'hôte (3,45 blocs dans le relevé), l'hôte ne bouge pas, et l'invité voit son avatar avancer ;
5. le sac de l'invité vient de l'hôte ; le regard envoyé par `Input.look` est appliqué par l'hôte et revient dans l'instantané ;
6. un clic droit de l'invité fait poser une planche par l'hôte au bon endroit (la case visée est calculée par le rayon de l'hôte), le sac de l'invité baisse de 5 à 4, et le bloc arrive chez l'invité ;
7. l'hôte pose puis casse une planche : l'invité voit les deux changements par TCP ;
8. l'invité ouvre le coffre de l'hôte, en retire une planche et modifie son sac : l'hôte reçoit le contenu et le sac ; Échap ferme le coffre des deux côtés ;
9. un fourneau de l'hôte cuit et l'invité voit son avancement ;
10. l'invité voit la moutelle (créature) de l'hôte ;
11. la néf de l'hôte arrive par `Nefs` (5 blocs) et sa position se synchronise ;
12. la lentille et le carillon de l'hôte arrivent par les instantanés : l'invité calcule son carillon (1 boucle) ;
13. la progression des hameaux arrive chez l'invité (objectifs, drapeaux, chantier, hameau) ;
14. `chercher_hotes` retrouve l'hôte par son nom ; un troisième joueur est accueilli (n° 2) ;
15. la pause de l'invité ne sauvegarde rien ; celle de l'hôte sauvegarde et liste le monde ;
16. les ajouts de l'étape 3 : un objet au sol de l'hôte arrive chez l'invité, qui le ramasse (son sac et celui de l'hôte baissent de 2) ; la case PVP de « Héberger » se décoche et se recoche ; PVP activé, l'hôte blesse l'invité (les deux voient la même santé, armure comprise) ; PVP désactivé, aucun coup ne passe ; l'hôte achève l'invité, qui voit l'écran de mort (« autre joueur ») et clique « Rallumer » : il renaît à 20 points de vie chez l'hôte ; la barque, le Léviathan et ses vies, la lanterne céleste et le cadre photo arrivent chez l'invité, puis disparaissent de son côté quand l'hôte les retire ;
17. « Quitter la partie » chez l'invité le ramène au titre sans créer de monde ; l'hôte reçoit le départ (joueur 1 absent, liste des invités vide), puis quitte et arrête le serveur ; il ne reste qu'un seul monde, celui de l'hôte ;
18. le parcours d'hébergement par l'interface : « Multijoueur » → « Créer un serveur » → case PVP décochée → « Suivant » (monde sauvegardé) → « Créer un serveur » lance le chargement, puis la partie avec un serveur qui écoute (port éphémère dans l'essai) et `meta.pvp == false`, et la sortie par la pause arrête le serveur sans ajouter de monde.

C'est le scénario qui autorise l'activation du bouton **Créer un serveur** : il doit passer avant de livrer l'étape 2. Il vérifie aussi la synchronisation complète des étapes 2 et 3 (conteneurs, créatures, néfs, carillons, chantiers, progression, découverte, objets au sol, PVP, barques, Léviathan, ciel, cadres).

## Scénario `contenu` (étape 3)

Le scénario `contenu` (19 vérifications) couvre les cinq ajouts de l'étape 3 :

1. les cases de l'écran « Nouveau monde » sont cliquables et composent un `OptionsMonde` cohérent (Paisible et Difficile s'excluent, Encre douce / Sans encre, Journées plus courtes, Mort définitive, Sans ruines) ;
2. un monde créé avec ces options les garde dans `Meta` et `World.gen` ; sans ruines, aucun phare n'est placé et `near_ph` reste vide ; sans encre, `ink()` vaut `(0, 0)` ;
3. à l'ouverture d'un monde paisible, une bête hostile enregistrée dans `Meta` est retirée ;
4. avec des journées courtes, 0,5 s réelle fait avancer le temps de 0,36 s (facteur 0,72) ; l'encre douce est plus basse et l'encre difficile plus haute que l'encre normale à la même heure de nuit ;
5. en mort définitive, le bouton de l'écran de mort ramène au menu au lieu de ranimer le joueur ;
6. l'album liste les PNG de `mondes/photos` du plus récent au plus ancien, l'onglet Album charge la photo dans l'atlas, « Supprimer » efface le fichier, « Encadrer » consomme un bloc Cadre photo, pose `CADRE` sur le mur visé et enregistre le nom de la photo dans `monde.json` ;
7. la carte pose une balise nommée, en pose une seconde avec un nom vide (« Balise 2 ») et retire la dernière ; les tuiles de la carte sont remplies ;
8. le composeur encode et décode une mélodie (`FANAL-MEL-1-…`), l'écrit dans `mondes/melodie.txt`, la recharge, la rejoue en émettant les notes attendues puis s'arrête après seize temps ; un clic change la première note et les boutons « Écouter » / « Arrêter » pilotent la lecture ; Échap ferme le carnet et arrête le son ;
9. le cadre photo et le foyer sont artisanables et au catalogue ; un foyer posé et allumé avec 4 éclats s'éveille, ajoute son phare à `meta.phares`, protège la zone (`warded`) et devient un point de voyage.

## Outils en ligne de commande (`src/tools.rs`)

Tous ces outils ne sont compilés qu'avec `--features robot`. Toute option inconnue affiche l'aide et rend le code 2.

| Option | Ce qu'elle fait |
|---|---|
| `--test nom` | lance un scénario (`nef`, `coop`…) ou le singe (`singe42`) ; code 0 si tout passe |
| `--capture fichier.png` | rend une image reproductible avec un état de jeu choisi |
| `--menu fichier.png --ecran nom` | capture un écran de menu sans jouer : `titre`, `creer`, `reglages`, `commandes`, `credits`, `multijoueur`, `heberger`, `rejoindre`, `mondes` |
| `--chargement fichier.png` | dessine un écran de chargement : `--genre demarrage`, `creation` ou `ouverture`, `--nom`, `--avancement` (fraction de 0 à 1), `--temps`, `--size LxH` |
| `--fenetre` | essai automatique en vraie fenêtre (création, rendu, fermeture) |
| `--perf` | mesure les durées d'image et la mémoire |
| `--sons`, `--icones`, `--carte`, `--biomes`, `--ruines` | aperçus et vérifications de contenus procéduraux |
| `--size LxH` | taille des images ou de la fenêtre d'essai |

Exemples :

```powershell
target\release\fanal.exe --menu captures\v1.0.7-menu.png --ecran titre --size 960x540
target\release\fanal.exe --menu captures\v1.0.7-multijoueur.png --ecran multijoueur --size 960x540
target\release\fanal.exe --chargement captures\v1.0.7-chargement.png --genre demarrage --avancement 0.62 --temps 6.3 --size 960x540
```

Les captures de la version 1.0.7 dans `captures/` ont été produites avec ces commandes. Elles servent de référence visuelle pour la documentation et pour le menu. La capture actuelle du multijoueur, `captures/v1.4.3-multijoueur.png`, est produite avec la même commande `--menu ... --ecran multijoueur --size 960x540` sur la version 1.4.3.

## Intégration continue

- **`.github/workflows/ci.yml`** (pull requests, push sur `main`, lancement manuel) : sous Ubuntu, `python3 outils/site/verifier.py`, `cargo fmt --all --check`, `cargo clippy --locked -- -D warnings` avec et sans la fonctionnalité `robot`, `cargo clippy --locked -p fanal-launcher -- -D warnings`, puis `cargo test --locked` et `cargo test --locked -p fanal-launcher` ; sous Windows, `cargo test --locked --release`, `cargo test --locked --release -p fanal-launcher`, `cargo build --release --locked` et `cargo build --release --locked -p fanal-launcher`.
- **`.github/workflows/paquets.yml`** (tags `v*` ou lancement manuel) : construit avec `robot`, exécute le scénario `nef`, vérifie que le repère du robot n'est pas dans l'exécutable sans `robot`, essaie et compile le launcher (`Fanal-Launcher-Windows.exe`), construit l'installateur Inno Setup, installe réellement le paquet et lance le jeu 45 s, puis publie la release (installateur, launcher, ZIP portable, `Fanal-site-<version>.zip` et `versions.json`), après avoir vérifié le site (`outils/site/verifier.py`) et l'avoir archivé (`outils/paquets/site_zip.py`).
- **`.github/workflows/pages.yml`** (push `main` touchant `site/**`, lancement manuel) : vérifie le site (`python3 outils/site/verifier.py`) puis déploie `site/` sur GitHub Pages. `outils/site/verifier.py` contrôle les fichiers, les ressources locales, les ancres, les sections, la FAQ (au moins six questions), les liens `releases/latest/download` du launcher, l'absence de ressource externe et la fraîcheur de la police pixel ; il ne remplace pas une relecture visuelle.

Les scénarios autres que `nef` ne tournent pas automatiquement dans la CI de publication : ils sont lancés à la main avant une version (voir la section « Vérifications » de [CONTRIBUTING.md](CONTRIBUTING.md)). C'est un choix de coût : faire tourner 27 scénarios rendrait chaque publication beaucoup plus longue ; `nef` sert de test de fumée du moteur complet et de la sauvegarde.

## Bonnes pratiques

- **Un défaut corrigé = un scénario ou une vérification ajoutée.** Le scénario doit échouer avant la correction et passer après.
- **Écrire des vérifications qui échouent vraiment** : vérifier l'état du monde (bloc, inventaire, position) et pas seulement qu'un appel n'a pas paniqué.
- **Rester parcimonieux sur les attentes en temps réel** : avancer la simulation par pas ou attendre une condition (`jusqu'à ce que…`) plutôt qu'un `sleep` fixe, pour éviter les tests instables sur une machine lente.
- **Ne jamais écrire dans le dossier de l'utilisateur** : `FANAL_MONDES` est obligatoire pour le robot ; un nouveau scénario doit partir d'un monde neuf ou d'un état explicitement construit.
- **Nommer les vérifications** : le message doit dire ce qui est attendu, pas seulement « ok ».
- **Tester sans interface quand c'est possible** : une règle de sauvegarde ou de format va dans un test unitaire, pas dans un scénario lourd.
- **Mettre à jour la documentation** : ce fichier et le tableau des scénarios si un scénario est ajouté ou renommé.

## Ce que les tests ne couvrent pas

- **Le rendu image par image** : pas de comparaison automatique de pixels ; les captures sont relues par un humain (voir `captures/` et les écrans `--menu`).
- **L'audio** : pas de vérification à l'oreille ; les sons sont mesurés, pas écoutés par le robot.
- **Une vraie carte physique variée** : les essais tournent sur une seule configuration (Windows 11, RTX 4060) et sur llvmpipe en CI. Les pilotes anciens ou les cartes très limitées en mémoire ne sont pas couverts.
- **Le réseau** : `multi` teste le réseau local entre deux robots sur la même machine (`127.0.0.1`) ; deux machines distinctes, le Wi-Fi réel et le jeu en ligne ne sont pas couverts.
- **Le launcher en conditions réelles** : l'installation est essayée avec un ZIP factice local ; le vrai téléchargement GitHub, le lancement du vrai `Fanal.exe` depuis le launcher, la fenêtre du launcher et l'ouverture sur deux PC physiques ne sont pas vérifiés par les tests automatiques. La mise à jour automatique est vérifiée par tests unitaires (dont le remplacement de l'exécutable avec essais) et par la compilation Windows en CI, mais le remplacement réel de `Fanal-Launcher-Windows.exe` sur un PC Windows n'a pas encore été exécuté.
- **Le rendu du site web** : `outils/site/verifier.py` contrôle les fichiers, les liens et les ressources ; l'aspect (animations, mise en page sur ordinateur, tablette et téléphone, mouvement réduit, absence de JavaScript) a été relu sur captures dans un navigateur, sans comparaison automatique de pixels ni essai sur tous les navigateurs.
- **Le jeu à la manette, la traduction, les très longues parties** (le singe borne son temps de jeu).

Pour ajouter un scénario ou un test, suivez [CONTRIBUTING.md](CONTRIBUTING.md).
