//! Ambiance sonore neutre de la simulation : instantané du décor, sans audio ni rendu.
//!
//! `Mood` ne contient que des valeurs `f32` calculées par `Game::mood` et lues par
//! l'adaptateur audio client. Ce module n'importe ni `audio`, ni `render`, ni `cpal`,
//! ni `wgpu`, ni `winit`, ni l'interface.

/// Décor sonore du moment, lissé par le mélangeur.
#[derive(Clone, Copy, Default, Debug)]
pub struct Mood {
    pub day: f32,
    pub wind: f32,
    pub forest: f32,
    pub water: f32,
    pub cave: f32,
    pub ink: f32,
    pub under: f32,
    pub volume: f32,
    pub music: f32,
    pub menu: f32,
    pub danger: f32,
    pub engine: f32,
    pub bright: f32,
    pub rain: f32,
}

#[cfg(test)]
mod tests {
    use super::Mood;

    #[test]
    fn mood_par_defaut_est_nul() {
        let m = Mood::default();
        let valeurs = [
            m.day, m.wind, m.forest, m.water, m.cave, m.ink, m.under, m.volume, m.music, m.menu,
            m.danger, m.engine, m.bright, m.rain,
        ];
        assert!(valeurs.iter().all(|v| *v == 0.0));
    }

    #[test]
    fn champs_conserves_copie_et_debug() {
        fn verifier_traits<T: Clone + Copy + Default + std::fmt::Debug>() {}
        verifier_traits::<Mood>();
        let m = Mood {
            day: 0.125,
            wind: 0.25,
            forest: 0.375,
            water: 0.5,
            cave: 0.625,
            ink: 0.75,
            under: 0.875,
            volume: 1.0,
            music: 1.125,
            menu: 1.25,
            danger: 1.375,
            engine: 1.5,
            bright: 1.625,
            rain: 1.75,
        };
        let copie = m;
        assert_eq!(m.day, 0.125, "Copy laisse la source lisible");
        assert_eq!(copie.day, 0.125);
        assert_eq!(copie.wind, 0.25);
        assert_eq!(copie.forest, 0.375);
        assert_eq!(copie.water, 0.5);
        assert_eq!(copie.cave, 0.625);
        assert_eq!(copie.ink, 0.75);
        assert_eq!(copie.under, 0.875);
        assert_eq!(copie.volume, 1.0);
        assert_eq!(copie.music, 1.125);
        assert_eq!(copie.menu, 1.25);
        assert_eq!(copie.danger, 1.375);
        assert_eq!(copie.engine, 1.5);
        assert_eq!(copie.bright, 1.625);
        assert_eq!(copie.rain, 1.75);
        let texte = format!("{copie:?}");
        for champ in [
            "day", "wind", "forest", "water", "cave", "ink", "under", "volume", "music", "menu",
            "danger", "engine", "bright", "rain",
        ] {
            assert!(texte.contains(champ), "Debug doit contenir {champ}");
        }
    }
}
