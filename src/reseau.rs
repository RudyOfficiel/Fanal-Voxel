//! Multijoueur en réseau local : l'hôte fait autorité, l'invité envoie ses entrées.
//!
//! - TCP : arrivée d'un invité (`Bonjour`), monde initial (`Bienvenue`), blocs modifiés.
//! - UDP : entrées de l'invité vers l'hôte, états de l'hôte vers les invités.
//!
//! Aucune dépendance réseau : `std::net` et `serde_json` suffisent.
use crate::game::Meta;
use crate::input::Input;
use crate::items::Stack;
use crate::nef::NefS;
use crate::survie::{Furnace, Open};
use glam::IVec3;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use winit::keyboard::KeyCode as K;

pub const PORT_DEFAUT: u16 = 7777;
pub const MAX_JOUEURS: usize = 4;
const TAILLE_MAX: usize = 16 * 1024 * 1024;
/// Message de recherche d'hôtes sur le réseau local (UDP, port de l'hôte).
const MAGIE_DECOUVERTE: &[u8] = b"FANAL_DECOUVERTE_V1";

/// Rôle de cette machine dans la partie en cours.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum RoleJeu {
    #[default]
    Solo,
    Hote,
    Invite,
}

/// Entrées d'un joueur, envoyées de l'invité à l'hôte.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EntreeJoueur {
    /// avant (+1) / arrière (−1)
    pub avant: i8,
    /// droite (+1) / gauche (−1)
    pub cote: i8,
    pub saut: bool,
    pub saut_presse: bool,
    pub accroupi: bool,
    pub courir: bool,
    pub gauche: bool,
    pub droite: bool,
    pub gauche_pressee: bool,
    pub droite_pressee: bool,
    pub milieu_presse: bool,
    pub molette: f32,
    /// mouvement brut de la souris
    pub regard: [f32; 2],
    /// case choisie (0 à 8), ou −1
    pub case: i8,
    pub lacher: bool,
    pub allumer: bool,
    pub annuler: bool,
    pub forme: bool,
    pub vol: bool,
}

const CASES: [K; 9] = [
    K::Digit1,
    K::Digit2,
    K::Digit3,
    K::Digit4,
    K::Digit5,
    K::Digit6,
    K::Digit7,
    K::Digit8,
    K::Digit9,
];

impl EntreeJoueur {
    pub fn depuis_input(i: &Input) -> EntreeJoueur {
        let ax = |a: K, b: K| i.down(a) as i8 - i.down(b) as i8;
        EntreeJoueur {
            avant: ax(K::KeyW, K::KeyS),
            cote: ax(K::KeyD, K::KeyA),
            saut: i.down(K::Space),
            saut_presse: i.hit(K::Space),
            accroupi: i.down(K::ShiftLeft),
            courir: i.down(K::ControlLeft),
            gauche: i.lmb,
            droite: i.rmb,
            gauche_pressee: i.lmb_p,
            droite_pressee: i.rmb_p,
            milieu_presse: i.mmb_p,
            molette: i.wheel,
            regard: [i.look.0, i.look.1],
            case: CASES.iter().position(|k| i.hit(*k)).map_or(-1, |k| k as i8),
            lacher: i.hit(K::KeyG),
            allumer: i.hit(K::KeyL),
            annuler: i.hit(K::KeyU),
            forme: i.hit(K::KeyR),
            vol: i.hit(K::KeyF),
        }
    }
    /// Efface les impulsions (une seule fois par paquet) et garde l'état tenu.
    pub fn effacer_impulsions(&mut self) {
        self.saut_presse = false;
        self.gauche_pressee = false;
        self.droite_pressee = false;
        self.milieu_presse = false;
        self.molette = 0.0;
        self.regard = [0.0, 0.0];
        self.case = -1;
        self.lacher = false;
        self.allumer = false;
        self.annuler = false;
        self.forme = false;
        self.vol = false;
    }
    pub fn tenue(&self) -> EntreeJoueur {
        let mut e = self.clone();
        e.effacer_impulsions();
        e
    }
    /// Reconstruit une `Input` pour la simulation de l'hôte.
    pub fn vers_input(&self) -> Input {
        let mut i = Input::default();
        let mut tenir = |k: K, v: bool, presse: bool| {
            if v {
                i.held.insert(k);
                if presse {
                    i.pressed.push(k);
                }
            }
        };
        tenir(K::KeyW, self.avant > 0, false);
        tenir(K::KeyS, self.avant < 0, false);
        tenir(K::KeyD, self.cote > 0, false);
        tenir(K::KeyA, self.cote < 0, false);
        tenir(K::Space, self.saut, self.saut_presse);
        tenir(K::ShiftLeft, self.accroupi, false);
        tenir(K::ControlLeft, self.courir, false);
        if self.case >= 0 && (self.case as usize) < 9 {
            i.pressed.push(CASES[self.case as usize]);
        }
        for (k, v) in [
            (K::KeyG, self.lacher),
            (K::KeyL, self.allumer),
            (K::KeyU, self.annuler),
            (K::KeyR, self.forme),
            (K::KeyF, self.vol),
        ] {
            if v {
                i.pressed.push(k);
            }
        }
        i.look = (self.regard[0], self.regard[1]);
        i.wheel = self.molette;
        i.lmb = self.gauche;
        i.lmb_p = self.gauche_pressee;
        i.rmb = self.droite;
        i.rmb_p = self.droite_pressee;
        i.mmb_p = self.milieu_presse;
        i
    }
}

/// Un bloc modifié, tel qu'envoyé par l'hôte.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct BlocReseau {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub s: u16,
}

/// Panneau d'interface ouvert par un joueur, transmissible par le réseau.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanneauReseau {
    #[default]
    Aucun,
    Sac,
    Etabli,
    Coffre([i32; 3]),
    Fourneau([i32; 3]),
    Phare([i32; 3]),
    Carnet,
    Troc([i32; 3], u8),
}

impl PanneauReseau {
    pub fn depuis(o: Option<Open>) -> PanneauReseau {
        match o {
            None => PanneauReseau::Aucun,
            Some(Open::Bag) => PanneauReseau::Sac,
            Some(Open::Bench) => PanneauReseau::Etabli,
            Some(Open::Chest(p)) => PanneauReseau::Coffre(p.into()),
            Some(Open::Furnace(p)) => PanneauReseau::Fourneau(p.into()),
            Some(Open::Phare(p)) => PanneauReseau::Phare(p.into()),
            Some(Open::Book) => PanneauReseau::Carnet,
            Some(Open::Troc(c, m)) => PanneauReseau::Troc(c, m),
        }
    }
    pub fn vers(self) -> Option<Open> {
        match self {
            PanneauReseau::Aucun => None,
            PanneauReseau::Sac => Some(Open::Bag),
            PanneauReseau::Etabli => Some(Open::Bench),
            PanneauReseau::Coffre(p) => Some(Open::Chest(IVec3::from(p))),
            PanneauReseau::Fourneau(p) => Some(Open::Furnace(IVec3::from(p))),
            PanneauReseau::Phare(p) => Some(Open::Phare(IVec3::from(p))),
            PanneauReseau::Carnet => Some(Open::Book),
            PanneauReseau::Troc(c, m) => Some(Open::Troc(c, m)),
        }
    }
}

/// Contenu d'un coffre ou d'un fourneau ouvert, envoyé dans les deux sens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConteneurReseau {
    pub pos: [i32; 3],
    #[serde(default)]
    pub coffre: Option<Vec<Stack>>,
    #[serde(default)]
    pub fourneau: Option<Furnace>,
}

impl ConteneurReseau {
    /// Vérifie et nettoie un conteneur venu d'un invité : un seul type, une taille
    /// raisonnable, des piles connues et des minuteries finies. `None` si invalide.
    pub fn assainir(&self) -> Option<ConteneurReseau> {
        match (&self.coffre, &self.fourneau) {
            (Some(ch), None) => {
                if ch.len() > 27 {
                    return None;
                }
                let mut v = Vec::with_capacity(27);
                for s in ch {
                    v.push(crate::items::assainir_pile(s)?);
                }
                v.resize(27, Stack::default());
                Some(ConteneurReseau {
                    pos: self.pos,
                    coffre: Some(v),
                    fourneau: None,
                })
            }
            (None, Some(f)) => {
                let mut s = [Stack::default(); 3];
                for (i, st) in f.s.iter().enumerate().take(3) {
                    s[i] = crate::items::assainir_pile(st)?;
                }
                if !(f.burn.is_finite() && f.burn_max.is_finite() && f.cook.is_finite()) {
                    return None;
                }
                let burn_max = f.burn_max.clamp(0.0, 1000.0);
                let burn = f.burn.clamp(0.0, burn_max);
                let cook = f.cook.clamp(0.0, crate::survie::COOK);
                Some(ConteneurReseau {
                    pos: self.pos,
                    coffre: None,
                    fourneau: Some(Furnace {
                        s,
                        burn,
                        burn_max,
                        cook,
                    }),
                })
            }
            _ => None,
        }
    }
}

/// Nettoie une entrée venue du réseau : valeurs finies et bornées.
fn assainir_entree(mut e: EntreeJoueur) -> EntreeJoueur {
    e.avant = e.avant.clamp(-1, 1);
    e.cote = e.cote.clamp(-1, 1);
    for r in &mut e.regard {
        *r = if r.is_finite() {
            r.clamp(-4000.0, 4000.0)
        } else {
            0.0
        };
    }
    e.molette = if e.molette.is_finite() {
        e.molette.clamp(-10.0, 10.0)
    } else {
        0.0
    };
    e
}

/// État local d'un invité (sac, panneau ouvert, conteneur en cours), envoyé en TCP.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EtatLocalInvite {
    #[serde(default)]
    pub seq: u32,
    #[serde(default)]
    pub inv: Vec<Stack>,
    #[serde(default)]
    pub equipped: [Stack; 2],
    #[serde(default)]
    pub open: PanneauReseau,
    #[serde(default)]
    pub conteneur: Option<ConteneurReseau>,
}

/// Créature vue par les invités (l'hôte seul simule leur comportement).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MobReseau {
    pub k: u8,
    pub var: u8,
    pub p: [f64; 3],
    pub yaw: f32,
    pub hp: f32,
    pub tame: bool,
    pub seed: f32,
    pub st: u8,
    pub st_t: f32,
    pub age: f32,
    pub walk: f32,
    pub amp: f32,
    pub hurt: f32,
    pub dead: f32,
    pub size: f32,
    pub wet: bool,
    pub ground: bool,
    pub home: [i32; 3],
}

/// Position d'une nef, envoyée dans les instantanés UDP.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NefReseau {
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub turn: f32,
}

/// État complet d'un joueur dans un instantané de l'hôte.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EtatJoueur {
    #[serde(default)]
    pub open: PanneauReseau,
    #[serde(default)]
    pub seq_invite: u32,
    pub id: u8,
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub sel: u8,
    pub hp: f32,
    pub food: f32,
    pub air: f32,
    pub lit: bool,
    pub inv: Vec<Stack>,
    pub equipped: [Stack; 2],
    pub swing: f32,
    pub sneak: f32,
    pub tenue: u16,
}

/// Instantané autoritaire de la partie, envoyé en UDP par l'hôte.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EtatReseau {
    pub tick: u32,
    pub temps: f64,
    pub joueurs: Vec<EtatJoueur>,
    pub phares: Vec<[i32; 3]>,
    /// créatures proches des joueurs (64 au plus)
    pub mobs: Vec<MobReseau>,
    /// positions des néfs
    pub nefs: Vec<NefReseau>,
    /// conteneurs actuellement ouverts par un joueur
    pub conteneurs: Vec<ConteneurReseau>,
    /// progression des hameaux et chantiers
    pub chantiers: Vec<([i32; 3], u32, f64)>,
    pub habites: Vec<[i32; 3]>,
    pub troc: Vec<([i32; 3], u8, u8, u32, u8)>,
    pub goals: u32,
    pub flags: u32,
    /// appareils optiques (lentilles, veilleuses)
    pub optiques: Vec<[i32; 3]>,
    pub aubes: Vec<[i32; 3]>,
}

/// Messages fiables de l'hôte vers un invité (TCP).
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum MessageHote {
    Bienvenue {
        id: u8,
        meta: Box<Meta>,
        modifs: Vec<BlocReseau>,
        temps: f64,
    },
    Bloc(BlocReseau),
    Blocs {
        blocs: Vec<BlocReseau>,
    },
    /// géométrie complète des néfs (blocs, coffres, fourneaux)
    Nefs {
        nefs: Vec<NefS>,
    },
    Ferme {
        raison: String,
    },
}

/// Messages fiables de l'invité vers l'hôte (TCP).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum MessageInvite {
    EtatLocal(EtatLocalInvite),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bonjour {
    nom: String,
    udp: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EntreeUdp {
    id: u8,
    seq: u32,
    entree: EntreeJoueur,
}

fn trame(v: &impl Serialize) -> Result<Vec<u8>, String> {
    let j = serde_json::to_vec(v).map_err(|e| e.to_string())?;
    if j.len() > TAILLE_MAX {
        return Err("message trop long".into());
    }
    let mut t = Vec::with_capacity(4 + j.len());
    t.extend_from_slice(&(j.len() as u32).to_le_bytes());
    t.extend_from_slice(&j);
    Ok(t)
}

/// Extrait une trame complète du tampon de lecture, après contrôle de sa taille.
fn extraire_trame(buf: &mut Vec<u8>) -> Result<Option<Vec<u8>>, String> {
    if buf.len() < 4 {
        return Ok(None);
    }
    let n = u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize;
    if n > TAILLE_MAX {
        return Err("trame trop grande".into());
    }
    if buf.len() < 4 + n {
        return Ok(None);
    }
    let data = buf[4..4 + n].to_vec();
    buf.drain(..4 + n);
    Ok(Some(data))
}

/// Adresse IP de cette machine sur le réseau local (127.0.0.1 si aucune route).
pub fn ip_locale() -> String {
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else {
        return "127.0.0.1".into();
    };
    if s.connect("8.8.8.8:80").is_ok() {
        if let Ok(a) = s.local_addr() {
            let ip = a.ip();
            if !ip.is_loopback() && !ip.is_unspecified() {
                return ip.to_string();
            }
        }
    }
    "127.0.0.1".into()
}

/// Transforme « 192.168.1.10 », « 192.168.1.10:7777 » ou « localhost » en adresse complète.
pub fn normaliser_adresse(s: &str) -> Result<SocketAddr, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("Adresse vide. Exemple : 192.168.1.20:7777.".into());
    }
    if let Ok(a) = s.parse::<SocketAddr>() {
        return Ok(a);
    }
    if let Ok(ip) = s.parse::<IpAddr>() {
        return Ok(SocketAddr::new(ip, PORT_DEFAUT));
    }
    let avec = if s.contains(':') {
        s.to_string()
    } else {
        format!("{s}:{PORT_DEFAUT}")
    };
    avec.to_socket_addrs()
        .ok()
        .and_then(|mut it| it.next())
        .ok_or_else(|| format!("Adresse invalide : « {s} » (exemple : 192.168.1.20:7777)."))
}

enum CmdHote {
    Envoyer { cible: Option<u8>, msg: MessageHote },
    Etat(Box<EtatReseau>),
    Arreter,
}

/// Événements du serveur local vers l'application (fil principal).
pub enum EvtHote {
    Connexion { id: u8, nom: String },
    Entree { id: u8, entree: EntreeJoueur },
    Message { id: u8, msg: MessageInvite },
    Deconnexion { id: u8, nom: String },
}

/// Hôte visible sur le réseau local.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HoteVu {
    pub adresse: String,
    pub nom: String,
}

#[derive(Serialize, Deserialize)]
struct AnnonceHote {
    nom: String,
    port: u16,
}

/// Cherche les hôtes qui répondent sur `port` (diffusion locale et boucle locale).
pub fn chercher_hotes(port: u16) -> Vec<HoteVu> {
    let Ok(s) = UdpSocket::bind("0.0.0.0:0") else {
        return vec![];
    };
    let _ = s.set_broadcast(true);
    let _ = s.set_read_timeout(Some(Duration::from_millis(80)));
    for cible in [
        SocketAddr::from(([255, 255, 255, 255], port)),
        SocketAddr::from(([127, 0, 0, 1], port)),
    ] {
        let _ = s.send_to(MAGIE_DECOUVERTE, cible);
    }
    let fin = Instant::now() + Duration::from_millis(350);
    let mut vus: Vec<HoteVu> = vec![];
    let mut buf = [0u8; 1024];
    while Instant::now() < fin {
        if let Ok((n, src)) = s.recv_from(&mut buf) {
            if let Ok(a) = serde_json::from_slice::<AnnonceHote>(&buf[..n]) {
                let adresse = format!("{}:{}", src.ip(), a.port);
                if !vus.iter().any(|h| h.adresse == adresse) {
                    vus.push(HoteVu {
                        adresse,
                        nom: a.nom,
                    });
                }
            }
        }
    }
    vus
}

/// Serveur local : écoute en TCP et en UDP sur le même port.
pub struct Hote {
    cmd: Sender<CmdHote>,
    pub evts: Receiver<EvtHote>,
    pub port: u16,
    pub adresse: String,
    pub joueurs: Vec<(u8, String)>,
}

impl Hote {
    pub fn demarrer_nomme(port: u16, nom: &str) -> Result<Hote, String> {
        let (tcp, udp, port) = lier(port).map_err(|e| format!("Port {port} indisponible : {e}"))?;
        tcp.set_nonblocking(true).map_err(|e| e.to_string())?;
        udp.set_nonblocking(true).map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::channel::<CmdHote>();
        let (etx, erx) = mpsc::channel::<EvtHote>();
        let adresse = format!("{}:{port}", ip_locale());
        let nom = if nom.trim().is_empty() {
            "Partie FANAL".to_string()
        } else {
            nom.trim().chars().take(32).collect()
        };
        let nom_serveur = nom.clone();
        std::thread::Builder::new()
            .name("fanal-hote".into())
            .spawn(move || serveur(tcp, udp, rx, etx, nom_serveur, port))
            .map_err(|e| e.to_string())?;
        Ok(Hote {
            cmd: tx,
            evts: erx,
            port,
            adresse,
            joueurs: vec![],
        })
    }
    pub fn envoyer(&self, cible: Option<u8>, msg: &MessageHote) {
        let _ = self.cmd.send(CmdHote::Envoyer {
            cible,
            msg: msg.clone(),
        });
    }
    pub fn envoyer_etat(&self, etat: &EtatReseau) {
        let _ = self.cmd.send(CmdHote::Etat(Box::new(etat.clone())));
    }
}
impl Drop for Hote {
    fn drop(&mut self) {
        let _ = self.cmd.send(CmdHote::Arreter);
    }
}

fn lier(port: u16) -> std::io::Result<(TcpListener, UdpSocket, u16)> {
    if port != 0 {
        let tcp = TcpListener::bind(("0.0.0.0", port))?;
        let udp = UdpSocket::bind(("0.0.0.0", port))?;
        return Ok((tcp, udp, port));
    }
    for _ in 0..32 {
        let tcp = TcpListener::bind(("0.0.0.0", 0))?;
        let p = tcp.local_addr()?.port();
        if let Ok(udp) = UdpSocket::bind(("0.0.0.0", p)) {
            return Ok((tcp, udp, p));
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AddrInUse,
        "aucun port libre (TCP et UDP)",
    ))
}

struct FluxClient {
    tcp: TcpStream,
    buf_in: Vec<u8>,
    buf_out: Vec<u8>,
    id: Option<u8>,
    nom: String,
    udp: Option<SocketAddr>,
}

fn serveur(
    tcp: TcpListener,
    udp: UdpSocket,
    cmd: Receiver<CmdHote>,
    evts: Sender<EvtHote>,
    nom: String,
    port: u16,
) {
    let mut clients: Vec<FluxClient> = vec![];
    let mut libre = [true; MAX_JOUEURS];
    libre[0] = false;
    let mut tampon_udp = [0u8; 65536];
    let mut occupe = false;
    loop {
        // --- commandes du fil principal
        while let Ok(c) = cmd.try_recv() {
            match c {
                CmdHote::Arreter => {
                    for f in &mut clients {
                        if let Ok(t) = trame(&MessageHote::Ferme {
                            raison: "L'hôte a fermé la partie.".into(),
                        }) {
                            f.buf_out.extend_from_slice(&t);
                        }
                        let _ = f.tcp.flush();
                    }
                    return;
                }
                CmdHote::Envoyer { cible, msg } => {
                    let Ok(t) = trame(&msg) else { continue };
                    for f in &mut clients {
                        if f.id.is_some() && (cible.is_none() || f.id == cible) {
                            f.buf_out.extend_from_slice(&t);
                        }
                    }
                }
                CmdHote::Etat(etat) => {
                    let Ok(j) = serde_json::to_vec(etat.as_ref()) else {
                        continue;
                    };
                    // un datagramme UDP tient dans 65 507 octets : on n'envoie pas un état trop lourd
                    if j.len() > 60_000 {
                        continue;
                    }
                    for f in &clients {
                        if let Some(a) = f.udp {
                            let _ = udp.send_to(&j, a);
                        }
                    }
                }
            }
            occupe = true;
        }
        // --- arrivées TCP
        loop {
            match tcp.accept() {
                Ok((s, addr)) => {
                    let _ = s.set_nonblocking(true);
                    let _ = s.set_nodelay(true);
                    clients.push(FluxClient {
                        tcp: s,
                        buf_in: vec![],
                        buf_out: vec![],
                        id: None,
                        nom: String::new(),
                        udp: Some(SocketAddr::new(addr.ip(), 0)),
                    });
                    occupe = true;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        // --- lecture, écriture, connexions
        let mut a_retirer: Vec<usize> = vec![];
        for (idx, f) in clients.iter_mut().enumerate() {
            let mut t = [0u8; 4096];
            let mut erreur = false;
            loop {
                match f.tcp.read(&mut t) {
                    Ok(0) => {
                        erreur = true;
                        break;
                    }
                    Ok(n) => {
                        f.buf_in.extend_from_slice(&t[..n]);
                        occupe = true;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        erreur = true;
                        break;
                    }
                }
            }
            // trames complètes
            loop {
                match extraire_trame(&mut f.buf_in) {
                    Ok(Some(d)) => {
                        occupe = true;
                        if f.id.is_none() {
                            let Ok(b) = serde_json::from_slice::<Bonjour>(&d) else {
                                erreur = true;
                                break;
                            };
                            if b.udp == 0 {
                                erreur = true;
                                break;
                            }
                            let Some(id) = (1..MAX_JOUEURS).find(|i| libre[*i]) else {
                                if let Ok(t) = trame(&MessageHote::Ferme {
                                    raison: "Partie complète (4 joueurs au maximum).".into(),
                                }) {
                                    f.buf_out.extend_from_slice(&t);
                                }
                                erreur = true;
                                break;
                            };
                            libre[id] = false;
                            f.id = Some(id as u8);
                            let propre: String =
                                b.nom.chars().filter(|c| !c.is_control()).take(20).collect();
                            f.nom = if propre.trim().is_empty() {
                                format!("Joueur {}", id + 1)
                            } else {
                                propre
                            };
                            if let Some(ip) = f.udp.map(|a| a.ip()) {
                                f.udp = Some(SocketAddr::new(ip, b.udp));
                            }
                            let _ = evts.send(EvtHote::Connexion {
                                id: id as u8,
                                nom: f.nom.clone(),
                            });
                        } else if let Ok(m) = serde_json::from_slice::<MessageInvite>(&d) {
                            if let Some(id) = f.id {
                                let _ = evts.send(EvtHote::Message { id, msg: m });
                            }
                        }
                    }
                    Ok(None) => break,
                    Err(_) => {
                        erreur = true;
                        break;
                    }
                }
            }
            // écriture
            while !f.buf_out.is_empty() {
                match f.tcp.write(&f.buf_out) {
                    Ok(0) => {
                        erreur = true;
                        break;
                    }
                    Ok(n) => {
                        f.buf_out.drain(..n);
                        occupe = true;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        erreur = true;
                        break;
                    }
                }
            }
            if erreur {
                a_retirer.push(idx);
            }
        }
        for idx in a_retirer.into_iter().rev() {
            let f = clients.swap_remove(idx);
            if let Some(id) = f.id {
                if (id as usize) < MAX_JOUEURS {
                    libre[id as usize] = true;
                }
                let _ = evts.send(EvtHote::Deconnexion { id, nom: f.nom });
            }
            occupe = true;
        }
        // --- entrées UDP des invités
        loop {
            match udp.recv_from(&mut tampon_udp) {
                Ok((n, src)) => {
                    occupe = true;
                    if &tampon_udp[..n] == MAGIE_DECOUVERTE {
                        if let Ok(j) = serde_json::to_vec(&AnnonceHote {
                            nom: nom.clone(),
                            port,
                        }) {
                            let _ = udp.send_to(&j, src);
                        }
                    } else if let Ok(m) = serde_json::from_slice::<EntreeUdp>(&tampon_udp[..n]) {
                        // l'entrée doit venir du numéro et de l'adresse UDP déclarés à la connexion
                        let legitime = m.id != 0
                            && clients
                                .iter()
                                .any(|f| f.id == Some(m.id) && f.udp == Some(src));
                        if legitime {
                            let _ = evts.send(EvtHote::Entree {
                                id: m.id,
                                entree: assainir_entree(m.entree),
                            });
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        if !occupe {
            std::thread::sleep(Duration::from_millis(1));
        }
        occupe = false;
    }
}

enum CmdInvite {
    Arreter,
    Envoyer(MessageInvite),
}

/// Événements d'un invité vers l'application.
pub enum EvtInvite {
    Bienvenue {
        id: u8,
        meta: Box<Meta>,
        modifs: Vec<BlocReseau>,
        temps: f64,
    },
    Bloc(BlocReseau),
    Blocs(Vec<BlocReseau>),
    Nefs(Vec<NefS>),
    Etat(Box<EtatReseau>),
    Ferme(String),
}

/// Client local connecté à un hôte.
pub struct Invite {
    udp: UdpSocket,
    cible: SocketAddr,
    cmd: Sender<CmdInvite>,
    pub evts: Receiver<EvtInvite>,
    pub adresse: String,
    seq: u32,
}

impl Invite {
    /// Se connecte à l'hôte (TCP) et prépare le fil de lecture (TCP + UDP).
    pub fn connecter(adresse: &str, nom: &str) -> Result<Invite, String> {
        let cible = normaliser_adresse(adresse)?;
        let udp = UdpSocket::bind("0.0.0.0:0")
            .map_err(|e| format!("Impossible d'ouvrir le port UDP local : {e}"))?;
        let _ = udp.set_nonblocking(true);
        let port_udp = udp.local_addr().map_err(|e| e.to_string())?.port();
        let tcp = TcpStream::connect_timeout(&cible, Duration::from_secs(3))
            .map_err(|e| format!("Connexion à {cible} impossible : {e}"))?;
        let _ = tcp.set_nodelay(true);
        let mut tcp = tcp;
        let bonjour = Bonjour {
            nom: nom.trim().chars().take(20).collect(),
            udp: port_udp,
        };
        let t = trame(&bonjour)?;
        tcp.write_all(&t)
            .map_err(|e| format!("Envoi de la connexion impossible : {e}"))?;
        let _ = tcp.set_read_timeout(Some(Duration::from_millis(20)));
        let ecoute_udp = udp.try_clone().map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::channel::<CmdInvite>();
        let (etx, erx) = mpsc::channel::<EvtInvite>();
        std::thread::Builder::new()
            .name("fanal-invite".into())
            .spawn(move || client(tcp, ecoute_udp, cible, rx, etx))
            .map_err(|e| e.to_string())?;
        Ok(Invite {
            udp,
            cible,
            cmd: tx,
            evts: erx,
            adresse: cible.to_string(),
            seq: 0,
        })
    }
    pub fn envoyer_entree(&mut self, id: u8, e: &EntreeJoueur) {
        let m = EntreeUdp {
            id,
            seq: self.seq,
            entree: e.clone(),
        };
        self.seq = self.seq.wrapping_add(1);
        if let Ok(j) = serde_json::to_vec(&m) {
            let _ = self.udp.send_to(&j, self.cible);
        }
    }
    /// Envoie un message fiable (sac, panneau ouvert, conteneur) à l'hôte.
    pub fn envoyer_local(&mut self, m: &MessageInvite) {
        let _ = self.cmd.send(CmdInvite::Envoyer(m.clone()));
    }
}
impl Drop for Invite {
    fn drop(&mut self) {
        let _ = self.cmd.send(CmdInvite::Arreter);
    }
}

fn client(
    mut tcp: TcpStream,
    udp: UdpSocket,
    cible: SocketAddr,
    cmd: Receiver<CmdInvite>,
    evts: Sender<EvtInvite>,
) {
    let _ = udp.set_nonblocking(true);
    let mut buf = Vec::new();
    let mut tampon_tcp = [0u8; 8192];
    let mut tampon_udp = [0u8; 65536];
    let mut occupe = false;
    loop {
        match cmd.try_recv() {
            Ok(CmdInvite::Arreter) | Err(mpsc::TryRecvError::Disconnected) => return,
            Ok(CmdInvite::Envoyer(m)) => {
                if let Ok(t) = trame(&m) {
                    let _ = tcp.write_all(&t);
                }
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
        // --- TCP (fiables)
        loop {
            match tcp.read(&mut tampon_tcp) {
                Ok(0) => {
                    let _ = evts.send(EvtInvite::Ferme("L'hôte a fermé la partie.".into()));
                    return;
                }
                Ok(n) => {
                    occupe = true;
                    buf.extend_from_slice(&tampon_tcp[..n]);
                }
                Err(e)
                    if e.kind() == std::io::ErrorKind::WouldBlock
                        || e.kind() == std::io::ErrorKind::TimedOut =>
                {
                    break;
                }
                Err(e) => {
                    let _ = evts.send(EvtInvite::Ferme(format!("Connexion perdue : {e}")));
                    return;
                }
            }
        }
        loop {
            match extraire_trame(&mut buf) {
                Ok(Some(d)) => {
                    occupe = true;
                    match serde_json::from_slice::<MessageHote>(&d) {
                        Ok(MessageHote::Bienvenue {
                            id,
                            meta,
                            modifs,
                            temps,
                        }) => {
                            let _ = evts.send(EvtInvite::Bienvenue {
                                id,
                                meta,
                                modifs,
                                temps,
                            });
                        }
                        Ok(MessageHote::Bloc(b)) => {
                            let _ = evts.send(EvtInvite::Bloc(b));
                        }
                        Ok(MessageHote::Blocs { blocs }) => {
                            let _ = evts.send(EvtInvite::Blocs(blocs));
                        }
                        Ok(MessageHote::Nefs { nefs }) => {
                            let _ = evts.send(EvtInvite::Nefs(nefs));
                        }
                        Ok(MessageHote::Ferme { raison }) => {
                            let _ = evts.send(EvtInvite::Ferme(raison));
                            return;
                        }
                        Err(_) => {}
                    }
                }
                Ok(None) => break,
                Err(e) => {
                    let _ = evts.send(EvtInvite::Ferme(format!("Message invalide : {e}")));
                    return;
                }
            }
        }
        // --- UDP (états de l'hôte)
        loop {
            match udp.recv_from(&mut tampon_udp) {
                Ok((n, src)) => {
                    occupe = true;
                    // seuls les instantanés de l'hôte sont acceptés
                    if src != cible {
                        continue;
                    }
                    if let Ok(e) = serde_json::from_slice::<EtatReseau>(&tampon_udp[..n]) {
                        let _ = evts.send(EvtInvite::Etat(Box::new(e)));
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => break,
            }
        }
        if !occupe {
            std::thread::sleep(Duration::from_millis(1));
        }
        occupe = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread::sleep;

    fn attendre<T>(rx: &Receiver<T>, delai: Duration) -> Option<T> {
        let fin = Instant::now() + delai;
        while Instant::now() < fin {
            if let Ok(v) = rx.try_recv() {
                return Some(v);
            }
            sleep(Duration::from_millis(2));
        }
        None
    }

    #[test]
    fn conteneur_assaini_ou_refuse() {
        let mauvais = ConteneurReseau {
            pos: [1, 2, 3],
            coffre: Some(vec![Stack::new(crate::items::BAIES, 3), Stack::new(999, 1)]),
            fourneau: None,
        };
        assert!(mauvais.assainir().is_none(), "objet inconnu refusé");
        let coffre = ConteneurReseau {
            pos: [1, 2, 3],
            coffre: Some(vec![
                Stack::new(crate::items::BAIES, 3),
                Stack::new(crate::blocks::PL_AUBIER as u16, 1),
            ]),
            fourneau: None,
        };
        let ch = coffre.assainir().unwrap().coffre.unwrap();
        assert_eq!(ch.len(), 27, "coffre complété à 27 cases");
        assert_eq!(ch[0].n, 3);
        assert_eq!(ch[1].id, crate::blocks::PL_AUBIER as u16);
        let trop = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![Stack::default(); 28]),
            fourneau: None,
        };
        assert!(trop.assainir().is_none());
        let deux = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![]),
            fourneau: Some(Furnace::default()),
        };
        assert!(deux.assainir().is_none(), "un seul type de conteneur");
        let trop_pile = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![Stack::new(crate::items::BAIES, 65)]),
            fourneau: None,
        };
        assert!(trop_pile.assainir().is_none(), "pile au-delà du maximum");
        let four = ConteneurReseau {
            pos: [4, 5, 6],
            coffre: None,
            fourneau: Some(Furnace {
                s: [
                    Stack::new(crate::items::CUIVRE_BRUT, 7),
                    Stack::new(crate::items::HOUILLE, 2),
                    Stack::default(),
                ],
                burn: 5000.0,
                burn_max: 5000.0,
                cook: 99.0,
            }),
        };
        let f = four.assainir().unwrap().fourneau.unwrap();
        assert!(f.burn <= f.burn_max && f.burn_max <= 1000.0 && f.cook <= crate::survie::COOK);
        assert_eq!(f.s[0].n, 7);
        let nan = ConteneurReseau {
            pos: [0; 3],
            coffre: None,
            fourneau: Some(Furnace {
                burn: f32::NAN,
                ..Default::default()
            }),
        };
        assert!(nan.assainir().is_none());
    }

    #[test]
    fn entree_reseau_assainie() {
        let e = assainir_entree(EntreeJoueur {
            avant: 9,
            cote: -7,
            regard: [1.0e38, -1.0e38],
            molette: 1.0e38,
            ..Default::default()
        });
        assert_eq!((e.avant, e.cote), (1, -1));
        assert_eq!(e.regard, [4000.0, -4000.0]);
        assert_eq!(e.molette, 10.0);
        let e = assainir_entree(EntreeJoueur {
            regard: [f32::NAN, f32::INFINITY],
            molette: f32::NAN,
            ..Default::default()
        });
        assert_eq!(e.regard, [0.0, 0.0]);
        assert_eq!(e.molette, 0.0);
    }

    #[test]
    fn udp_hote_refuse_une_autre_source_ou_un_autre_numero() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = UdpSocket::bind("127.0.0.1:0").unwrap();
        let port_inv = inv.local_addr().unwrap().port();
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let t = trame(&Bonjour {
            nom: "Invite".into(),
            udp: port_inv,
        })
        .unwrap();
        tcp.write_all(&t).unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        let message =
            |entree: EntreeJoueur| serde_json::to_vec(&EntreeUdp { id, seq: 0, entree }).unwrap();
        let j = message(EntreeJoueur {
            avant: 1,
            regard: [1.0, 2.0],
            ..Default::default()
        });
        inv.send_to(&j, ("127.0.0.1", port)).unwrap();
        let (recu_id, recu) = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Entree { id, entree }) => break (id, entree),
                Some(_) => continue,
                None => panic!("entrée légitime non reçue"),
            }
        };
        assert_eq!(recu_id, id);
        assert_eq!(recu.regard, [1.0, 2.0]);
        // même numéro, autre port : refusé
        let intrus = UdpSocket::bind("127.0.0.1:0").unwrap();
        intrus.send_to(&j, ("127.0.0.1", port)).unwrap();
        assert!(
            attendre(&hote.evts, Duration::from_millis(200)).is_none(),
            "une entrée d'une autre source doit être ignorée"
        );
        // bonne source, autre numéro : refusé
        let autre = serde_json::to_vec(&EntreeUdp {
            id: id.wrapping_add(1),
            seq: 0,
            entree: EntreeJoueur::default(),
        })
        .unwrap();
        inv.send_to(&autre, ("127.0.0.1", port)).unwrap();
        assert!(
            attendre(&hote.evts, Duration::from_millis(200)).is_none(),
            "une entrée pour un autre joueur doit être ignorée"
        );
        // valeurs démesurées : bornées avant d'atteindre la simulation
        let enorme = message(EntreeJoueur {
            regard: [1.0e38, -1.0e38],
            molette: 1.0e38,
            ..Default::default()
        });
        inv.send_to(&enorme, ("127.0.0.1", port)).unwrap();
        let recu = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Entree { entree, .. }) => break entree,
                Some(_) => continue,
                None => panic!("entrée bornée non reçue"),
            }
        };
        assert_eq!(recu.regard, [4000.0, -4000.0]);
        assert_eq!(recu.molette, 10.0);
        drop(tcp);
    }

    #[test]
    fn udp_invite_refuse_un_instantane_etranger() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Invite").unwrap();
        // l'application hôte répond à la connexion par un message de bienvenue
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        hote.envoyer(
            Some(id),
            &MessageHote::Bienvenue {
                id,
                meta: Box::new(Meta::default()),
                modifs: vec![],
                temps: 0.0,
            },
        );
        let bienvenue = loop {
            match attendre(&inv.evts, Duration::from_secs(3)) {
                Some(EvtInvite::Bienvenue { .. }) => break true,
                Some(_) => continue,
                None => break false,
            }
        };
        assert!(bienvenue, "accueil de l'hôte non reçu");
        let port_invite = inv.udp.local_addr().unwrap().port();
        let intrus = UdpSocket::bind("127.0.0.1:0").unwrap();
        let faux = serde_json::to_vec(&EtatReseau {
            tick: 777,
            ..Default::default()
        })
        .unwrap();
        intrus.send_to(&faux, ("127.0.0.1", port_invite)).unwrap();
        let vu = attendre(&inv.evts, Duration::from_millis(250));
        assert!(
            !matches!(vu, Some(EvtInvite::Etat(_))),
            "un instantané d'une autre source doit être ignoré"
        );
        hote.envoyer_etat(&EtatReseau {
            tick: 42,
            ..Default::default()
        });
        let mut vu_42 = false;
        let mut vu_777 = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !vu_42 {
            if let Ok(EvtInvite::Etat(e)) = inv.evts.try_recv() {
                vu_777 |= e.tick == 777;
                vu_42 |= e.tick == 42;
            } else {
                sleep(Duration::from_millis(2));
            }
        }
        assert!(vu_42, "instantané de l'hôte non reçu");
        assert!(!vu_777, "l'instantané étranger n'est jamais remonté");
    }
}
