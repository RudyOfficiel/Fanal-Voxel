//! Cœur neutre de FANAL (lot P3.1-F1).
//!
//! Cette crate regroupe les types et fonctions sans rendu, sans audio, sans fenêtre
//! et sans réseau, partagés par la simulation et le client :
//!
//! - `entree_simulation` : intentions neutres d'un joueur, commandes de jeu et libellés ;
//! - `ambiance_simulation` : instantané sonore neutre `Mood` ;
//! - `evenements_simulation` : événements neutres émis par la simulation ;
//! - `geometrie_types` : types de sommets et d'instances CPU (`EV`, `EInst`, `UV`) ;
//! - `stats_simulation` : statistiques de la boucle de simulation (`StatsSim`, `ResumeSim`) ;
//! - `env` : cycle jour/nuit déterministe (`Sky`, `DAY`, `tod`, `day`, `moon`, `sky`, `ink`) ;
//! - `etat_partie` : types neutres sans sérialisation (`OptionsMonde`, `Open`, `RoleJeu`,
//!   `Celeste`, `COOK`) ;
//! - `compteurs` : compteurs de diagnostic neutres (instances wgpu, moteurs de rendu,
//!   sorties audio, fenêtres), lisibles par le serveur sans module graphique (P3.1-F5).
//!
//! Dépendances Cargo autorisées : `bytemuck`, `glam` et `fanal-protocol` uniquement.
//! Aucune dépendance vers `fanal`, le rendu, la fenêtre, l'audio ou le réseau.
//! `fanal` réexporte ces modules à leurs anciens chemins.

pub mod ambiance_simulation;
pub mod compteurs;
pub mod entree_simulation;
pub mod env;
pub mod etat_partie;
pub mod evenements_simulation;
pub mod geometrie_types;
pub mod stats_simulation;
