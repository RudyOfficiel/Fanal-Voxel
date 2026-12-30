//! Module de compatibilité (lot P3.1-F2) : le cycle jour/nuit neutre vit dans `fanal-core`.
//!
//! Les anciens chemins `fanal::env::…` et `fanal::render::Sky` restent valables et
//! désignent exactement les types et fonctions de `fanal_core::env`.
pub use fanal_core::env::{day, ink, moon, sky, tod, Sky, DAY};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_et_sky_compatibles_avec_fanal_core_et_render() {
        fn ciel_core(time: f64) -> fanal_core::env::Sky {
            fanal_core::env::sky(time)
        }
        let s: Sky = fanal_core::env::sky(DAY * 0.25);
        let _: &fanal_core::env::Sky = &s;
        let _: &crate::env::Sky = &s;
        let _: &crate::render::Sky = &s;
        let via_render: crate::render::Sky = fanal_core::env::sky(DAY * 0.25);
        assert_eq!(via_render.spin, s.spin);
        assert_eq!(ciel_core(0.0).spin, sky(0.0).spin);
        assert_eq!(crate::env::DAY, fanal_core::env::DAY);
        assert_eq!(
            crate::env::tod(DAY * 0.25),
            fanal_core::env::tod(DAY * 0.25)
        );
        assert_eq!(crate::env::day(DAY * 2.5), fanal_core::env::day(DAY * 2.5));
        assert_eq!(
            crate::env::moon(DAY * 0.5),
            fanal_core::env::moon(DAY * 0.5)
        );
        assert_eq!(
            crate::env::ink(DAY * 0.85),
            fanal_core::env::ink(DAY * 0.85)
        );
    }
}
