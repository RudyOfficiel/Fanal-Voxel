//! État des entrées, alimenté par la fenêtre ou par un scénario de test.
//!
//! `Input` reste le type du client graphique (touches winit, texte, souris).
//! `Input::commandes()` le traduit en `EntreeSimulation` neutre à la frontière
//! client/simulation (lot P3.1-A) ; `Game` et `SessionHote` n'utilisent plus `Input`.
use crate::entree_simulation::EntreeSimulation;
use std::collections::HashSet;
use winit::keyboard::KeyCode;

/// Cases de la barre d'objets (touches 1 à 9).
const CASES: [KeyCode; 9] = [
    KeyCode::Digit1,
    KeyCode::Digit2,
    KeyCode::Digit3,
    KeyCode::Digit4,
    KeyCode::Digit5,
    KeyCode::Digit6,
    KeyCode::Digit7,
    KeyCode::Digit8,
    KeyCode::Digit9,
];

#[derive(Default)]
pub struct Input {
    pub held: HashSet<KeyCode>,
    pub pressed: Vec<KeyCode>,
    pub text: String,
    /// déplacement brut de la souris (vue)
    pub look: (f32, f32),
    pub mouse: (f32, f32),
    pub lmb: bool,
    pub rmb: bool,
    pub lmb_p: bool,
    pub rmb_p: bool,
    pub mmb_p: bool,
    pub wheel: f32,
    /// dernière touche physique pressée et son nom, pour les réglages
    pub brute: Option<(KeyCode, String)>,
}
impl Input {
    pub fn down(&self, k: KeyCode) -> bool {
        self.held.contains(&k)
    }
    pub fn hit(&self, k: KeyCode) -> bool {
        self.pressed.contains(&k)
    }
    /// Traduit les entrées du client en intentions neutres pour la simulation.
    /// Aucune allocation : un petit struct sur la pile.
    pub fn commandes(&self) -> EntreeSimulation {
        let ax = |a: KeyCode, b: KeyCode| self.down(a) as i8 - self.down(b) as i8;
        EntreeSimulation {
            avant: ax(KeyCode::KeyW, KeyCode::KeyS),
            cote: ax(KeyCode::KeyD, KeyCode::KeyA),
            saut: self.down(KeyCode::Space),
            saut_presse: self.hit(KeyCode::Space),
            accroupi: self.down(KeyCode::ShiftLeft),
            accroupi_presse: self.hit(KeyCode::ShiftLeft),
            courir: self.down(KeyCode::ControlLeft),
            gauche: self.lmb,
            droite: self.rmb,
            gauche_pressee: self.lmb_p,
            droite_pressee: self.rmb_p,
            milieu_presse: self.mmb_p,
            molette: self.wheel,
            regard: [self.look.0, self.look.1],
            case: CASES.iter().position(|k| self.hit(*k)).map(|i| i as u8),
            lacher: self.hit(KeyCode::KeyG),
            allumer: self.hit(KeyCode::KeyL),
            annuler: self.hit(KeyCode::KeyU),
            forme: self.hit(KeyCode::KeyR),
            vol: self.hit(KeyCode::KeyF),
            barre: self.hit(KeyCode::KeyV),
            amarrer: self.hit(KeyCode::KeyC),
            sortir: self.hit(KeyCode::F5) || self.hit(KeyCode::KeyT),
        }
    }
    /// Copie pour un sous-pas réseau : garde les touches et clics tenus, sans impulsion.
    pub fn tenue(&self) -> Input {
        Input {
            held: self.held.clone(),
            lmb: self.lmb,
            rmb: self.rmb,
            ..Default::default()
        }
    }
    /// Oublie les impulsions d'une image, garde les touches tenues.
    pub fn end(&mut self) {
        self.pressed.clear();
        self.text.clear();
        self.look = (0.0, 0.0);
        self.lmb_p = false;
        self.rmb_p = false;
        self.mmb_p = false;
        self.wheel = 0.0;
        self.brute = None;
    }
    pub fn release_all(&mut self) {
        self.held.clear();
        self.lmb = false;
        self.rmb = false;
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commandes_convertissent_clavier_et_souris_en_intentions() {
        let mut i = Input::default();
        i.held.extend([
            KeyCode::KeyW,
            KeyCode::KeyD,
            KeyCode::Space,
            KeyCode::ShiftLeft,
            KeyCode::ControlLeft,
        ]);
        i.pressed.extend([
            KeyCode::Space,
            KeyCode::Digit3,
            KeyCode::KeyG,
            KeyCode::KeyL,
            KeyCode::KeyU,
            KeyCode::KeyR,
            KeyCode::KeyF,
            KeyCode::KeyV,
            KeyCode::KeyC,
            KeyCode::KeyT,
        ]);
        i.lmb = true;
        i.lmb_p = true;
        i.rmb = true;
        i.mmb_p = true;
        i.wheel = -1.0;
        i.look = (2.5, -1.5);
        assert_eq!(
            i.commandes(),
            EntreeSimulation {
                avant: 1,
                cote: 1,
                saut: true,
                saut_presse: true,
                accroupi: true,
                accroupi_presse: false,
                courir: true,
                gauche: true,
                droite: true,
                gauche_pressee: true,
                droite_pressee: false,
                milieu_presse: true,
                molette: -1.0,
                regard: [2.5, -1.5],
                case: Some(2),
                lacher: true,
                allumer: true,
                annuler: true,
                forme: true,
                vol: true,
                barre: true,
                amarrer: true,
                sortir: true,
            }
        );
    }

    #[test]
    fn input_vide_donne_l_entree_neutre() {
        assert_eq!(Input::default().commandes(), EntreeSimulation::default());
    }

    #[test]
    fn directions_inversees_et_impulsions_isolees() {
        let mut i = Input::default();
        i.held
            .extend([KeyCode::KeyS, KeyCode::KeyA, KeyCode::ShiftLeft]);
        i.pressed.extend([
            KeyCode::ShiftLeft,
            KeyCode::F5,
            KeyCode::Digit1,
            KeyCode::Digit9,
        ]);
        let c = i.commandes();
        assert_eq!(c.avant, -1);
        assert_eq!(c.cote, -1);
        assert!(c.accroupi && c.accroupi_presse, "Maj tenue et pressée");
        assert!(c.sortir, "F5 ouvre la vue extérieure");
        assert_eq!(c.case, Some(0), "première case pressée");
        assert!(!c.saut && !c.gauche && !c.droite);
        assert_eq!(c.molette, 0.0);
        assert_eq!(c.regard, [0.0, 0.0]);
    }

    #[test]
    fn tenue_client_equivaut_a_tenue_neutre() {
        let mut i = Input::default();
        i.held.extend([KeyCode::KeyW, KeyCode::ShiftLeft]);
        i.pressed
            .extend([KeyCode::Space, KeyCode::KeyR, KeyCode::Digit4]);
        i.lmb = true;
        i.lmb_p = true;
        i.rmb_p = true;
        i.look = (5.0, 2.0);
        i.wheel = 1.0;
        assert_eq!(i.tenue().commandes(), i.commandes().tenue());
    }

    /// Même scénario que l'ancien test de `game.rs`, déplacé ici avec l'import winit
    /// du client : la conversion `Input::commandes()` doit donner exactement le même
    /// comportement que l'entrée neutre écrite à la main.
    #[test]
    fn entree_client_convertie_equivaut_a_l_entree_neutre() {
        use crate::blocks::ROCHE;
        use crate::game::{Game, Meta};
        use crate::player::DT;
        use glam::{DVec3, Vec3};
        fn partie_sur_plateforme() -> Game {
            let meta = Meta {
                seed: 7,
                fresh: false,
                pos: [8.0, 100.0, 8.0],
                ..Default::default()
            };
            let mut g = Game::open(None, meta, 1);
            g.world.desactiver_maillage();
            let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
            while !g.world.loaded(8, 8) && std::time::Instant::now() < fin {
                g.world.stream(8.5, 8.5);
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            assert!(g.world.loaded(8, 8), "colonne du joueur non chargée");
            g.ready = true;
            for x in 2..=14 {
                for z in 2..=14 {
                    g.world.set(x, 120, z, ROCHE as u16);
                    g.world.set(x, 121, z, 0);
                    g.world.set(x, 122, z, 0);
                }
            }
            g.pl.pos = DVec3::new(8.5, 121.02, 8.5);
            g.pl.prev = g.pl.pos;
            g.pl.vel = Vec3::ZERO;
            for _ in 0..40 {
                g.update(None, DT, 1.0);
            }
            assert!(
                g.pl.ground,
                "le joueur doit reposer sur la plateforme de test"
            );
            g
        }
        let mut a = partie_sur_plateforme();
        let mut b = partie_sur_plateforme();
        for tick in 0..120 {
            let mut i = Input::default();
            i.held.insert(KeyCode::KeyW);
            if tick < 20 {
                i.held.insert(KeyCode::Space);
            }
            if tick == 0 {
                i.pressed.extend([KeyCode::Space, KeyCode::Digit5]);
            }
            let attendu = if tick == 0 {
                EntreeSimulation {
                    avant: 1,
                    saut: true,
                    saut_presse: true,
                    case: Some(4),
                    ..Default::default()
                }
            } else {
                EntreeSimulation {
                    avant: 1,
                    saut: tick < 20,
                    ..Default::default()
                }
            };
            a.update(Some(&i.commandes()), DT, 1.0);
            b.update(Some(&attendu), DT, 1.0);
        }
        assert_eq!(a.pl.pos, b.pl.pos, "même position après 120 ticks");
        assert_eq!(a.sel, b.sel, "même case sélectionnée");
        assert_eq!(a.pl.vel, b.pl.vel, "même vitesse");
    }
}
