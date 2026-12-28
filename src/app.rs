//! Application : menus, réglages, interface en jeu ; indépendante de la fenêtre.
use crate::blocks::*;
use crate::chargement::{But, Chargement, Phase};
use crate::env;
use crate::game::{list_worlds, Game, Meta};
use crate::input::Input;
use crate::items;
use crate::models;
use crate::render::{Frame, Renderer};
use crate::ui::*;
use glam::{DVec3, Mat3, Vec3};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use winit::keyboard::KeyCode as K;

/// Haut du premier bouton du menu titre (unités logiques de l'interface).
pub const Y_BOUTONS_TITRE: f32 = 112.0;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub fov: f32,
    pub sens: f32,
    /// distance d'affichage, en chunks
    pub radius: i32,
    /// distance de simulation, en chunks (au plus la distance d'affichage)
    pub sim_dist: i32,
    pub scale: f32,
    pub vsync: bool,
    pub shadows: bool,
    pub full: bool,
    pub volume: f32,
    pub music: f32,
    /// balancement de la marche, secousses, élan de la course
    pub balance: bool,
    /// crans retirés à la taille de l'interface
    pub menu: u8,
    pub touches: Vec<crate::touches::Lien>,
    /// luminosité de l'image (0,5 à 1,5 ; 1 = normale)
    pub luminosite: f32,
    /// FPS maximal : 0 = illimité, sinon 30 à 240
    pub fps_max: u16,
    /// transparences améliorées (tri du loin au proche, vitraux dans les ombres)
    pub transparence: bool,
    /// particules : 0 minimal, 1 réduits, 2 toutes
    pub particules: u8,
    /// distance des entités en pourcentage (50 à 100)
    pub entites: u8,
    /// réduire les FPS quand le joueur ne touche à rien
    pub inactif: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            fov: 75.0,
            sens: 1.0,
            radius: 11,
            sim_dist: 8,
            scale: 1.0,
            vsync: true,
            shadows: true,
            full: false,
            volume: 0.8,
            music: 0.6,
            balance: true,
            menu: 0,
            touches: vec![],
            luminosite: 1.0,
            fps_max: 0,
            transparence: true,
            particules: 2,
            entites: 100,
            inactif: false,
        }
    }
}

/// FPS max depuis la position du curseur : 30 par pas de 10, et tout à droite illimité (0).
fn fps_depuis_slider(v: f32) -> u16 {
    let k = (v * 22.0).round() as i32;
    if k >= 22 {
        0
    } else {
        30 + (k.clamp(0, 21) as u16) * 10
    }
}
/// Position du curseur pour un FPS max donné.
fn slider_depuis_fps(f: u16) -> f32 {
    if f == 0 {
        1.0
    } else {
        ((f.clamp(30, 240) - 30) / 10) as f32 / 22.0
    }
}
impl Settings {
    fn path() -> PathBuf {
        crate::save::root().join("reglages.json")
    }
    /// Borne les réglages lus sur le disque : jamais de valeur non finie, hors plage
    /// ou de touche inconnue, fixe ou en double.
    pub fn assainir(&mut self) {
        let borne = |x: f32, lo: f32, hi: f32, defaut: f32| {
            if x.is_finite() {
                x.clamp(lo, hi)
            } else {
                defaut
            }
        };
        self.fov = borne(self.fov, 50.0, 110.0, 75.0).round();
        self.sens = borne(self.sens, 0.2, 2.5, 1.0);
        self.radius = self.radius.clamp(5, 18);
        self.sim_dist = self.sim_dist.clamp(2, 12).min(self.radius);
        self.luminosite = borne(self.luminosite, 0.5, 1.5, 1.0);
        if self.fps_max != 0 {
            self.fps_max = self.fps_max.clamp(30, 240);
        }
        self.particules = self.particules.min(2);
        self.entites = self.entites.clamp(50, 100);
        self.scale = borne(self.scale, 0.5, 1.0, 1.0);
        self.volume = borne(self.volume, 0.0, 1.0, 0.8);
        self.music = borne(self.music, 0.0, 1.0, 0.6);
        self.menu = self.menu.min(2);
        let mut garde: Vec<crate::touches::Lien> = vec![];
        for l in &self.touches {
            if !crate::touches::ACTIONS.iter().any(|a| a.0 == l.0)
                || crate::touches::fixe(l.1)
                || l.0 == l.1
                || garde.iter().any(|g| g.0 == l.0 || g.1 == l.1)
            {
                continue;
            }
            let nom: String = l.2.chars().filter(|c| !c.is_control()).take(16).collect();
            if nom.is_empty() {
                continue;
            }
            garde.push(crate::touches::Lien(l.0, l.1, nom));
            if garde.len() >= crate::touches::ACTIONS.len() {
                break;
            }
        }
        self.touches = garde;
    }
    pub fn load() -> Settings {
        let chemin = Self::path();
        let mut s = std::fs::metadata(&chemin)
            .ok()
            .filter(|m| m.len() <= 256 * 1024)
            .and_then(|_| std::fs::read(&chemin).ok())
            .and_then(|d| serde_json::from_slice::<Settings>(&d).ok())
            .unwrap_or_default();
        s.assainir();
        s
    }
    pub fn store(&self) {
        let _ = std::fs::create_dir_all(crate::save::root());
        let _ = std::fs::write(
            Self::path(),
            serde_json::to_vec_pretty(self).unwrap_or_default(),
        );
    }
}
#[derive(Clone, PartialEq, Debug)]
pub enum Screen {
    Title,
    Worlds,
    Create,
    Settings,
    /// options graphiques : distances, luminosité, FPS, transparences, particules…
    Graphismes,
    /// liste des commandes
    Keys,
    /// écran de crédits
    Credits,
    /// menu du multijoueur : créer un serveur ou rejoindre
    Multiplayer,
    /// choix du monde à héberger sur le réseau local
    Heberger,
    /// saisie de l'adresse d'un hôte sur le réseau local
    Rejoindre,
    Play,
    Pause,
    /// écran de chargement (lancement, création, ouverture d'un monde)
    Loading,
}
/// Mode photo : l'œil quitte le corps, le monde retient son souffle.
/// Session réseau locale en cours : serveur (hôte) ou client (invité).
pub enum Session {
    Hote(crate::reseau::Hote),
    Invite(crate::reseau::Invite),
}

pub struct Photo {
    pub pos: DVec3,
    vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov: f32,
    time0: f64,
    expo0: f32,
    pub vie: bool,
    pub aide: bool,
}
/// Rayon d'action de l'œil autour du joueur.
const LAISSE: f64 = 90.0;
/// Taille d'une vignette de monde et place dans le bas de l'atlas.
const VUE: (u32, u32) = (256, 144);
fn vue_place(k: usize) -> (u32, u32) {
    (
        k as u32 % 4 * VUE.0,
        ATLAS - 2 * VUE.1 + k as u32 / 4 * VUE.1,
    )
}
pub struct App {
    pub photo: Option<Photo>,
    idee: String,
    /// commande qui attend sa nouvelle touche
    saisie: Option<usize>,
    pub set: Settings,
    pub screen: Screen,
    back: Screen,
    pub game: Option<Game>,
    pub atlas: std::rc::Rc<Atlas>,
    pub quit: bool,
    pub want_grab: bool,
    pub hud: bool,
    pub debug: bool,
    /// avancement de la transition du F3 (0 fermé, 1 ouvert)
    pub debug_k: f32,
    pub shot: bool,
    /// prochaine image sans interface : elle servira de vignette au monde
    pub vue: bool,
    /// vignettes chargées dans l'atlas, par emplacement
    vues: [Option<PathBuf>; 8],
    worlds: Vec<(PathBuf, Meta)>,
    scroll: usize,
    confirm_del: Option<usize>,
    name: String,
    seed: String,
    creative: bool,
    field: u8,
    /// options du prochain monde
    monde_paisible: bool,
    monde_difficile: bool,
    monde_encre: u8,
    monde_jour_court: bool,
    monde_mort_def: bool,
    monde_sans_ruines: bool,
    pub fps: f32,
    pub t: f32,
    pub apply: bool,
    pub bag: crate::inv::BagUi,
    pub audio: crate::audio::Audio,
    mood: crate::audio::Mood,
    mood_t: f32,
    /// écran de chargement en cours (lancement, création, ouverture)
    pub chargement: Option<Chargement>,
    /// banque de sons synthétisée de côté au lancement
    banque: Option<std::sync::mpsc::Receiver<crate::audio::Bank>>,
    son: bool,
    /// session réseau locale en cours (hôte ou invité)
    pub reseau: Option<Session>,
    /// entrées reçues des invités, à transmettre au tour suivant de l'hôte
    entrees_reseau: Vec<(usize, crate::reseau::EntreeJoueur)>,
    /// choix du monde dans l'écran Héberger (0 = nouveau monde)
    choix_hote: usize,
    /// adresse saisie dans l'écran Rejoindre
    pub adresse_invite: String,
    /// port d'écoute de l'hébergement (7777 par défaut, 0 = port libre pour les essais)
    pub port_hote: u16,
    /// message d'état ou d'erreur des écrans multijoueur
    pub multi_msg: Option<String>,
    /// numéro attribué à cet invité par l'hôte
    id_invite: u8,
    /// port à écouter après l'écran de chargement (hébergement depuis l'interface)
    heberger_apres: Option<u16>,
    /// temps écoulé depuis le dernier envoi d'un état de l'hôte
    net_t: f32,
    /// dernière référence connue de l'état local de l'invité (reçue de l'hôte ou envoyée)
    reference_invite: Option<crate::reseau::EtatLocalInvite>,
    /// numéro croissant des états locaux de l'invité
    seq_envoi_invite: u32,
    /// signature de la géométrie des néfs déjà envoyée par l'hôte
    nefs_envoyees: Vec<u8>,
    /// option PVP cochée dans l'écran « Héberger » (activée par défaut)
    pub pvp_hote: bool,
    /// adresse publique du serveur (IP de la box et port), connue après UPnP
    pub adresse_publique: Option<String>,
    /// secondes restantes pour répéter la demande de renaissance de l'invité
    renaissance_invite: f32,
    /// carte : cache du relief pour la minimap et la grande carte
    pub carte: crate::carte::Carte,
    /// grande carte ouverte (touche M)
    pub carte_grande: bool,
}

impl App {
    fn coquille(r: &mut Renderer, set: Settings, audio: crate::audio::Audio) -> App {
        let mut atlas = Atlas::new();
        build_items(r, &mut atlas);
        r.set_ui_atlas(ATLAS, &atlas.px);
        let worlds = list_worlds();
        App {
            photo: None,
            saisie: None,
            idee: String::new(),
            set,
            screen: Screen::Title,
            back: Screen::Title,
            game: None,
            atlas: std::rc::Rc::new(atlas),
            quit: false,
            want_grab: false,
            hud: true,
            debug: false,
            debug_k: 0.0,
            shot: false,
            vue: false,
            vues: Default::default(),
            worlds,
            scroll: 0,
            confirm_del: None,
            name: String::new(),
            seed: String::new(),
            creative: false,
            field: 0,
            monde_paisible: false,
            monde_difficile: false,
            monde_encre: 0,
            monde_jour_court: false,
            monde_mort_def: false,
            monde_sans_ruines: false,
            fps: 0.0,
            t: 0.0,
            apply: true,
            bag: Default::default(),
            audio,
            mood: Default::default(),
            mood_t: 0.0,
            chargement: None,
            banque: None,
            son: false,
            reseau: None,
            entrees_reseau: vec![],
            choix_hote: 0,
            adresse_invite: format!("127.0.0.1:{}", crate::reseau::PORT_DEFAUT),
            port_hote: crate::reseau::PORT_DEFAUT,
            multi_msg: None,
            id_invite: 0,
            heberger_apres: None,
            net_t: 0.0,
            reference_invite: None,
            seq_envoi_invite: 0,
            nefs_envoyees: vec![],
            pvp_hote: true,
            adresse_publique: None,
            renaissance_invite: 0.0,
            carte: crate::carte::Carte::new(),
            carte_grande: false,
        }
    }
    /// Application prête d'emblée (outils de test et scénarios du robot) : la scène du
    /// menu et le son sont construits tout de suite, sans écran de chargement.
    pub fn new(r: &mut Renderer, sound: bool) -> App {
        let set = Settings::load();
        let audio = crate::audio::Audio::new(sound);
        let mut a = App::coquille(r, set, audio);
        a.panorama();
        a.proposer();
        a
    }
    /// Lancement réel du jeu : l'écran de chargement s'affiche tout de suite ; la banque
    /// de sons est synthétisée de côté et le décor du menu se charge derrière l'écran.
    pub fn new_en_chargement(r: &mut Renderer, sound: bool) -> App {
        let set = Settings::load();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::audio::bank());
        });
        let mut a = App::coquille(r, set, crate::audio::Audio::muet());
        a.banque = Some(rx);
        a.son = sound;
        a.panorama();
        a.chargement = Some(Chargement::demarrage());
        a.screen = Screen::Loading;
        a.proposer();
        a
    }
    /// Décor vivant derrière les menus.
    fn panorama(&mut self) {
        let meta = Meta {
            seed: 20261223,
            time: env::DAY * 0.262,
            creative: true,
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 8);
        g.pl.fly = true;
        g.pl.pos.y += 13.0;
        g.pl.pitch = -0.08;
        g.freeze_time = true;
        self.game = Some(g);
        self.chargement = None;
        self.screen = Screen::Title;
    }
    /// Garde l'image qui vient d'être dessinée comme vignette du monde ouvert.
    pub fn garder_vue(&mut self, r: &Renderer) {
        if !std::mem::take(&mut self.vue) {
            return;
        }
        let Some(d) = self.game.as_ref().and_then(|g| g.dir.clone()) else {
            return;
        };
        let (w, h, px) = r.capture();
        let mut v = crate::render::reduire(w, h, &px, VUE.0, VUE.1);
        // une vue de nuit ou d'abri reste lisible en petit
        let mut l: Vec<u8> = v
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[0].max(p[1]).max(p[2]))
            .collect();
        l.sort_unstable();
        let k = (150.0 / l[l.len() * 98 / 100].max(1) as f32).clamp(1.0, 5.0);
        for p in v.as_chunks_mut::<4>().0 {
            for c in &mut p[..3] {
                *c = (*c as f32 * k).min(255.0) as u8;
            }
        }
        let _ = crate::render::save_png(&d.join("vue.png"), VUE.0, VUE.1, &v);
    }
    /// Charge les vignettes des mondes affichés.
    fn montrer_vues(&mut self, r: &Renderer) {
        for k in 0..self.vues.len() {
            let Some((p, _)) = self.worlds.get(self.scroll + k) else {
                break;
            };
            if self.vues[k].as_ref() == Some(p) {
                continue;
            }
            let px = match crate::render::load_png(&p.join("vue.png")) {
                Some((w, h, px)) if (w, h) == VUE => px,
                _ => (0..VUE.1)
                    .flat_map(|y| {
                        (0..VUE.0).flat_map(move |_| {
                            let t = y as f32 / VUE.1 as f32;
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
            let (x, y) = vue_place(k);
            r.ui_patch(x, y, VUE.0, VUE.1, &px);
            self.vues[k] = Some(p.clone());
        }
    }
    pub fn play(&mut self, g: Game) {
        self.game = Some(g);
        self.chargement = None;
        self.screen = Screen::Play;
        self.want_grab = true;
    }
    fn leave(&mut self) {
        if let Some(g) = &mut self.game {
            if g.role != crate::reseau::RoleJeu::Invite {
                g.save();
            }
        }
        self.fermer_reseau();
        self.worlds = list_worlds();
        self.vues = Default::default();
        self.panorama();
        self.want_grab = false;
    }
    /// Ferme la session réseau locale (serveur ou client) sans toucher au monde.
    fn fermer_reseau(&mut self) {
        self.reseau = None;
        self.entrees_reseau.clear();
        self.heberger_apres = None;
        self.id_invite = 0;
        self.net_t = 0.0;
        self.reference_invite = None;
        self.seq_envoi_invite = 0;
        self.nefs_envoyees.clear();
        self.adresse_publique = None;
        self.renaissance_invite = 0.0;
    }
    fn etat_local_invite(g: &Game) -> crate::reseau::EtatLocalInvite {
        let conteneur = match g.open {
            Some(crate::survie::Open::Chest(p)) => Some(crate::reseau::ConteneurReseau {
                pos: p.into(),
                coffre: Some(
                    g.chests
                        .get(&crate::survie::key(p))
                        .cloned()
                        .unwrap_or_default(),
                ),
                fourneau: None,
            }),
            Some(crate::survie::Open::Furnace(p)) => Some(crate::reseau::ConteneurReseau {
                pos: p.into(),
                coffre: None,
                fourneau: Some(
                    g.furnaces
                        .get(&crate::survie::key(p))
                        .cloned()
                        .unwrap_or_default(),
                ),
            }),
            _ => None,
        };
        crate::reseau::EtatLocalInvite {
            seq: 0,
            inv: g.inv.clone(),
            equipped: g.equipped,
            open: crate::reseau::PanneauReseau::depuis(g.open),
            conteneur,
        }
    }
    /// Envoie à l'hôte l'état local de l'invité dès qu'il change sous ses propres actions
    /// (sac, panneau, conteneur). Les changements venus de l'hôte ne sont pas renvoyés.
    fn synchroniser_invite(&mut self) {
        let Some(mut etat) = self.game.as_ref().and_then(|g| {
            (g.role == crate::reseau::RoleJeu::Invite).then(|| Self::etat_local_invite(g))
        }) else {
            return;
        };
        let change = match &self.reference_invite {
            Some(prev) => {
                let mut a = etat.clone();
                a.seq = prev.seq;
                a != *prev
            }
            None => {
                // premier état : il reflète déjà l'accueil de l'hôte, inutile de le renvoyer
                self.reference_invite = Some(etat);
                return;
            }
        };
        if !change {
            return;
        }
        self.seq_envoi_invite = self.seq_envoi_invite.wrapping_add(1);
        etat.seq = self.seq_envoi_invite;
        if let Some(g) = self.game.as_mut() {
            g.seq_invite_local = etat.seq;
        }
        if let Some(Session::Invite(inv)) = self.reseau.as_mut() {
            inv.envoyer_local(&crate::reseau::MessageInvite::EtatLocal(etat.clone()));
        }
        self.reference_invite = Some(etat);
    }
    /// Une image complète : logique puis description du rendu.
    /// Transmet les bruitages en attente et le décor sonore.
    fn sounds(&mut self, dt: f32) {
        let menu = matches!(
            self.screen,
            Screen::Title
                | Screen::Worlds
                | Screen::Create
                | Screen::Multiplayer
                | Screen::Heberger
                | Screen::Rejoindre
        ) || (matches!(
            self.screen,
            Screen::Settings | Screen::Graphismes | Screen::Keys | Screen::Credits
        ) && self.back == Screen::Title)
            || (self.screen == Screen::Loading
                && matches!(
                    self.chargement.as_ref().map(|c| c.but),
                    Some(But::Demarrage)
                ));
        if let Some(g) = &mut self.game {
            let (s, c) = g.pl.yaw.sin_cos();
            let e = g.pl.eye(1.0);
            for (f, at, v) in std::mem::take(&mut g.sfx) {
                if menu {
                    continue;
                }
                let rel = at.map(|p| {
                    let d = (p - e).as_vec3();
                    glam::Vec3::new(d.x * c - d.z * s, d.y, d.x * s + d.z * c)
                });
                self.audio.play(f, rel, v, 0.5 * self.mood.cave);
            }
        }
        self.mood_t -= dt;
        if self.mood_t < 0.0 {
            self.mood_t = 0.1;
            let mut m = self.game.as_ref().map_or(Default::default(), |g| g.mood());
            if menu {
                m = crate::audio::Mood {
                    day: 0.7,
                    wind: 0.10,
                    menu: 1.0,
                    ..Default::default()
                };
            }
            m.volume = self.set.volume
                * if self.screen == Screen::Pause {
                    0.6
                } else {
                    1.0
                };
            m.music = self.set.music
                * if self.game.as_ref().is_some_and(|g| g.chant.vif > 0.0) {
                    0.0
                } else {
                    1.0
                };
            self.mood = m;
            self.audio.mood(m);
        }
    }
    pub fn tick(&mut self, r: &mut Renderer, inp: &Input, dt: f32, w: u32, h: u32) -> Frame {
        self.t += dt;
        self.sounds(dt);
        r.scale = self.set.scale;
        r.shadows = self.set.shadows;
        r.transparence = self.set.transparence;
        self.reseau_evenements();
        if self.screen == Screen::Play
            && self.bag.page == 2
            && self
                .game
                .as_ref()
                .is_some_and(|g| g.open == Some(crate::survie::Open::Book))
        {
            self.bag.album_preparer(r);
        }
        if self.screen == Screen::Loading {
            return self.tick_chargement(r, dt, w, h);
        }
        let playing = self.screen == Screen::Play;
        let menu_bg = matches!(
            self.screen,
            Screen::Title
                | Screen::Worlds
                | Screen::Create
                | Screen::Multiplayer
                | Screen::Heberger
                | Screen::Rejoindre
        ) || (matches!(
            self.screen,
            Screen::Settings | Screen::Graphismes | Screen::Keys | Screen::Credits
        ) && self.back == Screen::Title);
        if self.photo.is_some() && (!playing || self.game.as_ref().is_none_or(|g| g.hp <= 0.0)) {
            self.photo_fin();
        }
        let photo = self.photo_step(inp, dt);
        crate::touches::publier(&self.set.touches);
        // --- sac et panneaux
        let mut toggled = photo;
        if self.screen != Screen::Keys {
            self.saisie = None;
        }
        if let (Some(i), Some((k, n))) = (self.saisie, inp.brute.clone()) {
            toggled = true;
            if k == K::Escape {
                self.saisie = None;
            } else if !crate::touches::fixe(k) {
                crate::touches::lier(&mut self.set.touches, crate::touches::ACTIONS[i].0, k, n);
                self.set.store();
                self.saisie = None;
            }
        }
        if playing && self.photo.is_none() && !photo {
            if let Some(g) = &mut self.game {
                if g.open.is_some() && (inp.hit(K::Escape) || inp.hit(K::KeyE) || inp.hit(K::KeyJ))
                {
                    self.bag.close(g);
                    toggled = true;
                } else if g.ready && g.hp > 0.0 && g.sleeping.is_none() && inp.hit(K::KeyE) {
                    g.open = Some(crate::survie::Open::Bag);
                } else if g.ready && g.hp > 0.0 && g.sleeping.is_none() && inp.hit(K::KeyJ) {
                    g.open = Some(crate::survie::Open::Book);
                }
            }
        }
        if inp.hit(K::Escape) && !toggled {
            match self.screen {
                Screen::Play => {
                    self.screen = Screen::Pause;
                    self.want_grab = false;
                    self.vue = self
                        .game
                        .as_ref()
                        .is_some_and(|g| g.ready && g.dir.is_some());
                    if let Some(g) = &mut self.game {
                        if g.role != crate::reseau::RoleJeu::Invite {
                            g.save();
                        }
                    }
                }
                Screen::Pause => {
                    self.screen = Screen::Play;
                    self.want_grab = true;
                }
                Screen::Settings => {
                    self.set.store();
                    self.screen = self.back.clone();
                }
                Screen::Graphismes => {
                    self.set.store();
                    self.screen = Screen::Settings;
                }
                Screen::Keys => {
                    self.screen = if self.back == Screen::Pause {
                        Screen::Pause
                    } else {
                        Screen::Settings
                    }
                }
                Screen::Credits => self.screen = self.back.clone(),
                Screen::Worlds | Screen::Create | Screen::Multiplayer => {
                    self.screen = Screen::Title
                }
                Screen::Heberger | Screen::Rejoindre => {
                    self.fermer_reseau();
                    self.multi_msg = None;
                    self.screen = Screen::Multiplayer;
                }
                Screen::Title | Screen::Loading => {}
            }
        }
        if inp.hit(K::F1) {
            self.hud = !self.hud;
        }
        if inp.hit(K::F3) {
            self.debug = !self.debug;
        }
        // transition du F3 : environ 0,2 s, à l'ouverture comme à la fermeture
        let cible = if self.debug { 1.0 } else { 0.0 };
        let pas = (dt / 0.20).max(0.0);
        self.debug_k = (self.debug_k + (cible - self.debug_k).clamp(-pas, pas)).clamp(0.0, 1.0);
        if inp.hit(K::KeyM)
            && playing
            && self.photo.is_none()
            && self
                .game
                .as_ref()
                .is_some_and(|g| g.open.is_none() && g.hp > 0.0)
        {
            self.carte_grande = !self.carte_grande;
        }
        if !playing {
            self.carte_grande = false;
        }
        if inp.hit(K::F2) {
            self.shot = true;
        }
        if self.screen == Screen::Worlds {
            self.montrer_vues(r);
        }
        let Some(g) = &mut self.game else {
            unreachable!()
        };
        if g.world.radius != self.set.radius && !menu_bg {
            g.world.set_radius(self.set.radius);
        }
        if !menu_bg {
            let sim = self.set.sim_dist.min(self.set.radius);
            if g.world.sim_radius != sim {
                g.world.set_sim_radius(sim);
            }
            g.particules = self.set.particules;
            g.entites_pct = self.set.entites;
        }
        if !menu_bg && g.ready {
            self.carte
                .actualiser(&g.world.gen, g.pl.pos.x, g.pl.pos.z, dt);
        }
        if menu_bg {
            g.pl.yaw = 0.6 + self.t * 0.012;
        }
        let paused = self.screen == Screen::Pause
            || (matches!(
                self.screen,
                Screen::Settings | Screen::Keys | Screen::Credits
            ) && !menu_bg);
        let fige = self.photo.as_ref().is_some_and(|p| !p.vie);
        if g.hp <= 0.0 && g.open.is_some() {
            self.bag.close(g);
        }
        g.balance = self.set.balance;
        let inp_jeu = if playing && g.open.is_none() && self.photo.is_none() && !photo {
            Some(inp)
        } else {
            None
        };
        let dt_jeu = if paused || fige { 0.0 } else { dt };
        let sens = 0.0021 * self.set.sens;
        let role = g.role;
        let mut sess = self.reseau.take();
        let entrees = std::mem::take(&mut self.entrees_reseau);
        match role {
            crate::reseau::RoleJeu::Hote => {
                // l'hôte fait autorité : pas fixe, entrées des invités, puis envoi des changements
                g.update_hote(inp_jeu, dt_jeu, sens, &entrees);
                if let Some(Session::Hote(h)) = sess.as_ref() {
                    let blocs: Vec<crate::reseau::BlocReseau> = g
                        .world
                        .journal
                        .drain(..)
                        .map(|(x, y, z, s)| crate::reseau::BlocReseau { x, y, z, s })
                        .collect();
                    if !blocs.is_empty() {
                        if blocs.len() == 1 {
                            h.envoyer(None, &crate::reseau::MessageHote::Bloc(blocs[0]));
                        } else {
                            h.envoyer(None, &crate::reseau::MessageHote::Blocs { blocs });
                        }
                    }
                    // géométrie des néfs : renvoyée en TCP seulement quand elle change
                    let nefs: Vec<crate::nef::NefS> = g.nefs.iter().map(|n| n.store()).collect();
                    let signature = serde_json::to_vec(
                        &nefs
                            .iter()
                            .map(|s| {
                                let mut c = s.clone();
                                c.pos = [0.0; 3];
                                c
                            })
                            .collect::<Vec<_>>(),
                    )
                    .unwrap_or_default();
                    if signature != self.nefs_envoyees {
                        self.nefs_envoyees = signature;
                        h.envoyer(None, &crate::reseau::MessageHote::Nefs { nefs });
                    }
                    self.net_t += dt;
                    if self.net_t >= 0.033 {
                        self.net_t = 0.0;
                        h.envoyer_etat(&g.etat_reseau());
                    }
                } else {
                    g.world.journal.clear();
                }
            }
            crate::reseau::RoleJeu::Invite => {
                // l'invité n'a pas d'autorité : il lit l'hôte et envoie ses entrées
                g.update_invite(dt_jeu);
                if let Some(Session::Invite(inv)) = sess.as_mut() {
                    let mut e = if inp_jeu.is_some() {
                        crate::reseau::EntreeJoueur::depuis_input(inp)
                    } else {
                        crate::reseau::EntreeJoueur::default()
                    };
                    e.renaitre = self.renaissance_invite > 0.0 && g.hp <= 0.0;
                    self.renaissance_invite = (self.renaissance_invite - dt).max(0.0);
                    inv.envoyer_entree(self.id_invite, &e);
                }
            }
            crate::reseau::RoleJeu::Solo => {
                g.update(inp_jeu, dt_jeu, sens);
            }
        }
        self.reseau = sess;
        let mut f = g.frame(
            r,
            if menu_bg {
                62.0
            } else {
                self.photo.as_ref().map_or(self.set.fov, |p| p.fov)
            },
            self.hud && !menu_bg && self.photo.is_none(),
        );
        f.exposure *= self.set.luminosite;
        if menu_bg {
            f.view_ents.clear();
            f.parts.clear();
        }
        let atlas = self.atlas.clone();
        let mut ui = Ui::new(&atlas, w, h, inp.mouse, self.set.menu);
        ui.click = inp.lmb_p;
        ui.rclick = inp.rmb_p;
        let mut sortie_mort = false;
        match self.screen.clone() {
            Screen::Play => {
                if let Some(p) = &self.photo {
                    if p.aide && !self.shot {
                        cadre(&mut ui, g, p);
                    }
                } else if self.hud {
                    hud(
                        &mut ui,
                        g,
                        self.debug,
                        self.debug_k,
                        self.fps,
                        r,
                        self.carte_grande,
                    );
                    crate::carte::minimap(&mut ui, g, &self.carte);
                }
                if self.carte_grande {
                    crate::carte::grande(&mut ui, g, &self.carte);
                }
                if let Some(o) = g.open {
                    self.bag.show(&mut ui, g, inp, o);
                }
                if g.hp <= 0.0 && death(&mut ui, g) {
                    if g.meta.mort_definitive {
                        sortie_mort = true;
                    } else if g.role == crate::reseau::RoleJeu::Invite {
                        // l'hôte seul fait renaître : on lui envoie la demande, répétée
                        // un court instant pour qu'un paquet UDP perdu ne bloque rien
                        self.renaissance_invite = 0.8;
                    } else {
                        g.respawn();
                    }
                }
                self.want_grab = g.open.is_none() && g.hp > 0.0 && !sortie_mort;
            }
            s => {
                if s == Screen::Pause && self.hud {
                    hud(&mut ui, g, false, 0.0, self.fps, r, false);
                }
                self.menus(&mut ui, inp, s);
            }
        }
        if sortie_mort {
            self.leave();
        }
        if self.screen == Screen::Play {
            self.synchroniser_invite();
        }
        f.ui = ui.v;
        if self.vue {
            f.ui.clear();
            f.view_ents.clear();
        }
        f
    }

    fn photo_fin(&mut self) {
        if let (Some(p), Some(g)) = (self.photo.take(), &mut self.game) {
            if !p.vie || (g.time - p.time0).abs() > 0.0 {
                g.time = p.time0;
            }
            g.expo = p.expo0;
            g.oeil = None;
        }
    }
    /// Commandes du mode photo ; vrai si l'image en cours lui appartient.
    fn photo_step(&mut self, inp: &Input, dt: f32) -> bool {
        if self.screen != Screen::Play {
            return false;
        }
        let Some(g) = &mut self.game else {
            return false;
        };
        let Some(p) = &mut self.photo else {
            if inp.hit(K::KeyP) && g.ready && g.hp > 0.0 && g.open.is_none() && g.sleeping.is_none()
            {
                let (s, c) = g.pl.yaw.sin_cos();
                let eye = g.pl.eye(1.0);
                // recule un peu pour voir le veilleur, si la place existe
                let d = Vec3::new(s, 0.35, c).normalize();
                let t = crate::player::raycast(
                    eye,
                    d,
                    3.6,
                    false,
                    &|x, y, z| g.world.get(x, y, z),
                    &|s, _, _, _| def(s).solid,
                )
                .map_or(3.2, |h| (h.t - 0.4).max(0.0));
                self.photo = Some(Photo {
                    pos: eye + (d * t).as_dvec3(),
                    vel: Vec3::ZERO,
                    yaw: g.pl.yaw,
                    pitch: g.pl.pitch - 0.12,
                    fov: 60.0,
                    time0: g.time,
                    expo0: g.expo,
                    vie: false,
                    aide: true,
                });
                return true;
            }
            return false;
        };
        if inp.hit(K::KeyP) || inp.hit(K::Escape) {
            self.photo_fin();
            return true;
        }
        let k = 0.0021 * self.set.sens * p.fov / 75.0;
        p.yaw -= inp.look.0 * k;
        p.pitch = (p.pitch - inp.look.1 * k).clamp(-1.55, 1.55);
        p.fov = (p.fov * (1.0 - inp.wheel * 0.07)).clamp(12.0, 110.0);
        let ax = |a: K, b: K| inp.down(a) as i32 as f32 - inp.down(b) as i32 as f32;
        let (s, c) = p.yaw.sin_cos();
        let f = Vec3::new(-s * p.pitch.cos(), p.pitch.sin(), -c * p.pitch.cos());
        let want = (f * ax(K::KeyW, K::KeyS)
            + Vec3::new(c, 0.0, -s) * ax(K::KeyD, K::KeyA)
            + Vec3::Y * ax(K::Space, K::ShiftLeft))
        .normalize_or_zero()
            * if inp.down(K::ControlLeft) { 16.0 } else { 4.5 };
        p.vel += (want - p.vel) * (dt * 5.0).min(1.0);
        // l'œil glisse contre la matière
        let lueur = g.glow();
        let m = crate::player::sweep(
            &g.world,
            &[],
            crate::player::Aabb::feet(p.pos - DVec3::Y * 0.18, 0.18, 0.36),
            (p.vel * dt).as_dvec3(),
            0.0,
            &lueur,
        );
        p.pos += m.d;
        let o = p.pos - g.pl.pos;
        if o.length() > LAISSE {
            p.pos = g.pl.pos + o.normalize() * LAISSE;
        }
        let h = ax(K::ArrowRight, K::ArrowLeft) as f64;
        g.time = (g.time
            + h * dt as f64 * env::DAY / 24.0 * if inp.down(K::ControlLeft) { 4.0 } else { 1.0 })
        .max(0.0);
        if inp.hit(K::KeyV) {
            p.vie = !p.vie;
        }
        if inp.hit(K::F1) {
            p.aide = !p.aide;
            self.hud = !self.hud;
        }
        if inp.lmb_p || inp.hit(K::Enter) {
            self.shot = true;
        }
        g.oeil = Some((p.pos, p.yaw, p.pitch));
        g.expo += (g.expo_but(p.pos) - g.expo) * (dt * 2.5).min(1.0);
        true
    }
    fn menus(&mut self, ui: &mut Ui, inp: &Input, s: Screen) {
        let (w, h) = (ui.w, ui.h);
        let cx = (w / 2.0).round();
        match s {
            Screen::Title => {
                ui.grad(
                    0.0,
                    0.0,
                    w,
                    h * 0.5,
                    hex(0x0a0f1e, 0.55),
                    hex(0x0a0f1e, 0.0),
                );
                ui.grad(
                    0.0,
                    h * 0.5,
                    w,
                    h * 0.5,
                    hex(0x0a0f1e, 0.0),
                    hex(0x0a0f1e, 0.75),
                );
                logo(ui, cx, 34.0, self.t);
                ui.center(cx, 96.0, "Ici, la lumière est une matière.", CREAM);
                let (bw, x) = (150.0, cx - 75.0);
                let mut y = Y_BOUTONS_TITRE;
                if let Some((p, m)) = self.worlds.first().cloned() {
                    if ui.button(
                        x,
                        y,
                        bw,
                        20.0,
                        &format!("Reprendre « {} »", clipn(&m.name, 14)),
                        true,
                    ) {
                        self.load(p, m);
                        return;
                    }
                    y += 24.0;
                }
                if ui.button(x, y, bw, 20.0, "Nouveau monde", true) {
                    self.open_create();
                }
                if ui.button(x, y + 24.0, bw, 20.0, "Multijoueur", true) {
                    self.worlds = list_worlds();
                    self.multi_msg = None;
                    self.screen = Screen::Multiplayer;
                }
                if ui.button(x, y + 48.0, bw, 20.0, "Mondes", !self.worlds.is_empty()) {
                    self.screen = Screen::Worlds;
                    self.scroll = 0;
                }
                if ui.button(x, y + 72.0, 73.0, 20.0, "Réglages", true) {
                    self.back = Screen::Title;
                    self.screen = Screen::Settings;
                }
                if ui.button(x + 77.0, y + 72.0, 73.0, 20.0, "Quitter", true) {
                    self.quit = true;
                }
                if ui.button(x, y + 96.0, bw, 20.0, crate::credits::BOUTON, true) {
                    self.back = Screen::Title;
                    self.screen = Screen::Credits;
                }
                ui.text(
                    5.0,
                    h - 11.0,
                    concat!("FANAL ", env!("CARGO_PKG_VERSION")),
                    DIM,
                );
            }
            Screen::Worlds => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, x) = (300.0, cx - 150.0);
                ui.panel(x, 16.0, pw, h - 32.0);
                ui.center(cx, 25.0, "MONDES", BRASS);
                let rows = (((h - 86.0) / 44.0) as usize).clamp(1, 8);
                let max = self.worlds.len().saturating_sub(rows);
                self.scroll = (self.scroll as i32 - inp.wheel as i32).clamp(0, max as i32) as usize;
                let mut act = None;
                for (i, (_, m)) in self.worlds.iter().enumerate().skip(self.scroll).take(rows) {
                    let y = 42.0 + (i - self.scroll) as f32 * 44.0;
                    ui.rect(x + 8.0, y, pw - 16.0, 40.0, INK2);
                    ui.frame(x + 8.0, y, pw - 16.0, 40.0, LINE);
                    let (vx, vy) = vue_place(i - self.scroll);
                    ui.quad(
                        [x + 10.0, y + 2.0, 64.0, 36.0],
                        [vx as f32, vy as f32, VUE.0 as f32, VUE.1 as f32],
                        [[1.0; 4]; 2],
                    );
                    ui.text(x + 81.0, y + 11.0, &clipn(&m.name, 20), CREAM);
                    ui.text(
                        x + 81.0,
                        y + 23.0,
                        &format!(
                            "{} · jour {} · {} min",
                            if m.creative { "Créatif" } else { "Survie" },
                            env::day(m.time),
                            (m.played / 60.0) as u32
                        ),
                        DIM,
                    );
                    if ui.button(x + pw - 58.0, y + 2.0, 48.0, 18.0, "Jouer", true) {
                        act = Some((i, true));
                    }
                    let sure = self.confirm_del == Some(i);
                    if ui.button(
                        x + pw - 58.0,
                        y + 20.0,
                        48.0,
                        18.0,
                        if sure { "Sûr ?" } else { "Effacer" },
                        true,
                    ) {
                        act = Some((i, false));
                    }
                }
                if ui.button(cx - 50.0, h - 42.0, 100.0, 18.0, "Retour", true) {
                    self.screen = Screen::Title;
                }
                match act {
                    Some((i, true)) => {
                        let (p, m) = self.worlds[i].clone();
                        self.load(p, m);
                    }
                    Some((i, false)) if self.confirm_del == Some(i) => {
                        // ne supprime que des dossiers de monde reconnus
                        let p = &self.worlds[i].0;
                        if p.join("monde.json").exists() && p.parent() == Some(&crate::save::root())
                        {
                            let _ = std::fs::remove_dir_all(p);
                        }
                        self.confirm_del = None;
                        self.worlds = list_worlds();
                    }
                    Some((i, false)) => self.confirm_del = Some(i),
                    None => {}
                }
            }
            Screen::Create => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, x, y) = (340.0, (cx - 170.0).floor(), ((h - 288.0) / 2.0).floor());
                ui.panel(x, y, pw, 288.0);
                ui.center(cx, y + 9.0, "NOUVEAU MONDE", BRASS);
                if inp.hit(K::Tab) {
                    self.field ^= 1;
                }
                for (k, label) in ["Nom", "Graine (vide : au hasard)"].into_iter().enumerate() {
                    let fy = y + 26.0 + k as f32 * 36.0;
                    ui.text(x + 14.0, fy, label, DIM);
                    let on = self.field == k as u8;
                    ui.rect(x + 14.0, fy + 11.0, pw - 28.0, 17.0, hex(0x0c1120, 0.95));
                    ui.frame(
                        x + 14.0,
                        fy + 11.0,
                        pw - 28.0,
                        17.0,
                        if on { BRASS } else { LINE },
                    );
                    if ui.click && ui.over(x + 14.0, fy + 11.0, pw - 28.0, 17.0) {
                        self.field = k as u8;
                    }
                    let v = if k == 0 {
                        &mut self.name
                    } else {
                        &mut self.seed
                    };
                    if on {
                        for c in inp
                            .text
                            .chars()
                            .filter(|c| !c.is_control() && crate::font::glyph(*c).is_some())
                        {
                            if v.chars().count() < 28 {
                                v.push(c);
                            }
                        }
                        if inp.hit(K::Backspace) {
                            v.pop();
                        }
                    }
                    if k == 0 && v.is_empty() {
                        ui.text(x + 19.0, fy + 16.0, &self.idee, [0.55, 0.60, 0.72, 0.65]);
                    }
                    let s = if on && (self.t * 2.0) as i32 % 2 == 0 {
                        format!("{v}_")
                    } else {
                        v.clone()
                    };
                    ui.text(x + 19.0, fy + 16.0, &s, CREAM);
                }
                let my = y + 104.0;
                for (k, (t, d)) in [
                    ("Survie", "Mains vides. La nuit monte."),
                    ("Créatif", "Tous les blocs, et le vol."),
                ]
                .into_iter()
                .enumerate()
                {
                    let bx = x + 14.0 + k as f32 * 158.0;
                    let on = self.creative == (k == 1);
                    if ui.button(bx, my, 154.0, 18.0, t, true) {
                        self.creative = k == 1;
                    }
                    if on {
                        ui.frame(bx, my, 154.0, 18.0, BRASS);
                        ui.center(cx, my + 22.0, d, DIM);
                    }
                }
                // options du monde : deux colonnes de cases à bascule
                let bw = 154.0;
                let (b1, b2) = (x + 14.0, x + 172.0);
                let case = |ui: &mut Ui, bx: f32, by: f32, t: &str, on: bool| -> bool {
                    let clic = ui.button(bx, by, bw, 18.0, t, true);
                    if on {
                        ui.frame(bx, by, bw, 18.0, BRASS);
                    }
                    clic
                };
                let r1 = y + 146.0;
                if case(
                    ui,
                    b1,
                    r1,
                    "Paisible (sans bêtes hostiles)",
                    self.monde_paisible,
                ) {
                    self.monde_paisible = !self.monde_paisible;
                    if self.monde_paisible {
                        self.monde_difficile = false;
                    }
                }
                if case(
                    ui,
                    b2,
                    r1,
                    "Difficile (nuit plus dure)",
                    self.monde_difficile,
                ) {
                    self.monde_difficile = !self.monde_difficile;
                    if self.monde_difficile {
                        self.monde_paisible = false;
                    }
                }
                let r2 = y + 170.0;
                if case(ui, b1, r2, "Marée d'encre douce", self.monde_encre == 1) {
                    self.monde_encre = if self.monde_encre == 1 { 0 } else { 1 };
                }
                if case(ui, b2, r2, "Sans marée d'encre", self.monde_encre == 2) {
                    self.monde_encre = if self.monde_encre == 2 { 0 } else { 2 };
                }
                let r3 = y + 194.0;
                if case(ui, b1, r3, "Journées plus courtes", self.monde_jour_court) {
                    self.monde_jour_court = !self.monde_jour_court;
                }
                if case(ui, b2, r3, "Mort définitive", self.monde_mort_def) {
                    self.monde_mort_def = !self.monde_mort_def;
                }
                let r4 = y + 218.0;
                if case(ui, b1, r4, "Sans ruines ni phares", self.monde_sans_ruines) {
                    self.monde_sans_ruines = !self.monde_sans_ruines;
                }
                ui.text(
                    x + 14.0,
                    y + 242.0,
                    "Défaut : survie, encre normale, ruines et phares.",
                    DIM,
                );
                if ui.button(x + 14.0, y + 258.0, 150.0, 20.0, "Retour", true) {
                    self.screen = Screen::Title;
                }
                if ui.button(x + 176.0, y + 258.0, 150.0, 20.0, "Créer", true) || inp.hit(K::Enter)
                {
                    let n = if self.name.trim().is_empty() {
                        self.idee.clone()
                    } else {
                        self.name.trim().to_string()
                    };
                    let graine = self.seed.clone();
                    let o = self.options_monde();
                    self.lancer_creation_opts(&n, &graine, self.creative, o);
                }
            }
            Screen::Settings => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, x, y) = (280.0, cx - 140.0, h / 2.0 - 90.0);
                ui.panel(x, y, pw, 180.0);
                ui.center(cx, y + 9.0, "RÉGLAGES", BRASS);
                let held = inp.lmb;
                let s = &mut self.set;
                let (a, b, sw) = (x + 12.0, x + 142.0, 126.0);
                let mut row = y + 26.0;
                if let Some(v) = ui.slider(
                    a,
                    row,
                    sw,
                    &format!("Champ de vision : {}°", s.fov as i32),
                    (s.fov - 50.0) / 60.0,
                    held,
                ) {
                    s.fov = (50.0 + v * 60.0).round();
                }
                if let Some(v) = ui.slider(
                    b,
                    row,
                    sw,
                    &format!("Souris : {} %", (s.sens * 100.0).round()),
                    (s.sens - 0.2) / 2.3,
                    held,
                ) {
                    s.sens = ((0.2 + v * 2.3) * 20.0).round() / 20.0;
                }
                row += 22.0;
                if let Some(v) = ui.slider(
                    a,
                    row,
                    sw,
                    &format!("Finesse : {} %", (s.scale * 100.0).round()),
                    (s.scale - 0.5) / 0.5,
                    held,
                ) {
                    s.scale = ((0.5 + v * 0.5) * 20.0).round() / 20.0;
                }
                if let Some(v) = ui.slider(
                    b,
                    row,
                    sw,
                    &format!("Volume : {} %", (s.volume * 100.0).round()),
                    s.volume,
                    held,
                ) {
                    s.volume = v;
                }
                row += 22.0;
                if let Some(v) = ui.slider(
                    a,
                    row,
                    sw,
                    &format!("Musique : {} %", (s.music * 100.0).round()),
                    s.music,
                    held,
                ) {
                    s.music = v;
                }
                let oui = |b: bool| if b { "oui" } else { "non" };
                if ui.button(
                    b,
                    row,
                    sw,
                    16.0,
                    &format!("Balancement : {}", oui(s.balance)),
                    true,
                ) {
                    s.balance = !s.balance;
                }
                row += 22.0;
                if ui.button(
                    a,
                    row,
                    sw,
                    16.0,
                    &format!("Plein écran : {}", oui(s.full)),
                    true,
                ) {
                    s.full = !s.full;
                    self.apply = true;
                }
                if ui.button(
                    b,
                    row,
                    sw,
                    16.0,
                    &format!(
                        "Interface : {}",
                        ["grande", "moyenne", "petite"][s.menu.min(2) as usize]
                    ),
                    true,
                ) {
                    s.menu = (s.menu + 1) % 3;
                }
                row += 20.0;
                if ui.button(a, row, sw, 16.0, "Graphismes…", true) {
                    self.screen = Screen::Graphismes;
                }
                if ui.button(b, row, sw, 16.0, "Commandes", true) {
                    self.screen = Screen::Keys;
                }
                if ui.button(cx - 50.0, y + 154.0, 100.0, 18.0, "Retour", true) {
                    self.set.store();
                    self.screen = self.back.clone();
                }
            }
            Screen::Graphismes => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.55));
                let (pw, ph) = (380.0_f32.min(w - 16.0), 180.0);
                let (x, y) = ((cx - pw / 2.0).round(), (h - ph) / 2.0);
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 9.0, "GRAPHISMES", BRASS);
                let held = inp.lmb;
                let s = &mut self.set;
                let (a, b, sw) = (x + 12.0, x + 192.0, 176.0);
                let oui = |b: bool| if b { "oui" } else { "non" };
                let mut row = y + 26.0;
                if let Some(v) = ui.slider(
                    a,
                    row,
                    sw,
                    &format!("Affichage : {} chunks", s.radius),
                    (s.radius - 5) as f32 / 13.0,
                    held,
                ) {
                    s.radius = 5 + (v * 13.0).round() as i32;
                    s.sim_dist = s.sim_dist.min(s.radius);
                }
                if let Some(v) = ui.slider(
                    b,
                    row,
                    sw,
                    &format!("Simulation : {} chunks", s.sim_dist),
                    (s.sim_dist - 2) as f32 / 10.0,
                    held,
                ) {
                    s.sim_dist = (2 + (v * 10.0).round() as i32).min(s.radius);
                }
                row += 22.0;
                if let Some(v) = ui.slider(
                    a,
                    row,
                    sw,
                    &format!("Luminosité : {} %", (s.luminosite * 100.0).round()),
                    (s.luminosite - 0.5) / 1.0,
                    held,
                ) {
                    s.luminosite = ((0.5 + v) * 20.0).round() / 20.0;
                }
                let fps_txt = if s.fps_max == 0 {
                    "FPS max : illimité".to_string()
                } else {
                    format!("FPS max : {}", s.fps_max)
                };
                if let Some(v) = ui.slider(b, row, sw, &fps_txt, slider_depuis_fps(s.fps_max), held)
                {
                    s.fps_max = fps_depuis_slider(v);
                }
                row += 22.0;
                if ui.button(
                    a,
                    row,
                    sw,
                    16.0,
                    &format!("Synchro verticale : {}", oui(s.vsync)),
                    true,
                ) {
                    s.vsync = !s.vsync;
                    self.apply = true;
                }
                if ui.button(
                    b,
                    row,
                    sw,
                    16.0,
                    &format!("Transparences améliorées : {}", oui(s.transparence)),
                    true,
                ) {
                    s.transparence = !s.transparence;
                }
                row += 22.0;
                if ui.button(
                    a,
                    row,
                    sw,
                    16.0,
                    &format!(
                        "Particules : {}",
                        ["Minimal", "Réduits", "Toutes"][s.particules.min(2) as usize]
                    ),
                    true,
                ) {
                    s.particules = (s.particules + 1) % 3;
                }
                if let Some(v) = ui.slider(
                    b,
                    row,
                    sw,
                    &format!("Entités : {} %", s.entites),
                    (s.entites - 50) as f32 / 50.0,
                    held,
                ) {
                    let e = 50.0 + (v * 10.0).round() * 5.0;
                    s.entites = e.clamp(50.0, 100.0) as u8;
                }
                row += 22.0;
                if ui.button(
                    a,
                    row,
                    sw,
                    16.0,
                    &format!("FPS réduits inactif : {}", oui(s.inactif)),
                    true,
                ) {
                    s.inactif = !s.inactif;
                }
                if ui.button(
                    b,
                    row,
                    sw,
                    16.0,
                    &format!("Ombres : {}", oui(s.shadows)),
                    true,
                ) {
                    s.shadows = !s.shadows;
                }
                if ui.button(cx - 50.0, y + 154.0, 100.0, 18.0, "Retour", true) {
                    self.set.store();
                    self.screen = Screen::Settings;
                }
            }
            Screen::Keys => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.55));
                let (pw, ph) = (376.0, 208.0);
                let (x, y) = ((cx - pw / 2.0).round(), (h / 2.0 - ph / 2.0).round());
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 9.0, "COMMANDES", BRASS);
                for (i, (k, _, t)) in crate::touches::ACTIONS.iter().enumerate() {
                    let (c, l) = (i / 9, i % 9);
                    let (kx, ky) = (x + 12.0 + c as f32 * 180.0, y + 24.0 + l as f32 * 13.5);
                    let attend = self.saisie == Some(i);
                    let n = if attend {
                        if self.t.fract() < 0.6 {
                            "?".to_string()
                        } else {
                            String::new()
                        }
                    } else {
                        crate::touches::nom(*k)
                    };
                    if ui.button(kx, ky, 46.0, 12.0, &n, true) {
                        self.saisie = if attend { None } else { Some(i) };
                    }
                    if attend {
                        ui.frame(kx, ky, 46.0, 12.0, BRASS);
                    }
                    ui.text(kx + 52.0, ky + 2.0, t, if attend { CREAM } else { DIM });
                }
                let by = y + 149.0;
                ui.rect(x + 10.0, by - 2.0, pw - 20.0, 1.0, LINE);
                if self.saisie.is_some() {
                    ui.center(
                        cx,
                        by + 9.0,
                        "Pressez la nouvelle touche. Échap : annuler.",
                        BRASS,
                    );
                } else {
                    ui.text(
                        x + 12.0,
                        by + 3.0,
                        "Clic gauche casser, frapper · droit poser, activer · milieu prendre",
                        DIM,
                    );
                    ui.text(
                        x + 12.0,
                        by + 13.0,
                        "Molette, 1-9 objet · M carte · F1 interface · F2 image · F3 infos · F11 écran",
                        DIM,
                    );
                    ui.text(
                        x + 12.0,
                        by + 23.0,
                        "Cliquez sur une touche pour la changer.",
                        CREAM,
                    );
                }
                if ui.button(
                    cx - 104.0,
                    y + ph - 23.0,
                    100.0,
                    17.0,
                    "Par défaut",
                    !self.set.touches.is_empty(),
                ) {
                    self.set.touches.clear();
                    self.set.store();
                }
                if ui.button(cx + 4.0, y + ph - 23.0, 100.0, 17.0, "Retour", true) {
                    self.screen = if self.back == Screen::Pause {
                        Screen::Pause
                    } else {
                        Screen::Settings
                    };
                }
            }
            Screen::Credits => {
                ui.rect(
                    0.0,
                    0.0,
                    w,
                    h,
                    hex(
                        0x0a0f1e,
                        if self.back == Screen::Pause {
                            0.62
                        } else {
                            0.45
                        },
                    ),
                );
                let (pw, ph) = (336.0_f32.min(w - 28.0), 250.0_f32.min(h - 18.0));
                let (x, y) = ((cx - pw / 2.0).round(), ((h - ph) / 2.0).round());
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 10.0, crate::credits::TITRE, BRASS);
                // filet de laiton à losange central
                let fy = y + 23.0;
                let (g0, g1) = (hex(0xe0b566, 0.0), hex(0xe0b566, 0.75));
                ui.grad_h(cx - 76.0, fy, 69.0, 1.0, g0, g1);
                ui.grad_h(cx + 7.0, fy, 69.0, 1.0, g1, g0);
                ui.rect(cx - 1.0, fy - 2.0, 2.0, 5.0, BRASS);
                ui.rect(cx - 3.0, fy, 6.0, 1.0, BRASS);
                let mut row = y + 30.0;
                for sec in crate::credits::SECTIONS {
                    ui.center(cx, row, sec.titre, BRASS);
                    row += 11.0;
                    for ligne in sec.lignes {
                        ui.center(cx, row, ligne, CREAM);
                        row += 11.0;
                    }
                    row += 5.0;
                }
                let my = row + 2.0;
                let (l0, l1) = (hex(0x4a5778, 0.0), hex(0x4a5778, 0.9));
                let hw = (pw - 36.0) / 2.0;
                ui.grad_h(x + 18.0, my, hw, 1.0, l0, l1);
                ui.grad_h(cx, my, hw, 1.0, l1, l0);
                let mut ty = my + 7.0;
                let lignes = ui.wrap(crate::credits::MENTION, pw - 44.0);
                for ligne in &lignes {
                    ui.center(cx, ty, ligne, DIM);
                    ty += 11.0;
                }
                if ui.button(
                    cx - 55.0,
                    y + ph - 28.0,
                    110.0,
                    18.0,
                    crate::credits::RETOUR,
                    true,
                ) {
                    self.screen = self.back.clone();
                }
            }
            Screen::Multiplayer => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, ph) = (280.0_f32.min(w - 28.0), 150.0_f32.min(h - 18.0));
                let (x, y) = ((cx - pw / 2.0).round(), ((h - ph) / 2.0).round());
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 9.0, "MULTIJOUEUR", BRASS);
                if ui.button(cx - 80.0, y + 28.0, 160.0, 20.0, "Créer un serveur", true) {
                    self.worlds = list_worlds();
                    self.choix_hote = 0;
                    self.multi_msg = None;
                    self.screen = Screen::Heberger;
                }
                if ui.button(cx - 80.0, y + 52.0, 160.0, 20.0, "Rejoindre", true) {
                    self.multi_msg = None;
                    self.screen = Screen::Rejoindre;
                }
                ui.center(cx, y + 86.0, "Locale ou Internet. 2 à 4 joueurs.", DIM);
                ui.center(cx, y + 98.0, "Le monde solo reste solo.", DIM);
                if ui.button(cx - 55.0, y + ph - 28.0, 110.0, 18.0, "Retour", true) {
                    self.screen = Screen::Title;
                }
            }
            Screen::Heberger => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, ph) = (300.0_f32.min(w - 28.0), 190.0_f32.min(h - 18.0));
                let (x, y) = ((cx - pw / 2.0).round(), ((h - ph) / 2.0).round());
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 9.0, "HÉBERGER", BRASS);
                let n = self.worlds.len();
                let choix = self.choix_hote.min(n);
                let label = if choix == 0 {
                    "Nouveau monde (Survie)".to_string()
                } else {
                    format!("Monde : {}", clipn(&self.worlds[choix - 1].1.name, 16))
                };
                ui.center(cx, y + 29.0, &label, CREAM);
                if ui.button(cx - 125.0, y + 42.0, 120.0, 18.0, "Précédent", n > 0) {
                    self.choix_hote = if choix == 0 { n } else { choix - 1 };
                }
                if ui.button(cx + 5.0, y + 42.0, 120.0, 18.0, "Suivant", n > 0) {
                    self.choix_hote = if choix >= n { 0 } else { choix + 1 };
                }
                ui.center(
                    cx,
                    y + 68.0,
                    &format!("Port {} · local ou Internet", self.port_hote),
                    DIM,
                );
                ui.center(
                    cx,
                    y + 79.0,
                    "2 à 4 joueurs · le monde reste chez l'hôte.",
                    DIM,
                );
                let pvp = if self.pvp_hote {
                    "PVP : Activé (cliquer pour changer)"
                } else {
                    "PVP : Désactivé (cliquer pour changer)"
                };
                if ui.button(cx - 118.0, y + 91.0, 236.0, 18.0, pvp, true) {
                    self.pvp_hote = !self.pvp_hote;
                }
                if let Some(m) = &self.multi_msg {
                    ui.center(cx, y + 144.0, m, hex(0xe08a6a, 1.0));
                }
                if ui.button(cx - 80.0, y + 112.0, 160.0, 20.0, "Créer un serveur", true) {
                    self.lancer_hebergement();
                }
                if ui.button(cx - 55.0, y + ph - 28.0, 110.0, 18.0, "Retour", true) {
                    self.multi_msg = None;
                    self.screen = Screen::Multiplayer;
                }
            }
            Screen::Rejoindre => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.45));
                let (pw, ph) = (300.0_f32.min(w - 28.0), 160.0_f32.min(h - 18.0));
                let (x, y) = ((cx - pw / 2.0).round(), ((h - ph) / 2.0).round());
                ui.panel(x, y, pw, ph);
                ui.center(cx, y + 9.0, "REJOINDRE", BRASS);
                ui.text(x + 14.0, y + 28.0, "Adresse de l'hôte", DIM);
                ui.rect(x + 14.0, y + 40.0, pw - 28.0, 17.0, hex(0x0c1120, 0.95));
                ui.frame(x + 14.0, y + 40.0, pw - 28.0, 17.0, BRASS);
                for c in inp.text.chars().filter(|c| {
                    !c.is_control()
                        && (c.is_ascii_alphanumeric() || ".:-_".contains(*c))
                        && crate::font::glyph(*c).is_some()
                }) {
                    if self.adresse_invite.chars().count() < 40 {
                        self.adresse_invite.push(c);
                    }
                }
                if inp.hit(K::Backspace) {
                    self.adresse_invite.pop();
                }
                let curseur = if (self.t * 2.0) as i32 % 2 == 0 {
                    "_"
                } else {
                    ""
                };
                if self.adresse_invite.is_empty() {
                    ui.text(
                        x + 19.0,
                        y + 45.0,
                        &format!("127.0.0.1:{}{curseur}", crate::reseau::PORT_DEFAUT),
                        [0.55, 0.60, 0.72, 0.65],
                    );
                } else {
                    ui.text(
                        x + 19.0,
                        y + 45.0,
                        &format!("{}{curseur}", self.adresse_invite),
                        CREAM,
                    );
                }
                ui.center(
                    cx,
                    y + 68.0,
                    "Locale ou Internet · port 7777 par défaut",
                    DIM,
                );
                if let Some(m) = &self.multi_msg {
                    ui.center(cx, y + 84.0, m, hex(0xe08a6a, 1.0));
                }
                let occupe = self.reseau.is_some();
                if ui.button(x + 14.0, y + 100.0, 76.0, 20.0, "Chercher", !occupe) {
                    let trouves = crate::reseau::chercher_hotes(crate::reseau::PORT_DEFAUT);
                    if let Some(h) = trouves.first() {
                        self.adresse_invite = h.adresse.clone();
                        self.multi_msg = Some(if trouves.len() > 1 {
                            format!("{} hôtes trouvés : {}", trouves.len(), h.nom)
                        } else {
                            format!("Hôte trouvé : {}", h.nom)
                        });
                    } else {
                        self.multi_msg = Some("Aucun hôte trouvé sur le réseau local.".into());
                    }
                }
                if ui.button(cx - 45.0, y + 100.0, 90.0, 20.0, "Rejoindre", !occupe)
                    || (inp.hit(K::Enter) && !occupe)
                {
                    self.tenter_rejoindre();
                }
                if ui.button(cx - 55.0, y + ph - 28.0, 110.0, 18.0, "Retour", true) {
                    self.fermer_reseau();
                    self.multi_msg = None;
                    self.screen = Screen::Multiplayer;
                }
            }
            Screen::Pause => {
                ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 0.5));
                let (x, y) = (cx - 80.0, h / 2.0 - 80.0);
                ui.panel(x, y, 160.0, 160.0);
                ui.center(cx, y + 9.0, "PAUSE", BRASS);
                if ui.button(x + 12.0, y + 24.0, 136.0, 20.0, "Reprendre", true) {
                    self.screen = Screen::Play;
                    self.want_grab = true;
                }
                if ui.button(x + 12.0, y + 48.0, 136.0, 20.0, "Réglages", true) {
                    self.back = Screen::Pause;
                    self.screen = Screen::Settings;
                }
                if ui.button(x + 12.0, y + 72.0, 136.0, 20.0, "Commandes", true) {
                    self.back = Screen::Pause;
                    self.screen = Screen::Keys;
                }
                if ui.button(
                    x + 12.0,
                    y + 96.0,
                    136.0,
                    20.0,
                    crate::credits::BOUTON,
                    true,
                ) {
                    self.back = Screen::Pause;
                    self.screen = Screen::Credits;
                }
                let invite = self
                    .game
                    .as_ref()
                    .is_some_and(|g| g.role == crate::reseau::RoleJeu::Invite);
                if ui.button(
                    x + 12.0,
                    y + 124.0,
                    136.0,
                    20.0,
                    if invite {
                        "Quitter la partie"
                    } else {
                        "Sauvegarder et quitter"
                    },
                    true,
                ) {
                    self.leave();
                }
                // hôte : adresse à donner aux joueurs (publique si connue)
                if self
                    .game
                    .as_ref()
                    .is_some_and(|g| g.role == crate::reseau::RoleJeu::Hote)
                {
                    let a = self.adresse_publique.clone().or_else(|| {
                        self.reseau.as_ref().and_then(|s| match s {
                            Session::Hote(h) => Some(h.adresse.clone()),
                            Session::Invite(_) => None,
                        })
                    });
                    if let Some(a) = a {
                        ui.center(cx, y + 164.0, &format!("Serveur : {a}"), BRASS);
                    }
                }
            }
            Screen::Play | Screen::Loading => {}
        }
    }
    fn open_create(&mut self) {
        self.screen = Screen::Create;
        self.proposer();
        self.name.clear();
        self.seed.clear();
        self.field = 0;
        self.monde_paisible = false;
        self.monde_difficile = false;
        self.monde_encre = 0;
        self.monde_jour_court = false;
        self.monde_mort_def = false;
        self.monde_sans_ruines = false;
    }
    pub fn options_monde(&self) -> crate::game::OptionsMonde {
        crate::game::OptionsMonde {
            paisible: self.monde_paisible,
            difficile: self.monde_difficile,
            encre: self.monde_encre,
            jour_court: self.monde_jour_court,
            mort_definitive: self.monde_mort_def,
            sans_ruines: self.monde_sans_ruines,
        }
    }
    /// Nom de monde proposé, différent à chaque fois.
    fn proposer(&mut self) {
        let k = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(7, |d| {
                d.subsec_millis() as i32 * 31 + d.as_secs() as i32 % 9973
            });
        let lieu = crate::ruins::nom([k, 3, k / 7]);
        self.idee = format!(
            "{} {lieu}",
            [
                "Les rives de",
                "La combe de",
                "Le guet de",
                "Les hauts de",
                "Le val de",
                "La veille de"
            ][k as usize % 6]
        );
    }
    fn load(&mut self, p: PathBuf, m: Meta) {
        self.lancer_ouverture(p, m);
    }
    /// Ouvre l'écran de chargement d'un nouveau monde (bouton « Créer »).
    pub fn lancer_creation(&mut self, nom: &str, graine: &str, creatif: bool) {
        let o = crate::game::OptionsMonde::default();
        self.lancer_creation_opts(nom, graine, creatif, o);
    }
    pub fn lancer_creation_opts(
        &mut self,
        nom: &str,
        graine: &str,
        creatif: bool,
        o: crate::game::OptionsMonde,
    ) {
        self.photo = None;
        self.vue = false;
        let g = Game::create_opts(nom, graine, creatif, self.set.radius, o);
        self.game = Some(g);
        self.chargement = Some(Chargement::monde(But::Creation, nom));
        self.screen = Screen::Loading;
        self.want_grab = false;
        self.back = Screen::Title;
    }
    /// Ouvre l'écran de chargement d'un monde existant (bouton « Jouer » ou « Reprendre »).
    pub fn lancer_ouverture(&mut self, p: PathBuf, m: Meta) {
        let nom = m.name.clone();
        self.photo = None;
        self.vue = false;
        let g = Game::open(Some(p), m, self.set.radius);
        self.game = Some(g);
        self.chargement = Some(Chargement::monde(But::Ouverture, &nom));
        self.screen = Screen::Loading;
        self.want_grab = false;
    }
    /// Un pas de l'écran de chargement : fait avancer le vrai travail (colonnes du monde,
    /// banque de sons), puis dessine l'écran. Pendant le fondu de sortie, le menu ou la
    /// partie est dessiné dessous et apparaît peu à peu.
    fn tick_chargement(&mut self, r: &mut Renderer, dt: f32, w: u32, h: u32) -> Frame {
        if let Some(rx) = &self.banque {
            match rx.try_recv() {
                Ok(b) => {
                    self.audio.installer(b, self.son);
                    self.banque = None;
                    if let Some(c) = &mut self.chargement {
                        c.audio_pret = true;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    self.banque = None;
                    if let Some(c) = &mut self.chargement {
                        c.audio_pret = true;
                    }
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some(but) = self.chargement.as_ref().map(|c| c.but) else {
            self.screen = Screen::Title;
            return self.tick(r, &Input::default(), 0.0, w, h);
        };
        let fini = {
            let Some(g) = self.game.as_mut() else {
                unreachable!("un écran de chargement a toujours un monde")
            };
            if but == But::Demarrage {
                g.pl.yaw = 0.6 + self.t * 0.012;
            }
            if g.role == crate::reseau::RoleJeu::Invite {
                // l'invité charge le monde autour de sa position et reçoit les instantanés
                g.update_invite(1.0 / 60.0);
            } else {
                g.update(None, 1.0 / 60.0, 0.0);
            }
            let charge = g.world.charge;
            let pret_monde = charge >= 0.999 && g.ready;
            let audio = self.chargement.as_ref().is_some_and(|c| c.audio_pret);
            let ch = self.chargement.as_mut().unwrap();
            if pret_monde {
                ch.calme += 1;
            } else {
                ch.calme = 0;
            }
            // quelques images de calme : les derniers envois vers la carte se terminent
            let monde_pret = pret_monde && ch.calme >= 6;
            let (travail, pret) = match but {
                But::Demarrage => (
                    0.32 * audio as u32 as f32 + 0.68 * charge,
                    audio && monde_pret,
                ),
                _ => (charge, monde_pret),
            };
            ch.avancer(dt, travail, pret)
        };
        if fini {
            self.finir_chargement();
            return self.tick(r, &Input::default(), 0.0, w, h);
        }
        let Some(ch) = self.chargement.as_ref() else {
            unreachable!()
        };
        let sortie = ch.phase == Phase::Sortie;
        let alpha = ch.opacite();
        let Some(g) = self.game.as_mut() else {
            unreachable!()
        };
        let fov = if but == But::Demarrage {
            62.0
        } else {
            self.set.fov
        };
        let mut f = g.frame(r, fov, sortie && but != But::Demarrage);
        f.exposure *= self.set.luminosite;
        if but == But::Demarrage {
            f.view_ents.clear();
            f.parts.clear();
        }
        let atlas = self.atlas.clone();
        let mut ui = Ui::new(&atlas, w, h, (-1.0, -1.0), self.set.menu);
        ui.click = false;
        if sortie {
            if but == But::Demarrage {
                let vide = Input::default();
                self.menus(&mut ui, &vide, Screen::Title);
            } else if self.hud {
                if let Some(g) = self.game.as_ref() {
                    hud(&mut ui, g, false, 0.0, self.fps, r, false);
                }
            }
        }
        if let Some(ch) = self.chargement.as_ref() {
            crate::chargement::dessiner(&mut ui, ch, alpha);
        }
        f.ui = ui.v;
        f
    }
    /// Le fondu est fini : on entre dans le menu ou dans la partie.
    fn finir_chargement(&mut self) {
        let Some(ch) = self.chargement.take() else {
            return;
        };
        self.want_grab = false;
        match ch.but {
            But::Demarrage => {
                self.screen = Screen::Title;
            }
            But::Creation | But::Ouverture => {
                self.screen = Screen::Play;
                self.hud = true;
                self.want_grab = self
                    .game
                    .as_ref()
                    .is_some_and(|g| g.open.is_none() && g.hp > 0.0);
                // hébergement demandé depuis l'écran Héberger : le serveur démarre
                // quand le monde est chargé et prêt à faire autorité.
                if let Some(port) = self.heberger_apres.take() {
                    if let Some(g) = self.game.take() {
                        if let Err(e) = self.heberger(g, port) {
                            self.multi_msg = Some(e);
                            self.panorama();
                            self.screen = Screen::Heberger;
                            self.want_grab = false;
                        }
                    }
                }
            }
        }
    }
    pub fn finish(&mut self) {
        if let Some(g) = &mut self.game {
            if g.dir.is_some() && g.role != crate::reseau::RoleJeu::Invite {
                g.save();
            }
        }
        self.fermer_reseau();
        self.set.store();
    }

    // --- Multijoueur local : préparation des écrans et des sessions ------

    /// Démarre un serveur local pour un monde déjà chargé. Rend le port d'écoute.
    /// Le port 0 choisit un port libre (utile aux scénarios).
    pub fn heberger(&mut self, mut g: Game, port: u16) -> Result<u16, String> {
        let nom = g.meta.name.clone();
        let h = crate::reseau::Hote::demarrer_nomme(port, &nom)?;
        let p = h.port;
        let adresse = h.adresse.clone();
        g.role = crate::reseau::RoleJeu::Hote;
        // l'option PVP cochée à la création du serveur s'applique au monde hébergé
        g.meta.pvp = self.pvp_hote;
        g.noms.resize(g.joueurs.len().max(1), String::new());
        if g.noms[0].is_empty() {
            g.noms[0] = "Joueur 1".into();
        }
        self.adresse_publique = None;
        self.renaissance_invite = 0.0;
        g.world.journaliser = true;
        g.world.journal.clear();
        g.absents.resize(g.joueurs.len(), false);
        g.entrees_distantes.clear();
        g.entrees_distantes.resize(g.joueurs.len(), None);
        g.say(format!("Serveur local : {adresse}"));
        self.reseau = Some(Session::Hote(h));
        self.entrees_reseau.clear();
        self.game = Some(g);
        self.chargement = None;
        self.screen = Screen::Play;
        self.hud = true;
        self.want_grab = true;
        self.multi_msg = None;
        self.net_t = 0.0;
        self.reference_invite = None;
        self.seq_envoi_invite = 0;
        self.nefs_envoyees.clear();
        Ok(p)
    }

    /// Bouton « Créer un serveur » de l'écran Héberger : charge le monde choisi,
    /// puis démarrera le serveur à la fin de l'écran de chargement.
    fn lancer_hebergement(&mut self) {
        let choix = self.choix_hote.min(self.worlds.len());
        let (g, nom, but) = if choix == 0 {
            (
                Game::create("Monde hébergé", "", false, self.set.radius),
                "Monde hébergé".to_string(),
                But::Creation,
            )
        } else {
            let (p, m) = self.worlds[choix - 1].clone();
            let nom = m.name.clone();
            (Game::open(Some(p), m, self.set.radius), nom, But::Ouverture)
        };
        self.photo = None;
        self.vue = false;
        self.heberger_apres = Some(self.port_hote);
        self.game = Some(g);
        self.chargement = Some(Chargement::monde(but, &nom));
        self.screen = Screen::Loading;
        self.want_grab = false;
        self.back = Screen::Title;
    }

    /// Bouton « Rejoindre » de l'écran Rejoindre : ouvre la connexion TCP locale.
    pub fn tenter_rejoindre(&mut self) {
        if self.reseau.is_some() {
            return;
        }
        match crate::reseau::Invite::connecter(&self.adresse_invite, "Joueur") {
            Ok(inv) => {
                self.multi_msg = Some(format!("Connexion à {}…", inv.adresse));
                self.reseau = Some(Session::Invite(inv));
            }
            Err(e) => self.multi_msg = Some(e),
        }
    }

    /// Prépare la partie côté invité à partir du message d'accueil de l'hôte.
    fn demarrer_invite(
        &mut self,
        id: u8,
        meta: crate::game::Meta,
        modifs: Vec<crate::reseau::BlocReseau>,
        temps: f64,
    ) {
        self.photo = None;
        self.vue = false;
        let nom = meta.name.clone();
        let mut g = Game::open(None, meta, self.set.radius);
        g.role = crate::reseau::RoleJeu::Invite;
        g.local = id as usize;
        g.assurer_joueur(id as usize);
        for i in 0..=id as usize {
            if i < g.absents.len() {
                g.absents[i] = false;
            }
        }
        g.time = temps;
        for b in modifs {
            g.recevoir_bloc(b);
        }
        self.id_invite = id;
        self.game = Some(g);
        self.reference_invite = None;
        self.seq_envoi_invite = 0;
        self.renaissance_invite = 0.0;
        self.multi_msg = None;
        self.chargement = Some(Chargement::monde(But::Ouverture, &nom));
        self.screen = Screen::Loading;
        self.want_grab = false;
    }

    /// Lit les événements réseau sans bloquer et les applique au monde.
    fn reseau_evenements(&mut self) {
        let Some(mut sess) = self.reseau.take() else {
            return;
        };
        let mut fermer = false;
        match &mut sess {
            Session::Hote(h) => {
                // résultat de l'ouverture automatique du port sur la box
                let recu = h.upnp.as_ref().and_then(|rx| rx.try_recv().ok());
                if recu.is_some() {
                    h.upnp = None;
                }
                if let Some(r) = recu {
                    let port = h.port;
                    if let Some(ip) = &r.ip_publique {
                        self.adresse_publique = Some(format!("{ip}:{port}"));
                    }
                    if let Some(g) = self.game.as_mut() {
                        let msg = match (&r.ip_publique, r.port_ouvert) {
                            (Some(ip), true) => format!(
                                "Ouvert sur Internet : {ip}:{port} (UPnP)."
                            ),
                            (Some(ip), false) => format!(
                                "IP publique : {ip}:{port} — ouvrez le port {port} TCP et UDP sur la box (UPnP indisponible)."
                            ),
                            (None, _) => format!(
                                "Internet : ouvrez le port {port} TCP et UDP sur la box (UPnP indisponible)."
                            ),
                        };
                        g.say_duree(msg, 12.0);
                    }
                }
                while let Ok(evt) = h.evts.try_recv() {
                    match evt {
                        crate::reseau::EvtHote::Connexion { id, nom } => {
                            if let Some(g) = self.game.as_mut() {
                                if g.role != crate::reseau::RoleJeu::Hote {
                                    continue;
                                }
                                g.assurer_joueur(id as usize);
                                if g.noms.len() <= id as usize {
                                    g.noms.resize(id as usize + 1, String::new());
                                }
                                g.noms[id as usize] = nom.clone();
                                let mut meta = g.meta.clone();
                                meta.fresh = false;
                                let modifs = g.blocs_modifies();
                                let msg = crate::reseau::MessageHote::Bienvenue {
                                    id,
                                    meta: Box::new(meta),
                                    modifs,
                                    temps: g.time,
                                };
                                h.envoyer(Some(id), &msg);
                                let nefs: Vec<crate::nef::NefS> =
                                    g.nefs.iter().map(|n| n.store()).collect();
                                h.envoyer(Some(id), &crate::reseau::MessageHote::Nefs { nefs });
                                if !h.joueurs.iter().any(|(j, _)| *j == id) {
                                    h.joueurs.push((id, nom.clone()));
                                }
                                g.say(format!("{nom} rejoint la partie."));
                            }
                        }
                        crate::reseau::EvtHote::Entree { id, entree } => {
                            if let Some((_, last)) = self
                                .entrees_reseau
                                .iter_mut()
                                .find(|(j, _)| *j == id as usize)
                            {
                                last.fusionner(&entree);
                            } else {
                                self.entrees_reseau.push((id as usize, entree));
                            }
                        }
                        crate::reseau::EvtHote::Message { id, msg } => {
                            if let Some(g) = self.game.as_mut() {
                                if g.role == crate::reseau::RoleJeu::Hote {
                                    match msg {
                                        crate::reseau::MessageInvite::EtatLocal(etat) => {
                                            g.appliquer_etat_local(id as usize, &etat);
                                        }
                                        // les entrées de repli TCP arrivent déjà par EvtHote::Entree
                                        crate::reseau::MessageInvite::Entree(_) => {}
                                    }
                                }
                            }
                        }
                        crate::reseau::EvtHote::Deconnexion { id, nom } => {
                            h.joueurs.retain(|(j, _)| *j != id);
                            if let Some(g) = self.game.as_mut() {
                                g.retirer_joueur_reseau(id as usize);
                                if g.role == crate::reseau::RoleJeu::Hote {
                                    g.say(format!("{nom} a quitté la partie."));
                                }
                            }
                        }
                    }
                }
            }
            Session::Invite(inv) => {
                while let Ok(evt) = inv.evts.try_recv() {
                    match evt {
                        crate::reseau::EvtInvite::Bienvenue {
                            id,
                            meta,
                            modifs,
                            temps,
                        } => {
                            self.demarrer_invite(id, *meta, modifs, temps);
                        }
                        crate::reseau::EvtInvite::Bloc(b) => {
                            if let Some(g) = self.game.as_mut() {
                                g.recevoir_bloc(b);
                            }
                        }
                        crate::reseau::EvtInvite::Blocs(v) => {
                            if let Some(g) = self.game.as_mut() {
                                for b in v {
                                    g.recevoir_bloc(b);
                                }
                            }
                        }
                        crate::reseau::EvtInvite::Nefs(v) => {
                            if let Some(g) = self.game.as_mut() {
                                g.appliquer_nefs(&v);
                            }
                        }
                        crate::reseau::EvtInvite::Etat(e) => {
                            if let Some(g) = self.game.as_mut() {
                                if g.role == crate::reseau::RoleJeu::Invite {
                                    g.appliquer_etat(&e);
                                    let apres = Self::etat_local_invite(g);
                                    // ne pas effacer un changement local pas encore envoyé
                                    let en_attente =
                                        self.reference_invite.as_ref().is_some_and(|prev| {
                                            let mut a = apres.clone();
                                            a.seq = prev.seq;
                                            a != *prev
                                        });
                                    if !en_attente {
                                        self.reference_invite = Some(apres);
                                    }
                                }
                            }
                        }
                        crate::reseau::EvtInvite::Ferme(raison) => {
                            self.multi_msg = Some(raison);
                            fermer = true;
                        }
                    }
                }
            }
        }
        if fermer {
            self.fermer_reseau();
            match self.screen {
                Screen::Loading | Screen::Play | Screen::Pause => {
                    let msg = self.multi_msg.take().unwrap_or_default();
                    self.worlds = list_worlds();
                    self.vues = Default::default();
                    self.panorama();
                    if let Some(g) = self.game.as_mut() {
                        g.say(msg);
                    }
                    self.want_grab = false;
                }
                _ => {}
            }
        } else {
            self.reseau = Some(sess);
        }
    }
}
fn clipn(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        s.chars().take(n - 1).chain(['…']).collect()
    } else {
        s.into()
    }
}

/// Titre dessiné en gros pixels, le second A est une lanterne allumée.
pub fn logo(ui: &mut Ui, cx: f32, y: f32, t: f32) {
    logo_a(ui, cx, y, t, 1.0);
}

/// Même titre, avec une opacité multipliée (fondu de l'écran de chargement).
pub fn logo_a(ui: &mut Ui, cx: f32, y: f32, t: f32, op: f32) {
    let k = 6.0;
    let word = "FANAL";
    let w = ui.width(word) * k;
    let mut x = (cx - w / 2.0).round();
    for (i, c) in word.chars().enumerate() {
        let (gw, rows) = crate::font::glyph(c).unwrap();
        for (j, r) in rows.iter().enumerate().skip(3).take(7) {
            for (n, on) in r.iter().enumerate() {
                let (px, py) = (x + n as f32 * k, y + (j - 3) as f32 * k);
                if *on {
                    ui.rect(px + 2.0, py + 2.0, k, k, hex(0x05070d, 0.6 * op));
                }
            }
        }
        for (j, r) in rows.iter().enumerate().skip(3).take(7) {
            for (n, on) in r.iter().enumerate() {
                let (px, py) = (x + n as f32 * k, y + (j - 3) as f32 * k);
                let f = (j - 3) as f32 / 7.0;
                if *on {
                    let a = [1.0 - 0.10 * f, 0.95 - 0.23 * f, 0.84 - 0.42 * f, op];
                    ui.rect(px, py, k, k, a);
                    ui.rect(px, py, k, 1.0, hex(0xffffff, 0.45 * op));
                } else if i == 3 && (1..=2).contains(&(j - 3)) && (1..=3).contains(&n) {
                    let fl = 0.75 + 0.25 * (t * 5.0 + n as f32).sin() * (t * 2.3).cos();
                    ui.rect(px, py, k, k, [1.0, 0.72, 0.26, fl * op]);
                }
            }
        }
        x += (gw as f32 + 1.0) * k;
    }
}

/// Repères du mode photo : tiers, heure, focale.
fn cadre(ui: &mut Ui, g: &Game, p: &Photo) {
    let (w, h) = (ui.w, ui.h);
    for i in 1..3 {
        ui.rect(
            (w * i as f32 / 3.0).round(),
            0.0,
            1.0,
            h,
            hex(0xfff6e0, 0.10),
        );
        ui.rect(
            0.0,
            (h * i as f32 / 3.0).round(),
            w,
            1.0,
            hex(0xfff6e0, 0.10),
        );
    }
    ui.grad(
        0.0,
        h - 34.0,
        w,
        34.0,
        hex(0x0a0f1e, 0.0),
        hex(0x0a0f1e, 0.75),
    );
    let t = env::tod(g.time) * 24.0;
    let mm = 12.0 / (p.fov.to_radians() / 2.0).tan();
    ui.text(8.0, 8.0, "PHOTO", BRASS);
    ui.text(
        44.0,
        8.0,
        &format!(
            "{:02} h {:02} · {mm:.0} mm · {}",
            t as i32,
            (t.fract() * 60.0) as i32,
            if p.vie { "le monde vit" } else { "monde figé" }
        ),
        CREAM,
    );
    ui.center(
        w / 2.0,
        h - 24.0,
        &format!(
            "Clic : enregistrer · Molette : focale · Flèches : heure · {} : figer ou non",
            crate::touches::nom(K::KeyV)
        ),
        CREAM,
    );
    ui.center(
        w / 2.0,
        h - 12.0,
        "ZQSD, Espace, Maj : déplacer l'œil · F1 : cacher l'aide · P : revenir",
        DIM,
    );
}
fn hud(
    ui: &mut Ui,
    g: &Game,
    debug: bool,
    debug_k: f32,
    fps: f32,
    r: &Renderer,
    carte_ouverte: bool,
) {
    let (w, h) = (ui.w, ui.h);
    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    if !g.ready {
        ui.rect(0.0, 0.0, w, h, hex(0x0a0f1e, 1.0));
        logo(ui, cx, cy - 50.0, g.clock);
        let p = (g.world.ready_radius / 2.5).clamp(0.0, 1.0);
        ui.rect(cx - 60.0, cy + 20.0, 120.0, 4.0, INK2);
        ui.rect(cx - 60.0, cy + 20.0, 120.0 * p, 4.0, BRASS);
        ui.center(cx, cy + 32.0, "Le monde se dessine…", DIM);
        return;
    }
    // réticule
    for (x, y, a, b) in [
        (-3.0, 0.0, 2.0, 1.0),
        (2.0, 0.0, 2.0, 1.0),
        (0.0, -3.0, 1.0, 2.0),
        (0.0, 2.0, 1.0, 2.0),
    ] {
        ui.rect(cx + x, cy + y, a, b, hex(0xfff6e0, 0.85));
    }
    if g.mark > 0.0 {
        let k = (g.mark * 4.0).min(1.0);
        for (x, y) in [(-5.0, -5.0), (4.0, -5.0), (-5.0, 4.0), (4.0, 4.0)] {
            ui.rect(cx + x, cy + y, 1.0, 1.0, [1.0, 0.85, 0.45, k]);
            ui.rect(cx + x * 0.8, cy + y * 0.8, 1.0, 1.0, [1.0, 0.85, 0.45, k]);
        }
    }
    if let Some(l) = &g.levi {
        // cinq lumières à délivrer
        let on = (l.t * 6.0).sin() > 0.0 && l.st == crate::leviathan::Lv::Vise;
        ui.center(cx, 31.0, "LÉVIATHAN D'ENCRE", if on { RED } else { CREAM });
        for k in 0..5 {
            let x = cx - 62.0 + k as f32 * 25.0;
            let v = (g.meta.levi[k] / crate::leviathan::VIE).clamp(0.0, 1.0);
            ui.rect(x, 42.0, 24.0, 6.0, hex(0x141a2b, 0.85));
            ui.rect(
                x + 1.0,
                43.0,
                22.0 * v,
                4.0,
                if l.flash[k] > 0.3 { CREAM } else { BRASS },
            );
        }
    }
    hotbar(ui, g, cx, h - 24.0);
    if !g.meta.creative {
        vitals(ui, g, cx, h - 37.0);
    }
    // panneau F3 (5 lignes) : la boussole descend dessous pour ne pas être recouverte
    let f3_k = if debug || debug_k > 0.0 {
        (debug_k * debug_k * (3.0 - 2.0 * debug_k)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let f3_h = 6.0 + 5.0 * 11.0 + 2.0;
    // la grande carte couvre le ruban : on ne le dessine pas sous elle
    if !carte_ouverte {
        compass(ui, g, f3_k * (f3_h + 4.0));
    }
    // étape en cours, puis annonce quand elle est franchie
    // (le F3 masque les petits objectifs : ils reprennent leur place quand on le retire)
    let fait = if debug { None } else { g.fait };
    if let (Some((i, t)), None) = (fait, g.open) {
        let a = (t * 1.5).min(1.0) * ((5.0 - t) * 3.0).min(1.0);
        let s = crate::carnet::PAS[i].0;
        let bw = ui.width(s).max(70.0) + 40.0;
        ui.rect(cx - bw / 2.0, 62.0, bw, 27.0, [0.06, 0.08, 0.15, 0.80 * a]);
        ui.rect(
            cx - bw / 2.0,
            62.0,
            bw,
            1.0,
            [BRASS[0], BRASS[1], BRASS[2], a],
        );
        ui.rect(
            cx - bw / 2.0,
            88.0,
            bw,
            1.0,
            [BRASS[0], BRASS[1], BRASS[2], a],
        );
        ui.center(
            cx,
            66.0,
            "Étape franchie",
            [BRASS[0], BRASS[1], BRASS[2], a],
        );
        ui.center(cx, 77.0, s, [0.96, 0.94, 0.88, a]);
    }
    if !debug && !g.meta.creative && g.open.is_none() {
        if let Some(i) = g.goal() {
            ui.rect(6.0, 8.0, 3.0, 3.0, BRASS);
            ui.text(12.0, 6.0, crate::carnet::PAS[i].0, [0.88, 0.80, 0.62, 0.9]);
            if g.meta.played < 90.0 && 70.0 + ui.width(crate::carnet::PAS[i].0) < cx - 98.0 {
                ui.text(
                    12.0 + ui.width(crate::carnet::PAS[i].0) + 8.0,
                    6.0,
                    &format!("{} : carnet", crate::touches::nom(K::KeyJ)),
                    DIM,
                );
            }
        }
    }
    if g.hop > 0.0 {
        ui.rect(0.0, 0.0, w, h, [1.0, 0.93, 0.75, g.hop.min(1.0)]);
    }
    for (i, (s, l)) in g.picked.iter().rev().enumerate() {
        let a = l.min(1.0);
        let y = h - 22.0 - i as f32 * 13.0;
        ui.icon(s.id as u32, w - 16.0, y, 12.0, [1.0, 1.0, 1.0, a]);
        ui.right(
            w - 19.0,
            y + 3.0,
            &format!("{} +{}", items::name(s.id), s.n),
            [0.96, 0.94, 0.88, a],
        );
    }
    if let Some(t) = g.sleeping {
        let k = (1.0 - (t - 1.5).abs() / 1.5).clamp(0.0, 1.0) * 1.6;
        ui.rect(0.0, 0.0, w, h, hex(0x05070d, k.min(1.0)));
    }
    if let Some(n) = g.helm.and_then(|i| g.nefs.get(i)) {
        let s = format!(
            "Altitude {:.0} · {:.0} blocs/s",
            n.pos.y - crate::gen::SEA as f64,
            n.vel.length()
        );
        ui.center(cx, h - 74.0, &s, BRASS);
        ui.center(
            cx,
            h - 63.0,
            &{
                let n = crate::touches::nom;
                format!(
                    "{} monter · {} descendre · {} virer · {} vue · {} lâcher · {} amarrer",
                    n(K::Space),
                    n(K::ShiftLeft),
                    n(K::KeyR),
                    n(K::KeyT),
                    n(K::KeyV),
                    n(K::KeyC)
                )
            },
            CREAM,
        );
    } else if g.nefs.iter().any(|n| n.hold().hits(&g.pl.aabb())) {
        ui.center(cx, h - 63.0, "V prendre la barre · C amarrer", CREAM);
    }
    if !g.truelle.plan.is_empty() && g.open.is_none() {
        let n = g.truelle.plan.len();
        ui.center(
            cx,
            cy + 12.0,
            &format!("{} × {n}", items::name(id(g.truelle.s) as u16)),
            BRASS,
        );
    }
    if g.shape_t > 0.0 {
        ui.center(
            cx,
            h - 58.0,
            SHAPES[g.shape as usize],
            [BRASS[0], BRASS[1], BRASS[2], (g.shape_t * 2.0).min(1.0)],
        );
    }
    let mut y = if g.levi.is_some() {
        43.0
    } else if debug {
        72.0
    } else {
        20.0
    };
    for (t, l) in &g.toast {
        let a = l.min(1.0);
        // la colonne s'arrête avant la boussole
        let v = ui.wrap(t, cx - 74.0);
        ui.rect(
            6.0,
            y + 1.0,
            1.0,
            v.len() as f32 * 10.0 - 2.0,
            [BRASS[0], BRASS[1], BRASS[2], 0.8 * a],
        );
        for s in &v {
            ui.text(11.0, y, s, [0.96, 0.94, 0.88, a]);
            y += 10.0;
        }
        y += 4.0;
    }
    if debug || debug_k > 0.0 {
        let k = f3_k;
        let p = g.pl.pos;
        let s = g.world.gen.surf(p.x.floor() as i32, p.z.floor() as i32);
        let td = env::tod(g.time) * 24.0;
        let ms = if fps > 0.1 { 1000.0 / fps } else { 0.0 };
        let tfps = texte_fps(fps);
        let lignes: Vec<String> = [
            format!("{tfps} · {ms:.1} ms · {}", r.adapter_name),
            format!(
                "x {:.1}  y {:.1}  z {:.1} · graine {}",
                p.x, p.y, p.z, g.meta.seed
            ),
            format!(
                "{} · jour {} {:02}:{:02}",
                s.biome.name(),
                env::day(g.time),
                td as i32,
                (td.fract() * 60.0) as i32
            ),
            format!(
                "sections {}/{} · tâches {:?} · rayon {:.1}",
                r.stats[0], r.stats[1], g.world.inflight, g.world.ready_radius
            ),
            format!(
                "instances {} · créatures {} · particules {} · fluide {}",
                r.stats[2],
                g.mobs.len(),
                g.parts.len(),
                g.world.inflight[3]
            ),
        ]
        .to_vec();
        let bw = lignes.iter().map(|t| ui.width(t)).fold(0.0_f32, f32::max) + 12.0;
        let bh = 6.0 + lignes.len() as f32 * 11.0 + 2.0;
        // la transition fait glisser le panneau depuis le bord gauche en fondu
        let ox = -(1.0 - k) * (bw + 2.0);
        ui.rect(ox, 0.0, bw, bh, [0.03, 0.05, 0.10, 0.62 * k]);
        ui.rect(ox, 0.0, bw, 1.0, [BRASS[0], BRASS[1], BRASS[2], 0.45 * k]);
        for (i, t) in lignes.iter().enumerate() {
            ui.text(
                ox + 5.0,
                6.0 + i as f32 * 11.0,
                t,
                [CREAM[0], CREAM[1], CREAM[2], k],
            );
        }
    }
}
/// Petit dessin en pixels : une chaîne par ligne.
fn pix(ui: &mut Ui, x: f32, y: f32, rows: &[&str], pal: &[(char, Col)], cut: f32) {
    for (j, r) in rows.iter().enumerate() {
        for (i, c) in r.chars().enumerate() {
            if let Some(p) = pal.iter().find(|p| p.0 == c) {
                let c = if i as f32 >= cut {
                    hex(0x2a3350, 0.9)
                } else {
                    p.1
                };
                ui.rect(x + i as f32, y + j as f32, 1.0, 1.0, c);
            }
        }
    }
}
/// Santé en flammes, faim en épis, souffle, encre.
fn vitals(ui: &mut Ui, g: &Game, cx: f32, y: f32) {
    const FLAME: [&str; 8] = [
        "...o...", "..oo...", "..omo..", ".omho..", ".omhmo.", "ommhmo.", "omhhmo.", ".ooooo.",
    ];
    const GRAIN: [&str; 8] = [
        "...o...", "..oho..", ".ohmmo.", ".omhmo.", "..ohmo.", ".ohmo..", "..oso..", "...s...",
    ];
    let fp = [
        ('o', hex(0xb8322c, 1.0)),
        ('m', hex(0xf0641c, 1.0)),
        ('h', hex(0xffd76a, 1.0)),
    ];
    let gp = [
        ('o', hex(0x9a6b22, 1.0)),
        ('m', hex(0xd9a441, 1.0)),
        ('h', hex(0xffe08c, 1.0)),
        ('s', hex(0x7a8f48, 1.0)),
    ];
    for i in 0..10 {
        let k = (g.hp - i as f32 * 2.0).clamp(0.0, 2.0) / 2.0;
        let bob = if g.hp <= 6.0 {
            ((g.clock * 9.0 + i as f32).sin()).round()
        } else {
            0.0
        };
        pix(
            ui,
            cx - 91.0 + i as f32 * 8.5,
            y + bob,
            &FLAME,
            &fp,
            if k >= 1.0 {
                9.0
            } else if k > 0.0 {
                3.0
            } else {
                0.0
            },
        );
        let k = (g.food - i as f32 * 2.0).clamp(0.0, 2.0) / 2.0;
        pix(
            ui,
            cx + 84.0 - i as f32 * 8.5,
            y,
            &GRAIN,
            &gp,
            if k >= 1.0 {
                9.0
            } else if k > 0.0 {
                3.0
            } else {
                0.0
            },
        );
    }
    if g.air < 11.9 {
        let k = (g.air / 12.0).clamp(0.0, 1.0);
        ui.rect(cx + 6.0, y - 7.0, 85.0, 4.0, hex(0x10162a, 0.8));
        ui.rect(
            cx + 7.0 + 83.0 * (1.0 - k),
            y - 6.0,
            83.0 * k,
            2.0,
            hex(0x9bd3e8, 1.0),
        );
    }
    if g.ink_t > 0.05 {
        let k = (g.ink_t / 4.0).min(1.0);
        ui.rect(cx - 91.0, y - 7.0, 85.0, 4.0, hex(0x10162a, 0.8));
        ui.rect(cx - 90.0, y - 6.0, 83.0 * k, 2.0, hex(0xa58bff, 1.0));
        let v = 0.55 * k;
        ui.grad(
            0.0,
            0.0,
            ui.w,
            ui.h * 0.45,
            [0.05, 0.02, 0.12, v],
            [0.05, 0.02, 0.12, 0.0],
        );
        ui.grad(
            0.0,
            ui.h * 0.55,
            ui.w,
            ui.h * 0.45,
            [0.05, 0.02, 0.12, 0.0],
            [0.05, 0.02, 0.12, v],
        );
    }
}
/// Petite tour de phare (7 px de large, 8 de haut), centrée sur `x`.
/// Allumée : lanterne et halo dorés ; éteinte : verre sombre et corps bleu pâle.
fn icone_tour(ui: &mut Ui, x: f32, top: f32, col: crate::ui::Col, lit: bool, a: f32) {
    // lanterne, galerie, bandes crème, corps et socle
    const GRILLE: [&str; 8] = [
        "..gWg..", ".gWWWg.", "rrrrrrr", "..cCc..", "..bBb..", "..cCc..", ".bbBbb.", ".bbbbb.",
    ];
    let x0 = x - 3.0;
    if lit {
        // halo discret autour de la lanterne
        ui.rect(x0 - 2.0, top - 2.0, 11.0, 5.0, hex(0xffd76a, 0.10 * a));
        ui.rect(x0, top - 1.0, 7.0, 3.0, hex(0xffe9a8, 0.22 * a));
        ui.rect(x0 - 4.0, top + 1.0, 1.0, 1.0, hex(0xffe9a8, 0.85 * a));
        ui.rect(x0 + 10.0, top + 1.0, 1.0, 1.0, hex(0xffe9a8, 0.85 * a));
    }
    let eclair = |k: f32| {
        [
            col[0] + (1.0 - col[0]) * k,
            col[1] + (1.0 - col[1]) * k,
            col[2] + (1.0 - col[2]) * k,
            a,
        ]
    };
    let teinte = |c: char| -> Option<crate::ui::Col> {
        Some(match c {
            'b' => [col[0], col[1], col[2], a],
            'B' => eclair(0.45),
            'c' => hex(0xf6efe2, 0.92 * a),
            'C' => hex(0xcfc7b8, 0.92 * a),
            'r' => {
                if lit {
                    hex(0xe0b566, a)
                } else {
                    eclair(0.18)
                }
            }
            'g' => hex(if lit { 0xd9b25f } else { 0x8d97ad }, 0.95 * a),
            'W' => {
                if lit {
                    hex(0xfffbe8, a)
                } else {
                    hex(0x0e1830, 0.95 * a)
                }
            }
            _ => return None,
        })
    };
    // ombre d'un pixel en bas à droite, puis le dessin
    for (j, ligne) in GRILLE.iter().enumerate() {
        for (i, c) in ligne.chars().enumerate() {
            if c != '.' {
                ui.rect(
                    x0 + i as f32 + 1.0,
                    top + j as f32 + 1.0,
                    1.0,
                    1.0,
                    hex(0x03050a, 0.55 * a),
                );
            }
        }
    }
    for (j, ligne) in GRILLE.iter().enumerate() {
        for (i, c) in ligne.chars().enumerate() {
            if let Some(col) = teinte(c) {
                ui.rect(x0 + i as f32, top + j as f32, 1.0, 1.0, col);
            }
        }
    }
}

/// Petite maison du point de départ : toit turquoise, mur crème, fenêtre allumée (9 px de large, 9 de haut).
fn icone_maison(ui: &mut Ui, x: f32, top: f32, a: f32) {
    const GRILLE: [&str; 9] = [
        "....t....",
        "...tTt...",
        "..tTTTt..",
        ".tTTTTTt.",
        "tTTTTTTTt",
        ".ccccccc.",
        ".cwcKccc.",
        ".cWcKccc.",
        ".cccKccc.",
    ];
    let x0 = x - 4.0;
    let teinte = |c: char| -> Option<crate::ui::Col> {
        Some(match c {
            't' => hex(0x2f9d8f, a),
            'T' => hex(0x63d2c0, a),
            'c' => hex(0xf6efe2, 0.94 * a),
            'w' => hex(0xffe08a, a),
            'W' => hex(0xe0b566, a),
            'K' => hex(0x1b2440, 0.96 * a),
            _ => return None,
        })
    };
    for (j, ligne) in GRILLE.iter().enumerate() {
        for (i, c) in ligne.chars().enumerate() {
            if c != '.' {
                ui.rect(
                    x0 + i as f32 + 1.0,
                    top + j as f32 + 1.0,
                    1.0,
                    1.0,
                    hex(0x03050a, 0.55 * a),
                );
            }
        }
    }
    for (j, ligne) in GRILLE.iter().enumerate() {
        for (i, c) in ligne.chars().enumerate() {
            if let Some(col) = teinte(c) {
                ui.rect(x0 + i as f32, top + j as f32, 1.0, 1.0, col);
            }
        }
    }
}

/// Compteur de FPS du panneau F3 : « < 1 FPS » sous 1 FPS, « 0 FPS » quand rien n'est mesuré.
fn texte_fps(fps: f32) -> String {
    if fps > 0.1 && fps < 1.0 {
        "< 1 FPS".to_string()
    } else {
        format!("{fps:.0} FPS")
    }
}
/// Ruban d'orientation : cap, points cardinaux, phares proches, point de retour.
fn compass(ui: &mut Ui, g: &Game, decalage: f32) {
    let cx = (ui.w / 2.0).round();
    let half = 62.0_f32.min(ui.w * 0.235);
    let (x0, x1) = (cx - half, cx + half);
    let (y, h) = (5.0 + decalage, 19.0);
    let span = 1.1_f32;
    // bande de verre fumé, pointes effilées aux deux bouts
    let ink = hex(0x060b17, 0.86);
    let ink0 = hex(0x060b17, 0.0);
    let bout = 18.0_f32.min(half * 0.4);
    ui.poly4(
        [
            (x0, y + 4.0),
            (x0 + bout, y),
            (x0 + bout, y + h),
            (x0, y + h - 4.0),
        ],
        [ink0, ink, ink, ink0],
    );
    ui.rect(x0 + bout, y, 2.0 * half - 2.0 * bout, h, ink);
    ui.poly4(
        [
            (x1 - bout, y),
            (x1, y + 4.0),
            (x1, y + h - 4.0),
            (x1 - bout, y + h),
        ],
        [ink, ink0, ink0, ink],
    );
    // reflet en haut, ombre en bas
    ui.grad(
        x0 + bout,
        y + 1.0,
        2.0 * half - 2.0 * bout,
        7.0,
        hex(0xcfe0ff, 0.085),
        hex(0xcfe0ff, 0.0),
    );
    ui.grad(
        x0 + bout,
        y + h - 6.0,
        2.0 * half - 2.0 * bout,
        6.0,
        hex(0x01030a, 0.0),
        hex(0x01030a, 0.34),
    );
    // liserés de laiton, fondus vers les pointes
    for (ly, al) in [(y, 0.62), (y + h - 1.0, 0.40)] {
        let or = hex(0xe0b566, al);
        let or0 = hex(0xe0b566, 0.0);
        ui.grad_h(x0 + 4.0, ly, 28.0, 1.0, or0, or);
        ui.rect(x0 + 32.0, ly, 2.0 * half - 64.0, 1.0, or);
        ui.grad_h(x1 - 32.0, ly, 28.0, 1.0, or, or0);
    }
    // aiguille fixe du centre : pointe de laiton, fil de visée
    let sombre = hex(0x02040a, 0.6);
    ui.poly4(
        [
            (cx - 3.0, y - 4.0),
            (cx + 5.0, y - 4.0),
            (cx + 1.0, y + 2.0),
            (cx + 1.0, y + 2.0),
        ],
        [sombre; 4],
    );
    ui.poly4(
        [
            (cx - 4.0, y - 5.0),
            (cx + 4.0, y - 5.0),
            (cx, y + 1.0),
            (cx, y + 1.0),
        ],
        [BRASS; 4],
    );
    ui.rect(cx - 2.0, y - 4.0, 2.0, 1.0, hex(0xfff3d0, 0.85));
    ui.grad(
        cx,
        y + 1.0,
        1.0,
        h - 2.0,
        hex(0xffe2a0, 0.42),
        hex(0xffe2a0, 0.06),
    );
    let px = |a: f32| -> Option<(f32, f32)> {
        let d = (a - g.pl.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI;
        (d.abs() < span).then(|| {
            let k = d.abs() / span;
            (cx - d / span * half, (1.0 - k * k).max(0.0))
        })
    };
    // graduations tous les 5°, plus hautes tous les 15°, losange aux points intercardinaux
    let pas = std::f32::consts::TAU / 72.0;
    for k in 0..72 {
        let Some((x, a)) = px(k as f32 * pas) else {
            continue;
        };
        let x = x.round();
        if k % 18 == 0 {
            continue;
        }
        let (haut, col) = if k % 9 == 0 {
            (y + 11.0, hex(0xe0b566, 0.82 * a))
        } else if k % 3 == 0 {
            (y + 13.0, hex(0xf6efe2, 0.52 * a))
        } else {
            (y + 15.0, hex(0xf6efe2, 0.26 * a))
        };
        ui.rect(x, haut, 1.0, (y + h - 1.0) - haut, col);
        if k % 9 == 0 {
            ui.rect(x, haut - 4.0, 1.0, 1.0, col);
            ui.rect(x - 1.0, haut - 3.0, 3.0, 1.0, col);
            ui.rect(x, haut - 2.0, 1.0, 1.0, col);
        }
    }
    // points cardinaux : le nord est doré
    for (i, n) in ["N", "O", "S", "E"].iter().enumerate() {
        if let Some((x, a)) = px(i as f32 * std::f32::consts::FRAC_PI_2) {
            let col = if i == 0 {
                hex(0xffd76a, a)
            } else {
                hex(0xf6efe2, 0.95 * a)
            };
            ui.center(x, y + 3.0, n, col);
        }
    }
    let to = |p: [f64; 3]| (-(p[0] - g.pl.pos.x) as f32).atan2(-(p[2] - g.pl.pos.z) as f32);
    let dist = |p: [f64; 3]| (p[0] - g.pl.pos.x).hypot(p[2] - g.pl.pos.z);
    let (top_maison, top_tour) = (y + 9.0, y + 10.0);
    // point de retour
    let s = g.meta.spawn;
    if dist(s) > 12.0 {
        if let Some((x, a)) = px(to(s)) {
            if a > 0.2 {
                icone_maison(ui, x.round(), top_maison, a);
            }
        }
    }
    // phares : dorés une fois allumés, bleu pâle tant qu'ils sont éteints
    let mut eteints = 0;
    for (p, lit) in &g.near_ph {
        let q = [p[0] as f64 + 0.5, 0.0, p[2] as f64 + 0.5];
        // les trois phares éteints les plus proches suffisent à guider
        if !lit {
            eteints += 1;
            if eteints > 3 {
                continue;
            }
        }
        let d = dist(q);
        if d < 7.0 {
            continue;
        }
        if let Some((x, a)) = px(to(q)) {
            if a > 0.2 {
                let col = if *lit {
                    hex(0xffd76a, a)
                } else {
                    hex(0xb4c5e6, a)
                };
                icone_tour(ui, x.round(), top_tour, col, *lit, a);
            }
        }
    }
    // prochaine tour éteinte : flèche au bord si elle est hors du ruban, nom et distance dessous
    let Some((p, cible, d)) = g.near_ph.iter().find_map(|(p, lit)| {
        let q = [p[0] as f64 + 0.5, 0.0, p[2] as f64 + 0.5];
        let d = dist(q);
        (!lit && d >= 7.0).then(|| (*p, to(q), d))
    }) else {
        return;
    };
    let ecart = (cible - g.pl.yaw + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
        - std::f32::consts::PI;
    let col = hex(0xc6d3ec, 0.96);
    // près du bord ou au-delà, la tour éteinte devient une flèche bien visible
    let fleche = ecart.abs() >= span * 0.80;
    if fleche {
        let gauche = ecart > 0.0;
        let ax = if gauche { x0 + 10.0 } else { x1 - 10.0 };
        let dir = if gauche { -1.0 } else { 1.0 };
        let (base, pointe) = (ax - dir * 3.0, ax + dir * 4.0);
        let ay = y + 9.0;
        let ombre = hex(0x03050a, 0.55);
        let tri = |dx: f32, dy: f32| -> [(f32, f32); 4] {
            [
                (base + dx, ay - 4.0 + dy),
                (pointe + dx, ay + dy),
                (base + dx, ay + 4.0 + dy),
                (base + dx, ay + 4.0 + dy),
            ]
        };
        ui.poly4(tri(1.0, 1.0), [ombre; 4]);
        ui.poly4(tri(0.0, 0.0), [col; 4]);
    }
    if g.levi.is_none() {
        let nom = format!("Phare de {}", crate::ruins::nom(p));
        let loin = format!(" · {:.0} m", d);
        // étiquette : petite tour, nom du phare, distance en laiton
        let lw = 22.0 + ui.width(&nom) + ui.width(&loin);
        let centre_bande = (half - lw / 2.0 - 4.0).max(0.0);
        let lx = if fleche {
            if ecart > 0.0 {
                cx - centre_bande
            } else {
                cx + centre_bande
            }
        } else if let Some((x, _)) = px(cible) {
            x.round().clamp(cx - centre_bande, cx + centre_bande)
        } else {
            cx
        };
        let lo = lw / 2.0 + 4.0;
        let lx = lx.clamp(lo, (ui.w - lo).max(lo));
        let ly = y + h + 5.0;
        let bx = (lx - lw / 2.0).floor();
        ui.rect(bx, ly - 4.0, lw, 14.0, hex(0x05080f, 0.78));
        ui.rect(bx, ly - 4.0, lw, 1.0, hex(0xe0b566, 0.28));
        icone_tour(ui, bx + 8.0, ly - 2.0, hex(0xb4c5e6, 1.0), false, 1.0);
        let tx = bx + 16.0;
        ui.text(tx, ly, &nom, col);
        ui.text(tx + ui.width(&nom), ly, &loin, hex(0xe0b566, 0.95));
    }
}
fn death(ui: &mut Ui, g: &Game) -> bool {
    let (w, h) = (ui.w, ui.h);
    let cx = (w / 2.0).round();
    ui.grad(0.0, 0.0, w, h, hex(0x1c0812, 0.75), hex(0x05070d, 0.9));
    ui.text_k(
        (cx - ui.width("Votre lumière s'éteint") * 1.0).round(),
        h * 0.3,
        "Votre lumière s'éteint",
        CREAM,
        2.0,
        true,
    );
    ui.center(cx, h * 0.3 + 28.0, &g.death, DIM);
    let fin = g.meta.mort_definitive;
    ui.center(
        cx,
        h * 0.3 + 41.0,
        if fin {
            "La mort est définitive dans ce monde."
        } else {
            "Vos affaires vous attendent là où vous êtes tombé."
        },
        DIM,
    );
    ui.button(
        cx - 60.0,
        h * 0.6,
        120.0,
        20.0,
        if fin { "Retour au menu" } else { "Rallumer" },
        true,
    )
}
pub fn hotbar(ui: &mut Ui, g: &Game, cx: f32, y: f32) {
    let x0 = cx - 9.0 * 20.0 / 2.0;
    ui.rect(x0 - 2.0, y - 2.0, 184.0, 24.0, INK);
    for i in 0..9 {
        let x = x0 + i as f32 * 20.0;
        let on = i == g.sel;
        ui.rect(
            x + 1.0,
            y + 1.0,
            18.0,
            18.0,
            if on {
                hex(0x33415f, 0.95)
            } else {
                hex(0x1f2840, 0.8)
            },
        );
        slot(ui, &g.inv[i], x + 2.0, y + 2.0);
        if on {
            ui.frame(x, y, 20.0, 20.0, BRASS);
        }
    }
}
pub fn slot(ui: &mut Ui, s: &items::Stack, x: f32, y: f32) {
    if s.empty() {
        return;
    }
    ui.icon(s.id as u32, x, y, 16.0, [1.0; 4]);
    if s.n > 1 {
        ui.right(x + 17.0, y + 10.0, &s.n.to_string(), CREAM);
    }
    let m = items::durability(s.id);
    if m > 0 && s.d > 0 {
        let k = 1.0 - s.d as f32 / m as f32;
        ui.rect(x + 1.0, y + 15.0, 14.0, 1.0, hex(0x05070d, 1.0));
        ui.rect(
            x + 1.0,
            y + 15.0,
            (14.0 * k).max(1.0),
            1.0,
            [1.0 - k * 0.6, 0.3 + 0.6 * k, 0.3, 1.0],
        );
    }
}

/// Modèles en main et icônes de tous les objets.
fn build_items(r: &mut Renderer, a: &mut Atlas) {
    let list = items::all();
    // icônes tracées en parallèle
    let jobs: Vec<(u16, Vec<crate::render::EV>, Mat3, f32, Vec3)> = list
        .iter()
        .map(|&i| {
            if let Some(px) = items::pixel(i) {
                (
                    i,
                    models::extrude(&px, 16, false),
                    Mat3::IDENTITY,
                    0.96,
                    Vec3::ZERO,
                )
            } else {
                let s = state(i as u8, if i as u8 == BUISSON { 1 } else { 0 });
                let k = def(s).kind;
                if matches!(k, Kind::Cross | Kind::Torch | Kind::Ladder) {
                    let t = if i as u8 == BUISSON {
                        tx::BUISSON_B
                    } else {
                        def(s).tex[0]
                    };
                    let tint = def(s).tint;
                    let px = move |x: i32, y: i32| {
                        let c = crate::textures::texel(t, x, y);
                        let m = if tint { [0.62, 0.78, 0.40] } else { [1.0; 3] };
                        (c[3] > 0.5).then(|| {
                            [
                                (c[0] * m[0] * 255.0) as u8,
                                (c[1] * m[1] * 255.0) as u8,
                                (c[2] * m[2] * 255.0) as u8,
                            ]
                        })
                    };
                    (
                        i,
                        models::extrude(&px, 32, false),
                        Mat3::IDENTITY,
                        0.96,
                        Vec3::ZERO,
                    )
                } else {
                    let off = if k == Kind::Lamp {
                        Vec3::new(0.0, 0.18, 0.0)
                    } else {
                        Vec3::ZERO
                    };
                    (
                        i,
                        models::block(s),
                        models::iso(),
                        if k == Kind::Lamp { 0.92 } else { 0.60 },
                        off,
                    )
                }
            }
        })
        .collect();
    let n = 8;
    let icons: Vec<Vec<(u16, Vec<u8>)>> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..n)
            .map(|k| {
                let jobs = &jobs;
                sc.spawn(move || {
                    jobs.iter()
                        .skip(k)
                        .step_by(n)
                        .map(|j| (j.0, models::icon(&j.1, ICON as usize, j.2, j.3, j.4)))
                        .collect()
                })
            })
            .collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let rigs = crate::sculpt::all();
    r.rigs = rigs
        .into_iter()
        .map(|k| k.into_iter().map(|p| r.add_model(p)).collect())
        .collect();
    let mut all: Vec<_> = icons.into_iter().flatten().collect();
    all.sort_by_key(|i| i.0);
    for (i, px) in all {
        a.add_icon(i as u32, &px);
    }
    for (i, v, ..) in jobs {
        let m = r.add_model(v);
        r.item_models.insert(i as u32, m);
        if i < 256 && def(i).sculpt {
            for sh in 1..8u32 {
                let m = r.add_model(models::block(state(i as u8, sh as u8)));
                r.item_models.insert(i as u32 | sh << 16, m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reglages_assainis() {
        let mut s = Settings {
            fov: f32::NAN,
            sens: 99.0,
            radius: 1000,
            scale: -2.0,
            volume: 5.0,
            music: f32::INFINITY,
            menu: 200,
            touches: vec![
                crate::touches::Lien(K::KeyE, K::KeyI, "I".into()),
                crate::touches::Lien(K::KeyE, K::KeyO, "O".into()),
                crate::touches::Lien(K::Escape, K::KeyX, "X".into()),
                crate::touches::Lien(K::KeyW, K::KeyZ, "Z".into()),
                crate::touches::Lien(K::KeyS, K::KeyZ, "Z".into()),
                crate::touches::Lien(K::KeyG, K::KeyH, "H\u{7}".into()),
            ],
            ..Default::default()
        };
        s.assainir();
        assert_eq!(s.fov, 75.0);
        assert_eq!(s.sens, 2.5);
        assert_eq!(s.radius, 18);
        assert_eq!(s.scale, 0.5);
        assert_eq!(s.volume, 1.0);
        assert_eq!(s.music, 0.6);
        assert_eq!(s.menu, 2);
        assert_eq!(
            s.touches,
            vec![
                crate::touches::Lien(K::KeyE, K::KeyI, "I".into()),
                crate::touches::Lien(K::KeyW, K::KeyZ, "Z".into()),
                crate::touches::Lien(K::KeyG, K::KeyH, "H".into()),
            ]
        );
    }

    #[test]
    fn reglages_json_abime_est_borne() {
        let d = std::env::temp_dir().join(format!("fanal-reglages-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("FANAL_MONDES", &d);
        let chemin = d.join("reglages.json");
        std::fs::write(
            &chemin,
            br#"{"fov":9999,"sens":-50,"radius":-3,"scale":0.0,"volume":42,"music":-1,"menu":255}"#,
        )
        .unwrap();
        let s = Settings::load();
        assert!((50.0..=110.0).contains(&s.fov));
        assert!((0.2..=2.5).contains(&s.sens));
        assert!((5..=18).contains(&s.radius));
        assert!((0.5..=1.0).contains(&s.scale));
        assert!((0.0..=1.0).contains(&s.volume));
        assert!((0.0..=1.0).contains(&s.music));
        assert!(s.menu <= 2);
        // un fichier démesuré est ignoré
        std::fs::write(&chemin, vec![b'{'; 300 * 1024]).unwrap();
        let s = Settings::load();
        assert_eq!(s.fov, 75.0);
        std::env::remove_var("FANAL_MONDES");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn reglages_graphismes_bornes_et_fps() {
        let mut s = Settings {
            sim_dist: 99,
            radius: 6,
            luminosite: 9.0,
            fps_max: 5,
            particules: 9,
            entites: 10,
            ..Default::default()
        };
        s.assainir();
        assert!(s.sim_dist >= 2 && s.sim_dist <= s.radius);
        assert!((0.5..=1.5).contains(&s.luminosite));
        assert_eq!(s.fps_max, 30);
        assert_eq!(s.particules, 2);
        assert_eq!(s.entites, 50);
        // curseur des FPS : 30 au début, pas de 10, et illimité tout à droite
        assert_eq!(fps_depuis_slider(0.0), 30);
        assert_eq!(fps_depuis_slider(1.0), 0);
        assert_eq!(slider_depuis_fps(0), 1.0);
        for f in [30u16, 60, 120, 240] {
            assert_eq!(fps_depuis_slider(slider_depuis_fps(f)), f);
        }
        // la simulation ne dépasse jamais l'affichage
        let mut t = Settings {
            radius: 5,
            sim_dist: 12,
            ..Default::default()
        };
        t.assainir();
        assert_eq!(t.sim_dist, 5);
        // valeurs par défaut : illimité, transparences oui, toutes les particules
        let d = Settings::default();
        assert_eq!(d.fps_max, 0);
        assert!(d.transparence);
        assert_eq!(d.particules, 2);
        assert_eq!(d.entites, 100);
        assert!(!d.inactif);
        assert_eq!(d.luminosite, 1.0);
    }

    #[test]
    fn compteur_fps_lisible_sous_un() {
        assert_eq!(texte_fps(0.36), "< 1 FPS");
        assert_eq!(texte_fps(0.99), "< 1 FPS");
        assert_eq!(texte_fps(0.0), "0 FPS");
        assert_eq!(texte_fps(1.0), "1 FPS");
        assert_eq!(texte_fps(60.0), "60 FPS");
    }
}
