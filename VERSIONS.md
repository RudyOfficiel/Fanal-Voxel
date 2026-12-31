# Versions de FANAL

Départ du défi : **23 décembre 2026, 13:34:00** (heure de Paris). Échéance : 18:34:00.

Cet historique garde les **45 versions** publiées (v0.1.0 → v1.7.2) : pour chacune, ce que le joueur voyait de nouveau, l'heure du jalon et les défauts connus à ce moment-là. Les entrées ne sont pas réécrites quand une version ultérieure corrige un défaut : elles disent ce qui était vrai à leur date.

Pour découvrir le jeu actuel, voir le [README](README.md) (avec captures), [l'architecture](docs/ARCHITECTURE.md), [les tests](docs/TESTS.md) et le [rapport d'analyse](RAPPORT-ANALYSE.md). Les images de référence sont dans [`captures/`](captures/).

![Écran de chargement de la v1.0.7](captures/v1.0.7-chargement.png)

*L'écran de chargement de la v1.0.7, produit par l'outil `robot` (`--chargement`) : la scène du phare, le logo et une barre qui suit le vrai travail.*

## v0.1.0 — Terrain et déplacements

- **Heure** : 14:05 · **écoulé** : 0 h 31
- **Visible** : monde procédural infini (9 biomes, relief, océans, rivières, grottes, filons, îles suspendues), terrain lointain jusqu'à 2 km, soleil et ombres en cascade, eau avec réflexions et réfraction, feuillage touffu animé par le vent, nuages, aurores. Marche, course, saut, nage, échelles, vol en créatif. Casser et poser au bloc près, 8 formes par matériau (touche R). Lanternes et portes actionnables. Menus, création de mondes, réglages, sauvegarde.
- **Défauts connus** : pas encore de survie, de créatures, de son ni d'écran d'inventaire ; l'eau ne coule pas.

## v0.2.0 — Survivre une nuit

- **Heure** : 14:15 · **écoulé** : 0 h 41
- **Visible** : départ les mains vides ; santé (flammes), faim (épis), souffle ; sac de 36 cases, artisanat à la main et à l'établi, fourneau, coffres, catalogue créatif ; outils en bois, pierre, cuivre, fer et cristal qui s'usent ; objets qui tombent au sol ; fanal porté. La nuit, la **marée d'encre** monte et noie les basses terres : il faut gagner les hauteurs, s'abriter ou s'entourer de lumière. Une couche permet de dormir jusqu'au matin. L'eau coule et se retire. Mort, affaires au sol, renaissance.
- **Défauts connus** : aucune créature et aucun son ; ruines absentes ; aube et crépuscule un peu brumeux.

## v0.3.0 — Créatures, combat et sons

- **Heure** : 14:27 · **écoulé** : 0 h 53
- **Visible** : huit créatures sculptées en voxels fins et animées membre par membre. Paisibles : la moutelle broute, fuit en troupeau et vous suit contre des baies ; l'échassier dort sur une patte et s'enfuit en planant ; lampyres, bancs d'argentines, raies géantes dans le ciel. Hostiles : le **rôdeur d'encre** tourne à la lisière de votre lumière puis s'y jette ; le **souffleur** éteint torches, lanternes et fanal porté ; le **carapier** charge dans les grottes et se sonne contre les murs. Combat au rythme des coups, coups critiques, recul, butin. Bruitages, ambiances et musique entièrement synthétisés.
- **Défauts connus** : pas de ruines, pierres de veille encore sans décor à explorer ; herbes hautes trop pâles de près ; horizon laiteux en fin de journée.

## v0.4.0 — La lumière est une matière

- **Heure** : 14:35 · **écoulé** : 1 h 01
- **Visible** : la mécanique maîtresse. Des **phares éteints** jalonnent le monde, le premier à 74 blocs du départ. Leur escalier est rompu : les marches manquantes, en **pierre de veille**, n'existent que si vous portez une lumière. Quatre éclats de luminite rallument le foyer : ses faisceaux balaient la nuit, l'encre recule à 96 blocs, les bêtes d'encre fondent, et l'on voyage d'un phare éveillé à l'autre. Des **caveaux** fermés par une dalle d'ombre, solide dans le noir, qui cède à la lumière. Autels sur les îles suspendues. Boussole, conseils de départ, silhouettes des phares à l'horizon.
- **Défauts connus** : les vestiges n'apparaissent que dans les régions créées depuis cette version ; herbes hautes trop pâles de près ; horizon laiteux en fin de journée.

## v0.5.0 — Ce que vous bâtissez peut voler

- **Heure** : 14:41 · **écoulé** : 1 h 07
- **Visible** : la **nef**. Un Cœur d'aéronef posé sur une construction soulève tous les blocs façonnés qui la composent, jusqu'à 2 400 : planches, pierre taillée, verre, laine, tuiles, coffres et fourneaux avec leur contenu. On pilote, on lâche la barre pour marcher sur le pont en plein vol, on vire par quarts de tour, on écarte les feuillages, on heurte le relief. **C** amarre : la nef redevient des blocs ordinaires, que l'on modifie avant de repartir. Vue extérieure (**T**) et veilleur encapuchonné sculpté pour le jeu.
- **Capture en plus** : `captures/v0.5.0-nef.png`.
- **Défauts connus** : les troncs bruts et la pierre naturelle restent au sol (il faut des blocs façonnés) ; une nef ne porte pas de lumière sur le décor au-delà d'une seule source ; herbes hautes pâles de près ; horizon laiteux en fin de journée.

## v0.6.0 — Le ciel et la mer

- **Heure** : 14:51 · **écoulé** : 1 h 17
- **Visible** : une **météo** complète, déduite de la graine : averses, orages avec éclairs et tonnerre retardé par la distance, neige en altitude, sols qui se mouillent, flaques où tombent des ronds, arc-en-ciel après la pluie. La pluie lave l'encre et abaisse la marée. **Fonds marins** refaits : laminaires, reflets dansants sur le sable, rais de lumière, brume bleue. Midi moins surexposé, ciel plus franc.
- **Captures en plus** : `captures/v0.6.0-pluie.png`, `captures/v0.6.0-mer.png`, `captures/v0.6.0-arc.png`.
- **Corrigé** : chaque algue creusait un trou d'air carré dans l'océan.
- **Défauts connus** : pas d'accumulation de neige au sol ; léger grain dans les rais sous-marins.

## v0.7.0 — Le carnet et les hameaux

- **Heure** : 14:58 · **écoulé** : 1 h 24
- **Visible** : le **carnet du veilleur** (**J**) : quatorze étapes, du premier arbre aux trois phares, et une **carte** qui se dessine là où vous passez, avec phares, hameaux, caveaux, épaves et nefs. Des **hameaux** abandonnés : maisons percées, puits, lampadaires, champs de blé, coffres. Des **épaves de nef** : la première gît à 105 blocs du départ, deux éclats de luminite raniment son cœur et l'on s'envole dès le premier jour. Les feuillages donnent des **pousses** qui redeviennent des arbres.
- **Captures en plus** : `captures/v0.7.0-epave.png`, `captures/v0.7.0-hameau.png`, `captures/v0.7.0-carte.png`.
- **Corrigé** : des pans de voile détachés retenaient l'épave au sol.
- **Défauts connus** : hameaux et épaves n'apparaissent que dans les régions créées depuis cette version ; pas d'accumulation de neige au sol.

## v0.8.0 — Le Léviathan d'encre

- **Heure** : 15:06 · **écoulé** : 1 h 32
- **Visible** : trois phares rallumés éveillent le **Léviathan**, un serpent volant de soixante-dix blocs qui a avalé cinq lumières. Il tourne, crache, ajuste sa charge gueule ouverte ; une torche, une lanterne ou un dard sur sa route l'aveugle et le fait descendre à portée de lame. Chaque lumière délivrée le fait plonger puis ressurgir ailleurs. À sa mort, l'aube se lève aussitôt et il laisse un **cœur d'aube** qui protège 48 blocs pour toujours. Nouvelle arme, le **lance-lueur** : ses dards brûlent l'encre et se fichent dans les murs comme des braises, ce qui rend solides à distance les ponts de voile.
- **Captures en plus** : `captures/v0.8.0-leviathan.png`, `captures/v0.8.0-brume.png`.
- **Défauts connus** : pendant sa charge, le Léviathan peut traverser un relief ; combat mis au point avec un robot, pas encore éprouvé par un joueur ; sons mesurés, jamais écoutés.

## v0.9.0 — Le monde d'en dessous

- **Heure** : 15:22 · **écoulé** : 1 h 48
- **Visible** : les cavernes ont maintenant quatre **milieux** : jardins de lampignons géants sous des **lianes luisantes** couleur laiton, **géodes** d'améthe, coulées de **roche ardente** qui brûlent qui s'y attarde debout (accroupi, on passe), salles à **concrétions** et piliers. Une brume froide laisse deviner les volumes. Six blocs nouveaux à rapporter pour bâtir. En surface, la **neige tient au sol** et sur les branches pendant les averses froides, puis fond.
- **Captures en plus** : `captures/v0.9.0-dessous.png`, `captures/v0.9.0-jardin.png`, `captures/v0.9.0-neige.png`.
- **Corrigé** : la faim vidait la jauge en une seule journée, même sans effort ; elle laisse maintenant finir le premier jour sans manger.
- **Défauts connus** : les milieux souterrains n'apparaissent que dans les régions créées depuis cette version ; la neige au sol est un manteau visuel, elle ne se ramasse pas ; sons mesurés, jamais écoutés.

## v0.10.0 — Les mains du bâtisseur

- **Heure** : 15:28 · **écoulé** : 1 h 54
- **Visible** : on voit enfin son **bras** : poing nu qui frappe, main qui serre l'outil. Nouvel outil, la **truelle** : un clic droit prolonge toute la face visée avec le même bloc et la même forme, jusqu'à 32 d'un coup, puisés dans le sac ; un contour doré et le nombre annoncent la pose, et s'accroupir la limite à une rangée. Clic du milieu pour prendre en main le bloc visé, même en survie. Des **feuilles** tombent des arbres et se posent.
- **Captures en plus** : `captures/v0.10.0-truelle.png`, `captures/v0.10.0-bras.png`.
- **Corrigé** : les herbes hautes bouchaient la vue au départ, elles s'effacent maintenant devant l'œil ; les conseils chevauchaient la boussole ; trame visible dans les rais sous-marins. README complet avec commandes et première journée.
- **Défauts connus** : la pose à la truelle ne s'annule pas ; sons mesurés, jamais écoutés.

## v0.11.0 — La lumière canalisée

- **Heure** : 15:41 · **écoulé** : 2 h 07
- **Visible** : la **lentille** concentre la lumière reçue dans son dos et la projette en **rayon** jusqu'à 24 blocs. Le rayon est fait de vraie lumière : il compose la pierre de veille au loin, chasse l'encre, passe de lentille en lentille, envoie le soleil au fond d'une grotte, et se coupe quand un corps le traverse. La **veilleuse** s'allume seule à la tombée du jour. De quoi bâtir ponts à distance, portes de nuit et trappes. Seizième étape du carnet. Les **herbes se couchent** autour du promeneur.
- **Captures en plus** : `captures/v0.11.0-rayon.png`, `captures/v0.11.0-rayon-nuit.png`.
- **Corrigé** : la pierre de veille prenait la teinte verte du biome ; midi un peu trop clair.
- **Défauts connus** : la lentille vise le long des axes seulement ; un rayon ne traverse pas l'eau ; sons mesurés, jamais écoutés.

## v0.12.0 — Ramener la vie

- **Heure** : 15:48 · **écoulé** : 2 h 14
- **Visible** : les hameaux en ruine sont éteints. Rallumez leurs lampadaires et **trois habitants reviennent**, lampe à la main : ils flânent le jour, veillent autour du puits la nuit, vous saluent d'un mot. L'encre n'approche plus du lieu. Quatre métiers (moulin, forge, optique, cartes) proposent un **troc** renouvelé chaque aube ; le cartographe situe phares et épaves inconnus. Dix-septième étape du carnet.
- **Captures en plus** : `captures/v0.12.0-hameau.png`, `captures/v0.12.0-hameau-nuit.png`, `captures/v0.12.0-troc.png`.
- **Défauts connus** : les habitants ne réparent pas leurs maisons et ne dorment pas ; sons mesurés, jamais écoutés.

## v0.13.0 — La mer

- **Heure** : 15:56 · **écoulé** : 2 h 22
- **Visible** : une **barque** à rames avec sa lampe de proue, qui file, vire, tangue et cogne. Sous l'eau, des **récifs** de corail lumineux en trois teintes, des **temples noyés** avec trésor, des **évents** qui rendent le souffle (et permettent de bâtir au fond), des bancs de **méduses veilleuses** qui montent briller en surface la nuit. Vagues redessinées : plus de carreaux visibles. Neige au soleil moins brûlée. Dix-huitième étape du carnet.
- **Captures en plus** : `captures/v0.13.0-barque.png`, `captures/v0.13.0-meduses.png`, `captures/v0.13.0-recif.png`, `captures/v0.13.0-temple-nuit.png`.
- **Défauts connus** : dans un monde plus ancien, seules les colonnes modifiées par le joueur gardent leur ancien fond marin ; sons mesurés, jamais écoutés.

## v0.14.0 — L'œil libre

- **Heure** : 16:03 · **écoulé** : 2 h 29
- **Visible** : **mode photo** (P) : monde figé, caméra libre, focale, heure du jour, repères des tiers. L'objet tenu apparaît dans la main du personnage en vue extérieure. Page des **commandes** complète, depuis les réglages et la pause. Un nom est proposé pour chaque nouveau monde.
- **Captures en plus** : `captures/v0.14.0-personnage.png`, `captures/v0.14.0-commandes.png`.
- **Corrigé** : le texte d'aide débordait du panneau des réglages ; deux images prises dans la même seconde s'écrasaient.
- **Défauts connus** : touches non réassignables ; sons mesurés, jamais écoutés.

## v0.15.0 — Miroirs et vitraux

- **Heure** : 16:17 · **écoulé** : 2 h 43
- **Visible** : **miroirs** qui coudent les rayons (six orientations, clic droit) ; **vitraux** garance, mousse et azur. Le soleil peint leurs couleurs au sol et dans l'air. Un rayon teint change de nature : le rouge **brûle** les bêtes, le vert **fait pousser**, l'azur **porte le joueur** et tourne avec les miroirs. Fenêtres des phares en vitrail. Carnet sur deux colonnes, dix-neuf étapes.
- **Captures en plus** : `captures/v0.15.0-rayons.png`, `captures/v0.15.0-chapelle.png`.
- **Corrigé** : les blocs de la mer (coraux, évent) manquaient dans l'inventaire créatif.
- **Défauts connus** : les rayons suivent les axes ; le miroir montre le ciel, pas la scène ; dans un monde ancien, les phares déjà modifiés gardent leurs fenêtres claires.

## v0.16.0 — À votre main

- **Heure** : 16:22 · **écoulé** : 2 h 48
- **Visible** : **touches réassignables** (Réglages → Commandes ; les aides à l'écran suivent). Chaque monde garde une **vignette** de l'endroit où on l'a quitté. Réglages : balancement de la vue, taille de l'interface.
- **Captures en plus** : `captures/v0.16.0-commandes.png`, `captures/v0.16.0-mondes.png`.
- **Défauts connus** : les boutons de la souris ne se réassignent pas ; un monde jamais mis en pause n'a pas encore de vignette ; sons mesurés, jamais écoutés.

## v0.17.0 — L'équerre

- **Heure** : 16:30 · **écoulé** : 2 h 56
- **Visible** : **l'équerre du bâtisseur**, un bloc qui reflète ce qu'on bâtit autour de lui, d'un côté, de l'autre ou en croix : un quart de pavillon posé, le pavillon entier debout. Aperçu bleu des reflets, truelle comprise. Midi plus vif et plus profond. Vingtième étape au carnet.
- **Captures en plus** : `captures/v0.17.0-pavillon.png`, `captures/v0.17.0-apercu.png`.
- **Corrigé** : filets vert pâle au bas des blocs d'herbe et petits traits gris au-dessus des herbes hautes.
- **Défauts connus** : l'équerre ne reflète ni les coffres, ni les fourneaux, ni les lits ; sons mesurés, jamais écoutés.

## v0.18.0 — La lumière chante

- **Heure** : 16:47 · **écoulé** : 3 h 13
- **Visible** : **les carillons**. Une impulsion parcourt chaque rayon et fait sonner ceux qu'elle traverse : la distance fait le rythme, la couleur du vitrail le timbre, la longueur du rayon la boucle. La musique du jeu se tait pour écouter et les moutelles dansent. **U annule la dernière pose**, reflets et truelle compris, et rend les blocs. Vingt et unième étape au carnet.
- **Captures en plus** : `captures/v0.18.0-chant.png`.
- **Corrigé** : la pose à la truelle ne s'annulait pas (défaut noté en v0.10) ; explications du carnet coupées quand elles étaient longues.
- **Défauts connus** : l'annulation oublie les gestes à la fermeture du monde ; sons mesurés, jamais écoutés.

## v0.19.0 — La lanterne vivante

- **Heure** : 16:56 · **écoulé** : 3 h 22
- **Visible** : **le gobe-lueur**, un batracien des grottes qui avale les torches d'un coup de langue ; son ventre s'allume d'autant. Frappé, il les rend et détale ; nourri de trois lumières, il devient un compagnon qui remplace le fanal, retient l'encre et rend solide la pierre de veille. Vingt-deuxième étape au carnet.
- **Captures en plus** : `captures/v0.19.0-gobe-lueur.png`.
- **Corrigé** : le surcroît de couleur de midi annoncé en v0.17 n'agissait pas (seule la brume avait changé) ; il agit maintenant.
- **Défauts connus** : deux gobe-lueurs au plus éclairent le décor en même temps ; sons mesurés, jamais écoutés.

## v0.20.0 — Les hameaux se relèvent

- **Heure** : 17:08 · **écoulé** : 3 h 34
- **Visible** : une fois leurs lampadaires rallumés, **les habitants rebâtissent leur hameau pierre après pierre**, sous vos yeux ou en votre absence, jusqu'à la porte et à la lanterne de chaque maison ; le catalogue créatif est classé en rayons ; l'équerre reflète aussi coffres, fourneaux et couches.
- **Captures en plus** : `captures/v0.20.0-hameau-avant.png` et `captures/v0.20.0-hameau-apres.png`, même point de vue.
- **Corrigé** : les coraux figuraient deux fois au catalogue ; les conseils d'artisanat trop longs étaient coupés, ils passent sur deux lignes.
- **Défauts connus** : les habitants travaillent depuis la façade, sans échelle ni échafaudage ; ils ne dorment pas ; sons mesurés, jamais écoutés.

## v0.21.0 — Les lanternes célestes

- **Heure** : 17:16 · **écoulé** : 3 h 42
- **Visible** : **des lanternes de papier qui montent dans la nuit.** Les habitants d'un hameau rebâti en lâchent chaque soir ; le joueur peut en fabriquer pour baliser un refuge, visible à des centaines de blocs, ou pour éclairer une salle : sous un plafond, elles s'arrêtent et repoussent l'encre.
- **Captures en plus** : `captures/v0.21.0-lanternes.png` (mise en scène : hameau achevé et 60 lanternes lâchées par l'outil de capture).
- **Défauts connus** : une lanterne céleste ne compose pas la pierre de veille ; sa dérive ne contourne pas les îles du ciel ; sons mesurés, jamais écoutés.

## v1.0.0 — Version finale

- **Heure** : 17:42 · **écoulé** : 4 h 08
- **Visible** : même contenu que la v0.21.0, vérifié de bout en bout ; les bâtisseurs des hameaux travaillent plus régulièrement ; limites connues réunies dans le README.
- **Corrigé** : un bâtisseur coincé derrière une maison ralentissait le chantier de moitié ; ils convergent maintenant à deux, par deux côtés (8 à 10 pierres en 90 s sur six tirages, contre 3 à 7).
- **Défauts connus** : voir « Limites connues » dans le README ; sons mesurés, jamais écoutés.

## v1.0.1 — La nef retrouvée, et des installateurs

- **Date** : 24 décembre 2026 (hors défi)
- **Visible** : la nef en vol se voit de nouveau. Installateur Windows.
- **Corrigé** : la réserve de modèles de la carte graphique avait une taille fixe ; objets et créatures ajoutés depuis la v0.5.0 l'avaient remplie, et la coque de la nef, arrivée la dernière, était ignorée sans un mot. Elle s'agrandit maintenant au besoin. L'exécutable n'exige plus la bibliothèque Visual C++. Toute sortie enregistre le monde.

## v1.0.2 — Une mémoire qui ne déborde plus

- **Date** : 25 décembre 2026 (hors défi)
- **Visible** : rien de nouveau. Première version avec des installateurs à télécharger : ceux de la v1.0.1 n'ont jamais été publiés.
- **Corrigé** : sur une carte graphique très lente ou absente, les images s'empilaient en mémoire jusqu'à l'épuiser. Le jeu garde maintenant deux images d'avance au plus.

## v1.0.3 — Le jeu, rien que le jeu

- **Date** : 25 décembre 2026 (hors défi)
- **Visible** : rien de nouveau. Les outils de test ne font plus partie du jeu distribué.

## v1.0.4 — Des sauvegardes qui se voient

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** : rien de nouveau dans le jeu. Le dépôt reçoit la licence MIT et sa documentation (architecture, tests, contribution, glossaire, feuille de route).
- **Corrigé** : un enregistrement impossible (dossier en lecture seule, disque plein) prévient maintenant le joueur à l'écran et s'inscrit dans `plantage.log`, au lieu de passer inaperçu. Un fichier de région illisible ou tronqué est mis de côté (`r.X.Z.corrompu`) et signalé, au lieu d'effacer les constructions en silence. Un `monde.json` abîmé est restauré depuis la copie de secours `monde.json.bak`, tenue à jour à chaque sauvegarde ; sans copie de secours, le monde est signalé dans le journal au lieu de disparaître sans un mot. Le scénario `hameau` repose le joueur au sol avant de quitter : `anciens` le relit sans écart (place à 0.00 au lieu de 11.00).

## v1.0.5 — Les écrans de chargement

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** : au lancement du jeu, un écran de chargement précède la scène du menu : nuit étoilée, phare et faisceau, logo FANAL, barre de laiton qui avance au rythme du vrai travail (sons préparés dans un fil, décor du menu chargé), puis fondu enchaîné vers le menu. Le même écran s'affiche à la création d'un monde (avec son nom) et à l'ouverture d'un monde existant, par « Jouer » ou « Reprendre ». La barre ne recule jamais, respecte une durée minimale et marque une courte pause avant le fondu.
- **Aussi** : la banque de sons est préparée dans un fil pendant l'écran de chargement, sans bloquer le démarrage.

## v1.0.6 — Les crédits et une boussole refaite

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** : un **écran de crédits** s'ouvre depuis le menu titre (bouton « Crédits ») et depuis la pause. Il présente la conception et le code (RudyOfficiel, Rudy Gimenez), les remerciements (nait-mp4, FreeBuff, Claude), la musique et les bruits synthétisés, les textures, la police et les créatures produites par le code du jeu, les outils libres (Rust, wgpu, winit, cpal, serde, flate2, png) et la mention du jeu original. « Retour » ou Échap revient à l'écran d'origine ; ouvert depuis la pause, le monde reste figé.
- **Boussole** : la barre discrète du haut du HUD devient un ruban d'encre et de laiton lisible : fond et liserés de laiton fondus aux extrémités, pointe centrale, graduations tous les 5°, points cardinaux dont le nord doré. Les phares proches ont leur icône de tour (dorée une fois allumée, bleu pâle sinon), le point de départ une petite maison turquoise. Le prochain phare éteint affiche son nom et sa distance sous le ruban ; quand il approche du bord ou en sort, une flèche indique le côté où tourner. Le bandeau du Léviathan descend pour ne pas la chevaucher.
- **Aussi** : textes des crédits dans `src/credits.rs`, scénario robot `credits` (ouverture depuis le titre et la pause, Échap, bouton Retour, reprise de la partie), test unitaire des noms cités, capture `--menu --ecran credits`, documentation mise à jour (README, TESTS, ARCHITECTURE, CONTRIBUTING, TODO, RAPPORT).

## v1.0.7 — L'état des joueurs séparé et le menu Multijoueur

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** : le menu titre gagne un bouton **Multijoueur** sous « Nouveau monde ». Il ouvre un écran d'attente : « Créer un serveur » (désactivé pour l'instant), « Bientôt disponible. » et « Retour ». Le monde solo reste solo : cet écran ne crée ni ne modifie aucun monde. La création de serveur viendra dans une prochaine version.
- **Aussi** : tout l'état d'un joueur (avatar, sac, main, équipement, santé, faim, souffle, statuts, minage en cours, truelle, optique, chant, plan du hameau et gestes annulables) vit maintenant dans `Joueur` (`src/joueur.rs`). `Game` tient `joueurs: Vec<Joueur>` et `local` ; le premier joueur est l'hôte et la sauvegarde solo écrit le joueur 0. Le code solo garde `g.pl`, `g.inv`, `g.hp`… par `Deref` vers le joueur actif. Scénario robot `coop` étendu (menu Multijoueur, deux joueurs sur la même machine, outils séparés, sauvegarde de l'hôte), capture `--menu --ecran multijoueur`, documentation mise à jour (README, TESTS, ARCHITECTURE, TODO, RAPPORT).
- **Défauts connus** : le bouton « Créer un serveur » est désactivé ; aucun réseau ni écran « Héberger » / « Rejoindre » pour l'instant.

## v1.0.8 — Le multijoueur en réseau local

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** : « Créer un serveur » est actif : l'écran **Héberger** choisit un nouveau monde ou un monde sauvegardé, puis écoute sur le port 7777 en TCP et en UDP. L'écran **Rejoindre** accepte l'adresse de l'hôte (port 7777 par défaut). L'hôte fait autorité : il avance tous les joueurs à pas fixe, reçoit les entrées des invités et envoie les états et les blocs. Les invités voient les avatars, leur sac, l'heure et les modifications de blocs ; seul l'hôte sauvegarde. Le mode solo reste inchangé.
- **Aussi** : module `src/reseau.rs` avec `std::net` et `serde_json`, sans nouvelle dépendance ; écrans `Heberger` / `Rejoindre`, rendu des avatars distants, scénario robot `multi` à deux robots (33 vérifications, TCP + UDP sur 127.0.0.1) et scénario `coop` étendu (20 vérifications), captures `--menu --ecran heberger|rejoindre`, documentation mise à jour.
- **Défauts connus** : réseau local seulement (pas de jeu en ligne ni de détection automatique des hôtes) ; créatures, conteneurs, néfs, carillons et chantiers ne sont pas encore synchronisés.

## v1.1.0 — Le contenu du joueur (étape 3)

- **Date** : 26 décembre 2026 (hors défi)
- **Visible** :
  - **Options de monde** à la création : Paisible (sans bêtes hostiles), Difficile (faim plus rapide, encre plus haute, plus de bêtes), Marée d'encre douce ou Sans marée d'encre, Journées plus courtes (temps × 0,72), Mort définitive (retour au menu au lieu de ranimer), Sans ruines ni phares. Paisible et Difficile s'excluent ; tout est désactivé par défaut et enregistré dans le monde.
  - **Album photo** dans le carnet (**J**, onglets Étapes, Carte, Album, Chant) : liste des photos de `mondes/photos`, aperçu 224×126, navigation, suppression, et **Encadrer** qui pose un bloc **Cadre photo** (établi : 2 planches, 1 verre) sur le mur ou le sol visé ; le nom de la photo est conservé avec le cadre dans le monde.
  - **Balises** sur la carte : touche **B**, nom au clavier, **Poser** (ou Entrée) à la position du joueur, **Suppr.** pour retirer la dernière (64 au plus).
  - **Composeur de carillons** : onglet Chant, grille de seize temps (0,32 s), un clic passe à la note suivante, un clic droit au silence, quatre timbres (Clair, Garance, Mousse, Azur), **Écouter**, **Effacer**, **Partager** et **Charger** via `mondes/melodie.txt` et le code `FANAL-MEL-1-<timbre>-<16 notes>`.
  - **Phare constructible** : le **foyer** s'artisanant à l'établi (8 briques de roche, 2 éclats de luminite, 1 lentille) et se trouve au catalogue créatif ; un clic droit avec 4 éclats l'éveille, repousse l'encre à 96 blocs et l'ajoute aux points de voyage.
- **Aussi** : module `src/album.rs`, bloc et texture `CADRE`, recettes `CADRE` et `FOYER`, champs `Meta` (`balises`, `cadres`, `melodie`, `timbre_melodie`, `paisible`, `difficile`, `encre`, `jour_court`, `mort_definitive`, `sans_ruines`), `OptionsMonde` et `Game::create_opts`, scénario robot `contenu` (19 vérifications), documentation mise à jour.
- **Défauts connus** : les options sont fixées à la création ; le bloc Cadre photo affiche pour l'instant la même marine de nuit et garde seulement le nom de la photo dans le monde (projeter l'image choisie reste à faire) ; la mélodie est une grille personnelle distincte des carillons posés dans le monde ; toujours pas d'essai sur deux PC physiques ni sur une carte modeste.

## v1.2.0 — Le launcher et les paquets portables

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : le jeu lui-même ne change pas. La release ajoute un compagnon séparé, **FANAL Launcher** (`Fanal-Launcher-Windows.exe`), dans le même thème que le jeu : nuit d'encre, laiton, phare et police pixel. Il crée des profils locaux sur le PC (nom, couleur, code PIN facultatif de 4 à 8 chiffres, stocké salé et haché), verrouille un profil, sépare les mondes de chaque profil et les transmet au jeu avec `FANAL_MONDES`.
  - **Actualités** : l'onglet lit `actualites.json` et garde une copie locale pour lire hors ligne ; **Actualiser** ou **F5** relit le dépôt.
  - **Jouer** : la liste des versions vient de `versions.json` (titre, date, notes, taille, SHA-256) et reconnaît les versions déjà installées. **Installer** télécharge le ZIP portable, contrôle sa taille et son SHA-256, vérifie le CRC-32 et l'extrait dans `versions\<version>\Fanal.exe`. **Jouer** lance la version choisie.
  - **Sauvegarde automatique** : avant qu'un profil change de version, ses mondes sont copiés dans `sauvegardes\<id>\<horodatage>-v<ancienne>-vers-v<nouvelle>\`.
- **Aussi** : chaque release publie maintenant `Fanal-Windows.exe` (installateur), `Fanal-Launcher-Windows.exe` (launcher), `Fanal-<version>-windows-x64.zip` (ZIP portable : `Fanal.exe` et `icone.ico`) et `versions.json` (manifeste mis à jour et poussé sur `main` par la CI). Le launcher est une caisse Rust séparée (`launcher/`) sans nouvelle dépendance ; SHA-256, CRC-32 et lecture ZIP sont écrits en Rust pur. Tests unitaires du launcher (profils, cache, manifeste, ZIP, empreinte, sauvegarde), captures hors écran `--capture`, documentation mise à jour.
- **Défauts connus** : le launcher vise Windows 10/11 64 bits et n'a pas encore été essayé dans une vraie fenêtre sur deux PC physiques ni avec un vrai téléchargement GitHub ; le PIN local protège l'accès au profil sur le PC, ce n'est pas un mot de passe fort ; les options de monde et la limite du Cadre photo restent celles de la v1.1.0.

## v1.3.0 — Le site du jeu et la release complète

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : le jeu lui-même ne change pas. La release rassemble le jeu, le launcher et le site : `Fanal-Windows.exe` (installateur), `Fanal-Launcher-Windows.exe`, le ZIP portable `Fanal-<version>-windows-x64.zip`, `versions.json` et `Fanal-site-<version>.zip` (copie du site statique). Le site est en ligne à <https://rudofficiel.github.io/Fanal-Voxel/> : accueil animé (lanternes célestes, parallaxe, marée d'encre), présentation du jeu et de la lumière (une scène que la lanterne du pointeur éclaire), le monde en cinq tableaux, une galerie de neuf captures du README avec visionneuse, et une carte « Installer le launcher ».
  - **Launcher toujours à jour** : les boutons « Installer le launcher » pointent sur `releases/latest/download/Fanal-Launcher-Windows.exe` (dernière release publiée). La page interroge aussi l'API GitHub pour afficher le numéro de version et la date de publication, et pointe directement sur les fichiers de cette release.
  - **Thème et police** : nuit d'encre, laiton, crème, panneaux à coins dorés ; la police pixel du site est générée depuis `src/font.rs` (`outils/site/police.py`), les captures sont converties en WebP (`outils/site/images.py`).
  - **Mouvement réduit et sans JavaScript** : les animations s'arrêtent si le système le demande ; le contenu reste lisible sans JavaScript.
- **Aussi** : site statique dans `site/` du même dépôt, servi par GitHub Pages (`.github/workflows/pages.yml`) ; `outils/site/verifier.py` contrôle fichiers, liens, ressources et fraîcheur de la police, et tourne en CI ; `outils/paquets/site_zip.py` fabrique `Fanal-site-<version>.zip` ; README, architecture, tests et guide de contribution mis à jour.
- **Défauts connus** : le site a été vérifié dans un navigateur automatisé (Chromium) sur ordinateur, tablette et téléphone, mais pas sur téléphone réel ni sur Firefox ou Safari ; le launcher n'a toujours pas été essayé dans une vraie fenêtre sur deux PC physiques ni avec un vrai téléchargement GitHub ; le launcher n'est pas signé (avertissement SmartScreen possible au premier lancement).

## v1.4.0 — Vérifications horaires et finitions

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : le launcher vérifie tout seul, toutes les heures, si une nouvelle release est sortie, et le dit clairement. Dans l'onglet Jouer, l'en-tête affiche « Jeu à jour · v1.4.0 » ou « Jeu : v1.4.0 disponible ». Dans la barre du haut, la version du launcher s'affiche (`LAUNCHER 0.2.0`) et ajoute `· MAJ <version>` quand `versions.json` annonce un launcher plus récent. La vérification de départ, le bouton Actualiser et F5 font la même comparaison ; une vérification horaire silencieuse n'écrase pas le message en cours, sauf s'il y a du nouveau.
- **Launcher 0.2.0** : `versions.json` porte désormais un bloc `launcher` (version, taille et SHA-256 de `Fanal-Launcher-Windows.exe`), rempli par la CI à chaque release. Le launcher compare sa propre version à celle de ce bloc ; il signale une mise à jour mais ne se remplace pas tout seul et ne télécharge rien sans clic.
- **Jeu et robustesse** : validation côté hôte des coffres, fourneaux et créatures des invités, contrôle de l'adresse source UDP, sauvegarde zlib bornée, réglages bornés, option « Journées plus courtes » (× 1,4), mélodies malformées sans panique, carnet sans étapes impossibles dans un monde sans ruines.
- **Launcher** : PIN itéré en 10 000 tours SHA-256 et redemandé au démarrage, téléchargements limités à HTTPS avec taille et durée bornées, listes défilantes (molette et boutons Haut/Bas), `profils.json` assaini, mise en page corrigée en 1080p et 1440×900.
- **Site** : CSP, focus du menu mobile au clavier, boutons de la visionneuse sur petits écrans, alt et légende du Multijoueur, adresses de release vérifiées ; le site a été contrôlé dans Chromium.
- **Aussi** : scénario robot `contenu` ajouté à la CI, actions GitHub épinglées par SHA, rapport d'analyse marqué historique, TODO et TESTS mis à jour.
- **Défauts connus** : le launcher signale une nouvelle version mais ne se remplace pas tout seul ; il n'est pas signé (avertissement SmartScreen possible) et n'a toujours pas été essayé dans une vraie fenêtre sur deux PC physiques avec un vrai téléchargement GitHub ; le site n'a pas été testé sur Firefox ni Safari.

## v1.4.1 — Launcher compact et sans terminal

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : le launcher s'ouvre dans une fenêtre plus petite, **800×450** au lieu de 1280×720 (redimensionnable, 640×360 au minimum), et aucun terminal ne s'ouvre au lancement ni pendant les actualisations et les téléchargements. Les commandes réseau (`curl`, PowerShell) et le jeu sont lancés sans fenêtre de console.
- **Launcher 0.2.1** : option Windows `CREATE_NO_WINDOW` pour `curl`, PowerShell et le lancement de `Fanal.exe` ; taille de départ 800×450 et taille minimale 640×360 ; test d'échelle étendu à ces deux tailles.
- **Aussi** : le jeu lui-même et le site ne changent pas. Le launcher 0.2.0 lit le bloc `launcher` de `versions.json` : dès que la CI a publié la release, il affiche `LAUNCHER 0.2.0 · MAJ 0.2.1` et « Mise à jour disponible : launcher v0.2.1. » ; il faut télécharger `Fanal-Launcher-Windows.exe` (ou utiliser le bouton du site) pour l'installer.
- **Défauts connus** : le launcher n'a toujours pas été essayé dans une vraie fenêtre sur un PC Windows ; le masquage de la console et la nouvelle taille restent à confirmer sur un vrai PC. Il n'est pas signé (avertissement SmartScreen possible) et ne se remplace pas tout seul.

## v1.4.2 — Icônes dans la barre des tâches

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : le jeu et le launcher affichent désormais l'icône FANAL (le fanal sur fond transparent) dans la barre des tâches Windows, à côté de leur bouton, ainsi que dans la barre de titre. Avant, la barre des tâches montrait une icône vide ou générique : sous Windows, `with_window_icon` de winit ne règle que la petite icône de la barre de titre, et la barre des tâches lit une icône séparée (`ICON_BIG`).
- **Jeu 1.4.2** : la même icône FANAL que le jeu (dessin 16×16) est donnée aussi à la barre des tâches sous Windows (`with_taskbar_icon`), en plus de la barre de titre.
- **Launcher 0.2.2** : icône FANAL lue depuis `outils/paquets/icone.png` (réduite en 64×64), donnée à la fenêtre pour la barre de titre et la barre des tâches ; test unitaire du décodage de l'icône.
- **Aussi** : le jeu, le launcher et le site ne changent pas par ailleurs. Le launcher 0.2.1 lit le bloc `launcher` de `versions.json` : dès que la CI a publié la release, il affiche `MAJ 0.2.2` et « Mise à jour disponible : launcher v0.2.2. » ; il faut télécharger `Fanal-Launcher-Windows.exe` (ou utiliser le bouton du site) pour l'installer, puis laisser le launcher installer la version 1.4.2 du jeu.
- **Défauts connus** : l'affichage réel des icônes dans la barre des tâches n'a pas encore été vu sur un PC Windows (la compilation Windows est vérifiée en CI) ; le launcher n'est pas signé (avertissement SmartScreen possible) et ne se remplace pas tout seul.

## v1.4.3 — Icône intégrée aux exécutables

- **Date** : 27 décembre 2026 (hors défi)
- **Visible** : l'icône FANAL est désormais intégrée directement dans `Fanal.exe` et `Fanal-Launcher-Windows.exe` (ressource Windows `RT_GROUP_ICON`, six tailles de 16 à 256 pixels). L'Explorateur, les raccourcis et la barre des tâches affichent donc la même icône, sans dépendre de `icone.ico` à côté du programme.
- **Jeu 1.4.3 et launcher 0.2.3** : un script de compilation (`build.rs` à la racine et dans `launcher/`, avec le générateur partagé `outils/paquets/icone_ressource.rs`) transforme `outils/paquets/icone.ico` en fichier de ressources `.res` et le lie aux exécutables MSVC, sans nouvelle dépendance ni `rc.exe`. Le comportement du jeu et du launcher ne change pas par ailleurs ; la barre des tâches et la barre de titre gardent les icônes ajoutées en v1.4.2.
- **Aussi** : le jeu, le launcher et le site ne changent pas par ailleurs. Le launcher 0.2.2 lit le bloc `launcher` de `versions.json` : dès que la CI a publié la release, il affiche `MAJ 0.2.3` et « Mise à jour disponible : launcher v0.2.3. » ; il faut télécharger `Fanal-Launcher-Windows.exe` (ou utiliser le bouton du site) pour l'installer, puis laisser le launcher installer la version 1.4.3 du jeu.
- **Défauts connus** : l'affichage réel des icônes dans l'Explorateur, les raccourcis et la barre des tâches n'a pas encore été vu sur un PC Windows (la liaison et les ressources sont vérifiées en CI) ; le launcher n'est pas signé (avertissement SmartScreen possible) et ne se remplace pas tout seul.

## v1.4.4 — FAQ, launcher auto-mis à jour et nouvelle interface

- **Date** : 27 décembre 2026 (hors défi)
- **Site** : nouvelle section **FAQ** de neuf questions (compte, configuration, avertissement SmartScreen, mise à jour du launcher, multijoueur local, mondes et sauvegardes, désinstallation, jeu hors ligne, signalement de bug), lien FAQ dans le menu et le pied de page, aide SmartScreen détaillée, carte « Mise à jour automatique » dans la section launcher et capture **Multijoueur** actuelle (v1.4.3) à la place de l'ancienne capture v1.0.7. `outils/site/verifier.py` contrôle la FAQ (au moins six questions).
- **Launcher 0.3.0 — mise à jour automatique** : quand `versions.json` annonce une version plus récente du launcher, il télécharge `Fanal-Launcher-Windows.exe` en arrière-plan dans `maj\`, vérifie sa taille et son SHA-256, puis un bandeau propose **Redémarrer et installer**. Un processus aide caché (`--maj-installer <pid> <exe>`) attend la fin du launcher, remplace l'ancien exécutable par le nouveau et relance le launcher ; si la copie échoue, il rouvre le nouvel exécutable depuis `maj\`. Les versions 0.2.x ne se mettent pas à jour seules : il faut installer une dernière fois la 0.3.0 depuis le site ou la release.
- **Launcher 0.3.0 — nouvelle interface** : rail de navigation à gauche (marque, onglets Jouer / Actualités / Profils, profil actif), contenu à plat sur fond nuit avec un seul faisceau de phare discret, titres sur une ou deux lignes, boutons principaux en laiton, fenêtres de création de profil et de code PIN repensées. Les fonctions et les tailles (800×450 au démarrage, 640×360 au minimum) ne changent pas.
- **Jeu** : inchangé ; la version 1.4.4 ne modifie que le launcher et le site. Les profils, les mondes et les versions déjà installées sont conservés.
- **Vérifications** : 23 tests du launcher (dont préparation SHA-256, refus des mauvais paquets, remplacement avec essais, état de mise à jour), Clippy, vérification du site, captures hors écran 800×450, 640×360 et 1280×720. Le remplacement de l'exécutable en conditions réelles sous Windows n'a pas pu être exécuté ici ; la compilation et les tests Windows tournent en CI.
- **Défauts connus** : la mise à jour automatique du launcher n'a pas encore été essayée sur un vrai PC Windows avec un vrai téléchargement GitHub (à confirmer avec une version ultérieure) ; le launcher n'est pas signé (avertissement SmartScreen possible).

## v1.4.5 — Multijoueur en ligne, PVP et synchronisation complète

- **Date** : 27 décembre 2026 (hors défi)
- **Jeu 1.4.5 — jouer par Internet** : l'écran **Héberger** ouvre le port 7777 (TCP et UDP) sur la box par UPnP quand elle l'accepte et affiche l'adresse publique à donner à l'invité (par exemple `82.64.1.20:7777`) ; sans UPnP, il affiche l'adresse publique et le port à rediriger. L'invité saisit cette adresse dans **Rejoindre**. L'hôte apprend l'adresse UDP réelle de l'invité derrière sa box ; si l'UDP de l'invité ne passe pas, ses entrées et les instantanés d'état prennent le relais par TCP sur la connexion déjà ouverte. L'état du serveur (adresse publique, port ouvert ou non) est rappelé en pause.
- **PVP réglable à la création** : une case **PVP** dans « Héberger » (cochée par défaut) l'active ou le désactive pour le serveur. Activé, un joueur blesse et tue les autres (armure et répit de 0,45 s comme en solo), lâche son sac et l'invité mort voit **Rallumer** puis renaît chez l'hôte ; désactivé, aucun coup ne passe entre joueurs.
- **Synchronisation complète** : en plus des avatars, sacs, blocs, créatures, conteneurs, néfs, carillons et chantiers, l'état du monde porte maintenant les objets au sol et leur ramassage par les invités, les barques et leur rame, le Léviathan et ses lumières, les dards, les lanternes célestes, les cadres photo, les équerres, les braises, les lieux découverts, les sons et la mort de chaque joueur. Les entrées des invités sont fusionnées pour ne perdre ni clic ni renaissance.
- **Barre des tâches Windows** : le jeu et le launcher posent l'icône FANAL sur la classe de fenêtre avant de l'afficher, pour que Windows 11 n'affiche pas une icône générique.
- **Launcher 0.3.1** : même correction d'icône ; le launcher se met à jour tout seul depuis la 0.3.0.
- **Limites et défauts connus** : le jeu en ligne dépend d'UPnP ou d'une redirection manuelle du port 7777 TCP+UDP, plus le pare-feu Windows ; pas de serveur relais public et le CGNAT n'est pas résolu (passer par Tailscale ou ZeroTier) ; les particules ne sont pas synchronisées, les créatures hostiles et le Léviathan ciblent l'hôte, le monde est chargé autour de l'hôte seulement et il n'y a pas de chat. UPnP, la traversée NAT et le jeu en ligne n'ont pas encore été essayés sur un vrai PC Windows ni sur une vraie box : à confirmer.
- **Vérifications** : formatage, Clippy (jeu, robot, launcher), 36 tests du jeu et 23 tests du launcher, vérification du site et scénario robot `multi` (52 vérifications) : OK.

## v1.4.6 — Correctif du multijoueur en ligne

- **Date** : 27 décembre 2026 (hors défi)
- **Jeu 1.4.6 — une entrée d'invité n'est appliquée qu'une fois** : chaque entrée porte un seul numéro de séquence, utilisé à la fois par l'UDP et par le repli TCP quand les instantanés UDP de l'hôte tardent. L'hôte n'applique qu'une fois une entrée reçue en double (même numéro) et ignore les entrées plus anciennes arrivées en retard. Le regard ne tourne plus deux fois et un clic droit ne pose plus deux blocs pendant un repli.
- **Repli TCP fluide** : le fil de l'invité lit et écrit sans bloquer et traite toutes les commandes en attente à chaque tour, au lieu d'une seule toutes les 20 ms. L'hôte envoie ses instantanés par TCP aussi quand l'état dépasse la taille d'un datagramme UDP ou tant que l'adresse UDP de l'invité n'est pas connue, puis reprend l'UDP dès qu'un paquet UDP valide arrive.
- **Launcher** : inchangé (0.3.1).
- **Limites et défauts connus** : mêmes limites que la 1.4.5 (UPnP ou redirection manuelle du port 7777 TCP+UDP, pare-feu Windows, pas de serveur relais public, CGNAT via Tailscale ou ZeroTier, particules non synchronisées, créatures hostiles et Léviathan ciblés sur l'hôte, monde chargé autour de l'hôte, pas de chat). UPnP, la traversée NAT et le jeu en ligne restent à essayer sur un vrai PC Windows et une vraie box.
- **Vérifications** : formatage, Clippy (jeu, robot, launcher), 37 tests du jeu et 23 tests du launcher, vérification du site et scénario robot `multi` (52 vérifications) en release : OK.

## v1.5.0 — Carte, réglages graphiques et FPS maîtrisés

- **Date** : 27 décembre 2026 (hors défi)
- **Jeu 1.5.0 — HUD allégé** : le cadran et la jauge d'encre à droite de l'écran en jeu sont retirés. La boussole est réduite (176 pixels de large au lieu de 252) : graduations, points cardinaux, phares, point de retour, flèche de phare éteint et bandeau du Léviathan sont replacés dans la bande plus courte.
- **Carte** : une minimap de 64 pixels s'affiche en haut à droite (256 blocs de côté), avec relief ombré, eau, phares, départ et autres joueurs ; **M** ouvre la grande carte au centre (512 blocs) et **M** la referme. Les repères (départ, phares, autres joueurs) et la flèche du joueur y figurent.
- **Heure sous la carte** : « Jour N · hh:mm » s'affiche sous la minimap et sous la grande carte (avec le rappel « M : réduire la carte »).
- **F3 amélioré** : la première ligne affiche les FPS (« 60 FPS · 16,7 ms · carte ») à la place des i/s, avec une ligne de compteurs (instances, créatures, particules, fluide). Le F3 masque les petits objectifs (étape en haut à gauche, bandeau « Étape franchie ») et glisse depuis le bord gauche en fondu sur environ 0,2 s à l'ouverture comme à la fermeture ; les messages passent sous le panneau.
- **Streaming optimisé** : le système de chunks existait déjà (colonnes de 32 blocs, ouvriers de génération, d'éclairage et de maillage, tuiles lointaines) ; il reçoit une **distance de simulation** propre en chunks (les créatures hors simulation restent figées, disparaissent au-delà, les apparitions et les récoltes aléatoires s'y limitent), un rayon de génération réduit (le disque d'affichage élargi de 2 colonnes, sans les coins inutiles : 185 colonnes au lieu de 197 pour 5 chunks, un test vérifie que chaque colonne garde ses voisines d'éclairage et de maillage) et un terrain lointain adaptatif (5 à 9 tuiles selon la distance d'affichage).
- **Page Graphismes** (façon Sodium) : distance d'affichage (5 à 18 chunks), distance de simulation (2 à 12 chunks, au plus l'affichage), luminosité (50 à 150 %), synchro verticale, FPS max (curseur de 30 à 240 par pas de 10, illimité tout à droite), transparences améliorées (translucides triés du loin au proche et vitraux dans les ombres, désactivables), particules (Minimal, Réduits, Toutes), distance des entités (50 à 100 % : récoltes, créatures, joueurs, barques, nefs), réduction des FPS si inactif (20 FPS après 4 s sans entrée en jeu) et ombres. Les réglages généraux gardent le champ de vision, la souris, la finesse, le volume, la musique, le balancement, le plein écran, la taille de l'interface et les commandes.
- **Astuces** : les écrans de chargement d'une partie et de création affichent une astuce toutes les 5 secondes, en fondu ; le démarrage du jeu n'en montre pas.
- **Launcher** : inchangé (0.3.1).
- **Limites connues** : mêmes limites multijoueur que la 1.4.5/1.4.6 ; la limite de FPS et la réduction au repos ne s'appliquent qu'à la fenêtre réelle, pas aux outils de capture. Les nouveaux réglages graphiques n'ont pas été essayés sur un vrai GPU Windows (captures et essais locaux sous Vulkan logiciel llvmpipe).
- **Vérifications** : formatage, Clippy (jeu, robot, launcher), 42 tests du jeu et 23 tests du launcher, vérification du site, scénarios robot de fumée (base, contenu, coop, multi) ; captures hors écran des écrans Réglages, Graphismes et chargement (création avec astuce, démarrage sans astuce).

## v1.6.0 — Boussole redessinée et carte en grand

- **Date** : 28 décembre 2026 (hors défi)
- **Jeu 1.6.0 — boussole redessinée** : le ruban passe de 176 à 124 pixels de large et change de style : bande de verre fumé à pointes effacées, reflet en haut et ombre en bas, liserés de laiton fondus vers les pointes, aiguille centrale de laiton avec pointe, reflet clair et fil de visée discret. Les graduations sont plus lisibles : trait fin tous les 5°, trait crème tous les 15°, trait de laiton et losange aux points intercardinaux (45°). Les lettres N, O, S, E restent au-dessus des graduations, le N doré. La flèche de bord et le bandeau du Léviathan sont conservés.
- **Icônes redessinées** : la tour de phare (7 × 8 pixels) montre une lanterne, une galerie, des bandes crème et un corps bleu pâle, ou doré avec halo et étincelles une fois le phare allumé ; la maison du point de départ (9 × 9 pixels) a un toit turquoise, un mur crème, une fenêtre dorée et une porte. L'étiquette sous le ruban reprend la petite tour, le nom du phare et la distance en laiton.
- **HUD et F3** : la boussole descend sous le panneau F3 quand il est ouvert (elle ne passe plus derrière) et le compteur affiche « < 1 FPS » entre 0,1 et 1 image par seconde.
- **Particules** : les éclaboussures de la pluie et les étincelles des éclairs (6, 17 ou 30) suivent le réglage des particules (Minimal, Réduits, Toutes) ; un plafond global (300, 1200 ou 3000 particules) retire les plus anciennes.
- **Captures** : `captures/v1.6.0-boussole.png` (le nouveau ruban en jeu) et `captures/v1.6.0-carte.png` (la grande carte ouverte avec M).
- **Launcher** : inchangé (0.3.1) ; ses actualités annoncent la 1.6.0.
- **Limites connues** : mêmes limites multijoueur que la 1.4.5/1.4.6 ; les essais de rendu restent sous Vulkan logiciel llvmpipe (pas de vrai GPU Windows).
- **Vérifications** : formatage, Clippy (jeu, robot, launcher), 44 tests du jeu et 23 tests du launcher, vérification du site, compilations release (jeu, robot, launcher) et captures hors écran de la boussole (normale, flèche de bord, sous F3) et de la grande carte.

## v1.7.0 — Version technique : serveur dédié indépendant

- **Date** : 30 décembre 2026 (hors défi)
- **Jeu 1.7.0** : aucune règle, aucun contrôle, aucun format de sauvegarde et aucun shader ne change ; le gameplay reste celui de la 1.6.0 (boussole redessinée, grande carte, page Graphismes, etc.).
- **Serveur dédié indépendant** : `fanal-server` (release Linux 2 566 128 octets) ne dépend plus de `wgpu`, `winit`, `cpal`, `png`, `pollster` ni de `fanal-render`. Le graphe Cargo est vérifié (`cargo tree -p fanal -i wgpu`, `winit`, `cpal`, `alsa-sys`, `fanal-render` sans résultat), `ldd` ne liste que `libgcc_s`, `libm`, `libc` (et les bibliothèques système standard), et `nm`/`strings` ne trouvent aucun symbole graphique ou audio.
- **Client séparé** : la fenêtre, les entrées, l'interface, l'audio réel, les réglages et les outils robot vivent dans la crate `fanal-client` (binaire `fanal`) ; le rendu GPU dans `fanal-render` ; la simulation, le monde et le protocole restent dans `fanal`. Le launcher reste en 0.3.1.
- **Limites connues** : mêmes limites multijoueur que la 1.4.5/1.4.6/1.6.0 ; le client n'a pas été exécuté graphiquement dans l'environnement de développement (pas de GPU, d'écran ni de carte son) et Windows n'a pas été testé localement.
- **Vérifications** : formatage, Clippy (workspace, standard et robot), 250 tests workspace verts (standard et robot, 5 ignorés), création et rechargement headless réels du serveur (3 s chacun, 119,7 ticks/s, 0 tick sauté, compteurs graphiques 0/0/0), vérification du site (127 glyphes).

## v1.7.1 — Plus léger sur les petits PC sans carte graphique

- **Date** : 31 décembre 2026 (hors défi)
- **Rendu adapté à la carte** : au démarrage, le jeu classe la carte graphique en dédiée, intégrée ou logicielle (llvmpipe, SwiftShader, WARP, pilote basique de Windows, noms Intel UHD/HD/Iris, Radeon Graphics, etc.). Sur carte intégrée ou rendu logiciel, l'anticrénelage de la scène passe de MSAA 4 à aucune MSAA (1 échantillon), les cartes d'ombre de 2048 à 1024 texels et le flou lumineux de 6 à 4 niveaux ; sur carte dédiée, rien ne change. Si aucune carte compatible Vulkan, DirectX 12 ou Metal n'est trouvée, le jeu essaie automatiquement le rendu logiciel avant d'abandonner.
- **Premier lancement sur petit PC** : sans fichier `reglages.json`, une carte intégrée ou logicielle reçoit un profil léger : 8 chunks d'affichage, 6 de simulation, finesse 75 %, ombres et transparences désactivées, particules réduites, entités 75 %, 60 images par seconde au maximum et FPS réduits au repos. Un fichier de réglages existant n'est jamais modifié.
- **Page Graphismes** : deux boutons, « Profil petit PC » et « Qualité normale », appliquent ces réglages en un clic sans toucher aux préférences personnelles (volume, touches, interface, champ de vision, souris). Le F3 affiche aussi le nombre d'échantillons MSAA.
- **Inchangé** : gameplay, contrôles, protocole V2, sauvegardes (`monde.json` 52 clés, `FANALRG1`), shaders existants, formats et launcher 0.3.1. Les lots F1 à F3 (audit réseau, validations, profils persistants) restent inclus.
- **Limites connues** : aucun GPU, écran ni Windows dans l'environnement de développement ; le gain réel en images par seconde n'a pas été mesuré sur une vraie carte intégrée et le nouveau chemin sans MSAA est validé par compilation et tests unitaires, pas par une exécution graphique locale.
- **Vérifications** : formatage, vérification et Clippy du workspace (standard et robot), 270 tests workspace verts (standard et robot, 5 ignorés), vérification du serveur et du site.

## v1.7.2 — Fixtures durables de sauvegarde

- **Date** : 31 décembre 2026 (hors défi)
- **Jeu 1.7.2** : version technique. Aucune règle de jeu, aucun contrôle, aucun format de sauvegarde, aucun shader et aucun protocole ne changent ; le gameplay reste celui de la 1.7.1 (et de la 1.6.0).
- **Sauvegardes de référence durables (lot G2)** : deux sauvegardes complètes du format 1.7.0 sont versionnées dans `tests/fixtures/` : `sauvegarde_p31c3` (monde « Sauvegarde P3.1-C3 », graine 7, une région, une colonne) et `sauvegarde_p31c4` (monde « Sauvegarde P3.1-C4 », graine `fanal`, quatre colonnes sur trois régions, phare généré). Le test `tests/fixtures_g2.rs` les relit et les sauvegarde sur copie à chaque `cargo test` : empreintes SHA-256, contenu (blocs, coffre, fourneau, sac, équipement, néf, foyer du phare), absence de fichier temporaire ou en quarantaine et stabilité des régions. Provenance, empreintes et régénération : `docs/G2-FIXTURES-DURABLES.md`.
- **Inchangé** : `monde.json` (52 clés), régions `FANALRG1`, protocole V2, shaders, contrôles, gameplay, launcher 0.3.1. Les lots F1 à F3 (audit réseau, validations, profils persistants) et l'optimisation petits PC de la 1.7.1 restent inclus ; le serveur dédié reste indépendant (1.7.0).
- **Limites connues** : fixtures créées par le code 1.7.0 du dépôt (références reproductibles, pas des sauvegardes historiques antérieures) ; champs non exercés (objets au sol, bêtes, barques, mélodies, cadres, balises) couverts par les tests JSON existants ; pas de GPU, d'écran ni de Windows dans l'environnement de développement, le client n'a pas été exécuté graphiquement.
- **Vérifications** : formatage, Clippy ciblé `fanal`, `tests/fixtures_g2.rs` (3 tests), `meta_p31f3`, `protocole`, `sauvegarde_p31c3` et `sauvegarde_p31c4`, `fanal --lib` (107 tests), `fanal-world` (13 tests), tests du launcher, vérification du serveur et du site ; validation complète du workspace par la CI et le workflow `Paquets`.
