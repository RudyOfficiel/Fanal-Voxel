//! Géométrie neutre des aéronefs et des avatars.
//!
//! Extraite de `nef.rs` (P3.1-E4-D) : maillage des nefs et avatars joueurs,
//! sans `Renderer`, `Frame` ni `Camera`. Les méthodes restent sur `Nef`/`Game`.
use crate::game::Game;
use crate::geometrie_types::{EInst, EV};
use crate::joueur::Joueur;
use crate::mesh;
use crate::models;
use crate::nef::Nef;
use crate::reseau::RoleJeu;
use glam::{DVec3, IVec3, Mat4, Vec3, Vec4};

impl Nef {
    pub(crate) fn mesh(&self) -> Vec<EV> {
        let mut v = vec![];
        let mut z = self.lo.z;
        while z < self.hi.z {
            let mut y = self.lo.y;
            while y < self.hi.y {
                let mut x = self.lo.x;
                while x < self.hi.x {
                    let o = IVec3::new(x, y, z);
                    let m = mesh::build_small(&|a, b, c| {
                        (
                            self.map
                                .get(&(o + IVec3::new(a, b, c)))
                                .copied()
                                .unwrap_or(0),
                            0xFFFF,
                        )
                    });
                    v.extend(models::to_ev(&m, o.as_vec3()));
                    x += 32;
                }
                y += 32;
            }
            z += 32;
        }
        v
    }
}

impl Game {
    /// Le joueur local, visible quand la caméra recule ou en mode photo.
    pub fn gardien_geo(
        &self,
        rigs: &[Vec<usize>],
        cam: DVec3,
        out: &mut Vec<(usize, EInst)>,
    ) -> Option<Mat4> {
        if !self.outside && self.oeil.is_none() {
            return None;
        }
        self.avatar_geo(&self.joueurs[self.local], rigs, cam, out)
    }
    /// Avatars des autres joueurs : l'hôte voit les invités, l'invité voit l'hôte.
    pub fn joueurs_geo(&self, rigs: &[Vec<usize>], cam: DVec3, out: &mut Vec<(usize, EInst)>) {
        for (i, j) in self.joueurs.iter().enumerate() {
            if i == self.local || !self.actif(i) {
                continue;
            }
            let a = if self.role == RoleJeu::Invite {
                1.0
            } else {
                self.alpha as f64
            };
            let p = j.pl.prev.lerp(j.pl.pos, a) + DVec3::Y * j.pl.smooth_y as f64;
            if (p - cam).length() > 110.0 * self.entites_pct as f64 / 100.0 {
                continue;
            }
            let _ = self.avatar_geo(j, rigs, cam, out);
        }
    }
    fn avatar_geo(
        &self,
        j: &Joueur,
        rigs: &[Vec<usize>],
        cam: DVec3,
        out: &mut Vec<(usize, EInst)>,
    ) -> Option<Mat4> {
        let a = if self.role == RoleJeu::Invite {
            1.0
        } else {
            self.alpha as f64
        };
        let p = j.pl.prev.lerp(j.pl.pos, a) + DVec3::Y * j.pl.smooth_y as f64;
        let t = |x: f32, y: f32, z: f32| Mat4::from_translation(Vec3::new(x, y, z) / 16.0);
        let rx = Mat4::from_rotation_x;
        let root = Mat4::from_translation((p - cam).as_vec3()) * Mat4::from_rotation_y(j.pl.yaw);
        let (w, a) = (j.pl.bob * 1.0, j.pl.bob_amt.min(1.0));
        let c = self.clock;
        let sn = j.pl.sneak;
        let main = j.inv[j.sel.min(8)];
        let hip = 10.0 - 2.0 * sn;
        let b = root
            * t(0.0, hip - 10.0 + (w * 2.0).cos().abs() * 0.5 * a, 0.0)
            * t(0.0, 10.0, 0.0)
            * rx(-0.10 * a - 0.35 * sn)
            * t(0.0, -10.0, 0.0);
        let r = &rigs[crate::sculpt::GARDIEN];
        let mut put = |k: usize, m: Mat4| out.push((r[k], self.inst(m, p + DVec3::Y, Vec4::ZERO)));
        put(0, b);
        put(1, b * t(0.0, 23.0, 0.0) * rx(j.pl.pitch * 0.6));
        let sw = w.sin() * 0.7 * a;
        let helm = j.helm.is_some();
        let hit = if j.swing > 0.0 {
            ((1.0 - j.swing) * std::f32::consts::PI).sin() * 1.6
        } else {
            0.0
        };
        let bras = b
            * t(5.4, 22.5, 0.0)
            * rx(if helm {
                1.1
            } else {
                sw + hit + if main.empty() { 0.0 } else { 0.35 }
            });
        put(2, bras);
        let l = b
            * t(-5.4, 22.5, 0.0)
            * rx(if helm {
                1.1
            } else if j.lit && !j.equipped[1].empty() {
                0.95 + 0.04 * (c * 2.0).sin()
            } else {
                -sw
            });
        put(2, l);
        if j.lit && !j.equipped[1].empty() {
            put(
                4,
                l * t(0.0, -9.5, -0.5) * rx(-0.95 + 0.08 * (c * 3.1).sin() + 0.2 * sw),
            );
        }
        if j.bord.is_some() {
            // assis, les mains aux rames
            put(3, b * t(2.1, 10.0, 0.0) * rx(1.45));
            put(3, b * t(-2.1, 10.0, 0.0) * rx(1.45));
            return None;
        }
        let ls = w.sin() * 0.75 * a;
        put(3, root * t(2.1, hip, 0.0) * rx(ls));
        put(3, root * t(-2.1, hip, 0.0) * rx(-ls));
        (!main.empty()).then(|| bras * t(0.0, -10.0, 0.0))
    }
}

#[cfg(test)]
mod geo_tests {
    use super::*;
    use crate::etat_partie::Meta;
    use crate::items::Stack;
    use crate::joueur::Joueur;
    use crate::reseau::RoleJeu;

    fn partie_geo() -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 0);
        g.clock = 1.25;
        g.alpha = 0.5;
        g.entites_pct = 100;
        g.outside = true;
        g.oeil = None;
        g.role = RoleJeu::Solo;
        g
    }

    fn rigs_geo() -> Vec<Vec<usize>> {
        (0..32).map(|r| (r * 32..r * 32 + 32).collect()).collect()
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

    fn resume_ev(v: &EV) -> ([f32; 3], [i8; 4], [f32; 2], [u8; 4], u32) {
        (v.p, v.n, v.uv, v.col, v.tex)
    }

    #[test]
    fn nef_mesh_caracterisation_et_determinisme() {
        let mut g = partie_geo();
        g.demo_nef(DVec3::new(8.0, 100.0, 8.0), 0, Vec3::ZERO);
        let n = &g.nefs[0];
        let (lo, hi, nb) = (n.lo, n.hi, n.map.len());
        let v1 = n.mesh();
        let v2 = n.mesh();
        assert_eq!(v1.len(), 5280);
        assert_eq!(v1.len() % 6, 0);
        assert_eq!(
            resume_ev(&v1[0]),
            (
                [-2.0, 4.0, -3.0],
                [127, 0, 0, 0],
                [-1.0, -0.0],
                [214, 214, 214, 0],
                46
            )
        );
        assert_eq!(
            resume_ev(v1.last().unwrap()),
            (
                [1.0, 2.0, 6.0],
                [0, 0, -127, 0],
                [0.0, 0.0],
                [188, 188, 188, 0],
                43
            )
        );
        assert_eq!(
            (lo, hi, nb),
            (IVec3::new(-4, -3, -9), IVec3::new(5, 13, 8), 418)
        );
        assert_eq!(v1.len(), v2.len());
        for (a, b) in v1.iter().zip(&v2) {
            assert_eq!(resume_ev(a), resume_ev(b));
        }
        assert!(v1.iter().all(|v| v.p.iter().all(|x| x.is_finite())));
        assert_eq!((n.lo, n.hi, n.map.len()), (lo, hi, nb));
    }

    #[test]
    fn avatars_caracterisation_et_limites() {
        let mut g = partie_geo();
        let rigs = rigs_geo();
        let cam = DVec3::new(8.0, 101.0, 8.0);
        let local = g.local;
        {
            let j = &mut g.joueurs[local];
            j.pl.pos = DVec3::new(8.5, 100.0, 8.5);
            j.pl.prev = j.pl.pos;
            j.pl.yaw = 0.5;
            j.pl.pitch = 0.1;
            j.pl.bob = 0.25;
            j.pl.bob_amt = 0.5;
            j.pl.sneak = 0.0;
            j.inv[0] = Stack::new(crate::blocks::TERRE as u16, 1);
            j.sel = 0;
            j.lit = true;
            j.helm = None;
            j.bord = None;
            j.swing = 0.0;
        }
        let avant = (
            g.clock,
            g.alpha,
            g.entites_pct,
            g.outside,
            g.oeil,
            g.joueurs[local].pl.pos,
            g.joueurs[local].pl.yaw,
            g.joueurs[local].inv[0],
        );
        let mut out = vec![];
        let ret = g.gardien_geo(&rigs, cam, &mut out);
        let mut out2 = vec![];
        let ret2 = g.gardien_geo(&rigs, cam, &mut out2);
        assert!(ret.is_some());
        assert_eq!(ret, ret2);
        assert!(egaux(&out, &out2));
        assert_eq!(out.len(), 6);
        assert_eq!(out[0].0, rigs[crate::sculpt::GARDIEN][0]);
        assert_eq!(
            resume_einst(&out[0].1),
            (
                [
                    [0.87758255, -0.02396129, 0.4788264, 0.5149758],
                    [0.0, 0.99875027, 0.04997917, -0.9855067],
                    [-0.47942555, -0.043860845, 0.8764858, 0.527413],
                ],
                [0.0, 0.0, 0.0, 1.0],
                [1.0, 1.0, 1.0, 0.0],
            )
        );
        assert_eq!(
            ret.unwrap().to_cols_array(),
            [
                0.87758255,
                0.0,
                -0.47942555,
                0.0,
                0.18075953,
                0.9261996,
                0.3308781,
                0.0,
                0.44404376,
                -0.37703356,
                0.8128166,
                0.0,
                0.6644896,
                -0.15988886,
                0.09712875,
                1.0,
            ]
        );
        g.outside = false;
        g.oeil = None;
        let mut vide = vec![];
        assert!(g.gardien_geo(&rigs, cam, &mut vide).is_none());
        assert!(vide.is_empty());
        g.oeil = Some((cam, 0.0, 0.0));
        let mut photo = vec![];
        assert!(g.gardien_geo(&rigs, cam, &mut photo).is_some());
        assert!(!photo.is_empty());
        g.outside = true;
        g.oeil = None;

        let mut j2 = Joueur::nouveau(DVec3::new(9.5, 100.0, 9.5), false);
        j2.pl.prev = j2.pl.pos;
        j2.pl.yaw = -0.25;
        j2.pl.pitch = -0.1;
        j2.pl.bob = 0.1;
        j2.pl.bob_amt = 0.2;
        let mut attendu = vec![];
        g.joueurs.push(j2);
        g.absents.push(false);
        let _ = g.avatar_geo(&g.joueurs[1], &rigs, cam, &mut attendu);
        let mut joueurs = vec![];
        g.joueurs_geo(&rigs, cam, &mut joueurs);
        let mut joueurs2 = vec![];
        g.joueurs_geo(&rigs, cam, &mut joueurs2);
        assert_eq!(joueurs.len(), 6);
        assert_eq!(attendu.len(), 6);
        assert_eq!(joueurs[0].0, rigs[crate::sculpt::GARDIEN][0]);
        assert!(egaux(&joueurs, &attendu));
        assert!(egaux(&joueurs, &joueurs2));
        assert_eq!(
            (
                g.clock,
                g.alpha,
                g.entites_pct,
                g.outside,
                g.oeil,
                g.joueurs[local].pl.pos,
                g.joueurs[local].pl.yaw,
                g.joueurs[local].inv[0],
            ),
            avant,
            "la géométrie des avatars ne modifie pas la simulation"
        );
    }
}
