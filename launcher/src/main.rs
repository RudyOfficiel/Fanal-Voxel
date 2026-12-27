//! FANAL Launcher : profils locaux, actualités et choix des versions du jeu.
//! Programme séparé du jeu, dans le même thème (encre bleu nuit, laiton, police pixel).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod archive;
mod gfx;
mod installation;
mod maj;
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
use ui::{hex, Atlas, Ui, BRASS, CREAM, DIM, ERREUR, TEAL, TRAIT};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(windows)]
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{Icon, Window, WindowId};

/// Icône de la barre des tâches sous Windows (voir `outils/paquets/icone_fenetre.rs`).
#[cfg_attr(not(windows), allow(dead_code))]
mod icone_fenetre {
    include!("../../outils/paquets/icone_fenetre.rs");
}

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
    /// mise à jour du launcher : état affiché et téléchargement en cours
    maj_etat: maj::EtatMaj,
    maj_rx: Option<(String, mpsc::Receiver<Result<PathBuf, String>>)>,
    /// faux pendant les captures hors écran : aucune requête ni écriture disque
    auto_maj: bool,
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
            maj_etat: maj::EtatMaj::Aucune,
            maj_rx: None,
            auto_maj: true,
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
    /// Lance le téléchargement de la mise à jour du launcher si le manifeste en annonce une.
    /// Ne relance rien pour une version déjà en cours, prête ou en erreur.
    fn verifier_maj_launcher(&mut self) {
        if self.maj_rx.is_some() {
            return;
        }
        let Some(p) = self.manifeste.launcher.clone() else {
            return;
        };
        if manifeste::version_a_jour(env!("CARGO_PKG_VERSION"), &p.version) {
            return;
        }
        if self.maj_etat.version() == Some(p.version.as_str()) {
            return;
        }
        let version = p.version.clone();
        self.maj_etat = maj::EtatMaj::Telechargement {
            version: version.clone(),
        };
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let res = maj::preparer(&p, &|_| {});
            let _ = tx.send(res);
        });
        self.maj_rx = Some((version, rx));
    }
    /// Regarde si le téléchargement de la mise à jour du launcher a fini (sans attendre).
    fn poll_maj(&mut self) {
        let recu = match &self.maj_rx {
            Some((_, rx)) => match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Mise à jour du launcher interrompue.".into()))
                }
            },
            None => return,
        };
        let Some((version, _)) = self.maj_rx.take() else {
            return;
        };
        self.maj_etat = match recu {
            Some(Ok(fichier)) => maj::EtatMaj::Prete { version, fichier },
            Some(Err(message)) => maj::EtatMaj::Erreur { version, message },
            None => maj::EtatMaj::Erreur {
                version,
                message: "Mise à jour du launcher interrompue.".into(),
            },
        };
    }
    /// Relance le téléchargement de la mise à jour après un échec.
    fn reessayer_maj(&mut self) {
        self.maj_etat = maj::EtatMaj::Aucune;
        self.verifier_maj_launcher();
    }
    /// Vérifie encore le fichier téléchargé, puis passe la main au processus aide qui
    /// remplacera ce launcher et le relancera.
    fn installer_maj(&mut self) {
        let (version, fichier) = match &self.maj_etat {
            maj::EtatMaj::Prete { version, fichier } => (version.clone(), fichier.clone()),
            _ => return,
        };
        let Some(p) = self
            .manifeste
            .launcher
            .as_ref()
            .filter(|l| l.version == version)
            .cloned()
        else {
            self.maj_etat = maj::EtatMaj::Erreur {
                version,
                message: "Mise à jour absente de versions.json.".into(),
            };
            return;
        };
        if let Err(e) = maj::verifier_fichier(&fichier, &p) {
            let _ = std::fs::remove_file(&fichier);
            self.maj_etat = maj::EtatMaj::Erreur {
                version,
                message: e,
            };
            return;
        }
        match maj::lancer_installation(&fichier) {
            Ok(()) => {
                self.statut = format!("Redémarrage pour installer le launcher v{version}…");
                self.statut_ok = true;
                self.quitter = true;
            }
            Err(e) => {
                self.maj_etat = maj::EtatMaj::Erreur {
                    version,
                    message: e,
                };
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

/// Décor de nuit calme : ciel profond, horizon discret et faisceau de phare qui
/// balaie lentement le bord droit. Le contenu reste lisible par-dessus.
fn fond(ui: &mut Ui, t: f32) {
    let (w, h) = (ui.w, ui.h);
    ui.grad(0.0, 0.0, w, h, hex(0x070c17, 1.0), hex(0x0c1526, 1.0));
    // quelques étoiles fixes, très discrètes
    for i in 0..22u32 {
        let x = (hasard(i + 11) * w).floor();
        let y = (hasard(i + 71) * h * 0.62).floor();
        let a = 0.10 + 0.22 * hasard(i + 131);
        let scint = if i % 5 == 0 {
            0.7 + 0.3 * (t * 0.6 + i as f32).sin()
        } else {
            1.0
        };
        ui.rect(x, y, 1.0, 1.0, hex(0xcfd8ee, a * scint));
    }
    // source du phare hors écran à droite, et faisceau qui balaie lentement
    let (px, py) = (w + 26.0, (h * 0.30).round());
    let angle = 2.48 + 0.20 * (t * 0.22).sin();
    let (dx, dy) = (angle.cos(), angle.sin());
    let (nx, ny) = (-dy, dx);
    let lon = 720.0f32;
    let (ex, ey) = (px + dx * lon, py + dy * lon);
    let puls = 0.028 + 0.009 * (t * 0.6).sin();
    ui.poly4(
        [
            (px, py),
            (ex + nx * 118.0, ey + ny * 118.0),
            (ex - nx * 44.0, ey - ny * 44.0),
            (px, py),
        ],
        [
            hex(0xffdf9a, puls * 1.7),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, 0.0),
            hex(0xffdf9a, puls * 0.7),
        ],
    );
    ui.poly4(
        [
            (px, py),
            (ex - nx * 26.0, ey - ny * 26.0),
            (ex + nx * 56.0, ey + ny * 56.0),
            (px, py),
        ],
        [
            hex(0xffe8b0, puls * 0.9),
            hex(0xffe8b0, 0.0),
            hex(0xffe8b0, 0.0),
            hex(0xffe8b0, puls * 0.45),
        ],
    );
    // halo doux autour de la source
    ui.rect(
        w - 34.0,
        py - 26.0,
        60.0,
        52.0,
        hex(0xffd76a, 0.035 + 0.012 * (t * 0.8).sin()),
    );
    // horizon et reflets sur l'eau
    let hz = (h * 0.80).round();
    ui.grad(0.0, hz, w, h - hz, hex(0x0b1526, 0.82), hex(0x070d19, 0.95));
    ui.rect(0.0, hz, w, 1.0, hex(0x32425f, 0.50));
    for i in 0..7u32 {
        let y = hz + 5.0 + i as f32 * 7.0;
        let large = 34.0 - i as f32 * 3.0 + ((t * 0.9 + i as f32 * 1.3).sin() * 5.0);
        ui.rect(
            (w - 110.0 - large / 2.0 + (hasard(i + 300) - 0.5) * 16.0).round(),
            y.round(),
            large.max(6.0),
            1.0,
            hex(0xffd76a, 0.10 - i as f32 * 0.011),
        );
    }
}

/// Petite lanterne pixelisée de la marque (12 × 16).
fn lanterne(ui: &mut Ui, x: f32, y: f32, t: f32) {
    let lueur = 0.09 + 0.035 * (t * 1.4).sin();
    ui.rect(x - 3.0, y - 1.0, 18.0, 20.0, hex(0xffd76a, lueur));
    ui.rect(x + 5.0, y, 2.0, 2.0, BRASS);
    ui.rect(x + 2.0, y + 2.0, 8.0, 1.0, BRASS);
    ui.rect(x + 1.0, y + 3.0, 10.0, 2.0, BRASS);
    ui.rect(x + 2.0, y + 5.0, 1.0, 8.0, BRASS);
    ui.rect(x + 9.0, y + 5.0, 1.0, 8.0, BRASS);
    ui.rect(x + 3.0, y + 5.0, 6.0, 8.0, hex(0xffe6a8, 0.95));
    ui.rect(x + 5.0, y + 6.0, 2.0, 6.0, CREAM);
    ui.rect(x + 1.0, y + 13.0, 10.0, 2.0, BRASS);
    ui.rect(x + 3.0, y + 15.0, 6.0, 1.0, BRASS);
}

fn avatar(ui: &mut Ui, x: f32, y: f32, taille: f32, p: &Profil, actif: bool) {
    let c = TEINTES[p.teinte as usize % TEINTES.len()].0;
    ui.rect(
        x,
        y,
        taille,
        taille,
        [c[0] * 0.42, c[1] * 0.42, c[2] * 0.42, 1.0],
    );
    ui.frame(x, y, taille, taille, if actif { BRASS } else { TRAIT });
    let initiale: String = p
        .nom
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();
    let k = if taille >= 30.0 { 1.7 } else { 1.25 };
    ui.center_k(
        x + taille / 2.0,
        y + (taille - 7.0 * k) / 2.0,
        &initiale,
        CREAM,
        k,
    );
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
    if ui.button(x, y, 38.0, 15.0, "Haut", scroll > 0) {
        n = Some(scroll - 1);
    }
    if ui.button(x + 42.0, y, 38.0, 15.0, "Bas", scroll < haut) {
        n = Some((scroll + 1).min(haut));
    }
    ui.text_k(
        x + 88.0,
        y + 4.0,
        &format!("{}-{} sur {}", scroll + 1, (scroll + max).min(total), total),
        DIM,
        1.05,
        false,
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
    ui.rect(x, y, w, h, hex(0x0a1120, 0.95));
    ui.frame(x, y, w, h, if focus { BRASS } else { TRAIT });
    let montre = if secret {
        "*".repeat(valeur.chars().count())
    } else {
        valeur.to_string()
    };
    let k = 1.25;
    let ty = y + (h - 7.0 * k) / 2.0;
    if montre.is_empty() && !focus {
        ui.text_k(x + 7.0, ty, indice, hex(0x7b85a0, 0.85), k, false);
    } else {
        let curseur = focus && (t * 2.0) as i32 % 2 == 0;
        let s = if curseur {
            format!("{montre}_")
        } else {
            montre
        };
        let texte = ui.ajuster(&s, w - 14.0, k);
        ui.text_k(x + 7.0, ty, &texte, CREAM, k, false);
    }
}

// ---------------------------------------------------------------------------
// Écran de création de profil
// ---------------------------------------------------------------------------

fn ecran_creation(ui: &mut Ui, e: &mut Etat, inp: &Entrees, t: f32) {
    let (w, h) = (ui.w, ui.h);
    ui.rect(0.0, 0.0, w, h, hex(0x04070e, 0.62));
    let (pw, ph) = (392.0f32.min(w - 24.0), 292.0f32.min(h - 20.0));
    let (x, y) = ((w - pw) / 2.0, (h - ph) / 2.0);
    ui.panel(x, y, pw, ph);
    ui.text_k(x + 20.0, y + 18.0, "Créer un profil", CREAM, 2.0, false);
    let expl = "Compte local sur ce PC. Aucune inscription en ligne.";
    let expl_lignes = ui.wrap_k(expl, pw - 40.0, 1.1);
    for (i, l) in expl_lignes.iter().enumerate() {
        ui.text_k(x + 20.0, y + 42.0 + i as f32 * 12.0, l, DIM, 1.1, false);
    }
    // nom
    let ny = y + 42.0 + expl_lignes.len() as f32 * 12.0 + 4.0;
    ui.text_k(x + 20.0, ny, "Nom du joueur", DIM, 1.05, false);
    let nf = (x + 20.0, ny + 11.0, pw - 40.0, 22.0);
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
    // couleur
    let cy = ny + 44.0;
    ui.text_k(x + 20.0, cy, "Couleur", DIM, 1.05, false);
    for (i, (c, _)) in TEINTES.iter().enumerate() {
        let sx = x + 20.0 + i as f32 * 30.0;
        let sy = cy + 11.0;
        let hov = ui.over(sx, sy, 24.0, 20.0);
        let choisie = e.form_teinte == i as u8;
        ui.rect(
            sx,
            sy,
            24.0,
            20.0,
            [c[0] * 0.52, c[1] * 0.52, c[2] * 0.52, 1.0],
        );
        let bord = if choisie {
            BRASS
        } else if hov {
            hex(0x7d8dae, 0.95)
        } else {
            TRAIT
        };
        ui.frame(sx, sy, 24.0, 20.0, bord);
        if choisie {
            ui.rect(sx + 9.0, sy + 7.0, 6.0, 6.0, CREAM);
        }
        if hov && ui.click {
            e.form_teinte = i as u8;
        }
    }
    let nom_couleur = TEINTES[e.form_teinte as usize % TEINTES.len()].1;
    ui.text_k(
        x + 20.0 + TEINTES.len() as f32 * 30.0 + 6.0,
        cy + 17.0,
        nom_couleur,
        DIM,
        1.05,
        false,
    );
    // PIN
    let py = cy + 42.0;
    let pin_w = 160.0;
    let pin_hov = ui.over(x + 20.0, py, pin_w, 22.0);
    let pin_click = ui.click && pin_hov;
    let (pfond, pbord, ptexte) = if e.form_pin_actif {
        (hex(0x1d2a45, 0.96), BRASS, CREAM)
    } else if pin_hov {
        (hex(0x1d2a45, 0.96), hex(0x7d8dae, 0.95), CREAM)
    } else {
        (hex(0x111a2c, 0.72), TRAIT, hex(0xdde1ec, 1.0))
    };
    ui.rect(x + 20.0, py, pin_w, 22.0, pfond);
    ui.frame(x + 20.0, py, pin_w, 22.0, pbord);
    ui.center_k(
        x + 20.0 + pin_w / 2.0,
        py + (22.0 - 7.0 * 1.15) / 2.0,
        "Code PIN (facultatif)",
        ptexte,
        1.15,
    );
    if pin_click {
        e.form_pin_actif = !e.form_pin_actif;
        if !e.form_pin_actif {
            e.form_pin.clear();
        } else {
            e.focus = Champ::Pin;
        }
    }
    if e.form_pin_actif {
        let pf = (x + 190.0, py, pw - 20.0 - 190.0, 22.0);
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
        ui.text_k(
            x + 190.0,
            py + 27.0,
            "PIN local, pas un mot de passe.",
            DIM,
            1.0,
            false,
        );
    } else {
        for (i, l) in ui
            .wrap_k("Protège ce profil sur ce PC.", pw - 20.0 - 190.0, 1.0)
            .iter()
            .enumerate()
        {
            ui.text_k(x + 190.0, py + 3.0 + i as f32 * 10.0, l, DIM, 1.0, false);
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
        let m = ui.ajuster(&e.message, pw - 40.0, 1.1);
        ui.text_k(
            x + 20.0,
            y + ph - 55.0,
            &m,
            if e.message_ok { TEAL } else { ERREUR },
            1.1,
            false,
        );
    }
    let by = y + ph - 36.0;
    let annuler = !e.profils.liste.is_empty();
    if ui.button(
        x + 20.0,
        by,
        136.0,
        24.0,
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
    let creer = ui.bouton_or(x + pw - 172.0, by, 152.0, 24.0, "Créer le profil", true)
        || inp.hit(KeyCode::Enter);
    if creer {
        e.creer_profil();
    }
}

// ---------------------------------------------------------------------------
// Rail de navigation, cadre principal et bandeau de mise à jour
// ---------------------------------------------------------------------------

const RAIL_W: f32 = 144.0;

/// Zone principale à droite du rail : en-tête en haut, contenu sous le bandeau éventuel.
#[derive(Clone, Copy)]
struct Cadre {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    contenu: f32,
}
impl Cadre {
    fn neuf(ui: &Ui) -> Cadre {
        let x = RAIL_W + 18.0;
        let y = 20.0;
        Cadre {
            x,
            y,
            w: ui.w - x - 18.0,
            h: ui.h - y - 18.0,
            contenu: y + 38.0,
        }
    }
    fn bas(&self) -> f32 {
        self.y + self.h
    }
}

fn filet(ui: &mut Ui, x: f32, y: f32, w: f32) {
    ui.rect(x, y, w, 1.0, TRAIT);
}

/// Titre de détail sur une ou deux lignes maximum ; renvoie l'ordonnée sous le titre.
fn titre_detail(ui: &mut Ui, x: f32, y: f32, t: &str, w: f32) -> f32 {
    let k = 1.6;
    let mut lignes = ui.wrap_k(t, w, k);
    if lignes.len() > 2 {
        lignes.truncate(2);
        lignes[1] = ui.ajuster(&format!("{}…", lignes[1]), w, k);
    }
    let mut yy = y;
    for l in &lignes {
        ui.text_k(x, yy, l, CREAM, k, false);
        yy += 17.0;
    }
    yy
}

fn barre_laterale(ui: &mut Ui, e: &mut Etat, t: f32) {
    let h = ui.h;
    ui.rect(0.0, 0.0, RAIL_W, h, hex(0x060a14, 0.94));
    ui.rect(RAIL_W - 1.0, 0.0, 1.0, h, hex(0x1e2a44, 0.95));
    // marque
    lanterne(ui, 16.0, 18.0, t);
    ui.text_k(38.0, 20.0, "FANAL", CREAM, 1.9, false);
    let ligne = format!("Launcher v{}", env!("CARGO_PKG_VERSION"));
    ui.text_k(16.0, 44.0, &ligne, DIM, 1.05, false);
    let bilan = e.bilan();
    if !bilan.launcher_a_jour {
        ui.rect(16.0 + ui.width_k(&ligne, 1.05) + 6.0, 46.0, 4.0, 4.0, BRASS);
    }
    // onglets
    let pret = e.profils.actif().is_some() && !e.creer_ouvert;
    let mut y = 88.0;
    for (onglet, label) in [
        (Onglet::Jouer, "Jouer"),
        (Onglet::Actualites, "Actualités"),
        (Onglet::Profils, "Profils"),
    ] {
        let actif = e.onglet == onglet && pret;
        let hov = pret && ui.over(0.0, y - 6.0, RAIL_W, 28.0);
        if actif {
            ui.rect(0.0, y - 3.0, 2.0, 16.0, BRASS);
            ui.rect(2.0, y - 6.0, RAIL_W - 3.0, 28.0, hex(0x121c2e, 0.88));
        } else if hov {
            ui.rect(2.0, y - 6.0, RAIL_W - 3.0, 28.0, hex(0x0c1424, 0.75));
        }
        ui.text_k(
            18.0,
            y,
            label,
            if actif || hov { CREAM } else { DIM },
            1.4,
            false,
        );
        if hov && ui.click && pret {
            e.onglet = onglet;
            e.message.clear();
        }
        y += 30.0;
    }
    // profil actif en bas du rail
    ui.rect(14.0, h - 54.0, RAIL_W - 28.0, 1.0, TRAIT);
    if let Some(p) = e.profils.actif().cloned() {
        avatar(ui, 14.0, h - 42.0, 24.0, &p, true);
        let nom = ui.ajuster(&p.nom, RAIL_W - 52.0, 1.2);
        ui.text_k(46.0, h - 41.0, &nom, CREAM, 1.2, false);
        let (statut, col) = if p.pin_hash.is_empty() {
            ("Profil actif", DIM)
        } else {
            ("Code PIN actif", BRASS)
        };
        ui.text_k(46.0, h - 28.0, statut, col, 1.0, false);
    } else {
        ui.text_k(16.0, h - 36.0, "Aucun profil actif", DIM, 1.05, false);
    }
}

/// Bandeau de mise à jour du launcher sous l'en-tête. Renvoie la hauteur consommée.
fn bandeau_maj(ui: &mut Ui, e: &mut Etat, x: f32, y: f32, w: f32) -> f32 {
    let etat = e.maj_etat.clone();
    if etat == maj::EtatMaj::Aucune {
        return 0.0;
    }
    ui.rect(x, y, w, 28.0, hex(0xe0b566, 0.07));
    ui.rect(x, y, 2.0, 28.0, BRASS);
    match etat {
        maj::EtatMaj::Aucune => {}
        maj::EtatMaj::Telechargement { version } => {
            let t = ui.ajuster(
                &format!("Mise à jour du launcher v{version} : téléchargement en arrière-plan…"),
                w - 20.0,
                1.1,
            );
            ui.text_k(x + 10.0, y + 10.0, &t, hex(0xe6dcc4, 1.0), 1.1, false);
        }
        maj::EtatMaj::Prete { version, .. } => {
            let bw = 190.0;
            let t = ui.ajuster(&format!("Launcher v{version} prêt."), w - bw - 22.0, 1.15);
            ui.text_k(x + 10.0, y + 10.0, &t, CREAM, 1.15, false);
            if ui.bouton_or(
                x + w - bw - 5.0,
                y + 3.0,
                bw,
                22.0,
                "Redémarrer et installer",
                true,
            ) {
                e.installer_maj();
            }
        }
        maj::EtatMaj::Erreur {
            version: _,
            message,
        } => {
            let bw = 78.0;
            let t = ui.ajuster(&message, w - bw - 24.0, 1.05);
            ui.text_k(x + 10.0, y + 11.0, &t, ERREUR, 1.05, false);
            if ui.button(x + w - bw - 5.0, y + 4.0, bw, 20.0, "Réessayer", true) {
                e.reessayer_maj();
            }
        }
    }
    34.0
}

// ---------------------------------------------------------------------------
// Onglet Profils (liste, verrouillage, code PIN)
// ---------------------------------------------------------------------------

fn ecran_profils(ui: &mut Ui, e: &mut Etat, inp: &Entrees, _t: f32, c: Cadre) {
    let (x, y, w, bas) = (c.x, c.y, c.w, c.bas());
    ui.text_k(x, y, "Profils", CREAM, 2.2, false);
    let total = e.profils.liste.len();
    let info = if total > 12 {
        format!("{total} profils")
    } else {
        format!("{total} profil(s) · 12 au plus")
    };
    let info = ui.ajuster(&info, w, 1.05);
    ui.text_k(
        x + w - ui.width_k(&info, 1.05),
        y + 4.0,
        &info,
        DIM,
        1.05,
        false,
    );
    filet(ui, x, y + 27.0, w);

    let cy = c.contenu;
    let zone_bas = bas - 16.0;
    let lw = (w * 0.34).clamp(170.0, 214.0);
    let dx = x + lw + 16.0;
    let dw = x + w - dx;
    let rh = 42.0;
    let pas = 46.0;
    let capacite = (((zone_bas - 24.0 - cy) / pas).floor() as usize).max(1);
    let (maxp, pager_y) = if total > capacite {
        (
            (((zone_bas - 24.0 - 20.0 - cy) / pas).floor() as usize).max(1),
            Some(zone_bas - 20.0),
        )
    } else {
        (capacite, None)
    };
    if let Some(py) = pager_y {
        if let Some(n) = pager(ui, x, py, e.scroll_profils, total, maxp) {
            e.scroll_profils = n;
        }
    }
    defiler(
        inp,
        x,
        cy,
        lw,
        (zone_bas - 24.0 - cy).max(1.0),
        &mut e.scroll_profils,
        total,
        maxp,
    );
    let mut choisir: Option<String> = None;
    let debut = e.scroll_profils.min(total.saturating_sub(maxp));
    for (i, p) in e.profils.liste.iter().skip(debut).take(maxp).enumerate() {
        let ry = cy + i as f32 * pas;
        let actif = e.profils.actif.as_deref() == Some(p.id.as_str());
        let hov = ui.over(x, ry, lw, rh);
        if actif {
            ui.rect(x, ry, lw, rh, hex(0x16233b, 0.95));
            ui.rect(x, ry, 2.0, rh, BRASS);
        } else if hov {
            ui.rect(x, ry, lw, rh, hex(0x101a2d, 0.8));
        }
        filet(ui, x, ry + rh, lw);
        avatar(ui, x + 9.0, ry + 8.0, 26.0, p, actif);
        let nom = ui.ajuster(&p.nom, lw - 48.0, 1.3);
        ui.text_k(x + 43.0, ry + 8.0, &nom, CREAM, 1.3, false);
        let info = match &p.derniere_version {
            Some(v) => format!("dernière version : {v}"),
            None => format!("créé le {}", p.cree),
        };
        let info = ui.ajuster(&info, lw - 48.0, 1.0);
        ui.text_k(x + 43.0, ry + 24.0, &info, DIM, 1.0, false);
        if !p.pin_hash.is_empty() {
            ui.text_k(
                x + lw - 8.0 - ui.width_k("PIN", 1.0),
                ry + 10.0,
                "PIN",
                BRASS,
                1.0,
                false,
            );
        }
        if hov && ui.click && !actif {
            choisir = Some(p.id.clone());
        }
    }
    if let Some(id) = choisir {
        e.choisir_profil(&id);
    }
    // détail du profil actif à droite
    let limite = zone_bas - 36.0;
    if let Some(p) = e.profils.actif().cloned() {
        avatar(ui, dx, cy, 40.0, &p, true);
        let nom = ui.ajuster(&p.nom, dw - 52.0, 1.8);
        ui.text_k(dx + 52.0, cy + 2.0, &nom, CREAM, 1.8, false);
        let sous = format!("Profil local · créé le {}", p.cree);
        let sous = ui.ajuster(&sous, dw - 52.0, 1.05);
        ui.text_k(dx + 52.0, cy + 23.0, &sous, DIM, 1.05, false);
        let mut ly = cy + 56.0;
        ui.rect(dx, ly - 10.0, 28.0, 2.0, BRASS);
        ui.text_k(dx, ly, "Mondes et réglages séparés", CREAM, 1.2, false);
        ly += 17.0;
        let chemin = format!("Dossier : profils/{}/mondes", p.id);
        for l in ui.wrap_k(&chemin, dw, 1.05) {
            if ly > limite {
                break;
            }
            ui.text_k(dx, ly, &l, DIM, 1.05, false);
            ly += 11.0;
        }
        ly += 4.0;
        let texte = "Chaque profil garde ses propres mondes, réglages, photos et sons. Le launcher transmet ce dossier au jeu au lancement (FANAL_MONDES).";
        for l in ui.wrap_k(texte, dw, 1.05) {
            if ly > limite {
                break;
            }
            ui.text_k(dx, ly, &l, DIM, 1.05, false);
            ly += 11.0;
        }
        ly += 5.0;
        let pin_txt = if p.pin_hash.is_empty() {
            "Aucun code PIN : ce profil s'ouvre directement."
        } else {
            "Code PIN actif. Il verrouille l'accès au profil sur ce PC ; ce n'est pas un mot de passe fort."
        };
        for l in ui.wrap_k(pin_txt, dw, 1.05) {
            if ly > limite {
                break;
            }
            ui.text_k(dx, ly, &l, DIM, 1.05, false);
            ly += 11.0;
        }
        if ly + 11.0 <= limite {
            let derniere = format!(
                "Dernière version jouée : {}",
                p.derniere_version.as_deref().unwrap_or("aucune")
            );
            let derniere = ui.ajuster(&derniere, dw, 1.05);
            ui.text_k(
                dx,
                ly + 3.0,
                &derniere,
                if p.derniere_version.is_some() {
                    hex(0xdde1ec, 1.0)
                } else {
                    DIM
                },
                1.05,
                false,
            );
        }
    } else {
        ui.text_k(
            dx,
            cy + 4.0,
            "Choisissez un profil pour jouer.",
            CREAM,
            1.3,
            false,
        );
        let texte = "Sélectionnez un profil dans la liste. S'il possède un code PIN, le launcher le demandera. Chaque profil a ses propres mondes.";
        let mut ly = cy + 24.0;
        for l in ui.wrap_k(texte, dw, 1.05) {
            ui.text_k(dx, ly, &l, DIM, 1.05, false);
            ly += 11.0;
        }
    }
    // actions en bas
    let by = zone_bas - 24.0;
    if ui.bouton_or(x, by, 128.0, 24.0, "Nouveau profil", true) {
        e.ouvrir_creation();
    }
    if e.profils.actif().is_some() && ui.button(x + 138.0, by, 100.0, 24.0, "Verrouiller", true) {
        e.verrouiller();
    }
    if !e.message.is_empty() {
        let m = ui.ajuster(&e.message, w, 1.05);
        ui.text_k(
            x,
            bas - 10.0,
            &m,
            if e.message_ok { TEAL } else { ERREUR },
            1.05,
            false,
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
    ui.rect(0.0, 0.0, w, h, hex(0x04070e, 0.68));
    let (pw, ph) = (318.0f32.min(w - 24.0), 160.0);
    let (x, y) = ((w - pw) / 2.0, (h - ph) / 2.0);
    ui.panel(x, y, pw, ph);
    ui.text_k(x + 18.0, y + 16.0, "Profil verrouillé", CREAM, 1.8, false);
    avatar(ui, x + 18.0, y + 38.0, 28.0, &p, true);
    let nom = ui.ajuster(&p.nom, pw - 72.0, 1.3);
    ui.text_k(x + 54.0, y + 40.0, &nom, CREAM, 1.3, false);
    ui.text_k(
        x + 54.0,
        y + 54.0,
        "Entrez le code PIN pour continuer.",
        DIM,
        1.0,
        false,
    );
    let f = (x + 18.0, y + 74.0, pw - 36.0, 22.0);
    if ui.click && ui.over(f.0, f.1, f.2, f.3) {
        e.focus = Champ::Code;
    }
    e.saisir_texte(&inp.text, Champ::Code, 8, true);
    if inp.hit(KeyCode::Backspace) {
        e.code.pop();
    }
    champ_saisie(ui, f.0, f.1, f.2, f.3, &e.code, "Code PIN", true, true, t);
    if !e.message.is_empty() {
        let m = ui.ajuster(&e.message, pw - 36.0, 1.05);
        ui.text_k(x + 18.0, y + 102.0, &m, ERREUR, 1.05, false);
    } else {
        ui.text_k(
            x + 18.0,
            y + 102.0,
            "PIN local : protège le profil sur ce PC.",
            DIM,
            1.05,
            false,
        );
    }
    if ui.button(x + 18.0, y + ph - 34.0, 110.0, 24.0, "Annuler", true) || inp.hit(KeyCode::Escape)
    {
        e.profil_en_attente = None;
        e.code.clear();
        e.message.clear();
        e.focus = Champ::Nom;
    }
    if ui.bouton_or(
        x + pw - 136.0,
        y + ph - 34.0,
        118.0,
        24.0,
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

fn ecran_jouer(ui: &mut Ui, e: &mut Etat, inp: &Entrees, c: Cadre) {
    let (x, y, w, bas) = (c.x, c.y, c.w, c.bas());
    let bilan = e.bilan();
    ui.text_k(x, y, "Jouer", CREAM, 2.2, false);
    let bw = 80.0;
    if ui.button(x + w - bw, y - 4.0, bw, 22.0, "Actualiser", true) || inp.hit(KeyCode::F5) {
        e.lancer_actualisation();
    }
    let statut_jeu = e.texte_jeu(&bilan);
    let col_jeu = if bilan.jeu_publie.is_some() && bilan.jeu_a_jour {
        TEAL
    } else if bilan.jeu_publie.is_some() {
        BRASS
    } else {
        DIM
    };
    let sj = ui.ajuster(&statut_jeu, w - bw - 22.0, 1.05);
    ui.text_k(
        x + w - bw - 12.0 - ui.width_k(&sj, 1.05),
        y + 3.0,
        &sj,
        col_jeu,
        1.05,
        false,
    );
    filet(ui, x, y + 27.0, w);

    let cy = c.contenu;
    let zone_bas = bas - 16.0;
    let versions = e.versions();
    if versions.is_empty() {
        ui.center_k(
            x + w / 2.0,
            cy + 64.0,
            "Aucune version publiée pour l'instant.",
            CREAM,
            1.4,
        );
        for (i, l) in ui
            .wrap_k(
                "Le manifeste versions.json sera rempli à la prochaine release du jeu. Vous pouvez aussi lancer une version déjà installée dans le dossier du launcher.",
                w - 60.0,
                1.1,
            )
            .iter()
            .enumerate()
        {
            ui.center_k(x + w / 2.0, cy + 86.0 + i as f32 * 12.0, l, DIM, 1.1);
        }
        if !e.statut.is_empty() {
            let st = ui.ajuster(&e.statut, w, 1.05);
            ui.text_k(
                x,
                bas - 10.0,
                &st,
                if e.statut_ok { DIM } else { ERREUR },
                1.05,
                false,
            );
        }
        return;
    }
    // liste des versions à gauche
    let lw = (w * 0.34).clamp(172.0, 222.0);
    let dx = x + lw + 16.0;
    let dw = x + w - dx;
    let rh = 38.0;
    let pas = 42.0;
    let total = versions.len();
    let capacite = (((zone_bas - cy) / pas).floor() as usize).max(1);
    let (max, pager_y) = if total > capacite {
        (
            (((zone_bas - 20.0 - cy) / pas).floor() as usize).max(1),
            Some(zone_bas - 17.0),
        )
    } else {
        (capacite, None)
    };
    defiler(
        inp,
        x,
        cy,
        lw,
        (zone_bas - cy).max(1.0),
        &mut e.scroll_jouer,
        total,
        max,
    );
    if let Some(py) = pager_y {
        if let Some(n) = pager(ui, x, py, e.scroll_jouer, total, max) {
            e.scroll_jouer = n;
        }
    }
    let debut = e.scroll_jouer.min(total.saturating_sub(max));
    for (i, v) in versions.iter().skip(debut).take(max).enumerate() {
        let ry = cy + i as f32 * pas;
        let sel = e.version_choisie.as_deref() == Some(v.version.as_str());
        let hov = ui.over(x, ry, lw, rh);
        if sel {
            ui.rect(x, ry, lw, rh, hex(0x16233b, 0.95));
            ui.rect(x, ry, 2.0, rh, BRASS);
        } else if hov {
            ui.rect(x, ry, lw, rh, hex(0x101a2d, 0.8));
        }
        filet(ui, x, ry + rh, lw);
        let num = format!("v{}", v.version);
        ui.text_k(
            x + 10.0,
            ry + 6.0,
            &num,
            if sel { BRASS } else { CREAM },
            1.5,
            false,
        );
        let inst = manifeste::version_installee(&v.version);
        let etat_txt = if inst { "Installée" } else { "À installer" };
        let etat_col = if inst { TEAL } else { DIM };
        let etat_txt = ui.ajuster(etat_txt, lw - 18.0 - ui.width_k(&num, 1.5), 1.0);
        ui.text_k(
            x + lw - 8.0 - ui.width_k(&etat_txt, 1.0),
            ry + 8.0,
            &etat_txt,
            etat_col,
            1.0,
            false,
        );
        let titre = ui.ajuster(&v.title, lw - 18.0, 1.1);
        ui.text_k(x + 10.0, ry + 22.0, &titre, DIM, 1.1, false);
        if hov && ui.click {
            e.version_choisie = Some(v.version.clone());
        }
    }
    // détail de la version choisie
    let Some(v) = versions
        .iter()
        .find(|v| e.version_choisie.as_deref() == Some(v.version.as_str()))
        .or_else(|| versions.first())
    else {
        return;
    };
    let apres_titre = titre_detail(ui, dx, cy, &v.title, dw);
    let mut sous = v.date.clone();
    if !v.channel.is_empty() {
        if !sous.is_empty() {
            sous.push_str(" · ");
        }
        sous.push_str(&v.channel);
    }
    if sous.trim().is_empty() {
        sous = format!("Version {}", v.version);
    }
    let sous = ui.ajuster(&sous, dw, 1.05);
    ui.text_k(dx, apres_titre + 1.0, &sous, DIM, 1.05, false);
    ui.rect(dx, apres_titre + 14.0, 28.0, 2.0, BRASS);
    let by = zone_bas - 24.0;
    let notes = if v.notes.trim().is_empty() {
        "Aucune note de version."
    } else {
        v.notes.as_str()
    };
    let lignes = ui.wrap_k(notes, dw, 1.1);
    let haut_notes = apres_titre + 24.0;
    let maxl = (((by - 8.0) - haut_notes) / 12.0).floor().max(0.0) as usize;
    let mut ly = haut_notes;
    for (i, l) in lignes.iter().take(maxl).enumerate() {
        if i + 1 == maxl && lignes.len() > maxl {
            let t = ui.ajuster(&format!("{l}…"), dw, 1.1);
            ui.text_k(dx, ly, &t, DIM, 1.1, false);
        } else {
            ui.text_k(dx, ly, l, DIM, 1.1, false);
        }
        ly += 12.0;
    }
    // action principale
    let inst = manifeste::version_installee(&v.version);
    let libre = e.tache.is_none();
    if inst {
        if ui.bouton_or(dx, by, 104.0, 24.0, "Jouer", libre) {
            e.lancer_jeu(&v.version);
        }
        let aide = ui.ajuster("Sauvegarde auto avant changement.", dw - 116.0, 1.0);
        ui.text_k(dx + 116.0, by + 8.0, &aide, DIM, 1.0, false);
    } else if let Some(p) = &v.windows_x64 {
        if ui.bouton_or(dx, by, 104.0, 24.0, "Installer", libre) {
            e.lancer_installation(v.clone());
        }
        let aide = ui.ajuster(
            &format!("{} Ko · SHA-256 vérifié", p.size.div_ceil(1024)),
            dw - 116.0,
            1.0,
        );
        ui.text_k(dx + 116.0, by + 8.0, &aide, DIM, 1.0, false);
    } else {
        let _ = ui.bouton_or(dx, by, 104.0, 24.0, "Indisponible", false);
        ui.text_k(
            dx + 116.0,
            by + 8.0,
            "Aucun paquet Windows.",
            DIM,
            1.0,
            false,
        );
    }
    // ligne de statut, tout en bas
    if !e.statut.is_empty() {
        let st = ui.ajuster(&e.statut, w, 1.05);
        ui.text_k(
            x,
            bas - 10.0,
            &st,
            if e.statut_ok { DIM } else { ERREUR },
            1.05,
            false,
        );
    }
}

// ---------------------------------------------------------------------------
// Onglet Actualités : entrées datées, copie locale lisible hors ligne
// ---------------------------------------------------------------------------

fn ecran_actualites(ui: &mut Ui, e: &mut Etat, inp: &Entrees, c: Cadre) {
    let (x, y, w, bas) = (c.x, c.y, c.w, c.bas());
    ui.text_k(x, y, "Actualités", CREAM, 2.2, false);
    let bw = 80.0;
    if ui.button(x + w - bw, y - 4.0, bw, 22.0, "Actualiser", true) || inp.hit(KeyCode::F5) {
        e.lancer_actualisation();
    }
    if !e.manifeste.updated.is_empty() {
        let txt = format!("Liste du {}", e.manifeste.updated);
        let txt = ui.ajuster(&txt, w - bw - 22.0, 1.05);
        ui.text_k(
            x + w - bw - 12.0 - ui.width_k(&txt, 1.05),
            y + 3.0,
            &txt,
            DIM,
            1.05,
            false,
        );
    }
    filet(ui, x, y + 27.0, w);
    let cy = c.contenu;
    let zone_bas = bas - 16.0;
    if e.actualites.is_empty() {
        ui.center_k(
            x + w / 2.0,
            cy + 70.0,
            "Aucune actualité chargée.",
            CREAM,
            1.4,
        );
        for (i, l) in ui
            .wrap_k(
                "Le launcher lit actualites.json sur le dépôt du jeu, puis garde une copie locale pour lire hors ligne. Cliquez sur Actualiser ou appuyez sur F5.",
                w - 60.0,
                1.1,
            )
            .iter()
            .enumerate()
        {
            ui.center_k(x + w / 2.0, cy + 92.0 + i as f32 * 12.0, l, DIM, 1.1);
        }
        if !e.statut.is_empty() {
            let st = ui.ajuster(&e.statut, w, 1.05);
            ui.text_k(
                x,
                bas - 10.0,
                &st,
                if e.statut_ok { DIM } else { ERREUR },
                1.05,
                false,
            );
        }
        return;
    }
    if e.actu_sel >= e.actualites.len() {
        e.actu_sel = 0;
    }
    let lw = (w * 0.34).clamp(172.0, 218.0);
    let dx = x + lw + 16.0;
    let dw = x + w - dx;
    let rh = 38.0;
    let pas = 42.0;
    let total = e.actualites.len();
    let capacite = (((zone_bas - cy) / pas).floor() as usize).max(1);
    let (max, pager_y) = if total > capacite {
        (
            (((zone_bas - 20.0 - cy) / pas).floor() as usize).max(1),
            Some(zone_bas - 17.0),
        )
    } else {
        (capacite, None)
    };
    defiler(
        inp,
        x,
        cy,
        lw,
        (zone_bas - cy).max(1.0),
        &mut e.scroll_actu,
        total,
        max,
    );
    if let Some(py) = pager_y {
        if let Some(n) = pager(ui, x, py, e.scroll_actu, total, max) {
            e.scroll_actu = n;
            e.actu_sel = n;
        }
    }
    if e.actu_sel < e.scroll_actu || e.actu_sel >= e.scroll_actu + max {
        e.actu_sel = e.scroll_actu;
    }
    let debut = e.scroll_actu.min(total.saturating_sub(max));
    for (i, a) in e.actualites.iter().skip(debut).take(max).enumerate() {
        let idx = debut + i;
        let ry = cy + i as f32 * pas;
        let sel = e.actu_sel == idx;
        let hov = ui.over(x, ry, lw, rh);
        if sel {
            ui.rect(x, ry, lw, rh, hex(0x16233b, 0.95));
            ui.rect(x, ry, 2.0, rh, BRASS);
        } else if hov {
            ui.rect(x, ry, lw, rh, hex(0x101a2d, 0.8));
        }
        filet(ui, x, ry + rh, lw);
        let date = ui.ajuster(&a.date, lw - 18.0, 1.05);
        ui.text_k(x + 10.0, ry + 6.0, &date, BRASS, 1.05, false);
        if let Some(v) = &a.version {
            let et = format!("v{v}");
            ui.text_k(
                x + lw - 8.0 - ui.width_k(&et, 1.0),
                ry + 7.0,
                &et,
                TEAL,
                1.0,
                false,
            );
        }
        let titre = ui.ajuster(&a.titre, lw - 18.0, 1.15);
        ui.text_k(x + 10.0, ry + 21.0, &titre, CREAM, 1.15, false);
        if hov && ui.click {
            e.actu_sel = idx;
        }
    }
    let Some(a) = e.actualites.get(e.actu_sel) else {
        return;
    };
    let apres_titre = titre_detail(ui, dx, cy, &a.titre, dw);
    let mut sous = a.date.clone();
    if let Some(v) = &a.version {
        if !sous.is_empty() {
            sous.push_str(" · ");
        }
        sous.push_str(&format!("Version {v}"));
    }
    let sous = ui.ajuster(&sous, dw, 1.05);
    ui.text_k(dx, apres_titre + 1.0, &sous, DIM, 1.05, false);
    ui.rect(dx, apres_titre + 14.0, 28.0, 2.0, BRASS);
    let lignes = ui.wrap_k(&a.texte, dw, 1.1);
    let haut_texte = apres_titre + 24.0;
    let maxl = (((zone_bas - haut_texte) / 12.0).floor()).max(0.0) as usize;
    let mut ly = haut_texte;
    for (i, l) in lignes.iter().take(maxl).enumerate() {
        if i + 1 == maxl && lignes.len() > maxl {
            let t = ui.ajuster(&format!("{l}…"), dw, 1.1);
            ui.text_k(dx, ly, &t, DIM, 1.1, false);
        } else {
            ui.text_k(dx, ly, l, DIM, 1.1, false);
        }
        ly += 12.0;
    }
    if !e.statut.is_empty() {
        let st = ui.ajuster(&e.statut, w, 1.05);
        ui.text_k(
            x,
            bas - 10.0,
            &st,
            if e.statut_ok { DIM } else { ERREUR },
            1.05,
            false,
        );
    }
}

// ---------------------------------------------------------------------------
// Dessin de l'écran courant
// ---------------------------------------------------------------------------

fn dessiner(ui: &mut Ui, e: &mut Etat, inp: &Entrees, t: f32) {
    e.verif_horaire();
    e.poll_actualisation();
    e.poll_tache();
    e.poll_maj();
    if e.auto_maj {
        e.verifier_maj_launcher();
    }
    fond(ui, t);
    // création forcée quand aucun profil n'existe
    if e.creer_ouvert || e.profils.liste.is_empty() {
        barre_laterale(ui, e, t);
        ecran_creation(ui, e, inp, t);
        return;
    }
    barre_laterale(ui, e, t);
    let mut c = Cadre::neuf(ui);
    let bh = bandeau_maj(ui, e, c.x, c.y + 38.0, c.w);
    c.contenu = c.y + 38.0 + bh;
    match e.onglet {
        Onglet::Jouer => ecran_jouer(ui, e, inp, c),
        Onglet::Actualites => ecran_actualites(ui, e, inp, c),
        Onglet::Profils => ecran_profils(ui, e, inp, t, c),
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
        // La fenêtre naît cachée : l'icône est posée sur la classe avant de l'afficher.
        #[cfg(windows)]
        let attr = attr.with_taskbar_icon(ic).with_visible(false);
        let win = match el.create_window(attr) {
            Ok(w) => Arc::new(w),
            Err(e) => {
                self.erreur = Some(e.to_string());
                el.exit();
                return;
            }
        };
        #[cfg(windows)]
        {
            icone_fenetre::poser_icone_classe(&win);
            win.set_visible(true);
        }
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
    etat.auto_maj = false;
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
    if ecran == "maj" {
        // aperçu de l'état « mise à jour prête » sans téléchargement réel
        let version = "0.9.9";
        etat.manifeste.launcher = Some(manifeste::PaquetLauncher {
            version: version.into(),
            file: "Fanal-Launcher-Windows.exe".into(),
            url: "https://example.org/Fanal-Launcher-Windows.exe".into(),
            size: 6_500_000,
            sha256: "a".repeat(64),
        });
        etat.maj_etat = maj::EtatMaj::Prete {
            version: version.into(),
            fichier: maj::dossier_maj().join("Fanal-Launcher-Windows.exe"),
        };
    }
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
    let bruts: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // processus aide caché de la mise à jour : `--maj-installer <pid> <exe>`
    if bruts.first().and_then(|a| a.to_str()) == Some("--maj-installer") {
        std::process::exit(maj::executer_installeur(&bruts[1..]));
    }
    let args: Vec<String> = bruts
        .iter()
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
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
        assert!(e.resume_maj(&b).contains("launcher v9.9.9"));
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

    #[test]
    fn maj_du_launcher_telecharge_verifie_et_reessaie() {
        let _g = crate::verrou_essai::VERROU.lock().unwrap();
        let d =
            std::env::temp_dir().join(format!("fanal-launcher-maj-etat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("FANAL_LAUNCHER_DOSSIER", &d);
        let source = d.join("source.exe");
        let octets = b"MZ-launcher-plus-recent".repeat(30);
        std::fs::write(&source, &octets).unwrap();
        let paquet = manifeste::PaquetLauncher {
            version: "9.9.9".into(),
            file: "Fanal-Launcher-Windows.exe".into(),
            url: format!("file://{}", source.display()),
            size: octets.len() as u64,
            sha256: sha256::hex(&sha256::somme(&octets)),
        };
        let mut e = Etat::charger();
        // version publiée identique à la version courante : rien à télécharger
        let mut courant = paquet.clone();
        courant.version = env!("CARGO_PKG_VERSION").into();
        e.manifeste.launcher = Some(courant);
        e.verifier_maj_launcher();
        assert!(e.maj_rx.is_none());
        assert_eq!(e.maj_etat, maj::EtatMaj::Aucune);
        // version plus récente : téléchargement en arrière-plan puis état prêt
        e.manifeste.launcher = Some(paquet.clone());
        e.verifier_maj_launcher();
        assert!(matches!(e.maj_etat, maj::EtatMaj::Telechargement { .. }));
        assert!(e.maj_rx.is_some());
        // une deuxième vérification pendant le téléchargement ne relance rien
        e.verifier_maj_launcher();
        for _ in 0..500 {
            e.poll_maj();
            if e.maj_rx.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let fichier = match &e.maj_etat {
            maj::EtatMaj::Prete { version, fichier } => {
                assert_eq!(version, "9.9.9");
                fichier.clone()
            }
            autre => panic!("mise à jour prête attendue, obtenu {autre:?}"),
        };
        assert_eq!(std::fs::read(&fichier).unwrap(), octets);
        // une fois prête, une nouvelle vérification ne relance rien
        e.verifier_maj_launcher();
        assert!(e.maj_rx.is_none());
        // mauvaise empreinte : erreur affichée, fichier refusé ; Réessayer relance
        std::fs::remove_file(&fichier).unwrap();
        let mut mauvais = paquet.clone();
        mauvais.sha256 = "0".repeat(64);
        e.manifeste.launcher = Some(mauvais);
        e.reessayer_maj();
        for _ in 0..500 {
            e.poll_maj();
            if e.maj_rx.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        match &e.maj_etat {
            maj::EtatMaj::Erreur { version, message } => {
                assert_eq!(version, "9.9.9");
                assert!(message.contains("SHA-256"), "{message}");
            }
            autre => panic!("erreur de mise à jour attendue, obtenu {autre:?}"),
        }
        assert!(!fichier.exists());
        // le bouton Réessayer repart avec un paquet valide
        e.manifeste.launcher = Some(paquet);
        e.reessayer_maj();
        assert!(matches!(e.maj_etat, maj::EtatMaj::Telechargement { .. }));
        for _ in 0..500 {
            e.poll_maj();
            if e.maj_rx.is_none() {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(matches!(e.maj_etat, maj::EtatMaj::Prete { .. }));
        std::env::remove_var("FANAL_LAUNCHER_DOSSIER");
        let _ = std::fs::remove_dir_all(&d);
    }
}
