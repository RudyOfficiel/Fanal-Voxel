**Windows 10/11 (64 bits)** : téléchargez `Fanal-Windows.exe`, ouvrez-le, jouez. Aucun droit d'administrateur requis.
Si SmartScreen s'affiche : *Informations complémentaires* → *Exécuter quand même*. Le jeu n'a pas de signature payante chez Microsoft.

**Nouveautés 1.7.0** : une version technique. Aucune règle de jeu, aucun contrôle et aucun format de sauvegarde ne changent ; le gameplay reste celui de la 1.6.0. Le serveur dédié `fanal-server` devient indépendant des bibliothèques graphiques et audio (plus de `wgpu`, `winit`, `cpal`, `png`, `pollster` ni de `fanal-render` dans son graphe Cargo) : il se construit sans ALSA, son binaire release Linux fait environ 2,45 Mo et il crée, recharge et sauvegarde un monde sans fenêtre, sans GPU ni audio. Le client graphique (fenêtre, entrées, interface, audio réel, réglages) vit dans sa propre crate `fanal-client` (binaire `fanal`) et le rendu GPU dans `fanal-render`. La 1.6.0 reste incluse : boussole redessinée, grande carte, page Graphismes, streaming optimisé.

**Multijoueur (jeu 1.7.0)** : inchangé depuis la 1.6.0 — l'hôte choisit « Créer un serveur », coche ou décoche l'option **PVP**, et l'invité saisit l'adresse. Sans UPnP ni redirection (ou en CGNAT), passez par un réseau virtuel privé comme Tailscale ou ZeroTier.

La release fournit aussi `Fanal-Launcher-Windows.exe` (launcher 0.3.1 inchangé), le ZIP portable `Fanal-1.7.0-windows-x64.zip`, `versions.json` et `Fanal-site-1.7.0.zip`. Le site est en ligne : https://rudofficiel.github.io/Fanal-Voxel/

**Limites connues** : le client n'a pas été exécuté graphiquement lors de la préparation de cette version (pas de GPU, d'écran ni de carte son dans l'environnement de développement) et Windows n'a pas été testé localement ; les mêmes limites multijoueur que la 1.4.5/1.4.6/1.6.0 s'appliquent.

---

**Windows 10/11 (64-bit)**: download `Fanal-Windows.exe`, open it, play. No administrator rights needed.
If SmartScreen appears: *More info* → *Run anyway*. The game has no paid Microsoft signature. The game itself is in French.

**New in 1.7.0**: a technical release. No game rule, control or save format changes; gameplay stays that of 1.6.0. The dedicated server `fanal-server` no longer depends on graphics or audio crates (`wgpu`, `winit`, `cpal`, `png`, `pollster`, `fanal-render` are absent from its Cargo graph): it builds without ALSA, its Linux release binary is about 2.45 MB and it creates, reloads and saves a world with no window, GPU or audio. The graphical client (window, input, UI, real audio, settings) lives in its own `fanal-client` crate (binary `fanal`) and GPU rendering in `fanal-render`. 1.6.0 stays included: redesigned compass, big map, Graphismes page, optimised streaming.

The release also provides `Fanal-Launcher-Windows.exe` (unchanged 0.3.1), the portable ZIP `Fanal-1.7.0-windows-x64.zip`, `versions.json` and `Fanal-site-1.7.0.zip`. The website is live at https://rudofficiel.github.io/Fanal-Voxel/
