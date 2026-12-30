//! La lumière qui chante. Une impulsion parcourt chaque rayon, une case par temps ; elle fait sonner
//! les carillons qu'elle traverse. La couleur du rayon donne le timbre, sa longueur donne la boucle,
//! et tous les rayons battent ensemble.
use crate::blocks::*;
use crate::game::Game;
use crate::geometrie_types::EV;
use crate::mobs::{ECHASSIER, MOUTELLE};
use crate::models;
use crate::survie::Sfx;
use glam::{DVec3, IVec3, Vec3};
use rustc_hash::FxHashMap;

/// Cases parcourues par seconde.
pub const CADENCE: f64 = 6.0;
pub const NOTES: u8 = 15;
/// Composeur de carillons : seize temps, pas de 0,32 s, 255 = silence.
pub const MELODIE_PAS: usize = 16;
pub const MELODIE_SILENCE: u8 = 255;
pub const MELODIE_CADENCE: f32 = 0.32;
/// Gamme majeure, en demi-tons depuis le ré.
pub const GAMME: [i32; 15] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16, 17, 19, 21, 23, 24];
const NOMS: [&str; 7] = ["ré", "mi", "fa dièse", "sol", "la", "si", "do dièse"];

#[derive(Default)]
pub struct Chant {
    /// lentille -> longueur de la boucle, pour les rayons qui portent un carillon
    pub boucles: FxHashMap<[i32; 3], usize>,
    pub temps: f64,
    pas: i64,
    /// secondes depuis lesquelles la musique du jeu doit encore se taire
    pub vif: f32,
}
pub fn nom(n: u8) -> String {
    format!(
        "{} {}",
        NOMS[(n % 7) as usize],
        ["grave", "médium", "aigu"][(n / 7).min(2) as usize]
    )
}
/// Boucle d'un rayon : sa longueur, arrondie à quatre temps.
pub fn boucle(n: usize) -> usize {
    n.div_ceil(4).max(1) * 4
}

/// Décode un code `FANAL-MEL-1-<timbre>-<16 notes en hexadécimal>` sans jamais paniquer,
/// même avec des octets non ASCII ou un code abîmé.
pub fn decoder_melodie(code: &str) -> Result<(u8, Vec<u8>), String> {
    let p: Vec<&str> = code.trim().split('-').collect();
    if p.len() != 5 || p[0] != "FANAL" || p[1] != "MEL" || p[2] != "1" {
        return Err("Code de mélodie inconnu.".into());
    }
    let timbre: u8 = p[3].parse().map_err(|_| "Timbre invalide.".to_string())?;
    if timbre > 3 || p[4].len() != MELODIE_PAS * 2 || !p[4].is_ascii() {
        return Err("Code de mélodie trop court ou invalide.".into());
    }
    let mut v = Vec::with_capacity(MELODIE_PAS);
    for i in 0..MELODIE_PAS {
        let n = u8::from_str_radix(&p[4][i * 2..i * 2 + 2], 16)
            .map_err(|_| "Note invalide.".to_string())?;
        if n >= NOTES && n != MELODIE_SILENCE {
            return Err("Note hors gamme.".into());
        }
        v.push(n);
    }
    Ok((timbre, v))
}

impl Game {
    /// Repère les rayons qui portent des carillons.
    pub fn chant_liste(&mut self) {
        let j = &mut self.joueurs[self.local];
        j.chant.boucles.clear();
        let mut boucles = vec![];
        for (k, v) in &j.optique.rais {
            if v.iter()
                .any(|q| !q.m && id(self.world.get(q.p.x, q.p.y, q.p.z)) == CARILLON)
            {
                boucles.push((*k, boucle(v.len())));
            }
        }
        j.chant.boucles.extend(boucles);
    }
    pub fn chant_step(&mut self, dt: f32) {
        self.chant.vif = (self.chant.vif - dt).max(0.0);
        if self.chant.boucles.is_empty() {
            return;
        }
        self.chant.temps += dt as f64 * CADENCE;
        let pas = self.chant.temps.floor() as i64;
        if pas == self.chant.pas {
            return;
        }
        self.chant.pas = pas;
        let mut touches = vec![];
        for (k, n) in &self.chant.boucles {
            let Some(q) = self
                .optique
                .rais
                .get(k)
                .and_then(|v| v.get(pas.rem_euclid(*n as i64) as usize))
            else {
                continue;
            };
            let s = self.world.get(q.p.x, q.p.y, q.p.z);
            if id(s) == CARILLON && !touches.contains(&(q.p, meta(s), q.c)) {
                touches.push((q.p, meta(s), q.c));
            }
        }
        for (p, n, c) in touches {
            self.sonner(p, n, c);
            self.flag(crate::etapes::CHANT);
        }
    }
    /// Prépare la grille de seize temps du composeur.
    pub fn melodie_init(&mut self) {
        if self.meta.melodie.len() != MELODIE_PAS {
            self.meta.melodie.resize(MELODIE_PAS, MELODIE_SILENCE);
        }
    }
    fn melodie_note(&mut self, i: usize) {
        let n = self.meta.melodie.get(i).copied().unwrap_or(MELODIE_SILENCE);
        if n < NOTES {
            self.sound(
                Sfx::Note(n, self.meta.timbre_melodie & 3),
                Some(self.pl.pos + DVec3::Y * 1.2),
                0.95,
            );
            self.chant.vif = 4.0;
        }
    }
    /// Rejoue la grille depuis le premier temps.
    pub fn melodie_jouer(&mut self) {
        self.melodie_init();
        self.melodie_jouant = true;
        self.melo_t = 0.0;
        self.melo_i = 0;
        self.melodie_note(0);
    }
    pub fn melodie_arreter(&mut self) {
        self.melodie_jouant = false;
    }
    pub fn melodie_effacer(&mut self) {
        self.melodie_arreter();
        self.meta.melodie = vec![MELODIE_SILENCE; MELODIE_PAS];
    }
    /// Avance la lecture ; appelé à chaque image par `Game::update`.
    pub fn melodie_step(&mut self, dt: f32) {
        if !self.melodie_jouant {
            return;
        }
        self.melodie_init();
        self.melo_t += dt.max(0.0);
        let mut garde = 0;
        while self.melo_t >= MELODIE_CADENCE && garde < MELODIE_PAS + 1 {
            self.melo_t -= MELODIE_CADENCE;
            garde += 1;
            self.melo_i += 1;
            if self.melo_i >= MELODIE_PAS {
                self.melodie_jouant = false;
                self.melo_i = 0;
                break;
            }
            self.melodie_note(self.melo_i);
        }
    }
    /// Code court et lisible pour partager une mélodie.
    pub fn melodie_code(&self) -> String {
        let mut s = format!("FANAL-MEL-1-{}-", self.meta.timbre_melodie & 3);
        for i in 0..MELODIE_PAS {
            let n = self.meta.melodie.get(i).copied().unwrap_or(MELODIE_SILENCE);
            s.push_str(&format!("{:02x}", n));
        }
        s
    }
    /// Lit un code `FANAL-MEL-1-<timbre>-<16 notes en hexadécimal>`.
    pub fn melodie_decoder(&mut self, code: &str) -> Result<(), String> {
        let (timbre, v) = decoder_melodie(code)?;
        self.meta.timbre_melodie = timbre;
        self.meta.melodie = v;
        Ok(())
    }
    /// Écrit la mélodie dans `mondes/melodie.txt` et renvoie son code.
    pub fn melodie_partager(&mut self) -> Result<String, String> {
        self.melodie_init();
        let code = self.melodie_code();
        let root = crate::save::root();
        std::fs::create_dir_all(&root).map_err(|e| format!("Dossier impossible : {e}"))?;
        std::fs::write(root.join("melodie.txt"), &code)
            .map_err(|e| format!("Écriture impossible : {e}"))?;
        Ok(code)
    }
    pub fn melodie_charger(&mut self) -> Result<(), String> {
        let root = crate::save::root();
        let code = std::fs::read_to_string(root.join("melodie.txt"))
            .map_err(|_| "Aucune mélodie partagée dans mondes/melodie.txt.".to_string())?;
        self.melodie_decoder(&code)
    }
    /// Fait sonner un carillon : son, étincelles, et les bêtes sautent en mesure.
    pub fn sonner(&mut self, p: IVec3, n: u8, c: u8) {
        let o = p.as_dvec3() + DVec3::splat(0.5);
        self.sound(Sfx::Note(n.min(NOTES - 1), c & 3), Some(o), 1.0);
        self.chant.vif = 4.0;
        let col = [
            [1.0, 0.82, 0.45],
            [1.0, 0.35, 0.2],
            [0.5, 1.0, 0.4],
            [0.4, 0.75, 1.0],
        ][(c & 3) as usize];
        for _ in 0..5 {
            let r = Vec3::new(self.rng.f() - 0.5, self.rng.f(), self.rng.f() - 0.5);
            self.spark(
                o + r.as_dvec3() * 0.3,
                r * Vec3::new(1.4, 1.2, 1.4) + Vec3::Y * 0.5,
                col,
                0.045,
                0.9,
                -0.3,
                true,
            );
        }
        for m in &mut self.mobs {
            if matches!(m.k, MOUTELLE | ECHASSIER)
                && m.dead == 0.0
                && m.ground
                && (m.p - o).length() < 14.0
                && self.rng.f() < 0.6
            {
                m.vel.y = if m.k == MOUTELLE { 4.2 } else { 3.2 };
                m.yaw += (self.rng.f() - 0.5) * 1.6;
            }
        }
    }
    /// Règle la note du carillon visé.
    pub fn accorder(&mut self, p: IVec3, d: i8) {
        let s = self.world.get(p.x, p.y, p.z);
        self.note = (meta(s) as i8 + d).rem_euclid(NOTES as i8) as u8;
        self.put(p, state(CARILLON, self.note));
        self.say(format!("Carillon : {}.", nom(self.note)));
        self.sonner(p, self.note, 0);
    }
    /// L'impulsion : une perle de lumière qui court sur le rayon.
    pub fn chant_geo(&self, cam: DVec3, out: &mut Vec<EV>) {
        for (k, n) in &self.chant.boucles {
            let Some(v) = self.optique.rais.get(k) else {
                continue;
            };
            let t = self.chant.temps.rem_euclid(*n as f64);
            let i = t as usize;
            if i >= v.len() {
                continue;
            }
            // au début de son temps, la perle est au centre de la case
            let a = v[i].p.as_dvec3();
            let b = v
                .get(i + 1)
                .map_or(a + v[i].d.as_dvec3() * 0.5, |q| q.p.as_dvec3());
            let c = (a.lerp(b, t.fract()) + DVec3::splat(0.5) - cam).as_vec3();
            if c.length() > 90.0 {
                continue;
            }
            let col = [
                [255u8, 226, 160],
                [255, 120, 80],
                [170, 255, 140],
                [150, 210, 255],
            ][(v[i].c & 3) as usize];
            for (r, al) in [(0.075f32, 255u8), (0.13, 90)] {
                models::cuboid(
                    c - Vec3::splat(r),
                    c + Vec3::splat(r),
                    [col[0], col[1], col[2], al],
                    models::LUM,
                    out,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code_valide() -> String {
        let notes: String = (0..15).map(|i| format!("{i:02x}")).collect();
        format!("FANAL-MEL-1-2-{notes}ff")
    }

    #[test]
    fn code_melodie_valide_se_decode() {
        let (timbre, notes) = decoder_melodie(&code_valide()).unwrap();
        assert_eq!(timbre, 2);
        assert_eq!(notes.len(), MELODIE_PAS);
        assert_eq!(notes[0], 0);
        assert_eq!(notes[14], 14);
        assert_eq!(notes[15], MELODIE_SILENCE);
    }

    #[test]
    fn code_melodie_malforme_ne_panique_pas() {
        // 32 octets non ASCII : l'ancien découpage par octets paniquait
        let multi = format!("FANAL-MEL-1-0-{}", "é".repeat(MELODIE_PAS));
        assert_eq!(multi.len(), "FANAL-MEL-1-0-".len() + MELODIE_PAS * 2);
        assert!(decoder_melodie(&multi).is_err());
        assert!(decoder_melodie(&format!("FANAL-MEL-1-0-{}", "z".repeat(32))).is_err());
        assert!(decoder_melodie("FANAL-MEL-1-9-00000000000000000000000000000000").is_err());
        assert!(decoder_melodie("FANAL-MEL-1-0-trop-court").is_err());
        assert!(decoder_melodie("autre-chose").is_err());
        let hors = format!("FANAL-MEL-1-0-{}0f{}", "00".repeat(15), "");
        assert!(decoder_melodie(&hors).is_err(), "note 0f hors gamme");
    }
}
