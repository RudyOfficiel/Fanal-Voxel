//! Cycle jour/nuit : astres, couleurs du ciel, marée d'encre (cœur neutre).
//!
//! Module de simulation pur : il ne dépend ni du rendu ni du client. Le type `Sky`
//! (couleurs et astres d'un instant) vit ici ; `fanal` le réexporte à ses anciens
//! chemins (`fanal::env` et `fanal::render::Sky`).
use glam::Vec3;

/// Interpolation linéaire, copiée à l'identique depuis `fanal-world::noise`
/// pour garder `fanal-core` indépendant de `fanal-world`.
#[inline(always)]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Lissage cubique borné, copié à l'identique depuis `fanal-world::noise`.
#[inline(always)]
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub const DAY: f64 = 1200.0;

/// Couleurs et astres du ciel à un instant donné (calculés par `sky`).
#[derive(Clone, Copy)]
pub struct Sky {
    pub sun: Vec3,
    pub light: Vec3,
    pub light_col: Vec3,
    pub zen: Vec3,
    pub hor: Vec3,
    pub glow: Vec3,
    pub amb: Vec3,
    pub night: f32,
    pub fog: f32,
    pub clouds: f32,
    pub moon_phase: f32,
    pub spin: f32,
}

/// Heure du jour 0..1 (0 = minuit, 0.25 = aube, 0.5 = midi).
pub fn tod(time: f64) -> f32 {
    (time / DAY).fract() as f32
}
pub fn day(time: f64) -> u32 {
    (time / DAY) as u32 + 1
}
/// Phase de lune 0..1 (0.5 = pleine lune), cycle de huit jours.
pub fn moon(time: f64) -> f32 {
    (((time / DAY + 0.5) / 8.0 + 0.5).fract()) as f32
}
fn key(k: &[(f32, [f32; 3])], x: f32) -> Vec3 {
    if x <= k[0].0 {
        return Vec3::from(k[0].1);
    }
    for w in k.windows(2) {
        if x < w[1].0 {
            return Vec3::from(w[0].1).lerp(Vec3::from(w[1].1), smooth(w[0].0, w[1].0, x));
        }
    }
    Vec3::from(k[k.len() - 1].1)
}
pub fn sky(time: f64) -> Sky {
    let t = tod(time);
    let a = (t - 0.25) * std::f32::consts::TAU;
    let sun = Vec3::new(a.cos(), a.sin() * 0.94, 0.36).normalize();
    let e = sun.y;
    let zen = key(
        &[
            (-0.30, [0.006, 0.011, 0.034]),
            (-0.10, [0.030, 0.045, 0.14]),
            (0.02, [0.10, 0.15, 0.36]),
            (0.18, [0.085, 0.27, 0.62]),
            (0.5, [0.050, 0.25, 0.70]),
        ],
        e,
    );
    let hor = key(
        &[
            (-0.30, [0.014, 0.027, 0.062]),
            (-0.10, [0.14, 0.09, 0.19]),
            (0.0, [0.62, 0.27, 0.20]),
            (0.12, [0.88, 0.58, 0.40]),
            (0.4, [0.50, 0.74, 0.90]),
        ],
        e,
    );
    let glow = key(
        &[
            (-0.22, [0.0, 0.0, 0.0]),
            (-0.05, [0.75, 0.20, 0.08]),
            (0.05, [1.55, 0.62, 0.20]),
            (0.3, [0.85, 0.62, 0.36]),
            (0.7, [0.55, 0.50, 0.38]),
        ],
        e,
    );
    let amb = key(
        &[
            (-0.25, [0.030, 0.045, 0.095]),
            (-0.05, [0.11, 0.12, 0.23]),
            (0.06, [0.34, 0.33, 0.42]),
            (0.35, [0.46, 0.60, 0.82]),
        ],
        e,
    );
    let night = smooth(0.02, -0.22, e);
    let m = moon(time);
    let full = 0.5 - 0.5 * (m * std::f32::consts::TAU).cos();
    let (light, light_col) = if e > -0.035 {
        let c = key(
            &[
                (-0.03, [0.0, 0.0, 0.0]),
                (0.04, [1.5, 0.52, 0.18]),
                (0.16, [2.5, 1.45, 0.78]),
                (0.45, [2.72, 2.30, 1.74]),
            ],
            e,
        );
        (sun, c)
    } else {
        (
            -sun,
            Vec3::new(0.085, 0.125, 0.22) * smooth(-0.04, -0.2, e) * (0.35 + 0.9 * full),
        )
    };
    // jamais rasante au point d'étirer les ombres à l'infini
    let light = Vec3::new(light.x, light.y.max(0.07), light.z).normalize();
    let mist = smooth(0.30, 0.02, e.abs()) * 0.0024;
    Sky {
        sun,
        light,
        light_col,
        zen,
        hor,
        glow,
        amb: amb * lerp(1.0, 0.8 + 0.4 * full, night),
        night,
        fog: lerp(0.0011, 0.00078, smooth(0.25, 0.65, e)) + mist,
        clouds: 0.04,
        moon_phase: m,
        spin: a,
    }
}
/// Marée d'encre : (niveau en blocs, densité). Monte au crépuscule, reflue à l'aube.
pub fn ink(time: f64) -> (f32, f32) {
    let t = tod(time);
    let up = smooth(0.77, 0.90, t) + smooth(0.27, 0.19, t);
    let m = moon(time);
    let full = 0.5 - 0.5 * (m * std::f32::consts::TAU).cos();
    // marées de vive-encre à la nouvelle lune
    let top = 79.0 + 9.0 * (1.0 - full);
    (lerp(64.0, top, up.min(1.0)), up.min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fige les valeurs du cycle jour/nuit relevées avant le déplacement de `Sky`
    /// (lot P3.1-E1) : un changement de formule ou d'ordre de calcul les casse.
    #[test]
    fn ciel_et_maree_deterministes() {
        let proche = |a: f32, b: f32| (a - b).abs() < 1e-5;
        let minuit = sky(0.0);
        let midi = sky(DAY * 0.5);
        assert!(proche(minuit.amb.x, 0.035543278) && proche(minuit.amb.y, 0.05331492));
        assert!(proche(minuit.amb.z, 0.112553716));
        assert_eq!(
            (minuit.zen.x, minuit.zen.y, minuit.zen.z),
            (0.006, 0.011, 0.034)
        );
        assert_eq!(
            (minuit.hor.x, minuit.hor.y, minuit.hor.z),
            (0.014, 0.027, 0.062)
        );
        assert!(proche(minuit.night, 1.0) && proche(minuit.fog, 0.0011));
        assert!(proche(minuit.clouds, 0.04) && proche(minuit.moon_phase, 0.5625));
        assert!(proche(minuit.spin, -std::f32::consts::FRAC_PI_2));
        assert_eq!((midi.amb.x, midi.amb.y, midi.amb.z), (0.46, 0.6, 0.82));
        assert_eq!((midi.zen.x, midi.zen.y, midi.zen.z), (0.05, 0.25, 0.7));
        assert_eq!((midi.hor.x, midi.hor.y, midi.hor.z), (0.5, 0.74, 0.9));
        assert_eq!(
            (midi.light_col.x, midi.light_col.y, midi.light_col.z),
            (2.72, 2.3, 1.74)
        );
        assert!(proche(midi.night, 0.0) && proche(midi.fog, 0.00078));
        assert!(proche(midi.moon_phase, 0.625));
        assert!(proche(midi.spin, std::f32::consts::FRAC_PI_2));
        // mêmes valeurs huit jours plus tard : le cycle du ciel et de la lune est périodique
        let lendemain = sky(DAY * 8.0);
        assert!(proche(lendemain.amb.y, minuit.amb.y) && proche(lendemain.spin, minuit.spin));
        let (n0, d0) = ink(0.0);
        let (n1, d1) = ink(DAY * 0.85);
        assert!(proche(n0, 79.342545) && proche(d0, 1.0));
        assert!(proche(n1, 75.591896) && proche(d1, 0.67000514));
        assert!(proche(tod(DAY * 0.25), 0.25));
        assert_eq!(day(DAY * 2.5), 3);
        assert!(proche(moon(DAY * 0.5), 0.625));
    }

    #[test]
    fn ciel_bornes_constantes_et_traits() {
        let proche = |a: f32, b: f32| (a - b).abs() < 1e-5;
        fn exige_traits<T: Clone + Copy>() {}
        exige_traits::<Sky>();
        assert_eq!(DAY, 1200.0);
        assert_eq!(tod(0.0), 0.0);
        assert!(proche(tod(DAY * 0.25), 0.25));
        assert!(proche(tod(DAY * 0.75), 0.75));
        assert_eq!(tod(DAY), 0.0, "tod revient à zéro au tour suivant");
        assert_eq!(day(0.0), 1);
        assert_eq!(day(DAY - 1e-6), 1);
        assert_eq!(day(DAY), 2);
        assert!(proche(moon(0.0), 0.5625));

        let aube = sky(DAY * 0.25);
        let aube_copie = aube;
        assert_eq!(aube_copie.spin, aube.spin, "Sky est Copy");
        for t in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 0.999] {
            let s = sky(DAY * t);
            assert!((0.0..=1.0).contains(&s.night));
            assert!(s.fog > 0.0 && s.fog.is_finite());
            assert_eq!(s.clouds, 0.04);
            assert!((s.light.length() - 1.0).abs() < 1e-4);
            assert!(s.sun.length() > 0.99);
            assert!((s.moon_phase - moon(DAY * t)).abs() < 1e-6);
            assert!((s.spin - (t as f32 - 0.25) * std::f32::consts::TAU).abs() < 1e-4);
        }
        for t in [0.0, 0.1, 0.25, 0.75, 0.85, 0.999] {
            let (niveau, densite) = ink(DAY * t);
            assert!((0.0..=1.0).contains(&densite));
            assert!((64.0..=88.0 + 1e-4).contains(&niveau));
        }
    }
}
