//! Frontière de présentation (lot P3.1-F6).
//!
//! Fonctions libres qui lisent `Game` et produisent la caméra, la trame visuelle
//! (`Frame`) et les instances de modèles. Elles remplacent les méthodes de
//! présentation qui vivaient dans `game.rs`, `nef.rs` et `carnet.rs` : ces modules
//! n'importent plus `render`. Module temporaire de `fanal` ; il rejoindra la couche
//! rendu/client lors de P3.1-G2/H2. Aucune formule ni aucun contrôle ne change.
use crate::inv::BagUi;
use fanal::blocks::{self, wet, Kind};
use fanal::env;
use fanal::game::Game;
use fanal::gen::CS;
use fanal::geometrie_types::EInst;
use fanal::player::raycast;
use fanal_render::render::{Camera, Frame, Renderer};
use glam::{DVec3, Mat4, Vec3, Vec4};

/// Caméra de la vue : œil photo, ou joueur avec balancement, recul et recul de bord.
pub fn camera(g: &Game, fov: f32) -> Camera {
    if let Some((pos, yaw, pitch)) = g.oeil {
        return Camera {
            pos,
            yaw,
            pitch,
            roll: 0.0,
            fov: fov.to_radians(),
        };
    }
    let mut pos = g.pl.eye(g.alpha as f64);
    let b = g.pl.bob;
    let m = g.balance as u8 as f32;
    let a = g.pl.bob_amt * m;
    let (s, c) = g.pl.yaw.sin_cos();
    let side = (b * 1.0).sin() * 0.035 * a;
    if g.outside {
        // recule jusqu'au premier obstacle
        let far = g.helm.map_or(4.2, |i| {
            let n = &g.nefs[i];
            7.0 + (n.hi - n.lo).as_vec3().length() * 0.9
        });
        let d = -g.pl.dir();
        let up = if g.helm.is_some() { 2.5 } else { 0.25 };
        pos.y += up;
        let t = raycast(
            pos,
            d,
            far + 0.4,
            false,
            &|x, y, z| g.world.get(x, y, z),
            &|s, _, _, _| blocks::def(s).solid && blocks::def(s).kind != Kind::Leaves,
        )
        .map_or(far, |h| (h.t - 0.4).max(0.3));
        pos += (d * t).as_dvec3();
        return Camera {
            pos,
            yaw: g.pl.yaw,
            pitch: g.pl.pitch,
            roll: 0.0,
            fov: (fov + 7.0 * g.fov_kick).to_radians(),
        };
    }
    pos += DVec3::new(
        (c * side) as f64,
        (-(b * 1.0).cos().abs() * 0.05 * a) as f64,
        (-s * side) as f64,
    );
    Camera {
        pos,
        yaw: g.pl.yaw,
        pitch: g.pl.pitch,
        roll: (g.kick + (g.clock * 47.0).sin() * 0.03 * g.quake + g.pl.tilt) * m
            + (b).sin() * 0.0022 * a,
        fov: (fov + 7.0 * g.fov_kick * m).to_radians(),
    }
}

/// Assemble la trame visuelle : transferts de maillage, caméra, géométries et ciel.
pub fn frame(g: &mut Game, r: &mut Renderer, fov: f32, show_hand: bool) -> Frame {
    for (x, z) in std::mem::take(&mut g.world.unloaded) {
        r.unload(x, z);
        g.lamps.retain(|k, _| k.0 != x || k.1 != z);
    }
    for (x, z, s, m) in std::mem::take(&mut g.world.meshes) {
        r.upload(x, z, s, &m);
        if m.lamps.is_empty() {
            g.lamps.remove(&(x, z, s));
        } else {
            g.lamps.insert((x, z, s), m.lamps);
        }
    }
    for (x, z) in std::mem::take(&mut g.world.new_tints) {
        if let Some(c) = g.world.cols.get(&(x, z)) {
            r.upload_tint(x, z, &c.tint);
        }
    }
    for (x, z, v) in std::mem::take(&mut g.world.far) {
        r.upload_far(x, z, &v);
    }
    for e in r.prendre_incidents() {
        fanal::game::journaliser(&format!("rendu : {e}"));
        g.say(format!("Rendu : {e}"));
    }
    let (fx, fz) = (
        (g.pl.pos.x / 256.0).floor() as i32,
        (g.pl.pos.z / 256.0).floor() as i32,
    );
    // terrain lointain : plus la vue est courte, moins il y a de tuiles à charger
    let fr: i32 = (5 + (g.world.radius - 5) / 3).clamp(5, 9);
    for k in r.trim_far(fx, fz, fr + 1) {
        g.world.forget_far(k);
    }
    let mut want: Vec<(i32, i32)> = (-fr..=fr)
        .flat_map(|z| (-fr..=fr).map(move |x| (x, z)))
        .collect();
    want.sort_by_key(|(x, z)| x * x + z * z);
    for (i, (x, z)) in want.into_iter().enumerate() {
        g.world.want_far(fx + x, fz + z, i as i64);
    }

    let cam = camera(g, fov);
    let cp = cam.pos;
    let mut parts = vec![];
    if show_hand {
        g.select_geo(cp, &mut parts);
        g.truelle_geo(cp, &mut parts);
        g.equerre_geo(cp, &mut parts);
    }
    g.optique_geo(cp, &mut parts);
    g.chant_geo(cp, &mut parts);
    g.celeste_geo(cp, &mut parts);
    g.part_geo(cp, &mut parts);
    g.meteo_geo(cp, &mut parts);
    let mut ents = vec![];
    drop_geo(g, r, cp, &mut ents);
    g.joueurs_geo(&r.rigs, cp, &mut ents);
    g.mob_geo(&r.rigs, cp, &mut ents);
    g.phare_geo(&r.rigs, cp, &mut ents);
    g.levi_geo(&r.rigs, cp, &mut ents);
    g.dart_geo(&r.rigs, cp, &mut ents);
    nef_geo(g, r, cp, &mut ents);
    if let Some(m) = g.gardien_geo(&r.rigs, cp, &mut ents) {
        // l'objet tenu, au bout du bras
        let it = g.held();
        if let Some(&k) = r.item_models.get(&(it.id as u32)) {
            let bloc = it.id < 256
                && !matches!(
                    blocks::def(it.id).kind,
                    Kind::Cross | Kind::Torch | Kind::Ladder
                );
            let l = if bloc {
                Mat4::from_translation(Vec3::new(0.0, -0.10, -0.14))
                    * Mat4::from_rotation_y(0.7)
                    * Mat4::from_scale(Vec3::splat(0.30))
            } else {
                Mat4::from_translation(Vec3::new(0.0, 0.02, -0.26))
                    * Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2)
                    * Mat4::from_rotation_z(-0.55)
                    * Mat4::from_scale(Vec3::splat(0.62))
            };
            ents.push((k, g.inst(m * l, g.pl.pos + DVec3::Y, Vec4::ZERO)));
        }
    }
    g.barque_geo(&r.rigs, cp, &mut ents);
    let mut view_ents = vec![];
    if show_hand && !g.outside && g.oeil.is_none() && !(g.bord.is_some() && g.held().empty()) {
        hand(g, r, &cam, &mut view_ents);
    }
    let noye = match g.oeil {
        Some((p, ..)) => {
            let q = p.floor().as_ivec3();
            wet(g.world.get(q.x, q.y, q.z))
                && (p.y.fract() < 0.875 || wet(g.world.get(q.x, q.y + 1, q.z)))
        }
        None => g.pl.eye_water,
    };
    let (lvl, dens) = g.ink();
    let mut sky = env::sky(g.time);
    g.sky.apply(&mut sky);
    let gl = g.glow();
    // à bord, le cœur éclaire à défaut de fanal
    let ship = g
        .helm
        .or_else(|| g.nefs.iter().position(|n| n.hold().hits(&g.pl.aabb())))
        .map(|i| {
            let n = &g.nefs[i];
            n.prev.lerp(n.pos, g.alpha as f64) + DVec3::new(0.5, 1.4, 0.5)
        });
    let lantern = if let (Some(p), true) = (ship, gl.r <= 0.0) {
        Some(((p - cp).as_vec3(), 15.0, Vec3::new(0.8, 1.15, 1.35)))
    } else {
        (gl.r > 0.0).then(|| {
            let k = 0.94 + 0.06 * (g.clock * 9.0).sin() * (g.clock * 5.3).cos();
            (
                (gl.pos - cp).as_vec3(),
                gl.r,
                if gl.r > 12.0 {
                    Vec3::new(1.75, 1.6, 1.25)
                } else {
                    Vec3::new(1.6, 1.08, 0.58)
                } * k,
            )
        })
    };
    let eb = cp.floor().as_ivec3();
    let open = g.world.sky_light(eb.x, eb.y, eb.z) as f32 / 15.0;
    Frame {
        time: g.clock,
        sky,
        lantern,
        wx: g.wx(),
        frost: g.sky.cover,
        betes: {
            let mut l = g.gobe_lamps(cp);
            l.extend(g.celeste_lamps(cp));
            l.sort_by(|a, b| a.truncate().length().total_cmp(&b.truncate().length()));
            std::array::from_fn(|i| {
                l.get(i)
                    .copied()
                    .filter(|v| {
                        gl.r <= 0.0 || ((gl.pos - cp).as_vec3() - v.truncate()).length() > 0.5
                    })
                    .unwrap_or(Vec4::ZERO)
            })
        },
        lamps: g
            .levi_lamps(cp)
            .into_iter()
            .chain(g.meduse_lamps(cp))
            .chain(g.gobe_lamps(cp))
            .chain(g.celeste_lamps(cp))
            .chain(g.nef_lamps(cp))
            .chain(g.near_lamps.iter().map(|l| {
                Vec4::new(
                    (l.x as f64 + 0.5 - cp.x) as f32,
                    (l.y as f64 + 0.5 - cp.y) as f32,
                    (l.z as f64 + 0.5 - cp.z) as f32,
                    l.w,
                )
            }))
            .collect(),
        underwater: noye,
        exposure: g.expo,
        ink: Vec4::new(
            lvl,
            dens * if noye { 0.22 } else { 1.0 }
                * (0.25 + 0.75 * open.min(1.0))
                * if open > 0.05 { 1.0 } else { 0.0 },
            g.open_s,
            0.0,
        ),
        hurt: g.flash * 0.8
            + if g.hp <= 4.0 && !g.meta.creative {
                0.25 + 0.1 * (g.clock * 4.0).sin()
            } else {
                0.0
            },
        beacons: g.beacons(cp),
        far_cut: (g.world.ready_radius * CS as f32 - 26.0).max(0.0),
        ents,
        view_ents,
        parts,
        ui: vec![],
        cam,
    }
}

fn drop_geo(g: &Game, r: &Renderer, cam: DVec3, out: &mut Vec<(usize, EInst)>) {
    let dmax = 60.0 * g.entites_pct as f32 / 100.0;
    for d in &g.drops {
        let p = DVec3::from(d.p);
        let rel = (p - cam).as_vec3();
        if rel.length() > dmax {
            continue;
        }
        let Some(&m) = r.item_models.get(&(d.s.id as u32)) else {
            continue;
        };
        let k = if d.s.id < 256
            && !matches!(
                blocks::def(d.s.id).kind,
                Kind::Cross | Kind::Torch | Kind::Ladder
            ) {
            0.26
        } else {
            0.40
        };
        let y = 0.24 + 0.05 * (d.age * 2.4).sin();
        for i in 0..(1 + (d.s.n > 1) as u32 + (d.s.n > 20) as u32) {
            let o = Vec3::new(0.09 * i as f32, 0.07 * i as f32, -0.06 * i as f32);
            let w = Mat4::from_translation(rel + Vec3::Y * y + o)
                * Mat4::from_rotation_y(d.age * 1.3 + i as f32 * 0.3)
                * Mat4::from_scale(Vec3::splat(k));
            out.push((m, g.inst(w, p + DVec3::Y * 0.3, Vec4::ZERO)));
        }
    }
}

/// Objet tenu, avec balancement, coup et changement d'arme.
fn hand(g: &Game, r: &Renderer, cam: &Camera, out: &mut Vec<(usize, EInst)>) {
    let it = g.held();
    let b = g.pl.bob;
    let a = g.pl.bob_amt;
    let sw = 1.0 - g.swing;
    let arc = if g.swing > 0.0 {
        (sw * std::f32::consts::PI).sin()
    } else {
        0.0
    };
    let eq = (1.0 - g.equip) * 0.5;
    let pos = Vec3::new(
        0.46 + b.sin() * 0.018 * a - arc * 0.22,
        -0.40 - b.cos().abs() * 0.022 * a - eq + arc * 0.10 + g.pl.vel.y.clamp(-9.0, 9.0) * -0.004,
        -0.78 - arc * 0.24,
    );
    let view = cam.view().inverse();
    let fore = r.rigs.get(fanal::sculpt::GARDIEN).and_then(|g| g.get(5));
    if it.empty() {
        // mains nues : le poing part en avant, puis revient
        if let Some(&m) = fore {
            let p = pos + Vec3::new(-0.02 - arc * 0.10, 0.02 + arc * 0.13, 0.10 - arc * 0.16);
            let l = Mat4::from_translation(p)
                * Mat4::from_rotation_y(0.42 + arc * 0.30)
                * Mat4::from_rotation_x(0.42 - arc * 0.25)
                * Mat4::from_rotation_z(0.25);
            out.push((m, g.inst(view * l, cam.pos, Vec4::ZERO)));
        }
        return;
    }
    let Some(&m) = r.item_models.get(&held_key(g)) else {
        return;
    };
    let block = it.id < 256
        && blocks::def(it.id).kind != Kind::Cross
        && blocks::def(it.id).kind != Kind::Torch;
    let l = if block {
        Mat4::from_translation(pos)
            * Mat4::from_rotation_x(-arc * 0.9)
            * Mat4::from_rotation_y(0.72 + arc * 0.4)
            * Mat4::from_scale(Vec3::splat(0.30))
    } else {
        Mat4::from_translation(pos + Vec3::new(0.02, 0.10, 0.02))
            * Mat4::from_rotation_x(-arc * 1.25)
            * Mat4::from_rotation_y(-1.25)
            * Mat4::from_rotation_z(0.42)
            * Mat4::from_scale(Vec3::splat(0.52))
    };
    out.push((m, g.inst(view * l, cam.pos, Vec4::ZERO)));
    if let Some(&m) = fore {
        // le poing suit le manche, ou soutient le bloc
        let geo = if block {
            l * Mat4::from_translation(Vec3::new(0.0, -0.62, 0.0))
        } else {
            l * Mat4::from_translation(Vec3::new(-0.33, -0.33, 0.0))
        };
        let p = geo.w_axis.truncate();
        let a = Mat4::from_translation(p + Vec3::new(0.01, 0.01, 0.05))
            * Mat4::from_rotation_y(0.34 + arc * 0.2)
            * Mat4::from_rotation_x(0.50 - arc * 0.45)
            * Mat4::from_scale(Vec3::splat(0.86));
        out.push((m, g.inst(view * a, cam.pos, Vec4::ZERO)));
    }
}

fn held_key(g: &Game) -> u32 {
    let it = g.held();
    if it.id < 256 && blocks::def(it.id).sculpt {
        it.id as u32 | (g.shape as u32) << 16
    } else {
        it.id as u32
    }
}

/// Géométrie des néfs et mise à jour de leurs modèles GPU.
pub fn nef_geo(g: &mut Game, r: &mut Renderer, cam: DVec3, out: &mut Vec<(usize, EInst)>) {
    let al = g.alpha as f64;
    for i in 0..g.nefs.len() {
        if g.nefs[i].dirty {
            let v = g.nefs[i].mesh();
            match g.nefs[i].model {
                Some(m) => r.set_model(m, v),
                None => {
                    // réemploie l'emplacement d'une nef disparue
                    let used: Vec<usize> = g.nefs.iter().filter_map(|n| n.model).collect();
                    let m = r.nef_models.iter().copied().find(|m| !used.contains(m));
                    let m = match m {
                        Some(m) => {
                            r.set_model(m, v);
                            m
                        }
                        None => {
                            let m = r.add_model(v);
                            r.nef_models.push(m);
                            m
                        }
                    };
                    g.nefs[i].model = Some(m);
                }
            }
            g.nefs[i].dirty = false;
        }
        let n = &g.nefs[i];
        let p = n.prev.lerp(n.pos, al);
        let rel = (p - cam).as_vec3();
        if rel.length() > 700.0 * g.entites_pct as f32 / 100.0 {
            continue;
        }
        let h = Vec3::new(0.5, 0.0, 0.5);
        let sway = Vec3::new(n.vel.z, 0.0, -n.vel.x) * 0.0016;
        let ride = g.helm == Some(i) || n.hold().hits(&g.pl.aabb());
        let tilt = if ride {
            Mat4::IDENTITY
        } else {
            Mat4::from_rotation_x(sway.x) * Mat4::from_rotation_z(sway.z)
        };
        let m = Mat4::from_translation(rel + h)
            * Mat4::from_rotation_y(n.turn)
            * tilt
            * Mat4::from_translation(-h);
        let mut e = g.inst(m, p + DVec3::new(0.5, n.hi.y as f64 + 0.5, 0.5), Vec4::ZERO);
        if n.lamps.len() > 1 {
            e.light[0] = e.light[0].max(0.62);
            e.light[1] = e.light[1].max(0.50);
            e.light[2] = e.light[2].max(0.32);
        } else {
            e.light[2] = e.light[2].max(0.35);
            e.light[1] = e.light[1].max(0.28);
        }
        out.push((n.model.unwrap(), e));
    }
}

/// Charge la photo courante de l'album dans un coin libre de l'atlas (256x144).
pub fn album_preparer(bag: &mut BagUi, r: &Renderer) {
    let list = fanal::album::liste();
    if list.is_empty() {
        bag.album_vu = None;
        return;
    }
    bag.album_i = bag.album_i.min(list.len() - 1);
    let p = &list[bag.album_i];
    if bag.album_vu.as_ref() == Some(p) {
        return;
    }
    let px = match fanal_render::render::load_png(p) {
        Some((w, h, px)) if w > 0 && h > 0 => fanal_render::render::reduire(w, h, &px, 256, 144),
        _ => (0..144u32)
            .flat_map(|y| {
                (0..256u32).flat_map(move |_| {
                    let t = y as f32 / 144.0;
                    [
                        (26.0 + 46.0 * t) as u8,
                        (34.0 + 36.0 * t) as u8,
                        (62.0 + 30.0 * t) as u8,
                        255,
                    ]
                })
            })
            .collect(),
    };
    r.ui_patch(0, crate::ui::ATLAS - 2 * 144, 256, 144, &px);
    bag.album_vu = Some(p.clone());
}

#[cfg(test)]
mod tests {
    use super::*;
    use fanal::etat_partie::Meta;

    fn partie() -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        Game::open(None, meta, 0)
    }

    #[test]
    fn camera_ordinaire_et_oeil_photo() {
        let mut g = partie();
        g.alpha = 0.0;
        g.pl.prev = DVec3::new(12.5, 80.0, -4.25);
        g.pl.pos = g.pl.prev;
        g.pl.yaw = 0.75;
        g.pl.pitch = -0.25;
        g.pl.bob = 0.4;
        g.pl.bob_amt = 0.0;
        g.pl.tilt = 0.0;
        g.balance = true;
        g.fov_kick = 0.0;
        g.kick = 0.0;
        g.quake = 0.0;
        g.clock = 1.25;
        g.oeil = None;
        g.outside = false;
        let cam = camera(&g, 70.0);
        assert_eq!(cam.pos, g.pl.eye(0.0));
        assert_eq!(cam.yaw, 0.75);
        assert_eq!(cam.pitch, -0.25);
        assert_eq!(cam.roll, 0.0);
        assert!((cam.fov - 70f32.to_radians()).abs() < 1e-6);

        // mode photo : la caméra prend exactement la pose de l'œil
        g.oeil = Some((DVec3::new(1.5, 2.5, 3.5), 1.2, -0.4));
        let cam = camera(&g, 55.0);
        assert_eq!(cam.pos, DVec3::new(1.5, 2.5, 3.5));
        assert_eq!(cam.yaw, 1.2);
        assert_eq!(cam.pitch, -0.4);
        assert_eq!(cam.roll, 0.0);
        assert!((cam.fov - 55f32.to_radians()).abs() < 1e-6);
    }
}
