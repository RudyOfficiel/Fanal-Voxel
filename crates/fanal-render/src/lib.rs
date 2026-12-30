//! Rendu de FANAL (lot P3.1-G2).
//!
//! La crate regroupe le moteur wgpu (`render` : `Renderer`, `Frame`, `Camera`,
//! `Globals`, `Model`, arènes GPU, pipelines, shaders, capture et encodage PNG) et la
//! synthèse des textures (`textures`). Elle ne dépend ni de `fanal`, ni de `winit`,
//! ni de `cpal` : la fenêtre, les entrées, l'interface, l'audio réel et la simulation
//! restent hors de cette couche.
//!
//! Les shaders WGSL vivent dans `src/shaders/` (contenu inchangé depuis P3.1-G2) et
//! sont embarqués par `include_str!`. `fanal` réexporte ces modules aux anciens chemins
//! (`fanal::render::…`, `fanal::textures::…`) pendant la transition.

pub mod render;
pub mod textures;
