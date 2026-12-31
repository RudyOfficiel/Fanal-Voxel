**Windows 10/11 (64 bits)** : téléchargez `Fanal-Windows.exe`, ouvrez-le, jouez. Aucun droit d'administrateur requis.
Si SmartScreen s'affiche : *Informations complémentaires* → *Exécuter quand même*. Le jeu n'a pas de signature payante chez Microsoft.

**Nouveautés 1.7.1** : une mise à jour de performance pour les petits PC sans carte graphique dédiée. Le jeu reconnaît une carte intégrée ou un rendu logiciel (llvmpipe, SwiftShader, WARP…) et allège le rendu : anticrénelage MSAA 4 → 1, cartes d'ombre 2048 → 1024 texels, flou lumineux 6 → 4 niveaux ; sur carte dédiée, rien ne change. Sans carte compatible, le jeu essaie automatiquement le rendu logiciel avant d'abandonner. Au premier lancement sur un petit PC, un profil léger est appliqué : 8 chunks d'affichage, 6 de simulation, finesse 75 %, sans ombres ni transparences, particules réduites, entités 75 %, 60 FPS max et FPS réduits inactif ; un fichier de réglages existant n'est jamais modifié. La page Graphismes ajoute deux boutons, « Profil petit PC » et « Qualité normale », et le F3 affiche le nombre d'échantillons MSAA. Aucune règle de jeu, aucun contrôle, aucun format de sauvegarde et aucun protocole ne changent. La 1.7.0 reste incluse : serveur dédié indépendant et client séparé.

**Multijoueur (jeu 1.7.1)** : inchangé depuis la 1.6.0 — l'hôte choisit « Créer un serveur », coche ou décoche l'option **PVP**, et l'invité saisit l'adresse. Sans UPnP ni redirection (ou en CGNAT), passez par un réseau virtuel privé comme Tailscale ou ZeroTier.

La release fournit aussi `Fanal-Launcher-Windows.exe` (launcher 0.3.1 inchangé), le ZIP portable `Fanal-1.7.1-windows-x64.zip`, `versions.json` et `Fanal-site-1.7.1.zip`. Le site est en ligne : https://rudofficiel.github.io/Fanal-Voxel/

**Limites connues** : le client n'a pas été exécuté graphiquement lors de la préparation de cette version (pas de GPU, d'écran ni de carte son dans l'environnement de développement) et Windows n'a pas été testé localement ; le gain réel en images par seconde sur une carte intégrée n'a pas été mesuré ; les mêmes limites multijoueur que la 1.4.5/1.4.6/1.6.0 s'appliquent.

---

**Windows 10/11 (64-bit)**: download `Fanal-Windows.exe`, open it, play. No administrator rights needed.
If SmartScreen appears: *More info* → *Run anyway*. The game has no paid Microsoft signature. The game itself is in French.

**New in 1.7.1**: a performance update for small PCs without a dedicated graphics card. The game detects an integrated GPU or software renderer (llvmpipe, SwiftShader, WARP…) and lightens rendering: MSAA 4 → 1, shadow maps 2048 → 1024 texels, bloom 6 → 4 levels; dedicated cards are unchanged. If no compatible adapter is found, the game automatically tries software rendering before giving up. On first launch on a small PC, a light profile is applied: 8 chunks of view distance, 6 of simulation, 75% internal resolution, no shadows or enhanced translucency, reduced particles, 75% entities, 60 FPS cap and reduced idle FPS; an existing settings file is never changed. The Graphismes page adds two buttons, "Profil petit PC" and "Qualité normale", and the F3 overlay shows the MSAA sample count. No game rule, control, save format or protocol changes. 1.7.0 stays included: independent dedicated server and split client.

The release also provides `Fanal-Launcher-Windows.exe` (unchanged 0.3.1), the portable ZIP `Fanal-1.7.1-windows-x64.zip`, `versions.json` and `Fanal-site-1.7.1.zip`. The website is live at https://rudofficiel.github.io/Fanal-Voxel/
