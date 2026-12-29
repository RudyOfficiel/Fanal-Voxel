//! Module de compatibilité (lot P3.1-F1) : l'ambiance neutre vit dans `fanal-core`.
//!
//! Les anciens chemins `fanal::ambiance_simulation::Mood` et `fanal::audio::Mood`
//! restent valables et désignent exactement `fanal_core::ambiance_simulation::Mood`.
pub use fanal_core::ambiance_simulation::Mood;

#[cfg(test)]
mod tests {
    use super::Mood;

    #[test]
    fn mood_compatible_avec_fanal_core_et_audio() {
        let m: Mood = fanal_core::ambiance_simulation::Mood::default();
        let _: crate::ambiance_simulation::Mood = m;
        let _: crate::audio::Mood = m;
        let _: fanal_core::ambiance_simulation::Mood = m;
        assert_eq!(m.day, 0.0);
        assert_eq!(Mood::default().rain, 0.0);
    }
}
