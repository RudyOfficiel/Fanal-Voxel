//! Interface du launcher : même police, même palette que FANAL.
//! Primitives sobres : surfaces plates, filets fins, boutons laiton ou contour.
#[path = "../../crates/fanal-client/src/font.rs"]
mod font;
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;

pub const ATLAS: u32 = 1024;

pub type Col = [f32; 4];
pub const fn hex(h: u32, a: f32) -> Col {
    [
        (h >> 16 & 255) as f32 / 255.0,
        (h >> 8 & 255) as f32 / 255.0,
        (h & 255) as f32 / 255.0,
        a,
    ]
}
/// Palette du jeu : encre bleu nuit, laiton, crème.
pub const CREAM: Col = hex(0xf6efe2, 1.0);
pub const DIM: Col = hex(0xa9b0c4, 1.0);
pub const BRASS: Col = hex(0xe0b566, 1.0);
pub const TEAL: Col = hex(0x63d2c0, 1.0);
pub const ERREUR: Col = hex(0xe08a6a, 1.0);
/// Filet discret des listes et des cadres.
pub const TRAIT: Col = hex(0x27344f, 1.0);

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UV {
    pub p: [f32; 2],
    pub uv: [f32; 2],
    pub c: [f32; 4],
}

pub struct Atlas {
    pub px: Vec<u8>,
    glyphs: HashMap<char, (f32, f32, f32)>,
}
impl Atlas {
    pub fn new() -> Atlas {
        let mut a = Atlas {
            px: vec![0; (ATLAS * ATLAS * 4) as usize],
            glyphs: HashMap::new(),
        };
        for y in 0..4 {
            for x in 0..4 {
                a.put(x, y, [255; 4]);
            }
        }
        let (mut x, mut y) = (8, 0);
        for c in font::chars() {
            let Some((w, rows)) = font::glyph(c) else {
                continue;
            };
            if x + w as u32 + 2 > ATLAS {
                x = 8;
                y += font::CELL_H as u32 + 1;
            }
            for (j, r) in rows.iter().enumerate() {
                for (i, on) in r.iter().enumerate() {
                    if *on {
                        a.put(x + i as u32, y + j as u32, [255; 4]);
                    }
                }
            }
            a.glyphs.insert(c, (x as f32, y as f32, w as f32));
            x += w as u32 + 2;
        }
        a
    }
    fn put(&mut self, x: u32, y: u32, c: [u8; 4]) {
        let i = ((y * ATLAS + x) * 4) as usize;
        self.px[i..i + 4].copy_from_slice(&c);
    }
}

pub struct Ui<'a> {
    pub a: &'a Atlas,
    pub v: Vec<UV>,
    /// facteur entier d'agrandissement ; toutes les coordonnées sont en pixels logiques
    pub s: f32,
    pub w: f32,
    pub h: f32,
    pub mouse: (f32, f32),
    pub click: bool,
}
impl<'a> Ui<'a> {
    pub fn new(a: &'a Atlas, w: u32, h: u32, mouse: (f32, f32)) -> Ui<'a> {
        // la mise en page est dessinée pour 640×360 au minimum : le facteur entier
        // garantit toujours au moins cette surface logique, quelle que soit la fenêtre
        let s = ((h as f32 / 360.0).min(w as f32 / 640.0))
            .floor()
            .clamp(1.0, 6.0);
        Ui {
            a,
            v: vec![],
            s,
            w: w as f32 / s,
            h: h as f32 / s,
            mouse: (mouse.0 / s, mouse.1 / s),
            click: false,
        }
    }
    pub fn quad(&mut self, p: [f32; 4], uv: [f32; 4], c: [Col; 2]) {
        let s = self.s;
        let q = |x: f32, y: f32, u: f32, v: f32, c: Col| UV {
            p: [(x * s).round(), (y * s).round()],
            uv: [u / ATLAS as f32, v / ATLAS as f32],
            c,
        };
        let (x0, y0, x1, y1) = (p[0], p[1], p[0] + p[2], p[1] + p[3]);
        let (u0, v0, u1, v1) = (uv[0], uv[1], uv[0] + uv[2], uv[1] + uv[3]);
        let k = [
            q(x0, y0, u0, v0, c[0]),
            q(x1, y0, u1, v0, c[0]),
            q(x1, y1, u1, v1, c[1]),
            q(x0, y1, u0, v1, c[1]),
        ];
        self.v.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: Col) {
        self.quad([x, y, w, h], [1.5, 1.5, 1.0, 1.0], [c, c]);
    }
    pub fn grad(&mut self, x: f32, y: f32, w: f32, h: f32, a: Col, b: Col) {
        self.quad([x, y, w, h], [1.5, 1.5, 1.0, 1.0], [a, b]);
    }
    /// Quadrilatère libre avec une couleur par coin (faisceaux, dégradés obliques).
    pub fn poly4(&mut self, p: [(f32, f32); 4], c: [Col; 4]) {
        let s = self.s;
        let q = |(x, y): (f32, f32), c: Col| UV {
            p: [(x * s).round(), (y * s).round()],
            uv: [1.5 / ATLAS as f32, 1.5 / ATLAS as f32],
            c,
        };
        let k = [q(p[0], c[0]), q(p[1], c[1]), q(p[2], c[2]), q(p[3], c[3])];
        self.v.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }
    pub fn frame(&mut self, x: f32, y: f32, w: f32, h: f32, c: Col) {
        self.rect(x, y, w, 1.0, c);
        self.rect(x, y + h - 1.0, w, 1.0, c);
        self.rect(x + 1.0, y + 1.0, 1.0, h - 2.0, c);
        self.rect(x + w - 1.0, y + 1.0, 1.0, h - 2.0, c);
    }
    /// Panneau des fenêtres modales : surface pleine, filet de laiton en tête.
    pub fn panel(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x + 4.0, y + 5.0, w, h, hex(0x03050a, 0.45));
        self.rect(x, y, w, h, hex(0x101929, 0.985));
        self.frame(x, y, w, h, hex(0x35435f, 0.95));
        self.rect(x, y, w, 2.0, BRASS);
    }
    pub fn width(&self, t: &str) -> f32 {
        t.chars()
            .map(|c| self.a.glyphs.get(&c).map_or(4.0, |g| g.2) + 1.0)
            .sum::<f32>()
            - 1.0
    }
    pub fn width_k(&self, t: &str, k: f32) -> f32 {
        self.width(t) * k
    }
    /// y = haut des capitales.
    pub fn text_k(&mut self, x: f32, y: f32, t: &str, c: Col, k: f32, shadow: bool) {
        if shadow {
            self.glyphs(x + k, y + k, t, [0.02, 0.03, 0.06, 0.7 * c[3]], k);
        }
        self.glyphs(x, y, t, c, k);
    }
    fn glyphs(&mut self, mut x: f32, y: f32, t: &str, c: Col, k: f32) {
        for ch in t.chars() {
            let g = self
                .a
                .glyphs
                .get(&ch)
                .copied()
                .or_else(|| self.a.glyphs.get(&'?').copied())
                .unwrap();
            if ch != ' ' {
                self.quad(
                    [x, y - 3.0 * k, g.2 * k, font::CELL_H as f32 * k],
                    [g.0, g.1, g.2, font::CELL_H as f32],
                    [c, c],
                );
            }
            x += (g.2 + 1.0) * k;
        }
    }
    /// Coupe un texte en lignes d'une largeur donnée, à l'échelle `k`.
    pub fn wrap_k(&self, t: &str, w: f32, k: f32) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        for para in t.split('\n') {
            if para.trim().is_empty() {
                if !v.is_empty() && v.last().is_some_and(|l| !l.is_empty()) {
                    v.push(String::new());
                }
                continue;
            }
            let indent = if para.starts_with("  ") { "  " } else { "" };
            let mut l = String::new();
            for m in para.split(' ').filter(|m| !m.is_empty()) {
                let essai = if l.is_empty() {
                    m.to_string()
                } else {
                    format!("{l} {m}")
                };
                if !l.is_empty() && self.width_k(&essai, k) > w {
                    v.push(std::mem::take(&mut l));
                    l = if indent.is_empty() {
                        m.to_string()
                    } else {
                        format!("{indent}{m}")
                    };
                } else {
                    l = essai;
                }
            }
            v.push(l);
        }
        v
    }
    /// Tronque un texte avec « … » pour qu'il tienne dans `largeur` à l'échelle `k`.
    pub fn ajuster(&self, t: &str, largeur: f32, k: f32) -> String {
        if self.width_k(t, k) <= largeur {
            return t.to_string();
        }
        let mut s = String::new();
        for ch in t.chars() {
            let essai = format!("{s}{ch}…");
            if self.width_k(&essai, k) > largeur {
                break;
            }
            s.push(ch);
        }
        format!("{}…", s.trim_end())
    }
    pub fn center_k(&mut self, x: f32, y: f32, t: &str, c: Col, k: f32) {
        let w = self.width_k(t, k);
        self.text_k((x - w / 2.0).round(), y, t, c, k, false);
    }
    pub fn over(&self, x: f32, y: f32, w: f32, h: f32) -> bool {
        let (mx, my) = self.mouse;
        mx >= x && my >= y && mx < x + w && my < y + h
    }
    /// Bouton secondaire : contour fin, fond discret qui s'éclaire au survol.
    pub fn button(&mut self, x: f32, y: f32, w: f32, h: f32, t: &str, on: bool) -> bool {
        let hov = on && self.over(x, y, w, h);
        let (fond, bord, texte) = if !on {
            (hex(0x121b2d, 0.55), TRAIT, hex(0x5d6880, 1.0))
        } else if hov {
            (hex(0x1d2a45, 0.96), hex(0x7d8dae, 0.95), CREAM)
        } else {
            (hex(0x111a2c, 0.72), TRAIT, hex(0xdde1ec, 1.0))
        };
        self.rect(x, y, w, h, fond);
        self.frame(x, y, w, h, bord);
        self.center_k(x + w / 2.0, y + (h - 7.0 * 1.25) / 2.0, t, texte, 1.25);
        hov && self.click
    }
    /// Bouton principal : laiton plein, texte sombre. Réservé à l'action première de l'écran.
    pub fn bouton_or(&mut self, x: f32, y: f32, w: f32, h: f32, t: &str, on: bool) -> bool {
        let hov = on && self.over(x, y, w, h);
        let (fond, bord, texte) = if !on {
            (hex(0x182134, 0.92), TRAIT, hex(0x5d6880, 1.0))
        } else if hov {
            (hex(0xf3d493, 1.0), hex(0xfff0c8, 1.0), hex(0x1a1307, 1.0))
        } else {
            (BRASS, hex(0xcaa052, 1.0), hex(0x1a1307, 1.0))
        };
        self.rect(x, y, w, h, fond);
        self.frame(x, y, w, h, bord);
        self.center_k(x + w / 2.0, y + (h - 7.0 * 1.25) / 2.0, t, texte, 1.25);
        hov && self.click
    }
    /// Vrai si la police du launcher possède un glyphe pour ce caractère.
    pub fn glyphe(c: char) -> bool {
        font::glyph(c).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn echelle_garde_la_mise_en_page_minimale() {
        let a = Atlas::new();
        // 640×360 logiques au minimum : la mise en page ne déborde jamais,
        // y compris en 1080p et en 1440×900
        for (w, h) in [
            (1280u32, 720u32),
            (1366, 768),
            (1440, 900),
            (1920, 1080),
            (2560, 1440),
            (3840, 2160),
            (1024, 768),
            (800, 450),
            (640, 360),
        ] {
            let ui = Ui::new(&a, w, h, (0.0, 0.0));
            assert_eq!(ui.s, ui.s.floor(), "facteur entier pour {w}x{h}");
            assert!(
                ui.w >= 640.0 && ui.h >= 360.0,
                "{w}x{h} donne {}x{} logiques",
                ui.w,
                ui.h
            );
        }
        let u = Ui::new(&a, 1920, 1080, (0.0, 0.0));
        assert_eq!((u.s, u.w, u.h), (3.0, 640.0, 360.0));
        let u = Ui::new(&a, 1440, 900, (0.0, 0.0));
        assert_eq!((u.s, u.w, u.h), (2.0, 720.0, 450.0));
        // taille de départ du launcher et taille minimale
        let u = Ui::new(&a, 800, 450, (0.0, 0.0));
        assert_eq!((u.s, u.w, u.h), (1.0, 800.0, 450.0));
        let u = Ui::new(&a, 640, 360, (0.0, 0.0));
        assert_eq!((u.s, u.w, u.h), (1.0, 640.0, 360.0));
    }

    #[test]
    fn textes_ajustes_et_coupes() {
        let a = Atlas::new();
        let ui = Ui::new(&a, 800, 450, (0.0, 0.0));
        assert_eq!(ui.ajuster("court", 400.0, 1.0), "court");
        let long = "Un titre beaucoup trop long pour la place disponible";
        let ajuste = ui.ajuster(long, 100.0, 1.0);
        assert!(ajuste.ends_with('…'));
        assert!(ui.width(&ajuste) <= 100.0, "{}", ui.width(&ajuste));
        let lignes = ui.wrap_k(long, 100.0, 1.2);
        assert!(lignes.len() > 1);
        assert!(lignes.iter().all(|l| ui.width_k(l, 1.2) <= 100.0));
    }
}
