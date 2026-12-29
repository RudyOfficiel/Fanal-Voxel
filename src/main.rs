#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! FANAL — binaire du client graphique.
//! L'orchestration (fenêtre winit, moteur wgpu, audio, boucle d'images) est dans la
//! bibliothèque : `fanal::lancer` (`src/lancement.rs`).
fn main() {
    fanal::lancer();
}
