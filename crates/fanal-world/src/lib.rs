//! Monde voxel autonome de FANAL (lot P3.1-D).
//!
//! Cette crate ne dépend ni du client graphique, ni du gameplay, ni du réseau, ni du
//! serveur. Elle ne contient que des données et des calculs CPU : identifiants et
//! définitions de blocs, bruit procédural, géométrie, sections, génération, structures,
//! maillage, persistance des régions et colonnes du monde.
//!
//! Le client et le serveur (`fanal`) la consomment par réexports aux anciens chemins
//! (`fanal::world`, `fanal::gen`, `fanal::mesh`…) : aucune règle de jeu, aucun format
//! réseau et aucun format de sauvegarde ne change.

pub mod blocks;
pub mod coque;
pub mod gen;
pub mod geometrie;
pub mod mesh;
pub mod noise;
pub mod ruins;
pub mod save;
pub mod section;
pub mod world;
