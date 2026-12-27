//! État d'un joueur : avatar, sac, main, équipement, santé, faim et statuts.
use crate::blocks::State;
use crate::game::{Game, Meta};
use crate::items::Stack;
use crate::player::{Hit, Player};
use crate::survie::Open;
use glam::{DVec3, IVec3};
use std::ops::{Deref, DerefMut};

/// Tout l'état qui appartient à un joueur, séparé du monde et de la partie.
pub struct Joueur {
    /// avatar : place, regard, physique
    pub pl: Player,
    /// sac de 36 cases
    pub inv: Vec<Stack>,
    /// case tenue en main (0 à 8)
    pub sel: usize,
    /// équipement : manteau, lumière
    pub equipped: [Stack; 2],
    pub hp: f32,
    pub food: f32,
    /// avancement de la faim, de 0 à 1
    pub food_use: f32,
    /// temps écoulé depuis le dernier soin
    pub regen: f32,
    /// souffle restant sous l'eau, en secondes
    pub air: f32,
    /// exposition à l'encre, en secondes
    pub ink_t: f32,
    /// répit après un coup reçu, en secondes
    pub inv_t: f32,
    pub flash: f32,
    pub kick: f32,
    /// fanal porté allumé
    pub lit: bool,
    /// panneau ouvert par ce joueur
    pub open: Option<Open>,
    pub sleeping: Option<f32>,
    pub eating: f32,
    pub death: String,
    pub deaths: u32,
    /// barque occupée
    pub bord: Option<usize>,
    /// barre de nef tenue
    pub helm: Option<usize>,
    /// animation du bras, de l'objet tenu et du champ de vision
    pub swing: f32,
    pub equip: f32,
    pub last_item: u16,
    pub fov_kick: f32,
    /// forme de construction choisie et durée de son annonce
    pub shape: u8,
    pub shape_t: f32,
    /// dernière note de carillon réglée
    pub note: u8,
    /// bloc visé par ce joueur
    pub aim: Option<Hit>,
    /// temps de recharge de l'action, du coup et du minage
    pub cool: f32,
    pub hit_t: f32,
    pub dig_t: f32,
    /// bloc en cours de minage et progression
    pub breaking: Option<(IVec3, f32)>,
    /// tracé de la truelle et pose en cours
    pub truelle: crate::truelle::Truelle,
    /// rayons de lumière calculés pour ce joueur
    pub optique: crate::optique::Optique,
    /// carillons et mélodie de ce joueur
    pub chant: crate::chant::Chant,
    /// chantier du hameau suivi par ce joueur
    pub plan: ([i32; 3], Vec<(IVec3, State, State)>),
    /// gestes annulables de ce joueur (pose, casse, truelle)
    pub gestes: Vec<crate::retour::Geste>,
    /// temps passé sur la roche ardente
    pub burn_t: f32,
    /// éclat de l'écran et marque du réticule
    pub hop: f32,
    pub mark: f32,
}

impl Joueur {
    /// Joueur neuf : sac vide, santé et faim pleines.
    pub fn nouveau(pos: DVec3, creative: bool) -> Joueur {
        let mut pl = Player::new(pos);
        pl.can_fly = creative;
        Joueur {
            pl,
            inv: vec![Stack::default(); 36],
            sel: 0,
            equipped: Default::default(),
            hp: 20.0,
            food: 20.0,
            food_use: 0.0,
            regen: 0.0,
            air: 12.0,
            ink_t: 0.0,
            inv_t: 0.0,
            flash: 0.0,
            kick: 0.0,
            lit: true,
            open: None,
            sleeping: None,
            eating: 0.0,
            death: String::new(),
            deaths: 0,
            bord: None,
            helm: None,
            swing: 0.0,
            equip: 0.0,
            last_item: 0,
            fov_kick: 0.0,
            shape: 0,
            shape_t: 0.0,
            note: 7,
            aim: None,
            cool: 0.0,
            hit_t: 9.0,
            dig_t: 0.0,
            breaking: None,
            truelle: Default::default(),
            optique: Default::default(),
            chant: Default::default(),
            plan: Default::default(),
            gestes: vec![],
            burn_t: 0.0,
            hop: 0.0,
            mark: 0.0,
        }
    }

    /// Reconstruit le joueur enregistré dans `Meta` (partie solo).
    pub fn depuis_meta(meta: &Meta) -> Joueur {
        let mut j = Joueur::nouveau(DVec3::from(meta.pos), meta.creative);
        j.pl.yaw = meta.yaw;
        j.pl.pitch = meta.pitch;
        j.inv = meta.inv.clone();
        j.inv.resize(36, Stack::default());
        j.sel = meta.sel.min(8);
        j.equipped = meta.equipped;
        j.hp = if meta.hp <= 0.0 { 20.0 } else { meta.hp };
        j.food = meta.food;
        j.lit = meta.lit;
        j.deaths = meta.deaths;
        j
    }
}

impl Game {
    /// Ajoute un joueur à la partie, à côté du premier, et renvoie son numéro.
    /// Le joueur actif ne change pas : `local` désigne celui que cette machine contrôle.
    pub fn ajouter_joueur(&mut self) -> usize {
        let n = self.joueurs.len();
        let base = self
            .joueurs
            .first()
            .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
        let pos = base + DVec3::new(1.4 * n as f64, 0.0, 0.0);
        self.joueurs.push(Joueur::nouveau(pos, self.meta.creative));
        self.absents.push(false);
        self.entrees_distantes.push(None);
        n
    }
    /// Garantit qu'un joueur existe pour ce numéro réseau et le marque présent.
    pub fn assurer_joueur(&mut self, id: usize) {
        while self.joueurs.len() <= id {
            let n = self.joueurs.len();
            let base = self
                .joueurs
                .first()
                .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
            let pos = base + DVec3::new(1.4 * n as f64, 0.0, 0.0);
            self.joueurs.push(Joueur::nouveau(pos, self.meta.creative));
            self.absents.push(false);
            self.entrees_distantes.push(None);
        }
        if id < self.absents.len() {
            self.absents[id] = false;
        }
    }
    /// Marque un joueur distant comme déconnecté sans décaler les autres numéros.
    pub fn retirer_joueur_reseau(&mut self, id: usize) {
        if id > 0 && id < self.absents.len() {
            self.absents[id] = true;
            if id < self.entrees_distantes.len() {
                self.entrees_distantes[id] = None;
            }
        }
    }
    pub fn actif(&self, id: usize) -> bool {
        id < self.joueurs.len() && !self.absents.get(id).copied().unwrap_or(false)
    }
    pub fn joueur(&self, i: usize) -> &Joueur {
        &self.joueurs[i]
    }
    pub fn joueur_mut(&mut self, i: usize) -> &mut Joueur {
        &mut self.joueurs[i]
    }
}

/// Accès pratique au joueur actif : tant que le jeu est solo, `g.pl`, `g.inv`, `g.hp`…
/// désignent `joueurs[local]`. Pour un autre joueur, passer par `g.joueurs[i]`.
impl Deref for Game {
    type Target = Joueur;
    fn deref(&self) -> &Joueur {
        &self.joueurs[self.local]
    }
}
impl DerefMut for Game {
    fn deref_mut(&mut self) -> &mut Joueur {
        &mut self.joueurs[self.local]
    }
}
