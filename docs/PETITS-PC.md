# Petits PC sans carte graphique — optimisation (v1.7.1)

Objectif : rendre FANAL jouable sur les machines sans carte graphique dédiée (carte
intégrée Intel/AMD, rendu logiciel llvmpipe/SwiftShader/WARP, pilote basique de
Windows) sans changer le gameplay, les contrôles, le protocole V2, les sauvegardes ni
les shaders existants.

## 1. Ce qui change

### Rendu adapté à la classe de carte (`crates/fanal-render/src/render.rs`)

- Nouvelle classification `classe_carte(nom, type)` : `Dediee`, `Integree` ou
  `Logiciel`. Le type wgpu est complété par le nom de l'adaptateur (certains pilotes
  déclarent une carte intégrée comme dédiée) : `llvmpipe`, `softpipe`, `lavapipe`,
  `swiftshader`, `software`, `basic render`, `warp` → `Logiciel` ; `IntegratedGpu`,
  `VirtualGpu`, Intel UHD/HD/Iris, Radeon Graphics, Vega, Mali, Adreno, Apple, VMware,
  VirtualBox, Parallels → `Integree` ; le reste → `Dediee`.
- Sur carte intégrée ou logicielle (`ClasseCarte::petit_pc()`) :
  - **MSAA 4 → 1** : la scène opaque est dessinée directement dans sa texture résolue
    (pas de cible multi-échantillonnée, pas de résolution). La passe d'eau lit la
    profondeur avec un petit shader `texture_depth_2d` dédié
    (`DEPTH_SIMPLE_WGSL`), validé par Naga dans un test.
  - **Cartes d'ombre 2048 → 1024 texels** (3 cascades) : mémoire vidéo divisée par 4 et
    passe d'ombre allégée.
  - **Flou lumineux 6 → 4 niveaux** : deux passes « flou bas » et deux passes « flou
    haut » en moins.
- Sur carte dédiée : MSAA 4, ombres 2048, flou 6 niveaux, comme avant. Aucun shader
  existant n'est modifié.
- **Repli logiciel automatique** : si `request_adapter` ne trouve aucune carte avec
  les réglages normaux, le moteur réessaie avec `force_fallback_adapter = true`
  (`PowerPreference::LowPower`). Le message d'erreur final précise qu'aucun rendu
  logiciel n'est disponible.

### Réglages du joueur (`crates/fanal-client/src/app.rs`)

- `Settings::appliquer_petit_pc()` : 8 chunks d'affichage, 6 de simulation, finesse
  75 %, ombres et transparences désactivées, particules réduites (`1`), entités 75 %,
  60 FPS max, FPS réduits inactif. `Settings::appliquer_qualite_normale()` remet les
  valeurs graphiques d'origine (11/8, finesse 100 %, ombres et transparences oui, FPS
  illimité, particules toutes, entités 100 %, inactif non). Les préférences
  personnelles (volume, musique, touches, interface, champ de vision, souris,
  luminosité, plein écran, balancement) ne sont pas touchées.
- `Settings::charger_pour_carte(classe)` : au lancement, si `reglages.json` n'existe
  pas, un petit PC (intégrée ou logiciel) reçoit le profil léger, une carte dédiée les
  réglages d'origine. Un fichier existant n'est **jamais** modifié.
- Page Graphismes : deux boutons « Profil petit PC » et « Qualité normale » (panneau
  agrandi de 180 à 196 unités).
- F3 : la ligne des sections affiche aussi `MSAA n`.

### Ce qui ne change pas

- Gameplay, contrôles, protocole V2, formats `monde.json` (52 clés) et `FANALRG1`,
  shaders existants, launcher 0.3.1.
- Les réglages déjà enregistrés par un joueur ne sont pas réécrits au lancement.

## 2. Effet attendu (non mesuré en FPS)

Sans GPU dans la VM de développement, le gain réel en images par seconde n'a pas pu
être mesuré. Ordres de grandeur du coût de remplissage retiré sur un petit PC :

- scène opaque : MSAA 4 → 1 divise par 4 le nombre d'échantillons de couleur et de
  profondeur écrits, et supprime la résolution ;
- finesse 75 % : 0,75² ≈ 56 % des pixels de scène ;
- combinaison MSAA 1 + finesse 75 % : environ 14 % des échantillons de scène de
  départ ;
- ombres 1024 : 4 fois moins de texels (48 Mio → 12 Mio pour les trois cascades en
  Depth32Float) et 4 fois moins de fragments dans la passe d'ombre ; désactivées par
  défaut dans le profil léger ;
- flou : 8 passes en moins (4 « bas » et 4 « haut »).

## 3. Tests et limites

- Tests ajoutés : `render::tests::classes_de_carte_et_reglages_petit_pc`
  (classification, MSAA, ombres, flou), `render::tests::shader_de_profondeur_valide_avec_et_sans_msaa`
  (analyse et validation Naga des deux shaders de profondeur, `wgpu::naga`),
  `app::tests::profil_petit_pc_applique_et_personnalisations_gardees` (application des
  deux profils, conservation des préférences, assainissement) et extension de
  `app::tests::reglages_json_abime_est_borne` (premier lancement selon la carte,
  fichier existant respecté).
- Limites : pas de GPU ni d'écran dans la VM ; le chemin sans MSAA (scene rendue
  directement, profondeur simple, `resolve_target` absent) et le repli logiciel ne
  sont pas exécutés graphiquement ici. La moulinette `fumee-robot` de la CI (Vulkan
  logiciel llvmpipe) et le workflow `Paquets` (Windows) exercent normalement ce chemin
  à la prochaine exécution. Le nom des adaptateurs est heuristique ; un utilisateur
  peut toujours revenir à « Qualité normale » dans Graphismes.
