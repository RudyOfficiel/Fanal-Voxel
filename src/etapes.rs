//! Étapes du carnet et drapeaux de progression (lot P3.1-H0).
//!
//! Ce module ne dépend ni de l'interface, ni du rendu, ni de la fenêtre : la
//! progression est de la simulation. Le panneau du carnet reste dans
//! `crate::carnet`, qui réexporte les constantes pour ses appelants existants.
use crate::blocks::*;
use crate::env;
use crate::game::Game;
use crate::items;
use crate::ruins::{self, Lieu};
use crate::survie::Sfx;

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
pub const ORDRE: [usize; 22] = [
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
