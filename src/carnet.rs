//! Carnet du veilleur : étapes, lieux découverts et carte dessinée au fil des pas.
use crate::blocks::*;
use crate::env;
use crate::game::Game;
use crate::gen::{Gen, SEA};
use crate::input::Input;
use crate::inv::BagUi;
use crate::items;
use crate::ruins::{self, Lieu};
use crate::survie::Sfx;
use crate::ui::*;
use winit::keyboard::KeyCode as K;

pub const CASE: i32 = 64;
/// (titre, explication)
pub const PAS: [(&str, &str); 22] = [
    ("Abattre un arbre", "Mains nues, clic gauche maintenu sur un tronc."),
    ("Tailler une pioche", "Sac (E) : tronc, planches, bâtons, puis l'outil."),
    ("Porter une lumière", "Houille et bâton font une torche. Le fanal attend au pied du premier phare."),
    ("Allumer un fourneau", "Huit moellons à l'établi. Il cuit le pain et fond le métal."),
    ("Voir le jour se lever", "L'encre monte la nuit : des murs, de la hauteur ou de la lumière."),
    ("Apprivoiser une bête", "La moutelle aime les baies. Elle vous suivra."),
    ("Trouver un phare éteint", "Les tours sont marquées sur la boussole."),
    ("Rallumer un phare", "Fanal en main pour gravir l'escalier, quatre éclats de luminite au sommet."),
    ("Forger le fer", "Le minerai dort sous la surface. Il faut une pioche de cuivre."),
    ("Ouvrir un caveau", "La dalle violette n'est solide que dans le noir. Approchez une lumière."),
    ("Visiter un hameau", "Les maisons des Veilleurs, vides depuis la première marée."),
    ("Prendre son envol", "Une épave dort non loin. Son cœur réclame deux éclats."),
    ("Marcher sur une île du ciel", "Tout là-haut, un autel garde un trésor."),
    ("Éveiller trois phares", "Chaque phare affaiblit la marée. Quelque chose le sent."),
    ("Rendre l'aube", "Trois phares éveillés, attendez la nuit à ciel ouvert. Un lance-lueur sera utile."),
    ("Tendre un rayon", "Une lentille projette la lumière posée derrière elle. Pierre de veille devant."),
    ("Ramener la vie", "Rallumez les lampadaires d'un hameau. Quelqu'un reviendra, avec de quoi troquer."),
    ("Prendre la mer", "Établi : une barque. Posez-la sur l'eau, clic droit pour embarquer."),
    ("Voyager dans la lumière", "Un vitrail azur devant une lentille : le rayon porte. Les miroirs le font tourner."),
    ("Bâtir en miroir", "Posez une équerre : ce que vous bâtissez autour se reflète de l'autre côté."),
    ("Faire chanter la lumière", "Des carillons sur le trajet d'un rayon : chaque case est un temps, chaque couleur un timbre."),
    ("Adopter une lanterne vivante", "Le gobe-lueur des grottes avale les torches. Offrez-lui en trois : il vous suivra."),
];
/// Ordre de lecture : l'aube ferme la marche.
const ORDRE: [usize; 22] = [
    0, 1, 2, 3, 4, 19, 5, 17, 6, 7, 8, 9, 21, 10, 16, 11, 12, 13, 15, 18, 20, 14,
];
pub const CAVEAU: u32 = 1;
pub const VOL: u32 = 2;
pub const ILE: u32 = 4;
pub const AUBE: u32 = 16;
pub const MER: u32 = 32;
pub const PORTE_AZUR: u32 = 64;
pub const REFLET: u32 = 128;
pub const CHANT: u32 = 256;

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

impl Game {
    pub fn flag(&mut self, f: u32) {
        self.meta.flags |= f;
    }
    fn done(&self, i: usize) -> bool {
        let m = &self.meta;
        let has = |f: &dyn Fn(u16) -> bool| items::count(&self.inv, f) > 0;
        match i {
            0 => has(&|i| (TRONC_AUBIER as u16..=TRONC_SAULE as u16).contains(&i)),
            1 => has(&|i| items::tool(i).is_some_and(|t| t.0 == Tool::Pick)),
            2 => has(&|i| i == TORCHE as u16 || i == LANTERNE as u16) || !self.equipped[1].empty(),
            3 => self.furnaces.values().any(|f| f.burn > 0.0),
            4 => env::day(self.time) > 1 && env::tod(self.time) > 0.25,
            5 => self.mobs.iter().any(|b| b.tame && b.k != crate::gobe::GOBE),
            6 => !m.seen.is_empty() || !m.phares.is_empty(),
            7 => !m.phares.is_empty(),
            8 => has(&|i| i == items::L_FER),
            9 => m.flags & CAVEAU != 0,
            10 => m.lieux.iter().any(|l| l.1 == Lieu::Hameau as u8),
            11 => m.flags & VOL != 0,
            12 => m.flags & ILE != 0,
            13 => m.phares.len() >= 3,
            17 => m.flags & MER != 0,
            18 => m.flags & PORTE_AZUR != 0,
            21 => self.mobs.iter().any(|b| b.tame && b.k == crate::gobe::GOBE),
            20 => m.flags & CHANT != 0,
            19 => m.flags & REFLET != 0,
            16 => !m.habites.is_empty(),
            15 => self.optique.rais.values().any(|r| r.len() >= 6),
            _ => m.flags & AUBE != 0,
        }
    }
    /// Étape possible dans ce monde : celles qui dépendent des ruines et des phares
    /// générés sont masquées quand le monde est créé sans ruines ni phares.
    pub fn pas_actif(&self, i: usize) -> bool {
        !(self.meta.sans_ruines && matches!(i, 6 | 7 | 9 | 10 | 11 | 12 | 16))
    }
    /// Première étape encore à franchir, parmi celles possibles dans ce monde.
    pub fn goal(&self) -> Option<usize> {
        ORDRE
            .into_iter()
            .filter(|i| self.pas_actif(*i))
            .find(|i| self.meta.goals >> i & 1 == 0)
    }
    /// Suivi régulier : étapes, terrain vu, lieux approchés.
    pub fn carnet_step(&mut self) {
        let (x, z) = (self.pl.pos.x.floor() as i32, self.pl.pos.z.floor() as i32);
        self.reveal(x, z, 2);
        for (p, k) in if self.meta.sans_ruines {
            vec![]
        } else {
            ruins::lieux(&self.world.gen, x, z)
        } {
            let d = (p[0] as f64 - self.pl.pos.x).hypot(p[2] as f64 - self.pl.pos.z);
            let r = if k == Lieu::Hameau { 30.0 } else { 16.0 };
            if d < r
                && (p[1] as f64 - self.pl.pos.y).abs() < 24.0
                && !self.meta.lieux.iter().any(|l| l.0 == p)
            {
                self.meta.lieux.push((p, k as u8));
                self.say(match k {
                    Lieu::Hameau => format!("Hameau de {}. Personne ne répond.", ruins::nom(p)),
                    Lieu::Epave => "Une nef échouée. Son cœur est froid, mais entier.".into(),
                    Lieu::Caveau => {
                        "Un cercle de pierres, et une dalle qui boit la lumière.".into()
                    }
                    Lieu::Temple => "Un temple noyé. Ses évents soufflent encore.".into(),
                    Lieu::Autel => "Un autel des Veilleurs, au-dessus du monde.".into(),
                });
                self.sound(Sfx::Phase, None, 0.6);
                if k == Lieu::Autel {
                    self.flag(ILE);
                }
            }
        }
        if self.meta.creative {
            return;
        }
        for i in 0..PAS.len() {
            if self.meta.goals >> i & 1 == 0 && self.done(i) {
                self.meta.goals |= 1 << i;
                self.fait = Some((i, 5.0));
                self.sound(Sfx::Sleep, None, 0.55);
                break;
            }
        }
    }
    pub fn reveal(&mut self, x: i32, z: i32, r: i32) {
        let (cx, cz) = (x.div_euclid(CASE), z.div_euclid(CASE));
        for dz in -r..=r {
            for dx in -r..=r {
                if dx * dx + dz * dz <= r * r + 1 {
                    self.meta.vu.insert(((cx + dx) as i16, (cz + dz) as i16));
                }
            }
        }
    }
}

fn teinte(g: &Gen, x: i32, z: i32, st: i32) -> [f32; 3] {
    let (h, c) = g.far(x, z);
    let s = g.surf(x, z).h;
    if s < SEA as f32 {
        let d = ((SEA as f32 - s) / 26.0).clamp(0.0, 1.0);
        let band = if ((SEA as f32 - s) / 6.0).fract() < 0.18 {
            0.03
        } else {
            0.0
        };
        return [
            0.36 - 0.22 * d + band,
            0.58 - 0.26 * d + band,
            0.66 - 0.18 * d + band,
        ];
    }
    let (h2, _) = g.far(x + st, z + st);
    let k = 1.0 + ((h - h2) * 0.05).clamp(-0.22, 0.22);
    // encres sur papier : couleurs rabattues vers le crème
    let p = [0.93, 0.88, 0.76];
    std::array::from_fn(|i| ((c[i] * 0.72 + p[i] * 0.28) * k).clamp(0.0, 1.0))
}

impl BagUi {
    pub fn carnet(&mut self, ui: &mut Ui, g: &mut Game, inp: &Input) {
        let (pw, ph) = (372.0f32.min(ui.w - 12.0), 214.0);
        let (x0, y0) = (((ui.w - pw) / 2.0).floor(), ((ui.h - ph) / 2.0).floor());
        ui.panel(x0, y0, pw, ph);
        ui.text(x0 + 12.0, y0 + 10.0, "CARNET DU VEILLEUR", BRASS);
        for (i, t) in ["Étapes", "Carte", "Album", "Chant"].iter().enumerate() {
            if ui.button(
                x0 + pw - 198.0 + i as f32 * 48.0,
                y0 + 6.0,
                44.0,
                14.0,
                t,
                self.page != i as u8,
            ) {
                self.page = i as u8;
                self.carnet_msg.clear();
            }
        }
        match self.page {
            0 => self.etapes(ui, g, x0, y0, pw),
            1 => self.carte(ui, g, inp, x0, y0, pw, ph),
            2 => self.album_page(ui, g, x0, y0, pw, ph),
            _ => self.melodie_page(ui, g, inp, x0, y0, pw, ph),
        }
    }
    /// Charge la photo courante de l'album dans un coin libre de l'atlas (256x144).
    pub fn album_preparer(&mut self, r: &crate::render::Renderer) {
        let list = crate::album::liste();
        if list.is_empty() {
            self.album_vu = None;
            return;
        }
        self.album_i = self.album_i.min(list.len() - 1);
        let p = &list[self.album_i];
        if self.album_vu.as_ref() == Some(p) {
            return;
        }
        let px = match crate::render::load_png(p) {
            Some((w, h, px)) if w > 0 && h > 0 => crate::render::reduire(w, h, &px, 256, 144),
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
        self.album_vu = Some(p.clone());
    }
    fn album_page(&mut self, ui: &mut Ui, g: &mut Game, x0: f32, y0: f32, pw: f32, ph: f32) {
        let list = crate::album::liste();
        if list.is_empty() {
            ui.center(
                x0 + pw / 2.0,
                y0 + 88.0,
                "Aucune photo pour l'instant.",
                CREAM,
            );
            ui.center(
                x0 + pw / 2.0,
                y0 + 106.0,
                "En jeu, F2 enregistre une photo dans mondes/photos.",
                DIM,
            );
            return;
        }
        self.album_i = self.album_i.min(list.len() - 1);
        let p = list[self.album_i].clone();
        let (iw, ih) = (224.0, 126.0);
        let ix = x0 + ((pw - iw) / 2.0).floor();
        let iy = y0 + 30.0;
        ui.rect(ix - 2.0, iy - 2.0, iw + 4.0, ih + 4.0, hex(0xb98a4a, 1.0));
        ui.rect(ix - 1.0, iy - 1.0, iw + 2.0, ih + 2.0, hex(0x10162a, 1.0));
        let vy = crate::ui::ATLAS - 2 * 144;
        ui.quad(
            [ix, iy, iw, ih],
            [0.0, vy as f32, 256.0, 144.0],
            [[1.0; 4]; 2],
        );
        let nom = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ui.text(
            x0 + 12.0,
            y0 + 163.0,
            &format!("{} / {} · {}", self.album_i + 1, list.len(), nom),
            DIM,
        );
        if ui.button(x0 + 12.0, y0 + 178.0, 26.0, 16.0, "‹", list.len() > 1) {
            self.album_i = (self.album_i + list.len() - 1) % list.len();
            self.carnet_msg.clear();
        }
        if ui.button(x0 + 42.0, y0 + 178.0, 26.0, 16.0, "›", list.len() > 1) {
            self.album_i = (self.album_i + 1) % list.len();
            self.carnet_msg.clear();
        }
        if ui.button(x0 + 84.0, y0 + 178.0, 74.0, 16.0, "Encadrer", true) {
            self.carnet_msg = match g.encadrer_photo(&p) {
                Ok(_) => "Photo encadrée dans le monde.".into(),
                Err(e) => e,
            };
        }
        if ui.button(x0 + 164.0, y0 + 178.0, 76.0, 16.0, "Supprimer", true) {
            if crate::album::supprimer(&p) {
                self.carnet_msg = "Photo supprimée.".into();
                self.album_vu = None;
                let n = crate::album::liste().len();
                if n == 0 {
                    self.album_i = 0;
                } else {
                    self.album_i = self.album_i.min(n - 1);
                }
            } else {
                self.carnet_msg = "Suppression impossible.".into();
            }
        }
        if !self.carnet_msg.is_empty() {
            let c = if self.carnet_msg.contains("impossible")
                || self.carnet_msg.starts_with("Il faut")
            {
                hex(0xe08a6a, 1.0)
            } else {
                TEAL
            };
            ui.text(x0 + 246.0, y0 + 163.0, &clip(&self.carnet_msg, 24), c);
        }
        ui.text(
            x0 + 12.0,
            y0 + ph - 16.0,
            "F2 en jeu enregistre une photo · Échap ferme le carnet",
            DIM,
        );
    }
    fn melodie_page(
        &mut self,
        ui: &mut Ui,
        g: &mut Game,
        _inp: &Input,
        x0: f32,
        y0: f32,
        _pw: f32,
        ph: f32,
    ) {
        g.melodie_init();
        let court = |n: u8| -> String {
            if n >= crate::chant::NOTES {
                "·".into()
            } else {
                format!("{}", n + 1)
            }
        };
        ui.text(
            x0 + 12.0,
            y0 + 30.0,
            "Seize temps · un clic : note suivante, clic droit : silence",
            DIM,
        );
        self.chant_sel = self.chant_sel.min(crate::chant::MELODIE_PAS - 1);
        for i in 0..crate::chant::MELODIE_PAS {
            let x = x0 + 12.0 + i as f32 * 21.0;
            let y = y0 + 44.0;
            let n = g
                .meta
                .melodie
                .get(i)
                .copied()
                .unwrap_or(crate::chant::MELODIE_SILENCE);
            let hov = ui.over(x, y, 19.0, 19.0);
            ui.rect(
                x,
                y,
                19.0,
                19.0,
                if hov {
                    hex(0x3b4a6e, 0.98)
                } else if n < crate::chant::NOTES {
                    hex(0x33415f, 0.95)
                } else {
                    hex(0x1f2840, 0.85)
                },
            );
            ui.frame(
                x,
                y,
                19.0,
                19.0,
                if i == self.chant_sel { BRASS } else { LINE },
            );
            ui.center(
                x + 9.5,
                y + 6.0,
                &court(n),
                if n < crate::chant::NOTES { CREAM } else { DIM },
            );
            if hov && (ui.click || ui.rclick) {
                let v = if n >= crate::chant::NOTES {
                    15
                } else {
                    n as usize
                };
                let nv = if ui.click {
                    (v + 1) % 16
                } else {
                    (v + 15) % 16
                };
                g.meta.melodie[i] = if nv == 15 {
                    crate::chant::MELODIE_SILENCE
                } else {
                    nv as u8
                };
                self.chant_sel = i;
            }
        }
        let sel = g.meta.melodie[self.chant_sel];
        let sel_txt = if sel < crate::chant::NOTES {
            crate::chant::nom(sel)
        } else {
            "silence".into()
        };
        ui.text(
            x0 + 12.0,
            y0 + 68.0,
            &format!("Temps {} : {}", self.chant_sel + 1, sel_txt),
            CREAM,
        );
        ui.text(x0 + 12.0, y0 + 84.0, "Timbre des vitraux", DIM);
        for (i, t) in ["Clair", "Garance", "Mousse", "Azur"].iter().enumerate() {
            let x = x0 + 12.0 + i as f32 * 72.0;
            if ui.button(x, y0 + 96.0, 68.0, 18.0, t, true) {
                g.meta.timbre_melodie = i as u8;
            }
            if g.meta.timbre_melodie & 3 == i as u8 {
                ui.frame(x, y0 + 96.0, 68.0, 18.0, BRASS);
            }
        }
        let y = y0 + 122.0;
        if ui.button(
            x0 + 12.0,
            y,
            72.0,
            18.0,
            if g.melodie_jouant {
                "Arrêter"
            } else {
                "Écouter"
            },
            true,
        ) {
            if g.melodie_jouant {
                g.melodie_arreter();
            } else {
                g.melodie_jouer();
            }
        }
        if ui.button(x0 + 90.0, y, 58.0, 18.0, "Effacer", true) {
            g.melodie_effacer();
            self.carnet_msg = "Mélodie effacée.".into();
        }
        if ui.button(x0 + 154.0, y, 66.0, 18.0, "Partager", true) {
            self.carnet_msg = match g.melodie_partager() {
                Ok(_) => "Mélodie écrite dans mondes/melodie.txt.".into(),
                Err(e) => e,
            };
        }
        if ui.button(x0 + 226.0, y, 62.0, 18.0, "Charger", true) {
            self.carnet_msg = match g.melodie_charger() {
                Ok(()) => "Mélodie chargée.".into(),
                Err(e) => e,
            };
        }
        ui.text(
            x0 + 12.0,
            y0 + 146.0,
            &format!("Code : {}", clip(&g.melodie_code(), 44)),
            DIM,
        );
        if !self.carnet_msg.is_empty() {
            ui.text(x0 + 12.0, y0 + 160.0, &clip(&self.carnet_msg, 58), TEAL);
        }
        ui.text(
            x0 + 12.0,
            y0 + ph - 16.0,
            "Un temps = 0,32 s · Partager et Charger passent par mondes/melodie.txt",
            DIM,
        );
    }
    fn etapes(&mut self, ui: &mut Ui, g: &Game, x0: f32, y0: f32, pw: f32) {
        let next = g.goal();
        let mut over = next;
        let dispo: Vec<usize> = ORDRE.into_iter().filter(|i| g.pas_actif(*i)).collect();
        for (n, i) in dispo.iter().copied().enumerate() {
            let t = PAS[i].0;
            let cw = ((pw - 20.0) / 2.0).floor();
            let (x0, y) = (
                x0 + (n / 11) as f32 * cw,
                y0 + 30.0 + (n % 11) as f32 * 13.0,
            );
            let ok = g.meta.goals >> i & 1 == 1;
            if ui.over(x0 + 10.0, y - 2.0, cw - 2.0, 13.0) {
                over = Some(i);
            }
            let c = if ok {
                [0.62, 0.72, 0.60, 1.0]
            } else if Some(i) == next {
                CREAM
            } else {
                [0.50, 0.55, 0.68, 1.0]
            };
            if Some(i) == over {
                ui.rect(x0 + 10.0, y - 2.0, cw - 2.0, 13.0, hex(0x3b4a6e, 0.55));
            }
            ui.frame(x0 + 14.0, y + 1.0, 6.0, 6.0, if ok { BRASS } else { LINE });
            if ok {
                ui.rect(x0 + 15.0, y + 2.0, 4.0, 4.0, BRASS);
            }
            ui.text(x0 + 26.0, y, t, c);
        }
        let n = dispo
            .iter()
            .filter(|i| g.meta.goals >> **i & 1 == 1)
            .count();
        ui.right(
            x0 + pw - 14.0,
            y0 + 200.0,
            &format!("{n}/{}", dispo.len()),
            BRASS,
        );
        ui.rect(x0 + 10.0, y0 + 174.0, pw - 20.0, 1.0, LINE);
        // une explication longue prend deux lignes
        let dit = ui.wrap(
            over.map_or("L'aube est revenue. Le monde est à vous.", |i| PAS[i].1),
            pw - 28.0,
        );
        for (k, l) in dit.iter().take(2).enumerate() {
            ui.text(
                x0 + 14.0,
                y0 + if dit.len() > 1 { 178.0 } else { 183.0 } + k as f32 * 10.0,
                l,
                CREAM,
            );
        }
        let lieux = if g.meta.sans_ruines {
            format!("Phares bâtis {}", g.meta.phares.len())
        } else {
            let l = &g.meta.lieux;
            let c = |k: Lieu| l.iter().filter(|l| l.1 == k as u8).count();
            format!(
                "Phares {} · hameaux {} · caveaux {} · épaves {} · autels {}",
                g.meta.phares.len(),
                c(Lieu::Hameau),
                c(Lieu::Caveau),
                c(Lieu::Epave),
                c(Lieu::Autel)
            )
        };
        ui.text(x0 + 14.0, y0 + 200.0, &lieux, DIM);
    }
    #[allow(clippy::too_many_arguments)]
    fn carte(
        &mut self,
        ui: &mut Ui,
        g: &mut Game,
        inp: &Input,
        x0: f32,
        y0: f32,
        pw: f32,
        ph: f32,
    ) {
        let px = 3.0;
        let (mx, my, mw, mh) = (
            x0 + 12.0,
            y0 + 26.0,
            ((pw - 24.0) / px).floor() * px,
            ((ph - 68.0) / px).floor() * px,
        );
        self.zoom = (self.zoom - inp.wheel as i32).clamp(0, 3);
        let st = 4 << self.zoom;
        let (nx, nz) = ((mw / px) as i32, (mh / px) as i32);
        let (cx, cz) = (
            (g.pl.pos.x / st as f64).floor() as i32,
            (g.pl.pos.z / st as f64).floor() as i32,
        );
        ui.rect(mx - 1.0, my - 1.0, mw + 2.0, mh + 2.0, hex(0xb98a4a, 1.0));
        ui.rect(mx, my, mw, mh, hex(0x2a2f45, 1.0));
        if self.tiles.len() > 60000 {
            self.tiles.clear();
        }
        let mut left = 900;
        for j in 0..nz {
            // les cases voisines de même teinte forment un seul rectangle
            let mut run: Option<(i32, [u8; 3])> = None;
            for i in 0..=nx {
                let mut c = None;
                if i < nx {
                    let (qx, qz) = (cx - nx / 2 + i, cz - nz / 2 + j);
                    let (wx, wz) = (qx * st, qz * st);
                    if g.meta
                        .vu
                        .contains(&(wx.div_euclid(CASE) as i16, wz.div_euclid(CASE) as i16))
                    {
                        let k = (qx, qz, st);
                        if !self.tiles.contains_key(&k) && left > 0 {
                            left -= 1;
                            self.tiles.insert(
                                k,
                                teinte(&g.world.gen, wx, wz, st).map(|v| (v * 42.0) as u8 * 6),
                            );
                        }
                        c = self.tiles.get(&k).copied();
                    }
                }
                if run.map(|r| r.1) != c {
                    if let Some((a, k)) = run {
                        ui.rect(
                            mx + a as f32 * px,
                            my + j as f32 * px,
                            (i - a) as f32 * px,
                            px,
                            [
                                k[0] as f32 / 255.0,
                                k[1] as f32 / 255.0,
                                k[2] as f32 / 255.0,
                                1.0,
                            ],
                        );
                    }
                    run = c.map(|k| (i, k));
                }
            }
        }
        let at = |p: [f64; 2]| {
            let (x, y) = (
                mx + ((p[0] / st as f64) - (cx - nx / 2) as f64) as f32 * px,
                my + ((p[1] / st as f64) - (cz - nz / 2) as f64) as f32 * px,
            );
            (x > mx + 3.0 && y > my + 3.0 && x < mx + mw - 3.0 && y < my + mh - 3.0)
                .then_some((x.round(), y.round()))
        };
        let mut tip: Option<String> = None;
        let mut mark = |ui: &mut Ui, p: [f64; 2], c: Col, s: f32, name: String| {
            if let Some((x, y)) = at(p) {
                ui.rect(
                    x - s - 1.0,
                    y - s - 1.0,
                    s * 2.0 + 2.0,
                    s * 2.0 + 2.0,
                    hex(0x141a2b, 1.0),
                );
                ui.rect(x - s, y - s, s * 2.0, s * 2.0, c);
                if ui.over(x - 5.0, y - 5.0, 10.0, 10.0) {
                    tip = Some(name);
                }
            }
        };
        for (p, k) in &g.meta.lieux {
            let (c, n) = match k {
                0 => (hex(0x9b7bff, 1.0), "Caveau".to_string()),
                1 => (hex(0xbfe8ff, 1.0), "Autel".to_string()),
                4 => (hex(0x4fd0e0, 1.0), "Temple noyé".to_string()),
                2 => (hex(0xd98a4e, 1.0), format!("Hameau de {}", ruins::nom(*p))),
                _ => (hex(0x63d2c0, 1.0), "Épave".to_string()),
            };
            mark(ui, [p[0] as f64, p[2] as f64], c, 1.5, n);
        }
        for (p, n) in &g.meta.balises {
            mark(
                ui,
                [p[0] as f64, p[2] as f64],
                hex(0xff8a5a, 1.0),
                2.0,
                format!("Balise : {n}"),
            );
        }
        for (p, lit) in &g.near_ph {
            if *lit
                || g.meta.seen.contains(p)
                || g.meta
                    .vu
                    .contains(&(p[0].div_euclid(CASE) as i16, p[2].div_euclid(CASE) as i16))
            {
                mark(
                    ui,
                    [p[0] as f64, p[2] as f64],
                    if *lit {
                        hex(0xffd76a, 1.0)
                    } else {
                        hex(0x8a93a8, 1.0)
                    },
                    2.5,
                    format!(
                        "Phare de {}{}",
                        ruins::nom(*p),
                        if *lit { "" } else { ", éteint" }
                    ),
                );
            }
        }
        for n in &g.nefs {
            mark(
                ui,
                [n.pos.x, n.pos.z],
                hex(0x63e0ff, 1.0),
                2.0,
                "Votre nef".into(),
            );
        }
        for b in &g.barques {
            mark(
                ui,
                [b.p.x, b.p.z],
                hex(0xc99a48, 1.0),
                1.5,
                "Votre barque".into(),
            );
        }
        mark(
            ui,
            [g.meta.spawn[0], g.meta.spawn[2]],
            hex(0xf6efe2, 1.0),
            1.5,
            "Point de retour".into(),
        );
        // le joueur : une flèche qui pointe où il regarde
        if let Some((x, y)) = at([g.pl.pos.x, g.pl.pos.z]) {
            let (s, c) = g.pl.yaw.sin_cos();
            ui.rect(
                (x - 4.0).round(),
                (y - 4.0).round(),
                8.0,
                8.0,
                hex(0x141a2b, 0.75),
            );
            for k in -2..=7 {
                let w = if k < 0 { 3.0 } else { 4.0 - k as f32 * 0.5 };
                ui.rect(
                    (x - s * k as f32 - w / 2.0).round(),
                    (y - c * k as f32 - w / 2.0).round(),
                    w.max(1.0),
                    w.max(1.0),
                    RED,
                );
            }
        }
        // --- balises : nom, pose à la position du joueur, retrait de la dernière
        let by = y0 + ph - 42.0;
        let (bx, bw) = (x0 + 12.0, 146.0);
        if inp.hit(K::KeyB) {
            self.balise_focus = true;
        }
        let survol = ui.over(bx, by, bw, 16.0);
        if ui.click && survol {
            self.balise_focus = true;
        }
        if self.balise_focus {
            for c in inp.text.chars().filter(|c| {
                !c.is_control()
                    && (c.is_ascii_alphanumeric() || " -_'.".contains(*c))
                    && crate::font::glyph(*c).is_some()
            }) {
                if self.balise_nom.chars().count() < 20 {
                    self.balise_nom.push(c);
                }
            }
            if inp.hit(K::Backspace) {
                self.balise_nom.pop();
            }
        }
        ui.rect(bx, by, bw, 16.0, hex(0x0c1120, 0.95));
        ui.frame(
            bx,
            by,
            bw,
            16.0,
            if self.balise_focus { BRASS } else { LINE },
        );
        if self.balise_nom.is_empty() && !self.balise_focus {
            ui.text(
                bx + 5.0,
                by + 4.0,
                "Nom de la balise (B)",
                [0.55, 0.60, 0.72, 0.75],
            );
        } else {
            let s = if self.balise_focus && (g.clock * 2.0) as i32 % 2 == 0 {
                format!("{}_", self.balise_nom)
            } else {
                self.balise_nom.clone()
            };
            ui.text(bx + 5.0, by + 4.0, &clip(&s, 26), CREAM);
        }
        let poser = ui.button(bx + bw + 4.0, by, 44.0, 16.0, "Poser", true)
            || (self.balise_focus && inp.hit(K::Enter));
        if poser {
            let nom = if self.balise_nom.trim().is_empty() {
                format!("Balise {}", g.meta.balises.len() + 1)
            } else {
                self.balise_nom.trim().to_string()
            };
            let p = [
                g.pl.pos.x.floor() as i32,
                g.pl.pos.y.floor() as i32,
                g.pl.pos.z.floor() as i32,
            ];
            if g.meta.balises.len() < 64 {
                g.meta.balises.push((p, nom.clone()));
                self.carnet_msg = format!("Balise « {nom} » posée.");
            }
            self.balise_nom.clear();
            self.balise_focus = false;
        }
        if ui.button(
            bx + bw + 52.0,
            by,
            48.0,
            16.0,
            "Suppr.",
            !g.meta.balises.is_empty(),
        ) && g.meta.balises.pop().is_some()
        {
            self.carnet_msg = "Dernière balise retirée.".into();
        }
        ui.right(
            bx + pw - 24.0,
            by + 4.0,
            &format!("Balises : {}", g.meta.balises.len()),
            DIM,
        );
        if !self.carnet_msg.is_empty() {
            ui.text(
                bx + pw - 24.0 - 80.0,
                by - 12.0,
                &clip(&self.carnet_msg, 28),
                TEAL,
            );
        }
        if let Some(t) = tip {
            let m = ui.mouse;
            crate::inv::bubble(ui, m.0 + 8.0, m.1 + 6.0, &[(t, CREAM)]);
        }
        ui.text(
            x0 + 12.0,
            y0 + ph - 16.0,
            &format!(
                "Molette : échelle · {} blocs de large · B : balise",
                nx * st
            ),
            DIM,
        );
        ui.right(
            x0 + pw - 12.0,
            y0 + ph - 16.0,
            &format!("x {:.0} · z {:.0}", g.pl.pos.x, g.pl.pos.z),
            DIM,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Meta;

    #[test]
    fn carnet_sans_ruines_masque_les_etapes_impossibles() {
        let d = std::env::temp_dir().join(format!("fanal-carnet-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut g = Game::open(
            Some(d.join("sans")),
            Meta {
                sans_ruines: true,
                ..Default::default()
            },
            2,
        );
        assert!(g.pas_actif(0));
        for i in [6, 7, 9, 10, 11, 12, 16] {
            assert!(!g.pas_actif(i), "étape {i} liée aux ruines");
        }
        // 0 à 5, 17 (prendre la mer) et 19 (bâtir en miroir) faits : l'étape suivante saute 6 et 7
        for i in [0usize, 1, 2, 3, 4, 5, 17, 19] {
            g.meta.goals |= 1 << i;
        }
        assert_eq!(g.goal(), Some(8));
        let g2 = Game::open(
            Some(d.join("avec")),
            Meta {
                seed: 2,
                ..Default::default()
            },
            2,
        );
        assert!(g2.pas_actif(6) && g2.pas_actif(10) && g2.pas_actif(16));
        assert_eq!(g2.goal(), Some(0));
        let _ = std::fs::remove_dir_all(&d);
    }
}
