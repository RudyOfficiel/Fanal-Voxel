//! FANAL — bibliothèque de simulation, de monde, de protocole et de serveur.
//!
//! Depuis P3.1-H2, le client graphique (fenêtre, entrées, interface, audio réel,
//! réglages, binaire `fanal`) vit dans la crate `fanal-client` ; le rendu GPU dans
//! `fanal-render`. Cette bibliothèque ne dépend ni de `wgpu`, `winit`, `cpal`, `png`,
//! `pollster`, `flate2` ni de `fanal-render` : son graphe Cargo est celui de la
//! simulation, du monde, du protocole et de `fanal-server`. Ensembles :
//!
//! - **Monde voxel (`fanal-world`, P3.1-D)** : `blocks`, `coque`, `gen`, `geometrie`,
//!   `mesh`, `noise`, `ruins`, `save`, `section`, `world` — réexportés ci-dessous, sans
//!   rendu, audio, réseau ni dépendance vers `fanal`.
//! - **Cœur neutre (`fanal-core`, P3.1-F1/F2)** : `entree_simulation` (entrées neutres,
//!   `CommandeJeu`, `LibellesCommandes`), `evenements_simulation` (événements neutres
//!   sonores, P3.1-E3), `ambiance_simulation` (instantané d'ambiance neutre `Mood`,
//!   P3.1-E3-C2), `geometrie_types` (`EV`, `EInst`, `UV`, P3.1-E4-C),
//!   `stats_simulation` (`StatsSim`, `ResumeSim`), `env` (`Sky`, cycle jour/nuit),
//!   `etat_partie` (`OptionsMonde`, `Open`, `RoleJeu`, `Celeste`, `COOK`, sans
//!   sérialisation) et `compteurs` (compteurs de diagnostic neutres, P3.1-F5) vivent dans
//!   la crate autonome `fanal-core` ; les modules de compatibilité ci-dessous réexportent
//!   leurs types aux anciens chemins, sans dépendance vers le rendu, l'audio, la fenêtre,
//!   le réseau ni `fanal`.
//! - **Simulation et gameplay** (sans rendu) : `game`, `etat_partie` (partie sérialisée :
//!   `Meta`, `Beast`, `Drop`), `joueur`, `player`, `mobs`, `survie`, `items`, `stats`
//!   (`StatsReseau`), `nef`, `barque`, `gobe`, `leviathan`, `hameaux`, `meteo`,
//!   `celeste`, `phares`, `optique`, `etapes` (étapes et drapeaux du carnet, P3.1-H0),
//!   `butin` (règles de jeu), `env`, `equerre`, `truelle`, `chant`, `retour`, `album`.
//!   `models`, `sculpt`, `meteo_geo`, `mobs_geo` et `nef_geo` restent de la géométrie CPU
//!   sans dépendance graphique (les adapter en `fanal-client` est un lot ultérieur).
//! - **Réseau et serveur** : `reseau` (réexporte le noyau autonome de la crate
//!   `fanal-protocol` : constantes, `BlocReseau`, `EntreeJoueur`, `EntreeUdp`,
//!   `PanneauReseau`, entités réseau, instantanés, trames), `upnp`,
//!   `session` (orchestration de l'hôte), `serveur` (serveur dédié sans fenêtre), et
//!   `bench` derrière la fonctionnalité `robot`.
//!
//! Le client graphique (`app`, `audio`, `carnet`, `carte`, `chargement`, `credits`,
//! `font`, `icones`, `input`, `inv`, `lancement`, `touches`, `ui`, `vue`, `tests` et
//! `tools` en `robot`) est dans `crates/fanal-client`. Voir `docs/SERVEUR-DEDIE.md`,
//! `docs/P31-H1-H2-FANAL-CLIENT.md` et `docs/ARCHITECTURE.md`.
// Sans la fonctionnalité `robot`, les outils de test ne sont pas compilés : les fonctions et les
// champs qui ne servent qu'à eux semblent alors morts. On les garde sans bruit dans ce cas seulement.
#![cfg_attr(not(feature = "robot"), allow(dead_code))]

pub mod album;
pub mod ambiance_simulation;
pub mod barque;
#[cfg(feature = "robot")]
pub mod bench;
// Monde voxel extrait dans la crate `fanal-world` (lot P3.1-D) ; réexports des chemins existants.
pub use fanal_world::{blocks, coque, gen, geometrie, mesh, noise, ruins, save, section, world};
pub mod butin;
pub mod celeste;
pub mod chant;
pub mod compteurs;
pub mod entree_simulation;
pub mod env;
pub mod equerre;
pub mod etapes;
pub mod etat_partie;
pub mod evenements_simulation;
pub mod game;
pub mod geometrie_types;
pub mod gobe;
pub mod hameaux;
pub mod items;
pub mod joueur;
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
pub mod profil_joueur;
pub mod reseau;
pub mod retour;
pub mod sculpt;
pub mod serveur;
pub mod session;
pub mod stats;
pub mod survie;
pub mod truelle;
pub mod upnp;
