//! Client graphique de FANAL (lot P3.1-H2) : fenêtre, entrées, interface, audio
//! réel, réglages et binaire `fanal`.
//!
//! La simulation, le monde, le protocole et le serveur restent dans `fanal` ; le rendu
//! GPU dans `fanal-render`. Cette crate dépend de `fanal`, `fanal-render`, `winit`,
//! `cpal` et `wgpu` (surface de fenêtre dans `lancement`).
// Sans la fonctionnalité `robot`, les outils de test ne sont pas compilés : les fonctions et les
// champs qui ne servent qu'à eux semblent alors morts. On les garde sans bruit dans ce cas seulement.
#![cfg_attr(not(feature = "robot"), allow(dead_code))]

pub mod app;
pub mod audio;
pub mod carnet;
pub mod carte;
pub mod chargement;
pub mod credits;
pub mod font;
pub mod icones;
pub mod input;
pub mod inv;
pub mod lancement;
#[cfg(feature = "robot")]
pub mod tests;
#[cfg(feature = "robot")]
pub mod tools;
pub mod touches;
pub mod ui;
pub mod vue;

pub use lancement::lancer;

#[cfg(test)]
mod tests_compat {
    #[test]
    fn anciens_chemins_du_client_et_compteurs() {
        let m: fanal::ambiance_simulation::Mood = crate::audio::Mood::default();
        assert_eq!(m.day, 0.0);
        assert_eq!(
            crate::audio::sorties_ouvertes(),
            fanal::compteurs::sorties_ouvertes()
        );
        assert_eq!(
            crate::lancement::fenetres_creees(),
            fanal::compteurs::fenetres_creees()
        );
        assert_eq!(
            fanal_render::render::instances_creees(),
            fanal::compteurs::instances_creees()
        );
        assert_eq!(
            fanal_render::render::moteurs_crees(),
            fanal::compteurs::moteurs_crees()
        );
        let ev: fanal_render::render::EV = fanal::geometrie_types::EV::default();
        let _: fn(fanal::geometrie_types::EInst) = |_: fanal_render::render::EInst| {};
        let _: fn(fanal::geometrie_types::UV) = |_: fanal_render::render::UV| {};
        let sky: fanal_render::render::Sky = fanal::env::sky(0.0);
        let _: fn(fanal::env::Sky) = |_: fanal_render::render::Sky| {};
        assert_eq!(ev.p, [0.0; 3]);
        assert_eq!(sky.spin, fanal::env::sky(0.0).spin);
    }
}
