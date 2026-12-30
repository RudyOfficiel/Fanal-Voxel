//! Carte : minimap en haut à droite du HUD et grande carte (touche M).
//!
//! Le relief vient de `Gen::far` (hauteur et couleur sRGB), stocké dans un cache de
//! 64 × 64 cellules de 8 blocs (512 blocs de côté). La minimap montre les 32 cellules
//! centrales (256 blocs), la grande carte les 64.
use crate::ui::*;
use fanal::game::Game;
use fanal::gen::{Gen, SEA};

/// Cellules par côté du cache, et blocs couverts par une cellule.
pub const COTE: usize = 64;
pub const PAS: i32 = 8;
/// Blocs couverts par le cache.
pub const ETENDUE: i32 = COTE as i32 * PAS;

pub struct Carte {
    couleurs: Vec<Col>,
    hauteurs: Vec<f32>,
    /// coin nord-ouest du cache, en blocs
    coin: (i32, i32),
    t: f32,
}

impl Default for Carte {
    fn default() -> Self {
        Self::new()
    }
}

impl Carte {
    pub fn new() -> Carte {
        Carte {
            couleurs: Vec::new(),
            hauteurs: Vec::new(),
            coin: (i32::MIN, i32::MIN),
            t: 0.0,
        }
    }
    fn coin_pour(px: f64, pz: f64) -> (i32, i32) {
        let demi = ETENDUE / 2;
        let al = |p: f64| ((p.floor() as i32 - demi).div_euclid(PAS)) * PAS;
        (al(px), al(pz))
    }
    /// Recalcule le cache quand le joueur a bougé (au plus toutes les 0,35 s).
    pub fn actualiser(&mut self, gen: &Gen, px: f64, pz: f64, dt: f32) {
        self.t += dt;
        let coin = Self::coin_pour(px, pz);
        if coin == self.coin || (self.t < 0.35 && !self.couleurs.is_empty()) {
            return;
        }
        self.t = 0.0;
        self.coin = coin;
        self.couleurs.clear();
        self.hauteurs.clear();
        self.couleurs.reserve(COTE * COTE);
        self.hauteurs.reserve(COTE * COTE);
        for j in 0..COTE {
            for i in 0..COTE {
                let x = coin.0 + i as i32 * PAS + PAS / 2;
                let z = coin.1 + j as i32 * PAS + PAS / 2;
                let (h, c) = gen.far(x, z);
                self.hauteurs.push(h);
                let col = if h < SEA as f32 + 0.3 {
                    // eau : claire près des côtes, foncée au large
                    let d = ((SEA as f32 - h) / 22.0).clamp(0.0, 1.0);
                    let (eau, fond) = ([0.16, 0.38, 0.52], [0.05, 0.10, 0.24]);
                    [
                        eau[0] + (fond[0] - eau[0]) * d,
                        eau[1] + (fond[1] - eau[1]) * d,
                        eau[2] + (fond[2] - eau[2]) * d,
                        1.0,
                    ]
                } else {
                    [c[0], c[1], c[2], 1.0]
                };
                self.couleurs.push(col);
            }
        }
        // relief : pente éclairée par le nord-ouest
        let hs = self.hauteurs.clone();
        let at = |i: i32, j: i32| {
            hs[(j.clamp(0, COTE as i32 - 1) * COTE as i32 + i.clamp(0, COTE as i32 - 1)) as usize]
        };
        for j in 0..COTE as i32 {
            for i in 0..COTE as i32 {
                let p = (j * COTE as i32 + i) as usize;
                if hs[p] < SEA as f32 + 0.3 {
                    continue;
                }
                let dx = at(i + 1, j) - at(i - 1, j);
                let dz = at(i, j + 1) - at(i, j - 1);
                let l = (1.0 + 0.055 * (dx + dz)).clamp(0.72, 1.28);
                let c = &mut self.couleurs[p];
                c[0] = (c[0] * l).clamp(0.0, 1.0);
                c[1] = (c[1] * l).clamp(0.0, 1.0);
                c[2] = (c[2] * l).clamp(0.0, 1.0);
            }
        }
    }
    fn couleur(&self, i: i32, j: i32) -> Col {
        self.couleurs
            [(j.clamp(0, COTE as i32 - 1) * COTE as i32 + i.clamp(0, COTE as i32 - 1)) as usize]
    }
}

/// Repères sur la carte : départ, phares, autres joueurs et flèche du joueur.
/// `cell0` et `n` : première cellule et nombre de cellules dessinées depuis `coin`.
fn repere(ui: &mut Ui, g: &Game, carte: &Carte, x: f32, y: f32, taille: f32, cell0: i32, n: i32) {
    let coin = carte.coin;
    let ecran = |wx: f64, wz: f64| -> Option<(f32, f32)> {
        let ox = coin.0 as f64 + cell0 as f64 * PAS as f64;
        let oz = coin.1 as f64 + cell0 as f64 * PAS as f64;
        let et = (n * PAS) as f64;
        let fx = (wx - ox) / et;
        let fz = (wz - oz) / et;
        ((0.0..1.0).contains(&fx) && (0.0..1.0).contains(&fz))
            .then_some((x + fx as f32 * taille, y + fz as f32 * taille))
    };
    let r = if n > 40 { 3.5 } else { 2.0 };
    // point de départ : petite maison turquoise
    if let Some((px, py)) = ecran(g.meta.spawn[0], g.meta.spawn[2]) {
        ui.rect(px - r, py - r, r * 2.0, r * 2.0, hex(0x03050a, 0.75));
        ui.rect(
            px - r + 1.0,
            py - r + 1.0,
            r * 2.0 - 2.0,
            r * 2.0 - 2.0,
            hex(0x63d2c0, 1.0),
        );
    }
    // phares : dorés une fois allumés, bleu pâle sinon
    for (p, lit) in &g.near_ph {
        let Some((px, py)) = ecran(p[0] as f64 + 0.5, p[2] as f64 + 0.5) else {
            continue;
        };
        let c = if *lit {
            hex(0xffd76a, 1.0)
        } else {
            hex(0xb4c5e6, 1.0)
        };
        ui.rect(px - r, py - r, r * 2.0, r * 2.0, hex(0x03050a, 0.75));
        ui.rect(px - r + 1.0, py - r + 1.0, r * 2.0 - 2.0, r * 2.0 - 2.0, c);
    }
    // autres joueurs : points crème
    for (i, j) in g.joueurs.iter().enumerate() {
        if i == g.local || g.absents.get(i).copied().unwrap_or(false) {
            continue;
        }
        if let Some((px, py)) = ecran(j.pl.pos.x, j.pl.pos.z) {
            ui.rect(px - r, py - r, r * 2.0, r * 2.0, hex(0x03050a, 0.75));
            ui.rect(
                px - r + 1.0,
                py - r + 1.0,
                r * 2.0 - 2.0,
                r * 2.0 - 2.0,
                CREAM,
            );
        }
    }
    // flèche du joueur, orientée par le regard
    if let Some((px, py)) = ecran(g.pl.pos.x, g.pl.pos.z) {
        let (sy, cy) = g.pl.yaw.sin_cos();
        let (dx, dz) = (-sy, -cy);
        let (nx, nz) = (-dz, dx);
        let l = if n > 40 { 8.0 } else { 4.5 };
        let tri = |k: f32, ox: f32, oy: f32| -> [(f32, f32); 4] {
            let t = (px + dx * l * k + ox, py + dz * l * k + oy);
            let a = (
                px - dx * l * 0.6 * k + nx * l * 0.7 * k + ox,
                py - dz * l * 0.6 * k + nz * l * 0.7 * k + oy,
            );
            let b = (
                px - dx * l * 0.6 * k - nx * l * 0.7 * k + ox,
                py - dz * l * 0.6 * k - nz * l * 0.7 * k + oy,
            );
            [t, a, b, b]
        };
        ui.poly4(tri(1.35, 1.0, 1.0), [hex(0x03050a, 0.85); 4]);
        ui.poly4(tri(1.0, 0.0, 0.0), [hex(0xfff6e0, 1.0); 4]);
    }
}

/// Heure du monde en hh:mm (0 h = minuit).
pub fn heure(g: &Game) -> String {
    let td = fanal::env::tod(g.time) * 24.0;
    format!("{:02}:{:02}", td as i32, (td.fract() * 60.0) as i32)
}

/// Texte de l'heure sous la carte : jour et heure du monde.
pub fn texte_heure(g: &Game) -> String {
    format!("Jour {} · {}", fanal::env::day(g.time), heure(g))
}

/// Minimap de 64 px en haut à droite (256 blocs), avec son cadre.
pub fn minimap(ui: &mut Ui, g: &Game, carte: &Carte) {
    let taille = 64.0;
    let (x, y) = (ui.w - taille - 8.0, 8.0);
    ui.rect(
        x - 2.0,
        y - 2.0,
        taille + 4.0,
        taille + 4.0,
        hex(0x070c18, 0.88),
    );
    if carte.couleurs.is_empty() {
        return;
    }
    let cell0 = (COTE as i32 - 32) / 2;
    for j in 0..32 {
        for i in 0..32 {
            ui.rect(
                x + i as f32 * 2.0,
                y + j as f32 * 2.0,
                2.0,
                2.0,
                carte.couleur(cell0 + i, cell0 + j),
            );
        }
    }
    repere(ui, g, carte, x, y, taille, cell0, 32);
    ui.frame(
        x - 2.0,
        y - 2.0,
        taille + 4.0,
        taille + 4.0,
        hex(0xe0b566, 0.55),
    );
    // l'heure sous la carte
    let th = texte_heure(g);
    let lw = ui.width(&th);
    ui.rect(
        x + taille - lw - 6.0,
        y + taille + 6.0,
        lw + 12.0,
        13.0,
        hex(0x05080f, 0.68),
    );
    ui.right(x + taille, y + taille + 9.0, &th, hex(0xf6efe2, 0.95));
}

/// Grande carte (touche M) : 512 blocs de côté, au centre de l'écran.
pub fn grande(ui: &mut Ui, g: &Game, carte: &Carte) {
    let (w, h) = (ui.w, ui.h);
    ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.72));
    let taille = (h - 80.0).clamp(120.0, 420.0).min(w - 60.0);
    let (x, y) = ((w - taille).round() / 2.0, 28.0);
    ui.panel(x - 14.0, y - 20.0, taille + 28.0, taille + 64.0);
    ui.center(w / 2.0, y - 13.0, "CARTE", BRASS);
    if !carte.couleurs.is_empty() {
        let pas_px = taille / COTE as f32;
        for j in 0..COTE {
            for i in 0..COTE {
                ui.rect(
                    x + i as f32 * pas_px,
                    y + j as f32 * pas_px,
                    pas_px + 0.5,
                    pas_px + 0.5,
                    carte.couleur(i as i32, j as i32),
                );
            }
        }
        repere(ui, g, carte, x, y, taille, 0, COTE as i32);
    } else {
        ui.rect(x, y, taille, taille, hex(0x0d1424, 1.0));
    }
    ui.frame(
        x - 1.0,
        y - 1.0,
        taille + 2.0,
        taille + 2.0,
        hex(0xe0b566, 0.7),
    );
    // l'heure sous la carte, puis l'aide de la touche M
    ui.center(w / 2.0, y + taille + 16.0, &texte_heure(g), CREAM);
    ui.center(w / 2.0, y + taille + 31.0, "M : réduire la carte", DIM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_cache_se_remplit_et_se_recentre() {
        let gen = Gen {
            seed: 1234,
            sans_ruines: false,
        };
        let mut c = Carte::new();
        c.actualiser(&gen, 100.0, -40.0, 1.0);
        assert_eq!(c.couleurs.len(), COTE * COTE);
        assert!(
            c.couleurs.iter().all(|k| k[..3]
                .iter()
                .all(|v| v.is_finite() && (0.0..=1.0).contains(v))),
            "couleurs bornées"
        );
        let coin0 = c.coin;
        // moins de 8 blocs : le cache ne bouge pas
        c.actualiser(&gen, 103.0, -40.0, 1.0);
        assert_eq!(c.coin, coin0);
        // 40 blocs plus loin : recentré, et le joueur reste dans les 32 cellules centrales
        c.actualiser(&gen, 140.0, -40.0, 1.0);
        assert_ne!(c.coin, coin0);
        let demi = ETENDUE / 2;
        assert!(140 - c.coin.0 >= demi - 16 && 140 - c.coin.0 <= demi + 16);
    }

    #[test]
    fn l_heure_suit_le_cycle_du_jour() {
        use fanal::env;
        let mut g = Game::create("Heure", "heure", true, 5);
        g.time = 0.0;
        assert_eq!(heure(&g), "00:00");
        g.time = env::DAY * 0.5;
        let h = heure(&g);
        assert!(h == "12:00" || h == "11:59", "midi : {h}");
        g.time = env::DAY + env::DAY * 0.25;
        assert_eq!(heure(&g), "06:00");
        assert_eq!(texte_heure(&g), "Jour 2 · 06:00");
    }
}
