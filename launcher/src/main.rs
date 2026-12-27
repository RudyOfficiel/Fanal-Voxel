//! FANAL Launcher : profils locaux, actualités et choix des versions du jeu.
//! Programme séparé du jeu, dans le même thème (encre bleu nuit, laiton, police pixel).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod archive;
mod gfx;
mod installation;
mod manifeste;
mod profils;
mod sha256;
mod ui;

use gfx::Gfx;
use manifeste::{Actualite, Actualites, Manifeste, Version};

enum MessageTache {
    Etape(String),
    Fini(Result<PathBuf, String>),
}
/// Intervalle entre deux vérifications automatiques de mise à jour : une heure.
const VERIF_INTERVALLE: Duration = Duration::from_secs(3600);

/// État de mise à jour : dernière version publiée comparée au jeu installé,
/// et version de ce launcher comparée à celle du manifeste.
#[derive(Clone, Debug, PartialEq)]
struct Bilan {
    jeu_publie: Option<String>,
    jeu_a_jour: bool,
    launcher_actuel: String,
    launcher_publie: Option<String>,
    launcher_a_jour: bool,
}
use profils::{Profil, Profils, TEINTES};
use std::path::PathBuf;
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};
use ui::{hex, Atlas, Ui, BRASS, CREAM, DIM, LINE, TEAL};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(windows)]
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{Icon, Window, WindowId};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Onglet {
    Jouer,
    Actualites,
    Profils,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Champ {
    Nom,
    Pin,
    Code,
}
#[derive(Default)]
struct Entrees {
    mouse: (f32, f32),
    click: bool,
    /// crans de molette accumulés depuis la dernière image (positif = vers le haut)
    molette: f32,
    text: String,
    pressed: Vec<KeyCode>,
}
impl Entrees {
    fn hit(&self, k: KeyCode) -> bool {
        self.pressed.contains(&k)
    }
}

struct Etat {
    profils: Profils,
    onglet: Onglet,
    creer_ouvert: bool,
    form_nom: String,
    form_teinte: u8,
    form_pin_actif: bool,
    form_pin: String,
    focus: Champ,
    profil_en_attente: Option<String>,
    code: String,
    scroll_profils: usize,
    scroll_jouer: usize,
    scroll_actu: usize,
    message: String,
    message_ok: bool,
    quitter: bool,
    manifeste: Manifeste,
    actualites: Vec<Actualite>,
    version_choisie: Option<String>,
    actu_sel: usize,
    actualisation: Option<mpsc::Receiver<Result<(Manifeste, Actualites), String>>>,
    actualisation_auto: bool,
    derniere_verif: Option<Instant>,
    tache: Option<mpsc::Receiver<MessageTache>>,
    statut: String,
    statut_ok: bool,
}
impl Etat {
    fn charger() -> Etat {
        let (mut profils, err) = profils::charger();
        // un profil actif protégé par un code PIN redemande le code à chaque démarrage
        let mut profil_en_attente = None;
        if let Some(p) = profils.actif() {
            if !p.pin_hash.is_empty() {
                profil_en_attente = Some(p.id.clone());
                profils.actif = None;
            }
        }
        let onglet = if profils.actif().is_some() {
            Onglet::Jouer
        } else {
            Onglet::Profils
        };
        let focus = if profil_en_attente.is_some() {
            Champ::Code
        } else {
            Champ::Nom
        };
        let manifeste = manifeste::charger_manifeste_cache().unwrap_or_default();
        let actualites = manifeste::charger_actualites_cache()
            .map(|a| a.entrees)
            .unwrap_or_default();
        let mut e = Etat {
            profils,
            onglet,
            creer_ouvert: false,
            form_nom: String::new(),
            form_teinte: 0,
            form_pin_actif: false,
            form_pin: String::new(),
            focus,
            profil_en_attente,
            code: String::new(),
            scroll_profils: 0,
            scroll_jouer: 0,
            scroll_actu: 0,
            message: err.unwrap_or_default(),
            message_ok: false,
            quitter: false,
            manifeste,
            actualites,
            version_choisie: None,
            actu_sel: 0,
            actualisation: None,
            actualisation_auto: false,
            derniere_verif: Some(Instant::now()),
            tache: None,
            statut: String::new(),
            statut_ok: true,
        };
        e.choisir_version_defaut();
        e
    }
    /// Toutes les versions connues : manifeste, plus celles installées localement.
    fn versions(&self) -> Vec<Version> {
        let mut v = self.manifeste.versions.clone();
        let installees = manifeste::versions_installees();
        for n in &installees {
            if !v.iter().any(|x| &x.version == n) {
                v.push(Version {
                    version: n.clone(),
                    tag: format!("v{n}"),
                    date: String::new(),
                    title: "Version installée localement".into(),
                    channel: "stable".into(),
                    notes: "Cette version est présente dans le dossier du launcher, mais pas dans versions.json.".into(),
                    windows_x64: None,
                });
            }
        }
        v.sort_by_key(|x| std::cmp::Reverse(manifeste::cle_version(&x.version)));
        v
    }
    /// Choix par défaut : la dernière version du profil si elle est installée, sinon une installée, sinon la plus récente publiée.
    fn choisir_version_defaut(&mut self) {
        let v = self.versions();
        if v.is_empty() {
            self.version_choisie = None;
            return;
        }
        let pref = self
            .profils
            .actif()
            .and_then(|p| p.derniere_version.clone());
        if let Some(p) = pref {
            if v.iter().any(|x| x.version == p) {
                self.version_choisie = Some(p);
                return;
            }
        }
        if let Some(x) = v.iter().find(|x| manifeste::version_installee(&x.version)) {
            self.version_choisie = Some(x.version.clone());
            return;
        }
        self.version_choisie = Some(v[0].version.clone());
    }
    /// Compare le manifeste aux versions installées et à la version de ce launcher.
    fn bilan(&self) -> Bilan {
        let jeu_publie = manifeste::derniere_version(&self.manifeste).map(|v| v.version.clone());
        let jeu_installee = manifeste::versions_installees().into_iter().next();
        let jeu_a_jour = match (&jeu_publie, &jeu_installee) {
            (None, _) => true,
            (Some(p), Some(i)) => manifeste::version_a_jour(i, p),
            (Some(_), None) => false,
        };
        let launcher_actuel = env!("CARGO_PKG_VERSION").to_string();
        let launcher_publie = self.manifeste.launcher.as_ref().map(|l| l.version.clone());
        let launcher_a_jour = launcher_publie
            .as_deref()
            .is_none_or(|p| manifeste::version_a_jour(&launcher_actuel, p));
        Bilan {
            jeu_publie,
            jeu_a_jour,
            launcher_actuel,
            launcher_publie,
            launcher_a_jour,
        }
    }
    /// Texte court de l'état du jeu pour l'en-tête de l'onglet Jouer.
    fn texte_jeu(&self, b: &Bilan) -> String {
        match (&b.jeu_publie, b.jeu_a_jour) {
            (None, _) => "Jeu : versions indisponibles".into(),
            (Some(p), true) => format!("Jeu à jour · v{p}"),
            (Some(p), false) => format!("Jeu : v{p} disponible"),
        }
    }
    /// Texte court de la version du launcher pour la barre du haut.
    fn texte_launcher(&self, b: &Bilan) -> String {
        match &b.launcher_publie {
            Some(p) if !b.launcher_a_jour => {
                format!("LAUNCHER {} · MAJ {p}", b.launcher_actuel)
            }
            _ => format!("LAUNCHER {}", b.launcher_actuel),
        }
    }
    /// Phrase de statut après une actualisation.
    fn resume_maj(&self, b: &Bilan) -> String {
        let mut maj: Vec<String> = vec![];
        if !b.jeu_a_jour {
            if let Some(p) = &b.jeu_publie {
                maj.push(format!("jeu v{p}"));
            }
        }
        if !b.launcher_a_jour {
            if let Some(p) = &b.launcher_publie {
                maj.push(format!("launcher v{p}"));
            }
        }
        if !maj.is_empty() {
            return format!("Mise à jour disponible : {}.", maj.join(", "));
        }
        match &b.jeu_publie {
            Some(p) => format!("À jour · jeu v{p}, launcher v{}.", b.launcher_actuel),
            None if self.manifeste.versions.is_empty() => {
                "Aucune version publiée dans versions.json pour l'instant.".into()
            }
            None => format!("À jour · launcher v{}.", b.launcher_actuel),
        }
    }
    /// Lance la lecture de versions.json et actualites.json dans un fil, sans bloquer l'interface.
    fn lancer_actualisation(&mut self) {
        self.lancer_actualisation_mode(false);
    }
    fn lancer_actualisation_mode(&mut self, auto: bool) {
        if self.actualisation.is_some() || (auto && self.tache.is_some()) {
            return;
        }
        if !auto && self.tache.is_none() {
            self.statut = "Actualisation en cours…".into();
            self.statut_ok = true;
        }
        self.actualisation_auto = auto;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = match manifeste::rafraichir_manifeste() {
                Ok(m) => {
                    let actus = manifeste::rafraichir_actualites()
                        .ok()
                        .or_else(manifeste::charger_actualites_cache)
                        .unwrap_or_default();
                    Ok((m, actus))
                }
                Err(e) => Err(e),
            };
            let _ = tx.send(res);
        });
        self.actualisation = Some(rx);
    }
    /// Vérifie toutes les heures si une nouvelle release du jeu ou du launcher est sortie.
    fn verif_horaire(&mut self) {
        self.verif_horaire_a(Instant::now());
    }
    fn verif_horaire_a(&mut self, maintenant: Instant) {
        let Some(t) = self.derniere_verif else {
            return;
        };
        if maintenant.saturating_duration_since(t) < VERIF_INTERVALLE {
            return;
        }
        if self.tache.is_some() || self.actualisation.is_some() {
            return;
        }
        self.derniere_verif = Some(maintenant);
        self.lancer_actualisation_mode(true);
    }
    /// Regarde si le fil d'actualisation a fini (sans attendre).
    fn poll_actualisation(&mut self) {
        let recu = match &self.actualisation {
            Some(rx) => match rx.try_recv() {
                Ok(r) => Some(Some(r)),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Some(Err("Actualisation interrompue.".into())))
                }
            },
            None => Some(None),
        };
        match recu {
            Some(Some(Ok((m, a)))) => {
                let auto = self.actualisation_auto;
                self.actualisation = None;
                self.actualisation_auto = false;
                self.derniere_verif = Some(Instant::now());
                self.manifeste = m;
                self.actualites = a.entrees;
                if self.actu_sel >= self.actualites.len() {
                    self.actu_sel = 0;
                }
                let liste = self.versions();
                if !self
                    .version_choisie
                    .as_ref()
                    .is_some_and(|v| liste.iter().any(|x| &x.version == v))
                {
                    self.choisir_version_defaut();
                }
                if self.tache.is_none() {
                    let b = self.bilan();
                    let maj = !b.jeu_a_jour || !b.launcher_a_jour;
                    // une vérification horaire silencieuse ne remplace le statut que s'il y a du nouveau
                    if !auto || maj || self.statut.is_empty() {
                        self.statut = self.resume_maj(&b);
                        self.statut_ok = true;
                    }
                }
            }
            Some(Some(Err(e))) => {
                let auto = self.actualisation_auto;
                self.actualisation = None;
                self.actualisation_auto = false;
                self.derniere_verif = Some(Instant::now());
                if !auto && self.tache.is_none() {
                    let cache = if self.manifeste.versions.is_empty() && self.actualites.is_empty()
                    {
                        ""
                    } else {
                        " Liste hors ligne affichée."
                    };
                    self.statut = format!("{e}{cache}");
                    self.statut_ok = false;
                }
            }
            _ => {}
        }
    }
    /// Installe une version dans un fil séparé (téléchargement, SHA-256, extraction).
    fn lancer_installation(&mut self, version: Version) {
        if self.tache.is_some() {
            return;
        }
        self.statut = format!(
            "Préparation de l'installation de la version {}…",
            version.version
        );
        self.statut_ok = true;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let tx_etape = tx.clone();
            let etape = |s: &str| {
                let _ = tx_etape.send(MessageTache::Etape(s.to_string()));
            };
            let res = installation::installer(&version, &etape);
            let _ = tx.send(MessageTache::Fini(res));
        });
        self.tache = Some(rx);
    }
    /// Sauvegarde les mondes si la version change, puis lance le jeu avec le profil actif.
    fn lancer_jeu(&mut self, version: &str) {
        if self.tache.is_some() {
            return;
        }
        let Some(profil) = self.profils.actif().cloned() else {
            self.statut = "Choisissez un profil avant de jouer.".into();
            self.statut_ok = false;
            return;
        };
        match installation::lancer_version(&profil, version) {
            Ok(l) => {
                if let Some(p) = self.profils.actif_mut() {
                    p.derniere_version = Some(version.to_string());
                }
                let enr = profils::enregistrer(&self.profils);
                let mut m = format!("FANAL v{version} lancé avec le profil {}.", profil.nom);
                if l.sauvegarde.is_some() {
                    m.push_str(" Mondes sauvegardés avant le changement de version.");
                }
                let _ = l.exe;
                match enr {
                    Ok(()) => {
                        self.statut = m;
                        self.statut_ok = true;
                    }
                    Err(e) => {
                        self.statut = format!("{m} Profil non enregistré : {e}");
                        self.statut_ok = false;
                    }
                }
            }
            Err(e) => {
                self.statut = e;
                self.statut_ok = false;
            }
        }
    }
    /// Regarde si l'installation en cours a fini (sans attendre).
    fn poll_tache(&mut self) {
        let mut etapes: Vec<String> = vec![];
        let mut fini: Option<Result<PathBuf, String>> = None;
        if let Some(rx) = &self.tache {
            loop {
                match rx.try_recv() {
                    Ok(MessageTache::Etape(s)) => etapes.push(s),
                    Ok(MessageTache::Fini(r)) => {
                        fini = Some(r);
                        break;
                    }
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => {
                        fini = Some(Err("Installation interrompue.".into()));
                        break;
                    }
                }
            }
        }
        for s in etapes {
            self.statut = s;
        }
        if let Some(r) = fini {
            self.tache = None;
            match r {
                Ok(exe) => {
                    let v = exe
                        .parent()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("FANAL");
                    self.statut = format!("Version {v} installée. Cliquez sur Jouer.");
                    self.statut_ok = true;
                }
                Err(e) => {
                    self.statut = e;
                    self.statut_ok = false;
                }
            }
        }
    }
    fn ouvrir_creation(&mut self) {
        self.creer_ouvert = true;
        self.form_nom.clear();
        self.form_teinte = 0;
        self.form_pin_actif = false;
        self.form_pin.clear();
        self.focus = Champ::Nom;
        self.message.clear();
        self.message_ok = false;
    }
    fn creer_profil(&mut self) {
        let pin = if self.form_pin_actif {
            self.form_pin.as_str()
        } else {
            ""
        };
        match self.profils.creer(&self.form_nom, self.form_teinte, pin) {
            Ok(p) => {
                if let Err(e) = profils::enregistrer(&self.profils) {
                    self.message = e;
                    self.message_ok = false;
                    return;
                }
                self.creer_ouvert = false;
                self.form_nom.clear();
                self.form_pin.clear();
                self.form_pin_actif = false;
                self.onglet = Onglet::Jouer;
                self.message = format!("Profil « {} » créé. Bienvenue !", p.nom);
                self.message_ok = true;
            }
            Err(e) => {
                self.message = e;
                self.message_ok = false;
            }
        }
    }
    fn choisir_profil(&mut self, id: &str) {
        if self.profils.a_un_pin(id) {
            self.profil_en_attente = Some(id.to_string());
            self.code.clear();
            self.focus = Champ::Code;
            self.message.clear();
            return;
        }
        if let Err(e) = self.profils.selectionner(id, "") {
            self.message = e;
            self.message_ok = false;
            return;
        }
        if let Err(e) = profils::enregistrer(&self.profils) {
            self.message = e;
            self.message_ok = false;
            return;
        }
        self.onglet = Onglet::Jouer;
        self.message.clear();
    }
    fn valider_code(&mut self) {
        let Some(id) = self.profil_en_attente.clone() else {
            return;
        };
        if let Err(e) = self.profils.selectionner(&id, &self.code) {
            self.message = e;
            self.message_ok = false;
            self.code.clear();
            return;
        }
        let _ = profils::enregistrer(&self.profils);
        self.profil_en_attente = None;
        self.code.clear();
        self.message.clear();
        self.onglet = Onglet::Jouer;
    }
    fn verrouiller(&mut self) {
        self.profils.verrouiller();
        let _ = profils::enregistrer(&self.profils);
        self.onglet = Onglet::Profils;
        self.message.clear();
    }
    fn saisir_texte(&mut self, texte: &str, champ: Champ, max: usize, chiffres: bool) {
        for c in texte.chars() {
            let ok = if chiffres {
                c.is_ascii_digit()
            } else {
                !c.is_control() && (c.is_alphanumeric() || " -_'.".contains(c)) && Ui::glyphe(c)
            };
            if !ok {
                continue;
            }
            let v = match champ {
                Champ::Nom => &mut self.form_nom,
                Champ::Pin => &mut self.form_pin,
                Champ::Code => &mut self.code,
            };
            if v.chars().count() < max {
                v.push(c);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Fond et éléments communs (thème FANAL)
// ---------------------------------------------------------------------------

/// Petit tirage déterministe pour les étoiles et les vagues du décor.
fn hasard(i: u32) -> f32 {
    let mut x = i.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
    x = (x ^ (x >> 15)).wrapping_mul(2_246_822_519);
    x = (x ^ (x >> 13)).wrapping_mul(3_266_489_917);
    (x ^ (x >> 16)) as f32 / u32::MAX as f32
}

/// Décor de nuit : ciel, étoiles, phare et faisceau, mer. Même esprit que l'écran de chargement.
fn fond(ui: &mut Ui, t: f32) {
    let (w, h) = (ui.w, ui.h);
    let hz = (h * 0.66).round();
    ui.grad(0.0, 0.0, w, hz, hex(0x060b17, 1.0), hex(0x1b2b4a, 1.0));
    for i in 0..90u32 {
        let x = (hasard(i) * w).floor();
        let y = (hasard(i + 500) * (hz - 10.0)).floor();
        let scint = 0.45 + 0.4 * ((t * 0.9 + i as f32 * 0.7).sin() * 0.5 + 0.5);
        let c = if i % 11 == 0 {
            hex(0xffe6a8, scint)
        } else {
            hex(0xcfd8ee, scint * 0.8)
        };
        let s = if i % 17 == 0 { 2.0 } else { 1.0 };
        ui.rect(x, y, s, s, c);
    }
    // halo de la lampe et faisceaux
    let (lx, ly) = ((w * 0.83).round(), (hz - 70.0).round());
    let puls = 0.10 + 0.035 * (t * 1.3).sin();
    ui.poly4(
        [
            (lx, ly),
            (lx + 240.0, ly - 48.0),
            (lx + 240.0, ly + 34.0),
            (lx, ly + 4.0),
        ],
        [
            hex(0xffdf9a, puls * 2.2),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, puls * 1.4),
        ],
    );
    ui.poly4(
        [
            (lx, ly),
            (lx - 210.0, ly - 28.0),
            (lx - 210.0, ly + 54.0),
            (lx, ly + 4.0),
        ],
        [
            hex(0xffdf9a, puls * 1.7),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, puls),
        ],
    );
    ui.rect(lx - 16.0, ly - 16.0, 32.0, 32.0, hex(0xffd76a, 0.10));
    // mer
    ui.grad(0.0, hz, w, h - hz, hex(0x172b43, 1.0), hex(0x070d18, 1.0));
    ui.rect(0.0, hz - 1.0, w, 1.0, hex(0x5b7096, 0.65));
    for i in 0..26u32 {
        let y = hz + 5.0 + i as f32 * ((h - hz - 8.0) / 26.0);
        let larg = 18.0 + hasard(i + 70) * 70.0;
        let x = hasard(i + 140) * w;
        ui.rect(x.round(), y.round(), larg, 1.0, hex(0x8aa0c4, 0.10));
    }
    // reflet de la lampe sur l'eau
    for i in 0..9u32 {
        let y = hz + 4.0 + i as f32 * 8.0;
        let large = 18.0 - i as f32 * 1.4 + ((t * 1.7 + i as f32).sin() * 4.0);
        ui.rect(
            (lx - large / 2.0 + (hasard(i + 300) - 0.5) * 10.0).round(),
            y.round(),
            large.max(3.0),
            2.0,
            hex(0xffd76a, 0.20 - i as f32 * 0.018),
        );
    }
    // silhouette du phare (tour, galerie, lanterne, toit)
    let (tx, ty) = (lx - 15.0, hz - 32.0);
    ui.rect(tx, ty, 30.0, 64.0, hex(0x0a1120, 1.0));
    ui.rect(tx + 3.0, ty + 8.0, 24.0, 6.0, hex(0x7a5526, 0.85));
    ui.rect(tx + 4.0, ty + 24.0, 22.0, 5.0, hex(0x7a5526, 0.85));
    ui.rect(tx - 3.0, ty - 4.0, 36.0, 5.0, hex(0x0a1120, 1.0));
    ui.rect(tx + 4.0, ty - 17.0, 22.0, 13.0, hex(0x0f1a2e, 1.0));
    ui.rect(tx + 7.0, ty - 14.0, 16.0, 9.0, hex(0xffe6a8, 0.95));
    ui.rect(tx + 9.0, ty - 25.0, 12.0, 8.0, hex(0x0a1120, 1.0));
    ui.rect(tx + 11.0, ty - 29.0, 8.0, 4.0, hex(0x0a1120, 1.0));
    // rochers et premier plan
    for i in 0..8u32 {
        let x = w - 30.0 - i as f32 * 16.0;
        let hh = 10.0 + hasard(i + 900) * 22.0;
        ui.rect(x, hz + 26.0 - hh, 18.0, hh + 20.0, hex(0x080e1b, 1.0));
    }
    // bandes sombres en haut et en bas pour la lisibilité
    ui.grad(0.0, 0.0, w, 54.0, hex(0x04070e, 0.55), hex(0x04070e, 0.0));
    ui.grad(
        0.0,
        h - 54.0,
        w,
        54.0,
        hex(0x04070e, 0.0),
        hex(0x04070e, 0.65),
    );
}

fn avatar(ui: &mut Ui, x: f32, y: f32, taille: f32, p: &Profil, actif: bool) {
    let c = TEINTES[p.teinte as usize % TEINTES.len()].0;
    ui.rect(
        x - 1.0,
        y - 1.0,
        taille + 2.0,
        taille + 2.0,
        hex(0x05070d, 0.9),
    );
    ui.rect(
        x,
        y,
        taille,
        taille,
        [c[0] * 0.55, c[1] * 0.55, c[2] * 0.55, 1.0],
    );
    ui.frame(
        x - 1.0,
        y - 1.0,
        taille + 2.0,
        taille + 2.0,
        if actif { BRASS } else { LINE },
    );
    let initiale: String = p
        .nom
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    ui.center(x + taille / 2.0, y + (taille - 7.0) / 2.0, &initiale, CREAM);
}

/// Applique la molette à une liste quand le curseur est au-dessus et borne la position.
#[allow(clippy::too_many_arguments)]
fn defiler(
    inp: &Entrees,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scroll: &mut usize,
    total: usize,
    max: usize,
) {
    let max = max.max(1);
    let haut = total.saturating_sub(max);
    *scroll = (*scroll).min(haut);
    let (mx, my) = inp.mouse;
    let dedans = mx >= x && my >= y && mx < x + w && my < y + h;
    if total > max && dedans && inp.molette != 0.0 {
        let pas = if inp.molette.abs() >= 1.0 {
            inp.molette.round() as i32
        } else {
            inp.molette.signum() as i32
        };
        *scroll = (*scroll as i32 - pas).clamp(0, haut as i32) as usize;
    }
}

/// Boutons « Haut » et « Bas » d'une liste paginée, avec la plage visible.
/// Renvoie la nouvelle position quand un bouton est cliqué.
fn pager(ui: &mut Ui, x: f32, y: f32, scroll: usize, total: usize, max: usize) -> Option<usize> {
    let max = max.max(1);
    let haut = total.saturating_sub(max);
    if total <= max {
        return None;
    }
    let scroll = scroll.min(haut);
    let mut n = None;
    if ui.button(x, y, 36.0, 14.0, "Haut", scroll > 0) {
        n = Some(scroll - 1);
    }
    if ui.button(x + 40.0, y, 36.0, 14.0, "Bas", scroll < haut) {
        n = Some((scroll + 1).min(haut));
    }
    ui.text(
        x + 80.0,
        y + 4.0,
        &format!("{}-{}", scroll + 1, (scroll + max).min(total)),
        DIM,
    );
    n
}

#[allow(clippy::too_many_arguments)]
fn champ_saisie(
    ui: &mut Ui,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    valeur: &str,
    indice: &str,
    focus: bool,
    secret: bool,
    t: f32,
) {
    ui.rect(x, y, w, h, hex(0x0c1120, 0.95));
    ui.frame(x, y, w, h, if focus { BRASS } else { LINE });
    let montre = if secret {
        "*".repeat(valeur.chars().count())
    } else {
        valeur.to_string()
    };
    if montre.is_empty() && !focus {
        ui.text(
            x + 6.0,
            y + (h - 7.0) / 2.0,
            indice,
            [0.55, 0.60, 0.72, 0.75],
        );
    } else {
        let curseur = focus && (t * 2.0) as i32 % 2 == 0;
        let s = if curseur {
            format!("{montre}_")
        } else {
            montre
        };
        ui.text(
            x + 6.0,
            y + (h - 7.0) / 2.0,
            &Ui::court(&s, ((w - 12.0) / 5.0).max(4.0) as usize),
            CREAM,
        );
    }
}

// ---------------------------------------------------------------------------
// Écran de création de profil
// ---------------------------------------------------------------------------

fn ecran_creation(ui: &mut Ui, e: &mut Etat, inp: &Entrees, t: f32) {
    let (w, h) = (ui.w, ui.h);
    ui.rect(0.0, 0.0, w, h, hex(0x050912, 0.35));
    let (pw, ph) = (372.0f32.min(w - 16.0), 286.0f32.min(h - 16.0));
    let (x, y) = ((w - pw) / 2.0, (h - ph) / 2.0);
    ui.panel(x, y, pw, ph);
    ui.center(x + pw / 2.0, y + 14.0, "CRÉER VOTRE PROFIL", BRASS);
    let expl = "Compte local sur ce PC. Aucun compte en ligne, aucune inscription.";
    for (i, l) in ui.wrap(expl, pw - 36.0).iter().enumerate() {
        ui.center(x + pw / 2.0, y + 28.0 + i as f32 * 10.0, l, DIM);
    }
    // nom
    let ny = y + 58.0;
    ui.text(x + 18.0, ny, "Nom du joueur", DIM);
    let nf = (x + 18.0, ny + 11.0, pw - 36.0, 20.0);
    if ui.click && ui.over(nf.0, nf.1, nf.2, nf.3) {
        e.focus = Champ::Nom;
    }
    if e.focus == Champ::Nom {
        e.saisir_texte(&inp.text, Champ::Nom, 20, false);
        if inp.hit(KeyCode::Backspace) {
            e.form_nom.pop();
        }
    }
    champ_saisie(
        ui,
        nf.0,
        nf.1,
        nf.2,
        nf.3,
        &e.form_nom,
        "Ex. Rudy",
        e.focus == Champ::Nom,
        false,
        t,
    );
    // couleurs
    ui.text(x + 18.0, ny + 43.0, "Couleur", DIM);
    for (i, (c, nom)) in TEINTES.iter().enumerate() {
        let sx = x + 18.0 + i as f32 * 30.0;
        let sy = ny + 56.0;
        let hov = ui.over(sx, sy, 24.0, 20.0);
        ui.rect(
            sx,
            sy,
            24.0,
            20.0,
            [c[0] * 0.60, c[1] * 0.60, c[2] * 0.60, 1.0],
        );
        ui.frame(
            sx,
            sy,
            24.0,
            20.0,
            if e.form_teinte == i as u8 || hov {
                BRASS
            } else {
                LINE
            },
        );
        if hov && ui.click {
            e.form_teinte = i as u8;
        }
        if e.form_teinte == i as u8 {
            ui.rect(sx + 9.0, sy + 7.0, 6.0, 6.0, CREAM);
        }
        let _ = nom;
    }
    // PIN
    let py = ny + 86.0;
    if ui.button(x + 18.0, py, 178.0, 18.0, "Code PIN (facultatif)", true) {
        e.form_pin_actif = !e.form_pin_actif;
        if !e.form_pin_actif {
            e.form_pin.clear();
        } else {
            e.focus = Champ::Pin;
        }
    }
    if e.form_pin_actif {
        ui.frame(x + 18.0, py, 178.0, 18.0, BRASS);
    }
    if e.form_pin_actif {
        ui.text(x + 18.0, py + 24.0, "Code PIN (4 à 8 chiffres)", DIM);
        let pf = (x + 18.0, py + 35.0, 132.0, 20.0);
        if ui.click && ui.over(pf.0, pf.1, pf.2, pf.3) {
            e.focus = Champ::Pin;
        }
        if e.focus == Champ::Pin {
            e.saisir_texte(&inp.text, Champ::Pin, 8, true);
            if inp.hit(KeyCode::Backspace) {
                e.form_pin.pop();
            }
        }
        champ_saisie(
            ui,
            pf.0,
            pf.1,
            pf.2,
            pf.3,
            &e.form_pin,
            "4 à 8 chiffres",
            e.focus == Champ::Pin,
            true,
            t,
        );
        ui.text(
            x + 158.0,
            py + 42.0,
            "PIN local, ce n'est pas un mot de passe.",
            DIM,
        );
    } else {
        for (i, l) in ui
            .wrap("PIN local : protège ce profil sur ce PC.", 132.0)
            .iter()
            .enumerate()
        {
            ui.text(x + 204.0, py + 3.0 + i as f32 * 10.0, l, DIM);
        }
    }
    if inp.hit(KeyCode::Tab) {
        e.focus = if e.form_pin_actif && e.focus == Champ::Nom {
            Champ::Pin
        } else {
            Champ::Nom
        };
    }
    if !e.message.is_empty() {
        ui.text(
            x + 18.0,
            y + ph - 52.0,
            &Ui::court(&e.message, 56),
            if e.message_ok {
                TEAL
            } else {
                hex(0xe08a6a, 1.0)
            },
        );
    }
    let by = y + ph - 32.0;
    let annuler = !e.profils.liste.is_empty();
    if ui.button(
        x + 18.0,
        by,
        150.0,
        22.0,
        if annuler { "Annuler" } else { "Quitter" },
        true,
    ) {
        if annuler {
            e.creer_ouvert = false;
            e.message.clear();
        } else {
            e.quitter = true;
        }
    }
    let creer = ui.button(x + pw - 168.0, by, 150.0, 22.0, "Créer le profil", true)
        || inp.hit(KeyCode::Enter);
    if creer {
        e.creer_profil();
    }
    // petite note de bas de panneau
    ui.center(
        x + pw / 2.0,
        y + ph + 12.0,
        "FANAL · launcher local",
        [0.80, 0.84, 0.93, 0.55],
    );
}

// ---------------------------------------------------------------------------
// Barre latérale
// ---------------------------------------------------------------------------

fn barre_laterale(ui: &mut Ui, e: &mut Etat, t: f32) {
    let w = ui.w;
    ui.rect(0.0, 0.0, w, 46.0, hex(0x070c18, 0.72));
    ui.rect(0.0, 46.0, w, 1.0, hex(0x4a5778, 0.55));
    // marque
    let bilan = e.bilan();
    let txt_launcher = e.texte_launcher(&bilan);
    ui.text_k(18.0, 11.0, "FANAL", BRASS, 1.7, true);
    ui.text(95.0, 11.0, "veilleur de nuit", [0.62, 0.68, 0.82, 0.80]);
    ui.text(
        95.0,
        21.0,
        &txt_launcher,
        if bilan.launcher_a_jour { DIM } else { BRASS },
    );
    // pastille de la lampe
    let puls = 0.55 + 0.35 * (t * 1.8).sin();
    ui.rect(
        95.0 + ui.width("veilleur de nuit") + 4.0,
        13.0,
        4.0,
        4.0,
        hex(0xffd76a, puls),
    );
    // onglets
    let labels = [
        (Onglet::Jouer, "Jouer"),
        (Onglet::Actualites, "Actualités"),
        (Onglet::Profils, "Profils"),
    ];
    let mut x = (95.0 + ui.width(&txt_launcher) + 14.0).max(228.0);
    for (onglet, label) in labels {
        let bw = ui.width(label) + 24.0;
        let actif = e.onglet == onglet && e.profils.actif().is_some() && !e.creer_ouvert;
        let hov = ui.over(x, 14.0, bw, 20.0) && e.profils.actif().is_some() && !e.creer_ouvert;
        ui.rect(
            x,
            14.0,
            bw,
            20.0,
            if actif {
                hex(0x2e3b5e, 0.96)
            } else if hov {
                hex(0x24304e, 0.9)
            } else {
                hex(0x10182a, 0.55)
            },
        );
        ui.frame(
            x,
            14.0,
            bw,
            20.0,
            if actif {
                BRASS
            } else if hov {
                LINE
            } else {
                hex(0x2a3450, 0.8)
            },
        );
        ui.center(
            x + bw / 2.0,
            21.0,
            label,
            if actif || hov { CREAM } else { DIM },
        );
        if hov && ui.click && e.profils.actif().is_some() && !e.creer_ouvert {
            e.onglet = onglet;
            e.message.clear();
        }
        x += bw + 6.0;
    }
    // profil actif à droite
    if let Some(p) = e.profils.actif().cloned() {
        let nom = Ui::court(&p.nom, 16);
        let bw = 28.0 + ui.width(&nom) + (if p.pin_hash.is_empty() { 0.0 } else { 26.0 });
        let x = w - bw - 14.0;
        ui.rect(x, 10.0, bw, 26.0, hex(0x0c1120, 0.85));
        ui.frame(x, 10.0, bw, 26.0, LINE);
        avatar(ui, x + 5.0, 14.0, 18.0, &p, true);
        ui.text(x + 29.0, 20.0, &nom, CREAM);
        if !p.pin_hash.is_empty() {
            ui.text(x + 29.0 + ui.width(&nom) + 6.0, 20.0, "PIN", BRASS);
        }
    }
}

// ---------------------------------------------------------------------------
// Onglet Profils (liste, verrouillage, code PIN)
// ---------------------------------------------------------------------------

fn ecran_profils(ui: &mut Ui, e: &mut Etat, inp: &Entrees, _t: f32) {
    let (w, h) = (ui.w, ui.h);
    let (x, y, pw, ph) = (16.0, 58.0, w - 32.0, h - 74.0);
    ui.panel(x, y, pw, ph);
    ui.text(x + 16.0, y + 14.0, "PROFILS LOCAUX", BRASS);
    // liste à gauche, défilante au-delà de la hauteur disponible
    let lx = x + 14.0;
    let lw = 226.0f32.min((pw - 40.0) * 0.48);
    let bas_liste = y + ph - 44.0;
    let maxp = (((bas_liste - (y + 38.0)) / 35.0).floor() as usize) + 1;
    let total = e.profils.liste.len();
    if total > maxp {
        ui.right(
            x + pw - 16.0 - 122.0,
            y + 14.0,
            &format!("{total} profil(s)"),
            DIM,
        );
        if let Some(n) = pager(
            ui,
            x + pw - 16.0 - 112.0,
            y + 8.0,
            e.scroll_profils,
            total,
            maxp,
        ) {
            e.scroll_profils = n;
        }
    } else {
        ui.right(
            x + pw - 16.0,
            y + 14.0,
            &format!("{total} profil(s) · 12 au plus"),
            DIM,
        );
    }
    ui.rect(x + 12.0, y + 28.0, pw - 24.0, 1.0, LINE);
    defiler(
        inp,
        lx,
        y + 38.0,
        lw,
        bas_liste - (y + 38.0),
        &mut e.scroll_profils,
        total,
        maxp,
    );
    let mut py = y + 38.0;
    let mut choisir: Option<String> = None;
    let debut = e.scroll_profils.min(total.saturating_sub(maxp));
    for p in e.profils.liste.iter().skip(debut).take(maxp) {
        let actif = e.profils.actif.as_deref() == Some(p.id.as_str());
        let hov = ui.over(lx, py, lw, 32.0);
        ui.rect(
            lx,
            py,
            lw,
            32.0,
            if actif {
                hex(0x26324f, 0.96)
            } else if hov {
                hex(0x1c2740, 0.94)
            } else {
                hex(0x101828, 0.72)
            },
        );
        ui.frame(
            lx,
            py,
            lw,
            32.0,
            if actif {
                BRASS
            } else if hov {
                LINE
            } else {
                hex(0x2a3450, 0.8)
            },
        );
        avatar(ui, lx + 7.0, py + 6.0, 20.0, p, actif);
        ui.text(lx + 34.0, py + 7.0, &Ui::court(&p.nom, 20), CREAM);
        let info = match &p.derniere_version {
            Some(v) => format!("dernière version : {v}"),
            None => format!("créé le {}", p.cree),
        };
        ui.text(lx + 34.0, py + 19.0, &info, DIM);
        if !p.pin_hash.is_empty() {
            ui.text(lx + lw - 28.0, py + 7.0, "PIN", BRASS);
        }
        if hov && ui.click && !actif {
            choisir = Some(p.id.clone());
        }
        py += 35.0;
    }
    if let Some(id) = choisir {
        e.choisir_profil(&id);
    }
    // détail à droite
    let dx = lx + lw + 14.0;
    let dw = x + pw - 14.0 - dx;
    if let Some(p) = e.profils.actif().cloned() {
        avatar(ui, dx, y + 40.0, 34.0, &p, true);
        ui.text(dx + 44.0, y + 42.0, &p.nom, CREAM);
        ui.text(
            dx + 44.0,
            y + 55.0,
            &format!("Profil local · créé le {}", p.cree),
            DIM,
        );
        let mut ly = y + 88.0;
        ui.text(dx, ly, "Mondes et réglages séparés", BRASS);
        ly += 13.0;
        let chemin = format!("profils/{}/mondes", p.id);
        for l in ui.wrap(&format!("Dossier : {chemin}"), dw) {
            ui.text(dx, ly, &l, DIM);
            ly += 11.0;
        }
        ly += 5.0;
        let texte = "Chaque profil garde ses propres mondes, réglages, photos et sons. Le launcher transmet ce dossier au jeu au lancement (FANAL_MONDES).";
        for l in ui.wrap(texte, dw) {
            ui.text(dx, ly, &l, DIM);
            ly += 11.0;
        }
        ly += 6.0;
        let pin_txt = if p.pin_hash.is_empty() {
            "Aucun code PIN : ce profil s'ouvre directement."
        } else {
            "Code PIN actif. Il verrouille l'accès au profil sur ce PC ; ce n'est pas un mot de passe fort."
        };
        for l in ui.wrap(pin_txt, dw) {
            ui.text(dx, ly, &l, DIM);
            ly += 11.0;
        }
        ui.text(
            dx,
            ly + 4.0,
            &format!(
                "Dernière version jouée : {}",
                p.derniere_version.as_deref().unwrap_or("aucune")
            ),
            DIM,
        );
    } else {
        ui.text(dx, y + 46.0, "Choisissez un profil pour jouer.", CREAM);
        let texte = "Sélectionnez un profil dans la liste. S'il possède un code PIN, le launcher le demandera. Chaque profil a ses propres mondes.";
        let mut ly = y + 64.0;
        for l in ui.wrap(texte, dw) {
            ui.text(dx, ly, &l, DIM);
            ly += 11.0;
        }
    }
    // actions
    let by = y + ph - 34.0;
    if ui.button(x + 14.0, by, 126.0, 22.0, "Nouveau profil", true) {
        e.ouvrir_creation();
    }
    if e.profils.actif().is_some() && ui.button(x + 146.0, by, 108.0, 22.0, "Verrouiller", true) {
        e.verrouiller();
    }
    if !e.message.is_empty() {
        ui.right(
            x + pw - 16.0,
            by + 8.0,
            &Ui::court(&e.message, 46),
            if e.message_ok {
                TEAL
            } else {
                hex(0xe08a6a, 1.0)
            },
        );
    }
}

fn fenetre_pin(ui: &mut Ui, e: &mut Etat, inp: &Entrees, t: f32) {
    let Some(id) = e.profil_en_attente.clone() else {
        return;
    };
    let Some(p) = e.profils.par_id(&id).cloned() else {
        e.profil_en_attente = None;
        return;
    };
    let (w, h) = (ui.w, ui.h);
    ui.rect(0.0, 0.0, w, h, hex(0x04070e, 0.62));
    let (pw, ph) = (300.0f32.min(w - 20.0), 146.0);
    let (x, y) = ((w - pw) / 2.0, (h - ph) / 2.0);
    ui.panel(x, y, pw, ph);
    ui.center(x + pw / 2.0, y + 14.0, "PROFIL VERROUILLÉ", BRASS);
    avatar(ui, x + 18.0, y + 32.0, 24.0, &p, true);
    ui.text(x + 50.0, y + 36.0, &Ui::court(&p.nom, 22), CREAM);
    ui.text(x + 50.0, y + 48.0, "Entrez le code PIN", DIM);
    let f = (x + 18.0, y + 66.0, pw - 36.0, 20.0);
    if ui.click && ui.over(f.0, f.1, f.2, f.3) {
        e.focus = Champ::Code;
    }
    e.saisir_texte(&inp.text, Champ::Code, 8, true);
    if inp.hit(KeyCode::Backspace) {
        e.code.pop();
    }
    champ_saisie(ui, f.0, f.1, f.2, f.3, &e.code, "Code PIN", true, true, t);
    if !e.message.is_empty() {
        ui.text(
            x + 18.0,
            y + 92.0,
            &Ui::court(&e.message, 42),
            hex(0xe08a6a, 1.0),
        );
    } else {
        ui.text(
            x + 18.0,
            y + 92.0,
            "PIN local : protège le profil sur ce PC.",
            [0.66, 0.72, 0.84, 0.8],
        );
    }
    if ui.button(x + 18.0, y + ph - 34.0, 120.0, 22.0, "Annuler", true) || inp.hit(KeyCode::Escape)
    {
        e.profil_en_attente = None;
        e.code.clear();
        e.message.clear();
        e.focus = Champ::Nom;
    }
    if ui.button(
        x + pw - 138.0,
        y + ph - 34.0,
        120.0,
        22.0,
        "Déverrouiller",
        true,
    ) || inp.hit(KeyCode::Enter)
    {
        e.valider_code();
    }
}

// ---------------------------------------------------------------------------
// Onglet Jouer : liste des versions (manifeste + versions installées) et notes
// ---------------------------------------------------------------------------

fn ecran_jouer(ui: &mut Ui, e: &mut Etat, inp: &Entrees) {
    let (w, h) = (ui.w, ui.h);
    let (x, y, pw, ph) = (16.0, 58.0, w - 32.0, h - 74.0);
    ui.panel(x, y, pw, ph);
    ui.text(x + 16.0, y + 14.0, "JOUER", BRASS);
    let bilan = e.bilan();
    ui.text(
        x + 76.0,
        y + 14.0,
        &e.texte_jeu(&bilan),
        if bilan.jeu_publie.is_some() && bilan.jeu_a_jour {
            TEAL
        } else if bilan.jeu_publie.is_some() {
            BRASS
        } else {
            DIM
        },
    );
    if ui.button(x + pw - 104.0, y + 8.0, 88.0, 18.0, "Actualiser", true) || inp.hit(KeyCode::F5) {
        e.lancer_actualisation();
    }
    if let Some(p) = e.profils.actif().cloned() {
        ui.right(
            x + pw - 116.0,
            y + 14.0,
            &format!("Profil : {}", Ui::court(&p.nom, 18)),
            CREAM,
        );
    }
    ui.rect(x + 12.0, y + 30.0, pw - 24.0, 1.0, LINE);
    if !e.statut.is_empty() {
        ui.text(
            x + 16.0,
            y + 36.0,
            &Ui::court(&e.statut, 90),
            if e.statut_ok { DIM } else { hex(0xe08a6a, 1.0) },
        );
    }
    let versions = e.versions();
    if versions.is_empty() {
        ui.center(
            x + pw / 2.0,
            y + 108.0,
            "Aucune version publiée pour l'instant.",
            CREAM,
        );
        let texte = "Le manifeste versions.json sera rempli à la prochaine release du jeu. Vous pouvez aussi lancer une version déjà installée dans le dossier du launcher.";
        let mut ly = y + 128.0;
        for l in ui.wrap(texte, pw - 100.0) {
            ui.center(x + pw / 2.0, ly, &l, DIM);
            ly += 11.0;
        }
        return;
    }
    let (lx, lw, ly0, rh, pas) = (x + 14.0, 216.0, y + 50.0, 40.0, 44.0);
    let max = 5usize;
    let total = versions.len();
    defiler(
        inp,
        lx,
        ly0,
        lw,
        max as f32 * pas,
        &mut e.scroll_jouer,
        total,
        max,
    );
    if let Some(n) = pager(
        ui,
        lx,
        ly0 + max as f32 * pas - 2.0,
        e.scroll_jouer,
        total,
        max,
    ) {
        e.scroll_jouer = n;
    }
    for (i, v) in versions.iter().skip(e.scroll_jouer).take(max).enumerate() {
        let ry = ly0 + i as f32 * pas;
        let sel = e.version_choisie.as_deref() == Some(v.version.as_str());
        let hov = ui.over(lx, ry, lw, rh);
        ui.rect(
            lx,
            ry,
            lw,
            rh,
            if sel {
                hex(0x1b2946, 0.96)
            } else if hov {
                hex(0x141e35, 0.9)
            } else {
                hex(0x0c1322, 0.82)
            },
        );
        ui.frame(
            lx,
            ry,
            lw,
            rh,
            if sel {
                BRASS
            } else if hov {
                LINE
            } else {
                hex(0x22314f, 0.9)
            },
        );
        if sel {
            ui.rect(lx + 3.0, ry + rh / 2.0 - 2.0, 3.0, 4.0, BRASS);
        }
        ui.text_k(
            lx + 11.0,
            ry + 8.0,
            &format!("v{}", v.version),
            if sel { BRASS } else { CREAM },
            1.25,
            true,
        );
        let inst = manifeste::version_installee(&v.version);
        ui.right(
            lx + lw - 8.0,
            ry + 10.0,
            if inst { "Installée" } else { "À installer" },
            if inst { TEAL } else { hex(0x8a93aa, 1.0) },
        );
        ui.text(lx + 11.0, ry + 25.0, &Ui::court(&v.title, 31), DIM);
        if hov && ui.click {
            e.version_choisie = Some(v.version.clone());
        }
    }
    // détail de la version choisie
    let (dx, dw) = (lx + lw + 12.0, pw - 14.0 - (14.0 + lw + 12.0) - 14.0);
    let choisie = versions
        .iter()
        .find(|v| e.version_choisie.as_deref() == Some(v.version.as_str()))
        .or_else(|| versions.first());
    let Some(v) = choisie else {
        return;
    };
    ui.text_k(dx, y + 50.0, &Ui::court(&v.title, 40), CREAM, 1.15, true);
    let mut sous = v.date.clone();
    if !v.channel.is_empty() {
        if !sous.is_empty() {
            sous.push_str(" · ");
        }
        sous.push_str(&v.channel);
    }
    if sous.is_empty() {
        sous = format!("Version {}", v.version);
    }
    ui.text(dx, y + 66.0, &sous, DIM);
    ui.rect(dx, y + 78.0, dw, 1.0, LINE);
    let notes = if v.notes.trim().is_empty() {
        "Aucune note de version."
    } else {
        v.notes.as_str()
    };
    let lignes = ui.wrap(notes, dw);
    let maxl = ((y + ph - 46.0 - (y + 88.0)) / 10.0) as usize;
    let mut ly = y + 88.0;
    for (i, l) in lignes.iter().take(maxl).enumerate() {
        if i + 1 == maxl && lignes.len() > maxl {
            ui.text(dx, ly, &format!("{}…", Ui::court(l, 50)), DIM);
        } else {
            ui.text(dx, ly, l, DIM);
        }
        ly += 10.0;
    }
    // Action : installer la version choisie, ou jouer avec le profil actif.
    let inst = manifeste::version_installee(&v.version);
    let libre = e.tache.is_none();
    let by = y + ph - 36.0;
    if inst {
        if ui.button(dx, by, 116.0, 22.0, "Jouer", libre) {
            e.lancer_jeu(&v.version);
        }
        ui.text(
            dx + 126.0,
            by + 8.0,
            "Sauvegarde auto avant changement.",
            DIM,
        );
    } else if let Some(p) = &v.windows_x64 {
        if ui.button(dx, by, 116.0, 22.0, "Installer", libre) {
            e.lancer_installation(v.clone());
        }
        ui.text(
            dx + 126.0,
            by + 8.0,
            &format!("{} Ko · SHA-256 vérifié", p.size.div_ceil(1024)),
            DIM,
        );
    } else {
        let _ = ui.button(dx, by, 116.0, 22.0, "Indisponible", false);
        ui.text(dx + 126.0, by + 8.0, "Aucun paquet Windows.", DIM);
    }
}

// ---------------------------------------------------------------------------
// Onglet Actualités : entrées datées, copie locale lisible hors ligne
// ---------------------------------------------------------------------------

fn ecran_actualites(ui: &mut Ui, e: &mut Etat, inp: &Entrees) {
    let (w, h) = (ui.w, ui.h);
    let (x, y, pw, ph) = (16.0, 58.0, w - 32.0, h - 74.0);
    ui.panel(x, y, pw, ph);
    ui.text(x + 16.0, y + 14.0, "ACTUALITÉS", BRASS);
    if ui.button(x + pw - 104.0, y + 8.0, 88.0, 18.0, "Actualiser", true) || inp.hit(KeyCode::F5) {
        e.lancer_actualisation();
    }
    if !e.manifeste.updated.is_empty() {
        ui.right(
            x + pw - 116.0,
            y + 14.0,
            &format!("Liste du {}", e.manifeste.updated),
            DIM,
        );
    }
    ui.rect(x + 12.0, y + 30.0, pw - 24.0, 1.0, LINE);
    if !e.statut.is_empty() {
        ui.text(
            x + 16.0,
            y + 36.0,
            &Ui::court(&e.statut, 90),
            if e.statut_ok { DIM } else { hex(0xe08a6a, 1.0) },
        );
    }
    if e.actualites.is_empty() {
        ui.center(x + pw / 2.0, y + 104.0, "Aucune actualité chargée.", CREAM);
        for (i, l) in ui
            .wrap(
                "Le launcher lit actualites.json sur le dépôt du jeu, puis garde une copie locale pour lire hors ligne. Cliquez sur Actualiser ou appuyez sur F5.",
                pw - 100.0,
            )
            .iter()
            .enumerate()
        {
            ui.center(x + pw / 2.0, y + 124.0 + i as f32 * 11.0, l, DIM);
        }
        return;
    }
    if e.actu_sel >= e.actualites.len() {
        e.actu_sel = 0;
    }
    let (lx, lw, ly0, rh, pas) = (x + 14.0, 204.0, y + 50.0, 32.0, 36.0);
    let max = 6usize;
    let total = e.actualites.len();
    defiler(
        inp,
        lx,
        ly0,
        lw,
        max as f32 * pas,
        &mut e.scroll_actu,
        total,
        max,
    );
    if let Some(n) = pager(
        ui,
        lx,
        ly0 + max as f32 * pas - 4.0,
        e.scroll_actu,
        total,
        max,
    ) {
        e.scroll_actu = n;
        e.actu_sel = n;
    }
    if e.actu_sel < e.scroll_actu || e.actu_sel >= e.scroll_actu + max {
        e.actu_sel = e.scroll_actu;
    }
    let debut = e.scroll_actu;
    for (i, a) in e.actualites.iter().skip(debut).take(max).enumerate() {
        let idx = debut + i;
        let ry = ly0 + i as f32 * pas;
        let sel = e.actu_sel == idx;
        let hov = ui.over(lx, ry, lw, rh);
        ui.rect(
            lx,
            ry,
            lw,
            rh,
            if sel {
                hex(0x1b2946, 0.96)
            } else if hov {
                hex(0x141e35, 0.9)
            } else {
                hex(0x0c1322, 0.82)
            },
        );
        ui.frame(
            lx,
            ry,
            lw,
            rh,
            if sel {
                BRASS
            } else if hov {
                LINE
            } else {
                hex(0x22314f, 0.9)
            },
        );
        if sel {
            ui.rect(lx + 3.0, ry + rh / 2.0 - 2.0, 3.0, 4.0, BRASS);
        }
        ui.text(lx + 11.0, ry + 6.0, &a.date, BRASS);
        if let Some(v) = &a.version {
            ui.right(lx + lw - 8.0, ry + 6.0, &format!("v{v}"), TEAL);
        }
        ui.text(lx + 11.0, ry + 19.0, &Ui::court(&a.titre, 29), CREAM);
        if hov && ui.click {
            e.actu_sel = idx;
        }
    }
    let (dx, dw) = (lx + lw + 12.0, pw - 14.0 - (14.0 + lw + 12.0) - 14.0);
    let Some(a) = e.actualites.get(e.actu_sel) else {
        return;
    };
    ui.text_k(dx, y + 50.0, &Ui::court(&a.titre, 44), CREAM, 1.15, true);
    let mut sous = a.date.clone();
    if let Some(v) = &a.version {
        if !sous.is_empty() {
            sous.push_str(" · ");
        }
        sous.push_str(&format!("Version {v}"));
    }
    ui.text(dx, y + 66.0, &sous, DIM);
    ui.rect(dx, y + 78.0, dw, 1.0, LINE);
    let lignes = ui.wrap(&a.texte, dw);
    let maxl = ((y + ph - 16.0 - (y + 88.0)) / 11.0) as usize;
    let mut ly = y + 88.0;
    for (i, l) in lignes.iter().take(maxl).enumerate() {
        if i + 1 == maxl && lignes.len() > maxl {
            ui.text(dx, ly, &format!("{}…", Ui::court(l, 56)), DIM);
        } else {
            ui.text(dx, ly, l, DIM);
        }
        ly += 11.0;
    }
}

// ---------------------------------------------------------------------------
// Dessin de l'écran courant
// ---------------------------------------------------------------------------

fn dessiner(ui: &mut Ui, e: &mut Etat, inp: &Entrees, t: f32) {
    e.verif_horaire();
    e.poll_actualisation();
    e.poll_tache();
    fond(ui, t);
    // création forcée quand aucun profil n'existe
    if e.creer_ouvert || e.profils.liste.is_empty() {
        barre_laterale(ui, e, t);
        ecran_creation(ui, e, inp, t);
        return;
    }
    barre_laterale(ui, e, t);
    match e.onglet {
        Onglet::Jouer => ecran_jouer(ui, e, inp),
        Onglet::Actualites => ecran_actualites(ui, e, inp),
        Onglet::Profils => ecran_profils(ui, e, inp, t),
    }
    fenetre_pin(ui, e, inp, t);
}

// ---------------------------------------------------------------------------
// Fenêtre et boucle d'événements
// ---------------------------------------------------------------------------

struct Fenetre {
    win: Arc<Window>,
    gfx: Gfx,
    atlas: Atlas,
    etat: Etat,
    size: (u32, u32),
    debut: Instant,
    active: bool,
}
struct Appli {
    inst: wgpu::Instance,
    fenetre: Option<Fenetre>,
    inp: Entrees,
    erreur: Option<String>,
}
/// Icône FANAL (barre de titre et barre des tâches), réduite depuis le PNG 1024×1024 du dépôt.
fn icone() -> Option<Icon> {
    const PNG: &[u8] = include_bytes!("../../outils/paquets/icone.png");
    let mut dec = png::Decoder::new(PNG);
    dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut lecteur = dec.read_info().ok()?;
    let mut buf = vec![0u8; lecteur.output_buffer_size()];
    let info = lecteur.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    let (l, h) = (info.width as usize, info.height as usize);
    if l == 0 || h == 0 {
        return None;
    }
    // réduction au plus proche voisin : le dessin est une grille de pixels nets
    let n = 64usize;
    let mut px = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let s = ((y * h / n) * l + x * l / n) * 4;
            let o = (y * n + x) * 4;
            px[o..o + 4].copy_from_slice(&buf[s..s + 4]);
        }
    }
    Icon::from_rgba(px, n as u32, n as u32).ok()
}
impl ApplicationHandler for Appli {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.fenetre.is_some() {
            return;
        }
        let ic = icone();
        let attr = Window::default_attributes()
            .with_title("FANAL — Launcher")
            .with_inner_size(winit::dpi::LogicalSize::new(800.0, 450.0))
            .with_min_inner_size(winit::dpi::LogicalSize::new(640.0, 360.0))
            .with_window_icon(ic.clone());
        // sous Windows, la barre des tâches lit l'icône « taskbar » (ICON_BIG), réglée à part.
        #[cfg(windows)]
        let attr = attr.with_taskbar_icon(ic);
        let win = match el.create_window(attr) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.erreur = Some(e.to_string());
                el.exit();
                return;
            }
        };
        let atlas = Atlas::new();
        let gfx = match Gfx::avec_fenetre(&self.inst, win.clone(), &atlas) {
            Ok(g) => g,
            Err(e) => {
                self.erreur = Some(e);
                el.exit();
                return;
            }
        };
        let size = win.inner_size();
        let mut etat = Etat::charger();
        etat.lancer_actualisation();
        self.fenetre = Some(Fenetre {
            win,
            gfx,
            atlas,
            etat,
            size: (size.width, size.height),
            debut: Instant::now(),
            active: true,
        });
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(f) = &mut self.fenetre else {
            return;
        };
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                f.size = (s.width, s.height);
                f.gfx.redimensionner(s.width, s.height);
            }
            WindowEvent::Focused(a) => f.active = a,
            WindowEvent::CursorMoved { position, .. } => {
                self.inp.mouse = (position.x as f32, position.y as f32);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if button == MouseButton::Left && state == ElementState::Pressed {
                    self.inp.click = true;
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.inp.molette += match delta {
                    winit::event::MouseScrollDelta::LineDelta(_, y) => y,
                    winit::event::MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(k) = event.physical_key {
                    if event.state == ElementState::Pressed
                        && (!event.repeat || k == KeyCode::Backspace)
                    {
                        self.inp.pressed.push(k);
                    }
                }
                if event.state == ElementState::Pressed {
                    if let Some(t) = event.text {
                        self.inp.text.push_str(&t);
                    }
                }
            }
            WindowEvent::RedrawRequested => {
                if f.size.0 == 0 || f.size.1 == 0 {
                    return;
                }
                let (w, h) = f.size;
                let mut ui = Ui::new(&f.atlas, w, h, self.inp.mouse);
                ui.click = self.inp.click;
                let t = f.debut.elapsed().as_secs_f32();
                dessiner(&mut ui, &mut f.etat, &self.inp, t);
                if f.etat.quitter {
                    el.exit();
                    return;
                }
                if f.active {
                    let _ = f.gfx.rendre(&ui.v);
                }
                self.inp.click = false;
                self.inp.molette = 0.0;
                self.inp.text.clear();
                self.inp.pressed.clear();
            }
            _ => {}
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        // le faisceau et les étoiles animent le fond
        if let Some(f) = &self.fenetre {
            f.win.request_redraw();
        }
    }
}

/// Mode capture hors écran : `--capture fichier.png [--ecran creation|profils|pin|jouer|actualites] [--size 1280x720]`
fn capture(args: &[String]) -> i32 {
    let mut chemin: Option<PathBuf> = None;
    let mut ecran = "profils".to_string();
    let mut taille = (1280u32, 720u32);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--capture" if i + 1 < args.len() => {
                chemin = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--ecran" if i + 1 < args.len() => {
                ecran = args[i + 1].clone();
                i += 2;
            }
            "--size" if i + 1 < args.len() => {
                if let Some((a, b)) = args[i + 1].split_once('x') {
                    if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                        taille = (a, b);
                    }
                }
                i += 2;
            }
            _ => i += 1,
        }
    }
    let Some(chemin) = chemin else {
        eprintln!("usage : fanal-launcher --capture fichier.png [--ecran nom] [--size LxH]");
        return 2;
    };
    let mut etat = Etat::charger();
    // pour les captures : ne jamais écrire dans le dossier réel du joueur
    etat.profils = Profils::default();
    if ecran != "creation" {
        let _ = etat.profils.creer("Rudy", 0, "");
        let _ = etat.profils.creer("Maëlle", 1, "2468");
        etat.profils.actif = Some("rudy".into());
    }
    etat.onglet = match ecran.as_str() {
        "actualites" => Onglet::Actualites,
        "profils" | "pin" => Onglet::Profils,
        _ => Onglet::Jouer,
    };
    if ecran == "pin" {
        etat.profil_en_attente = Some("ma-lle".into());
    }
    if ecran == "creation" {
        etat.creer_ouvert = true;
    }
    etat.choisir_version_defaut();
    if ecran == "actualites" {
        etat.statut = if etat.actualites.is_empty() {
            String::new()
        } else {
            format!(
                "{} actualité(s) · liste du {}",
                etat.actualites.len(),
                etat.manifeste.updated
            )
        };
    } else if ecran == "jouer" {
        etat.statut = if etat.manifeste.versions.is_empty() {
            "Aucune version publiée dans versions.json pour l'instant.".into()
        } else {
            format!(
                "À jour · {} version(s) publiée(s)",
                etat.manifeste.versions.len()
            )
        };
    }
    let atlas = Atlas::new();
    let inst = Gfx::instance();
    let mut g = match Gfx::sans_fenetre(&inst, taille.0, taille.1, &atlas) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("capture impossible : {e}");
            return 1;
        }
    };
    let mut ui = Ui::new(&atlas, taille.0, taille.1, (-100.0, -100.0));
    let inp = Entrees::default();
    dessiner(&mut ui, &mut etat, &inp, 1.4);
    match g.capturer(&ui.v, &chemin) {
        Ok(()) => {
            println!("capture : {}", chemin.display());
            0
        }
        Err(e) => {
            eprintln!("capture impossible : {e}");
            1
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--capture") {
        std::process::exit(capture(&args));
    }
    if args.iter().any(|a| a == "--version") {
        println!("Fanal Launcher {}", env!("CARGO_PKG_VERSION"));
        std::process::exit(0);
    }
    let el = EventLoop::new().expect("boucle d'événements");
    el.set_control_flow(ControlFlow::Poll);
    let mut appli = Appli {
        inst: Gfx::instance(),
        fenetre: None,
        inp: Entrees::default(),
        erreur: None,
    };
    let _ = el.run_app(&mut appli);
    if let Some(e) = appli.erreur {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod verrou_essai {
    pub static VERROU: std::sync::Mutex<()> = std::sync::Mutex::new(());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icone_fanal_valide() {
        assert!(
            icone().is_some(),
            "le PNG d'icône du dépôt donne une icône winit valide"
        );
    }

    #[test]
    fn profil_actif_avec_pin_redemande_le_code_au_demarrage() {
        let _g = crate::verrou_essai::VERROU.lock().unwrap();
        let d =
            std::env::temp_dir().join(format!("fanal-launcher-demarrage-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let mut p = profils::Profils::default();
        p.creer("Rudy", 0, "").unwrap();
        let avec_pin = p.creer("Maëlle", 1, "2468").unwrap();
        profils::enregistrer(&p).unwrap();
        let e = Etat::charger();
        assert_eq!(e.profil_en_attente.as_deref(), Some(avec_pin.id.as_str()));
        assert!(
            e.profils.actif().is_none(),
            "profil verrouillé au démarrage"
        );
        assert!(matches!(e.onglet, Onglet::Profils));
        // le fichier garde le profil actif : le code est redemandé au prochain lancement
        let (relu, _) = profils::charger();
        assert_eq!(relu.actif.as_deref(), Some(avec_pin.id.as_str()));
        // un bon code déverrouille et ouvre l'onglet Jouer
        let mut e2 = Etat::charger();
        e2.code = "2468".into();
        e2.valider_code();
        assert!(e2.profil_en_attente.is_none());
        assert_eq!(e2.profils.actif().map(|p| p.id.as_str()), Some("ma-lle"));
        assert!(matches!(e2.onglet, Onglet::Jouer));
        // un profil actif sans code s'ouvre directement
        let mut p2 = profils::Profils::default();
        p2.creer("Zoé", 0, "").unwrap();
        profils::enregistrer(&p2).unwrap();
        let e3 = Etat::charger();
        assert!(e3.profil_en_attente.is_none());
        assert!(e3.profils.actif().is_some());
        assert!(matches!(e3.onglet, Onglet::Jouer));
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn listes_defilantes() {
        let atlas = Atlas::new();
        let mut ui = Ui::new(&atlas, 640, 360, (10.0, 10.0));
        ui.click = true;
        // molette vers le bas : avance, sans dépasser la fin
        let bas = Entrees {
            mouse: (10.0, 10.0),
            molette: -2.0,
            ..Default::default()
        };
        let mut scroll = 0usize;
        defiler(&bas, 0.0, 0.0, 100.0, 100.0, &mut scroll, 12, 6);
        assert_eq!(scroll, 2);
        let encore = Entrees {
            mouse: (10.0, 10.0),
            molette: -50.0,
            ..Default::default()
        };
        defiler(&encore, 0.0, 0.0, 100.0, 100.0, &mut scroll, 12, 6);
        assert_eq!(scroll, 6);
        // molette vers le haut : recule
        let haut = Entrees {
            mouse: (10.0, 10.0),
            molette: 1.0,
            ..Default::default()
        };
        defiler(&haut, 0.0, 0.0, 100.0, 100.0, &mut scroll, 12, 6);
        assert_eq!(scroll, 5);
        // hors de la liste : rien ne bouge
        let hors = Entrees {
            mouse: (500.0, 300.0),
            molette: -3.0,
            ..Default::default()
        };
        defiler(&hors, 0.0, 0.0, 100.0, 100.0, &mut scroll, 12, 6);
        assert_eq!(scroll, 5);
        // liste plus courte que la zone : pas de défilement
        scroll = 0;
        defiler(&bas, 0.0, 0.0, 100.0, 100.0, &mut scroll, 4, 6);
        assert_eq!(scroll, 0);
        // boutons Haut / Bas
        assert_eq!(pager(&mut ui, 0.0, 0.0, 3, 12, 6), Some(2));
        assert_eq!(
            pager(&mut ui, 0.0, 0.0, 0, 12, 6),
            None,
            "Haut désactivé en tête"
        );
        let mut ui_bas = Ui::new(&atlas, 640, 360, (50.0, 4.0));
        ui_bas.click = true;
        assert_eq!(pager(&mut ui_bas, 0.0, 0.0, 0, 12, 6), Some(1));
        assert_eq!(
            pager(&mut ui_bas, 0.0, 0.0, 6, 12, 6),
            None,
            "Bas désactivé en fin"
        );
        // liste courte : aucun bouton
        assert_eq!(pager(&mut ui_bas, 0.0, 0.0, 0, 4, 6), None);
    }

    #[test]
    fn verif_horaire_detecte_les_mises_a_jour() {
        let _g = crate::verrou_essai::VERROU.lock().unwrap();
        let d = std::env::temp_dir().join(format!("fanal-launcher-horaire-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let manifeste = serde_json::json!({
            "schema": 1,
            "updated": "2026-12-27",
            "versions": [{
                "version": "9.8.0",
                "tag": "v9.8.0",
                "date": "2026-12-27",
                "title": "Essai",
                "channel": "stable",
                "notes": "note",
                "windows_x64": {
                    "file": "Fanal-9.8.0-windows-x64.zip",
                    "url": "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v9.8.0/Fanal-9.8.0-windows-x64.zip",
                    "size": 10,
                    "sha256": "a".repeat(64)
                }
            }],
            "launcher": {
                "version": "9.9.9",
                "file": "Fanal-Launcher-Windows.exe",
                "url": "https://github.com/RudyOfficiel/Fanal-Voxel/releases/download/v9.8.0/Fanal-Launcher-Windows.exe",
                "size": 10,
                "sha256": "b".repeat(64)
            }
        });
        let src_m = d.join("manifeste-source.json");
        std::fs::write(&src_m, serde_json::to_vec(&manifeste).unwrap()).unwrap();
        let src_a = d.join("actualites-source.json");
        std::fs::write(&src_a, br#"{"schema":1,"entrees":[]}"#).unwrap();
        std::env::set_var("FANAL_LAUNCHER_MANIFESTE", &src_m);
        std::env::set_var("FANAL_LAUNCHER_ACTUALITES", &src_a);
        let mut e = Etat::charger();
        assert!(e.actualisation.is_none());
        assert_eq!(e.bilan().jeu_publie, None);
        // avant une heure : rien ne se lance
        let t = e.derniere_verif.unwrap();
        e.verif_horaire_a(t + Duration::from_secs(3599));
        assert!(e.actualisation.is_none());
        // une heure après le dernier contrôle : actualisation silencieuse
        e.verif_horaire_a(t + Duration::from_secs(3600));
        assert!(e.actualisation.is_some());
        assert!(
            e.statut.is_empty(),
            "la vérification horaire ne remplace pas le statut par « en cours »"
        );
        for _ in 0..500 {
            e.poll_actualisation();
            if e.actualisation.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(e.actualisation.is_none(), "l'actualisation se termine");
        let b = e.bilan();
        assert_eq!(b.jeu_publie.as_deref(), Some("9.8.0"));
        assert!(!b.jeu_a_jour, "aucune version du jeu installée");
        assert_eq!(b.launcher_publie.as_deref(), Some("9.9.9"));
        assert!(
            !b.launcher_a_jour,
            "le launcher courant est plus ancien que 9.9.9"
        );
        assert!(e.texte_launcher(&b).contains("MAJ 9.9.9"));
        assert!(
            e.statut.contains("9.8.0") && e.statut.contains("9.9.9"),
            "le statut annonce les deux mises à jour : {}",
            e.statut
        );
        // la vérification suivante attend une nouvelle heure
        let t2 = e.derniere_verif.unwrap();
        e.verif_horaire_a(t2 + Duration::from_secs(10));
        assert!(e.actualisation.is_none());
        // jeu installé dans la dernière version et launcher courant : tout est à jour
        let inst = manifeste::dossier_version("9.8.0");
        std::fs::create_dir_all(&inst).unwrap();
        std::fs::write(inst.join("Fanal.exe"), b"MZ").unwrap();
        if let Some(l) = &mut e.manifeste.launcher {
            l.version = env!("CARGO_PKG_VERSION").into();
        }
        let b2 = e.bilan();
        assert!(b2.jeu_a_jour && b2.launcher_a_jour);
        assert!(e.texte_jeu(&b2).starts_with("Jeu à jour"));
        assert!(e.resume_maj(&b2).starts_with("À jour"));
        std::env::remove_var("FANAL_LAUNCHER_MANIFESTE");
        std::env::remove_var("FANAL_LAUNCHER_ACTUALITES");
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
        let _ = std::fs::remove_dir_all(&d);
    }
}
