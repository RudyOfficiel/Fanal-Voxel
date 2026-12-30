//! Icônes logicielles d'objets (lot P3.1-H0) : trace d'un modèle en image RGBA.
//!
//! Extrait de `models` pour que la géométrie CPU de `models` ne dépende plus des
//! textures (`fanal-render`). Seul le client affiche ces icônes.
use fanal::blocks::tx;
use fanal::geometrie_types::EV;
use fanal::models::{FLAT, LUM};
use fanal_render::textures;
use glam::{Mat3, Vec3};

/// Trace un modèle en icône `n`x`n` RGBA (sur-échantillonnage 3x, z-buffer).
pub fn icon(v: &[EV], n: usize, rot: Mat3, scale: f32, off: Vec3) -> Vec<u8> {
    const SS: usize = 3;
    let w = n * SS;
    let mut col = vec![[0.0f32; 4]; w * w];
    let mut z = vec![f32::MIN; w * w];
    let sun = Vec3::new(0.35, 0.8, 0.55).normalize();
    for t in v.as_chunks::<3>().0 {
        let p: Vec<Vec3> = t
            .iter()
            .map(|e| (rot * (Vec3::from(e.p) + off)) * scale)
            .collect();
        let s: Vec<(f32, f32)> = p
            .iter()
            .map(|p| ((p.x + 0.5) * w as f32, (0.5 - p.y) * w as f32))
            .collect();
        let area = (s[1].0 - s[0].0) * (s[2].1 - s[0].1) - (s[2].0 - s[0].0) * (s[1].1 - s[0].1);
        if area.abs() < 1e-6 {
            continue;
        }
        let nn = rot * Vec3::new(t[0].n[0] as f32, t[0].n[1] as f32, t[0].n[2] as f32) / 127.0;
        let lum = 0.55 + 0.45 * nn.dot(sun).max(0.0) + 0.12 * nn.y;
        let x0 = s.iter().fold(f32::MAX, |a, b| a.min(b.0)).floor().max(0.0) as usize;
        let x1 = (s.iter().fold(0.0f32, |a, b| a.max(b.0)).ceil().max(0.0) as usize).min(w);
        let y0 = s.iter().fold(f32::MAX, |a, b| a.min(b.1)).floor().max(0.0) as usize;
        let y1 = (s.iter().fold(0.0f32, |a, b| a.max(b.1)).ceil().max(0.0) as usize).min(w);
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let e = |a: (f32, f32), b: (f32, f32)| {
                    ((b.0 - a.0) * (py - a.1) - (px - a.0) * (b.1 - a.1)) / area
                };
                let (k2, k0, k1) = (e(s[0], s[1]), e(s[1], s[2]), e(s[2], s[0]));
                if k0 < 0.0 || k1 < 0.0 || k2 < 0.0 {
                    continue;
                }
                let d = p[0].z * k0 + p[1].z * k1 + p[2].z * k2;
                let i = y * w + x;
                if d <= z[i] {
                    continue;
                }
                let tex = t[0].tex;
                let vc: [f32; 3] = std::array::from_fn(|j| {
                    (t[0].col[j] as f32 * k0 + t[1].col[j] as f32 * k1 + t[2].col[j] as f32 * k2)
                        / 255.0
                });
                let mut c = if tex < FLAT {
                    let u = t[0].uv[0] * k0 + t[1].uv[0] * k1 + t[2].uv[0] * k2;
                    let vv = t[0].uv[1] * k0 + t[1].uv[1] * k1 + t[2].uv[1] * k2;
                    let mut q = textures::texel(
                        tex as u16,
                        (u * 32.0).floor() as i32,
                        (vv * 32.0).floor() as i32,
                    );
                    if tex == tx::HERBE_H as u32
                        || tex == tx::HERBE_C as u32
                        || tex == tx::HERBES as u32
                        || tex == tx::FOUGERE as u32
                    {
                        if q[3] > 0.5 {
                            q = [q[0] * 0.62, q[1] * 0.74, q[2] * 0.38, 1.0];
                        } else if tex < tx::HERBES as u32 {
                            q[3] = 1.0;
                        }
                    }
                    if q[3] < 0.1 {
                        continue;
                    }
                    [
                        q[0] * vc[0],
                        q[1] * vc[1],
                        q[2] * vc[2],
                        if q[3] < 0.9 { 0.55 } else { 1.0 },
                    ]
                } else {
                    [vc[0], vc[1], vc[2], 1.0]
                };
                let l = if tex == LUM { 1.1 } else { lum };
                for k in c.iter_mut().take(3) {
                    *k = (*k * l).min(1.0);
                }
                z[i] = d;
                col[i] = c;
            }
        }
    }
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let mut a = [0.0f32; 4];
            for j in 0..SS {
                for i in 0..SS {
                    let c = col[(y * SS + j) * w + x * SS + i];
                    for k in 0..3 {
                        a[k] += c[k] * c[3];
                    }
                    a[3] += c[3];
                }
            }
            let o = (y * n + x) * 4;
            for k in 0..3 {
                out[o + k] = if a[3] > 0.0 {
                    (a[k] / a[3] * 255.0) as u8
                } else {
                    0
                };
            }
            out[o + 3] = (a[3] / (SS * SS) as f32 * 255.0) as u8;
        }
    }
    out
}

pub fn iso() -> Mat3 {
    Mat3::from_rotation_x(0.52) * Mat3::from_rotation_y(-0.785)
}
