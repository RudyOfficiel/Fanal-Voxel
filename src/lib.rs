//! FANAL — bibliothèque commune au client graphique (`fanal`) et au serveur dédié (`fanal-server`).
//!
//! Depuis P3.1-D, le monde voxel vit dans la crate autonome `fanal-world` ; ce module la
//! réexporte aux anciens chemins (`pub use fanal_world::…`), donc les chemins `crate::...
//! internes restent valables. Ensembles :
//!
//! - **Monde voxel (`fanal-world`, P3.1-D)** : `blocks`, `coque`, `gen`, `geometrie`,
//!   `mesh`, `noise`, `ruins`, `save`, `section`, `world` — réexportés ci-dessous, sans
//!   rendu, audio, réseau ni dépendance vers `fanal`.
//! - **Cœur neutre (`fanal-core`, P3.1-F1/F2)** : `entree_simulation` (entrées neutres,
//!   `CommandeJeu`, `LibellesCommandes`), `evenements_simulation` (événements neutres
//!   sonores, P3.1-E3), `ambiance_simulation` (instantané d'ambiance neutre `Mood`,
//!   P3.1-E3-C2), `geometrie_types` (`EV`, `EInst`, `UV`, P3.1-E4-C),
//!   `stats_simulation` (`StatsSim`, `ResumeSim`), `env` (`Sky`, cycle jour/nuit) et
//!   `etat_partie` (`OptionsMonde`, `Open`, `RoleJeu`, `Celeste`, `COOK`, sans
//!   sérialisation) et `compteurs` (compteurs de diagnostic neutres, P3.1-F5) vivent dans
//!   la crate autonome `fanal-core` ; les modules de
//!   compatibilité ci-dessous réexportent leurs types aux anciens chemins, sans
//!   dépendance vers le rendu, l'audio, la fenêtre, le réseau ni `fanal`.
//! - **Simulation et gameplay** (sans rendu) : `game`, `etat_partie` (partie sérialisée :
//!   `Meta`, `Beast`, `Drop`), `joueur`, `player`, `mobs`, `survie`, `items`, `inv`,
//!   `stats` (`StatsReseau`), `nef`, `barque`, `gobe`, `leviathan`, `hameaux`, `meteo`,
//!   `celeste`, `phares`, `optique`, `carnet`, `butin` (règles de jeu), `env`,
//!   `equerre`, `truelle`, `chant`, `retour`, `album`.
//! - **Réseau et serveur** : `reseau` (réexporte le noyau autonome de la crate
//!   `fanal-protocol` : constantes, `BlocReseau`, `EntreeJoueur`, `EntreeUdp`,
//!   `PanneauReseau`, entités réseau, instantanés, trames), `upnp`,
//!   `session` (orchestration de l'hôte), `serveur` (serveur dédié sans fenêtre).
//! - **Client graphique** : `app`, `render`, `audio`, `ui`, `font`, `textures`, `models`,
//!   `sculpt`, `vue` (caméra et trame visuelles, P3.1-F6), `carte`, `chargement`, `credits`, `touches` (configuration clavier
//!   et libellés publiés), `input` (`Input` de winit, traduit en `EntreeSimulation` par
//!   `Input::commandes`), `lancement` (boucle winit) ; plus `bench`, `tests` et `tools`
//!   derrière la fonctionnalité `robot`. Cartographie : `docs/DEPENDANCES-MOTEUR.md` et
//!   `docs/EXTRACTION-FANAL-WORLD.md`.
//!
//! Le serveur dédié n'initialise ni fenêtre, ni `Renderer`, ni audio : ces modules
//! restent compilés et liés dans le paquetage tant que `fanal-render` et le client ne
//! sont pas séparés (P3.1-F/G). Le cœur neutre `fanal-core` existe depuis P3.1-F1 et
//! s'étend en P3.1-F2 ; `fanal-server` dépend toujours de `fanal` et donc des caisses
//! graphiques. Voir `docs/SERVEUR-DEDIE.md`.
// Sans la fonctionnalité `robot`, les outils de test ne sont pas compilés : les fonctions et les
// champs qui ne servent qu'à eux semblent alors morts. On les garde sans bruit dans ce cas seulement.
#![cfg_attr(not(feature = "robot"), allow(dead_code))]

pub mod album;
pub mod ambiance_simulation;
pub mod app;
pub mod audio;
pub mod barque;
#[cfg(feature = "robot")]
pub mod bench;
// Monde voxel extrait dans la crate `fanal-world` (lot P3.1-D) ; réexports des chemins existants.
pub use fanal_world::{blocks, coque, gen, geometrie, mesh, noise, ruins, save, section, world};
pub mod butin;
pub mod carnet;
pub mod carte;
pub mod celeste;
pub mod chant;
pub mod chargement;
pub mod compteurs;
pub mod credits;
pub mod entree_simulation;
pub mod env;
pub mod equerre;
pub mod etapes;
pub mod etat_partie;
pub mod evenements_simulation;
pub mod font;
pub mod game;
pub mod geometrie_types;
pub mod gobe;
pub mod hameaux;
pub mod icones;
pub mod input;
pub mod inv;
pub mod items;
pub mod joueur;
pub mod lancement;
pub mod leviathan;
pub mod meteo;
pub mod meteo_geo;
pub mod mobs;
pub mod mobs_geo;
pub mod models;
pub mod nef;
pub mod nef_geo;
pub mod optique;
pub mod phares;
pub mod player;
pub mod render;
pub mod reseau;
pub mod retour;
pub mod sculpt;
pub mod serveur;
pub mod session;
pub mod stats;
pub mod survie;
#[cfg(feature = "robot")]
pub mod tests;
pub mod textures;
#[cfg(feature = "robot")]
pub mod tools;
pub mod touches;
pub mod truelle;
pub mod ui;
pub mod upnp;
pub mod vue;

pub use lancement::lancer;
