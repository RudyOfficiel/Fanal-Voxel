//! Géométrie d'objets : cubes texturés et conversion des maillages (CPU uniquement).
use crate::blocks::*;
use crate::geometrie_types::EV;
use crate::mesh::{self, face_corners, MeshOut, DV};
use glam::Vec3;

pub const FLAT: u32 = 1000;
pub const LUM: u32 = 1001;

fn normal(i: usize) -> [f32; 3] {
    const S: f32 = std::f32::consts::FRAC_1_SQRT_2;
    [
        [1., 0., 0.],
        [-1., 0., 0.],
        [0., 1., 0.],
        [0., -1., 0.],
        [0., 0., 1.],
        [0., 0., -1.],
        [S, 0., S],
        [S, 0., -S],
        [0., S, S],
        [-S, S, 0.],
        [0., S, -S],
        [S, S, 0.],
        [0., -S, S],
        [-S, -S, 0.],
        [0., -S, -S],
        [S, -S, 0.],
    ][i & 15]
}
pub fn n8(n: [f32; 3]) -> [i8; 4] {
    [
        (n[0] * 127.0) as i8,
        (n[1] * 127.0) as i8,
        (n[2] * 127.0) as i8,
        0,
    ]
}
fn tri(q: [EV; 4], out: &mut Vec<EV>) {
    out.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
}
/// Décode un maillage de section en sommets simples, décalés de `off`.
pub fn to_ev(m: &MeshOut, off: Vec3) -> Vec<EV> {
    let mut out = vec![];
    for q in m.quads.iter().chain(&m.cut).chain(&m.phase) {
        let x = q[0];
        let face = (x >> 15 & 7) as usize;
        let (w, h) = (((x >> 18 & 31) + 1) as f32, ((x >> 23 & 31) + 1) as f32);
        let o = Vec3::new((x & 31) as f32, (x >> 5 & 31) as f32, (x >> 10 & 31) as f32) + off;
        let size = match face / 2 {
            0 => Vec3::new(1.0, h, w),
            1 => Vec3::new(w, 1.0, h),
            _ => Vec3::new(w, h, 1.0),
        };
        let ao = |c: [u8; 3]| {
            // coin -> indice d'occlusion (boucle 00,10,11,01 sur les axes du plan)
            let (a, b) = match face / 2 {
                0 => (c[2], c[1]),
                1 => (c[0], c[2]),
                _ => (c[0], c[1]),
            };
            let k = match (a, b) {
                (0, 0) => 0,
                (1, 0) => 1,
                (1, 1) => 2,
                _ => 3,
            };
            0.52 + 0.16 * (q[1] >> (10 + k * 2) & 3) as f32
        };
        let v = face_corners(face).map(|c| {
            let p = o + Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) * size;
            let l = p - o;
            let uv = match face {
                0 => [-l.z, -l.y],
                1 => [l.z, -l.y],
                2 => [l.x, l.z],
                3 => [l.x, -l.z],
                4 => [l.x, -l.y],
                _ => [-l.x, -l.y],
            };
            let k = (ao(c) * 255.0) as u8;
            EV {
                p: p.into(),
                n: n8(normal(face)),
                uv,
                col: [k, k, k, 0],
                tex: q[1] & 1023,
            }
        });
        tri(v, &mut out);
    }
    let mut dv = |l: &[DV]| {
        for q in l.as_chunks::<4>().0 {
            let v = [q[0], q[1], q[2], q[3]].map(|d| {
                let p = Vec3::new(d.p[0] as f32, d.p[1] as f32, d.p[2] as f32) / 512.0 - 4.0 + off;
                EV {
                    p: p.into(),
                    n: n8(normal(d.n as usize & 15)),
                    uv: [d.uv[0] as f32 / 32.0, d.uv[1] as f32 / 32.0],
                    col: [d.ao, d.ao, d.ao, 0],
                    tex: d.tex as u32,
                }
            });
            tri(v, &mut out);
        }
    };
    dv(&m.detail);
    dv(&m.water);
    out
}
/// Modèle d'un bloc seul, centré sur l'origine.
pub fn block(s: State) -> Vec<EV> {
    let m = mesh::build_small(&|x, y, z| (if (x, y, z) == (1, 1, 1) { s } else { 0 }, 0xFFFF));
    to_ev(&m, Vec3::splat(-1.5))
}
/// Boîte unie colorée.
pub fn cuboid(a: Vec3, b: Vec3, col: [u8; 4], tex: u32, out: &mut Vec<EV>) {
    for f in 0..6 {
        let v = face_corners(f).map(|c| {
            let p = [
                if c[0] == 1 { b.x } else { a.x },
                if c[1] == 1 { b.y } else { a.y },
                if c[2] == 1 { b.z } else { a.z },
            ];
            EV {
                p,
                n: n8(normal(f)),
                uv: [0.0; 2],
                col,
                tex,
            }
        });
        tri(v, out);
    }
}
/// Plaque texturée épaisse (plantes, lingots...) : la texture 32x32 extrudée.
pub fn extrude(px: &dyn Fn(i32, i32) -> Option<[u8; 3]>, n: i32, lum: bool) -> Vec<EV> {
    let mut out = vec![];
    let s = 1.0 / n as f32;
    let t = s * 0.5;
    for y in 0..n {
        for x in 0..n {
            let Some(c) = px(x, y) else { continue };
            let a = Vec3::new(x as f32 * s - 0.5, 0.5 - (y + 1) as f32 * s, -t);
            let b = a + Vec3::new(s, s, 2.0 * t);
            for f in 0..6 {
                let nb = [(1, 0), (-1, 0), (0, -1), (0, 1), (9, 9), (9, 9)][f];
                if nb != (9, 9)
                    && (0..n).contains(&(x + nb.0))
                    && (0..n).contains(&(y + nb.1))
                    && px(x + nb.0, y + nb.1).is_some()
                {
                    continue;
                }
                let v = face_corners(f).map(|k| {
                    let p = [
                        if k[0] == 1 { b.x } else { a.x },
                        if k[1] == 1 { b.y } else { a.y },
                        if k[2] == 1 { b.z } else { a.z },
                    ];
                    EV {
                        p,
                        n: n8(normal(f)),
                        uv: [0.0; 2],
                        col: [c[0], c[1], c[2], if lum { 120 } else { 0 }],
                        tex: FLAT,
                    }
                });
                tri(v, &mut out);
            }
        }
    }
    out
}
