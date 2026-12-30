//! Module de compatibilité (lot P3.1-G2) : le moteur de rendu vit dans `fanal-render`.
//!
//! Les anciens chemins `fanal::render::…` restent valables et désignent exactement
//! les éléments de `fanal_render::render` (`Renderer`, `Frame`, `Camera`, `Globals`,
//! `Model`, `EInst`, `EV`, `UV`, `Sky`, compteurs, `save_png`, `reduire`, `load_png`).

pub use fanal_render::render::*;
