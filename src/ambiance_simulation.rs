//! Module de compatibilité (lot P3.1-F1) : l'ambiance neutre vit dans `fanal-core`.
//!
//! L'ancien chemin `fanal::ambiance_simulation::Mood` reste valable et désigne exactement
//! `fanal_core::ambiance_simulation::Mood` ; le client expose `fanal_client::audio::Mood`
//! (lot P3.1-H2).
pub use fanal_core::ambiance_simulation::Mood;

#[cfg(test)]
mod tests {
    use super::Mood;

    #[test]
    fn mood_compatible_avec_fanal_core() {
        let m: Mood = fanal_core::ambiance_simulation::Mood::default();
        let _: crate::ambiance_simulation::Mood = m;
        let _: fanal_core::ambiance_simulation::Mood = m;
        assert_eq!(m.day, 0.0);
        assert_eq!(Mood::default().rain, 0.0);
    }
}
