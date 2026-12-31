//! Une partie en cours : règles, interactions, construction de l'image.
use crate::blocks::{self, *};
use crate::entree_simulation::{CommandeJeu, EntreeSimulation, LibellesCommandes};
use crate::env;
use crate::evenements_simulation::EvenementSimulation;
use crate::gen::{seed_from, CS, H};
use crate::geometrie_types::{EInst, EV};
use crate::items::{self, Stack};
use crate::joueur::Joueur;
use crate::models;
use crate::noise::Rng;
use crate::player::*;
use crate::reseau::{
    BlocReseau, ConteneurReseau, DardReseau, DropReseau, EntreeJoueur, EtatJoueur, EtatLocalInvite,
    EtatReseau, NefReseau, RoleJeu,
};
use crate::save::{root, Store};
use crate::stats::StatsSim;
use crate::survie::*;
use crate::world::{li, Stage, World};
use glam::{DVec3, IVec3, Mat4, Vec3, Vec4};
use rustc_hash::{FxHashMap, FxHashSet};
use std::path::PathBuf;
use std::time::Instant;

// État neutre partagé (lot P3.1-E2) ; les chemins `game::…` restent valables.
pub use crate::etat_partie::{Beast, Meta, OptionsMonde};

/// Vitesse du temps quand l'option « Journées plus courtes » est active : × 1,4.
pub const JOUR_COURT: f64 = 1.4;
/// Multiplicateur de l'avance du temps : des journées plus courtes avancent plus vite.
pub fn avance_temps(jour_court: bool) -> f64 {
    if jour_court {
        JOUR_COURT
    } else {
        1.0
    }
}
pub struct Particle {
    pos: DVec3,
    vel: Vec3,
    life: f32,
    max: f32,
    size: f32,
    tex: u32,
    uv: [f32; 2],
    col: [f32; 3],
    grav: f32,
}
pub struct Game {
    pub meta: Meta,
    pub dir: Option<PathBuf>,
    pub world: World,
    /// joueurs de la partie ; le premier est l'hôte
    pub joueurs: Vec<Joueur>,
    /// joueur contrôlé sur cette machine
    pub local: usize,
    /// rôle réseau de cette machine (solo, hôte ou invité)
    pub role: RoleJeu,
    /// joueurs déconnectés, même index que `joueurs`
    pub absents: Vec<bool>,
    /// dernières entrées reçues des joueurs distants (hôte)
    pub entrees_distantes: Vec<Option<EntreeJoueur>>,
    /// dernier numéro d'état local appliqué pour chaque invité (hôte)
    pub seqs_invites: Vec<u32>,
    /// dernier numéro d'état local envoyé par cet invité (invité)
    pub seq_invite_local: u32,
    /// noms des joueurs pour les messages (« X a été tué par Y »)
    pub noms: Vec<String>,
    /// identité persistante de chaque joueur réseau (vide pour le joueur 0)
    pub identites_joueurs: Vec<String>,
    /// accumulateur du pas fixe de l'hôte
    acc_hote: f32,
    /// blocs reçus de l'hôte en attente du chargement de leur colonne (invité)
    blocs_attente: Vec<BlocReseau>,
    /// compteur d'instantanés envoyés par l'hôte
    pub tick_reseau: u32,
    /// dernier tick d'instantané appliqué par `recevoir_etat` (invité, lot F5)
    dernier_tick_etat: Option<u32>,
    pub time: f64,
    pub clock: f32,
    pub rng: Rng,
    acc: f32,
    pub alpha: f32,
    pub parts: Vec<Particle>,
    /// œil du mode photo : position, cap, site
    pub oeil: Option<(DVec3, f32, f32)>,
    pub barques: Vec<crate::barque::Barque>,
    pub ham_t: f32,
    /// dernier hameau observé et ses lampadaires allumés
    pub ham_n: ([i32; 3], u8),
    pub mot: u32,
    pub lamps: FxHashMap<(i32, i32, usize), Vec<[i32; 3]>>,
    pub near_lamps: Vec<Vec4>,
    lamp_t: f32,
    pub expo: f32,
    /// ouverture sur le ciel, adoucie : règle la brume des grottes
    pub open_s: f32,
    pub autosave: f32,
    pub toast: Vec<(String, f32)>,
    /// libellés des touches des commandes de jeu, injectés par le client (défauts C, V, L)
    pub libelles: LibellesCommandes,
    /// la vue suit le pas et les chocs
    pub balance: bool,
    /// qualité des particules : 0 minimal, 1 réduits, 2 toutes
    pub particules: u8,
    /// distance des entités en pourcentage (50 à 100)
    pub entites_pct: u8,
    pub ready: bool,
    pub freeze_time: bool,
    /// Événements neutres en attente pour le client (sons, P3.1-E3).
    pub evenements: Vec<EvenementSimulation>,
    pub flow: FxHashSet<IVec3>,
    pub drops: Vec<Drop>,
    pub picked: Vec<(Stack, f32)>,
    pub chests: FxHashMap<(i32, i32, i32), Vec<Stack>>,
    pub furnaces: FxHashMap<(i32, i32, i32), Furnace>,
    pub decay: Vec<IVec3>,
    pub dusk_day: u32,
    tick_t: f32,
    flow_t: f32,
    pub mobs: Vec<crate::mobs::Mob>,
    pub shots: Vec<crate::mobs::Shot>,
    pub mob_acc: f32,
    pub spawn_t: f32,
    pub no_spawn: bool,
    pub seeded: bool,
    pub quake: f32,
    /// Phares des environs : base, allumé.
    pub near_ph: Vec<([i32; 3], bool)>,
    ph_t: f32,
    pub nefs: Vec<crate::nef::Nef>,
    pub outside: bool,
    pub levi: Option<crate::leviathan::Levi>,
    pub levi_day: u32,
    pub levi_wait: f32,
    pub omen: u32,
    /// la nuit s'achève en accéléré
    pub aube: bool,
    pub darts: Vec<crate::mobs::Shot>,
    pub shoot_t: f32,
    /// étape tout juste franchie, et durée d'affichage restante
    pub fait: Option<(usize, f32)>,
    /// lecture du composeur de carillons
    pub melodie_jouant: bool,
    pub melo_t: f32,
    pub melo_i: usize,
    pub sky: crate::meteo::Meteo,
    /// statistiques de simulation (lot P2), sans effet sur le jeu
    pub stats: StatsSim,
    /// résultat de la dernière sauvegarde (`Game::save`), lu par `fanal-server`
    pub derniere_sauvegarde_ok: bool,
}

pub fn slug(n: &str) -> String {
    let s: String = n
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    if s.is_empty() {
        "monde".into()
    } else {
        s
    }
}
/// Trace une erreur de sauvegarde ou de chargement : console et journal dans `dossier`.
fn journaliser_dans(dossier: &std::path::Path, msg: &str) {
    eprintln!("{msg}");
    let _ = std::fs::create_dir_all(dossier);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dossier.join("plantage.log"))
    {
        use std::io::Write;
        let _ = writeln!(f, "{msg}");
    }
}
/// Trace une erreur de sauvegarde ou de chargement : console et journal à côté des mondes.
pub fn journaliser(msg: &str) {
    journaliser_dans(&root(), msg);
}
fn lire_meta(p: &std::path::Path) -> Option<Meta> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}
pub fn list_worlds() -> Vec<(PathBuf, Meta)> {
    list_worlds_dans(&root())
}
/// Liste les mondes d'un dossier. Un `monde.json` abîmé est restauré depuis `monde.json.bak` ;
/// sans copie de secours, le monde est ignoré et signalé dans le journal du dossier.
fn list_worlds_dans(dossier: &std::path::Path) -> Vec<(PathBuf, Meta)> {
    let mut v: Vec<(PathBuf, Meta, std::time::SystemTime)> = vec![];
    for e in std::fs::read_dir(dossier).into_iter().flatten().flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let (f, bak) = (p.join("monde.json"), p.join("monde.json.bak"));
        let (m, t) = if let Some(m) = lire_meta(&f) {
            (m, f.metadata().and_then(|m| m.modified()).ok())
        } else if let Some(m) = lire_meta(&bak) {
            // monde.json illisible : on se rabat sur la copie de secours et on la remet en place
            let t = bak.metadata().and_then(|m| m.modified()).ok();
            let restaure = std::fs::read(&bak)
                .map_err(|e| e.to_string())
                .and_then(|d| crate::save::ecrire_atomique(&f, &d).map_err(|e| e.to_string()));
            match restaure {
                Ok(()) => journaliser_dans(
                    dossier,
                    &format!("monde « {} » récupéré depuis monde.json.bak", m.name),
                ),
                Err(e) => journaliser_dans(
                    dossier,
                    &format!(
                        "monde « {} » : monde.json illisible, copie de secours utilisée sans restauration ({e})",
                        m.name
                    ),
                ),
            }
            (m, t)
        } else {
            if f.exists() || bak.exists() {
                journaliser_dans(
                    dossier,
                    &format!("monde illisible ignoré : {}", p.display()),
                );
            }
            continue;
        };
        if let Some(t) = t {
            v.push((p, m, t));
        }
    }
    v.sort_by_key(|w| std::cmp::Reverse(w.2));
    v.into_iter().map(|(p, m, _)| (p, m)).collect()
}

impl Game {
    pub fn create(name: &str, seed: &str, creative: bool, radius: i32) -> Game {
        Game::create_opts(name, seed, creative, radius, OptionsMonde::default())
    }
    pub fn create_opts(
        name: &str,
        seed: &str,
        creative: bool,
        radius: i32,
        o: OptionsMonde,
    ) -> Game {
        let seed = match seed.trim() {
            "" => {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(7, |d| d.as_nanos() as u32)
                    & 0x7FFF_FFFF
            }
            s => s
                .parse::<u32>()
                .map_or_else(|_| seed_from(s), |v| v & 0x7FFF_FFFF),
        };
        let mut dir = root().join(slug(name));
        let mut n = 2;
        while dir.exists() {
            dir = root().join(format!("{}_{n}", slug(name)));
            n += 1;
        }
        if let Err(e) = std::fs::create_dir_all(&dir) {
            journaliser(&format!(
                "création du dossier de monde impossible ({}) : {e}",
                dir.display()
            ));
        }
        let meta = Meta {
            name: name.into(),
            seed,
            creative,
            paisible: o.paisible,
            difficile: o.difficile,
            encre: o.encre.min(2),
            jour_court: o.jour_court,
            mort_definitive: o.mort_definitive,
            sans_ruines: o.sans_ruines,
            ..Default::default()
        };
        let mut g = Game::open(Some(dir), meta, radius);
        g.save();
        g
    }
    pub fn open(dir: Option<PathBuf>, mut meta: Meta, radius: i32) -> Game {
        if meta.paisible {
            meta.mobs.retain(|s| !crate::mobs::hostile(s.k));
            meta.levi = [0.0; 5];
        }
        let world = World::new_mode(meta.seed, Store::new(dir.clone()), radius, meta.sans_ruines);
        if meta.fresh {
            let (x, z) = world.gen.spawn();
            let h = world.gen.surf(x, z).h;
            meta.pos = [x as f64 + 0.5, h.round() as f64 + 1.02, z as f64 + 0.5];
            meta.spawn = meta.pos;
            meta.fresh = false;
        }
        meta.inv.resize(36, Stack::default());
        if meta.creative && meta.inv.iter().all(|s| s.empty()) {
            for (i, b) in [
                PL_AUBIER,
                BRIQUE_ROCHE,
                CHAUME,
                TUILE_CUIVRE,
                VERRE,
                LANTERNE,
                TORCHE,
                HERBE,
                FEUILLES_CUIVRE,
            ]
            .into_iter()
            .enumerate()
            {
                meta.inv[i] = Stack::new(b as u16, 64);
            }
        }
        let joueur = Joueur::depuis_meta(&meta);
        Game {
            time: meta.time,
            rng: Rng::new(meta.seed as u64 ^ 0x5EED),
            dir,
            world,
            joueurs: vec![joueur],
            local: 0,
            role: RoleJeu::Solo,
            absents: vec![false],
            entrees_distantes: vec![None],
            seqs_invites: vec![0],
            seq_invite_local: 0,
            noms: vec!["Joueur 1".into()],
            identites_joueurs: vec![String::new()],
            acc_hote: 0.0,
            blocs_attente: vec![],
            tick_reseau: 0,
            dernier_tick_etat: None,
            clock: 0.0,
            acc: 0.0,
            alpha: 0.0,
            parts: vec![],
            barques: meta
                .barques
                .iter()
                .map(|b| crate::barque::Barque::new(DVec3::from(b.0), b.1))
                .collect(),
            oeil: None,
            ham_t: 0.0,
            ham_n: ([0; 3], 9),
            mot: 0,
            lamps: Default::default(),
            near_lamps: vec![],
            lamp_t: 0.0,
            expo: 1.0,
            open_s: 1.0,
            autosave: 0.0,
            toast: vec![],
            libelles: LibellesCommandes::default(),
            balance: true,
            particules: 2,
            entites_pct: 100,
            ready: false,
            freeze_time: false,
            evenements: vec![],
            flow: Default::default(),
            drops: meta.drops.clone(),
            picked: vec![],
            chests: meta.chests.iter().cloned().collect(),
            furnaces: meta.furnaces.iter().cloned().collect(),
            decay: vec![],
            dusk_day: meta.dusk_day,
            tick_t: 0.0,
            flow_t: 0.0,
            mobs: meta
                .mobs
                .iter()
                .map(|s| {
                    let mut m = crate::mobs::Mob::new(s.k, DVec3::from(s.p), s.seed);
                    m.var = s.var;
                    m.hp = s.hp;
                    m.tame = s.tame;
                    m
                })
                .collect(),
            shots: vec![],
            mob_acc: 0.0,
            spawn_t: 0.0,
            no_spawn: false,
            seeded: !meta.mobs.is_empty(),
            quake: 0.0,
            near_ph: vec![],
            ph_t: 0.0,
            nefs: meta.nefs.iter().map(crate::nef::Nef::load).collect(),
            outside: false,
            fait: None,
            melodie_jouant: false,
            melo_t: 0.0,
            melo_i: 0,
            levi: None,
            levi_day: 0,
            levi_wait: 0.0,
            omen: 0,
            aube: false,
            darts: vec![],
            shoot_t: 0.0,
            sky: Default::default(),
            meta,
            stats: StatsSim::new(),
            derniere_sauvegarde_ok: true,
        }
    }
    pub fn save(&mut self) {
        // un invité ne sauvegarde jamais le monde : seul l'hôte fait autorité
        if self.role == RoleJeu::Invite {
            return;
        }
        let debut = Instant::now();
        self.meta.time = self.time;
        // l'hôte (joueur 0) est enregistré dans le format solo actuel
        let Some(j) = self.joueurs.first() else {
            return;
        };
        self.meta.pos = j.pl.pos.into();
        self.meta.yaw = j.pl.yaw;
        self.meta.pitch = j.pl.pitch;
        self.meta.inv = j.inv.clone();
        self.meta.sel = j.sel;
        self.meta.hp = j.hp;
        self.meta.food = j.food;
        self.meta.equipped = j.equipped;
        self.meta.lit = j.lit;
        self.meta.drops = self.drops.clone();
        self.meta.chests = self.chests.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.meta.furnaces = self.furnaces.iter().map(|(k, v)| (*k, v.clone())).collect();
        self.meta.dusk_day = self.dusk_day;
        self.meta.deaths = j.deaths;
        self.meta.barques = self.barques.iter().map(|b| (b.p.into(), b.yaw)).collect();
        self.meta.nefs = self.nefs.iter().map(|n| n.store()).collect();
        self.meta.mobs = self
            .mobs
            .iter()
            .filter(|m| {
                (m.k <= crate::mobs::ECHASSIER || m.k == crate::gobe::GOBE && m.tame)
                    && m.dead == 0.0
            })
            .map(|m| Beast {
                k: m.k,
                var: m.var,
                p: m.p.into(),
                hp: m.hp,
                tame: m.tame,
                seed: m.seed,
            })
            .collect();
        if j.hp <= 0.0 {
            // mort au moment de quitter : on reprendra au point de retour
            self.meta.pos = self.meta.spawn;
        }
        self.meta.version = env!("CARGO_PKG_VERSION").into();
        let mut erreurs: Vec<String> = vec![];
        self.world.save_all();
        erreurs.extend(self.world.store.prendre_erreurs());
        if let Some(d) = &self.dir {
            let f = d.join("monde.json");
            // copie de secours du dernier état lisible, avant de le remplacer
            if let Ok(old) = std::fs::read(&f) {
                if serde_json::from_slice::<Meta>(&old).is_ok() {
                    if let Err(e) = crate::save::ecrire_atomique(&d.join("monde.json.bak"), &old) {
                        erreurs.push(format!("écriture de monde.json.bak impossible : {e}"));
                    }
                }
            }
            let ok = serde_json::to_vec_pretty(&self.meta)
                .map_err(|e| e.to_string())
                .and_then(|j| crate::save::ecrire_atomique(&f, &j).map_err(|e| e.to_string()));
            if let Err(e) = ok {
                erreurs.push(format!(
                    "écriture de monde.json impossible dans {} : {e}",
                    d.display()
                ));
            }
            // profils des joueurs réseau : dossier `joueurs/` créé seulement s'il y
            // a un invité actif (un monde solo garde exactement ses fichiers)
            erreurs.extend(self.sauvegarder_profils_reseau());
        }
        self.derniere_sauvegarde_ok = erreurs.is_empty();
        for e in &erreurs {
            journaliser(&format!("sauvegarde impossible : {e}"));
        }
        if !erreurs.is_empty() {
            self.say(format!("Sauvegarde impossible : {}", erreurs.join(" ; ")));
        }
        self.autosave = 0.0;
        self.stats.enregistrer_sauvegarde(debut);
    }
    pub fn held(&self) -> Stack {
        self.inv[self.sel]
    }
    pub fn glow(&self) -> Glow {
        let r = if !self.lit {
            0.0
        } else {
            match self.equipped[1].id {
                items::FANAL => 10.0,
                items::GRAND_FANAL => 16.0,
                _ => 0.0,
            }
        };
        // en barque, la lampe de proue remplace le fanal
        if let (true, Some(b)) = (r <= 0.0, self.bord.and_then(|i| self.barques.get(i))) {
            return Glow {
                pos: b.proue(),
                r: 11.0,
            };
        }
        // à défaut, le gobe-lueur apprivoisé qui se tient tout près
        if let (true, Some(g)) = (r <= 0.0, self.gobe_proche()) {
            return g;
        }
        Glow {
            pos: self.pl.pos + DVec3::Y * 1.1,
            r,
        }
    }
    pub fn say(&mut self, t: impl Into<String>) {
        self.say_duree(t, 3.5);
    }
    /// Message affiché plus longtemps (adresse du serveur, UPnP).
    pub fn say_duree(&mut self, t: impl Into<String>, secs: f32) {
        self.toast.push((t.into(), secs.clamp(1.0, 30.0)));
        if self.toast.len() > 5 {
            self.toast.remove(0);
        }
    }

    /// Avance la partie. `inp` = None quand un menu est ouvert.
    pub fn update(&mut self, inp: Option<&EntreeSimulation>, dt: f32, sens: f32) {
        let debut = Instant::now();
        self.update_interne(inp, dt, sens);
        if self.role == RoleJeu::Solo {
            let entites = self.mobs.iter().filter(|m| m.dead == 0.0).count();
            let joueurs = (0..self.joueurs.len()).filter(|i| self.actif(*i)).count();
            let chunks = self.world.cols.len();
            let journal = self.world.journal.len();
            // en solo, l'image est aussi le pas de simulation
            self.stats.enregistrer_pas(debut);
            self.stats
                .enregistrer_tick(debut, entites, joueurs, chunks, journal);
        } else {
            self.stats.enregistrer_pas(debut);
        }
    }

    fn update_interne(&mut self, inp: Option<&EntreeSimulation>, dt: f32, sens: f32) {
        self.clock += dt;
        // régions ou colonnes illisibles rencontrées pendant le chargement
        let errs = self.world.store.prendre_erreurs();
        for e in &errs {
            journaliser(&format!("sauvegarde : {e}"));
        }
        if !errs.is_empty() {
            self.say(format!("Problème de sauvegarde : {}", errs.join(" ; ")));
        }
        // lot F4 : colonnes chargées autour de chaque joueur actif (centre principal =
        // joueur local, pour `ready` et l'écran de chargement) ; le solo garde un centre
        let centres = self.centres_chargement();
        self.world.stream_autour(&centres);
        self.world.flush_edits();
        let here = self
            .world
            .loaded(self.pl.pos.x.floor() as i32, self.pl.pos.z.floor() as i32);
        if !self.ready {
            self.ready = here && self.world.ready_radius >= 2.5;
            if !self.ready {
                return;
            }
        }
        if !self.freeze_time {
            self.time += dt as f64 * avance_temps(self.meta.jour_court);
        }
        self.meta.played += dt as f64;
        self.autosave += dt;
        if self.autosave > 60.0 {
            self.save();
        }
        let empty = EntreeSimulation::default();
        let playing = inp.is_some() && self.hp > 0.0 && self.sleeping.is_none();
        let inp = if playing { inp.unwrap() } else { &empty };
        self.pl.yaw = (self.pl.yaw - inp.regard[0] * sens).rem_euclid(std::f32::consts::TAU);
        self.pl.pitch = (self.pl.pitch - inp.regard[1] * sens).clamp(-1.553, 1.553);
        if let Some(c) = inp.case_valide() {
            self.sel = c;
        }
        if inp.molette != 0.0 {
            self.sel = (self.sel as i32 - inp.molette.signum() as i32).rem_euclid(9) as usize;
        }
        if self.bord.is_some() && (inp.accroupi_presse || self.hp <= 0.0) {
            self.descendre();
        }
        self.helm_keys(inp);
        if inp.annuler {
            self.annuler();
        }
        let tube = self
            .aim
            .as_ref()
            .filter(|h| id(h.s) == CARILLON)
            .map(|h| h.pos);
        if let (Some(p), true) = (tube, inp.forme) {
            self.accorder(p, -1);
        } else if inp.forme
            && self.helm.is_none()
            && self.held().id < 256
            && blocks::def(self.held().id).sculpt
        {
            let d = if inp.accroupi { 7 } else { 1 };
            self.shape = (self.shape + d) % 8;
            self.shape_t = 1.6;
        }
        if inp.allumer {
            if self.equipped[1].empty() {
                self.say("Aucun fanal équipé.");
            } else {
                self.lit = !self.lit;
                self.sound(Sfx::Lamp, None, 0.7);
            }
        }
        if inp.lacher {
            let sel = self.sel;
            let s = self.inv[sel].take(if inp.courir { 64 } else { 1 });
            self.throw(s);
        }
        self.shape_t -= dt;
        if inp.vol && self.pl.can_fly {
            self.pl.fly = !self.pl.fly;
        }
        // --- physique à pas fixe
        let mut w = Wish {
            fwd: inp.avant as f32,
            side: inp.cote as f32,
            jump: inp.saut,
            jump_edge: inp.saut_presse,
            sneak: inp.accroupi,
            sprint: inp.courir && (self.food > 4.0 || self.meta.creative),
        };
        self.acc += dt.min(0.1);
        let g = self.glow();
        while self.acc >= DT {
            self.acc -= DT;
            if here {
                let p0 = self.pl.pos;
                self.nefs_step(&w, DT);
                let own = if self.helm.is_some() {
                    Wish::default()
                } else {
                    w
                };
                let near = if self.nefs.is_empty() {
                    vec![]
                } else {
                    let b = self.pl.aabb();
                    self.nef_boxes(&Aabb {
                        a: b.a - DVec3::splat(1.0),
                        b: b.b + DVec3::splat(1.0),
                    })
                };
                self.barques_step(&w, DT);
                self.pl.porte = self.portance();
                if self.pl.porte.is_some() {
                    self.flag(crate::etapes::PORTE_AZUR);
                }
                if self.bord.is_none() {
                    let (joueurs, world) = (&mut self.joueurs, &self.world);
                    joueurs[self.local]
                        .pl
                        .step(world, &own, &g, &near, DVec3::ZERO);
                }
                self.pl.prev = p0;
            }
            w.jump_edge = false;
        }
        self.alpha = self.acc / DT;
        self.survive(dt);
        self.sleep_step(dt);
        self.drops_step(dt);
        // côté hôte, les invités ramassent aussi les objets au sol
        if self.role == RoleJeu::Hote && self.local == 0 {
            self.drops_pickup_distants(dt);
        }
        self.furnaces_step(dt);
        self.mobs_step(dt);
        self.levi_step(dt);
        self.darts_step(dt);
        self.nef_fx(dt);
        self.meteo_step(dt);
        self.ph_t -= dt;
        if self.ph_t < 0.0 {
            self.ph_t = 0.7;
            self.phares_step();
            self.carnet_step();
        }
        let open = self.open;
        if let (Some(f), None) = (&mut self.fait, open) {
            f.1 -= dt;
            if f.1 <= 0.0 {
                self.fait = None;
            }
        }
        self.hop = (self.hop - dt * 0.8).max(0.0);
        self.hit_t += dt;
        self.quake = (self.quake - dt * 1.6).max(0.0);
        self.flow_t += dt;
        if self.flow_t > 0.2 {
            self.flow_t = 0.0;
            self.flow_step();
        }
        self.tick_t += dt;
        if self.tick_t > 0.1 {
            self.tick_t = 0.0;
            self.random_ticks();
        }
        if self.pl.pos.y < -20.0 {
            self.pl.pos = DVec3::from(self.meta.spawn);
            self.pl.vel = Vec3::ZERO;
        }
        // --- visée et actions
        let reach = if self.meta.creative { 6.5 } else { 4.8 };
        self.aim = raycast(
            self.pl.eye(self.alpha as f64),
            self.pl.dir(),
            reach,
            false,
            &|x, y, z| self.world.get(x, y, z),
            &|s, x, y, z| {
                blocks::def(s).kind != Kind::Phase || phase_solid(&self.world, s, x, y, z, &g)
            },
        );
        self.cool -= dt;
        self.swing = (self.swing - dt * 3.6).max(0.0);
        let it = self.held().id;
        if it != self.last_item {
            self.last_item = it;
            self.equip = 0.0;
        }
        self.equip = (self.equip + dt * 5.0).min(1.0);
        if playing {
            self.act(inp, dt);
        }
        self.truelle_step(dt);
        self.optique_step(dt);
        self.chant_step(dt);
        self.melodie_step(dt);
        self.hameaux_step(dt);
        self.feuilles(dt);
        self.particles(dt);
        self.fov_kick += ((self.pl.sprint as u8 as f32) - self.fov_kick) * (dt * 8.0).min(1.0);
        for t in &mut self.toast {
            t.1 -= dt;
        }
        self.toast.retain(|t| t.1 > 0.0);
        self.lamp_t -= dt;
        if self.lamp_t < 0.0 {
            self.lamp_t = 0.2;
            let p = self.pl.pos;
            let mut v: Vec<(f64, [i32; 3])> = self
                .lamps
                .iter()
                .filter(|(k, _)| {
                    ((k.0 * CS + 16) as f64 - p.x).abs() < 100.0
                        && ((k.1 * CS + 16) as f64 - p.z).abs() < 100.0
                })
                .flat_map(|(_, v)| {
                    v.iter().map(|l| {
                        (
                            (DVec3::new(l[0] as f64, l[1] as f64, l[2] as f64) - p)
                                .length_squared(),
                            *l,
                        )
                    })
                })
                .collect();
            v.sort_by(|a, b| a.0.total_cmp(&b.0));
            self.near_lamps = v
                .iter()
                .take(16)
                .map(|(_, l)| Vec4::new(l[0] as f32, l[1] as f32, l[2] as f32, 11.0))
                .collect();
        }
        // adaptation de l'œil
        let want = self.expo_but(self.pl.eye(1.0));
        let e = self.pl.eye(1.0).floor().as_ivec3();
        let sk = self.world.sky_light(e.x, e.y, e.z) as f32 / 15.0;
        self.open_s += ((sk * 3.0).min(1.0) - self.open_s) * (dt * 1.2).min(1.0);
        self.expo += (want - self.expo) * (dt * 1.4).min(1.0);
    }

    /// Exposition vers laquelle tend l'œil placé en `p`.
    pub fn expo_but(&self, p: DVec3) -> f32 {
        let e = p.floor().as_ivec3();
        let sk = self.world.sky_light(e.x, e.y, e.z) as f32 / 15.0;
        let day = (env::sky(self.time).amb.y / 0.62).clamp(0.0, 1.0);
        let lum = (sk * sk * day).max(self.world.block_light(e.x, e.y, e.z) as f32 / 15.0 * 0.45);
        1.15 + 1.6 * (1.0 - lum.sqrt()).powf(1.6)
    }
    /// Autre joueur actif visé par le regard, dans la portée d'un coup et avant le bloc visé.
    pub fn joueur_vise(&self) -> Option<(usize, f64)> {
        let (o, d) = (self.pl.eye(1.0), self.pl.dir().as_dvec3());
        let lim = self.aim.as_ref().map_or(3.8, |h| (h.t as f64).min(3.8));
        self.joueurs
            .iter()
            .enumerate()
            .filter(|(i, j)| *i != self.local && self.actif(*i) && j.hp > 0.0)
            .filter_map(|(i, j)| {
                let b = Aabb::feet(j.pl.pos - DVec3::Y * 0.05, 0.4, 1.9);
                let k = DVec3::ONE / d;
                let (t0, t1) = ((b.a - o) * k, (b.b - o) * k);
                let (a, z) = (t0.min(t1).max_element().max(0.0), t0.max(t1).min_element());
                (a <= z && a < lim).then_some((i, a))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    fn act(&mut self, inp: &EntreeSimulation, dt: f32) {
        if inp.milieu_presse {
            if let Some(h) = &self.aim {
                let i = id(h.s) as u16;
                if !self.meta.creative {
                    // en survie, le clic du milieu va chercher le bloc visé dans le sac
                    if let Some(k) = self.inv.iter().position(|s| s.id == i && !s.empty()) {
                        if k < 9 {
                            self.sel = k;
                        } else {
                            let sel = self.sel;
                            self.inv.swap(sel, k);
                        }
                    }
                } else if let Some(k) =
                    (0..9).find(|k| self.inv[*k].id == i && !self.inv[*k].empty())
                {
                    self.sel = k;
                } else {
                    let sel = self.sel;
                    self.inv[sel] = Stack::new(i, 64);
                }
            }
        }
        // nef : le cœur donne la barre, la coque arrête les coups
        if !self.nefs.is_empty() {
            if let Some((i, _, s, t)) = self.nef_aim(5.0) {
                if self.aim.as_ref().is_none_or(|h| t < h.t) {
                    if inp.droite_pressee && id(s) == COEUR {
                        self.helm = if self.helm.is_some() { None } else { Some(i) };
                        self.swing = 1.0;
                        self.say(if self.helm.is_some() {
                            "À la barre."
                        } else {
                            "Barre lâchée."
                        });
                    } else if inp.droite_pressee || inp.gauche_pressee {
                        self.say(self.libelles.indication(CommandeJeu::Amarrer));
                    }
                    self.breaking = None;
                    return;
                }
            }
        }
        // une lumière du Léviathan à portée de lame
        if inp.gauche_pressee && self.levi.is_some() {
            if let Some((k, _)) = self.levi_ray(self.pl.eye(1.0), self.pl.dir().as_dvec3(), 4.6) {
                let f = (self.hit_t / 0.42).min(1.0);
                self.hit_t = 0.0;
                self.swing = 1.0;
                self.cool = 0.25;
                self.wound(k, crate::items::attack(self.held().id) * (0.3 + 0.7 * f));
                if crate::items::tool(self.held().id).is_some() {
                    self.wear(1);
                }
                self.breaking = None;
                return;
            }
        }
        // PVP : un autre joueur à portée de lame (si l'hôte a activé l'option)
        if inp.gauche_pressee && self.meta.pvp {
            if let Some((cible, _)) = self.joueur_vise() {
                let f = (self.hit_t / 0.42).min(1.0);
                self.hit_t = 0.0;
                self.swing = 1.0;
                self.cool = 0.25;
                let dmg = crate::items::attack(self.held().id) * (0.3 + 0.7 * f);
                if crate::items::tool(self.held().id).is_some() && !self.meta.creative {
                    self.wear(1);
                }
                let de = self.pl.eye(1.0);
                self.blesser_joueur(cible, dmg, de);
                self.breaking = None;
                return;
            }
        }
        if self.barque_act(inp) {
            self.cool = 0.4;
            self.breaking = None;
            return;
        }
        // bêtes d'abord
        if inp.gauche_pressee || inp.droite_pressee {
            if let Some(i) = self.mob_aim(3.6) {
                if inp.gauche_pressee {
                    self.strike(i);
                    self.cool = 0.25;
                    self.breaking = None;
                    return;
                } else if self.pet(i) {
                    self.cool = 0.4;
                    return;
                }
            }
        }
        // casser
        let target = self.aim.as_ref().map(|h| (h.pos, h.s, h.at, h.n));
        if inp.gauche && self.cool <= 0.0 {
            if let Some((p, s, at, n)) = target {
                if self.swing <= 0.35 {
                    self.swing = 1.0;
                }
                let hard = blocks::def(s).hard;
                let prog = match self.breaking {
                    Some((q, v)) if q == p => v,
                    _ => 0.0,
                };
                let k = if self.meta.creative {
                    1.0
                } else if hard < 0.0 {
                    0.0
                } else {
                    dt * self.mine_speed(s).0 / hard.max(0.04)
                };
                if self.rng.f() < dt * 14.0 {
                    self.chips(p, s, 1, Some((at, n)));
                }
                self.dig_t -= dt;
                if self.dig_t < 0.0 && k < 1.0 {
                    self.dig_t = 0.23;
                    self.sound(
                        Sfx::Dig(blocks::def(s).snd),
                        Some(p.as_dvec3() + DVec3::splat(0.5)),
                        0.45,
                    );
                }
                if prog + k >= 1.0 {
                    self.break_block(p, s);
                    self.refleter_casse(p, s);
                    self.breaking = None;
                    self.cool = if self.meta.creative { 0.16 } else { 0.10 };
                } else {
                    self.breaking = Some((p, prog + k));
                }
            } else {
                self.breaking = None;
                if inp.gauche_pressee {
                    self.sound(Sfx::Swing, None, 0.35);
                    self.swing = 1.0;
                    self.hit_t = self.hit_t.min(0.2);
                }
            }
        } else if !inp.gauche {
            self.breaking = None;
        }
        // poser : répétition au maintien
        if inp.droite_pressee && self.pl.sneak <= 0.5 {
            if let Some((p, s, ..)) = target {
                if self.activate(p, s) {
                    self.cool = 0.3;
                    self.swing = 1.0;
                    return;
                }
            }
        }
        if inp.droite && self.use_item(target.map(|t| (t.0, t.1)), inp.droite_pressee, dt) {
            return;
        }
        if !inp.droite {
            self.eating = 0.0;
        }
        if inp.droite && (inp.droite_pressee || self.cool <= 0.0) {
            if let Some((p, s, at, n)) = target {
                self.cool = 0.2;
                if self.place(p, s, at, n, inp.droite_pressee) {
                    self.swing = 1.0;
                }
            }
        }
    }
    pub fn break_block(&mut self, p: IVec3, s: State) {
        self.chips(p, s, 22, None);
        // une algue arrachée laisse l'eau, pas un trou
        self.put(
            p,
            if id(s) == ALGUE || id(s) == CORAIL {
                EAU as u16
            } else {
                0
            },
        );
        self.sound(
            Sfx::Break(blocks::def(s).snd),
            Some(p.as_dvec3() + DVec3::splat(0.5)),
            0.8,
        );
        if id(s) == FOYER {
            self.meta
                .phares
                .retain(|q| crate::ruins::foyer(*q) != [p.x, p.y, p.z]);
        }
        if id(s) == PORTE {
            let o = if meta(s) & 1 == 1 { -1 } else { 1 };
            if id(self.world.get(p.x, p.y + o, p.z)) == PORTE {
                self.put(p + IVec3::Y * o, 0);
                if o < 0 && !self.meta.creative {
                    self.spill(
                        p.as_dvec3() + DVec3::splat(0.5),
                        Stack::new(PORTE as u16, 1),
                    );
                }
            }
        }
        // ce qui reposait dessus tombe
        let up = p + IVec3::Y;
        let u = self.world.get(up.x, up.y, up.z);
        let q = self.world.get(p.x, p.y - 1, p.z);
        if matches!(id(q), LIANE | STALACTITE) {
            self.break_block(p - IVec3::Y, q);
        }
        if (matches!(blocks::def(u).kind, Kind::Cross | Kind::Crop)
            && !matches!(id(u), LIANE | STALACTITE))
            || (id(u) == TORCHE && meta(u) & 7 == 0)
        {
            self.break_block(up, u);
        }
        if !self.meta.creative {
            let (_, right, tier) = self.mine_speed(s);
            self.drop_block(p, s, tier, right);
            if blocks::def(s).hard > 0.1 {
                self.wear(1);
            }
        }
        if (TRONC_AUBIER..=TRONC_SAULE).contains(&id(s)) {
            self.orphan_leaves(p);
        }
    }
    /// État à poser selon l'objet tenu, la face visée et le regard.
    pub fn placement(&self, p: IVec3, s: State, at: Vec3, n: IVec3) -> Option<(IVec3, State)> {
        let it = self.held();
        if it.empty() || it.id >= 256 {
            return None;
        }
        let b = it.id as u8;
        let d = blocks::def(b as u16);
        let q = if replaceable(s) { p } else { p + n };
        if !replaceable(self.world.get(q.x, q.y, q.z)) || q.y < 1 || q.y >= H - 1 {
            return None;
        }
        let r = self.pl.facing();
        let low = self.world.get(q.x, q.y - 1, q.z);
        let floor = blocks::def(low).solid;
        let m = match d.kind {
            Kind::Torch => {
                let wall = match (n.x, n.z) {
                    (0, 1) => 0,
                    (-1, 0) => 1,
                    (0, -1) => 2,
                    (1, 0) => 3,
                    _ => 9,
                };
                if n.y == 0 && wall < 9 && !replaceable(s) {
                    1 + wall
                } else if floor {
                    0
                } else {
                    return None;
                }
            }
            Kind::Lamp => {
                if n.y < 0 {
                    2
                } else {
                    0
                }
            }
            Kind::Ladder => {
                let wall = match (n.x, n.z) {
                    (0, 1) => 0,
                    (-1, 0) => 1,
                    (0, -1) => 2,
                    (1, 0) => 3,
                    _ => return None,
                };
                wall << 4
            }
            Kind::Door => {
                if !floor || !replaceable(self.world.get(q.x, q.y + 1, q.z)) {
                    return None;
                }
                r << 4
            }
            Kind::Cross | Kind::Crop => {
                if !blocks::opaque(flat(), low) && id(low) != LABOUR && id(low) != ALGUE {
                    return None;
                }
                (b == BUISSON) as u8
            }
            Kind::Bed | Kind::Chest => r << 4,
            _ if b == FOURNEAU => r << 4,
            // la lentille vise où l'on regarde ; accroupi, elle vise le joueur
            _ if b == LENTILLE => {
                (crate::optique::vers(self.pl.dir()) ^ (self.pl.sneak > 0.5) as u8) << 4
            }
            // la ligne de l'équerre part devant soi
            _ if b == EQUERRE => {
                let d = self.pl.dir();
                (d.x.abs() > d.z.abs()) as u8 * 16
            }
            _ if b == CARILLON => self.note,
            _ if b == MIROIR => crate::optique::pose(self.pl.dir(), self.pl.sneak > 0.5) << 4,
            _ if b == VEILLEUSE => !(0.27..0.73).contains(&env::tod(self.time)) as u8,
            _ if d.sculpt && self.shape > 0 => {
                let upper = n.y < 0 || (n.y == 0 && at.y > 0.5);
                let flip = upper && matches!(self.shape, 1 | 2 | 3 | 6 | 7);
                shape_meta(
                    self.shape,
                    if self.shape == 1 || self.shape == 4 {
                        0
                    } else {
                        r
                    },
                    flip,
                )
            }
            _ => 0,
        };
        let st = state(b, m);
        // ne s'emmure pas soi-même
        if d.solid && d.kind != Kind::Phase {
            let mut bx = vec![];
            boxes(st, true, &mut bx);
            let o = q.as_dvec3();
            let me = self.pl.aabb();
            for b in bx {
                let e = Aabb {
                    a: o + DVec3::new(b[0] as f64, b[1] as f64, b[2] as f64),
                    b: o + DVec3::new(b[3] as f64, b[4] as f64, b[5] as f64),
                };
                if e.hits(&Aabb {
                    a: me.a + DVec3::splat(1e-4),
                    b: me.b - DVec3::splat(1e-4),
                }) {
                    return None;
                }
            }
        }
        Some((q, st))
    }
    fn place(&mut self, p: IVec3, s: State, at: Vec3, n: IVec3, edge: bool) -> bool {
        // blocs actionnables : une action par clic, pas de répétition
        if self.pl.sneak <= 0.5
            && !edge
            && matches!(
                id(s),
                LANTERNE
                    | PORTE
                    | ETABLI
                    | FOURNEAU
                    | COFFRE
                    | COUCHE
                    | COEUR
                    | FOYER
                    | MIROIR
                    | EQUERRE
                    | CARILLON
            )
        {
            return false;
        }
        let Some((q, st)) = self.placement(p, s, at, n) else {
            return false;
        };
        let avant = self.world.get(q.x, q.y, q.z);
        self.geste_neuf();
        self.geste_note(q, avant, st);
        self.put(q, st);
        if id(st) == PORTE {
            self.put(q + IVec3::Y, st | 0x100);
        }
        self.sound(
            Sfx::Place(blocks::def(st).snd),
            Some(q.as_dvec3() + DVec3::splat(0.5)),
            0.7,
        );
        self.spend();
        self.refleter_pose(q, st);
        true
    }

    // --- particules
    /// Facteur de quantité des particules selon la qualité : 0 minimale, 1 réduite, 2 toutes.
    pub fn part_facteur(&self) -> f32 {
        match self.particules {
            0 => 0.2,
            1 => 0.55,
            _ => 1.0,
        }
    }
    /// Plafond global de particules selon la qualité choisie.
    pub fn cap_particules(&self) -> usize {
        match self.particules {
            0 => 300,
            1 => 1200,
            _ => 3000,
        }
    }
    /// Retire les plus anciennes particules au-delà du plafond.
    fn plafonner_particules(&mut self) {
        let cap = self.cap_particules();
        if self.parts.len() > cap {
            let k = self.parts.len() - cap;
            self.parts.drain(..k);
        }
    }
    pub fn chips(&mut self, p: IVec3, s: State, n: usize, face: Option<(Vec3, IVec3)>) {
        let d = blocks::def(s);
        let n = if n == 0 {
            0
        } else {
            match self.particules {
                0 => (n / 5).max(1),
                1 => (n / 2).max(1),
                _ => n,
            }
        };
        for _ in 0..n {
            let r = Vec3::new(self.rng.f(), self.rng.f(), self.rng.f());
            let mut l = r;
            let mut v = (r - 0.5) * 3.0 + Vec3::Y * 1.4;
            if let Some((at, n)) = face {
                l = at + n.as_vec3() * 0.06 + (r - 0.5) * 0.3;
                v = n.as_vec3() * 1.4 + (r - 0.5) * 1.6 + Vec3::Y * 0.8;
            }
            let pos = p.as_dvec3() + l.as_dvec3();
            let c = self.shade_at(pos);
            let tint = if d.tint {
                let s = self.world.gen.surf(p.x, p.z);
                let t = self.world.gen.tint(&s);
                Vec3::from(t).powf(2.2)
            } else {
                Vec3::ONE
            };
            let life = 0.4 + 0.5 * self.rng.f();
            self.parts.push(Particle {
                pos,
                vel: v,
                life,
                max: life,
                size: 0.045 + 0.05 * self.rng.f(),
                tex: d.tex[4] as u32,
                uv: [
                    (self.rng.f() * 7.0).floor() / 8.0,
                    (self.rng.f() * 7.0).floor() / 8.0,
                ],
                col: (c * tint).into(),
                grav: 13.0,
            });
        }
        self.plafonner_particules();
    }
    /// Éclairement approché d'un point (particules, icônes en main).
    pub fn shade_at(&self, p: DVec3) -> Vec3 {
        let b = p.floor().as_ivec3();
        let l = self.world.light(b.x, b.y, b.z);
        let f = |k: u16| ((l >> k & 15) as f32 / 15.0).powi(2);
        let sk = env::sky(self.time);
        (sk.amb * 0.9 + sk.light_col * 0.45) * f(12)
            + Vec3::new(f(8), f(4), f(0)) * 1.4
            + Vec3::splat(0.012)
    }
    /// Quelques feuilles se détachent des houppiers voisins.
    fn feuilles(&mut self, dt: f32) {
        let part = self.part_facteur();
        let cap = match self.particules {
            0 => 90,
            1 => 400,
            _ => 900,
        };
        let k = dt * (55.0 + 90.0 * self.sky.rain) * part;
        for _ in 0..k as i32 + (self.rng.f() < k.fract()) as i32 {
            let (a, r) = (
                self.rng.f() * std::f32::consts::TAU,
                3.0 + 17.0 * self.rng.f().sqrt(),
            );
            let q = (self.pl.pos
                + DVec3::new(
                    (a.cos() * r) as f64,
                    1.0 + 12.0 * self.rng.f() as f64,
                    (a.sin() * r) as f64,
                ))
            .floor()
            .as_ivec3();
            let s = self.world.get(q.x, q.y, q.z);
            if blocks::def(s).kind != Kind::Leaves
                || self.world.get(q.x, q.y - 1, q.z) != 0
                || self.parts.len() > cap
            {
                continue;
            }
            // les aiguilles des pins restent discrètes
            if id(s) == FEUILLES_PIN && self.rng.f() < 0.7 {
                continue;
            }
            let at = Vec3::new(self.rng.f(), 0.0, self.rng.f());
            self.chips(q, s, 1, Some((at, IVec3::NEG_Y)));
            let v = Vec3::new(
                0.35 + 0.5 * self.rng.f(),
                -0.55 - 0.45 * self.rng.f(),
                0.5 * self.rng.f() - 0.1,
            );
            let l = 6.0 + 4.0 * self.rng.f();
            if let Some(p) = self.parts.last_mut() {
                (p.vel, p.grav, p.life, p.max, p.size) = (v, 0.015, l, l, 0.05);
            }
        }
    }
    fn particles(&mut self, dt: f32) {
        let c = self.clock;
        let mut ps = std::mem::take(&mut self.parts);
        ps.retain_mut(|p| {
            p.life -= dt;
            p.vel.y -= p.grav * dt;
            // une feuille se balance en tombant
            let sway = if p.grav > 0.0 && p.grav < 0.1 && p.vel.y < -0.3 {
                Vec3::new(
                    (c * 2.1 + p.max * 9.0).sin(),
                    0.0,
                    (c * 1.7 + p.max * 5.0).cos(),
                ) * 0.55
            } else {
                Vec3::ZERO
            };
            let np = p.pos + ((p.vel + sway) * dt).as_dvec3();
            let b = np.floor().as_ivec3();
            if p.grav > 0.0 && opaque(flat(), self.world.get(b.x, b.y, b.z)) {
                p.vel *= if p.grav < 0.1 {
                    Vec3::ZERO
                } else {
                    Vec3::new(0.3, -0.2, 0.3)
                };
            } else {
                p.pos = np;
            }
            p.life > 0.0
        });
        self.parts = ps;
    }
    pub fn part_geo(&self, cam: DVec3, out: &mut Vec<EV>) {
        let d = self.oeil.map_or(self.pl.dir(), |(_, y, p)| {
            Vec3::new(-y.sin() * p.cos(), p.sin(), -y.cos() * p.cos())
        });
        let r = d.cross(Vec3::Y).normalize_or(Vec3::X);
        let u = r.cross(d);
        for p in &self.parts {
            let c = (p.pos - cam).as_vec3();
            if c.length_squared() < 0.5 && p.size > 0.05 {
                continue;
            }
            let s = p.size * (p.life / p.max * 2.0).min(1.0);
            let k = p.col.map(|v| (v.min(1.0) * 255.0) as u8);
            let q = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(a, b)| EV {
                p: (c + r * a * s + u * b * s).into(),
                n: [0, 127, 0, 0],
                uv: [p.uv[0] + (a + 1.0) * 0.0625, p.uv[1] + (1.0 - b) * 0.0625],
                col: [k[0], k[1], k[2], 0],
                tex: p.tex,
            });
            out.extend([q[0], q[1], q[2], q[0], q[2], q[3]]);
        }
    }
    /// Contour du bloc visé et fissures.
    pub fn select_geo(&self, cam: DVec3, out: &mut Vec<EV>) {
        let Some(h) = &self.aim else { return };
        let o = (h.pos.as_dvec3() - cam).as_vec3();
        if blocks::def(h.s).kind == Kind::Cross {
            return;
        }
        let mut bx = vec![];
        boxes(h.s, false, &mut bx);
        let e = 0.0011 * h.t.max(1.2);
        for b in &bx {
            let a = o + Vec3::new(b[0], b[1], b[2]) - 0.002;
            let c = o + Vec3::new(b[3], b[4], b[5]) + 0.002;
            for ax in 0..3 {
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
                    let (mut p, mut q) = (a, c);
                    p[u] = if i == 0 { a[u] } else { c[u] } - e;
                    q[u] = p[u] + 2.0 * e;
                    p[v] = if j == 0 { a[v] } else { c[v] } - e;
                    q[v] = p[v] + 2.0 * e;
                    models::cuboid(p, q, [28, 24, 40, 0], models::LUM, out);
                }
            }
            if let Some((p, k)) = self.breaking.filter(|b| b.0 == h.pos) {
                let _ = p;
                let t = tx::FISSURE as u32 + (k * 8.0).min(7.0) as u32;
                let mut v = vec![];
                models::cuboid(a - 0.003, c + 0.003, [255; 4], t, &mut v);
                for (i, w) in v.iter_mut().enumerate() {
                    let c = [
                        [0.0, 1.0],
                        [1.0, 1.0],
                        [1.0, 0.0],
                        [0.0, 1.0],
                        [1.0, 0.0],
                        [0.0, 0.0],
                    ][i % 6];
                    w.uv = c;
                    w.col = [40, 34, 52, 0];
                }
                out.extend(v);
            }
        }
    }

    /// Étincelle ou goutte de couleur unie ; respecte le plafond de particules.
    #[allow(clippy::too_many_arguments)]
    pub fn spark(
        &mut self,
        pos: DVec3,
        vel: Vec3,
        col: [f32; 3],
        size: f32,
        life: f32,
        grav: f32,
        glow: bool,
    ) {
        self.parts.push(Particle {
            pos,
            vel,
            life,
            max: life,
            size,
            tex: if glow { models::LUM } else { models::FLAT },
            uv: [0.0; 2],
            col,
            grav,
        });
        self.plafonner_particules();
    }
    pub fn inst(&self, m: Mat4, at: DVec3, tint: Vec4) -> EInst {
        let b = at.floor().as_ivec3();
        let l = self.world.light(b.x, b.y, b.z);
        let f = |k: u16| (l >> k & 15) as f32 / 15.0;
        let t = if tint.w == 0.0 {
            Vec4::new(1.0, 1.0, 1.0, 0.0)
        } else {
            tint
        };
        EInst {
            m: [m.row(0).into(), m.row(1).into(), m.row(2).into()],
            light: [f(8), f(4), f(0), f(12)],
            tint: t.into(),
        }
    }

    // --- Multijoueur : autorité de l'hôte et pas fixe -----------------------

    /// Avance l'hôte par pas fixe `DT`. Le joueur local garde son écran ; chaque
    /// joueur distant rejoue la dernière entrée reçue. Le monde, le temps, les
    /// bêtes, l'encre et les blocs sont simulés ici, et nulle part ailleurs.
    pub fn update_hote(
        &mut self,
        inp: Option<&EntreeSimulation>,
        dt: f32,
        sens: f32,
        entrees: &[(usize, EntreeJoueur)],
    ) {
        let debut = Instant::now();
        self.update_hote_interne(inp, dt, sens, entrees);
        let entites = self.mobs.iter().filter(|m| m.dead == 0.0).count();
        let joueurs = (0..self.joueurs.len()).filter(|i| self.actif(*i)).count();
        let chunks = self.world.cols.len();
        let journal = self.world.journal.len();
        self.stats
            .enregistrer_tick(debut, entites, joueurs, chunks, journal);
    }

    fn update_hote_interne(
        &mut self,
        inp: Option<&EntreeSimulation>,
        dt: f32,
        sens: f32,
        entrees: &[(usize, EntreeJoueur)],
    ) {
        while self.entrees_distantes.len() < self.joueurs.len() {
            self.entrees_distantes.push(None);
        }
        for (i, e) in entrees {
            if *i > 0 && *i < self.entrees_distantes.len() && self.actif(*i) {
                if e.renaitre {
                    self.renaitre_joueur(*i);
                }
                // pas encore simulée : on garde les impulsions de l'entrée en attente
                match &mut self.entrees_distantes[*i] {
                    Some(ancienne) => ancienne.fusionner(e),
                    None => self.entrees_distantes[*i] = Some(e.clone()),
                }
            }
        }
        self.acc_hote += dt.clamp(0.0, 0.1);
        let tenue_local = inp.map(|i| i.tenue());
        let mut premier = true;
        let mut n = 0;
        while self.acc_hote >= DT && n < 12 {
            self.acc_hote -= DT;
            n += 1;
            // joueur hôte et systèmes du monde : un pas fixe complet
            if premier {
                self.update(inp, DT, sens);
            } else {
                self.update(tenue_local.as_ref(), DT, sens);
            }
            // invités : mêmes pas fixes, avec leurs entrées
            for i in 1..self.joueurs.len() {
                if !self.actif(i) {
                    continue;
                }
                let e = self
                    .entrees_distantes
                    .get_mut(i)
                    .and_then(|x| x.as_mut())
                    .map(|stored| {
                        if premier {
                            let c = stored.clone();
                            stored.effacer_impulsions();
                            c
                        } else {
                            stored.tenue()
                        }
                    })
                    .unwrap_or_default();
                let inp_i = crate::reseau::entree_vers_commandes(&e);
                self.pas_distant(i, &inp_i, DT, sens);
            }
            premier = false;
        }
        if n >= 12 {
            self.acc_hote = 0.0;
        }
        self.alpha = (self.acc_hote / DT).clamp(0.0, 1.0);
    }

    /// Un pas fixe pour un joueur distant, avec le même code que le joueur local.
    /// `self.local` est basculé le temps du pas, puis remis.
    pub fn pas_distant(&mut self, i: usize, inp: &EntreeSimulation, dt: f32, sens: f32) {
        if i == self.local || i >= self.joueurs.len() || !self.actif(i) {
            return;
        }
        // lot F4 : tant que la colonne du joueur distant n'est pas prête (joueur
        // arrivé loin de l'hôte, par exemple depuis son profil F3), on ne le simule
        // pas dans le vide : il reste à sa position le temps du chargement.
        let pos = self.joueurs[i].pl.pos;
        if !self
            .world
            .loaded(pos.x.floor() as i32, pos.z.floor() as i32)
        {
            return;
        }
        let sauve = self.local;
        self.local = i;
        self.pl.yaw = (self.pl.yaw - inp.regard[0] * sens).rem_euclid(std::f32::consts::TAU);
        self.pl.pitch = (self.pl.pitch - inp.regard[1] * sens).clamp(-1.553, 1.553);
        if let Some(c) = inp.case_valide() {
            self.sel = c;
        }
        if inp.molette != 0.0 {
            self.sel = (self.sel as i32 - inp.molette.signum() as i32).rem_euclid(9) as usize;
        }
        if self.bord.is_some() && (inp.accroupi_presse || self.hp <= 0.0) {
            self.descendre();
        }
        self.helm_keys(inp);
        if inp.annuler {
            self.annuler();
        }
        let tube = self
            .aim
            .as_ref()
            .filter(|h| id(h.s) == CARILLON)
            .map(|h| h.pos);
        if let (Some(p), true) = (tube, inp.forme) {
            self.accorder(p, -1);
        } else if inp.forme
            && self.helm.is_none()
            && self.held().id < 256
            && blocks::def(self.held().id).sculpt
        {
            self.shape = (self.shape + 1) % 8;
            self.shape_t = 1.6;
        }
        if inp.allumer {
            if self.equipped[1].empty() {
                self.say("Aucun fanal équipé.");
            } else {
                self.lit = !self.lit;
                self.sound(Sfx::Lamp, None, 0.7);
            }
        }
        if inp.lacher {
            let sel = self.sel;
            let s = self.inv[sel].take(if inp.courir { 64 } else { 1 });
            self.throw(s);
        }
        self.shape_t -= dt;
        if inp.vol && self.pl.can_fly {
            self.pl.fly = !self.pl.fly;
        }
        let w = Wish {
            fwd: inp.avant as f32,
            side: inp.cote as f32,
            jump: inp.saut,
            jump_edge: inp.saut_presse,
            sneak: inp.accroupi,
            sprint: inp.courir && (self.food > 4.0 || self.meta.creative),
        };
        let g = self.glow();
        let p0 = self.pl.pos;
        let near = if self.nefs.is_empty() {
            vec![]
        } else {
            let b = self.pl.aabb();
            self.nef_boxes(&Aabb {
                a: b.a - DVec3::splat(1.0),
                b: b.b + DVec3::splat(1.0),
            })
        };
        let porte = self.portance();
        {
            let (js, world) = (&mut self.joueurs, &self.world);
            js[i].pl.porte = porte;
            if js[i].bord.is_none() {
                js[i].pl.step(world, &w, &g, &near, DVec3::ZERO);
            }
            js[i].pl.prev = p0;
        }
        if self.bord.is_some() {
            self.barques_ramer(i, &w, dt);
        }
        if porte.is_some() {
            self.flag(crate::etapes::PORTE_AZUR);
        }
        self.survive(dt);
        let reach = if self.meta.creative { 6.5 } else { 4.8 };
        let g = self.glow();
        self.aim = raycast(
            self.pl.eye(1.0),
            self.pl.dir(),
            reach,
            false,
            &|x, y, z| self.world.get(x, y, z),
            &|s, x, y, z| {
                blocks::def(s).kind != Kind::Phase || phase_solid(&self.world, s, x, y, z, &g)
            },
        );
        self.cool -= dt;
        self.swing = (self.swing - dt * 3.6).max(0.0);
        let it = self.held().id;
        if it != self.last_item {
            self.last_item = it;
            self.equip = 0.0;
        }
        self.equip = (self.equip + dt * 5.0).min(1.0);
        if self.hp > 0.0 && self.sleeping.is_none() {
            self.act(inp, dt);
        }
        self.truelle_step(dt);
        self.optique_step(dt);
        self.chant_step(dt);
        self.fov_kick += ((self.pl.sprint as u8 as f32) - self.fov_kick) * (dt * 8.0).min(1.0);
        self.local = sauve;
    }

    /// Côté invité : pas d'autorité. Le monde se charge autour du joueur, les
    /// blocs reçus s'appliquent dès que leur colonne est prête, et le temps
    /// vient uniquement des instantanés de l'hôte.
    pub fn update_invite(&mut self, dt: f32) {
        self.clock += dt;
        self.alpha = 1.0;
        self.appliquer_blocs_attente();
        let errs = self.world.store.prendre_erreurs();
        for e in &errs {
            journaliser(&format!("sauvegarde : {e}"));
        }
        self.world
            .stream(self.pl.pos.x as f32, self.pl.pos.z as f32);
        self.world.flush_edits();
        let here = self
            .world
            .loaded(self.pl.pos.x.floor() as i32, self.pl.pos.z.floor() as i32);
        if !self.ready {
            self.ready = here && self.world.ready_radius >= 2.5;
        }
        self.meteo_step(dt);
        self.optique_invite_step(dt);
        self.chant_step(dt);
    }

    /// Applique l'état local envoyé par un invité : sac, équipement, panneau ouvert et
    /// contenu du conteneur qu'il manipule. L'hôte garde l'autorité du monde : toute
    /// donnée invalide (objet inconnu, pile trop grande, conteneur hors de portée, bloc
    /// absent ou conteneur que l'hôte n'a pas ouvert pour ce joueur) fait ignorer le message.
    pub fn appliquer_etat_local(&mut self, id: usize, etat: &EtatLocalInvite) {
        if id == 0 || id >= self.joueurs.len() || !self.actif(id) {
            return;
        }
        self.seqs_invites.resize(self.joueurs.len(), 0);
        // séquence strictement plus récente (comparaison circulaire) : un doublon ou
        // un ancien état est ignoré, même si son contenu diffère.
        if (etat.seq.wrapping_sub(self.seqs_invites[id]) as i32) <= 0 {
            return;
        }
        // 1) sac et équipement : 36 piles au plus, piles connues et bornées,
        // accessoires conformes à l'interface
        if etat.inv.len() > 36 {
            return;
        }
        let Some(inv) = etat
            .inv
            .iter()
            .map(items::assainir_pile)
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        let mut inv = inv;
        inv.resize(36, Stack::default());
        let mut equipped = [Stack::default(); 2];
        for (i, s) in etat.equipped.iter().enumerate() {
            let Some(s) = items::assainir_pile(s) else {
                return;
            };
            equipped[i] = s;
        }
        if !equipped[0].empty() && !(items::MANTEAU_F..=items::MANTEAU_R).contains(&equipped[0].id)
        {
            return;
        }
        if !equipped[1].empty() && !matches!(equipped[1].id, items::FANAL | items::GRAND_FANAL) {
            return;
        }
        let open = crate::reseau::panneau_vers_open(etat.open);
        // un panneau de coffre ou de fourneau doit désigner un bloc réel et proche,
        // même quand l'invité n'envoie pas de conteneur (simple ouverture ou fermeture).
        if let Some(panneau) = &open {
            let cible = match panneau {
                Open::Chest(p) => Some((*p, COFFRE)),
                Open::Furnace(p) => Some((*p, FOURNEAU)),
                _ => None,
            };
            if let Some((p, attendu)) = cible {
                if crate::blocks::id(self.world.get(p.x, p.y, p.z)) != attendu {
                    return;
                }
                let centre = p.as_dvec3() + DVec3::splat(0.5);
                if (self.joueurs[id].pl.pos + DVec3::Y * 0.9 - centre).length() > 8.0 {
                    return;
                }
            }
        }
        // 2) conteneur : seulement celui que l'hôte a ouvert pour ce joueur, proche et réel
        let conteneur = if let Some(c) = &etat.conteneur {
            let Some(c) = crate::reseau::assainir_conteneur(c) else {
                return;
            };
            let p = IVec3::from(c.pos);
            let attendu = match open {
                Some(Open::Chest(q)) if q == p && c.coffre.is_some() => COFFRE,
                Some(Open::Furnace(q)) if q == p && c.fourneau.is_some() => FOURNEAU,
                _ => return,
            };
            if self.joueurs[id].open != open {
                return;
            }
            if crate::blocks::id(self.world.get(p.x, p.y, p.z)) != attendu {
                return;
            }
            let existe = if c.coffre.is_some() {
                self.chests.contains_key(&key(p))
            } else {
                self.furnaces.contains_key(&key(p))
            };
            if !existe {
                return;
            }
            let centre = p.as_dvec3() + DVec3::splat(0.5);
            if (self.joueurs[id].pl.pos + DVec3::Y * 0.9 - centre).length() > 8.0 {
                return;
            }
            Some(c)
        } else {
            None
        };
        // 3) tout est valide : on applique
        self.seqs_invites[id] = etat.seq;
        {
            let j = &mut self.joueurs[id];
            j.inv = inv;
            j.equipped = equipped;
            j.open = open;
        }
        let Some(c) = conteneur else {
            return;
        };
        let p = IVec3::from(c.pos);
        if let Some(ch) = &c.coffre {
            self.chests.insert(key(p), ch.clone());
        } else if let Some(f) = &c.fourneau {
            // les minuteries de combustion et de cuisson restent celles de l'hôte
            if let Some(actuel) = self.furnaces.get(&key(p)) {
                let mut neuf = f.clone();
                neuf.burn = actuel.burn;
                neuf.burn_max = actuel.burn_max;
                neuf.cook = actuel.cook;
                self.furnaces.insert(key(p), neuf);
            }
        }
    }

    /// Remplace les néfs de l'invité par la géométrie envoyée par l'hôte.
    pub fn appliquer_nefs(&mut self, list: &[crate::nef::NefS]) {
        self.nefs = list.iter().map(crate::nef::Nef::load).collect();
    }

    /// Accumule les blocs reçus tant que leur colonne n'est pas chargée.
    pub fn recevoir_bloc(&mut self, b: BlocReseau) {
        // bloc hors de la hauteur du monde ou identifiant de bloc inconnu : ignoré
        if !(0..H).contains(&b.y) || (b.s & 255) > u16::from(CADRE) {
            return;
        }
        let pret = self
            .world
            .cols
            .get(&(b.x >> 5, b.z >> 5))
            .is_some_and(|c| c.stage == Stage::Lit);
        if pret {
            self.world.set(b.x, b.y, b.z, b.s);
        } else {
            self.blocs_attente.push(b);
            if self.blocs_attente.len() > 200_000 {
                self.blocs_attente.remove(0);
            }
        }
    }
    fn appliquer_blocs_attente(&mut self) {
        if self.blocs_attente.is_empty() {
            return;
        }
        let attente = std::mem::take(&mut self.blocs_attente);
        for b in attente {
            self.recevoir_bloc(b);
        }
    }
    /// Blocs modifiés d'une colonne chargée et prête, lus dans le cache `diff`.
    fn blocs_colonne(&self, cx: i32, cz: i32) -> Option<Vec<BlocReseau>> {
        let c = self.world.cols.get(&(cx, cz))?;
        if !c.modified || c.stage != Stage::Lit {
            return None;
        }
        let (ox, oz) = (cx * CS, cz * CS);
        let mut out = Vec::with_capacity(c.modifications().len());
        for &(idx, _) in c.modifications() {
            // index de colonne : y << 10 | z << 5 | x (ordre y, z, x du balayage)
            let y = (idx >> 10) as i32;
            let zl = ((idx >> 5) & 31) as i32;
            let xl = (idx & 31) as i32;
            let s = c.blocks[(y >> 5) as usize].get(li(xl, y, zl));
            out.push(BlocReseau {
                x: ox + xl,
                y,
                z: oz + zl,
                s,
            });
        }
        Some(out)
    }

    /// Blocs différents de la génération de base, pour l'accueil d'un invité.
    ///
    /// Lit le cache tenu à jour par `World::set` (positions modifiées de chaque colonne
    /// chargée), sans balayer la colonne. Donne exactement la même liste, dans le même
    /// ordre, que `blocs_modifies_reference`.
    pub fn blocs_modifies(&self) -> Vec<BlocReseau> {
        let mut out = vec![];
        for &(cx, cz) in self.world.cols.keys() {
            if let Some(mut v) = self.blocs_colonne(cx, cz) {
                out.append(&mut v);
            }
        }
        out
    }

    /// Colonnes modifiées chargées et prêtes dans le rayon `rayon` (chunks) autour de
    /// `pos`, avec leurs blocs (lot F5). Le rayon suit la convention de `World` :
    /// `dx² + dz² <= rayon²`. Sert à l'accueil filtré et à la synchronisation des
    /// colonnes chargées après l'arrivée d'un invité.
    pub fn colonnes_modifiees_autour(
        &self,
        pos: DVec3,
        rayon: i32,
    ) -> Vec<((i32, i32), Vec<BlocReseau>)> {
        let (px, pz) = ((pos.x.floor() as i32) >> 5, (pos.z.floor() as i32) >> 5);
        let r = i64::from(rayon.max(0));
        let mut out = vec![];
        for &(cx, cz) in self.world.cols.keys() {
            let (dx, dz) = (i64::from(cx - px), i64::from(cz - pz));
            if dx * dx + dz * dz > r * r {
                continue;
            }
            if let Some(v) = self.blocs_colonne(cx, cz) {
                if !v.is_empty() {
                    out.push(((cx, cz), v));
                }
            }
        }
        out
    }

    /// Blocs modifiés dans le rayon `rayon` autour de `pos` (accueil d'un invité).
    pub fn blocs_modifies_autour(&self, pos: DVec3, rayon: i32) -> Vec<BlocReseau> {
        self.colonnes_modifiees_autour(pos, rayon)
            .into_iter()
            .flat_map(|(_, v)| v)
            .collect()
    }

    /// Ancienne méthode, gardée comme référence pour les tests et les bancs :
    /// balayage complet de chaque colonne modifiée et régénération de sa base.
    #[cfg(any(test, feature = "robot"))]
    pub fn blocs_modifies_reference(&self) -> Vec<BlocReseau> {
        let mut out = vec![];
        for (&(cx, cz), c) in &self.world.cols {
            if !c.modified || c.stage != Stage::Lit {
                continue;
            }
            let (base, _) = self.world.gen.column(cx, cz);
            let (ox, oz) = (cx * CS, cz * CS);
            for y in 0..H {
                let sec = &c.blocks[(y >> 5) as usize];
                let row = (y * CS * CS) as usize;
                for z in 0..CS {
                    for x in 0..CS {
                        let b = sec.get(li(x, y, z));
                        let bi = row + (z * CS + x) as usize;
                        if b != base[bi] {
                            out.push(BlocReseau {
                                x: ox + x,
                                y,
                                z: oz + z,
                                s: b,
                            });
                        }
                    }
                }
            }
        }
        out
    }

    /// Instantané complet de l'état autoritaire (tous les joueurs actifs, entités
    /// proches de l'un d'eux). Sert aux tests, aux bancs et au cas sans invité.
    pub fn etat_reseau(&mut self) -> EtatReseau {
        let debut = Instant::now();
        self.tick_reseau = self.tick_reseau.wrapping_add(1);
        let etat = self.construire_etat_reseau(None);
        self.stats.enregistrer_etat(debut);
        etat
    }

    /// Instantané filtré pour un seul joueur (lot F5) : créatures et objets au sol
    /// proches de ce joueur, conteneur qu'il a ouvert. Mêmes champs JSON que
    /// `etat_reseau`.
    pub fn etat_reseau_pour(&mut self, id: usize) -> EtatReseau {
        let debut = Instant::now();
        self.tick_reseau = self.tick_reseau.wrapping_add(1);
        let etat = self.construire_etat_reseau(Some(id));
        self.stats.enregistrer_etat(debut);
        etat
    }

    /// Un instantané par invité pour une même émission (lot F5) : un seul numéro de
    /// tick, un état filtré par joueur. Le protocole V2 et le JSON ne changent pas.
    pub fn etats_reseau_pour(&mut self, ids: &[usize]) -> Vec<(u8, EtatReseau)> {
        let debut = Instant::now();
        self.tick_reseau = self.tick_reseau.wrapping_add(1);
        let out = ids
            .iter()
            .map(|&id| (id as u8, self.construire_etat_reseau(Some(id))))
            .collect();
        self.stats.enregistrer_etat(debut);
        out
    }

    fn construire_etat_reseau(&mut self, pour: Option<usize>) -> EtatReseau {
        self.seqs_invites.resize(self.joueurs.len(), 0);
        let joueurs = (0..self.joueurs.len())
            .filter(|i| self.actif(*i))
            .map(|i| {
                let j = &self.joueurs[i];
                EtatJoueur {
                    open: crate::reseau::panneau_depuis_open(j.open),
                    seq_invite: self.seqs_invites.get(i).copied().unwrap_or(0),
                    id: i as u8,
                    pos: j.pl.pos.into(),
                    prev: j.pl.prev.into(),
                    yaw: j.pl.yaw,
                    pitch: j.pl.pitch,
                    sel: j.sel as u8,
                    hp: j.hp,
                    food: j.food,
                    air: j.air,
                    lit: j.lit,
                    inv: j.inv.clone(),
                    equipped: j.equipped,
                    swing: j.swing,
                    sneak: j.pl.sneak,
                    tenue: j.inv[j.sel.min(8)].id,
                    bord: j.bord.map(|b| b as u8),
                    mort: j.death.clone(),
                }
            })
            .collect();
        // lot F5 : pour un invité donné, seules les entités proches de lui sont
        // envoyées ; sans filtre (tests, bancs), celles proches d'un joueur actif.
        let cible: Vec<usize> = match pour {
            Some(i) if self.actif(i) => vec![i],
            _ => (0..self.joueurs.len()).filter(|i| self.actif(*i)).collect(),
        };
        let positions: Vec<DVec3> = cible.iter().map(|&i| self.joueurs[i].pl.pos).collect();
        let mut proches: Vec<(f64, crate::reseau::MobReseau)> = self
            .mobs
            .iter()
            .filter_map(|m| {
                let d2 = positions
                    .iter()
                    .map(|p| (m.p - *p).length_squared())
                    .fold(f64::INFINITY, f64::min);
                (d2 < 90.0 * 90.0).then(|| (d2, m.vers_reseau()))
            })
            .collect();
        proches.sort_by(|a, b| a.0.total_cmp(&b.0));
        proches.truncate(64);
        let mobs = proches.into_iter().map(|x| x.1).collect();
        let nefs = self
            .nefs
            .iter()
            .map(|n| NefReseau {
                pos: n.pos.into(),
                prev: n.prev.into(),
                turn: n.turn,
            })
            .collect();
        let mut conteneurs: Vec<ConteneurReseau> = vec![];
        for &i in &cible {
            match self.joueurs[i].open {
                Some(Open::Chest(p)) => {
                    let pos: [i32; 3] = p.into();
                    if !conteneurs
                        .iter()
                        .any(|c| c.pos == pos && c.coffre.is_some())
                    {
                        conteneurs.push(ConteneurReseau {
                            pos,
                            coffre: Some(self.chests.get(&key(p)).cloned().unwrap_or_default()),
                            fourneau: None,
                        });
                    }
                }
                Some(Open::Furnace(p)) => {
                    let pos: [i32; 3] = p.into();
                    if !conteneurs
                        .iter()
                        .any(|c| c.pos == pos && c.fourneau.is_some())
                    {
                        conteneurs.push(ConteneurReseau {
                            pos,
                            coffre: None,
                            fourneau: Some(self.furnaces.get(&key(p)).cloned().unwrap_or_default()),
                        });
                    }
                }
                _ => {}
            }
        }
        let mut proches_drops: Vec<(f64, DropReseau)> = self
            .drops
            .iter()
            .filter_map(|d| {
                let p = DVec3::from(d.p);
                let d2 = positions
                    .iter()
                    .map(|q| (p - *q).length_squared())
                    .fold(f64::INFINITY, f64::min);
                (d2 < 48.0 * 48.0).then_some((
                    d2,
                    DropReseau {
                        p: d.p,
                        s: d.s,
                        age: d.age,
                    },
                ))
            })
            .collect();
        proches_drops.sort_by(|a, b| a.0.total_cmp(&b.0));
        proches_drops.truncate(96);
        let drops = proches_drops.into_iter().map(|x| x.1).collect();
        EtatReseau {
            tick: self.tick_reseau,
            temps: self.time,
            joueurs,
            phares: self.meta.phares.clone(),
            mobs,
            nefs,
            conteneurs,
            chantiers: self.meta.chantiers.clone(),
            habites: self.meta.habites.clone(),
            troc: self.meta.troc.clone(),
            goals: self.meta.goals,
            flags: self.meta.flags,
            optiques: self.meta.optiques.clone(),
            aubes: self.meta.aubes.clone(),
            drops,
            barques: self.barques.iter().map(|b| b.vers_reseau()).collect(),
            levi: self.levi.as_ref().map(|l| l.vers_reseau()),
            levi_vies: self.meta.levi,
            dards: self
                .darts
                .iter()
                .map(|s| DardReseau {
                    p: s.p.into(),
                    v: s.v.into(),
                })
                .collect(),
            celestes: self.meta.celestes.clone(),
            cadres: self.meta.cadres.clone(),
            equerres: self.meta.equerres.clone(),
            braises: self.meta.braises.clone(),
            lieux: self.meta.lieux.clone(),
            sons: self
                .evenements
                .iter()
                .filter_map(|e| {
                    e.comme_son()
                        .map(|s| (s.son, s.position.map(|p| p.to_array()), s.volume))
                })
                .collect(),
        }
    }

    /// Applique un instantané reçu s'il est strictement plus récent que le dernier
    /// appliqué (lot F5). Le transport (`Invite`) filtre déjà UDP et repli TCP ; ce
    /// garde-fou dans la simulation garantit qu'un état ancien ou un doublon ne peut
    /// pas écraser un état plus récent. Rend `false` si l'instantané est ignoré.
    pub fn recevoir_etat(&mut self, e: &EtatReseau) -> bool {
        if crate::reseau::classer_instantane(self.dernier_tick_etat, e.tick).is_some() {
            return false;
        }
        self.dernier_tick_etat = Some(e.tick);
        self.appliquer_etat(e);
        true
    }

    /// Applique un instantané de l'hôte (côté invité), sans filtre de tick.
    pub fn appliquer_etat(&mut self, e: &EtatReseau) {
        if e.temps.is_finite() {
            self.time = e.temps.max(0.0);
        }
        self.meta.phares = e.phares.clone();
        self.meta.chantiers = e.chantiers.clone();
        self.meta.habites = e.habites.clone();
        self.meta.troc = e.troc.clone();
        self.meta.goals = e.goals;
        self.meta.flags = e.flags;
        self.meta.aubes = e.aubes.clone();
        if self.meta.optiques != e.optiques {
            self.meta.optiques = e.optiques.clone();
            self.rafraichir_optique();
        }
        let ack_local = e
            .joueurs
            .iter()
            .find(|j| j.id as usize == self.local)
            .map_or(0, |j| j.seq_invite);
        let local_ok = (ack_local.wrapping_sub(self.seq_invite_local) as i32) >= 0;
        let open_avant = self.open;
        for c in &e.conteneurs {
            // conteneur venu de l'hôte : un seul type, piles et minuteries assainies
            let Some(c) = crate::reseau::assainir_conteneur(c) else {
                continue;
            };
            let p = IVec3::from(c.pos);
            let en_cours = match open_avant {
                Some(Open::Chest(q)) if c.coffre.is_some() => q == p,
                Some(Open::Furnace(q)) if c.fourneau.is_some() => q == p,
                _ => false,
            };
            if en_cours && !local_ok {
                continue;
            }
            if let Some(ch) = &c.coffre {
                self.chests.insert(key(p), ch.clone());
            }
            if let Some(f) = &c.fourneau {
                self.furnaces.insert(key(p), f.clone());
            }
        }
        // --- tout le reste de l'état du monde vient de l'hôte
        self.meta.celestes = e
            .celestes
            .iter()
            .filter(|(p, t, h)| p.iter().all(|v| v.is_finite()) && t.is_finite() && h.is_finite())
            .take(128)
            .cloned()
            .collect();
        self.meta.cadres = e
            .cadres
            .iter()
            .take(128)
            .map(|(p, nom)| {
                (
                    *p,
                    nom.chars()
                        .filter(|c| !c.is_control())
                        .take(256)
                        .collect::<String>(),
                )
            })
            .collect();
        self.meta.equerres = e.equerres.iter().take(128).copied().collect();
        self.meta.braises = e
            .braises
            .iter()
            .filter(|(_, v)| v.is_finite())
            .take(128)
            .map(|(p, v)| (*p, v.clamp(0.0, 600.0)))
            .collect();
        self.meta.lieux = e.lieux.clone();
        self.meta.levi = e.levi_vies.map(|v| {
            if v.is_finite() {
                v.clamp(0.0, 100.0)
            } else {
                0.0
            }
        });
        self.drops = e
            .drops
            .iter()
            .filter_map(|d| {
                if !d.p.iter().all(|v| v.is_finite()) {
                    return None;
                }
                let s = items::assainir_pile(&d.s)?;
                Some(Drop {
                    p: d.p,
                    v: Vec3::ZERO,
                    s,
                    age: if d.age.is_finite() {
                        d.age.clamp(0.0, 600.0)
                    } else {
                        1.0
                    },
                })
            })
            .take(96)
            .collect();
        for (i, br) in e.barques.iter().take(32).enumerate() {
            if let Some(b) = self.barques.get_mut(i) {
                b.appliquer_reseau(br);
            } else if let Some(b) = crate::barque::Barque::depuis_reseau(br) {
                self.barques.push(b);
            }
        }
        self.barques.truncate(e.barques.len().min(32));
        match &e.levi {
            Some(lr) => {
                if let Some(l) = &mut self.levi {
                    l.appliquer_reseau(lr);
                } else if let Some(l) = crate::leviathan::Levi::depuis_reseau(lr) {
                    self.levi = Some(l);
                }
            }
            None => self.levi = None,
        }
        self.darts = e
            .dards
            .iter()
            .filter(|d| d.p.iter().all(|v| v.is_finite()) && d.v.iter().all(|v| v.is_finite()))
            .take(64)
            .map(|d| crate::mobs::Shot {
                p: DVec3::from(d.p),
                v: Vec3::from(d.v),
                life: 1.0,
            })
            .collect();
        for (f, at, v) in &e.sons {
            let position_ok = at.is_none_or(|p| p.iter().all(|c| c.is_finite()));
            if self.evenements.len() < 64 && v.is_finite() && position_ok {
                self.evenements.push(EvenementSimulation::son(
                    *f,
                    at.map(DVec3::from),
                    v.clamp(0.0, 2.0),
                ));
            }
        }
        let anciens = std::mem::take(&mut self.mobs);
        let mut nouveaux = Vec::with_capacity(e.mobs.len().min(64));
        for (i, mr) in e.mobs.iter().take(64).enumerate() {
            let prev = anciens
                .get(i)
                .filter(|o| o.k == mr.k)
                .map_or_else(|| DVec3::from(mr.p), |o| o.p);
            if let Some(m) = crate::mobs::Mob::depuis_reseau(mr, prev) {
                nouveaux.push(m);
            }
        }
        self.mobs = nouveaux;
        for (i, nr) in e.nefs.iter().enumerate() {
            let valide = nr.pos.iter().all(|v| v.is_finite())
                && nr.prev.iter().all(|v| v.is_finite())
                && nr.turn.is_finite();
            if !valide {
                continue;
            }
            if let Some(n) = self.nefs.get_mut(i) {
                let borne = |v: f64| v.clamp(-1.0e7, 1.0e7);
                n.prev = n.pos;
                n.pos = DVec3::new(borne(nr.pos[0]), borne(nr.pos[1]), borne(nr.pos[2]));
                n.turn = nr.turn.clamp(-100.0, 100.0);
            }
        }
        const MAX_JOUEURS_ETAT: usize = 16;
        let mut joueurs_valides: Vec<&EtatJoueur> = Vec::new();
        for ej in &e.joueurs {
            let i = ej.id as usize;
            if i >= MAX_JOUEURS_ETAT {
                continue;
            }
            // une position non finie invalide tout le joueur : on garde son état précédent
            if !ej.pos.iter().all(|v| v.is_finite()) || !ej.prev.iter().all(|v| v.is_finite()) {
                continue;
            }
            joueurs_valides.push(ej);
        }
        let besoin = joueurs_valides
            .iter()
            .map(|j| j.id as usize + 1)
            .max()
            .unwrap_or(1)
            .max(1);
        while self.joueurs.len() < besoin {
            let k = self.joueurs.len();
            let base = self
                .joueurs
                .first()
                .map_or_else(|| DVec3::from(self.meta.spawn), |j| j.pl.pos);
            self.joueurs.push(Joueur::nouveau(
                base + DVec3::new(1.4 * k as f64, 0.0, 0.0),
                self.meta.creative,
            ));
            self.absents.push(true);
            self.entrees_distantes.push(None);
            self.identites_joueurs.push(String::new());
        }
        if self.absents.len() < self.joueurs.len() {
            self.absents.resize(self.joueurs.len(), true);
        }
        let nb_barques = self.barques.len();
        let mut presents = vec![false; self.joueurs.len()];
        for ej in joueurs_valides {
            let i = ej.id as usize;
            if i >= self.joueurs.len() {
                continue;
            }
            presents[i] = true;
            let est_local = i == self.local;
            let recevoir_local = !est_local || local_ok;
            let j = &mut self.joueurs[i];
            let borne = |v: f64| v.clamp(-1.0e7, 1.0e7);
            j.pl.pos = DVec3::new(borne(ej.pos[0]), borne(ej.pos[1]), borne(ej.pos[2]));
            j.pl.prev = DVec3::new(borne(ej.prev[0]), borne(ej.prev[1]), borne(ej.prev[2]));
            if ej.yaw.is_finite() {
                j.pl.yaw = ej.yaw.rem_euclid(std::f32::consts::TAU);
            }
            if ej.pitch.is_finite() {
                j.pl.pitch = ej.pitch.clamp(-1.553, 1.553);
            }
            if ej.sneak.is_finite() {
                j.pl.sneak = ej.sneak.clamp(0.0, 1.0);
            }
            if ej.hp.is_finite() {
                j.hp = ej.hp.clamp(0.0, 20.0);
            }
            if ej.food.is_finite() {
                j.food = ej.food.clamp(0.0, 20.0);
            }
            if ej.air.is_finite() {
                j.air = ej.air.clamp(0.0, 12.0);
            }
            if ej.swing.is_finite() {
                j.swing = ej.swing.clamp(0.0, 1.0);
            }
            j.lit = ej.lit;
            if ej.tenue == 0 || items::valide(ej.tenue) {
                j.last_item = ej.tenue;
            }
            j.bord = ej.bord.map(|b| b as usize).filter(|&b| b < nb_barques);
            j.death = ej
                .mort
                .chars()
                .filter(|c| !c.is_control())
                .take(80)
                .collect();
            if recevoir_local {
                j.sel = (ej.sel as usize).min(8);
                j.inv = ej
                    .inv
                    .iter()
                    .take(36)
                    .map(|s| items::assainir_pile(s).unwrap_or_default())
                    .collect();
                j.inv.resize(36, Stack::default());
                let mut equipped = [Stack::default(); 2];
                for (k, s) in ej.equipped.iter().enumerate().take(2) {
                    let Some(s) = items::assainir_pile(s) else {
                        continue;
                    };
                    let conforme = if k == 0 {
                        s.empty() || (items::MANTEAU_F..=items::MANTEAU_R).contains(&s.id)
                    } else {
                        s.empty() || matches!(s.id, items::FANAL | items::GRAND_FANAL)
                    };
                    if conforme {
                        equipped[k] = s;
                    }
                }
                j.equipped = equipped;
                j.open = crate::reseau::panneau_vers_open(ej.open);
            }
        }
        for (i, p) in presents.into_iter().enumerate() {
            self.absents[i] = !p;
        }
    }
}

// Table des six voisins extraite dans `geometrie` (lot P3.1-C4) ; réexport pour `game::DIRS`.
pub use crate::geometrie::DIRECTIONS as DIRS;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reseau::PanneauReseau;
    static COMPTEUR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    struct Dossier(PathBuf);
    impl Dossier {
        fn neuf(nom: &str) -> Dossier {
            let n = COMPTEUR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let p = std::env::temp_dir().join(format!(
                "fanal-mondes-{}-{}-{nom}",
                std::process::id(),
                n
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Dossier(p)
        }
    }
    impl std::ops::Drop for Dossier {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    fn meta_json(nom: &str) -> String {
        serde_json::to_string_pretty(&Meta {
            name: nom.into(),
            ..Default::default()
        })
        .unwrap()
    }

    #[test]
    fn liste_des_mondes_et_recuperation() {
        let d = Dossier::neuf("liste");
        let sain = d.0.join("sain");
        std::fs::create_dir_all(&sain).unwrap();
        std::fs::write(sain.join("monde.json"), meta_json("Sain")).unwrap();
        let abime = d.0.join("abime");
        std::fs::create_dir_all(&abime).unwrap();
        std::fs::write(abime.join("monde.json"), b"{ tronque").unwrap();
        std::fs::write(abime.join("monde.json.bak"), meta_json("Abime")).unwrap();
        let perdu = d.0.join("perdu");
        std::fs::create_dir_all(&perdu).unwrap();
        std::fs::write(perdu.join("monde.json"), b"pas du json").unwrap();
        std::fs::create_dir_all(d.0.join("vide")).unwrap();
        std::fs::write(d.0.join("reglages.json"), b"{}").unwrap();
        let l = list_worlds_dans(&d.0);
        let noms: Vec<&str> = l.iter().map(|(_, m)| m.name.as_str()).collect();
        assert_eq!(noms.len(), 2, "{noms:?}");
        assert!(noms.contains(&"Sain") && noms.contains(&"Abime"));
        assert!(l.iter().all(|(p, _)| *p != perdu));
        // monde.json restauré depuis la copie de secours, sans temporaire laissé
        assert_eq!(
            std::fs::read_to_string(abime.join("monde.json")).unwrap(),
            meta_json("Abime")
        );
        assert!(!abime.join("monde.json.tmp").exists());
        let journal = std::fs::read_to_string(d.0.join("plantage.log")).unwrap_or_default();
        assert!(
            journal.contains("« Abime » récupéré depuis monde.json.bak"),
            "{journal}"
        );
        assert!(journal.contains("monde illisible ignoré"), "{journal}");
        assert!(!journal.contains("vide"), "{journal}");
        // une seconde lecture ne récupère plus rien : la copie saine est en place
        assert_eq!(journal.matches("récupéré depuis").count(), 1);
        assert_eq!(list_worlds_dans(&d.0).len(), 2);
        let apres = std::fs::read_to_string(d.0.join("plantage.log")).unwrap_or_default();
        assert_eq!(apres.matches("récupéré depuis").count(), 1);
    }

    #[test]
    fn journees_plus_courtes_accelerent_le_temps() {
        assert_eq!(avance_temps(false), 1.0);
        assert!((0.5 * avance_temps(true) - 0.7).abs() < 1e-9);
    }

    fn partie_essai(d: &Dossier, nom: &str) -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        Game::open(Some(d.0.join(nom)), meta, 1)
    }

    fn attendre_colonne(g: &mut Game, x: i32, z: i32) {
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !g.world.loaded(x, z) && std::time::Instant::now() < fin {
            g.world.stream(x as f32 + 0.5, z as f32 + 0.5);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(g.world.loaded(x, z), "colonne ({x}, {z}) non chargée");
    }

    #[test]
    fn stats_sim_comptent_tick_etat_et_sauvegarde() {
        let d = Dossier::neuf("stats");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        g.stats.reinitialiser();
        g.etat_reseau();
        g.save();
        g.update(None, DT, 1.0);
        let r = g.stats.resume();
        assert_eq!(r.etat_nb, 1, "construction d'instantané comptée");
        assert_eq!(r.sauvegarde_nb, 1, "sauvegarde comptée");
        assert_eq!(r.pas_nb, 1, "appel de update compté");
        assert_eq!(r.ticks, 1, "en solo, update compte comme tick");
        assert_eq!(r.joueurs, 1);
        assert!(r.chunks >= 1, "colonnes chargées relevées");
        assert!(r.tick_max_us > 0 || r.tick_moy_us >= 0.0);
        assert_eq!(r.tick_p50_us, None, "un seul tick : pas de percentile");
        g.stats.reinitialiser();
        assert_eq!(g.stats.resume().ticks, 0);
    }

    fn base_naturelle(g: &Game, x: i32, y: i32, z: i32) -> u16 {
        let (base, _) = g.world.gen.column(x >> 5, z >> 5);
        let bi = (y as usize) * (CS * CS) as usize
            + ((z & 31) as usize) * CS as usize
            + (x & 31) as usize;
        base[bi]
    }

    /// Valeur différente de `valeur` (ROCHE ou TERRE).
    fn autre_bloc(valeur: u16) -> u16 {
        if valeur == ROCHE as u16 {
            TERRE as u16
        } else {
            ROCHE as u16
        }
    }

    /// Valeur différente de `a` et de `b`.
    fn troisieme_bloc(a: u16, b: u16) -> u16 {
        [ROCHE, TERRE, HERBE, VERRE]
            .into_iter()
            .map(|v| v as u16)
            .find(|&v| v != a && v != b)
            .unwrap()
    }

    fn memes_blocs(a: &[BlocReseau], b: &[BlocReseau]) -> bool {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(p, q)| p.x == q.x && p.y == q.y && p.z == q.z && p.s == q.s)
    }

    /// Compare le registre à la méthode de référence (balayage complet) et au monde.
    fn verifier_blocs_modifies(g: &Game, attendu: usize) -> Vec<BlocReseau> {
        let nouveau = g.blocs_modifies();
        let reference = g.blocs_modifies_reference();
        assert!(
            memes_blocs(&nouveau, &reference),
            "registre et balayage complet doivent donner la même liste, dans le même ordre"
        );
        assert_eq!(nouveau.len(), attendu, "nombre de blocs modifiés");
        assert_eq!(
            g.world.diff_entrees(),
            attendu,
            "le registre contient exactement les positions émises"
        );
        for b in &nouveau {
            assert_eq!(
                g.world.get(b.x, b.y, b.z),
                b.s,
                "le bloc émis est le bloc du monde"
            );
        }
        nouveau
    }

    /// Attend que les colonnes utiles soient prêtes (éclairées) autour du joueur.
    fn attendre_colonnes(g: &mut Game, colonnes: &[(i32, i32)]) {
        for &(cx, cz) in colonnes {
            attendre_colonne(g, cx * CS + 1, cz * CS + 1);
        }
    }

    #[test]
    fn registre_des_blocs_modifies_cas_simples() {
        let d = Dossier::neuf("registre-simple");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        assert!(
            g.blocs_modifies().is_empty(),
            "aucune modification au départ"
        );
        verifier_blocs_modifies(&g, 0);

        // un seul bloc modifié
        let (x, y, z) = (10, 60, 12);
        let naturel = base_naturelle(&g, x, y, z);
        let v1 = autre_bloc(naturel);
        g.world.set(x, y, z, v1);
        let liste = verifier_blocs_modifies(&g, 1);
        assert!(
            memes_blocs(&liste, &[BlocReseau { x, y, z, s: v1 }]),
            "un bloc modifié doit être émis une fois avec sa valeur"
        );
        assert_ne!(v1, naturel);

        // même valeur réécrite : aucun changement
        g.world.set(x, y, z, v1);
        verifier_blocs_modifies(&g, 1);

        // modifications répétées du même emplacement (v2 diffère de la nature et de v1)
        let v2 = troisieme_bloc(naturel, v1);
        g.world.set(x, y, z, v2);
        let liste = verifier_blocs_modifies(&g, 1);
        assert_eq!(liste[0].s, v2);
        g.world.set(x, y, z, v1);
        verifier_blocs_modifies(&g, 1);

        // un second bloc reste présent quand le premier revient à l'état naturel
        let (x2, y2, z2) = (11, 62, 12);
        let nat2 = base_naturelle(&g, x2, y2, z2);
        let s2 = autre_bloc(nat2);
        g.world.set(x2, y2, z2, s2);
        verifier_blocs_modifies(&g, 2);
        g.world.set(x, y, z, naturel);
        let liste = verifier_blocs_modifies(&g, 1);
        assert!(
            memes_blocs(
                &liste,
                &[BlocReseau {
                    x: x2,
                    y: y2,
                    z: z2,
                    s: s2
                }]
            ),
            "seul le bloc encore modifié doit rester"
        );
        assert_eq!(g.world.get(x, y, z), naturel);

        // tout revient à l'état naturel : plus rien à envoyer
        g.world.set(x2, y2, z2, nat2);
        assert!(g.blocs_modifies().is_empty());
        verifier_blocs_modifies(&g, 0);
        assert_eq!(g.world.get(x2, y2, z2), nat2);
    }

    #[test]
    fn registre_des_blocs_modifies_plusieurs_colonnes() {
        let d = Dossier::neuf("registre-colonnes");
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(Some(d.0.join("monde")), meta, 1);
        let (cx, cz) = (8 >> 5, 8 >> 5);
        attendre_colonnes(
            &mut g,
            &[
                (cx, cz),
                (cx - 1, cz),
                (cx + 1, cz),
                (cx, cz - 1),
                (cx, cz + 1),
            ],
        );
        let mut poses = Vec::new();
        for (n, (dx, dz)) in [(-1, 0), (1, 0), (0, -1), (0, 1)].into_iter().enumerate() {
            let (base, _) = g.world.gen.column(cx + dx, cz + dz);
            for (j, &y) in [35, 70, 105, 150, 220].iter().enumerate() {
                let xl = (2 + n as i32 * 3 + j as i32 * 2) % 32;
                let zl = (5 + n as i32 + j as i32 * 4) % 32;
                let x = (cx + dx) * CS + xl;
                let z = (cz + dz) * CS + zl;
                let naturel =
                    base[y as usize * (CS * CS) as usize + zl as usize * CS as usize + xl as usize];
                let s = autre_bloc(naturel);
                g.world.set(x, y, z, s);
                poses.push(BlocReseau { x, y, z, s });
            }
        }
        let liste = verifier_blocs_modifies(&g, poses.len());
        for p in &poses {
            assert_eq!(
                liste
                    .iter()
                    .filter(|b| b.x == p.x && b.y == p.y && b.z == p.z)
                    .count(),
                1,
                "chaque bloc posé est émis exactement une fois"
            );
            assert!(liste
                .iter()
                .any(|b| b.x == p.x && b.y == p.y && b.z == p.z && b.s == p.s));
        }
        // la liste suit l'ordre du balayage : colonnes, puis y, puis z, puis x
        for w in liste.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            let ka = (a.x >> 5, a.z >> 5);
            let kb = (b.x >> 5, b.z >> 5);
            if ka == kb {
                let ia = (a.y, a.z & 31, a.x & 31);
                let ib = (b.y, b.z & 31, b.x & 31);
                assert!(ia < ib, "ordre y, z, x attendu dans une colonne");
            }
        }
        assert!(g.world.diff_octets() >= poses.len() * std::mem::size_of::<(u32, u16)>());
    }

    #[test]
    fn registre_des_blocs_modifies_survit_au_dechargement_et_a_la_sauvegarde() {
        let d = Dossier::neuf("registre-reload");
        let meta = || Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(Some(d.0.join("monde")), meta(), 1);
        attendre_colonnes(&mut g, &[(0, 0), (1, 0)]);
        let mut poses = Vec::new();
        for (k, &(cx, cz, y)) in [(0, 0, 60), (0, 0, 61), (0, 0, 190), (1, 0, 60), (1, 0, 61)]
            .iter()
            .enumerate()
        {
            let x = cx * CS + 4 + k as i32;
            let z = cz * CS + 6;
            let naturel = base_naturelle(&g, x, y, z);
            let s = autre_bloc(naturel);
            g.world.set(x, y, z, s);
            poses.push((x, y, z, s));
        }
        // modification répétée puis retour à la nature : rien à sauvegarder pour ce bloc
        let (xr, yr, zr) = (8, 62, 8);
        let nat_r = base_naturelle(&g, xr, yr, zr);
        g.world.set(xr, yr, zr, autre_bloc(nat_r));
        g.world.set(xr, yr, zr, nat_r);
        let attendu = verifier_blocs_modifies(&g, poses.len());

        // éloignement : les colonnes modifiées sont déchargées, passent par le Store en mémoire
        let ici = g.pl.pos;
        g.pl.pos.x += 32.0 * 10.0;
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while g.world.cols.contains_key(&(0, 0)) && std::time::Instant::now() < fin {
            g.world.stream(g.pl.pos.x as f32, g.pl.pos.z as f32);
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(
            !g.world.cols.contains_key(&(0, 0)) && !g.world.cols.contains_key(&(1, 0)),
            "les colonnes modifiées doivent être déchargées après éloignement"
        );
        assert_eq!(
            g.world.diff_entrees(),
            0,
            "aucune colonne modifiée chargée ici"
        );
        g.pl.pos = ici;
        attendre_colonnes(&mut g, &[(0, 0), (1, 0)]);
        let relu = verifier_blocs_modifies(&g, poses.len());
        assert!(
            memes_blocs(&relu, &attendu),
            "le registre reconstruit depuis la mémoire du Store est identique"
        );
        assert_eq!(g.world.get(xr, yr, zr), nat_r);

        // sauvegarde sur disque, nouvelle partie, rechargement depuis les fichiers
        g.save();
        drop(g);
        let mut g2 = Game::open(Some(d.0.join("monde")), meta(), 1);
        attendre_colonnes(&mut g2, &[(0, 0), (1, 0)]);
        let relu2 = verifier_blocs_modifies(&g2, poses.len());
        assert!(
            memes_blocs(&relu2, &attendu),
            "le registre reconstruit depuis les fichiers est identique"
        );
        for &(x, y, z, s) in &poses {
            assert_eq!(g2.world.get(x, y, z), s);
        }
        assert_eq!(g2.world.get(xr, yr, zr), nat_r);
    }

    #[test]
    fn registre_des_blocs_modifies_grande_colonne() {
        let d = Dossier::neuf("registre-grand");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        let (cx, cz) = (0, 0);
        let (base, _) = g.world.gen.column(cx, cz);
        let mut n = 0usize;
        for k in 0..10_000usize {
            let xl = (k % 25) as i32;
            let zl = ((k / 25) % 10) as i32;
            let y = 40 + (k / 250) as i32;
            let x = cx * CS + xl;
            let z = cz * CS + zl;
            let naturel =
                base[y as usize * (CS * CS) as usize + zl as usize * CS as usize + xl as usize];
            let s = autre_bloc(naturel);
            g.world.set(x, y, z, s);
            n += 1;
        }
        assert_eq!(n, 10_000);
        verifier_blocs_modifies(&g, 10_000);
        let octets = g.world.diff_octets();
        assert!(
            (10_000 * 8..=10_000 * 8 * 2).contains(&octets),
            "mémoire du registre pour 10 000 blocs : {octets} octets"
        );
        assert!(octets < 262_144 * 8, "une colonne ne dépasse pas sa borne");
    }

    #[test]
    fn registre_des_blocs_modifies_accueil_multijoueur() {
        let d = Dossier::neuf("registre-accueil");
        let mut hote = partie_essai(&d, "monde");
        attendre_colonne(&mut hote, 8, 8);
        let (x1, y1, z1) = (6, 58, 6);
        let nat1 = base_naturelle(&hote, x1, y1, z1);
        let s1 = autre_bloc(nat1);
        let s1b = troisieme_bloc(nat1, s1);
        hote.world.set(x1, y1, z1, s1);
        hote.world.set(x1, y1, z1, s1b);
        let (x2, y2, z2) = (7, 59, 6);
        let nat2 = base_naturelle(&hote, x2, y2, z2);
        let s2 = autre_bloc(nat2);
        hote.world.set(x2, y2, z2, s2);
        let (x3, y3, z3) = (8, 60, 6);
        let nat3 = base_naturelle(&hote, x3, y3, z3);
        hote.world.set(x3, y3, z3, autre_bloc(nat3));
        hote.world.set(x3, y3, z3, nat3);
        let modifs = verifier_blocs_modifies(&hote, 2);

        // message d'accueil comme App::reseau_evenements::Bienvenue, aller-retour JSON
        let msg = crate::reseau::MessageHote::Bienvenue {
            id: 1,
            meta: Box::new(hote.meta.clone()),
            modifs: modifs.clone(),
            temps: hote.time,
            proto: crate::reseau::VERSION_PROTOCOLE,
        };
        let octets = serde_json::to_vec(&msg).unwrap();
        let relu: crate::reseau::MessageHote = serde_json::from_slice(&octets).unwrap();
        let crate::reseau::MessageHote::Bienvenue {
            meta,
            modifs: recus,
            ..
        } = relu
        else {
            panic!("message d'accueil attendu");
        };
        // invité : les blocs arrivent avant que la colonne soit prête, ils attendent
        let mut invite = Game::open(None, *meta, 1);
        for b in recus {
            invite.recevoir_bloc(b);
        }
        attendre_colonne(&mut invite, 8, 8);
        invite.appliquer_blocs_attente();
        assert_eq!(invite.world.get(x1, y1, z1), s1b);
        assert_eq!(invite.world.get(x2, y2, z2), s2);
        assert_eq!(invite.world.get(x3, y3, z3), nat3);
        let vu = verifier_blocs_modifies(&invite, 2);
        assert!(
            memes_blocs(&vu, &modifs),
            "l'invité voit les mêmes modifications que l'hôte"
        );
    }

    fn etat_avec_coffre(seq: u32, pc: IVec3, coffre: Vec<Stack>) -> EtatLocalInvite {
        EtatLocalInvite {
            seq,
            inv: vec![Stack::new(items::BAIES, 5)],
            equipped: Default::default(),
            open: PanneauReseau::Coffre(pc.into()),
            conteneur: Some(ConteneurReseau {
                pos: pc.into(),
                coffre: Some(coffre),
                fourneau: None,
            }),
        }
    }

    #[test]
    fn etat_local_invite_est_valide_par_l_hote() {
        let d = Dossier::neuf("reseau");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        g.assurer_joueur(1);
        g.joueurs[1].pl.pos = DVec3::new(8.5, 100.0, 10.5);
        // --- coffre
        let pc = IVec3::new(8, 100, 8);
        g.world.set(pc.x, pc.y, pc.z, COFFRE as u16);
        g.chests.insert(key(pc), vec![Stack::default(); 27]);
        g.joueurs[1].open = Some(Open::Chest(pc));
        let etat = etat_avec_coffre(1, pc, vec![Stack::new(PL_AUBIER as u16, 7)]);
        g.appliquer_etat_local(1, &etat);
        assert_eq!(g.seqs_invites[1], 1);
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 5));
        let ch = g.chests.get(&key(pc)).unwrap();
        assert_eq!((ch.len(), ch[0]), (27, Stack::new(PL_AUBIER as u16, 7)));
        // objet inconnu dans le coffre : message ignoré
        let bad = etat_avec_coffre(2, pc, vec![Stack::new(999, 1)]);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "objet inconnu refusé");
        assert_eq!(g.chests.get(&key(pc)).unwrap()[0].n, 7);
        // pile trop grande : refusée
        let bad = etat_avec_coffre(2, pc, vec![Stack::new(PL_AUBIER as u16, 99)]);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "pile trop grande refusée");
        // coffre que l'hôte n'a pas ouvert pour ce joueur : refusé
        let pc2 = IVec3::new(6, 100, 8);
        g.world.set(pc2.x, pc2.y, pc2.z, COFFRE as u16);
        g.chests.insert(key(pc2), vec![Stack::default(); 27]);
        let bad = etat_avec_coffre(2, pc2, vec![Stack::new(PL_AUBIER as u16, 1)]);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "coffre non ouvert par l'hôte refusé");
        assert!(g.chests.get(&key(pc2)).unwrap().iter().all(|s| s.empty()));
        // coffre sur un bloc qui n'en est pas un : refusé
        let pc3 = IVec3::new(7, 100, 7);
        g.chests.insert(key(pc3), vec![Stack::default(); 27]);
        g.joueurs[1].open = Some(Open::Chest(pc3));
        let bad = etat_avec_coffre(2, pc3, vec![Stack::new(PL_AUBIER as u16, 1)]);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "bloc absent refusé");
        // coffre trop loin : refusé
        g.joueurs[1].open = Some(Open::Chest(pc));
        let pcloin = IVec3::new(8, 100, 24);
        g.world.set(pcloin.x, pcloin.y, pcloin.z, COFFRE as u16);
        g.chests.insert(key(pcloin), vec![Stack::default(); 27]);
        g.joueurs[1].open = Some(Open::Chest(pcloin));
        let bad = etat_avec_coffre(2, pcloin, vec![Stack::new(PL_AUBIER as u16, 1)]);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "coffre hors de portée refusé");
        // sac avec un objet inconnu : refusé
        g.joueurs[1].open = Some(Open::Chest(pc));
        let mut bad = etat_avec_coffre(2, pc, vec![Stack::new(PL_AUBIER as u16, 1)]);
        bad.inv = vec![Stack::new(5000, 1)];
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "sac invalide refusé");
        // équipement incohérent : refusé
        let mut bad = etat_avec_coffre(2, pc, vec![Stack::new(PL_AUBIER as u16, 1)]);
        bad.equipped[0] = Stack::new(items::BAIES, 1);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 1, "manteau invalide refusé");
        // fermeture propre
        let ferme = EtatLocalInvite {
            seq: 2,
            inv: vec![
                Stack::new(items::BAIES, 5),
                Stack::new(PL_AUBIER as u16, 12),
            ],
            equipped: Default::default(),
            open: PanneauReseau::Aucun,
            conteneur: None,
        };
        g.appliquer_etat_local(1, &ferme);
        assert_eq!(g.seqs_invites[1], 2);
        assert!(g.joueurs[1].open.is_none());
        // --- fourneau : piles acceptées, minuteries de l'hôte conservées
        let pf = IVec3::new(8, 100, 10);
        g.world.set(pf.x, pf.y, pf.z, FOURNEAU as u16);
        g.furnaces.insert(
            key(pf),
            Furnace {
                s: [
                    Stack::new(items::CUIVRE_BRUT, 2),
                    Stack::new(items::HOUILLE, 1),
                    Stack::default(),
                ],
                burn: 12.0,
                burn_max: 40.0,
                cook: 2.0,
            },
        );
        g.joueurs[1].open = Some(Open::Furnace(pf));
        let etat = EtatLocalInvite {
            seq: 3,
            inv: vec![],
            equipped: Default::default(),
            open: PanneauReseau::Fourneau(pf.into()),
            conteneur: Some(ConteneurReseau {
                pos: pf.into(),
                coffre: None,
                fourneau: Some(Furnace {
                    s: [
                        Stack::new(items::CUIVRE_BRUT, 1),
                        Stack::new(items::HOUILLE, 3),
                        Stack::new(items::L_CUIVRE, 2),
                    ],
                    burn: 99999.0,
                    burn_max: 99999.0,
                    cook: COOK,
                }),
            }),
        };
        g.appliquer_etat_local(1, &etat);
        let f = g.furnaces.get(&key(pf)).unwrap();
        assert_eq!((f.s[0].n, f.s[1].n, f.s[2].id), (1, 3, items::L_CUIVRE));
        assert_eq!((f.burn, f.burn_max, f.cook), (12.0, 40.0, 2.0));
        let mut bad = etat.clone();
        bad.seq = 4;
        bad.conteneur.as_mut().unwrap().fourneau.as_mut().unwrap().s[2] =
            Stack::new(items::L_CUIVRE, 65);
        g.appliquer_etat_local(1, &bad);
        assert_eq!(g.seqs_invites[1], 3, "pile de sortie invalide refusée");
    }

    #[test]
    fn etat_local_borne_taille_sequence_et_panneau() {
        let d = Dossier::neuf("reseau-bornes");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        g.assurer_joueur(1);
        g.joueurs[1].pl.pos = DVec3::new(8.5, 100.0, 10.5);
        let base = EtatLocalInvite {
            seq: 1,
            inv: vec![Stack::new(items::BAIES, 2)],
            equipped: Default::default(),
            open: PanneauReseau::Aucun,
            conteneur: None,
        };
        g.appliquer_etat_local(1, &base);
        assert_eq!(g.seqs_invites[1], 1);
        // doublon : refusé même avec un contenu différent
        let mut doublon = base.clone();
        doublon.inv = vec![Stack::new(items::BAIES, 9)];
        g.appliquer_etat_local(1, &doublon);
        assert_eq!(g.seqs_invites[1], 1);
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 2));
        // plus de 36 piles : refusé
        let mut trop = base.clone();
        trop.seq = 2;
        trop.inv = vec![Stack::default(); 37];
        g.appliquer_etat_local(1, &trop);
        assert_eq!(g.seqs_invites[1], 1, "sac de plus de 36 cases refusé");
        // panneau de coffre sans bloc réel ni conteneur : refusé
        let mut mauvais = base.clone();
        mauvais.seq = 2;
        mauvais.open = PanneauReseau::Coffre([40, 100, 40]);
        g.appliquer_etat_local(1, &mauvais);
        assert_eq!(g.seqs_invites[1], 1, "panneau sans bloc refusé");
        assert!(g.joueurs[1].open.is_none());
        // coffre réel mais hors de portée, sans conteneur : refusé
        let pcloin = IVec3::new(8, 100, 20);
        g.world.set(pcloin.x, pcloin.y, pcloin.z, COFFRE as u16);
        let mut loin = base.clone();
        loin.seq = 2;
        loin.open = PanneauReseau::Coffre(pcloin.into());
        g.appliquer_etat_local(1, &loin);
        assert_eq!(g.seqs_invites[1], 1, "panneau hors portée refusé");
        assert!(g.joueurs[1].open.is_none());
        // coffre réel et proche, sans conteneur : ouverture acceptée
        let pc = IVec3::new(8, 100, 8);
        g.world.set(pc.x, pc.y, pc.z, COFFRE as u16);
        let mut bon = base.clone();
        bon.seq = 2;
        bon.open = PanneauReseau::Coffre(pc.into());
        g.appliquer_etat_local(1, &bon);
        assert_eq!(g.seqs_invites[1], 2);
        assert!(matches!(g.joueurs[1].open, Some(Open::Chest(p)) if p == pc));
        // fermeture
        let mut ferme = base.clone();
        ferme.seq = 3;
        ferme.inv = vec![];
        g.appliquer_etat_local(1, &ferme);
        assert!(g.joueurs[1].open.is_none());
        // passage u32::MAX -> 0 accepté, ancien numéro refusé ensuite
        g.seqs_invites[1] = u32::MAX;
        let mut suite = base.clone();
        suite.seq = 0;
        suite.inv = vec![Stack::new(items::BAIES, 3)];
        g.appliquer_etat_local(1, &suite);
        assert_eq!(g.seqs_invites[1], 0);
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 3));
        let mut ancien = suite.clone();
        ancien.seq = u32::MAX;
        ancien.inv = vec![Stack::new(items::BAIES, 7)];
        g.appliquer_etat_local(1, &ancien);
        assert_eq!(g.seqs_invites[1], 0);
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 3));
    }

    #[test]
    fn instantane_borne_et_filtre_les_donnees_invalides() {
        let d = Dossier::neuf("sync-bornes");
        let mut g = partie_essai(&d, "hote");
        g.role = RoleJeu::Invite;
        g.local = 1;
        g.assurer_joueur(1);
        g.assurer_joueur(2);
        g.assurer_joueur(3);
        g.joueurs[1].pl.pos = DVec3::new(1.0, 2.0, 3.0);
        g.joueurs[1].pl.yaw = 0.25;
        g.joueurs[1].hp = 20.0;
        g.joueurs[2].pl.pos = DVec3::new(4.0, 5.0, 6.0);
        g.time = 12.0;
        g.evenements.clear();
        for _ in 0..3 {
            g.nefs.push(crate::nef::Nef::load(&Default::default()));
        }
        let nef0_avant = g.nefs[0].pos;
        let nef2_avant = g.nefs[2].pos;
        let joueur = |id: u8, pos: [f64; 3]| EtatJoueur {
            open: PanneauReseau::Aucun,
            seq_invite: 0,
            id,
            pos,
            prev: pos,
            yaw: 0.0,
            pitch: 0.0,
            sel: 0,
            hp: 20.0,
            food: 20.0,
            air: 10.0,
            lit: true,
            inv: vec![],
            equipped: [Stack::default(); 2],
            swing: 0.0,
            sneak: 0.0,
            tenue: 0,
            bord: None,
            mort: String::new(),
        };
        let mut local = joueur(1, [1.5, 2.0, 3.5]);
        local.yaw = f32::INFINITY;
        local.pitch = 99.0;
        local.sel = 200;
        local.hp = f32::NAN;
        local.food = f32::INFINITY;
        local.air = -5.0;
        local.swing = f32::NAN;
        local.sneak = 7.0;
        local.tenue = 5000;
        local.inv = vec![Stack::new(999, 1), Stack::new(items::BAIES, 2)];
        local.equipped = [Stack::new(items::MANTEAU_F, 1), Stack::new(999, 1)];
        local.bord = Some(99);
        local.mort = "x\u{0007}".into();
        let mut mauvais = joueur(2, [f64::NAN, 0.0, 0.0]);
        mauvais.hp = 1.0;
        let mut borne = joueur(3, [1.0e9, -1.0e9, 0.0]);
        borne.yaw = 9.0;
        let etat = EtatReseau {
            temps: f64::NAN,
            joueurs: vec![local, mauvais, borne, joueur(200, [1.0, 2.0, 3.0])],
            levi_vies: [f32::NAN, -5.0, 99.0, f32::INFINITY, 3.0],
            conteneurs: vec![
                ConteneurReseau {
                    pos: [8, 100, 8],
                    coffre: Some(vec![Stack::new(999, 1)]),
                    fourneau: None,
                },
                ConteneurReseau {
                    pos: [8, 100, 9],
                    coffre: Some(vec![Stack::new(items::BAIES, 4)]),
                    fourneau: None,
                },
            ],
            nefs: vec![
                NefReseau {
                    pos: [f64::NAN, 0.0, 0.0],
                    prev: [0.0; 3],
                    turn: 0.0,
                },
                NefReseau {
                    pos: [5.0, 6.0, 7.0],
                    prev: [4.0, 5.0, 6.0],
                    turn: 12.0,
                },
                NefReseau {
                    pos: [8.0, 9.0, 10.0],
                    prev: [7.0, 8.0, 9.0],
                    turn: f32::INFINITY,
                },
            ],
            celestes: vec![
                ([f64::NAN, 0.0, 0.0], 0.0, 1.0),
                ([1.0, 2.0, 3.0], f64::INFINITY, 1.0),
                ([4.0, 5.0, 6.0], 7.0, 8.0),
            ],
            cadres: vec![
                ([1, 2, 3], "ok\u{0007}.png".into()),
                ([1, 2, 3], "x".repeat(300)),
            ],
            equerres: vec![[7, 8, 9]; 200],
            braises: vec![([1, 2, 3], f32::NAN), ([1, 2, 3], 700.0), ([1, 2, 4], 5.0)],
            sons: vec![
                (Sfx::Lamp, Some([f64::NAN, 0.0, 0.0]), 1.0),
                (Sfx::Lamp, None, 1.0),
            ],
            ..Default::default()
        };
        g.appliquer_etat(&etat);
        assert_eq!(g.time, 12.0, "temps non fini ignoré");
        assert_eq!(g.meta.levi, [0.0, 0.0, 99.0, 0.0, 3.0]);
        assert!(g.joueurs.len() <= 16, "identifiants hors table ignorés");
        let j = &g.joueurs[1];
        assert_eq!(j.pl.pos, DVec3::new(1.5, 2.0, 3.5));
        assert_eq!(j.pl.yaw, 0.25, "angle non fini : ancienne valeur gardée");
        assert_eq!(j.pl.pitch, 1.553);
        assert_eq!(j.sel, 8);
        assert_eq!(j.hp, 20.0);
        assert_eq!(j.food, 20.0);
        assert_eq!(j.air, 0.0);
        assert_eq!(j.swing, 0.0);
        assert_eq!(j.pl.sneak, 1.0);
        assert_eq!(j.last_item, 0);
        assert_eq!(j.inv[0], Stack::default());
        assert_eq!(j.inv[1], Stack::new(items::BAIES, 2));
        assert_eq!(j.equipped[0], Stack::new(items::MANTEAU_F, 1));
        assert_eq!(j.equipped[1], Stack::default());
        assert_eq!(j.bord, None);
        assert_eq!(j.death, "x");
        let j2 = &g.joueurs[2];
        assert_eq!(j2.pl.pos, DVec3::new(4.0, 5.0, 6.0));
        assert_eq!(j2.hp, 20.0);
        let j3 = &g.joueurs[3];
        assert_eq!(j3.pl.pos, DVec3::new(1.0e7, -1.0e7, 0.0));
        assert!(j3.pl.yaw >= 0.0 && j3.pl.yaw < std::f32::consts::TAU);
        assert_eq!(g.chests.len(), 1, "conteneur invalide ignoré");
        assert_eq!(g.chests.get(&key(IVec3::new(8, 100, 9))).unwrap().len(), 27);
        assert_eq!(g.evenements.len(), 1, "son sans position valide ignoré");
        assert_eq!(
            g.nefs[0].pos, nef0_avant,
            "néf à position non finie ignorée"
        );
        assert!((g.nefs[1].pos - DVec3::new(5.0, 6.0, 7.0)).length() < 0.01);
        assert_eq!(g.nefs[1].turn, 12.0);
        assert_eq!(
            g.nefs[2].pos, nef2_avant,
            "néf à rotation non finie ignorée"
        );
        assert_eq!(g.meta.celestes, vec![([4.0, 5.0, 6.0], 7.0, 8.0)]);
        assert_eq!(g.meta.cadres.len(), 2);
        assert_eq!(g.meta.cadres[0].1, "ok.png");
        assert_eq!(g.meta.cadres[1].1.len(), 256);
        assert_eq!(g.meta.equerres.len(), 128);
        assert_eq!(g.meta.braises, vec![([1, 2, 3], 600.0), ([1, 2, 4], 5.0)]);
    }

    #[test]
    fn instantane_ack_local_circulaire() {
        let d = Dossier::neuf("ack-circulaire");
        let mut g = partie_essai(&d, "hote");
        g.role = RoleJeu::Invite;
        g.local = 1;
        g.assurer_joueur(1);
        g.joueurs[1].sel = 0;
        g.joueurs[1].inv = vec![Stack::default(); 36];
        g.seq_invite_local = u32::MAX;
        let mut ej = EtatJoueur {
            open: PanneauReseau::Aucun,
            seq_invite: 0,
            id: 1,
            pos: [8.0, 100.0, 8.0],
            prev: [8.0, 100.0, 8.0],
            yaw: 0.0,
            pitch: 0.0,
            sel: 5,
            hp: 20.0,
            food: 20.0,
            air: 10.0,
            lit: true,
            inv: vec![Stack::new(items::BAIES, 4)],
            equipped: [Stack::default(); 2],
            swing: 0.0,
            sneak: 0.0,
            tenue: 0,
            bord: None,
            mort: String::new(),
        };
        let etat = EtatReseau {
            joueurs: vec![ej.clone()],
            ..Default::default()
        };
        g.appliquer_etat(&etat);
        assert_eq!(g.joueurs[1].sel, 5, "ack 0 après u32::MAX accepté");
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 4));
        // ack plus ancien que le dernier envoi local (u32::MAX - 1) : ignoré
        ej.seq_invite = u32::MAX - 1;
        ej.sel = 7;
        ej.inv = vec![Stack::new(items::BAIES, 9)];
        g.appliquer_etat(&EtatReseau {
            joueurs: vec![ej],
            ..Default::default()
        });
        assert_eq!(g.joueurs[1].sel, 5, "ack ancien refusé");
        assert_eq!(g.joueurs[1].inv[0], Stack::new(items::BAIES, 4));
    }

    #[test]
    fn recevoir_etat_ignore_obsolete_et_doublon() {
        let d = Dossier::neuf("recevoir-etat");
        let mut g = partie_essai(&d, "monde");
        g.role = RoleJeu::Invite;
        g.local = 1;
        g.assurer_joueur(1);
        let etat = |tick: u32, temps: f64| EtatReseau {
            tick,
            temps,
            ..Default::default()
        };
        assert!(
            g.recevoir_etat(&etat(10, 10.0)),
            "premier instantané accepté"
        );
        assert_eq!(g.time, 10.0);
        assert!(!g.recevoir_etat(&etat(10, 99.0)), "doublon refusé");
        assert_eq!(g.time, 10.0, "un doublon n'écrase pas l'état");
        assert!(!g.recevoir_etat(&etat(9, 9.0)), "instantané ancien refusé");
        assert_eq!(g.time, 10.0, "un ancien état ne fait pas reculer le temps");
        assert!(g.recevoir_etat(&etat(11, 11.0)), "tick plus récent accepté");
        assert_eq!(g.time, 11.0);
        // passage u32::MAX -> 0 : comparaison circulaire
        g.dernier_tick_etat = Some(u32::MAX - 1);
        assert!(g.recevoir_etat(&etat(u32::MAX, 12.0)));
        assert!(g.recevoir_etat(&etat(0, 13.0)));
        assert!(!g.recevoir_etat(&etat(u32::MAX, 14.0)));
        assert_eq!(g.time, 13.0);
        // `appliquer_etat` reste l'application brute, sans filtre de tick
        g.appliquer_etat(&etat(5, 5.0));
        assert_eq!(g.time, 5.0);
    }

    #[test]
    fn instantanes_filtres_par_joueur_et_meme_tick() {
        let d = Dossier::neuf("snapshot-f5");
        let mut g = partie_essai(&d, "monde");
        for id in 1..=3 {
            g.assurer_joueur(id);
        }
        let pos = [
            DVec3::new(8.5, 100.0, 8.5),
            DVec3::new(1008.5, 100.0, 8.5),
            DVec3::new(8.5, 100.0, 1008.5),
            DVec3::new(-1000.0, 100.0, 8.5),
        ];
        for (i, p) in pos.iter().enumerate() {
            g.joueurs[i].pl.pos = *p;
            g.joueurs[i].pl.prev = *p;
        }
        // 20 créatures autour de chaque joueur (80 au total) et 10 objets au sol
        for p in &pos {
            for k in 0..20 {
                let a = k as f64 * 0.31;
                g.spawn(
                    crate::mobs::MOUTELLE,
                    *p + DVec3::new(a.cos() * 6.0, 0.0, a.sin() * 6.0),
                );
            }
            for k in 0..10 {
                g.spill(
                    *p + DVec3::new(k as f64 * 0.5, 0.0, 2.0),
                    Stack::new(items::BAIES, 1),
                );
            }
        }
        // conteneurs ouverts : coffre pour le joueur 1, fourneau pour le joueur 2
        let coffre = IVec3::new(1010, 100, 10);
        g.chests
            .insert(key(coffre), vec![Stack::new(items::BAIES, 4)]);
        g.joueurs[1].open = Some(Open::Chest(coffre));
        let four = IVec3::new(10, 100, 1010);
        g.furnaces.insert(key(four), Furnace::default());
        g.joueurs[2].open = Some(Open::Furnace(four));

        let complet = g.etat_reseau();
        assert_eq!(
            complet.mobs.len(),
            64,
            "instantané complet : 64 créatures au plus"
        );
        assert_eq!(
            complet.drops.len(),
            40,
            "instantané complet : objets proches d'un joueur actif"
        );
        assert_eq!(
            complet.conteneurs.len(),
            2,
            "instantané complet : conteneurs de tous les joueurs"
        );

        // un état par invité, même tick
        let avant = g.tick_reseau;
        let par_joueur = g.etats_reseau_pour(&[1, 2, 3]);
        assert_eq!(
            g.tick_reseau,
            avant.wrapping_add(1),
            "un seul tick par émission"
        );
        assert_eq!(par_joueur.len(), 3);
        for (id, etat) in &par_joueur {
            assert_eq!(etat.tick, g.tick_reseau, "même tick pour tous");
            assert_eq!(etat.joueurs.len(), 4, "tous les joueurs restent présents");
            let ici = pos[*id as usize];
            assert_eq!(etat.mobs.len(), 20, "20 créatures proches du joueur {id}");
            assert!(
                etat.mobs
                    .iter()
                    .all(|m| (DVec3::from(m.p) - ici).length() <= 90.0),
                "aucune créature lointaine pour le joueur {id}"
            );
            assert_eq!(etat.drops.len(), 10, "10 objets proches du joueur {id}");
            assert!(etat
                .drops
                .iter()
                .all(|d| (DVec3::from(d.p) - ici).length() < 48.0));
            // même format JSON que l'instantané complet (25 clés)
            let v = serde_json::to_value(etat).unwrap();
            assert_eq!(
                v.as_object().unwrap().len(),
                25,
                "format EtatReseau inchangé"
            );
        }
        assert_eq!(
            par_joueur[0].1.conteneurs.len(),
            1,
            "le joueur 1 ne reçoit que son coffre"
        );
        assert_eq!(par_joueur[0].1.conteneurs[0].pos, [1010, 100, 10]);
        assert!(par_joueur[0].1.conteneurs[0].coffre.is_some());
        assert_eq!(
            par_joueur[1].1.conteneurs.len(),
            1,
            "le joueur 2 ne reçoit que son fourneau"
        );
        assert_eq!(par_joueur[1].1.conteneurs[0].pos, [10, 100, 1010]);
        assert!(par_joueur[1].1.conteneurs[0].fourneau.is_some());
        assert!(
            par_joueur[2].1.conteneurs.is_empty(),
            "le joueur 3 n'a rien ouvert"
        );
        // un joueur inactif retombe sur le comportement complet (aucun filtre) :
        // les trois zones encore actives (3 × 20 créatures), joueur 1 retiré
        g.retirer_joueur_reseau(1);
        let inactif = g.etat_reseau_pour(1);
        assert_eq!(inactif.mobs.len(), 60);
        assert_eq!(
            inactif.conteneurs.len(),
            1,
            "seul le conteneur du joueur 2 reste ouvert"
        );
        // l'API unitaire par joueur filtre toujours pour un joueur actif
        let seul = g.etat_reseau_pour(2);
        assert_eq!(seul.mobs.len(), 20);
        assert_eq!(seul.conteneurs.len(), 1);
    }

    #[test]
    fn blocs_modifies_filtres_autour_d_une_position() {
        let d = Dossier::neuf("blocs-autour");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        let (cx, cz) = (8 >> 5, 8 >> 5);
        let (x, y, z) = (4, 100, 4);
        let avant = g.world.get(x, y, z);
        let nouveau = if avant == ROCHE as u16 {
            TERRE as u16
        } else {
            ROCHE as u16
        };
        g.world.set(x, y, z, nouveau);
        let proche = g.blocs_modifies_autour(DVec3::new(8.5, 100.0, 8.5), g.world.radius);
        assert!(
            proche
                .iter()
                .any(|b| (b.x, b.y, b.z, b.s) == (x, y, z, nouveau)),
            "le bloc modifié est dans le rayon du joueur"
        );
        let loin =
            g.blocs_modifies_autour(DVec3::new(8.5 + 32.0 * 64.0, 100.0, 8.5), g.world.radius);
        assert!(
            loin.is_empty(),
            "aucun bloc modifié autour d'une position lointaine"
        );
        let cols = g.colonnes_modifiees_autour(DVec3::new(8.5, 100.0, 8.5), g.world.radius);
        assert_eq!(cols.len(), 1, "une colonne modifiée autour du joueur");
        assert_eq!(cols[0].0, (cx, cz));
        assert_eq!(cols[0].1.len(), proche.len());
        assert_eq!(
            g.blocs_modifies().len(),
            proche.len(),
            "sans filtre, tous les blocs modifiés restent émis"
        );
        // rayon nul : seule la colonne exacte du joueur
        let exact = g.colonnes_modifiees_autour(DVec3::new(8.5, 100.0, 8.5), 0);
        assert_eq!(exact.len(), 1);
        let ailleurs = g.colonnes_modifiees_autour(DVec3::new(8.5 + 32.0, 100.0, 8.5), 0);
        assert!(ailleurs.is_empty());
    }

    #[test]
    fn recevoir_bloc_refuse_coordonnees_ou_etat_inconnus() {
        let d = Dossier::neuf("blocs-bornes");
        let mut g = partie_essai(&d, "monde");
        g.recevoir_bloc(BlocReseau {
            x: 1000,
            y: -1,
            z: 1000,
            s: ROCHE as u16,
        });
        g.recevoir_bloc(BlocReseau {
            x: 1000,
            y: H,
            z: 1000,
            s: ROCHE as u16,
        });
        g.recevoir_bloc(BlocReseau {
            x: 1000,
            y: 100,
            z: 1000,
            s: 250,
        });
        g.recevoir_bloc(BlocReseau {
            x: 1000,
            y: 100,
            z: 1000,
            s: 0x80FA,
        });
        assert!(g.blocs_attente.is_empty(), "blocs invalides ignorés");
        g.recevoir_bloc(BlocReseau {
            x: 1000,
            y: 100,
            z: 1000,
            s: ROCHE as u16,
        });
        assert_eq!(g.blocs_attente.len(), 1, "bloc valide mis en attente");
    }

    #[test]
    fn instantane_filtre_les_creatures_invalides() {
        let d = Dossier::neuf("mobs");
        let mut g = partie_essai(&d, "monde");
        let bon = crate::mobs::Mob::new(crate::mobs::MOUTELLE, DVec3::new(8.0, 100.0, 8.0), 0.4)
            .vers_reseau();
        let mut mauvais = bon.clone();
        mauvais.k = 250;
        let mut mauvais_pos = bon.clone();
        mauvais_pos.p[0] = f64::NAN;
        let mut variable = bon.clone();
        variable.var = 99;
        let etat = EtatReseau {
            mobs: vec![mauvais, mauvais_pos, variable],
            ..Default::default()
        };
        g.appliquer_etat(&etat);
        assert_eq!(g.mobs.len(), 1);
        assert_eq!(g.mobs[0].k, crate::mobs::MOUTELLE);
        assert!(g.mobs[0].var <= 2);
    }

    #[test]
    fn pvp_reglable_et_renaissance_des_invites() {
        let d = Dossier::neuf("pvp");
        let mut g = partie_essai(&d, "monde");
        attendre_colonne(&mut g, 8, 8);
        g.role = RoleJeu::Hote;
        g.assurer_joueur(1);
        g.noms.resize(2, String::new());
        g.noms[0] = "Rudy".into();
        g.noms[1] = "Ami".into();
        let pos = DVec3::new(8.5, 100.0, 8.5);
        let cible = DVec3::new(8.5, 100.0, 6.9);
        for (i, p) in [(0, pos), (1, cible)] {
            g.joueurs[i].pl.pos = p;
            g.joueurs[i].pl.prev = p;
        }
        g.local = 0;
        g.pl.yaw = 0.0;
        g.pl.pitch = 0.0;
        g.aim = None;
        assert_eq!(g.joueur_vise().map(|v| v.0), Some(1), "l'invité est visé");
        // PVP désactivé : aucun dégât
        g.meta.pvp = false;
        assert!(!g.blesser_joueur(1, 5.0, g.pl.eye(1.0)));
        assert_eq!(g.joueurs[1].hp, 20.0);
        // PVP activé : l'hôte blesse l'invité, puis le tue
        g.meta.pvp = true;
        assert!(g.blesser_joueur(1, 5.0, pos + DVec3::Y));
        assert_eq!(g.joueurs[1].hp, 15.0);
        assert!(g.joueurs[1].inv_t > 0.0, "répit après le coup");
        assert!(!g.blesser_joueur(1, 5.0, pos + DVec3::Y), "répit respecté");
        g.joueurs[1].inv_t = 0.0;
        g.joueurs[1].inv[0] = Stack::new(items::BAIES, 4);
        g.joueurs[1].hp = 2.0;
        assert!(g.blesser_joueur(1, 5.0, pos + DVec3::Y));
        assert_eq!(g.joueurs[1].hp, 0.0);
        assert_eq!(g.local, 0, "le joueur local de l'hôte ne change pas");
        assert!(g.joueurs[1].death.contains("autre joueur"));
        assert!(g
            .toast
            .iter()
            .any(|(t, _)| t.contains("Ami a été tué par Rudy")));
        assert!(
            g.drops.iter().any(|d| d.s.id == items::BAIES && d.s.n == 4),
            "le sac du mort tombe au sol"
        );
        // l'invité demande à renaître : l'hôte le replace au point de départ
        g.meta.spawn = [8.0, 100.0, 8.0];
        g.renaitre_joueur(1);
        assert_eq!(g.joueurs[1].hp, 20.0);
        assert!((g.joueurs[1].pl.pos - DVec3::from(g.meta.spawn)).length() < 0.01);
        assert_eq!(g.local, 0);
        // vivant : une seconde demande ne change rien
        g.joueurs[1].pl.pos = cible;
        g.renaitre_joueur(1);
        assert!((g.joueurs[1].pl.pos - cible).length() < 0.01);
    }

    #[test]
    fn instantane_synchronise_tout_le_monde() {
        let d = Dossier::neuf("sync");
        let mut g = partie_essai(&d, "hote");
        attendre_colonne(&mut g, 8, 8);
        g.role = RoleJeu::Hote;
        g.assurer_joueur(1);
        g.joueurs[1].pl.pos = DVec3::new(8.5, 100.0, 8.5);
        g.joueurs[1].bord = Some(0);
        g.joueurs[1].death = "Tué par un autre joueur.".into();
        let loin = DVec3::new(8.5, 100.2, 11.5);
        g.spill(loin, Stack::new(items::BAIES, 3));
        g.barques
            .push(crate::barque::Barque::new(DVec3::new(9.0, 64.0, 9.0), 0.5));
        g.levi = Some(crate::leviathan::Levi::new(
            DVec3::new(20.0, 105.0, 20.0),
            1.0,
        ));
        g.meta.levi = [3.0, 0.0, 26.0, 26.0, 26.0];
        g.darts.push(crate::mobs::Shot {
            p: DVec3::new(10.0, 101.0, 10.0),
            v: Vec3::new(1.0, 0.0, 0.0),
            life: 3.0,
        });
        g.meta.celestes.push(([8.5, 100.0, 8.5], g.time, 10.0));
        g.meta.cadres.push(([1, 2, 3], "photo.png".into()));
        g.meta.equerres.push([4, 5, 6]);
        g.meta.braises.push(([7, 8, 9], 12.0));
        g.meta.lieux.push(([10, 11, 12], 2));
        g.evenements.push(EvenementSimulation::son(
            Sfx::Lamp,
            Some(DVec3::new(8.5, 101.0, 8.5)),
            0.7,
        ));
        let etat = g.etat_reseau();
        let brut = serde_json::to_vec(&etat).unwrap();
        assert!(brut.len() < 60_000, "instantané {} octets", brut.len());
        let relu: EtatReseau = serde_json::from_slice(&brut).unwrap();
        // côté invité
        let mut s = partie_essai(&d, "invite");
        s.role = RoleJeu::Invite;
        s.local = 1;
        s.assurer_joueur(1);
        s.appliquer_etat(&relu);
        assert_eq!(s.drops.len(), 1);
        assert_eq!(s.drops[0].s, Stack::new(items::BAIES, 3));
        assert_eq!(s.barques.len(), 1);
        assert!((s.barques[0].p - DVec3::new(9.0, 64.0, 9.0)).length() < 0.01);
        assert!((s.barques[0].yaw - 0.5).abs() < 0.01);
        let l = s.levi.as_ref().expect("Léviathan reçu");
        assert!((l.p - DVec3::new(20.0, 105.0, 20.0)).length() < 0.05);
        assert!((l.seg(5) - l.p).length() > 5.0, "corps du Léviathan reçu");
        assert_eq!(s.meta.levi, [3.0, 0.0, 26.0, 26.0, 26.0]);
        assert_eq!(s.darts.len(), 1);
        assert_eq!(s.meta.celestes.len(), 1);
        assert_eq!(
            s.meta.cadres.first().map(|c| c.1.as_str()),
            Some("photo.png")
        );
        assert_eq!(s.meta.equerres, vec![[4, 5, 6]]);
        assert_eq!(s.meta.braises, vec![([7, 8, 9], 12.0)]);
        assert_eq!(s.meta.lieux, vec![([10, 11, 12], 2)]);
        assert!(s
            .evenements
            .iter()
            .any(|e| e.comme_son().is_some_and(|s| matches!(s.son, Sfx::Lamp))));
        assert_eq!(s.joueurs[1].bord, Some(0));
        assert_eq!(s.joueurs[1].death, "Tué par un autre joueur.");
        // l'hôte ne renvoie plus le Léviathan : l'invité l'oublie
        let vide = EtatReseau::default();
        s.appliquer_etat(&vide);
        assert!(s.levi.is_none());
        assert!(s.drops.is_empty() && s.barques.is_empty());
        // côté hôte : l'invité ramasse un objet posé à ses pieds
        g.spill(
            g.joueurs[1].pl.pos + DVec3::new(0.3, 0.2, 0.0),
            Stack::new(items::BAIES, 2),
        );
        if let Some(dr) = g.drops.last_mut() {
            dr.age = 1.0;
        }
        g.drops_pickup_distants(0.1);
        assert_eq!(items::count(&g.joueurs[1].inv, &|i| i == items::BAIES), 2);
        assert!(
            g.drops
                .iter()
                .any(|dr| dr.s.id == items::BAIES && dr.s.n == 3),
            "l'objet lointain reste au sol"
        );
    }

    #[test]
    fn paisible_oublie_le_leviathan_enregistre() {
        let d = Dossier::neuf("levi");
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            paisible: true,
            levi: [10.0; 5],
            ..Default::default()
        };
        let g = Game::open(Some(d.0.join("monde")), meta, 1);
        assert_eq!(g.meta.levi, [0.0; 5]);
    }

    #[test]
    fn distance_de_simulation_bornee_par_l_affichage() {
        let d = Dossier::neuf("sim");
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(Some(d.0.join("monde")), meta, 11);
        assert_eq!(g.world.radius, 11);
        assert_eq!(
            g.world.sim_radius, 11,
            "par défaut la simulation suit l'affichage"
        );
        assert_eq!(g.world.blocs_simulation(), 11.0 * crate::gen::CS as f32);
        // la simulation ne dépasse jamais l'affichage
        g.world.set_sim_radius(4);
        assert_eq!(g.world.sim_radius, 4);
        assert_eq!(g.world.blocs_simulation(), 4.0 * crate::gen::CS as f32);
        g.world.set_sim_radius(99);
        assert_eq!(g.world.sim_radius, 11);
        g.world.set_sim_radius(0);
        assert_eq!(g.world.sim_radius, 1);
        // baisser l'affichage borne la simulation
        g.world.set_sim_radius(9);
        g.world.set_radius(6);
        assert_eq!(g.world.radius, 6);
        assert_eq!(g.world.sim_radius, 6);
        // créature hors de la simulation : trop loin, elle disparaît au pas suivant
        g.world.set_sim_radius(3);
        g.no_spawn = true;
        let loin = g.pl.pos + DVec3::new(120.0, 0.0, 0.0);
        g.mobs
            .push(crate::mobs::Mob::new(crate::mobs::MOUTELLE, loin, 0.4));
        g.mobs_step(0.1);
        assert!(
            g.mobs.is_empty(),
            "créature au-delà de la simulation retirée"
        );
    }

    #[test]
    fn particules_pluie_eclairs_respectent_qualite_et_plafond() {
        let d = Dossier::neuf("particules");
        let mut g = partie_essai(&d, "monde");
        // étincelles libres : plafonnées selon la qualité
        for (q, cap) in [(0u8, 300usize), (1, 1200), (2, 3000)] {
            g.particules = q;
            g.parts.clear();
            for _ in 0..3500 {
                g.spark(DVec3::ZERO, Vec3::ZERO, [1.0; 3], 0.1, 1.0, 0.0, false);
            }
            assert_eq!(g.parts.len(), cap, "plafond en qualité {q}");
        }
        // éclair : 30 étincelles en Toutes, 6 en Minimal
        g.particules = 2;
        g.parts.clear();
        g.strike_bolt();
        assert_eq!(g.parts.len(), 30);
        g.particules = 0;
        g.parts.clear();
        g.strike_bolt();
        assert_eq!(g.parts.len(), 6);
        // pluie : les éclaboussures suivent la qualité
        g.sky.force = Some(1.0);
        g.time = crate::env::DAY * 0.5;
        let mut b = (8, 8);
        for x in 2..14 {
            for z in 2..14 {
                let s = g.world.gen.surf(x, z);
                if !g.world.gen.snowy(&s, x, z)
                    && s.t >= -0.40
                    && s.biome != crate::gen::Biome::Dunes
                {
                    b = (x, z);
                }
            }
        }
        attendre_colonne(&mut g, b.0, b.1);
        let h = g.world.gen.surf(b.0, b.1).h.max(crate::gen::SEA as f32) as f64 + 2.0;
        g.pl.pos = DVec3::new(b.0 as f64 + 0.5, h, b.1 as f64 + 0.5);
        g.pl.prev = g.pl.pos;
        let mut averse = |q: u8| {
            g.particules = q;
            g.parts.clear();
            for _ in 0..40 {
                g.meteo_step(0.05);
            }
            g.parts.len()
        };
        let (toutes, minimal) = (averse(2), averse(0));
        assert!(
            toutes > 50 && minimal * 3 < toutes,
            "pluie : {toutes} éclaboussures en Toutes contre {minimal} en Minimal"
        );
    }

    /// Ouvre un monde sans maillage, attend la colonne locale et pose une plateforme de
    /// pierre au-dessus du relief : le joueur tient debout dessus, sans dépendre du terrain.
    /// Le drapeau `ready` est forcé : les tests ne dépendent pas du chargement du rayon.
    fn partie_sur_plateforme() -> Game {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 1);
        g.world.desactiver_maillage();
        attendre_colonne(&mut g, 8, 8);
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

    #[test]
    fn entree_neutre_deplacement_saut_et_actions() {
        let mut g = partie_sur_plateforme();
        // case et molette : sélection dans la barre d'objets
        g.update(
            Some(&EntreeSimulation {
                case: Some(4),
                ..Default::default()
            }),
            DT,
            1.0,
        );
        assert_eq!(g.sel, 4, "case 5 pressée");
        g.update(
            Some(&EntreeSimulation {
                molette: 1.0,
                ..Default::default()
            }),
            DT,
            1.0,
        );
        assert_eq!(g.sel, 3, "molette vers le haut : case précédente");
        // action de gameplay : allumer le fanal équipé
        g.equipped[1] = Stack::new(items::FANAL, 1);
        let lit = g.lit;
        g.update(
            Some(&EntreeSimulation {
                allumer: true,
                ..Default::default()
            }),
            DT,
            1.0,
        );
        assert_ne!(g.lit, lit, "l'impulsion allumer bascule le fanal");
        // déplacement avant
        let p0 = g.pl.pos;
        for _ in 0..120 {
            g.update(
                Some(&EntreeSimulation {
                    avant: 1,
                    ..Default::default()
                }),
                DT,
                1.0,
            );
        }
        let d = ((g.pl.pos.x - p0.x).powi(2) + (g.pl.pos.z - p0.z).powi(2)).sqrt();
        assert!(d > 0.3, "déplacement avant attendu : {d:.3} bloc(s)");
        assert!(g.pl.ground, "le joueur reste sur la plateforme");
        // saut : une impulsion suffit
        let y0 = g.pl.pos.y;
        g.update(
            Some(&EntreeSimulation {
                saut: true,
                saut_presse: true,
                ..Default::default()
            }),
            DT,
            1.0,
        );
        for _ in 0..20 {
            g.update(
                Some(&EntreeSimulation {
                    saut: true,
                    ..Default::default()
                }),
                DT,
                1.0,
            );
        }
        assert!(
            g.pl.pos.y > y0 + 0.1,
            "saut attendu : y {y0:.3} -> {:.3}",
            g.pl.pos.y
        );
    }

    #[test]
    fn libelles_des_commandes_dans_les_indications_de_jeu() {
        let mut g = partie_sur_plateforme();
        assert_eq!(
            g.libelles,
            LibellesCommandes::default(),
            "sans client : défauts C, V, L"
        );
        // barre d'une nef : le message cite le libellé fourni par le client
        let nef = crate::nef::Nef::load(&crate::nef::NefS {
            pos: [0.0, 200.0, 0.0],
            blocks: vec![],
            chests: vec![],
            furnaces: vec![],
        });
        g.nefs.push(nef);
        g.joueurs[0].helm = Some(0);
        g.libelles = LibellesCommandes::new("I", "O", "K");
        g.helm_keys(&EntreeSimulation {
            barre: true,
            ..Default::default()
        });
        assert!(g.joueurs[0].helm.is_none(), "la barre est lâchée");
        assert!(
            g.toast
                .iter()
                .any(|(t, _)| t == "Barre lâchée : la nef reste en l'air. O pour la reprendre."),
            "{:?}",
            g.toast
        );
        // les trois indications gardent exactement le texte d'avant P3.1-B1
        let defaut = LibellesCommandes::default();
        assert_eq!(
            defaut.indication(CommandeJeu::Amarrer),
            "Amarrez la nef (C) pour la modifier ou ouvrir ses coffres."
        );
        assert_eq!(
            defaut.indication(CommandeJeu::Barre),
            "Barre lâchée : la nef reste en l'air. V pour la reprendre."
        );
        assert_eq!(
            defaut.indication(CommandeJeu::Allumer),
            "Fanal soufflé ! L pour le rallumer."
        );
    }

    #[test]
    fn hote_sans_entree_locale_joue_les_entrees_distantes() {
        let mut g = partie_sur_plateforme();
        g.role = RoleJeu::Hote;
        g.world.journaliser = true;
        g.assurer_joueur(1);
        assert!(g.actif(1), "invité 1 présent");
        for _ in 0..40 {
            g.update_hote(None, DT, 1.0, &[]);
        }
        assert!(
            g.pl.ground && g.joueur(1).pl.ground,
            "les deux joueurs doivent reposer sur la plateforme"
        );
        let h0 = g.pl.pos;
        let i0 = g.joueur(1).pl.pos;
        let entrees = [(
            1,
            EntreeJoueur {
                avant: 1,
                ..Default::default()
            },
        )];
        for _ in 0..90 {
            g.update_hote(None, DT, 1.0, &entrees);
        }
        let di =
            ((g.joueur(1).pl.pos.x - i0.x).powi(2) + (g.joueur(1).pl.pos.z - i0.z).powi(2)).sqrt();
        let dh = ((g.pl.pos.x - h0.x).powi(2) + (g.pl.pos.z - h0.z).powi(2)).sqrt();
        assert!(di > 0.3, "l'invité avance avec son entrée réseau : {di:.3}");
        assert!(
            dh < 0.01,
            "l'hôte sans entrée locale ne bouge pas : {dh:.3}"
        );
        // l'entrée stockée continue de s'appliquer sans nouvelle entrée réseau
        let i1 = g.joueur(1).pl.pos;
        for _ in 0..60 {
            g.update_hote(None, DT, 1.0, &[]);
        }
        let d2 =
            ((g.joueur(1).pl.pos.x - i1.x).powi(2) + (g.joueur(1).pl.pos.z - i1.z).powi(2)).sqrt();
        assert!(
            d2 > 0.2,
            "l'entrée distante reste appliquée au tick suivant : {d2:.3}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn echec_de_sauvegarde_est_signale() {
        use std::os::unix::fs::PermissionsExt;
        let d = Dossier::neuf("save-echec");
        let dir = d.0.join("monde");
        std::fs::create_dir_all(&dir).unwrap();
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(Some(dir.clone()), meta, 1);
        g.save();
        assert!(g.derniere_sauvegarde_ok, "sauvegarde initiale réussie");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o555)).unwrap();
        g.save();
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(
            !g.derniere_sauvegarde_ok,
            "l'échec d'écriture doit être signalé"
        );
    }

    #[test]
    fn pose_casse_et_bornes_de_placement_en_survie() {
        let mut g = partie_sur_plateforme();
        g.sel = 0;
        g.inv[0] = Stack::new(ROCHE as u16, 2);
        let cible = IVec3::new(6, 120, 6);
        let dessus = cible + IVec3::Y;
        let at = Vec3::new(6.5, 121.0, 6.5);
        let s_cible = g.world.get(cible.x, cible.y, cible.z);
        assert_eq!(s_cible, ROCHE as u16);
        assert_eq!(g.world.get(dessus.x, dessus.y, dessus.z), 0);

        // Pose valide : case vide au-dessus d'un bloc solide.
        assert_eq!(
            g.placement(cible, s_cible, at, IVec3::Y),
            Some((dessus, state(ROCHE, 0)))
        );
        assert!(g.place(cible, s_cible, at, IVec3::Y, true));
        assert_eq!(g.world.get(dessus.x, dessus.y, dessus.z), state(ROCHE, 0));
        assert_eq!(g.held(), Stack::new(ROCHE as u16, 1), "un bloc consommé");
        assert!(g.evenements.iter().any(|e| e
            .comme_son()
            .is_some_and(|s| matches!(s.son, Sfx::Place(_)))));

        // Pose impossible : case déjà occupée par un bloc non remplaçable.
        assert_eq!(g.placement(cible, s_cible, at, IVec3::Y), None);
        assert!(!g.place(cible, s_cible, at, IVec3::Y, true));
        assert_eq!(g.held(), Stack::new(ROCHE as u16, 1));

        // Pose impossible : le joueur occupe la case visée (il ne s'emmure pas).
        let sous_pieds = IVec3::new(8, 120, 8);
        let s_pieds = g.world.get(sous_pieds.x, sous_pieds.y, sous_pieds.z);
        assert_eq!(s_pieds, ROCHE as u16);
        assert_eq!(
            g.placement(sous_pieds, s_pieds, Vec3::new(8.5, 121.0, 8.5), IVec3::Y),
            None
        );
        assert!(!g.place(
            sous_pieds,
            s_pieds,
            Vec3::new(8.5, 121.0, 8.5),
            IVec3::Y,
            true
        ));
        assert_eq!(g.world.get(8, 121, 8), 0);
        assert_eq!(g.held(), Stack::new(ROCHE as u16, 1));

        // Objet non plaçable (identifiant >= 256) : aucune pose.
        g.inv[0] = Stack::new(items::BAIES, 1);
        assert_eq!(g.placement(cible, s_cible, at, IVec3::Y), None);
        assert!(!g.place(cible, s_cible, at, IVec3::Y, true));

        // Casse en survie avec la pioche en bois : bloc retiré, butin, son.
        g.inv[0] = Stack::new(items::tool_id(0, 0), 1);
        g.evenements.clear();
        let avant_drops = g.drops.len();
        g.break_block(dessus, state(ROCHE, 0));
        assert_eq!(g.world.get(dessus.x, dessus.y, dessus.z), 0);
        assert_eq!(g.world.get(cible.x, cible.y, cible.z), ROCHE as u16);
        assert_eq!(g.drops.len(), avant_drops + 1);
        let butin = g.drops.last().unwrap();
        assert_eq!(
            butin.s,
            Stack::new(MOELLON as u16, 1),
            "la roche donne un moellon"
        );
        assert!(
            g.evenements.iter().any(|e| e
                .comme_son()
                .is_some_and(|s| matches!(s.son, Sfx::Break(_)))),
            "son de casse"
        );

        // Casse d'un bloc absent : le monde reste vide, aucun butin en plus.
        let avant_drops = g.drops.len();
        g.break_block(dessus, 0);
        assert_eq!(g.world.get(dessus.x, dessus.y, dessus.z), 0);
        assert_eq!(
            g.drops.len(),
            avant_drops,
            "pas de butin pour une case vide"
        );

        // Mode créatif : ni consommation à la pose, ni butin à la casse.
        g.meta.creative = true;
        g.inv[0] = Stack::new(ROCHE as u16, 1);
        let autre = IVec3::new(5, 120, 5);
        let s_autre = g.world.get(autre.x, autre.y, autre.z);
        assert_eq!(s_autre, ROCHE as u16);
        assert!(g.place(autre, s_autre, Vec3::new(5.5, 121.0, 5.5), IVec3::Y, true));
        assert_eq!(
            g.held(),
            Stack::new(ROCHE as u16, 1),
            "créatif : bloc gardé"
        );
        let avant_drops = g.drops.len();
        g.break_block(autre + IVec3::Y, state(ROCHE, 0));
        assert_eq!(g.world.get(5, 121, 5), 0);
        assert_eq!(g.drops.len(), avant_drops, "créatif : pas de butin");
    }

    #[test]
    fn survie_degats_armure_soin_mort_et_entree_neutre() {
        let mut g = partie_sur_plateforme();
        g.sel = 0;
        g.inv[0] = Stack::new(items::BAIES, 5);
        g.equipped = Default::default();
        let pos0 = g.pl.pos;
        let (hp0, food0) = (g.hp, g.food);
        // Entrée neutre : ni dégât, ni faim, ni déplacement, ni inventaire modifié.
        for _ in 0..12 {
            g.update(Some(&EntreeSimulation::default()), DT, 1.0);
        }
        assert_eq!(g.hp, hp0);
        assert_eq!(g.food, food0);
        assert!(
            (g.pl.pos - pos0).length() < 1e-9,
            "immobile : {:?}",
            g.pl.pos
        );
        assert_eq!(g.inv[0], Stack::new(items::BAIES, 5));
        assert!(g.drops.is_empty());

        // Dégâts subis, puis brève invulnérabilité face à une source.
        assert!(g.hurt(5.0, None, "Dégât de test."));
        assert_eq!(g.hp, 15.0);
        assert!(!g.hurt(1.0, Some(DVec3::new(9.5, 121.0, 8.5)), "Test"));
        assert_eq!(g.hp, 15.0, "invulnérabilité brève respectée");
        assert!(g
            .evenements
            .iter()
            .any(|e| e.comme_son().is_some_and(|s| matches!(s.son, Sfx::Hurt))));

        // Après l'invulnérabilité : l'armure réduit les dégâts d'une source.
        for _ in 0..10 {
            g.survive(0.05);
        }
        g.equipped[0] = Stack::new(items::MANTEAU_C, 1);
        assert!(g.hurt(10.0, Some(DVec3::new(9.5, 121.0, 8.5)), "Test"));
        assert!(
            (g.hp - 8.2).abs() < 1e-4,
            "dégâts réduits de 32 % : hp {}",
            g.hp
        );

        // Mode créatif : dégâts ignorés.
        let hp_avant = g.hp;
        g.meta.creative = true;
        assert!(!g.hurt(5.0, None, "Test"));
        assert_eq!(g.hp, hp_avant);
        g.meta.creative = false;

        // Soin : la santé remonte d'un point après le délai de régénération.
        g.survive(3.5);
        assert!(
            (g.hp - 9.2).abs() < 1e-3,
            "un point de soin attendu : hp {}",
            g.hp
        );
        assert_eq!(g.food, 20.0);

        // Mort : santé à zéro, compteur, message, inventaire et équipement au sol.
        assert!(g.hurt(100.0, None, "Mort de test."));
        assert_eq!(g.hp, 0.0);
        assert_eq!(g.deaths, 1);
        assert_eq!(g.death, "Mort de test.");
        assert!(g.inv.iter().all(|s| s.empty()), "sac vidé");
        assert!(g.equipped.iter().all(|s| s.empty()), "équipement vidé");
        assert!(
            g.drops.iter().any(|d| d.s == Stack::new(items::BAIES, 5)),
            "le sac tombe au sol"
        );
        assert!(
            g.drops
                .iter()
                .any(|d| d.s == Stack::new(items::MANTEAU_C, 1)),
            "le manteau tombe au sol"
        );
        assert!(!g.hurt(1.0, None, "Encore."), "mort : plus de dégâts");

        // Réapparition : santé, faim et position de départ ; compteur conservé.
        g.respawn();
        assert_eq!(g.hp, 20.0);
        assert_eq!(g.food, 20.0);
        assert_eq!(g.pl.pos, DVec3::from(g.meta.spawn));
        assert_eq!(g.deaths, 1);
    }

    #[test]
    fn creature_proche_simulee_et_retiree_apres_mort() {
        let mut g = partie_sur_plateforme();
        g.no_spawn = true;
        g.mobs.clear();
        g.shots.clear();
        g.darts.clear();
        let depart = DVec3::new(3.5, 121.02, 8.5);
        let mut m = crate::mobs::Mob::new(crate::mobs::MOUTELLE, depart, 0.25);
        m.home = [3, 121, 8];
        let hp = m.hp;
        g.mobs.push(m);
        for _ in 0..30 {
            g.mobs_step(0.05);
        }
        assert_eq!(g.mobs.len(), 1, "créature proche conservée");
        let m = &g.mobs[0];
        assert!(
            m.p.x.is_finite() && m.p.y.is_finite() && m.p.z.is_finite(),
            "position finie : {:?}",
            m.p
        );
        assert_eq!(m.hp, hp, "sans attaque, la santé ne change pas");
        assert!(m.age > 1.0, "la créature est simulée : âge {}", m.age);
        assert_eq!(m.k, crate::mobs::MOUTELLE);
        // Une créature morte est retirée après son délai.
        g.mobs[0].hp = 0.0;
        g.mobs[0].dead = 0.01;
        for _ in 0..30 {
            g.mobs_step(0.05);
        }
        assert!(g.mobs.is_empty(), "créature morte retirée");
    }

    #[test]
    fn pose_et_casse_emettent_un_evenement_son_neutre_unique() {
        let mut g = partie_sur_plateforme();
        g.sel = 0;
        g.inv[0] = Stack::new(items::BAIES, 1);
        let cible = IVec3::new(6, 120, 6);
        let dessus = cible + IVec3::Y;
        let s_cible = g.world.get(cible.x, cible.y, cible.z);
        let at = Vec3::new(6.5, 121.0, 6.5);
        g.evenements.clear();

        // Pose refusée (objet non plaçable) : aucun événement.
        assert!(!g.place(cible, s_cible, at, IVec3::Y, true));
        assert!(g.evenements.is_empty(), "aucun son sur pose refusée");

        // Pose valide : un seul événement, identifiant, position et volume exacts.
        g.inv[0] = Stack::new(ROCHE as u16, 2);
        assert!(g.place(cible, s_cible, at, IVec3::Y, true));
        assert_eq!(g.evenements.len(), 1, "un seul événement de pose");
        let Some(ev) = g.evenements[0].comme_son() else {
            panic!("événement sonore attendu");
        };
        assert_eq!(ev.son, Sfx::Place(blocks::def(state(ROCHE, 0)).snd));
        assert_eq!(ev.position, Some(dessus.as_dvec3() + DVec3::splat(0.5)));
        assert_eq!(ev.volume, 0.7);
        assert_eq!(g.held(), Stack::new(ROCHE as u16, 1));

        // Pose refusée (le joueur occupe la case) : toujours un seul événement.
        let sous_pieds = IVec3::new(8, 120, 8);
        let s_pieds = g.world.get(sous_pieds.x, sous_pieds.y, sous_pieds.z);
        assert!(!g.place(
            sous_pieds,
            s_pieds,
            Vec3::new(8.5, 121.0, 8.5),
            IVec3::Y,
            true
        ));
        assert_eq!(g.evenements.len(), 1, "aucun événement sur pose refusée");

        // Casse en survie : un seul événement, volume 0.8.
        g.inv[0] = Stack::new(items::tool_id(0, 0), 1);
        g.evenements.clear();
        g.break_block(dessus, state(ROCHE, 0));
        assert_eq!(g.evenements.len(), 1, "un seul événement de casse");
        let Some(ev) = g.evenements[0].comme_son() else {
            panic!("événement sonore attendu");
        };
        assert_eq!(ev.son, Sfx::Break(blocks::def(state(ROCHE, 0)).snd));
        assert_eq!(ev.position, Some(dessus.as_dvec3() + DVec3::splat(0.5)));
        assert_eq!(ev.volume, 0.8);

        // Mode créatif : la pose émet un son, sans consommer l'objet tenu.
        g.meta.creative = true;
        g.inv[0] = Stack::new(ROCHE as u16, 1);
        g.evenements.clear();
        assert!(g.place(cible, s_cible, at, IVec3::Y, true));
        assert_eq!(g.evenements.len(), 1, "un seul événement en créatif");
        assert!(g.evenements[0]
            .comme_son()
            .is_some_and(|s| matches!(s.son, Sfx::Place(_))));
        assert_eq!(g.held(), Stack::new(ROCHE as u16, 1));
    }

    #[test]
    fn file_evenements_plafonnee_a_64_et_videe_par_le_client() {
        let mut g = partie_sur_plateforme();
        g.evenements.clear();
        for _ in 0..70 {
            g.sound(Sfx::Step(crate::blocks::Snd::Stone), None, 0.3);
        }
        assert_eq!(g.evenements.len(), 64, "plafond de la file");
        for ev in &g.evenements {
            let Some(s) = ev.comme_son() else {
                panic!("événement sonore attendu");
            };
            assert_eq!(s.son, Sfx::Step(crate::blocks::Snd::Stone));
            assert_eq!(s.position, None);
            assert_eq!(s.volume, 0.3);
        }
        let pris = std::mem::take(&mut g.evenements);
        assert_eq!(pris.len(), 64, "tous les événements sont consommés");
        assert!(g.evenements.is_empty(), "file vidée");
        g.sound(Sfx::Pop, None, 0.5);
        assert_eq!(g.evenements.len(), 1, "la file accepte de nouveau");
    }

    #[test]
    fn invite_recoit_les_sons_en_evenements_neutres_bornes() {
        let mut g = partie_sur_plateforme();
        g.role = RoleJeu::Invite;
        g.local = 1;
        g.assurer_joueur(1);
        let etat = EtatReseau {
            sons: vec![
                (Sfx::Hurt, None, f32::NAN),
                (Sfx::Pop, None, 5.0),
                (
                    Sfx::Place(crate::blocks::Snd::Stone),
                    Some([1.0, 2.0, 3.0]),
                    0.4,
                ),
            ],
            ..Default::default()
        };
        g.evenements.clear();
        g.appliquer_etat(&etat);
        assert_eq!(g.evenements.len(), 2, "volume non fini ignoré");
        let Some(pop) = g.evenements[0].comme_son() else {
            panic!("événement sonore attendu");
        };
        assert_eq!(pop.son, Sfx::Pop);
        assert_eq!(pop.position, None);
        assert_eq!(pop.volume, 2.0, "volume borné à 2");
        let Some(place) = g.evenements[1].comme_son() else {
            panic!("événement sonore attendu");
        };
        assert_eq!(place.son, Sfx::Place(crate::blocks::Snd::Stone));
        assert_eq!(place.position, Some(DVec3::new(1.0, 2.0, 3.0)));
        assert_eq!(place.volume, 0.4);
        let pris = std::mem::take(&mut g.evenements);
        assert_eq!(pris.len(), 2, "ordre conservé jusqu'à l'adaptateur");
        assert!(g.evenements.is_empty());
    }

    fn empreinte_mood(m: &crate::ambiance_simulation::Mood) -> String {
        format!(
            "day={:.6} wind={:.6} forest={:.6} water={:.6} cave={:.6} ink={:.6} under={:.6} volume={:.6} music={:.6} menu={:.6} danger={:.6} engine={:.6} bright={:.6} rain={:.6}",
            m.day,
            m.wind,
            m.forest,
            m.water,
            m.cave,
            m.ink,
            m.under,
            m.volume,
            m.music,
            m.menu,
            m.danger,
            m.engine,
            m.bright,
            m.rain
        )
    }

    const MOOD_BASE: &str = "day=1.000000 wind=0.502444 forest=0.650000 water=0.000000 cave=0.000000 ink=0.000000 under=0.000000 volume=0.000000 music=0.000000 menu=0.000000 danger=0.000000 engine=0.000000 bright=1.000000 rain=0.000000";

    fn verifier_mood_fini(m: &crate::ambiance_simulation::Mood) {
        let valeurs = [
            m.day, m.wind, m.forest, m.water, m.cave, m.ink, m.under, m.volume, m.music, m.menu,
            m.danger, m.engine, m.bright, m.rain,
        ];
        assert!(
            valeurs.iter().all(|v| v.is_finite()),
            "toutes les valeurs sont finies"
        );
        assert!((0.0..=1.0).contains(&m.day));
        assert!((0.0..=1.0).contains(&m.cave));
        assert!((0.0..=1.0).contains(&m.under));
        assert!((0.0..=1.0).contains(&m.danger));
        assert!((0.0..=1.0).contains(&m.bright));
        assert!((0.0..=0.8).contains(&m.water));
        assert!((0.0..=1.0).contains(&m.ink));
        assert!(m.wind >= 0.0 && m.forest >= 0.0 && m.rain >= 0.0 && m.engine >= 0.0);
    }

    fn verifier_mood(m: &crate::ambiance_simulation::Mood, attendu: &str) {
        verifier_mood_fini(m);
        assert_eq!(empreinte_mood(m), attendu);
    }

    /// Valeurs relevées avant le déplacement de `Mood` (lot P3.1-E3-C2) :
    /// un changement de formule, de champ ou d'ordre de calcul les casse.
    #[test]
    fn mood_caracterisation_conserve_les_valeurs() {
        // Jour, sans créature, météo calme : valeurs de référence et absence d'effet de bord.
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        let avant = (
            g.rng.0,
            g.time,
            g.pl.pos,
            g.pl.vel,
            g.mobs.len(),
            g.evenements.len(),
            g.world.get(8, 122, 8),
        );
        let jour = g.mood();
        let jour2 = g.mood();
        assert_eq!(empreinte_mood(&jour), empreinte_mood(&jour2));
        assert_eq!(avant.0, g.rng.0, "mood ne consomme pas le RNG");
        assert_eq!(avant.1, g.time);
        assert_eq!(avant.2, g.pl.pos);
        assert_eq!(avant.3, g.pl.vel);
        assert_eq!(avant.4, g.mobs.len());
        assert_eq!(avant.5, g.evenements.len());
        assert_eq!(avant.6, g.world.get(8, 122, 8));
        verifier_mood(&jour, MOOD_BASE);

        // Nuit : jour à 0, mais l'exposition au ciel de la plateforme reste 1.
        let mut g = partie_sur_plateforme();
        g.time = 0.0;
        let nuit = g.mood();
        verifier_mood(&nuit, &MOOD_BASE.replace("day=1.000000", "day=0.000000"));

        // Météo : pluie forcée, seul `rain` change sur la plateforme.
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        g.sky.rain = 0.75;
        let pluie = g.mood();
        verifier_mood(&pluie, &MOOD_BASE.replace("rain=0.000000", "rain=0.750000"));

        // Danger : créature hostile à 8 blocs ((14 - 8) / 9 = 0,666667), puis mode créatif.
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        g.mobs.push(crate::mobs::Mob::new(
            crate::mobs::RODEUR,
            g.pl.pos + DVec3::new(8.0, 0.0, 0.0),
            0.123,
        ));
        let danger = g.mood();
        verifier_mood(
            &danger,
            &MOOD_BASE.replace("danger=0.000000", "danger=0.666667"),
        );
        g.meta.creative = true;
        let creatif = g.mood();
        verifier_mood(&creatif, MOOD_BASE);

        // Aquatique : tête sous l'eau et eau autour (40 / 16 borné à 1, × 0,8).
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        g.pl.eye_water = true;
        for x in 0..=16 {
            for z in 0..=16 {
                if (x, z) != (8, 8) {
                    g.world.set(x, 122, z, EAU as u16);
                }
            }
        }
        let aquatique = g.mood();
        verifier_mood(
            &aquatique,
            &MOOD_BASE
                .replace("water=0.000000", "water=0.800000")
                .replace("under=0.000000", "under=1.000000"),
        );

        // Souterrain : joueur 25 blocs sous la surface, plafond de roche, ciel 0.
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        let h = g.world.gen.surf(8, 8).h as i32;
        g.world.set(8, h - 24, 8, ROCHE as u16);
        g.pl.pos = DVec3::new(8.5, (h - 23) as f64 + 0.02, 8.5);
        g.pl.prev = g.pl.pos;
        g.pl.vel = Vec3::ZERO;
        let e = g.pl.eye(1.0);
        let q = e.floor().as_ivec3();
        for y in 1..=4 {
            g.world.set(q.x, q.y + y, q.z, ROCHE as u16);
        }
        assert_eq!(g.world.sky_light(q.x, q.y, q.z), 0);
        let souterrain = g.mood();
        verifier_mood(
            &souterrain,
            "day=1.000000 wind=0.000000 forest=0.000000 water=0.000000 cave=1.000000 ink=0.000000 under=0.000000 volume=0.000000 music=0.000000 menu=0.000000 danger=0.000000 engine=0.000000 bright=0.000000 rain=0.000000",
        );

        // Moteur : barre à 10,5 blocs/s (0,3 + 10,5 / 21 = 0,8).
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        g.demo_nef(
            g.pl.pos + DVec3::new(4.0, 0.0, 0.0),
            0,
            Vec3::new(0.0, 0.0, -10.5),
        );
        g.helm = Some(0);
        let moteur = g.mood();
        verifier_mood(
            &moteur,
            &MOOD_BASE.replace("engine=0.000000", "engine=0.800000"),
        );

        // Léviathan présent : danger forcé à 1, même en créatif.
        let mut g = partie_sur_plateforme();
        g.time = env::DAY * 0.5;
        g.meta.creative = true;
        g.levi = Some(crate::leviathan::Levi::new(
            g.pl.pos + DVec3::new(20.0, 0.0, 0.0),
            1.0,
        ));
        let leviathan = g.mood();
        verifier_mood(
            &leviathan,
            &MOOD_BASE.replace("danger=0.000000", "danger=1.000000"),
        );

        // Marée d'encre : minuit, plateforme basse à ciel ouvert, phare puis encre supprimée.
        let mut g = partie_sur_plateforme();
        g.time = 0.0;
        g.meta.encre = 0;
        g.world.set(8, 83, 8, ROCHE as u16);
        g.world.set(8, 84, 8, 0);
        g.world.set(8, 85, 8, 0);
        g.pl.pos = DVec3::new(8.5, 84.02, 8.5);
        g.pl.prev = g.pl.pos;
        g.pl.vel = Vec3::ZERO;
        let encre = g.mood();
        let attendu_encre = "day=0.000000 wind=0.094267 forest=0.452833 water=0.000000 cave=0.000000 ink=INK under=0.000000 volume=0.000000 music=0.000000 menu=0.000000 danger=0.000000 engine=0.000000 bright=0.533333 rain=0.000000";
        verifier_mood(&encre, &attendu_encre.replace("INK", "0.407325"));
        g.meta.phares.push([8, 84, 8]);
        let encre_phare = g.mood();
        verifier_mood(&encre_phare, &attendu_encre.replace("INK", "0.052527"));
        g.meta.encre = 2;
        let sans_encre = g.mood();
        verifier_mood(&sans_encre, &attendu_encre.replace("INK", "0.000000"));
    }
}
