//! Géométrie de la météo : filets de pluie, flocons et éclairs.
//!
//! Extraite de `meteo.rs` au lot P3.1-E4-B : construction de sommets `EV`
//! uniquement, sans mutation de l'état de jeu, du RNG ni du monde.
use crate::env;
use crate::game::Game;
use crate::gen::H;
use crate::geometrie_types::EV;
use crate::meteo::N;
use crate::models::{self, LUM};
use crate::noise::{hash3, unit};
use glam::{DVec3, Vec3};

impl Game {
    /// Filets de pluie, flocons et éclairs.
    pub fn meteo_geo(&self, cam: DVec3, out: &mut Vec<EV>) {
        let y = &self.sky;
        let sk = env::sky(self.time);
        let l = ((sk.amb.y * 0.75 + 0.035) * (1.0 + 2.0 * y.flash))
            .sqrt()
            .min(1.0);
        let t = self.clock as f64;
        let wrap = |v: f64, c: f64, s: f64| c + (v - c + s * 0.5).rem_euclid(s) - s * 0.5;
        let mut quad = |a: Vec3, b: Vec3, w: f32, c: [f32; 3]| {
            let side = (b - a).cross(a + b).normalize_or(Vec3::X) * w;
            let k = c.map(|v| (v.min(1.0) * 255.0) as u8);
            let v = [a - side, a + side, b + side, b - side].map(|p| EV {
                p: p.into(),
                n: [0, 127, 0, 0],
                uv: [0.0; 2],
                col: [k[0], k[1], k[2], 0],
                tex: LUM,
            });
            out.extend([v[0], v[1], v[2], v[0], v[2], v[3]]);
        };
        if y.rain > 0.02 && !self.pl.eye_water {
            let slant = Vec3::new(0.10 + 0.12 * y.storm, -1.0, 0.05);
            for i in 0..(2800.0 * y.rain) as i32 {
                let h = |k: i32| unit(hash3(91, i, k, 3)) as f64;
                let sp = 19.0 + 5.0 * h(3);
                // deux couronnes : un rideau proche et dense, un autre jusqu'au loin
                let e = if i % 5 < 2 { 15.0 } else { N as f64 - 4.0 };
                let py = wrap(h(1) * 26.0 - t * sp, cam.y + 3.0, 26.0);
                let px = wrap(h(0) * e, cam.x, e);
                let pz = wrap(h(2) * e, cam.z, e);
                let top = self
                    .top_at(px.floor() as i32, pz.floor() as i32)
                    .unwrap_or(H);
                if py < top as f64 + 1.0 {
                    continue;
                }
                let a = Vec3::new(
                    (px - cam.x) as f32,
                    (py - cam.y) as f32,
                    (pz - cam.z) as f32,
                );
                let d = a.length();
                if d < 0.7 {
                    continue;
                }
                let len = 0.55 + 0.35 * h(4) as f32;
                quad(
                    a,
                    a - slant * len,
                    (0.0055f32).max(d * 0.0007),
                    [l * 0.72, l * 0.82, l * 0.94],
                );
            }
        }
        if y.snow > 0.02 && !self.pl.eye_water {
            for i in 0..(2200.0 * y.snow) as i32 {
                let h = |k: i32| unit(hash3(92, i, k, 3)) as f64;
                let sp = 1.5 + 1.1 * h(3);
                let sw = (t * (0.7 + h(4)) + h(5) * std::f64::consts::TAU).sin() * 0.45;
                let py = wrap(h(1) * 26.0 - t * sp, cam.y + 2.0, 26.0);
                let px = wrap(h(0) * 40.0 + t * 0.7 + sw, cam.x, 40.0);
                let pz = wrap(h(2) * 40.0 + t * 0.4, cam.z, 40.0);
                let top = self
                    .top_at(px.floor() as i32, pz.floor() as i32)
                    .unwrap_or(H);
                if py < top as f64 + 1.0 {
                    continue;
                }
                let a = Vec3::new(
                    (px - cam.x) as f32,
                    (py - cam.y) as f32,
                    (pz - cam.z) as f32,
                );
                let s = (0.018 + 0.016 * h(6) as f32).max(a.length() * 0.0011);
                quad(a, a + Vec3::Y * s * 2.0, s, [l, l, l]);
            }
        }
        if let Some((p, seed, life)) = y.bolt() {
            // ligne brisée du nuage au sol, avec deux rameaux
            let r = |i: i32, k: i32| unit(hash3(seed, i, k, 8)) - 0.5;
            let base = (p - cam).as_vec3();
            let n = 16;
            let pt = |i: i32| {
                base + Vec3::new(r(i, 0) * 9.0, 110.0 * i as f32 / n as f32, r(i, 1) * 9.0)
                    * if i == 0 { 0.0 } else { 1.0 }
            };
            let on = if (life * 24.0) as i32 % 3 == 1 {
                0.35
            } else {
                1.0
            };
            let w = (0.16f32).max(base.length() * 0.0016) * on;
            for i in 0..n {
                quad(pt(i), pt(i + 1), w, [1.0, 1.0, 1.0]);
                if i % 5 == 3 {
                    let mut a = pt(i);
                    for k in 0..4 {
                        let b = a + Vec3::new(
                            r(i, 10 + k) * 14.0,
                            -5.0 - 3.0 * k as f32,
                            r(i, 20 + k) * 14.0,
                        );
                        quad(a, b, w * 0.5, [0.85, 0.9, 1.0]);
                        a = b;
                    }
                }
            }
        }
        let _ = models::FLAT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn partie_geo() -> Game {
        let meta = crate::etat_partie::Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 0);
        g.time = env::DAY * 0.5;
        g.clock = 1.25;
        g.sky = Default::default();
        g
    }

    fn cam_geo() -> DVec3 {
        // Au-dessus de H (256) : sans colonne chargée, top_at rend H et les
        // gouttes deviennent visibles ; le test reste sans monde ni disque.
        DVec3::new(8.0, 300.0, 8.0)
    }

    type ResumeEv = ([f32; 3], [i8; 4], [f32; 2], [u8; 4], u32);

    fn resume_ev(v: &EV) -> ResumeEv {
        (v.p, v.n, v.uv, v.col, v.tex)
    }

    fn resume_tout(out: &[EV]) -> Vec<ResumeEv> {
        out.iter().map(resume_ev).collect()
    }

    fn p_proche(p: [f32; 3], attendu: [f32; 3]) -> bool {
        // Tolérance documentée : 1e-3 sur des positions f32 de l'ordre de 10^2.
        p.iter().zip(attendu).all(|(a, b)| (*a - b).abs() < 1e-3)
    }

    fn verifie_attributs(out: &[EV]) {
        for v in out {
            assert_eq!(v.n, [0, 127, 0, 0]);
            assert_eq!(v.uv, [0.0, 0.0]);
            assert_eq!(v.tex, crate::models::LUM);
            assert_eq!(v.col[3], 0);
            assert!(v.p.iter().all(|x| x.is_finite()));
        }
    }

    fn verifie_quads(out: &[EV]) {
        assert_eq!(out.len() % 6, 0, "2 triangles par quad");
        for q in out.as_chunks::<6>().0 {
            // Triangles [v0, v1, v2] et [v0, v2, v3].
            assert_eq!(resume_ev(&q[0]), resume_ev(&q[3]));
            assert_eq!(resume_ev(&q[2]), resume_ev(&q[4]));
        }
    }

    /// Ciel dégagé, seuils stricts et absence de top chargé.
    #[test]
    fn meteo_geo_ciel_degage_et_seuils() {
        let cam = cam_geo();
        let mut g = partie_geo();
        let mut out = vec![];

        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty(), "ciel dégagé : {} sommets", out.len());

        g.pl.eye_water = true;
        g.sky.rain = 1.0;
        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty(), "sous l'eau, pas de pluie");
        g.pl.eye_water = false;

        // Le seuil est strict : 0.02 est éliminé, 0.021 produit des quads.
        g.sky.rain = 0.02;
        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty());
        g.sky.rain = 0.021;
        g.meteo_geo(cam, &mut out);
        assert!(!out.is_empty());
        verifie_quads(&out);
        verifie_attributs(&out);

        out.clear();
        g.sky.rain = 0.0;
        g.sky.snow = 0.02;
        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty());
        g.sky.snow = 0.021;
        g.meteo_geo(cam, &mut out);
        assert!(!out.is_empty());
        verifie_quads(&out);
        verifie_attributs(&out);

        // Sans colonne chargée, top_at rend None donc H (256) : sous H, tout est masqué.
        g.sky.snow = 0.0;
        g.sky.rain = 1.0;
        out.clear();
        g.meteo_geo(DVec3::new(8.0, 100.0, 8.0), &mut out);
        assert!(out.is_empty(), "top par défaut H masque les gouttes sous H");
    }

    /// Pluie pleine : 2799 quads sur 2800 itérations (une goutte éliminée par d < 0.7).
    #[test]
    fn meteo_geo_pluie_caracterisation() {
        let cam = cam_geo();
        let mut g = partie_geo();
        g.sky.rain = 1.0;
        let mut out = vec![];
        g.meteo_geo(cam, &mut out);

        assert_eq!(out.len(), 16_794, "2799 quads × 6 sommets");
        verifie_quads(&out);
        verifie_attributs(&out);
        assert!(p_proche(out[0].p, [-4.8230934, 6.6616077, -0.12812686]));
        assert!(p_proche(out[1].p, [-4.8225117, 6.66224, -0.11664355]));
        assert_eq!(out[0].n, [0, 127, 0, 0]);
        assert_eq!(out[0].uv, [0.0, 0.0]);
        assert_eq!(out[0].col, [127, 145, 166, 0]);
        assert_eq!(out[0].tex, crate::models::LUM);
        assert!(out.iter().all(|v| v.col == [127, 145, 166, 0]));

        // Déterminisme et absence de mutation de l'état de jeu.
        let pluie = resume_tout(&out);
        let etat = (
            g.time,
            g.clock,
            g.sky.rain,
            g.sky.snow,
            g.sky.storm,
            g.sky.flash,
            g.parts.len(),
        );
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(resume_tout(&out), pluie);
        assert_eq!(
            (
                g.time,
                g.clock,
                g.sky.rain,
                g.sky.snow,
                g.sky.storm,
                g.sky.flash,
                g.parts.len()
            ),
            etat
        );
    }

    /// Neige pleine : 2200 quads, quatre flocons par colonne.
    #[test]
    fn meteo_geo_neige_caracterisation() {
        let cam = cam_geo();
        let mut g = partie_geo();
        g.sky.snow = 1.0;
        let mut out = vec![];
        g.meteo_geo(cam, &mut out);

        assert_eq!(out.len(), 13_200, "2200 quads × 6 sommets");
        verifie_quads(&out);
        verifie_attributs(&out);
        assert!(p_proche(out[0].p, [19.201675, 13.378805, -19.950369]));
        assert!(p_proche(out[1].p, [19.152874, 13.378805, -19.997225]));
        assert_eq!(out[0].col, [177, 177, 177, 0]);
        assert!(out.iter().all(|v| v.col == [177, 177, 177, 0]));

        let neige = resume_tout(&out);
        let etat = (
            g.time,
            g.clock,
            g.sky.rain,
            g.sky.snow,
            g.sky.storm,
            g.sky.flash,
            g.parts.len(),
        );
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(resume_tout(&out), neige);
        assert_eq!(
            (
                g.time,
                g.clock,
                g.sky.rain,
                g.sky.snow,
                g.sky.storm,
                g.sky.flash,
                g.parts.len()
            ),
            etat
        );

        g.pl.eye_water = true;
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty(), "sous l'eau, pas de neige");
    }

    /// Orage : inclinaison de la pluie ; flash : éclaircissement des couleurs ; flash seul : rien.
    #[test]
    fn meteo_geo_orage_et_flash() {
        let cam = cam_geo();
        let mut g = partie_geo();
        g.sky.rain = 1.0;
        let mut out = vec![];
        g.meteo_geo(cam, &mut out);
        assert_eq!(out.len(), 16_794);

        g.sky.storm = 1.0;
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(out.len(), 16_794, "même densité sous l'orage");
        assert!(p_proche(out[0].p, [-4.8231626, 6.661558, -0.12811999]));
        assert_eq!(out[0].col, [127, 145, 166, 0]);
        verifie_quads(&out);
        verifie_attributs(&out);

        g.sky.flash = 1.0;
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(out.len(), 16_794);
        assert!(p_proche(out[0].p, [-4.8231626, 6.661558, -0.12811999]));
        assert_eq!(out[0].col, [183, 209, 239, 0]);
        assert!(out.iter().all(|v| v.col == [183, 209, 239, 0]));

        // Flash sans pluie, neige ni éclair : aucune géométrie.
        g.sky = Default::default();
        g.sky.flash = 1.0;
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert!(out.is_empty());
    }

    /// Éclair : 16 segments + 3 rameaux de 4 quads = 28 quads = 168 sommets.
    #[test]
    fn meteo_geo_eclair_caracterisation() {
        let cam = cam_geo();
        let mut g = partie_geo();
        g.strike_bolt();
        assert_eq!(g.sky.flash, 1.0);
        assert_eq!(g.parts.len(), 30);
        let mut out = vec![];
        g.meteo_geo(cam, &mut out);

        assert_eq!(out.len(), 168, "28 quads × 6 sommets");
        verifie_quads(&out);
        verifie_attributs(&out);
        assert!(p_proche(out[0].p, [-23.288303, -223.03535, -65.69971]));
        assert!(p_proche(
            out.last().unwrap().p,
            [-27.26523, -112.97848, -67.44861]
        ));
        assert_eq!(out[0].col, [255, 255, 255, 0]);
        assert_eq!(out[4 * 6].col, [216, 229, 255, 0], "premier quad de rameau");
        let blancs = out.iter().filter(|v| v.col == [255, 255, 255, 0]).count();
        let rameaux = out.iter().filter(|v| v.col == [216, 229, 255, 0]).count();
        assert_eq!(blancs, 96, "16 segments × 6");
        assert_eq!(rameaux, 72, "3 rameaux × 4 quads × 6");

        // Déterminisme et absence de mutation de l'état de jeu.
        let eclair = resume_tout(&out);
        let etat = (
            g.parts.len(),
            g.sky.flash,
            g.time,
            g.clock,
            g.sky.rain,
            g.sky.snow,
        );
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(resume_tout(&out), eclair);
        assert_eq!(
            (
                g.parts.len(),
                g.sky.flash,
                g.time,
                g.clock,
                g.sky.rain,
                g.sky.snow
            ),
            etat
        );

        // Même graine, même entrée : sortie identique.
        let mut g2 = partie_geo();
        g2.strike_bolt();
        let mut out2 = vec![];
        g2.meteo_geo(cam, &mut out2);
        assert_eq!(resume_tout(&out2), eclair);

        // Après un pas de simulation, la vie de l'éclair change sa largeur (facteur on).
        g.meteo_step(0.05);
        out.clear();
        g.meteo_geo(cam, &mut out);
        assert_eq!(out.len(), 168);
        assert!(
            !p_proche(out[0].p, eclair[0].0),
            "largeur changée après un pas"
        );
    }
}
