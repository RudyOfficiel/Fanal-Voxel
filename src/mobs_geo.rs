//! Géométrie neutre des créatures : poses, traits et raies.
//!
//! Extraite de `mobs.rs` (P3.1-E4-D) sans dépendance au rendu ni aux types
//! graphiques ; les méthodes restent exposées sur `Game` aux mêmes chemins.
use crate::game::Game;
use crate::geometrie_types::EInst;
use crate::gobe::GOBE;
use crate::mobs::{
    body, yaw_of, Mob, St, ARGENTINE, ECHASSIER, LAMPYRE, MEDUSE, MOUTELLE, RAIE, RODEUR,
    SOUFFLEUR, STEP, VEILLEUR,
};
use glam::{DVec3, Mat4, Vec3, Vec4};
use std::f32::consts::{PI, TAU};

impl Game {
    // --- animation
    pub fn mob_geo(&self, rigs: &[Vec<usize>], cam: DVec3, out: &mut Vec<(usize, EInst)>) {
        let al = (self.mob_acc / STEP).clamp(0.0, 1.0) as f64;
        let dmax = 110.0 * self.entites_pct as f32 / 100.0;
        for m in &self.mobs {
            let p = m.prev.lerp(m.p, al);
            let rel = (p - cam).as_vec3();
            if rel.length() > dmax {
                continue;
            }
            let rig = &rigs[if m.k == VEILLEUR {
                crate::sculpt::HABITANT + m.var.min(3) as usize
            } else if m.k == GOBE {
                crate::sculpt::GOBE
            } else if m.k == MEDUSE {
                crate::sculpt::MEDUSE
            } else if m.k == MOUTELLE && m.var > 0 {
                7 + m.var as usize
            } else {
                m.k as usize
            }];
            let mut w = Mat4::from_translation(rel - Vec3::Y * m.lift)
                * Mat4::from_rotation_y(m.yaw)
                * Mat4::from_scale(Vec3::splat(m.size));
            let mut tint = Vec4::ZERO;
            if m.hurt > 0.0 {
                tint = Vec4::new(1.0, 0.16, 0.12, m.hurt * 0.6);
            }
            if m.dead > 0.0 {
                let k = (m.dead / 0.7).min(1.0);
                if m.k == RODEUR || m.k == SOUFFLEUR {
                    w *= Mat4::from_scale(Vec3::new(
                        1.0 + k * 0.7,
                        (1.0 - k).max(0.02),
                        1.0 + k * 0.7,
                    ));
                } else {
                    w *= Mat4::from_rotation_z((k * 1.6).min(PI / 2.0))
                        * Mat4::from_scale(Vec3::splat(1.0 - (k - 0.8).max(0.0) * 4.0));
                }
            }
            if m.k == RODEUR && m.st == St::Rise {
                let k = (m.st_t / 1.3).min(1.0);
                let k = k * k * (3.0 - 2.0 * k);
                w *= Mat4::from_translation(Vec3::Y * (k - 1.0) * 1.1)
                    * Mat4::from_scale(Vec3::new(1.4 - 0.4 * k, 0.05 + 0.95 * k, 1.4 - 0.4 * k));
            }
            let at = p + DVec3::Y * (body(m.k).1 * 0.6).min(1.4);
            let li = self.inst(Mat4::IDENTITY, at, tint);
            for (i, l) in if m.k == GOBE {
                crate::gobe::pose(m, self.clock)
            } else {
                pose(m, self.clock)
            } {
                let q = w * l;
                out.push((
                    rig[i],
                    EInst {
                        m: [q.row(0).into(), q.row(1).into(), q.row(2).into()],
                        ..li
                    },
                ));
            }
        }
        for s in &self.shots {
            let mut v = self.inst(
                Mat4::from_translation((s.p - cam).as_vec3())
                    * Mat4::from_rotation_y(s.life * 9.0)
                    * Mat4::from_scale(Vec3::splat(0.26)),
                s.p,
                Vec4::ZERO,
            );
            v.tint = [0.20, 0.12, 0.40, 1.0];
            out.push((rigs[LAMPYRE as usize][0], v));
        }
        self.raies(rigs, cam, out);
    }
    /// Une raie géante par région de 700 blocs, sur une orbite calculée depuis l'heure du monde.
    fn raies(&self, rigs: &[Vec<usize>], cam: DVec3, out: &mut Vec<(usize, EInst)>) {
        const R: f64 = 700.0;
        let c = (cam / R).floor().as_ivec3();
        for dz in -1..=1 {
            for dx in -1..=1 {
                let h = crate::noise::hash3(self.meta.seed, c.x + dx, 991, c.z + dz);
                let u = |s: u32| {
                    crate::noise::unit(
                        h.wrapping_mul(2654435761)
                            .wrapping_add(s.wrapping_mul(0x9E37_79B9))
                            ^ (h >> s),
                    )
                };
                let o = DVec3::new(
                    ((c.x + dx) as f64 + 0.3 + 0.4 * u(1) as f64) * R,
                    168.0 + 22.0 * u(2) as f64,
                    ((c.z + dz) as f64 + 0.3 + 0.4 * u(3) as f64) * R,
                );
                let r = 150.0 + 90.0 * u(4) as f64;
                let t = self.time * 7.5 / r + u(5) as f64 * std::f64::consts::TAU;
                let p = o + DVec3::new(t.cos() * r, (t * 2.0).sin() * 9.0, t.sin() * r);
                let rel = (p - cam).as_vec3();
                let yaw = yaw_of(Vec3::new(-t.sin() as f32, 0.0, t.cos() as f32));
                let w = Mat4::from_translation(rel)
                    * Mat4::from_rotation_y(yaw)
                    * Mat4::from_rotation_z(-0.16);
                let li = self.inst(Mat4::IDENTITY, DVec3::new(p.x, 240.0, p.z), Vec4::ZERO);
                let f = self.clock * 0.85 + u(6) * 9.0;
                let s = 5.0 / 16.0;
                let rig = &rigs[RAIE as usize];
                let mut add = |i: usize, l: Mat4| {
                    let q = w * l;
                    out.push((
                        rig[i],
                        EInst {
                            m: [q.row(0).into(), q.row(1).into(), q.row(2).into()],
                            ..li
                        },
                    ));
                };
                add(0, Mat4::from_translation(Vec3::Y * f.sin() * -0.5));
                for side in [1.0f32, -1.0] {
                    // miroir par symétrie : l'échelle négative inverse aussi les faces, dessinées des deux côtés
                    let b = Mat4::from_scale(Vec3::new(side, 1.0, 1.0))
                        * Mat4::from_translation(Vec3::new(5.0 * s, -f.sin() * 0.5, 0.0))
                        * Mat4::from_rotation_z(f.sin() * 0.26 + 0.05);
                    add(1, b);
                    let b = b
                        * Mat4::from_translation(Vec3::X * 10.8 * s)
                        * Mat4::from_rotation_z((f - 0.8).sin() * 0.34);
                    add(2, b);
                    let b = b
                        * Mat4::from_translation(Vec3::X * 10.8 * s)
                        * Mat4::from_rotation_z((f - 1.6).sin() * 0.42);
                    add(3, b);
                }
                let mut b = Mat4::from_translation(Vec3::new(0.0, -f.sin() * 0.5, 13.0 * s));
                for i in 0..3 {
                    b = b
                        * Mat4::from_rotation_y((f * 0.7 - i as f32 * 0.7).sin() * 0.14)
                        * Mat4::from_rotation_x((f - i as f32 * 0.8).sin() * 0.10);
                    add(
                        4,
                        b * Mat4::from_scale(Vec3::new(
                            1.0 - 0.28 * i as f32,
                            1.0 - 0.28 * i as f32,
                            1.0,
                        )),
                    );
                    b *= Mat4::from_translation(Vec3::Z * 15.6 * s);
                }
            }
        }
    }
}

/// Position de chaque membre selon l'état. Unités : 1/16 de bloc.
fn pose(m: &Mob, clock: f32) -> Vec<(usize, Mat4)> {
    let t = |x: f32, y: f32, z: f32| Mat4::from_translation(Vec3::new(x, y, z) / 16.0);
    let (rx, ry, rz) = (
        Mat4::from_rotation_x,
        Mat4::from_rotation_y,
        Mat4::from_rotation_z,
    );
    let sc = |x: f32, y: f32, z: f32| Mat4::from_scale(Vec3::new(x, y, z));
    let c = clock + m.seed * 20.0;
    let (w, a) = (m.walk, m.amp);
    let ease = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    let mut o = Vec::with_capacity(16);
    match m.k {
        MEDUSE => {
            let ph = m.age * 1.9 + m.seed * 20.0;
            let bat = ph.sin().max(0.0);
            let (l, h) = (1.0 + 0.12 * (ph + 0.9).sin(), 1.0 - 0.14 * (ph + 0.9).sin());
            let b = t(0.0, 9.0, 0.0) * rx(-0.35 * bat);
            o.push((0, b * sc(l, h, l)));
            o.push((
                1,
                b * t(0.0, 1.0, 0.0) * sc(0.8 + 0.2 * bat, 0.8 + 0.2 * bat, 0.8 + 0.2 * bat),
            ));
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::FRAC_PI_3;
                let f = 0.22 * (ph - 0.9 - i as f32 * 0.35).sin();
                o.push((
                    2,
                    b * ry(a) * t(4.6 * l, -1.5, 0.0) * rz(0.12 + f * 0.6) * rx(f),
                ));
            }
        }
        VEILLEUR => {
            let bob = (w * 2.0).cos().abs() * 0.5 * a;
            let b = t(0.0, bob + 0.12 * (c * 1.6).sin(), 0.0) * rx(-0.08 * a);
            o.push((0, b));
            let look = (c * 0.37).sin().powi(3) * 0.7 * (1.0 - a);
            o.push((
                1,
                b * t(0.0, 23.0, 0.0) * ry(look) * rx(0.06 * (c * 0.9).sin()),
            ));
            let sw = w.sin() * 0.7 * a;
            o.push((2, b * t(5.4, 22.5, 0.0) * rx(sw + 0.05 * (c * 1.3).sin())));
            // la main gauche tient la lampe
            let l = b * t(-5.4, 22.5, 0.0) * rx(0.80 + 0.05 * (c * 2.0).sin());
            o.push((2, l));
            o.push((
                4,
                l * t(0.0, -9.5, -0.5) * rx(-0.80 + 0.10 * (c * 3.1).sin() + 0.25 * sw),
            ));
            let ls = w.sin() * 0.75 * a;
            o.push((3, t(2.1, 10.0, 0.0) * rx(ls)));
            o.push((3, t(-2.1, 10.0, 0.0) * rx(-ls)));
        }
        MOUTELLE => {
            let run = (a - 0.55).max(0.0) * 2.0;
            let bob = (w * 2.0).sin().abs() * a * 0.9;
            let br = 1.0 + 0.015 * (c * 2.2).sin();
            let b = t(0.0, bob, 0.0)
                * t(0.0, 8.0, 0.0)
                * rx((w).sin() * 0.10 * run)
                * rz((w).sin() * 0.05 * a)
                * t(0.0, -8.0, 0.0);
            o.push((0, b * sc(br, br, 1.0)));
            let eat = if m.st == St::Graze {
                ease(m.st_t * 1.6)
            } else {
                0.0
            };
            let look = (c * 0.31).sin().powi(3) * 0.6 * (1.0 - a);
            let h = b
                * t(0.0, 12.5 - eat * 4.0, -8.0)
                * ry(look * (1.0 - eat))
                * rx(-eat * 0.95 + eat * 0.09 * (c * 9.0).sin() + 0.05 * (w * 2.0).sin() * a);
            o.push((1, h));
            for s in [1.0f32, -1.0] {
                let flop = 0.30 + 0.05 * (c * 1.3).sin() + 0.35 * a * (w * 2.0).sin().abs();
                o.push((
                    2,
                    h * t(3.8 * s, 3.6, -2.6) * ry(if s < 0.0 { PI } else { 0.0 }) * rz(flop),
                ));
            }
            for (i, (x, z)) in [(3.6, -5.4), (-3.6, -5.4), (3.6, 5.6), (-3.6, 5.6)]
                .into_iter()
                .enumerate()
            {
                let ph = w + if run > 0.3 {
                    if i < 2 {
                        0.0
                    } else {
                        PI * 0.8
                    }
                } else if i == 0 || i == 3 {
                    0.0
                } else {
                    PI
                };
                o.push((3, t(x, 6.0 + bob * 0.4, z) * rx(ph.sin() * 0.85 * a)));
            }
            o.push((
                4,
                b * t(0.0, 12.0, 8.6) * rz((c * 5.0).sin() * 0.25 * if m.tame { 2.2 } else { 1.0 }),
            ));
        }
        ECHASSIER => {
            let flee = m.st == St::Flee;
            let air = flee && !m.ground;
            let bob = (w * 2.0).cos() * 0.7 * a;
            let peck = if m.st == St::Graze {
                let p = (m.st_t * 0.55).fract();
                ease(p * 5.0) * ease((0.6 - p) * 5.0)
            } else {
                0.0
            };
            let b = t(0.0, 29.0 + bob, 0.0) * rx(if flee { -0.16 } else { 0.05 } - peck * 0.35);
            o.push((0, b));
            let nod = (w * 2.0).sin() * 0.13 * a;
            let n1 = b
                * t(0.0, 2.0, -6.0)
                * rx(-0.55 + nod - peck * 1.15 - if flee { 0.45 } else { 0.0 });
            o.push((1, n1));
            let look = (c * 0.27).sin().powi(3) * 0.9 * (1.0 - a) * (1.0 - peck);
            let n2 = n1
                * t(0.0, 10.5, 0.0)
                * ry(look)
                * rx(0.34 - nod - peck * 0.35 + if flee { 0.3 } else { 0.0 });
            o.push((2, n2));
            for s in [1.0f32, -1.0] {
                let open = if air {
                    1.45 + (clock * 9.0).sin() * 0.35
                } else if flee {
                    0.7 + (clock * 15.0).sin() * 0.45
                } else {
                    0.06 + 0.03 * (c * 1.5).sin()
                };
                o.push((3, b * t(4.4 * s, 4.0, -3.5) * rz(open * s)));
                let ph = w + if s > 0.0 { 0.0 } else { PI };
                let rest = if a < 0.1 && m.st == St::Idle && (s > 0.0) == (m.seed > 0.5) {
                    ease(m.st_t)
                } else {
                    0.0
                };
                let (th, kn) = if air {
                    (-0.7, 1.9)
                } else {
                    (
                        ph.sin() * 0.55 * a + rest * 0.9,
                        (ph.cos().max(0.0) * 0.9 * a) + rest * 2.0,
                    )
                };
                let hip = t(2.4 * s, 26.0 + bob, 1.0) * rx(th);
                o.push((4, hip));
                o.push((5, hip * t(0.0, -12.3, 0.0) * rx(-kn)));
            }
        }
        LAMPYRE => {
            let b = t(0.0, 2.0, 0.0) * rx(0.35);
            o.push((0, b));
            let f = (clock * 46.0 + m.seed * 9.0).sin() * 0.9 + 0.3;
            o.push((1, b * t(0.5, 1.5, -1.0) * rz(f)));
            o.push((1, b * t(-0.5, 1.5, -1.0) * ry(PI) * rz(f)));
        }
        ARGENTINE => {
            let sw = (w).sin();
            let out = !m.wet && m.a > 0.0;
            let b = t(0.0, 3.0, 0.0)
                * if out {
                    rz(PI / 2.0 + (clock * 14.0).sin() * 0.3)
                } else {
                    ry(sw * 0.16)
                };
            o.push((0, b));
            o.push((1, b * t(0.0, 0.0, 4.0) * ry(-sw * 0.6)));
        }
        RODEUR => {
            let st = if m.st == St::Strike { m.st_t } else { -1.0 };
            // armé puis abattu
            let (wind, slash) = if st >= 0.0 {
                (
                    ease(st / 0.34) * (1.0 - ease((st - 0.36) / 0.1)),
                    ease((st - 0.36) / 0.1) * (1.0 - ease((st - 0.6) / 0.35)),
                )
            } else {
                (0.0, 0.0)
            };
            let rush = m.st == St::Charge;
            let bob = (w * 2.0).sin().abs() * 1.3 * a;
            let lean = -0.30 - 0.22 * a - if rush { 0.25 } else { 0.0 } + wind * 0.45 - slash * 0.5;
            let hips = 20.0 - 1.6 * a - slash * 2.0;
            let b = t(0.0, hips + bob, 0.0)
                * rx(lean)
                * ry((w).sin() * 0.14 * a)
                * rz((c * 0.9).sin() * 0.04);
            o.push((0, b));
            let tw = if (c * 0.77).sin() > 0.93 {
                (c * 31.0).sin() * 0.35
            } else {
                0.0
            };
            o.push((
                1,
                b * t(0.0, 15.0, -1.5) * rz(tw + (c * 0.4).sin() * 0.16) * rx(-lean * 0.75),
            ));
            for s in [1.0f32, -1.0] {
                let ph = w + if s > 0.0 { PI } else { 0.0 };
                let sw = ph.sin() * 0.55 * a + (c * 1.1 + s).sin() * 0.06;
                let sh = b
                    * t(6.0 * s, 13.0, 0.0)
                    * rx(-lean * 0.8
                        + sw
                        + wind * 2.5
                        + slash * 0.9
                        + if rush { -0.9 } else { 0.0 })
                    * rz(s * (0.14 + wind * 0.35 - slash * 0.35));
                o.push((2, sh));
                o.push((
                    3,
                    sh * t(0.0, -11.5, 0.0)
                        * rx(0.32 + wind * 0.7 + slash * 0.2 + if rush { 0.7 } else { 0.0 }),
                ));
                let ph = w + if s > 0.0 { 0.0 } else { PI };
                let hip = t(2.4 * s, hips + bob, 0.0) * rx(0.22 + ph.sin() * 0.75 * a);
                o.push((4, hip));
                o.push((
                    5,
                    hip * t(0.0, -9.5, 0.0) * rx(-0.40 - (ph.cos().max(0.0)) * 0.9 * a),
                ));
            }
        }
        SOUFFLEUR => {
            let k = if m.st == St::Wind { ease(m.st_t) } else { 0.0 };
            let blow = if m.st == St::Back {
                (1.0 - m.st_t * 2.5).max(0.0)
            } else {
                0.0
            };
            let q = 1.0 + 0.32 * k - 0.24 * blow + 0.03 * (c * 2.0).sin();
            let shake = if k > 0.6 {
                (clock * 60.0).sin() * 0.03
            } else {
                0.0
            };
            let b = t(0.0, 9.0, 0.0)
                * rx(-0.12 * m.amp + k * 0.25 - blow * 0.35)
                * rz((c * 0.8).sin() * 0.08 + shake);
            o.push((0, b * sc(q, q * (1.0 + 0.04 * (c * 2.0).cos()), q)));
            o.push((
                1,
                b * t(0.0, -0.5, -6.0 * q)
                    * sc(
                        1.0 - 0.25 * k + 0.5 * blow,
                        1.0 - 0.25 * k + 0.5 * blow,
                        1.0 - 0.35 * k + 0.45 * blow,
                    ),
            ));
            o.push((2, b * t(0.0, -2.5, 0.0) * ry(c * 0.25) * sc(q, 1.0, q)));
            for i in 0..5 {
                let an = i as f32 * TAU / 5.0 + 0.4;
                let f = b
                    * t(an.cos() * 4.4, -6.2 * q, an.sin() * 4.4 + 1.0)
                    * rx(0.18 * (c * 1.7 + i as f32).sin() + 0.35 * m.amp)
                    * rz(0.18 * (c * 1.4 + i as f32 * 2.0).cos());
                o.push((3, f));
                o.push((
                    3,
                    f * t(0.0, -9.0, 0.0)
                        * rx(0.3 * (c * 1.7 + i as f32 - 0.9).sin() + 0.3 * m.amp)
                        * sc(0.8, 0.9, 0.8),
                ));
            }
        }
        _ => {
            let stun = m.st == St::Stun;
            let roll = if stun {
                ease(m.st_t / 0.35) * (1.0 - ease((m.st_t - 2.65) / 0.35))
            } else {
                0.0
            };
            let wind = if m.st == St::Wind {
                ease(m.st_t * 2.0)
            } else {
                0.0
            };
            let ch = m.st == St::Charge;
            let j = if wind > 0.0 {
                (clock * 50.0).sin() * 0.35
            } else {
                0.0
            };
            let b = t(
                j,
                0.6 + (w * 2.0).sin().abs() * 0.5 * a + roll * 15.0,
                wind * 2.5,
            ) * rz(roll * PI)
                * rx(if ch { -0.10 } else { 0.07 * wind });
            o.push((0, b));
            o.push((3, b));
            o.push((
                1,
                b * t(0.0, 6.0, -10.0)
                    * rx(if ch { -0.35 } else { -0.2 * wind } + 0.05 * (c * 1.4).sin()),
            ));
            for i in 0..6 {
                let s = if i % 2 == 0 { 1.0f32 } else { -1.0 };
                let ph = w * 1.6 + (i / 2) as f32 * 2.1 + if s > 0.0 { 0.0 } else { PI };
                let (sw, up) = if stun {
                    (
                        (clock * 13.0 + i as f32).sin() * 0.5,
                        (clock * 11.0 + i as f32 * 1.7).cos() * 0.35,
                    )
                } else {
                    (ph.sin() * 0.5 * a, ph.cos().max(0.0) * 0.4 * a)
                };
                o.push((
                    2,
                    b * t(6.4 * s, 5.0, (i / 2) as f32 * 6.2 - 5.4)
                        * ry(if s < 0.0 { PI } else { 0.0 })
                        * ry(sw * s)
                        * rz(up),
                ));
            }
        }
    }
    o
}

#[cfg(test)]
mod geo_tests {
    use super::pose;
    use crate::etat_partie::Meta;
    use crate::game::Game;
    use crate::geometrie_types::EInst;
    use crate::mobs::{
        body, Mob, Shot, St, ARGENTINE, ECHASSIER, LAMPYRE, MEDUSE, MOUTELLE, RAIE, RODEUR,
        SOUFFLEUR, STEP, VEILLEUR,
    };
    use glam::{DVec3, Vec3};

    fn partie_geo() -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 0);
        g.clock = 1.25;
        g.time = 12.5;
        g.mob_acc = STEP * 0.5;
        g.entites_pct = 100;
        g.mobs.clear();
        g.shots.clear();
        g
    }

    fn rigs_geo() -> Vec<Vec<usize>> {
        (0..16).map(|r| (r * 32..r * 32 + 32).collect()).collect()
    }

    fn mob_test(k: u8, p: DVec3, seed: f32) -> Mob {
        let mut m = Mob::new(k, p, seed);
        m.prev = p;
        m.yaw = 0.75;
        m.size = 1.1;
        m.hurt = 0.5;
        m.dead = 0.0;
        m.lift = 0.25;
        m.a = 0.4;
        m.walk = 1.2;
        m.amp = 0.8;
        m.ground = true;
        m.wet = true;
        m.st = St::Walk;
        m.st_t = 0.3;
        m.age = 2.0;
        m
    }

    fn resume_einst(e: &EInst) -> ([[f32; 4]; 3], [f32; 4], [f32; 4]) {
        (e.m, e.light, e.tint)
    }

    fn egaux(a: &[(usize, EInst)], b: &[(usize, EInst)]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|((ia, ea), (ib, eb))| ia == ib && resume_einst(ea) == resume_einst(eb))
    }

    #[test]
    fn pose_caracterisation_membres_et_determinisme() {
        let cas = [
            (MEDUSE, 8usize),
            (VEILLEUR, 7),
            (MOUTELLE, 9),
            (ECHASSIER, 9),
            (LAMPYRE, 3),
            (ARGENTINE, 2),
            (RODEUR, 10),
            (SOUFFLEUR, 13),
        ];
        for (k, attendu) in cas {
            let mut m = mob_test(k, DVec3::new(1.5, 2.25, 3.5), 0.25);
            m.st = match k {
                ECHASSIER => St::Flee,
                RODEUR => St::Strike,
                SOUFFLEUR => St::Wind,
                MOUTELLE => St::Graze,
                _ => St::Idle,
            };
            m.ground = k != ECHASSIER;
            m.wet = k == ARGENTINE;
            let a = pose(&m, 1.25);
            let b = pose(&m, 1.25);
            assert_eq!(a.len(), attendu, "membres de l'espèce {k}");
            assert!(body(k).1 > 0.0);
            assert_eq!(
                a.iter().map(|x| x.0).collect::<Vec<_>>(),
                b.iter().map(|x| x.0).collect::<Vec<_>>()
            );
            for (x, y) in a.iter().zip(&b) {
                assert_eq!(x.1.to_cols_array(), y.1.to_cols_array());
            }
            assert!(a
                .iter()
                .all(|(_, mat)| mat.to_cols_array().iter().all(|v| v.is_finite())));
        }
        let m = Mob::new(crate::mobs::CARAPIER, DVec3::new(1.0, 2.0, 3.0), 0.25);
        assert_eq!(pose(&m, 1.25).len(), 9);
        let mut m = mob_test(MOUTELLE, DVec3::new(1.5, 2.25, 3.5), 0.25);
        m.st = St::Graze;
        m.st_t = 0.25;
        let p = pose(&m, 1.25);
        assert_eq!(p.len(), 9);
        assert_eq!(p[0].0, 0);
        assert_eq!(p[8].0, 4);
        assert_eq!(
            p[0].1.to_cols_array(),
            [
                1.0131853,
                0.037749615,
                0.0017604806,
                0.0,
                -0.037790645,
                1.0120853,
                0.047199327,
                0.0,
                0.0,
                -0.04658509,
                0.9989143,
                0.0,
                0.018636465,
                0.031285763,
                -0.02327636,
                1.0,
            ]
        );
    }

    #[test]
    fn mob_geo_caracterisation_positions_et_instances() {
        let mut g = partie_geo();
        let mut m = mob_test(MOUTELLE, DVec3::new(10.0, 101.0, 10.0), 0.25);
        m.prev = DVec3::new(9.5, 101.0, 10.0);
        g.mobs.push(m);
        g.shots.push(Shot {
            p: DVec3::new(12.0, 102.0, 10.0),
            v: Vec3::ZERO,
            life: 0.5,
        });
        let avant = (
            g.mobs[0].p,
            g.mobs[0].prev,
            g.mobs[0].yaw,
            g.mobs[0].lift,
            g.mobs[0].st_t,
            g.clock,
            g.time,
            g.mob_acc,
            g.shots[0].p,
            g.meta.seed,
        );
        let cam = DVec3::new(8.0, 101.0, 8.0);
        let rigs = rigs_geo();
        let mut out = vec![];
        g.mob_geo(&rigs, cam, &mut out);
        let mut out2 = vec![];
        g.mob_geo(&rigs, cam, &mut out2);
        assert!(egaux(&out, &out2), "déterminisme et lecture seule");
        assert_eq!(out.len(), 100, "9 membres + 1 trait + 90 raies");
        assert_eq!(out[0].0, rigs[MOUTELLE as usize][0]);
        assert_eq!(
            resume_einst(&out[0].1),
            (
                [
                    [0.81679, 0.0049740877, 0.74898857, 1.747547],
                    [0.041524578, 1.1132939, -0.0512436, -0.21558566],
                    [-0.75827205, 0.06632427, 0.8039839, 1.9672922],
                ],
                [0.0, 0.0, 0.0, 1.0],
                [1.0, 0.16, 0.12, 0.3],
            )
        );
        assert_eq!(out[8].0, rigs[MOUTELLE as usize][4]);
        assert_eq!(out[9].0, rigs[LAMPYRE as usize][0]);
        assert_eq!(
            resume_einst(&out[9].1),
            (
                [
                    [-0.054806907, 0.0, -0.2541578, 4.0],
                    [0.0, 0.26, 0.0, 1.0],
                    [0.2541578, 0.0, -0.054806907, 2.0],
                ],
                [0.0, 0.0, 0.0, 1.0],
                [0.2, 0.12, 0.4, 1.0],
            )
        );
        assert_eq!(out[10].0, rigs[RAIE as usize][0]);
        assert_eq!(out[10].1.tint, [1.0, 1.0, 1.0, 0.0]);
        assert_eq!(out.last().unwrap().0, rigs[RAIE as usize][4]);
        let apres = (
            g.mobs[0].p,
            g.mobs[0].prev,
            g.mobs[0].yaw,
            g.mobs[0].lift,
            g.mobs[0].st_t,
            g.clock,
            g.time,
            g.mob_acc,
            g.shots[0].p,
            g.meta.seed,
        );
        assert_eq!(apres, avant, "mob_geo ne modifie pas la simulation");
    }

    #[test]
    fn mob_geo_limites_et_interpolation() {
        let rigs = rigs_geo();
        let cam = DVec3::new(8.0, 101.0, 8.0);
        let mut g = partie_geo();
        g.mobs
            .push(mob_test(MOUTELLE, DVec3::new(10.0, 101.0, 10.0), 0.25));
        let mut loin = vec![];
        g.mob_geo(&rigs, DVec3::new(300.0, 300.0, 300.0), &mut loin);
        assert_eq!(loin.len(), 90, "seules les raies restent au-delà de dmax");
        assert!(loin
            .iter()
            .all(|(r, _)| *r >= rigs[RAIE as usize][0] && *r < rigs[RAIE as usize][0] + 32));

        let run = |acc: f32| {
            let mut g = partie_geo();
            let mut m = mob_test(MOUTELLE, DVec3::new(10.0, 101.0, 10.0), 0.25);
            m.prev = DVec3::new(6.0, 101.0, 10.0);
            g.mobs.push(m);
            g.mob_acc = acc;
            let mut out = vec![];
            g.mob_geo(&rigs, cam, &mut out);
            out
        };
        let neg = run(-5.0 * STEP);
        let zero = run(0.0);
        let step = run(STEP);
        let big = run(5.0 * STEP);
        assert!(egaux(&neg, &zero), "mob_acc négatif borné à 0");
        assert!(egaux(&big, &step), "mob_acc fort borné à 1");
        assert_ne!(
            zero[0].1.m, step[0].1.m,
            "l'interpolation déplace le membre"
        );
        assert_eq!(zero[0].1.m[0][3], -2.002453);
        assert_eq!(step[0].1.m[0][3], 1.997547);
    }
}
