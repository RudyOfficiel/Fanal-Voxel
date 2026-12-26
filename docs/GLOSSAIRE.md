# Glossaire

Les mots du jeu FANAL et ceux du code, pour s'y retrouver.

## Le monde et ses règles

| Terme | Définition |
|---|---|
| **Encre** | Marée sombre qui monte chaque nuit et efface ce qu'elle touche. La lumière la repousse ; la pluie l'abaisse. |
| **Fanal** | Lanterne portée par le joueur (« fanal porté », **L** pour l'allumer ou l'éteindre). Elle éclaire, rend solide la pierre de veille et tient l'encre à distance. C'est aussi le nom du jeu. |
| **Marée d'encre** | Montée de l'encre à la tombée du jour ; l'échelle violette à droite de l'écran montre sa hauteur. |
| **Pierre de veille** | Bloc solide seulement quand il est éclairé ; traversable dans le noir. |
| **Pierre d'ombre** | L'inverse : solide dans le noir, traversable éclairée. |
| **Lentille** | Bloc qui concentre la lumière reçue dans son dos et la projette en rayon droit jusqu'à 24 blocs. |
| **Rayon** | Faisceau de lumière projeté par une lentille : il solidifie la pierre de veille, chasse l'encre et se coupe quand un corps le traverse. |
| **Veilleuse** | Bloc qui s'allume seul à la tombée du jour ; derrière une lentille, elle commande un pont ou une porte qui n'existe que la nuit. |
| **Miroir** | Bloc qui coude un rayon à angle droit (clic droit : six orientations ; posé accroupi, il renvoie vers le haut). |
| **Vitrail** | Bloc coloré qui teinte la lumière du soleil et les rayons : **garance** (rouge, brûle les bêtes), **mousse** (vert, fait pousser blé, arbres et baies), **azur** (bleu, porte le joueur). |
| **Carillon** | Bloc sonore traversé par une impulsion lumineuse, une case par temps ; clic droit monte la note, **R** la baisse (quinze notes). |
| **Équerre du bâtisseur** | Bloc qui reflète ce que vous posez ou cassez à moins de 24 blocs (est-ouest, nord-sud ou en croix). |
| **Truelle** | Outil qui prolonge d'un clic toute la face visée (jusqu'à 32 blocs puisés dans le sac). |
| **Annulation (U)** | Rend le dernier geste de pose, reflets et truelle compris ; oubliée à la fermeture du monde. |
| **Nef** | Construction volante bâtie autour d'un **Cœur de nef** (jusqu'à 2 400 blocs façonnés). **V** prendre la barre, **C** amarrer, **T** vue extérieure. |
| **Cœur de nef** | Bloc qui soulève les blocs bâtis qui le touchent d'un seul tenant. |
| **Épave de nef** | Nef échouée : deux éclats de luminite raniment son cœur. |
| **Phare** | Tour des Veilleurs à rallumer avec quatre **éclats de luminite** ; il protège 96 blocs, repousse les bêtes et sert d'étape de voyage. |
| **Éclat de luminite** | Objet nécessaire pour rallumer un phare ou ranimer un cœur de nef. |
| **Caveau** | Salle fermée par une dalle d'ombre, qui cède à la lumière. |
| **Autel** | Vestige des Veilleurs sur une île suspendue. |
| **Léviathan** | Serpent volant éveillé par trois phares rallumés ; il a avalé cinq lumières et les rend en mourant. |
| **Cœur d'aube** | Butin du Léviathan : protège 48 blocs pour toujours. |
| **Lance-lueur** | Arme qui tire des **dards de lueur**, braises qui brûlent l'encre et solidifient les ponts de voile à distance. |
| **Hameau** | Village en ruine aux lampadaires éteints ; tous rallumés, trois habitants reviennent, l'encre n'approche plus et le **troc** s'ouvre. |
| **Troc** | Échange chez un habitant (moulin, forge, optique, cartes), quatre offres par jour. |
| **Chantier** | Reconstruction d'un hameau rallumé par ses habitants, pierre après pierre, même en votre absence. |
| **Lanternes célestes** | Lanternes de papier lâchées par les habitants d'un hameau achevé ou fabriquées par le joueur ; elles montent à 46 blocs et veillent dix minutes. |
| **Gobe-lueur** | Batracien des grottes qui avale les torches ; nourri de trois lumières, il devient un compagnon qui remplace le fanal. |
| **Barque** | Embarcation à rames posée sur l'eau, avec sa lampe de proue. |
| **Temple noyé** | Rotonde engloutie en pleine mer, avec un coffre et des **évents**. |
| **Évent** | Bloc sous-marin qui rend le souffle ; se fabrique aussi. |
| **Carnet du veilleur** | Journal des étapes (**J**) et carte dessinée au fil des pas. |
| **Braise** | Projectile du lance-lueur planté dans un mur, qui éclaire comme une torche. |

## Les créatures

| Terme | Définition |
|---|---|
| **Moutelle** | Bête paisible qui broute, fuit en troupeau et se laisse apprivoiser avec des baies ; elle danse au son des carillons. |
| **Échassier** | Oiseau qui dort sur une patte et s'enfuit en planant. |
| **Lampyres** | Petites lumières volantes. |
| **Argentines** | Bancs de poissons. |
| **Raies** | Grandes raies qui nagent dans le ciel. |
| **Méduses veilleuses** | Méduses qui montent briller en surface la nuit. |
| **Rôdeur d'encre** | Bête d'encre qui tourne à la lisière de la lumière puis s'y jette. |
| **Souffleur** | Créature qui éteint torches, lanternes et fanal porté. |
| **Carapier** | Bête des grottes qui charge et se sonne contre les murs. |
| **Rôdeur** | Nom court parfois donné au rôdeur d'encre. |

## Le code

| Terme | Définition |
|---|---|
| **Bloc** | Un état de 16 bits : identifiant (bits 0-7) et métadonnées (bits 8-15), voir `src/blocks.rs`. |
| **Colonne** | Ensemble des blocs d'une position `(x, z)` sur toute la hauteur (256), soit 8 sections, voir `src/world.rs`. |
| **Section** | Cube de 32×32×32 blocs ; stockée soit uniforme (`Uni`), soit dense et partagée (`Dense`). |
| **Graine** | Texte ou nombre qui détermine tout le monde généré (`seed_from`). |
| **Biome** | Un des 9 types de terrain : océan, plage, prairie, forêt, pinède, landes, dunes, marais, pics (voir `src/gen.rs`). |
| **Quads** | Faces fusionnées des blocs, stockées en mémoire graphique (16 octets par quad), voir `src/mesh.rs` et `voxel.wgsl`. |
| **Détails** | Géométrie détaillée (herbes, feuillages, eau…), en sommets classiques. |
| **Arène** | Réserve de mémoire graphique gérée par `Arena` dans `src/render.rs` (quads, détails, modèles). |
| **Frame** | Description d'une image produite par la logique et consommée par le rendu (`src/render.rs`). |
| **Harnais / robot** | Programme de test intégré (`--features robot`) qui pilote le jeu par des entrées simulées, voir [TESTS.md](TESTS.md). |
| **Scénario** | Un test du robot (`--test nef`, `--test hameau`…). |
| **Singe** | Scénario aléatoire de 45 s qui joue au hasard pour chercher les pannes. |
| **Méta / `Meta`** | État sauvegardé d'un monde (`monde.json`), voir `src/game.rs`. |
| **Région** | Fichier `r.X.Z.fnl` regroupant 16×16 colonnes modifiées, voir `src/save.rs`. |
| **Vignette** | Capture réduite d'un monde affichée dans la liste des mondes. |
| **Panorama** | Petit monde généré derrière le menu titre. |
| **Vitesse du temps** | Le jeu tourne à pas fixe pour la logique (`1/60 s` par image simulée dans le robot). |
