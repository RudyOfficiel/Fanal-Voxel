//! Météo : averses, neige, orages, sols mouillés, arc-en-ciel. Déduite de la graine et de l'heure, donc jamais à sauvegarder.
use crate::blocks::*;
use crate::env::{self, Sky, DAY};
use crate::game::Game;
use crate::gen::{Biome, H};
use crate::mobs::hostile;
use crate::noise::{hash3, lerp, smooth, unit};
use crate::survie::Sfx;
use glam::{DVec3, IVec3, Vec3, Vec4};

pub(crate) const N: i32 = 48;
const LONG: f64 = 210.0;

#[derive(Default)]
pub struct Meteo {
    pub rain: f32,
    pub snow: f32,
    pub storm: f32,
    pub wet: f32,
    pub cover: f32,
    pub flash: f32,
    /// impose un temps (captures et tests) : intensité 0..1
    pub force: Option<f32>,
    top: Vec<(i32, i32, i32)>,
    row: usize,
    next: f32,
    bolt: Option<(DVec3, u32, f32)>,
    thunder: Vec<(f32, f32)>,
}
/// Intensité de la perturbation 0..1 à un instant donné.
pub fn trouble(seed: u32, time: f64) -> f32 {
    let t = time / LONG;
    let k = t.floor();
    let v = |i: f64| unit(hash3(seed ^ 0x3E7E0, i as i32, 77, 5));
    let f = smooth(0.0, 1.0, (t - k) as f32);
    let x = lerp(v(k), v(k + 1.0), f);
    // la première journée reste claire
    smooth(0.60, 0.84, x) * smooth(0.80, 0.95, (time / DAY) as f32)
}
impl Meteo {
    /// Voile gris du ciel selon la force du temps.
    pub fn veil(&self) -> f32 {
        self.rain.max(self.snow * 0.8)
    }
    pub fn apply(&self, s: &mut Sky) {
        let k = self.veil();
        if k < 0.001 && self.flash <= 0.0 {
            return;
        }
        let l = s.hor.dot(Vec3::new(0.3, 0.5, 0.2));
        let grey = Vec3::new(0.80, 0.90, 1.04) * l * lerp(0.62, 0.40, self.storm);
        s.zen = s.zen.lerp(grey * 0.62, 0.88 * k);
        s.hor = s.hor.lerp(grey, 0.88 * k);
        s.glow *= 1.0 - 0.92 * k;
        s.light_col *= 1.0 - 0.88 * k;
        let a = s.amb.dot(Vec3::new(0.3, 0.5, 0.2));
        s.amb = s.amb.lerp(
            Vec3::new(0.86, 0.95, 1.08) * a * lerp(1.0, lerp(0.70, 1.0, s.night), self.storm),
            k,
        );
        s.fog += 0.0042 * k + 0.004 * self.snow;
        s.clouds += 0.42 * k;
        if self.flash > 0.0 {
            let f = self.flash * self.flash;
            s.amb += Vec3::new(0.75, 0.85, 1.25) * f * 1.3;
            s.hor += Vec3::new(0.55, 0.62, 0.95) * f;
            s.zen += Vec3::new(0.35, 0.40, 0.75) * f;
        }
    }
    /// Éclair en cours : position, graine et durée de vie restante.
    pub(crate) fn bolt(&self) -> Option<(DVec3, u32, f32)> {
        self.bolt
    }
}

impl Game {
    /// Marée d'encre telle que la vivent les terres : la pluie la lave, chaque phare éveillé l'affaiblit.
    pub fn ink(&self) -> (f32, f32) {
        if self.meta.encre == 2 {
            return (0.0, 0.0);
        }
        let (l, d) = env::ink(self.time);
        let (l, d) = if self.meta.encre == 1 {
            (64.0 + (l - 64.0) * 0.45, d * 0.55)
        } else {
            (l, d)
        };
        let down = 5.0 * self.sky.rain + (self.meta.phares.len() as f32 * 0.8).min(9.0);
        let monte = if self.meta.difficile { 4.0 * d } else { 0.0 };
        (l - down * d + monte, d * (1.0 - 0.35 * self.sky.rain))
    }
    pub fn wx(&self) -> Vec4 {
        let bow = (self.sky.wet * 1.6 - self.sky.veil() * 2.2).clamp(0.0, 1.0);
        Vec4::new(self.sky.rain, self.sky.snow, self.sky.wet, bow)
    }
    pub fn meteo_step(&mut self, dt: f32) {
        let k = self
            .sky
            .force
            .unwrap_or_else(|| trouble(self.meta.seed, self.time));
        let p = self.pl.pos.floor().as_ivec3();
        let s = self.world.gen.surf(p.x, p.z);
        let cold = self.world.gen.snowy(&s, p.x, p.z) || s.t < -0.40 && p.y > 100 || p.y > 190;
        let dry = s.biome == Biome::Dunes;
        let (r, n) = if cold {
            (0.0, k)
        } else if dry {
            (0.0, 0.0)
        } else {
            (k, 0.0)
        };
        let q = if self.sky.force.is_some() {
            1.0
        } else {
            (dt * 0.35).min(1.0)
        };
        let y = &mut self.sky;
        y.rain += (r - y.rain) * q;
        y.snow += (n - y.snow) * q;
        y.storm += (smooth(0.80, 0.98, k) * (1.0 - n) * !dry as u8 as f32 - y.storm) * q;
        let up = y.rain * dt * 0.10 - (1.0 - y.rain) * dt * 0.012;
        y.wet = if y.force.is_some() {
            y.rain
        } else {
            (y.wet + up).clamp(0.0, 1.0)
        };
        y.cover = if y.force.is_some() {
            n
        } else {
            (y.cover + y.snow * dt * 0.022 - (1.0 - y.snow) * dt * if cold { 0.004 } else { 0.05 })
                .clamp(0.0, 1.0)
        };
        y.flash = (y.flash - dt * 3.2).max(0.0);
        if let Some(b) = &mut y.bolt {
            b.2 -= dt;
            if b.2 <= 0.0 {
                y.bolt = None;
            }
        }
        for t in &mut y.thunder {
            t.0 -= dt;
        }
        let go: Vec<f32> = y
            .thunder
            .iter()
            .filter(|t| t.0 <= 0.0)
            .map(|t| t.1)
            .collect();
        y.thunder.retain(|t| t.0 > 0.0);
        for v in go {
            self.sound(Sfx::Thunder, None, v);
        }
        if self.sky.storm > 0.3 {
            self.sky.next -= dt * self.sky.storm;
            if self.sky.next < 0.0 {
                self.sky.next = 5.0 + 14.0 * self.rng.f();
                self.strike_bolt();
            }
        }
        if self.sky.veil() > 0.01 {
            self.scan_tops(p);
            self.drip(dt);
        }
    }
    pub fn strike_bolt(&mut self) {
        let a = self.rng.f() * std::f32::consts::TAU;
        let r = 45.0 + 160.0 * self.rng.f() * self.rng.f().max(0.2);
        let (x, z) = (
            self.pl.pos.x + (a.cos() * r) as f64,
            self.pl.pos.z + (a.sin() * r) as f64,
        );
        let (ix, iz) = (x.floor() as i32, z.floor() as i32);
        let y = (60..H - 1)
            .rev()
            .find(|y| self.world.get(ix, *y, iz) != 0)
            .unwrap_or(self.world.gen.surf(ix, iz).h as i32);
        self.sky.bolt = Some((
            DVec3::new(x, y as f64 + 1.0, z),
            self.rng.int(0, 1 << 30) as u32,
            0.30,
        ));
        self.sky.flash = 1.0;
        self.sky
            .thunder
            .push((r / 90.0, (1.25 - r / 230.0).max(0.35)));
        // la foudre dissipe les bêtes d'encre qu'elle frôle
        let at = DVec3::new(x, y as f64, z);
        for m in self
            .mobs
            .iter_mut()
            .filter(|m| hostile(m.k) && (m.p - at).length() < 7.0)
        {
            m.hp = 0.0;
        }
        let n = (30.0 * self.part_facteur()).round() as usize;
        for _ in 0..n {
            let v = Vec3::new(self.rng.f() - 0.5, self.rng.f(), self.rng.f() - 0.5) * 9.0;
            self.spark(at + DVec3::Y, v, [0.8, 0.9, 1.0], 0.07, 0.8, 14.0, true);
        }
    }
    /// Premier obstacle sous le ciel, par colonnes, rafraîchi par bandes.
    fn scan_tops(&mut self, c: IVec3) {
        if self.sky.top.is_empty() {
            self.sky.top = vec![(i32::MIN, 0, 0); (N * N) as usize];
        }
        for _ in 0..6 {
            let j = self.sky.row as i32 % N;
            self.sky.row += 1;
            for i in 0..N {
                let (x, z) = (
                    c.x - N / 2 + (i - (c.x - N / 2)).rem_euclid(N),
                    c.z - N / 2 + (j - (c.z - N / 2)).rem_euclid(N),
                );
                let hi = (c.y + 22).min(H - 1);
                let y = if self.world.sky_light(x, hi, z) < 14 {
                    H
                } else {
                    (c.y - 24..hi)
                        .rev()
                        .find(|y| {
                            let s = self.world.get(x, *y, z);
                            s != 0 && (def(s).solid || wet(s))
                        })
                        .unwrap_or(c.y - 24)
                };
                self.sky.top[(j * N + i) as usize] = (x, z, y);
            }
        }
    }
    pub fn top_at(&self, x: i32, z: i32) -> Option<i32> {
        let t = self
            .sky
            .top
            .get((z.rem_euclid(N) * N + x.rem_euclid(N)) as usize)?;
        (t.0 == x && t.1 == z).then_some(t.2)
    }
    fn drip(&mut self, dt: f32) {
        // éclaboussures : même échelle de qualité que les autres particules
        let n = self.sky.rain * dt * 420.0 * self.part_facteur();
        let k = n as i32 + (self.rng.f() < n.fract()) as i32;
        let sk = env::sky(self.time);
        let l = (sk.amb.y * 0.9 + 0.05).sqrt().min(0.9);
        for _ in 0..k {
            let (a, r) = (
                self.rng.f() * std::f32::consts::TAU,
                11.0 * self.rng.f().sqrt(),
            );
            let (x, z) = (
                self.pl.pos.x + (a.cos() * r) as f64,
                self.pl.pos.z + (a.sin() * r) as f64,
            );
            let Some(y) = self.top_at(x.floor() as i32, z.floor() as i32) else {
                continue;
            };
            if y >= H || (y as f64 - self.pl.pos.y).abs() > 14.0 {
                continue;
            }
            let w = wet(self.world.get(x.floor() as i32, y, z.floor() as i32));
            let v = Vec3::new(self.rng.f() - 0.5, 1.3 + self.rng.f(), self.rng.f() - 0.5) * 1.3;
            self.spark(
                DVec3::new(x, y as f64 + if w { 0.92 } else { 1.03 }, z),
                v,
                [l * 0.80, l * 0.88, l],
                0.016,
                0.22,
                12.0,
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proche(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    /// Fige `trouble` : première journée claire, valeurs bornées et points de
    /// référence relevés avant le changement d'import de `Sky` (P3.1-E3-C3).
    #[test]
    fn trouble_caracterisation() {
        for seed in [0u32, 1, 7, 42, 0x3E7E0, u32::MAX] {
            for t in [0.0, 1.0, 100.0, 500.0, DAY * 0.5, DAY * 0.8] {
                assert_eq!(
                    trouble(seed, t),
                    0.0,
                    "première journée claire : graine {seed}, t {t}"
                );
            }
            for i in 0..200 {
                let t = DAY * (0.9 + i as f64 * 0.37);
                let v = trouble(seed, t);
                assert!(
                    (0.0..=1.0).contains(&v),
                    "bornes : graine {seed}, t {t}, v {v}"
                );
            }
        }
        // Point de référence relevé avant refactorisation : la perturbation dépend
        // de la graine et du temps, elle n'est pas constante après la première journée.
        assert!(
            (trouble(42, DAY * 3.0) - 0.40371737).abs() < 1e-6,
            "valeur de référence : {}",
            trouble(42, DAY * 3.0)
        );
        let variations: Vec<f32> = (0..40)
            .map(|i| trouble(42, DAY + i as f64 * 180.0))
            .collect();
        assert!(
            variations.iter().any(|v| *v > 0.0),
            "la météo doit varier après la première journée"
        );
        assert!(variations.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    /// Fige `veil` et `apply` : no-op sous le seuil, voile de pluie/neige, orage
    /// et éclair. Aucun rendu ni audio n'est initialisé.
    #[test]
    fn meteo_apply_caracterisation() {
        let base = env::sky(DAY * 0.5);
        assert_eq!(Meteo::default().veil(), 0.0);
        assert!(proche(
            Meteo {
                rain: 0.2,
                snow: 0.5,
                ..Default::default()
            }
            .veil(),
            0.4
        ));
        assert!(proche(
            Meteo {
                rain: 0.05,
                snow: 0.1,
                ..Default::default()
            }
            .veil(),
            0.08
        ));

        // Sous 0,001 sans éclair : le ciel n'est pas touché.
        let mut s = base;
        Meteo::default().apply(&mut s);
        assert_eq!(
            (s.zen, s.hor, s.glow, s.light_col, s.amb, s.fog, s.clouds),
            (
                base.zen,
                base.hor,
                base.glow,
                base.light_col,
                base.amb,
                base.fog,
                base.clouds
            )
        );

        // Pluie pleine, ciel calme : k = 1, le voile gris assombrit le ciel.
        let mut pluie = base;
        Meteo {
            rain: 1.0,
            ..Default::default()
        }
        .apply(&mut pluie);
        assert!(proche(pluie.fog - base.fog, 0.0042));
        assert!(proche(pluie.clouds - base.clouds, 0.42));
        assert!(proche(pluie.glow.x, base.glow.x * 0.08));
        assert!(proche(pluie.light_col.x, base.light_col.x * 0.12));
        for (v, attendu) in [
            (pluie.zen.x, 0.19543232),
            (pluie.zen.y, 0.24311136),
            (pluie.zen.z, 0.330262),
            (pluie.hor.x, 0.365536),
            (pluie.hor.y, 0.43252802),
            (pluie.hor.z, 0.5051968),
            (pluie.amb.x, 0.51772),
            (pluie.amb.y, 0.5719),
            (pluie.amb.z, 0.65016),
        ] {
            assert!(proche(v, attendu), "pluie : {v} au lieu de {attendu}");
        }

        // Neige : voile = 0,8, brouillard renforcé.
        let mut neige = base;
        Meteo {
            snow: 1.0,
            ..Default::default()
        }
        .apply(&mut neige);
        assert!(proche(neige.fog - base.fog, 0.0042 * 0.8 + 0.004));
        assert!(proche(neige.clouds - base.clouds, 0.42 * 0.8));

        // Orage sans éclair : facteurs d'assombrissement supplémentaires, sans audio.
        let mut orage_sans_eclair = base;
        Meteo {
            rain: 1.0,
            storm: 1.0,
            ..Default::default()
        }
        .apply(&mut orage_sans_eclair);
        assert!(
            orage_sans_eclair.amb.x < pluie.amb.x
                && orage_sans_eclair.hor.x < pluie.hor.x
                && orage_sans_eclair.zen.x < pluie.zen.x
        );
        // L'éclair ajoute sa contribution fixe au ciel, sans toucher brouillard ni nuages.
        let mut orage = base;
        Meteo {
            rain: 1.0,
            storm: 1.0,
            flash: 1.0,
            ..Default::default()
        }
        .apply(&mut orage);
        assert!(proche(orage.fog, orage_sans_eclair.fog));
        assert!(proche(orage.clouds, orage_sans_eclair.clouds));
        assert!(proche(orage.amb.x - orage_sans_eclair.amb.x, 0.75 * 1.3));
        assert!(proche(orage.amb.y - orage_sans_eclair.amb.y, 0.85 * 1.3));
        assert!(proche(orage.amb.z - orage_sans_eclair.amb.z, 1.25 * 1.3));
        assert!(proche(orage.hor.x - orage_sans_eclair.hor.x, 0.55));
        assert!(proche(orage.hor.y - orage_sans_eclair.hor.y, 0.62));
        assert!(proche(orage.hor.z - orage_sans_eclair.hor.z, 0.95));
        assert!(proche(orage.zen.x - orage_sans_eclair.zen.x, 0.35));
        assert!(proche(orage.zen.y - orage_sans_eclair.zen.y, 0.40));
        assert!(proche(orage.zen.z - orage_sans_eclair.zen.z, 0.75));

        // Éclair seul (sous le seuil de voile) : seuls amb, hor et zen sont touchés.
        let mut eclair = base;
        Meteo {
            flash: 1.0,
            ..Default::default()
        }
        .apply(&mut eclair);
        assert_eq!((eclair.fog, eclair.clouds), (base.fog, base.clouds));
        assert_eq!(eclair.glow, base.glow);
        assert_eq!(eclair.light_col, base.light_col);
        assert!(proche(eclair.amb.x - base.amb.x, 0.75 * 1.3));
        assert!(proche(eclair.hor.x - base.hor.x, 0.55));
        assert!(proche(eclair.zen.x - base.zen.x, 0.35));
    }
}
