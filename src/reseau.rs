//! Multijoueur, réseau local ou Internet : l'hôte fait autorité, l'invité envoie ses entrées.
//!
//! - TCP : arrivée d'un invité (`Bonjour`), monde initial (`Bienvenue`), blocs modifiés.
//! - UDP : entrées de l'invité vers l'hôte, états de l'hôte vers les invités.
//! - Internet : l'hôte ouvre son port sur la box en UPnP (`crate::upnp`) ; l'invité
//!   peut traverser sa propre box par NAT : l'hôte retient l'adresse UDP réelle
//!   du premier paquet reçu de l'adresse TCP de l'invité.
//!
//! Aucune dépendance réseau : `std::net` et `serde_json` suffisent.
use crate::entree_simulation::EntreeSimulation;
use crate::etat_partie::{Meta, Open, COOK};
use crate::stats::StatsReseau;
use crate::upnp::ResultatOuvrir;
use glam::IVec3;
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

// Noyau autonome extrait dans `fanal-protocol` (P3.1-C1) : les chemins
// `crate::reseau::…` existants restent valables via ces réexports.
pub use crate::etat_partie::RoleJeu;
pub(crate) use fanal_protocol::classer_instantane;
#[cfg(feature = "robot")]
pub(crate) use fanal_protocol::instantane_plus_recent;
use fanal_protocol::{extraire_trame, trame, Furnace, NefS, Stack};
pub use fanal_protocol::{
    BarqueReseau, BlocReseau, ConteneurReseau, DardReseau, DropReseau, EntreeJoueur, EntreeUdp,
    EtatJoueur, EtatLocalInvite, EtatReseau, LeviReseau, MessageInvite, MobReseau, NefReseau,
    PanneauReseau, MAX_JOUEURS, PORT_DEFAUT, VERSION_PROTOCOLE,
};

/// Message de recherche d'hôtes sur le réseau local (UDP, port de l'hôte).
const MAGIE_DECOUVERTE: &[u8] = b"FANAL_DECOUVERTE_V1";

/// Construit l'entrée réseau depuis l'entrée neutre du client (sans winit).
///
/// Remplace l'ancienne méthode `EntreeJoueur::depuis_commandes` : la conversion
/// dépend d'`EntreeSimulation` et reste donc dans `fanal`.
pub fn entree_depuis_commandes(i: &EntreeSimulation) -> EntreeJoueur {
    EntreeJoueur {
        avant: i.avant,
        cote: i.cote,
        saut: i.saut,
        saut_presse: i.saut_presse,
        accroupi: i.accroupi,
        courir: i.courir,
        gauche: i.gauche,
        droite: i.droite,
        gauche_pressee: i.gauche_pressee,
        droite_pressee: i.droite_pressee,
        milieu_presse: i.milieu_presse,
        molette: i.molette,
        regard: i.regard,
        case: i.case_valide().map_or(-1, |c| c as i8),
        lacher: i.lacher,
        allumer: i.allumer,
        annuler: i.annuler,
        forme: i.forme,
        vol: i.vol,
        renaitre: false,
    }
}

/// Reconstruit l'entrée neutre pour la simulation de l'hôte.
///
/// Remplace l'ancienne méthode `EntreeJoueur::vers_commandes` : la conversion
/// dépend d'`EntreeSimulation` et reste donc dans `fanal`. Les actions absentes du
/// protocole (barre, amarrer, sortir, accroupi pressé) restent fausses, comme avant ;
/// `saut_presse` n'est gardé que si le saut est tenu (même règle que l'ancien
/// `vers_input`).
pub fn entree_vers_commandes(e: &EntreeJoueur) -> EntreeSimulation {
    EntreeSimulation {
        avant: e.avant,
        cote: e.cote,
        saut: e.saut,
        saut_presse: e.saut && e.saut_presse,
        accroupi: e.accroupi,
        courir: e.courir,
        gauche: e.gauche,
        droite: e.droite,
        gauche_pressee: e.gauche_pressee,
        droite_pressee: e.droite_pressee,
        milieu_presse: e.milieu_presse,
        molette: e.molette,
        regard: e.regard,
        case: (0..9).contains(&e.case).then_some(e.case as u8),
        lacher: e.lacher,
        allumer: e.allumer,
        annuler: e.annuler,
        forme: e.forme,
        vol: e.vol,
        ..Default::default()
    }
}

/// Convertit le panneau ouvert du jeu en panneau réseau.
///
/// Remplace l'ancienne méthode `PanneauReseau::depuis`, qui dépend d'`Open`
/// (`crate::etat_partie`) et de `glam::IVec3` : la conversion reste donc dans `fanal`.
pub fn panneau_depuis_open(o: Option<Open>) -> PanneauReseau {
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

/// Convertit un panneau réseau en panneau du jeu.
///
/// Remplace l'ancienne méthode `PanneauReseau::vers`, qui dépend d'`Open` et de
/// `glam::IVec3` : la conversion reste donc dans `fanal`.
pub fn panneau_vers_open(p: PanneauReseau) -> Option<Open> {
    match p {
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

/// Vérifie et nettoie un conteneur venu d'un invité : un seul type, une taille
/// raisonnable, des piles connues et des minuteries finies. `None` si invalide.
///
/// Remplace l'ancienne méthode `ConteneurReseau::assainir` : la validation dépend
/// des règles du jeu (`assainir_pile`, `COOK`) et reste dans `fanal`.
pub fn assainir_conteneur(c: &ConteneurReseau) -> Option<ConteneurReseau> {
    match (&c.coffre, &c.fourneau) {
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
                pos: c.pos,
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
            let cook = f.cook.clamp(0.0, COOK);
            Some(ConteneurReseau {
                pos: c.pos,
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

/// Messages fiables de l'hôte vers un invité (TCP).
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "t")]
pub enum MessageHote {
    Bienvenue {
        id: u8,
        meta: Box<Meta>,
        modifs: Vec<BlocReseau>,
        temps: f64,
        /// version du protocole de l'hôte ; absente (0) chez les hôtes antérieurs
        #[serde(default)]
        proto: u16,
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
    /// instantané de repli quand l'UDP de l'invité ne passe pas (réseau filtré)
    Etat(Box<EtatReseau>),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Bonjour {
    nom: String,
    udp: u16,
    /// version du protocole du client ; absente (0) chez les clients antérieurs
    #[serde(default)]
    proto: u16,
}

/// Raison envoyée à un client dont la version du protocole diffère de celle du serveur.
fn refus_version(proto_serveur: u16, proto_client: u16) -> String {
    format!(
        "Version du protocole incompatible (serveur {proto_serveur}, client {proto_client}). Mettez FANAL à jour des deux côtés."
    )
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
    Envoyer {
        cible: Option<u8>,
        msg: MessageHote,
    },
    Etat(Box<EtatReseau>),
    /// un instantané par invité (lot F5) : chaque destinataire reçoit le sien
    EtatsPour(Vec<(u8, EtatReseau)>),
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

/// Serveur : écoute en TCP et en UDP sur le même port, en local et sur Internet.
pub struct Hote {
    cmd: Sender<CmdHote>,
    pub evts: Receiver<EvtHote>,
    pub port: u16,
    /// adresse sur le réseau local
    pub adresse: String,
    pub joueurs: Vec<(u8, String)>,
    /// résultat de l'ouverture automatique du port sur la box (thread de fond)
    pub upnp: Option<Receiver<ResultatOuvrir>>,
    /// compteurs réseau de l'hôte (lot P2), partagés avec le fil `fanal-hote`
    pub stats: Arc<StatsReseau>,
}

impl Hote {
    pub fn demarrer_nomme(port: u16, nom: &str) -> Result<Hote, String> {
        Hote::demarrer_avec(port, nom, true)
    }
    /// Comme `demarrer_nomme` ; `avec_upnp` faux n'ouvre pas le port sur la box
    /// (serveur dédié sans accès à la passerelle). Le protocole ne change pas.
    pub fn demarrer_avec(port: u16, nom: &str, avec_upnp: bool) -> Result<Hote, String> {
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
        let stats = Arc::new(StatsReseau::new());
        let stats_fil = stats.clone();
        std::thread::Builder::new()
            .name("fanal-hote".into())
            .spawn(move || serveur(tcp, udp, rx, etx, nom_serveur, port, stats_fil))
            .map_err(|e| e.to_string())?;
        // port 0 : essai local, pas de box à configurer ; sinon UPnP en arrière-plan
        let upnp = (avec_upnp && port != 0).then(|| {
            let (utx, urx) = mpsc::channel::<ResultatOuvrir>();
            let _ = std::thread::Builder::new()
                .name("fanal-upnp".into())
                .spawn(move || {
                    let _ = utx.send(crate::upnp::ouvrir(port));
                });
            urx
        });
        Ok(Hote {
            cmd: tx,
            evts: erx,
            port,
            adresse,
            joueurs: vec![],
            upnp,
            stats,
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
    /// Envoie à chaque invité son instantané filtré (lot F5) : même cadence et même
    /// transport que `envoyer_etat` (UDP, repli TCP, TCP au-delà de 60 000 octets).
    pub fn envoyer_etats_pour(&self, etats: &[(u8, EtatReseau)]) {
        let _ = self.cmd.send(CmdHote::EtatsPour(etats.to_vec()));
    }
}
impl Drop for Hote {
    fn drop(&mut self) {
        let _ = self.cmd.send(CmdHote::Arreter);
        if self.port != 0 {
            // retire la redirection sur la box sans bloquer la fermeture du jeu
            let port = self.port;
            let _ = std::thread::Builder::new()
                .name("fanal-upnp-fermer".into())
                .spawn(move || crate::upnp::fermer(port));
        }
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

/// Nombre maximal de connexions TCP acceptées sans `Bonjour` valide en même temps.
const MAX_CONNEXIONS_EN_ATTENTE: usize = 8;
/// Délai laissé à un nouveau client TCP pour envoyer son `Bonjour`.
const DELAI_BONJOUR: Duration = Duration::from_secs(2);
/// Taille maximale du tampon d'un client avant l'accueil (un `Bonjour` tient en quelques octets).
const TAILLE_MAX_BONJOUR: usize = 64 * 1024;
/// Nombre maximal d'entrées appliquées par seconde et par invité (très au-dessus de 120 Hz).
const ENTREES_MAX_PAR_SECONDE: u32 = 600;
/// Délai sans aucune activité reçue d'un invité accueilli avant de le fermer (lot F6).
const DELAI_INACTIVITE: Duration = Duration::from_secs(30);
/// Plafond du tampon d'envoi TCP d'un client (lot F6) : au-delà, le client est
/// fermé (lecteur trop lent). Une trame seule plus grande que le plafond reste
/// acceptée quand le tampon est vide (une trame valide fait au plus 16 Mio).
const PLAFOND_BUF_OUT: usize = 1024 * 1024;

/// Limiteur à fenêtre fixe d'une seconde pour les entrées d'un invité.
struct LimiteurEntrees {
    debut: Instant,
    compte: u32,
}

impl LimiteurEntrees {
    fn new(debut: Instant) -> LimiteurEntrees {
        LimiteurEntrees { debut, compte: 0 }
    }

    fn autorise(&mut self, maintenant: Instant) -> bool {
        if maintenant.saturating_duration_since(self.debut) >= Duration::from_secs(1) {
            self.debut = maintenant;
            self.compte = 0;
        }
        if self.compte >= ENTREES_MAX_PAR_SECONDE {
            return false;
        }
        self.compte += 1;
        true
    }
}

struct FluxClient {
    tcp: TcpStream,
    buf_in: Vec<u8>,
    buf_out: Vec<u8>,
    id: Option<u8>,
    nom: String,
    udp: Option<SocketAddr>,
    /// l'invité passe par TCP (son UDP est filtré)
    tcp_etat: bool,
    /// numéro de la dernière entrée appliquée (UDP et repli TCP confondus)
    dernier_seq: Option<u32>,
    /// instant d'acceptation TCP (limite le délai d'accueil)
    depuis: Instant,
    /// limite de fréquence des entrées reçues de ce client
    limiteur: LimiteurEntrees,
    /// dernière activité reçue du client (trame TCP, paquet UDP légitime, accueil)
    derniere_activite: Instant,
    /// tampon d'envoi saturé : lecteur trop lent, client à fermer (lot F6)
    sature: bool,
}

/// Ajoute une trame au tampon d'envoi TCP d'un client sans dépasser le plafond.
/// Rend `false` (et marque le client saturé) si le tampon non vide dépasserait le
/// plafond ; une trame seule plus grande est acceptée quand le tampon est vide.
fn pousser_sortie(f: &mut FluxClient, t: &[u8], plafond: usize) -> bool {
    if f.sature {
        return false;
    }
    if !f.buf_out.is_empty() && f.buf_out.len() + t.len() > plafond {
        f.sature = true;
        return false;
    }
    f.buf_out.extend_from_slice(t);
    true
}

/// Vrai si `seq` est plus récent que la dernière entrée appliquée de ce client.
/// La même entrée peut arriver deux fois (UDP puis repli TCP, ou l'inverse) :
/// elle ne doit être appliquée qu'une seule fois (regard, clics, renaissance).
fn entree_plus_recente(f: &mut FluxClient, seq: u32) -> bool {
    match f.dernier_seq {
        Some(d) if (seq.wrapping_sub(d) as i32) <= 0 => false,
        _ => {
            f.dernier_seq = Some(seq);
            true
        }
    }
}

/// Sérialise un instantané et l'envoie aux clients concernés (tous si `cible` est
/// `None`, sinon le seul invité de ce numéro) : UDP si possible, sinon repli TCP ou
/// TCP au-delà de 60 000 octets. Utilisé par `CmdHote::Etat` et `CmdHote::EtatsPour`.
fn diffuser_etat(
    clients: &mut [FluxClient],
    udp: &UdpSocket,
    cible: Option<u8>,
    etat: &EtatReseau,
    stats: &StatsReseau,
    plafond_buf_out: usize,
) {
    if let Some(c) = cible {
        if !clients.iter().any(|f| f.id == Some(c)) {
            return;
        }
    }
    // durée de sérialisation de l'instantané (lot P2)
    let t0 = Instant::now();
    let serialise = serde_json::to_vec(etat);
    stats.serie(t0.elapsed().as_nanos() as u64);
    let Ok(j) = serialise else {
        return;
    };
    let mut tcp: Option<Vec<u8>> = None;
    for f in clients.iter_mut() {
        if f.id.is_none() || f.sature || cible.is_some_and(|c| f.id != Some(c)) {
            continue;
        }
        // un datagramme UDP tient dans 65 507 octets : au-delà, ou si l'UDP
        // de l'invité ne passe pas, l'instantané part par TCP
        if !f.tcp_etat && j.len() <= 60_000 {
            if let Some(a) = f.udp.filter(|a| a.port() != 0) {
                if let Ok(n) = udp.send_to(&j, a) {
                    stats.udp_envoye(n);
                    stats.message_envoye();
                }
                continue;
            }
        }
        if j.len() > 60_000 {
            stats.etat_tcp_lourd();
        }
        if tcp.is_none() {
            tcp = trame(&MessageHote::Etat(Box::new(etat.clone()))).ok();
        }
        if let Some(t) = &tcp {
            if pousser_sortie(f, t, plafond_buf_out) {
                stats.message_envoye();
            }
        }
    }
}

/// Réglages du serveur local transmis au fil `fanal-hote`.
struct ContexteHote {
    evts: Sender<EvtHote>,
    nom: String,
    port: u16,
    stats: Arc<StatsReseau>,
    delai_inactivite: Duration,
    plafond_buf_out: usize,
}

fn serveur(
    tcp: TcpListener,
    udp: UdpSocket,
    cmd: Receiver<CmdHote>,
    evts: Sender<EvtHote>,
    nom: String,
    port: u16,
    stats: Arc<StatsReseau>,
) {
    serveur_avec(
        tcp,
        udp,
        cmd,
        ContexteHote {
            evts,
            nom,
            port,
            stats,
            delai_inactivite: DELAI_INACTIVITE,
            plafond_buf_out: PLAFOND_BUF_OUT,
        },
    );
}

fn serveur_avec(tcp: TcpListener, udp: UdpSocket, cmd: Receiver<CmdHote>, ctx: ContexteHote) {
    let ContexteHote {
        evts,
        nom,
        port,
        stats,
        delai_inactivite,
        plafond_buf_out,
    } = ctx;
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
                            stats.message_envoye();
                        }
                        let _ = f.tcp.flush();
                    }
                    return;
                }
                CmdHote::Envoyer { cible, msg } => {
                    let Ok(t) = trame(&msg) else { continue };
                    for f in &mut clients {
                        if f.id.is_some()
                            && !f.sature
                            && (cible.is_none() || f.id == cible)
                            && pousser_sortie(f, &t, plafond_buf_out)
                        {
                            stats.message_envoye();
                        }
                    }
                }
                CmdHote::Etat(etat) => {
                    diffuser_etat(
                        &mut clients,
                        &udp,
                        None,
                        etat.as_ref(),
                        &stats,
                        plafond_buf_out,
                    );
                }
                CmdHote::EtatsPour(etats) => {
                    // lot F5 : un instantané filtré par invité (même tick, même JSON)
                    for (id, etat) in &etats {
                        diffuser_etat(&mut clients, &udp, Some(*id), etat, &stats, plafond_buf_out);
                    }
                }
            }
            occupe = true;
        }
        // --- arrivées TCP
        loop {
            match tcp.accept() {
                Ok((s, addr)) => {
                    if clients.iter().filter(|f| f.id.is_none()).count()
                        >= MAX_CONNEXIONS_EN_ATTENTE
                    {
                        // trop de connexions non accueillies : on ferme tout de suite
                        occupe = true;
                        continue;
                    }
                    let maintenant = Instant::now();
                    let _ = s.set_nonblocking(true);
                    let _ = s.set_nodelay(true);
                    clients.push(FluxClient {
                        tcp: s,
                        buf_in: vec![],
                        buf_out: vec![],
                        id: None,
                        nom: String::new(),
                        // port 0 : on attend le premier paquet UDP de cet invité pour
                        // connaître son adresse réelle (celle que sa box a ouverte).
                        udp: Some(SocketAddr::new(addr.ip(), 0)),
                        tcp_etat: false,
                        dernier_seq: None,
                        depuis: maintenant,
                        limiteur: LimiteurEntrees::new(maintenant),
                        derniere_activite: maintenant,
                        sature: false,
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
            if f.id.is_none() && f.depuis.elapsed() > DELAI_BONJOUR {
                a_retirer.push(idx);
                occupe = true;
                continue;
            }
            // lot F6 : lecteur trop lent, tampon d'envoi au-delà du plafond
            if f.sature {
                a_retirer.push(idx);
                occupe = true;
                continue;
            }
            let mut t = [0u8; 4096];
            let mut erreur = false;
            let mut inactif = false;
            // lot F6 : invité accueilli sans aucun trafic depuis le délai d'inactivité
            if f.id.is_some() && f.derniere_activite.elapsed() > delai_inactivite {
                if let Ok(t) = trame(&MessageHote::Ferme {
                    raison: "Déconnecté pour inactivité.".into(),
                }) {
                    if pousser_sortie(f, &t, plafond_buf_out) {
                        stats.message_envoye();
                    }
                }
                erreur = true;
                inactif = true;
                occupe = true;
            }
            loop {
                if inactif {
                    break;
                }
                match f.tcp.read(&mut t) {
                    Ok(0) => {
                        erreur = true;
                        break;
                    }
                    Ok(n) => {
                        f.buf_in.extend_from_slice(&t[..n]);
                        f.derniere_activite = Instant::now();
                        stats.tcp_recu(n);
                        occupe = true;
                        if f.id.is_none() && f.buf_in.len() > TAILLE_MAX_BONJOUR {
                            erreur = true;
                            break;
                        }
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
                if inactif {
                    break;
                }
                match extraire_trame(&mut f.buf_in) {
                    Ok(Some(d)) => {
                        occupe = true;
                        stats.message_recu();
                        if f.id.is_none() {
                            let Ok(b) = serde_json::from_slice::<Bonjour>(&d) else {
                                erreur = true;
                                break;
                            };
                            if b.udp == 0 {
                                erreur = true;
                                break;
                            }
                            // version du protocole : refus clair avant toute attribution de place
                            if b.proto != VERSION_PROTOCOLE {
                                if let Ok(t) = trame(&MessageHote::Ferme {
                                    raison: refus_version(VERSION_PROTOCOLE, b.proto),
                                }) {
                                    f.buf_out.extend_from_slice(&t);
                                    stats.message_envoye();
                                }
                                erreur = true;
                                break;
                            }
                            let Some(id) = (1..MAX_JOUEURS).find(|i| libre[*i]) else {
                                if let Ok(t) = trame(&MessageHote::Ferme {
                                    raison: "Partie complète (4 joueurs au maximum).".into(),
                                }) {
                                    f.buf_out.extend_from_slice(&t);
                                    stats.message_envoye();
                                }
                                erreur = true;
                                break;
                            };
                            libre[id] = false;
                            f.id = Some(id as u8);
                            stats.joueur_ajoute();
                            let propre: String =
                                b.nom.chars().filter(|c| !c.is_control()).take(20).collect();
                            f.nom = if propre.trim().is_empty() {
                                format!("Joueur {}", id + 1)
                            } else {
                                propre
                            };
                            let _ = evts.send(EvtHote::Connexion {
                                id: id as u8,
                                nom: f.nom.clone(),
                            });
                        } else if let Ok(m) = serde_json::from_slice::<MessageInvite>(&d) {
                            if let Some(id) = f.id {
                                if let MessageInvite::Entree(e) = m {
                                    // repli TCP de l'entrée : l'UDP de cet invité ne passe pas
                                    let (eid, eseq) = (e.id(), e.seq());
                                    if eid == id
                                        && entree_plus_recente(f, eseq)
                                        && f.limiteur.autorise(Instant::now())
                                    {
                                        if !f.tcp_etat {
                                            stats.repli_tcp();
                                        }
                                        f.tcp_etat = true;
                                        let _ = evts.send(EvtHote::Entree {
                                            id,
                                            entree: assainir_entree(e.into_entree()),
                                        });
                                    }
                                } else {
                                    let _ = evts.send(EvtHote::Message { id, msg: m });
                                }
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
                        stats.tcp_envoye(n);
                        occupe = true;
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => {
                        erreur = true;
                        break;
                    }
                }
            }
            if erreur || f.sature {
                a_retirer.push(idx);
            }
        }
        for idx in a_retirer.into_iter().rev() {
            let f = clients.swap_remove(idx);
            if let Some(id) = f.id {
                if (id as usize) < MAX_JOUEURS {
                    libre[id as usize] = true;
                }
                stats.joueur_retire();
                let _ = evts.send(EvtHote::Deconnexion { id, nom: f.nom });
            }
            occupe = true;
        }
        // --- entrées UDP des invités
        loop {
            match udp.recv_from(&mut tampon_udp) {
                Ok((n, src)) => {
                    occupe = true;
                    stats.udp_recu(n);
                    if &tampon_udp[..n] == MAGIE_DECOUVERTE {
                        stats.message_recu();
                        if let Ok(j) = serde_json::to_vec(&AnnonceHote {
                            nom: nom.clone(),
                            port,
                        }) {
                            if let Ok(m) = udp.send_to(&j, src) {
                                stats.udp_envoye(m);
                                stats.message_envoye();
                            }
                        }
                    } else if let Ok(m) = serde_json::from_slice::<EntreeUdp>(&tampon_udp[..n]) {
                        stats.message_recu();
                        // L'entrée doit venir de l'adresse IP TCP de l'invité. Son premier
                        // paquet UDP fixe son adresse réelle : derrière une box, le port
                        // annoncé n'est pas le port public, mais la boîte NAT accepte
                        // la réponse de l'hôte vers l'adresse d'où le paquet est parti.
                        let mut legitime = false;
                        let mut acceptee = false;
                        let mid = m.id();
                        let mseq = m.seq();
                        if mid != 0 {
                            if let Some(f) = clients.iter_mut().find(|f| {
                                f.id == Some(mid) && f.udp.is_some_and(|a| a.ip() == src.ip())
                            }) {
                                if f.udp.is_some_and(|a| a.port() == 0) {
                                    f.udp = Some(src);
                                }
                                legitime = f.udp == Some(src);
                                if legitime {
                                    // l'UDP passe : on reprend les instantanés par UDP
                                    f.derniere_activite = Instant::now();
                                    f.tcp_etat = false;
                                    acceptee = entree_plus_recente(f, mseq)
                                        && f.limiteur.autorise(Instant::now());
                                }
                            }
                        }
                        if legitime && acceptee {
                            let _ = evts.send(EvtHote::Entree {
                                id: mid,
                                entree: assainir_entree(m.into_entree()),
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
    debut: Instant,
    /// instant (ms depuis `debut`) du dernier instantané reçu par UDP
    dernier_udp: Arc<AtomicU64>,
    /// compteurs réseau de l'invité (lot P2), partagés avec le fil `fanal-invite`
    pub stats: Arc<StatsReseau>,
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
            proto: VERSION_PROTOCOLE,
        };
        let t = trame(&bonjour)?;
        tcp.write_all(&t)
            .map_err(|e| format!("Envoi de la connexion impossible : {e}"))?;
        let _ = tcp.set_nonblocking(true);
        let ecoute_udp = udp.try_clone().map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::channel::<CmdInvite>();
        let (etx, erx) = mpsc::channel::<EvtInvite>();
        let debut = Instant::now();
        let dernier_udp = Arc::new(AtomicU64::new(0));
        let suivi = dernier_udp.clone();
        let stats = Arc::new(StatsReseau::new());
        let stats_fil = stats.clone();
        std::thread::Builder::new()
            .name("fanal-invite".into())
            .spawn(move || client(tcp, ecoute_udp, cible, rx, etx, debut, suivi, stats_fil))
            .map_err(|e| e.to_string())?;
        Ok(Invite {
            udp,
            cible,
            cmd: tx,
            evts: erx,
            adresse: cible.to_string(),
            seq: 0,
            debut,
            dernier_udp,
            stats,
        })
    }
    fn entree(&mut self, id: u8, e: &EntreeJoueur) -> EntreeUdp {
        let m = EntreeUdp::new(id, self.seq, e.clone());
        self.seq = self.seq.wrapping_add(1);
        m
    }
    /// Vrai si les instantanés de l'hôte arrivent encore par UDP.
    pub fn udp_actif(&self) -> bool {
        let last = self.dernier_udp.load(Ordering::Relaxed);
        last != 0 && (self.debut.elapsed().as_millis() as u64).saturating_sub(last) < 800
    }
    /// Envoie l'entrée par UDP, et aussi par TCP quand les instantanés UDP de l'hôte
    /// n'arrivent plus (repli). Le même numéro de séquence sert aux deux chemins :
    /// l'hôte n'applique l'entrée qu'une seule fois.
    pub fn envoyer_entree(&mut self, id: u8, e: &EntreeJoueur) {
        let m = self.entree(id, e);
        if let Ok(j) = serde_json::to_vec(&m) {
            if let Ok(n) = self.udp.send_to(&j, self.cible) {
                self.stats.udp_envoye(n);
                self.stats.message_envoye();
            }
        }
        if !self.udp_actif() {
            // repli TCP : les instantanés UDP de l'hôte n'arrivent pas (réseau filtré)
            self.envoyer_local(&MessageInvite::Entree(m));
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
    debut: Instant,
    dernier_udp: Arc<AtomicU64>,
    stats: Arc<StatsReseau>,
) {
    let _ = udp.set_nonblocking(true);
    let mut buf = Vec::new();
    let mut buf_out: Vec<u8> = Vec::new();
    let mut tampon_tcp = [0u8; 8192];
    let mut tampon_udp = [0u8; 65536];
    let mut occupe = false;
    // dernier tick d'instantané accepté, UDP et repli TCP confondus
    let mut dernier_etat: Option<u32> = None;
    loop {
        // toutes les commandes en attente, sans bloquer : le repli TCP reste fluide
        loop {
            match cmd.try_recv() {
                Ok(CmdInvite::Arreter) | Err(mpsc::TryRecvError::Disconnected) => return,
                Ok(CmdInvite::Envoyer(m)) => {
                    if let Ok(t) = trame(&m) {
                        // lot F6 : hôte qui ne lit plus, tampon d'envoi plafonné
                        if !buf_out.is_empty() && buf_out.len() + t.len() > PLAFOND_BUF_OUT {
                            let _ = evts.send(EvtInvite::Ferme(
                                "Connexion perdue : tampon d'envoi saturé.".into(),
                            ));
                            return;
                        }
                        buf_out.extend_from_slice(&t);
                        stats.message_envoye();
                        occupe = true;
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        // --- écriture TCP des messages fiables
        while !buf_out.is_empty() {
            match tcp.write(&buf_out) {
                Ok(0) => {
                    let _ = evts.send(EvtInvite::Ferme("L'hôte a fermé la partie.".into()));
                    return;
                }
                Ok(n) => {
                    buf_out.drain(..n);
                    stats.tcp_envoye(n);
                    occupe = true;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e) => {
                    let _ = evts.send(EvtInvite::Ferme(format!("Connexion perdue : {e}")));
                    return;
                }
            }
        }
        // --- TCP (fiables)
        // lot F6 : une fin TCP est signalée après traitement des trames déjà lues,
        // pour ne pas perdre un `Ferme` motivé (inactivité, arrêt) écrit juste avant.
        let mut fin_tcp = false;
        loop {
            match tcp.read(&mut tampon_tcp) {
                Ok(0) => {
                    fin_tcp = true;
                    break;
                }
                Ok(n) => {
                    occupe = true;
                    buf.extend_from_slice(&tampon_tcp[..n]);
                    stats.tcp_recu(n);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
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
                    stats.message_recu();
                    // durée de désérialisation (lot P2) : seul `Etat` est compté
                    let t_parse = Instant::now();
                    let message = serde_json::from_slice::<MessageHote>(&d);
                    let parse_ns = t_parse.elapsed().as_nanos() as u64;
                    match message {
                        Ok(MessageHote::Bienvenue {
                            id,
                            meta,
                            modifs,
                            temps,
                            proto,
                        }) => {
                            // hôte d'une autre version (0 : hôte antérieur sans champ proto)
                            if proto != VERSION_PROTOCOLE {
                                let _ = evts.send(EvtInvite::Ferme(refus_version(
                                    proto,
                                    VERSION_PROTOCOLE,
                                )));
                                return;
                            }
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
                        Ok(MessageHote::Etat(e)) => {
                            match classer_instantane(dernier_etat, e.tick) {
                                Some(genre) => stats.instantane_ignore(genre),
                                None => {
                                    dernier_etat = Some(e.tick);
                                    stats.instantane_accepte(d.len(), parse_ns);
                                    let _ = evts.send(EvtInvite::Etat(e));
                                }
                            }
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
        if fin_tcp {
            let _ = evts.send(EvtInvite::Ferme("L'hôte a fermé la partie.".into()));
            return;
        }
        // --- UDP (états de l'hôte)
        loop {
            match udp.recv_from(&mut tampon_udp) {
                Ok((n, src)) => {
                    occupe = true;
                    stats.udp_recu(n);
                    // seuls les instantanés de l'hôte sont acceptés
                    if src != cible {
                        continue;
                    }
                    let t_deser = Instant::now();
                    let etat = serde_json::from_slice::<EtatReseau>(&tampon_udp[..n]);
                    let deser_ns = t_deser.elapsed().as_nanos() as u64;
                    if let Ok(e) = etat {
                        stats.message_recu();
                        dernier_udp.store(debut.elapsed().as_millis() as u64, Ordering::Relaxed);
                        // un paquet UDP valide prouve que l'UDP passe, même s'il est obsolète
                        match classer_instantane(dernier_etat, e.tick) {
                            Some(genre) => stats.instantane_ignore(genre),
                            None => {
                                dernier_etat = Some(e.tick);
                                stats.instantane_accepte(n, deser_ns);
                                let _ = evts.send(EvtInvite::Etat(Box::new(e)));
                            }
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

    /// Attend qu'une condition devienne vraie (compteurs mis à jour par un autre fil).
    fn attendre_que(mut condition: impl FnMut() -> bool, delai: Duration) -> bool {
        let fin = Instant::now() + delai;
        while Instant::now() < fin {
            if condition() {
                return true;
            }
            sleep(Duration::from_millis(2));
        }
        condition()
    }

    #[test]
    fn bienvenue_json_caracterise_sans_changer_le_format() {
        let meta = Meta {
            name: "Hote".into(),
            seed: 9,
            fresh: false,
            ..Default::default()
        };
        let msg = MessageHote::Bienvenue {
            id: 2,
            meta: Box::new(meta),
            modifs: vec![BlocReseau {
                x: 1,
                y: 2,
                z: 3,
                s: 4,
            }],
            temps: 12.5,
            proto: VERSION_PROTOCOLE,
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(
            json.starts_with(
                r#"{"t":"Bienvenue","id":2,"meta":{"name":"Hote","seed":9,"creative":false,"#
            ),
            "début du message : {}",
            &json[..json.len().min(120)]
        );
        assert!(
            json.ends_with(r#","modifs":[{"x":1,"y":2,"z":3,"s":4}],"temps":12.5,"proto":2}"#),
            "fin du message : {}",
            &json[json.len().saturating_sub(120)..]
        );
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(v.as_object().unwrap().len(), 6, "six clés de variante");
        let meta_v = v["meta"].as_object().unwrap();
        assert_eq!(meta_v.len(), 52, "Meta complète dans Bienvenue");
        assert_eq!(meta_v["name"], "Hote");
        assert_eq!(meta_v["seed"], 9);
        assert_eq!(meta_v["fresh"], false);
        assert_eq!(meta_v["pvp"], true);
        assert_eq!(v["modifs"], serde_json::json!([{"x":1,"y":2,"z":3,"s":4}]));
        assert_eq!(v["temps"], 12.5);
        assert_eq!(v["proto"], VERSION_PROTOCOLE);
        assert_eq!(v["proto"], 2);
        let relu: MessageHote = serde_json::from_str(&json).unwrap();
        match &relu {
            MessageHote::Bienvenue {
                id,
                meta,
                modifs,
                temps,
                proto,
            } => {
                assert_eq!(*id, 2);
                assert_eq!(*temps, 12.5);
                assert_eq!(*proto, 2);
                assert_eq!(meta.name, "Hote");
                assert_eq!(meta.seed, 9);
                assert_eq!(modifs.len(), 1);
                assert_eq!(
                    (modifs[0].x, modifs[0].y, modifs[0].z, modifs[0].s),
                    (1, 2, 3, 4)
                );
            }
            _ => panic!("Bienvenue attendu"),
        }
        assert_eq!(serde_json::to_string(&relu).unwrap(), json);
    }

    #[test]
    fn conteneur_assaini_ou_refuse() {
        let mauvais = ConteneurReseau {
            pos: [1, 2, 3],
            coffre: Some(vec![Stack::new(crate::items::BAIES, 3), Stack::new(999, 1)]),
            fourneau: None,
        };
        assert!(
            assainir_conteneur(&mauvais).is_none(),
            "objet inconnu refusé"
        );
        let coffre = ConteneurReseau {
            pos: [1, 2, 3],
            coffre: Some(vec![
                Stack::new(crate::items::BAIES, 3),
                Stack::new(crate::blocks::PL_AUBIER as u16, 1),
            ]),
            fourneau: None,
        };
        let ch = assainir_conteneur(&coffre).unwrap().coffre.unwrap();
        assert_eq!(ch.len(), 27, "coffre complété à 27 cases");
        assert_eq!(ch[0].n, 3);
        assert_eq!(ch[1].id, crate::blocks::PL_AUBIER as u16);
        let trop = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![Stack::default(); 28]),
            fourneau: None,
        };
        assert!(assainir_conteneur(&trop).is_none());
        let deux = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![]),
            fourneau: Some(Furnace::default()),
        };
        assert!(
            assainir_conteneur(&deux).is_none(),
            "un seul type de conteneur"
        );
        let trop_pile = ConteneurReseau {
            pos: [0; 3],
            coffre: Some(vec![Stack::new(crate::items::BAIES, 65)]),
            fourneau: None,
        };
        assert!(
            assainir_conteneur(&trop_pile).is_none(),
            "pile au-delà du maximum"
        );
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
        let f = assainir_conteneur(&four).unwrap().fourneau.unwrap();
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
        assert!(assainir_conteneur(&nan).is_none());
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
    fn limiteur_entrees_borne_la_frequence() {
        let t0 = Instant::now();
        let mut l = LimiteurEntrees::new(t0);
        for _ in 0..ENTREES_MAX_PAR_SECONDE {
            assert!(l.autorise(t0));
        }
        assert!(!l.autorise(t0), "au-delà du plafond, refusé");
        let t1 = t0 + Duration::from_secs(1);
        assert!(l.autorise(t1), "nouvelle fenêtre après une seconde");
        for _ in 1..ENTREES_MAX_PAR_SECONDE {
            assert!(l.autorise(t1));
        }
        assert!(!l.autorise(t1));
        assert!(!l.autorise(t1 + Duration::from_millis(999)));
        assert!(l.autorise(t1 + Duration::from_millis(1000)));
    }

    #[test]
    fn connexions_en_attente_bornees_et_delai_bonjour() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let mut attente = Vec::new();
        for _ in 0..MAX_CONNEXIONS_EN_ATTENTE {
            let s = TcpStream::connect(("127.0.0.1", port)).unwrap();
            s.set_nonblocking(true).unwrap();
            attente.push(s);
        }
        // laisser le serveur accepter les huit connexions silencieuses
        std::thread::sleep(Duration::from_millis(150));
        // la neuvième, sans Bonjour, doit être fermée tout de suite
        let neuvieme = TcpStream::connect(("127.0.0.1", port)).unwrap();
        neuvieme.set_nonblocking(true).unwrap();
        let mut ferme = false;
        let fin = Instant::now() + Duration::from_secs(2);
        while Instant::now() < fin && !ferme {
            let mut b = [0u8; 8];
            match (&neuvieme).read(&mut b) {
                Ok(0) => ferme = true,
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => ferme = true,
            }
        }
        assert!(ferme, "neuvième connexion en attente refusée");
        // les huit connexions muettes expirent après le délai de Bonjour
        let fin = Instant::now() + DELAI_BONJOUR + Duration::from_secs(2);
        loop {
            let toutes_fermees = attente.iter().all(|s| {
                let mut b = [0u8; 1];
                match s.peek(&mut b) {
                    Ok(0) => true,
                    Ok(_) => false,
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => false,
                    Err(_) => true,
                }
            });
            if toutes_fermees {
                break;
            }
            assert!(
                Instant::now() < fin,
                "connexions sans Bonjour non fermées après le délai"
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(attente);
        // le serveur accueille toujours normalement un invité
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let t = trame(&Bonjour {
            nom: "Invite".into(),
            udp: 40000,
            proto: VERSION_PROTOCOLE,
        })
        .unwrap();
        tcp.write_all(&t).unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion valide non reçue après les refus"),
            }
        };
        assert!(id >= 1);
    }

    #[test]
    fn bonjour_trop_volumineux_ferme_la_session() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.set_nonblocking(true).unwrap();
        let bourrage = vec![b'A'; TAILLE_MAX_BONJOUR + 4096];
        let mut ecrit = 0;
        let fin_ecriture = Instant::now() + Duration::from_secs(1);
        while ecrit < bourrage.len() && Instant::now() < fin_ecriture {
            match (&tcp).write(&bourrage[ecrit..]) {
                Ok(n) => ecrit += n,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(2));
                }
                Err(_) => break,
            }
        }
        // la session doit être fermée dès le dépassement des 64 Kio, avant le délai de 2 s
        let mut ferme = false;
        let fin = Instant::now() + Duration::from_secs(1);
        while Instant::now() < fin && !ferme {
            let mut b = [0u8; 64];
            match (&tcp).read(&mut b) {
                Ok(0) => ferme = true,
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(_) => ferme = true,
            }
        }
        assert!(ferme, "tampon d'accueil au-delà de 64 Kio : session fermée");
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
            proto: VERSION_PROTOCOLE,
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
        let message = |seq: u32, entree: EntreeJoueur| {
            serde_json::to_vec(&EntreeUdp::new(id, seq, entree)).unwrap()
        };
        let j = message(
            0,
            EntreeJoueur {
                avant: 1,
                regard: [1.0, 2.0],
                ..Default::default()
            },
        );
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
        let autre = serde_json::to_vec(&EntreeUdp::new(
            id.wrapping_add(1),
            0,
            EntreeJoueur::default(),
        ))
        .unwrap();
        inv.send_to(&autre, ("127.0.0.1", port)).unwrap();
        assert!(
            attendre(&hote.evts, Duration::from_millis(200)).is_none(),
            "une entrée pour un autre joueur doit être ignorée"
        );
        // valeurs démesurées : bornées avant d'atteindre la simulation
        let enorme = message(
            1,
            EntreeJoueur {
                regard: [1.0e38, -1.0e38],
                molette: 1.0e38,
                ..Default::default()
            },
        );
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
    fn udp_hote_retient_l_adresse_reelle_derriere_une_box() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = UdpSocket::bind("127.0.0.1:0").unwrap();
        inv.set_read_timeout(Some(Duration::from_millis(400)))
            .unwrap();
        // l'invité annonce un port UDP faux, comme derrière une box qui traduit le port
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.write_all(
            &trame(&Bonjour {
                nom: "Box".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE,
            })
            .unwrap(),
        )
        .unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        // le premier paquet UDP réel fixe l'adresse : l'entrée est acceptée
        let j = serde_json::to_vec(&EntreeUdp::new(
            id,
            0,
            EntreeJoueur {
                avant: 1,
                ..Default::default()
            },
        ))
        .unwrap();
        inv.send_to(&j, ("127.0.0.1", port)).unwrap();
        let mut recu = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !recu {
            if let Some(EvtHote::Entree { id: r, entree }) =
                attendre(&hote.evts, Duration::from_millis(100))
            {
                recu = r == id && entree.avant == 1;
            }
        }
        assert!(recu, "l'entrée du premier paquet UDP réel est acceptée");
        // et l'instantané de l'hôte repart vers cette adresse réelle, pas vers le port annoncé
        hote.envoyer_etat(&EtatReseau {
            tick: 9,
            ..Default::default()
        });
        let mut buf = [0u8; 65536];
        let (n, _) = inv
            .recv_from(&mut buf)
            .expect("instantané renvoyé à l'adresse apprise");
        let e: EtatReseau = serde_json::from_slice(&buf[..n]).unwrap();
        assert_eq!(e.tick, 9);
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
                proto: VERSION_PROTOCOLE,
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
        // l'hôte ne connaît l'adresse UDP réelle de l'invité qu'après son premier paquet
        let premier = serde_json::to_vec(&EntreeUdp::new(id, 0, EntreeJoueur::default())).unwrap();
        inv.udp.send_to(&premier, ("127.0.0.1", port)).unwrap();
        sleep(Duration::from_millis(80));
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

    #[test]
    fn tcp_repli_quand_l_udp_ne_passe_pas() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.set_read_timeout(Some(Duration::from_millis(600)))
            .unwrap();
        // l'invité annonce un port UDP, mais aucun de ses paquets UDP n'arrive
        tcp.write_all(
            &trame(&Bonjour {
                nom: "Filtre".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE,
            })
            .unwrap(),
        )
        .unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        // l'invité envoie son entrée par TCP : elle est acceptée
        tcp.write_all(
            &trame(&MessageInvite::Entree(EntreeUdp::new(
                id,
                0,
                EntreeJoueur {
                    avant: 1,
                    ..Default::default()
                },
            )))
            .unwrap(),
        )
        .unwrap();
        let mut recu = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !recu {
            if let Some(EvtHote::Entree { id: r, entree }) =
                attendre(&hote.evts, Duration::from_millis(100))
            {
                recu = r == id && entree.avant == 1;
            }
        }
        assert!(recu, "l'entrée TCP de l'invité est acceptée");
        // et l'hôte renvoie ses instantanés par TCP à cet invité
        hote.envoyer_etat(&EtatReseau {
            tick: 5,
            ..Default::default()
        });
        let mut buf = Vec::new();
        let mut lu = [0u8; 4096];
        let mut vu: Option<u32> = None;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && vu.is_none() {
            match tcp.read(&mut lu) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&lu[..n]);
                    while let Ok(Some(d)) = extraire_trame(&mut buf) {
                        if let Ok(MessageHote::Etat(e)) = serde_json::from_slice::<MessageHote>(&d)
                        {
                            vu = Some(e.tick);
                        }
                    }
                }
                Err(_) => break,
            }
        }
        assert_eq!(vu, Some(5), "instantané de repli TCP reçu");
        // un vrai paquet UDP arrivé ensuite reprend le chemin UDP
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        udp.set_read_timeout(Some(Duration::from_millis(600)))
            .unwrap();
        let j = serde_json::to_vec(&EntreeUdp::new(
            id,
            1,
            EntreeJoueur {
                avant: -1,
                ..Default::default()
            },
        ))
        .unwrap();
        udp.send_to(&j, ("127.0.0.1", port)).unwrap();
        let mut pin = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !pin {
            if let Some(EvtHote::Entree { id: r, entree }) =
                attendre(&hote.evts, Duration::from_millis(100))
            {
                pin = r == id && entree.avant == -1;
            }
        }
        assert!(pin, "entrée UDP acceptée");
        hote.envoyer_etat(&EtatReseau {
            tick: 6,
            ..Default::default()
        });
        let mut b2 = [0u8; 65536];
        let (n, _) = udp.recv_from(&mut b2).expect("instantané reparti en UDP");
        let e: EtatReseau = serde_json::from_slice(&b2[..n]).unwrap();
        assert_eq!(e.tick, 6);
        drop(tcp);
    }

    #[test]
    fn entree_en_double_udp_tcp_appliquee_une_fois() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.set_read_timeout(Some(Duration::from_millis(300)))
            .unwrap();
        tcp.write_all(
            &trame(&Bonjour {
                nom: "Double".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE,
            })
            .unwrap(),
        )
        .unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let envoi_udp = |seq: u32, regard: f32| {
            let m = EntreeUdp::new(
                id,
                seq,
                EntreeJoueur {
                    regard: [regard, 0.0],
                    droite_pressee: true,
                    ..Default::default()
                },
            );
            udp.send_to(&serde_json::to_vec(&m).unwrap(), ("127.0.0.1", port))
                .unwrap();
        };
        let mut envoi_tcp = |seq: u32, regard: f32| {
            let m = MessageInvite::Entree(EntreeUdp::new(
                id,
                seq,
                EntreeJoueur {
                    regard: [regard, 0.0],
                    droite_pressee: true,
                    ..Default::default()
                },
            ));
            tcp.write_all(&trame(&m).unwrap()).unwrap();
        };
        let compte = |attente: Duration| -> Vec<(f32, bool)> {
            let mut vus = vec![];
            let fin = Instant::now() + attente;
            while Instant::now() < fin {
                if let Some(EvtHote::Entree { id: r, entree }) =
                    attendre(&hote.evts, Duration::from_millis(20))
                {
                    if r == id {
                        vus.push((entree.regard[0], entree.droite_pressee));
                    }
                }
            }
            vus
        };
        // même entrée envoyée en UDP puis en repli TCP : un seul numéro, une seule application
        envoi_udp(7, 1.0);
        envoi_tcp(7, 1.0);
        let vus = compte(Duration::from_millis(350));
        assert_eq!(
            vus,
            vec![(1.0, true)],
            "l'entrée en double n'est appliquée qu'une fois"
        );
        // une entrée TCP plus ancienne est ignorée (retard du repli)
        envoi_tcp(5, 2.0);
        // une entrée plus récente est acceptée, même si elle arrive aussi en double
        envoi_udp(8, 3.0);
        envoi_tcp(8, 3.0);
        let vus = compte(Duration::from_millis(350));
        assert_eq!(
            vus,
            vec![(3.0, true)],
            "seule l'entrée la plus récente compte"
        );
        drop(tcp);
    }

    /// Lit la première trame TCP de l'hôte et la décode (délai maximal `delai`).
    fn lire_message_hote(tcp: &mut TcpStream, delai: Duration) -> Option<MessageHote> {
        let _ = tcp.set_read_timeout(Some(delai));
        let mut buf = Vec::new();
        let mut lu = [0u8; 4096];
        let fin = Instant::now() + delai;
        while Instant::now() < fin {
            match tcp.read(&mut lu) {
                Ok(0) => break,
                Ok(n) => {
                    buf.extend_from_slice(&lu[..n]);
                    if let Ok(Some(d)) = extraire_trame(&mut buf) {
                        return serde_json::from_slice::<MessageHote>(&d).ok();
                    }
                }
                Err(_) => break,
            }
        }
        None
    }

    #[test]
    fn version_protocole_incompatible_refusee() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        // 1) client d'une version plus récente : refus clair, aucune place prise
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.write_all(
            &trame(&Bonjour {
                nom: "Futur".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE + 1,
            })
            .unwrap(),
        )
        .unwrap();
        match lire_message_hote(&mut tcp, Duration::from_secs(3)) {
            Some(MessageHote::Ferme { raison }) => {
                assert!(
                    raison.contains("Version du protocole incompatible"),
                    "raison claire attendue : {raison}"
                );
                assert!(
                    raison.contains(&format!("serveur {VERSION_PROTOCOLE}")),
                    "version du serveur dans la raison : {raison}"
                );
                assert!(
                    raison.contains(&format!("client {}", VERSION_PROTOCOLE + 1)),
                    "version du client dans la raison : {raison}"
                );
            }
            Some(_) => panic!("un autre message que Ferme a été reçu"),
            None => panic!("aucun refus reçu"),
        }
        assert!(
            attendre(&hote.evts, Duration::from_millis(250)).is_none(),
            "un client d'une autre version n'est jamais annoncé à l'application"
        );
        // 2) client antérieur (v1.6) : Bonjour sans champ proto, comme sur le réseau
        let mut ancien = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let j = br#"{"nom":"Ancien","udp":1}"#;
        let mut t = (j.len() as u32).to_le_bytes().to_vec();
        t.extend_from_slice(j);
        ancien.write_all(&t).unwrap();
        match lire_message_hote(&mut ancien, Duration::from_secs(3)) {
            Some(MessageHote::Ferme { raison }) => {
                assert!(
                    raison.contains("Version du protocole incompatible"),
                    "raison claire attendue pour un ancien client : {raison}"
                );
                assert!(
                    raison.contains("client 0"),
                    "version absente comptée comme 0 : {raison}"
                );
            }
            Some(_) => panic!("un autre message que Ferme a été reçu"),
            None => panic!("aucun refus reçu pour un client sans version"),
        }
        assert!(
            attendre(&hote.evts, Duration::from_millis(250)).is_none(),
            "un ancien client n'est jamais annoncé à l'application"
        );
        // 3) les refus n'ont pris aucune place : un client à la bonne version entre
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Invite").unwrap();
        let mut connecte = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !connecte {
            if let Some(EvtHote::Connexion { .. }) =
                attendre(&hote.evts, Duration::from_millis(100))
            {
                connecte = true;
            }
        }
        assert!(
            connecte,
            "un client à la bonne version est accepté après les refus"
        );
        drop(inv);
    }

    #[test]
    fn version_absente_comptee_comme_zero() {
        // trames d'une version antérieure : les champs proto manquent
        let b: Bonjour = serde_json::from_str(r#"{"nom":"Ancien","udp":7777}"#).unwrap();
        assert_eq!(b.proto, 0, "Bonjour sans version = 0");
        let meta = serde_json::to_value(Meta::default()).unwrap();
        let j = serde_json::json!({
            "t": "Bienvenue",
            "id": 1,
            "meta": meta,
            "modifs": [],
            "temps": 0.0,
        });
        match serde_json::from_value::<MessageHote>(j).unwrap() {
            MessageHote::Bienvenue { proto, .. } => {
                assert_eq!(proto, 0, "Bienvenue sans version = 0");
            }
            _ => panic!("Bienvenue attendu"),
        }
        // les trames émises par cette version portent toujours la version
        let j = serde_json::to_value(Bonjour {
            nom: "Nouveau".into(),
            udp: 1,
            proto: VERSION_PROTOCOLE,
        })
        .unwrap();
        assert_eq!(
            j["proto"], VERSION_PROTOCOLE,
            "Bonjour émis avec sa version"
        );
    }

    #[test]
    fn bienvenue_sans_version_refusee() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Invite").unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        // hôte antérieur : sa Bienvenue n'a pas de champ proto (version 0)
        hote.envoyer(
            Some(id),
            &MessageHote::Bienvenue {
                id,
                meta: Box::new(Meta::default()),
                modifs: vec![],
                temps: 0.0,
                proto: 0,
            },
        );
        let mut ferme: Option<String> = None;
        let mut bienvenue = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && ferme.is_none() {
            match inv.evts.try_recv() {
                Ok(EvtInvite::Ferme(r)) => ferme = Some(r),
                Ok(EvtInvite::Bienvenue { .. }) => bienvenue = true,
                Ok(_) => {}
                Err(_) => sleep(Duration::from_millis(2)),
            }
        }
        assert!(
            !bienvenue,
            "aucune bienvenue n'est remontée pour un hôte d'une autre version"
        );
        let raison = ferme.expect("le client refuse un hôte d'une autre version");
        assert!(
            raison.contains("Version du protocole incompatible"),
            "raison claire attendue : {raison}"
        );
        assert!(raison.contains("serveur 0"), "version de l'hôte : {raison}");
        assert!(
            raison.contains(&format!("client {VERSION_PROTOCOLE}")),
            "version du client : {raison}"
        );
        drop(inv);
    }

    #[test]
    fn instantane_obsolete_ou_en_double_ignore() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Invite").unwrap();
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
                proto: VERSION_PROTOCOLE,
            },
        );
        let mut bienvenue = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !bienvenue {
            if let Some(EvtInvite::Bienvenue { .. }) =
                attendre(&inv.evts, Duration::from_millis(50))
            {
                bienvenue = true;
            }
        }
        assert!(bienvenue, "accueil reçu");
        // premier paquet UDP : l'hôte apprend l'adresse réelle de l'invité
        let premier = serde_json::to_vec(&EntreeUdp::new(id, 0, EntreeJoueur::default())).unwrap();
        inv.udp.send_to(&premier, ("127.0.0.1", port)).unwrap();
        sleep(Duration::from_millis(80));
        let etat = |tick: u32| EtatReseau {
            tick,
            ..Default::default()
        };
        let mut ticks: Vec<u32> = vec![];
        let mut attendre_ticks = |n: usize, attente: Duration| {
            let fin = Instant::now() + attente;
            while Instant::now() < fin && ticks.len() < n {
                match inv.evts.try_recv() {
                    Ok(EvtInvite::Etat(e)) => ticks.push(e.tick),
                    Ok(_) => {}
                    Err(_) => sleep(Duration::from_millis(2)),
                }
            }
        };
        // UDP : tick 10 reçu, puis 9 en retard, 10 en double et 11
        hote.envoyer_etat(&etat(10));
        attendre_ticks(1, Duration::from_millis(400));
        for t in [9, 10, 11] {
            hote.envoyer_etat(&etat(t));
        }
        attendre_ticks(2, Duration::from_millis(400));
        // TCP (repli ou envoi direct) : 10 et 11 obsolètes, 12 accepté
        for t in [10, 11, 12] {
            hote.envoyer(Some(id), &MessageHote::Etat(Box::new(etat(t))));
        }
        attendre_ticks(3, Duration::from_millis(400));
        // doublon UDP du tick 12 déjà reçu par TCP, puis tick 13
        hote.envoyer_etat(&etat(12));
        hote.envoyer_etat(&etat(13));
        attendre_ticks(4, Duration::from_millis(400));
        assert_eq!(
            ticks,
            vec![10, 11, 12, 13],
            "seuls les ticks strictement plus récents sont remontés"
        );
        drop(inv);
    }

    #[test]
    fn etats_par_joueur_vont_au_bon_invite() {
        let hote = Hote::demarrer_nomme(0, "Essai F5").unwrap();
        let port = hote.port;
        let mut inv_a = Invite::connecter(&format!("127.0.0.1:{port}"), "Alpha").unwrap();
        let mut inv_b = Invite::connecter(&format!("127.0.0.1:{port}"), "Beta").unwrap();
        let (mut a, mut b) = (0u8, 0u8);
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && (a == 0 || b == 0) {
            if let Some(EvtHote::Connexion { id, nom }) =
                attendre(&hote.evts, Duration::from_millis(50))
            {
                match nom.as_str() {
                    "Alpha" => a = id,
                    "Beta" => b = id,
                    _ => {}
                }
            }
        }
        assert!(
            a != 0 && b != 0 && a != b,
            "deux invités accueillis : {a}, {b}"
        );
        // chaque invité envoie une entrée : l'hôte apprend son adresse UDP réelle
        inv_a.envoyer_entree(a, &EntreeJoueur::default());
        inv_b.envoyer_entree(b, &EntreeJoueur::default());
        sleep(Duration::from_millis(150));
        let etat = |tick: u32, x: i32| EtatReseau {
            tick,
            phares: vec![[x, 0, 0]],
            ..Default::default()
        };
        hote.envoyer_etats_pour(&[(a, etat(5, 111)), (b, etat(5, 222))]);
        let mut recus_a = Vec::new();
        let mut recus_b = Vec::new();
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && (recus_a.is_empty() || recus_b.is_empty()) {
            if let Some(EvtInvite::Etat(e)) = attendre(&inv_a.evts, Duration::from_millis(30)) {
                recus_a.push(e.phares);
            }
            if let Some(EvtInvite::Etat(e)) = attendre(&inv_b.evts, Duration::from_millis(30)) {
                recus_b.push(e.phares);
            }
        }
        assert_eq!(
            recus_a,
            vec![vec![[111, 0, 0]]],
            "l'invité {a} reçoit son état"
        );
        assert_eq!(
            recus_b,
            vec![vec![[222, 0, 0]]],
            "l'invité {b} reçoit son état"
        );
        // pas de fuite croisée : rien d'autre en attente après un court délai
        sleep(Duration::from_millis(60));
        assert!(
            inv_a.evts.try_recv().is_err(),
            "aucun état de l'autre invité pour {a}"
        );
        assert!(
            inv_b.evts.try_recv().is_err(),
            "aucun état de l'autre invité pour {b}"
        );
        drop(inv_a);
        drop(inv_b);
    }

    #[test]
    fn statistiques_reseau_comptent_octets_instantanes_et_repli() {
        let hote = Hote::demarrer_nomme(0, "Essai").unwrap();
        let port = hote.port;
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Invite").unwrap();
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        assert!(
            attendre_que(
                || hote.stats.resume().joueurs_connectes == 1,
                Duration::from_secs(3)
            ),
            "un joueur connecté compté chez l'hôte"
        );
        hote.envoyer(
            Some(id),
            &MessageHote::Bienvenue {
                id,
                meta: Box::new(Meta::default()),
                modifs: vec![],
                temps: 0.0,
                proto: VERSION_PROTOCOLE,
            },
        );
        let mut bienvenue = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !bienvenue {
            if let Some(EvtInvite::Bienvenue { .. }) =
                attendre(&inv.evts, Duration::from_millis(50))
            {
                bienvenue = true;
            }
        }
        assert!(bienvenue, "accueil reçu");
        // premier paquet UDP : l'hôte apprend l'adresse réelle de l'invité
        let premier = serde_json::to_vec(&EntreeUdp::new(id, 0, EntreeJoueur::default())).unwrap();
        inv.udp.send_to(&premier, ("127.0.0.1", port)).unwrap();
        sleep(Duration::from_millis(80));
        // ticks 10 puis 11 (tailles différentes : 11 porte des phares)
        let etat_11 = EtatReseau {
            tick: 11,
            phares: vec![[1, 2, 3]; 4],
            ..Default::default()
        };
        hote.envoyer_etat(&EtatReseau {
            tick: 10,
            ..Default::default()
        });
        hote.envoyer_etat(&etat_11);
        assert!(
            attendre_que(
                || inv.stats.resume().inst_acceptes == 2,
                Duration::from_secs(3)
            ),
            "deux instantanés acceptés"
        );
        // doublon du tick 11 par UDP puis par TCP, tick 10 obsolète par TCP
        hote.envoyer_etat(&EtatReseau {
            tick: 11,
            ..Default::default()
        });
        hote.envoyer(
            Some(id),
            &MessageHote::Etat(Box::new(EtatReseau {
                tick: 11,
                ..Default::default()
            })),
        );
        hote.envoyer(
            Some(id),
            &MessageHote::Etat(Box::new(EtatReseau {
                tick: 10,
                ..Default::default()
            })),
        );
        // tick 12 par TCP : accepté
        hote.envoyer(
            Some(id),
            &MessageHote::Etat(Box::new(EtatReseau {
                tick: 12,
                ..Default::default()
            })),
        );
        assert!(
            attendre_que(
                || inv.stats.resume().inst_acceptes == 3,
                Duration::from_secs(3)
            ),
            "le tick 12 reçu par TCP est accepté"
        );
        // les trois messages rejetés (doublon UDP, doublon TCP, obsolète TCP) sont comptés ;
        // l'ordre d'arrivée UDP/TCP décide lequel est un doublon ou un obsolète
        let mut vu = (0u64, 0u64, 0u64);
        let ok = attendre_que(
            || {
                let r = inv.stats.resume();
                vu = (r.inst_doublons, r.inst_obsoletes, r.inst_acceptes);
                r.inst_acceptes == 3 && r.inst_doublons + r.inst_obsoletes == 3
            },
            Duration::from_secs(3),
        );
        assert!(
            ok,
            "doublons et obsolète comptés : doublons={} obsoletes={} acceptes={}",
            vu.0, vu.1, vu.2
        );
        let g = inv.stats.resume();
        assert_eq!(g.inst_acceptes, 3);
        assert!(
            g.inst_doublons >= 1 && g.inst_obsoletes >= 1,
            "doublons={} obsoletes={}",
            g.inst_doublons,
            g.inst_obsoletes
        );
        assert_eq!(g.deser_nb, 3, "désérialisation mesurée pour chaque accepté");
        assert!(
            g.udp_recus > 0 && g.tcp_recus > 0,
            "octets UDP et TCP reçus"
        );
        assert_eq!(g.msg_recus, 7, "accueil, 3 instantanés UDP et 3 trames TCP");
        assert!(g.inst_octets_min > 0 && g.inst_octets_max > g.inst_octets_min);
        assert!(g.inst_octets_moyen >= g.inst_octets_min as f64);
        assert!(g.inst_octets_moyen <= g.inst_octets_max as f64);
        assert!(g.deser_ns_moyen > 0.0 && g.deser_ns_max > 0);
        let h = hote.stats.resume();
        assert!(h.tcp_recus > 0 && h.tcp_envoyes > 0, "octets TCP de l'hôte");
        assert!(h.udp_envoyes > 0 && h.udp_recus > 0, "octets UDP de l'hôte");
        assert!(h.udp_envoyes >= g.udp_envoyes, "instantanés UDP émis");
        assert_eq!(h.serie_nb, 3, "trois instantanés sérialisés par l'hôte");
        assert!(h.serie_ns_max > 0);
        assert_eq!(h.msg_recus, 2, "Bonjour et première entrée UDP");
        assert!(h.msg_envoyes >= 5, "messages émis : {}", h.msg_envoyes);
        assert_eq!(h.joueurs_connectes, 1);
        drop(inv);
        assert!(
            attendre_que(
                || hote.stats.resume().joueurs_connectes == 0,
                Duration::from_secs(3)
            ),
            "déconnexion comptée"
        );
        // repli UDP vers TCP : un client brut envoie ses entrées par TCP
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        tcp.write_all(
            &trame(&Bonjour {
                nom: "Repli".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE,
            })
            .unwrap(),
        )
        .unwrap();
        let id2 = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, .. }) => break id,
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        for seq in 0..2u32 {
            tcp.write_all(
                &trame(&MessageInvite::Entree(EntreeUdp::new(
                    id2,
                    seq,
                    EntreeJoueur {
                        avant: 1,
                        ..Default::default()
                    },
                )))
                .unwrap(),
            )
            .unwrap();
        }
        assert!(
            attendre_que(
                || hote.stats.resume().replis_tcp == 1,
                Duration::from_secs(3)
            ),
            "un repli UDP vers TCP compté"
        );
        sleep(Duration::from_millis(120));
        assert_eq!(
            hote.stats.resume().replis_tcp,
            1,
            "rester en repli ne recompte pas"
        );
        assert_eq!(hote.stats.resume().joueurs_connectes, 1);
        drop(tcp);
        assert!(
            attendre_que(
                || hote.stats.resume().joueurs_connectes == 0,
                Duration::from_secs(3)
            ),
            "déconnexion du client en repli comptée"
        );
    }

    /// Démarre un serveur local avec des réglages F6 réduits (délai d'inactivité et
    /// plafond de `buf_out`) pour observer le vrai fil en quelques centaines de ms.
    fn serveur_essai_f6(
        delai_inactivite: Duration,
        plafond_buf_out: usize,
    ) -> (
        u16,
        Sender<CmdHote>,
        Receiver<EvtHote>,
        Arc<StatsReseau>,
        std::thread::JoinHandle<()>,
    ) {
        let (tcp, udp, port) = lier(0).unwrap();
        tcp.set_nonblocking(true).unwrap();
        udp.set_nonblocking(true).unwrap();
        let (cmd, crx) = mpsc::channel::<CmdHote>();
        let (etx, erx) = mpsc::channel::<EvtHote>();
        let stats = Arc::new(StatsReseau::new());
        let stats_fil = stats.clone();
        let fil = std::thread::spawn(move || {
            serveur_avec(
                tcp,
                udp,
                crx,
                ContexteHote {
                    evts: etx,
                    nom: "Essai F6".into(),
                    port,
                    stats: stats_fil,
                    delai_inactivite,
                    plafond_buf_out,
                },
            )
        });
        (port, cmd, erx, stats, fil)
    }

    /// Invité accueilli sans aucun trafic : `Ferme` motivée puis `Deconnexion` après
    /// le délai ; tant qu'il envoie ses entrées, il reste connecté (lot F6).
    #[test]
    fn client_inactif_ferme_apres_delai_et_activite_le_garde_en_vie() {
        let delai = Duration::from_millis(450);
        let (port, cmd, erx, stats, fil) = serveur_essai_f6(delai, PLAFOND_BUF_OUT);
        let mut inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Endormi").unwrap();
        let id = loop {
            match attendre(&erx, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, nom }) => {
                    assert_eq!(nom, "Endormi");
                    break id;
                }
                Some(_) => continue,
                None => panic!("connexion non reçue"),
            }
        };
        // trafic régulier (entrées) sur plus de trois fois le délai : pas de fermeture
        let fin = Instant::now() + delai * 3;
        while Instant::now() < fin {
            inv.envoyer_entree(id, &EntreeJoueur::default());
            while let Ok(evt) = erx.try_recv() {
                assert!(
                    !matches!(evt, EvtHote::Deconnexion { .. }),
                    "un invité actif ne doit pas être fermé"
                );
            }
            assert_eq!(stats.resume().joueurs_connectes, 1);
            sleep(Duration::from_millis(90));
        }
        // plus aucun trafic : Ferme motivée puis Deconnexion
        let mut raison: Option<String> = None;
        let mut deconnecte = false;
        let fin = Instant::now() + Duration::from_secs(4);
        while Instant::now() < fin && (raison.is_none() || !deconnecte) {
            if let Ok(EvtInvite::Ferme(r)) = inv.evts.try_recv() {
                raison = Some(r);
            }
            if let Ok(EvtHote::Deconnexion { id: r, .. }) = erx.try_recv() {
                deconnecte = deconnecte || r == id;
            }
            sleep(Duration::from_millis(5));
        }
        let raison = raison.expect("message Ferme reçu par l'invité inactif");
        assert!(
            raison.contains("inactivit"),
            "raison d'inactivité attendue : {raison}"
        );
        assert!(deconnecte, "déconnexion annoncée à l'application");
        assert!(
            attendre_que(
                || stats.resume().joueurs_connectes == 0,
                Duration::from_secs(2)
            ),
            "place libérée après inactivité"
        );
        let _ = cmd.send(CmdHote::Arreter);
        let _ = fil.join();
    }

    /// Client qui ne lit plus le TCP alors que l'hôte lui envoie beaucoup de données :
    /// au-delà du plafond de `buf_out`, il est fermé sans bloquer ni toucher l'autre
    /// invité, qui continue de recevoir ses trames (lot F6).
    #[test]
    fn client_lent_sature_buf_out_et_est_ferme() {
        let plafond = 16 * 1024;
        let (port, cmd, erx, stats, fil) = serveur_essai_f6(Duration::from_secs(10), plafond);
        let mut lent = TcpStream::connect(("127.0.0.1", port)).unwrap();
        lent.write_all(
            &trame(&Bonjour {
                nom: "Lent".into(),
                udp: 1,
                proto: VERSION_PROTOCOLE,
            })
            .unwrap(),
        )
        .unwrap();
        let rapide = Invite::connecter(&format!("127.0.0.1:{port}"), "Rapide").unwrap();
        let (mut id_lent, mut id_rapide) = (None, None);
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && (id_lent.is_none() || id_rapide.is_none()) {
            if let Some(EvtHote::Connexion { id, nom }) = attendre(&erx, Duration::from_millis(40))
            {
                match nom.as_str() {
                    "Lent" => id_lent = Some(id),
                    "Rapide" => id_rapide = Some(id),
                    _ => {}
                }
            }
        }
        let id_lent = id_lent.expect("connexion lente accueillie");
        let id_rapide = id_rapide.expect("connexion rapide accueillie");
        assert_ne!(id_lent, id_rapide);
        // trames de ~22 Kio destinées au seul client lent, qui ne lit jamais :
        // le noyau se remplit, puis buf_out dépasse le plafond et la session est fermée
        let gros = MessageHote::Blocs {
            blocs: vec![
                BlocReseau {
                    x: 1,
                    y: 2,
                    z: 3,
                    s: 4,
                };
                700
            ],
        };
        for _ in 0..1500 {
            if cmd
                .send(CmdHote::Envoyer {
                    cible: Some(id_lent),
                    msg: gros.clone(),
                })
                .is_err()
            {
                break;
            }
        }
        let mut deconnecte = false;
        let fin = Instant::now() + Duration::from_secs(10);
        while Instant::now() < fin && !deconnecte {
            if let Some(EvtHote::Deconnexion { id, nom }) =
                attendre(&erx, Duration::from_millis(50))
            {
                deconnecte = id == id_lent && nom == "Lent";
            }
        }
        assert!(
            deconnecte,
            "un client qui ne lit plus est fermé au-delà du plafond de buf_out"
        );
        assert!(
            attendre_que(
                || stats.resume().joueurs_connectes == 1,
                Duration::from_secs(3)
            ),
            "le client rapide reste connecté"
        );
        // le client rapide continue de recevoir ses trames après la fermeture du lent
        cmd.send(CmdHote::Envoyer {
            cible: Some(id_rapide),
            msg: MessageHote::Ferme {
                raison: "fin essai".into(),
            },
        })
        .unwrap();
        let mut recu = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !recu {
            if let Ok(EvtInvite::Ferme(r)) = rapide.evts.try_recv() {
                recu = r == "fin essai";
            } else {
                sleep(Duration::from_millis(5));
            }
        }
        assert!(recu, "le client rapide reçoit toujours ses trames");
        drop(rapide);
        drop(lent);
        let _ = cmd.send(CmdHote::Arreter);
        let _ = fil.join();
    }

    /// Trames TCP partielles (Bonjour puis entrée de repli) réassemblées sans perte,
    /// puis coupure brutale au milieu d'une trame : place libérée, nouvel invité
    /// accueilli (lot F6).
    #[test]
    fn trames_partielles_reassemblees_et_coupure_en_cours_de_trame() {
        let hote = Hote::demarrer_nomme(0, "Essai F6").unwrap();
        let port = hote.port;
        let mut tcp = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let bonjour = trame(&Bonjour {
            nom: "Morceaux".into(),
            udp: 1,
            proto: VERSION_PROTOCOLE,
        })
        .unwrap();
        // en-tête tronqué : rien n'est interprété tant que la trame n'est pas complète
        tcp.write_all(&bonjour[..3]).unwrap();
        assert!(
            attendre(&hote.evts, Duration::from_millis(120)).is_none(),
            "une trame partielle n'est pas interprétée"
        );
        for morceau in bonjour[3..].chunks(5) {
            tcp.write_all(morceau).unwrap();
            sleep(Duration::from_millis(2));
        }
        let id = loop {
            match attendre(&hote.evts, Duration::from_secs(3)) {
                Some(EvtHote::Connexion { id, nom }) => {
                    assert_eq!(nom, "Morceaux");
                    break id;
                }
                Some(_) => continue,
                None => panic!("Bonjour réassemblé non reçu"),
            }
        };
        // trame de repli TCP tronquée en deux morceaux : réassemblée elle aussi
        let entree = trame(&MessageInvite::Entree(EntreeUdp::new(
            id,
            0,
            EntreeJoueur {
                avant: 1,
                ..Default::default()
            },
        )))
        .unwrap();
        tcp.write_all(&entree[..2]).unwrap();
        assert!(
            !matches!(
                attendre(&hote.evts, Duration::from_millis(100)),
                Some(EvtHote::Entree { .. })
            ),
            "une entrée partielle n'est pas appliquée"
        );
        tcp.write_all(&entree[2..]).unwrap();
        let mut recue = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !recue {
            if let Some(EvtHote::Entree { id: r, entree }) =
                attendre(&hote.evts, Duration::from_millis(50))
            {
                recue = r == id && entree.avant == 1;
            }
        }
        assert!(recue, "entrée réassemblée acceptée");
        // coupure brutale au milieu d'une trame : la place est libérée proprement
        let suivante = trame(&MessageInvite::Entree(EntreeUdp::new(
            id,
            1,
            EntreeJoueur::default(),
        )))
        .unwrap();
        tcp.write_all(&suivante[..suivante.len() / 2]).unwrap();
        drop(tcp);
        let mut libere = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !libere {
            if let Some(EvtHote::Deconnexion { id: r, nom }) =
                attendre(&hote.evts, Duration::from_millis(50))
            {
                libere = r == id && nom == "Morceaux";
            }
        }
        assert!(libere, "coupure en cours de trame : déconnexion annoncée");
        assert!(
            attendre_que(
                || hote.stats.resume().joueurs_connectes == 0,
                Duration::from_secs(3)
            ),
            "place libérée après la coupure"
        );
        let inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Suivant").unwrap();
        let mut suivant = false;
        let fin = Instant::now() + Duration::from_secs(3);
        while Instant::now() < fin && !suivant {
            if let Some(EvtHote::Connexion { nom, .. }) =
                attendre(&hote.evts, Duration::from_millis(50))
            {
                suivant = nom == "Suivant";
            }
        }
        assert!(suivant, "un nouvel invité est accueilli après la coupure");
        drop(inv);
    }
}

#[cfg(test)]
mod tests_entree_simulation {
    use super::*;

    #[test]
    fn entree_joueur_depuis_commandes_et_retour() {
        let c = EntreeSimulation {
            avant: 1,
            cote: -1,
            saut: true,
            saut_presse: true,
            accroupi: true,
            accroupi_presse: true,
            courir: true,
            gauche: true,
            droite: false,
            gauche_pressee: true,
            droite_pressee: false,
            milieu_presse: true,
            molette: 1.0,
            regard: [2.0, -3.0],
            case: Some(4),
            lacher: true,
            allumer: true,
            annuler: true,
            forme: true,
            vol: true,
            barre: true,
            amarrer: true,
            sortir: true,
        };
        let e = entree_depuis_commandes(&c);
        assert_eq!(e.avant, 1);
        assert_eq!(e.cote, -1);
        assert!(e.saut && e.saut_presse && e.accroupi && e.courir);
        assert!(e.gauche && !e.droite && e.gauche_pressee && !e.droite_pressee);
        assert!(e.milieu_presse);
        assert_eq!(e.molette, 1.0);
        assert_eq!(e.regard, [2.0, -3.0]);
        assert_eq!(e.case, 4);
        assert!(e.lacher && e.allumer && e.annuler && e.forme && e.vol);
        assert!(!e.renaitre, "la renaissance reste gérée par l'appelant");
        // retour : les actions absentes du protocole restent fausses
        let r = entree_vers_commandes(&e);
        assert_eq!(
            r,
            EntreeSimulation {
                accroupi_presse: false,
                barre: false,
                amarrer: false,
                sortir: false,
                ..c
            }
        );
    }

    #[test]
    fn entree_joueur_vers_commandes_borne_les_champs() {
        // case par défaut 0 : même comportement que l'ancien vers_input (Digit1 pressé)
        assert_eq!(EntreeJoueur::default().case, 0);
        assert_eq!(
            entree_vers_commandes(&EntreeJoueur::default()).case,
            Some(0)
        );
        assert_eq!(
            entree_vers_commandes(&EntreeJoueur {
                case: -1,
                ..Default::default()
            })
            .case,
            None
        );
        let e = EntreeJoueur {
            case: 9,
            ..Default::default()
        };
        assert_eq!(
            entree_vers_commandes(&e).case,
            None,
            "case hors bornes ignorée"
        );
        let e = EntreeJoueur {
            case: 8,
            ..Default::default()
        };
        assert_eq!(entree_vers_commandes(&e).case, Some(8));
        // même règle que l'ancien vers_input : saut_presse n'agit que si le saut est tenu
        let e = EntreeJoueur {
            saut: false,
            saut_presse: true,
            ..Default::default()
        };
        assert!(!entree_vers_commandes(&e).saut_presse);
        let e = EntreeJoueur {
            saut: true,
            saut_presse: true,
            ..Default::default()
        };
        assert!(entree_vers_commandes(&e).saut_presse);
        // depuis_commandes borne aussi la case
        let c = EntreeSimulation {
            case: Some(9),
            ..Default::default()
        };
        assert_eq!(entree_depuis_commandes(&c).case, -1);
    }
}
