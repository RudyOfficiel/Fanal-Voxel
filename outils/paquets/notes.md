**Windows 10/11 (64 bits)** : téléchargez `Fanal-Windows.exe`, ouvrez-le, jouez. Aucun droit d'administrateur requis.
Si SmartScreen s'affiche : *Informations complémentaires* → *Exécuter quand même*. Le jeu n'a pas de signature payante chez Microsoft.

**Multijoueur (jeu 1.4.5)** : dans « Multijoueur », l'hôte choisit « Créer un serveur » et coche ou décoche l'option **PVP**. Si la box accepte UPnP, le jeu ouvre le port 7777 TCP et UDP et affiche l'adresse publique à envoyer à l'ami (par exemple `82.64.1.20:7777`). Sinon, redirigez le port 7777 TCP et UDP vers le PC de l'hôte et autorisez FANAL dans le pare-feu Windows ; la pause rappelle l'adresse publique et l'état du port. L'ami ouvre « Rejoindre » et saisit cette adresse. Sans UPnP ni redirection (ou en CGNAT), passez par un réseau virtuel privé comme Tailscale ou ZeroTier.

La release fournit aussi `Fanal-Launcher-Windows.exe` (launcher 0.3.1 séparé : profils locaux, actualités, choix et installation des versions, nouvelle interface sur rail ; il vérifie toutes les heures si une nouvelle release du jeu ou de lui-même est sortie et, à partir de la 0.3.0, se met à jour tout seul après avoir vérifié le SHA-256 ; fenêtre 800×450 sans terminal visible, icône FANAL dans la barre des tâches et intégrée aux .exe), le ZIP portable `Fanal-<version>-windows-x64.zip`, `versions.json` et `Fanal-site-<version>.zip` (copie du site statique, avec sa FAQ). Le site est en ligne : https://rudofficiel.github.io/Fanal-Voxel/

---

**Windows 10/11 (64-bit)**: download `Fanal-Windows.exe`, open it, play. No administrator rights needed.
If SmartScreen appears: *More info* → *Run anyway*. The game has no paid Microsoft signature. The game itself is in French.

**Multiplayer (game 1.4.5)**: in "Multijoueur", the host picks "Créer un serveur" and ticks or unticks the **PVP** option. If the router accepts UPnP, the game opens port 7777 TCP and UDP and shows the public address to send to the friend (for example `82.64.1.20:7777`). Otherwise, forward port 7777 TCP and UDP to the host PC and allow FANAL in Windows Firewall; the pause screen shows the public address and port state. The friend picks "Rejoindre" and types that address. Without UPnP or port forwarding (or behind CGNAT), use a private virtual network such as Tailscale or ZeroTier.

The release also provides `Fanal-Launcher-Windows.exe` (standalone launcher 0.3.1: local profiles, news, version selection and install, new rail-based interface; it checks hourly whether a newer game or launcher release exists and, from 0.3.0 on, updates itself after checking the SHA-256; 800×450 window with no visible terminal, FANAL icon in the taskbar and embedded in the .exe files), the portable ZIP `Fanal-<version>-windows-x64.zip`, `versions.json` and `Fanal-site-<version>.zip` (copy of the static website, with its FAQ). The website is live at https://rudofficiel.github.io/Fanal-Voxel/
