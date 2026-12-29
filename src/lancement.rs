//! Lancement du client graphique : fenêtre winit, moteur wgpu, audio, boucle d'images.
//!
//! Déplacé de `src/main.rs` (lot P3) pour que la bibliothèque expose ce point d'entrée.
//! `fanal-server` ne passe jamais par ce module : il n'y crée ni boucle d'événements,
//! ni `Renderer`, ni sortie audio.
use crate::app::App;
use crate::input::Input;
use crate::render::{save_png, Renderer};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::*;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
#[cfg(windows)]
use winit::platform::windows::WindowAttributesExtWindows;
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowId};

/// Icône de la barre des tâches sous Windows (voir `outils/paquets/icone_fenetre.rs`).
#[cfg_attr(not(windows), allow(dead_code))]
mod icone_fenetre {
    include!("../outils/paquets/icone_fenetre.rs");
}

/// Nombre de boucles d'événements winit créées dans ce processus (lot P3).
/// Vaut 0 pour un processus sans fenêtre (`fanal-server`).
static FENETRES: AtomicU32 = AtomicU32::new(0);

/// Nombre de fenêtres (boucles d'événements winit) créées dans ce processus.
pub fn fenetres_creees() -> u32 {
    FENETRES.load(Ordering::Relaxed)
}

struct Win {
    win: Arc<Window>,
    surf: wgpu::Surface<'static>,
    r: Renderer,
    app: App,
    size: (u32, u32),
    dirty: bool,
    /// échecs de présentation consécutifs de la surface
    pertes_surface: u8,
}
struct Main {
    inst: wgpu::Instance,
    w: Option<Win>,
    inp: Input,
    last: Instant,
    grabbed: bool,
    focus: bool,
    frames: (u32, Instant),
    /// dernière entrée du joueur (clavier, souris) pour réduire les FPS au repos
    activite: Instant,
    err: Option<String>,
    /// essai automatique en vraie fenêtre : temps écoulé
    #[cfg(feature = "robot")]
    auto: Option<f32>,
}

impl Win {
    fn configure(&mut self) {
        self.surf.configure(
            &self.r.dev,
            &wgpu::SurfaceConfiguration {
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                format: self.r.format,
                width: self.size.0.max(1),
                height: self.size.1.max(1),
                present_mode: if self.app.set.vsync {
                    wgpu::PresentMode::AutoVsync
                } else {
                    wgpu::PresentMode::AutoNoVsync
                },
                desired_maximum_frame_latency: 2,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
                view_formats: vec![],
            },
        );
        self.dirty = false;
    }
}

impl ApplicationHandler for Main {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.w.is_some() {
            return;
        }
        let mk = || -> Result<Win, String> {
            let ic = icon();
            let attr = Window::default_attributes()
                .with_title("FANAL")
                .with_inner_size(winit::dpi::LogicalSize::new(1600.0, 900.0))
                .with_window_icon(ic.clone());
            // sous Windows, with_window_icon ne règle que la petite icône (barre de titre) :
            // la barre des tâches lit l'icône « taskbar » (ICON_BIG), à donner à part.
            // La fenêtre naît cachée : l'icône est posée sur la classe avant de l'afficher.
            #[cfg(windows)]
            let attr = attr.with_taskbar_icon(ic).with_visible(false);
            let win = Arc::new(el.create_window(attr).map_err(|e| e.to_string())?);
            #[cfg(windows)]
            {
                icone_fenetre::poser_icone_classe(&win);
                win.set_visible(true);
            }
            let surf = self
                .inst
                .create_surface(win.clone())
                .map_err(|e| e.to_string())?;
            let mut r = Renderer::new(&self.inst, Some(&surf))?;
            let app = App::new_en_chargement(&mut r, true);
            let s = win.inner_size();
            Ok(Win {
                win,
                surf,
                r,
                app,
                size: (s.width, s.height),
                dirty: true,
                pertes_surface: 0,
            })
        };
        match mk() {
            Ok(w) => self.w = Some(w),
            Err(e) => {
                self.err = Some(e);
                el.exit();
            }
        }
        self.last = Instant::now();
    }
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, e: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = e {
            if self.grabbed {
                self.inp.look.0 += delta.0 as f32;
                self.inp.look.1 += delta.1 as f32;
                self.activite = Instant::now();
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        let Some(w) = &mut self.w else { return };
        match e {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                w.size = (s.width, s.height);
                w.dirty = true;
            }
            WindowEvent::Focused(f) => {
                self.focus = f;
                if !f {
                    self.inp.release_all();
                    if w.app.screen == crate::app::Screen::Play {
                        self.inp.pressed.push(KeyCode::Escape);
                    }
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.activite = Instant::now();
                if let PhysicalKey::Code(brut) = event.physical_key {
                    if event.state.is_pressed() && !event.repeat {
                        self.inp.brute =
                            Some((brut, crate::touches::libelle(&event.logical_key, brut)));
                    }
                    // hors du jeu, le clavier garde ses touches ordinaires
                    let k = if w.app.screen == crate::app::Screen::Play {
                        crate::touches::traduire(&w.app.set.touches, brut).unwrap_or(KeyCode::F24)
                    } else {
                        brut
                    };
                    if event.state.is_pressed() {
                        if !event.repeat || k == KeyCode::Backspace {
                            self.inp.pressed.push(k);
                        }
                        self.inp.held.insert(k);
                        if k == KeyCode::F11 && !event.repeat {
                            w.app.set.full = !w.app.set.full;
                            w.app.apply = true;
                        }
                    } else {
                        self.inp.held.remove(&k);
                        self.inp.held.remove(&brut);
                        // l'écran a pu changer pendant l'appui
                        if let Some(t) = crate::touches::traduire(&w.app.set.touches, brut) {
                            self.inp.held.remove(&t);
                        }
                    }
                }
                if event.state.is_pressed() {
                    if let Some(t) = event.text {
                        self.inp.text.push_str(&t);
                    }
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.activite = Instant::now();
                self.inp.mouse = (position.x as f32, position.y as f32)
            }
            WindowEvent::MouseInput { state, button, .. } => {
                self.activite = Instant::now();
                let d = state.is_pressed();
                match button {
                    MouseButton::Left => {
                        self.inp.lmb = d;
                        self.inp.lmb_p |= d;
                    }
                    MouseButton::Right => {
                        self.inp.rmb = d;
                        self.inp.rmb_p |= d;
                    }
                    MouseButton::Middle => self.inp.mmb_p |= d,
                    _ => {}
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                self.activite = Instant::now();
                self.inp.wheel += match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                };
            }
            WindowEvent::RedrawRequested => {
                if w.size.0 == 0 || w.size.1 == 0 {
                    return;
                }
                let now = Instant::now();
                let dt = (now - self.last).as_secs_f32().min(0.1);
                self.last = now;
                self.frames.0 += 1;
                let e = self.frames.1.elapsed().as_secs_f32();
                if e > 0.5 {
                    w.app.fps = self.frames.0 as f32 / e;
                    self.frames = (0, now);
                }
                if w.app.apply {
                    w.app.apply = false;
                    w.win
                        .set_fullscreen(w.app.set.full.then_some(Fullscreen::Borderless(None)));
                    w.dirty = true;
                }
                if w.dirty {
                    w.configure();
                }
                #[cfg(feature = "robot")]
                if let Some(t) = &mut self.auto {
                    let t0 = *t;
                    *t += dt;
                    let at = |x: f32| t0 < x && t0 + dt >= x;
                    if at(2.0) {
                        let g = crate::game::Game::create(
                            "Essai fenetre",
                            "fanal",
                            false,
                            w.app.set.radius,
                        );
                        w.app.play(g);
                    }
                    if t0 > 5.0 {
                        self.inp.held.extend([KeyCode::KeyW, KeyCode::ControlLeft]);
                        self.inp.look.0 = 2.0;
                    }
                    if at(6.0) || at(8.0) || at(10.0) {
                        println!(
                            "{:.0} FPS en {}x{} · {}",
                            w.app.fps, w.size.0, w.size.1, w.r.adapter_name
                        );
                    }
                    if at(11.0) {
                        w.app.shot = true;
                    }
                    if at(11.5) {
                        w.app.quit = true;
                    }
                }
                let f = w.app.tick(&mut w.r, &self.inp, dt, w.size.0, w.size.1);
                self.inp.end();
                if let Some(e) = w.r.erreur_gpu() {
                    self.err = Some(e);
                    el.exit();
                    return;
                }
                match w.surf.get_current_texture() {
                    Ok(t) => {
                        let v = t.texture.create_view(&Default::default());
                        w.r.draw(&f, w.size.0, w.size.1, Some(&v));
                        w.win.pre_present_notify();
                        t.present();
                        w.pertes_surface = 0;
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => {
                        self.err = Some(
                            "Mémoire graphique insuffisante : le jeu s'arrête proprement ; la partie a été sauvegardée."
                                .into(),
                        );
                        el.exit();
                        return;
                    }
                    Err(wgpu::SurfaceError::Timeout) => {}
                    Err(e) => {
                        // Surface perdue ou périmée : une reconfiguration suffit le plus souvent.
                        // Après plusieurs échecs rapprochés, on sort proprement au lieu de boucler.
                        w.pertes_surface = w.pertes_surface.saturating_add(1);
                        if w.pertes_surface > 5 {
                            self.err = Some(format!(
                                "La surface graphique est perdue ({e}). Le jeu s'arrête proprement ; la partie a été sauvegardée."
                            ));
                            el.exit();
                            return;
                        }
                        w.dirty = true;
                    }
                }
                if let Some(e) = w.r.erreur_gpu() {
                    self.err = Some(e);
                    el.exit();
                    return;
                }
                w.app.garder_vue(&w.r);
                if w.app.shot {
                    w.app.shot = false;
                    let (a, b, d) = w.r.capture();
                    let n = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_millis());
                    let p = crate::save::root().join(format!("photos/fanal_{n}.png"));
                    let ok = save_png(&p, a, b, &d).is_ok();
                    if let Some(g) = &mut w.app.game {
                        g.say(if ok {
                            "Photo enregistrée dans mondes/photos"
                        } else {
                            "Impossible d'enregistrer la photo"
                        });
                    }
                }
                if w.app.want_grab != self.grabbed && (self.focus || !w.app.want_grab) {
                    self.grabbed = w.app.want_grab;
                    if self.grabbed {
                        let _ = w
                            .win
                            .set_cursor_grab(CursorGrabMode::Confined)
                            .or_else(|_| w.win.set_cursor_grab(CursorGrabMode::Locked));
                    } else {
                        let _ = w.win.set_cursor_grab(CursorGrabMode::None);
                    }
                    w.win.set_cursor_visible(!self.grabbed);
                    let c = winit::dpi::PhysicalPosition::new(w.size.0 / 2, w.size.1 / 2);
                    let _ = w.win.set_cursor_position(c);
                }
                if w.app.quit {
                    el.exit();
                }
                // limite d'images : réglage du joueur, et ralentissement si personne ne joue
                let mut cible_fps = w.app.set.fps_max;
                let inactif = w.app.set.inactif
                    && w.app.screen == crate::app::Screen::Play
                    && self.activite.elapsed().as_secs_f32() > 4.0;
                if inactif {
                    cible_fps = if cible_fps == 0 {
                        20
                    } else {
                        cible_fps.min(20)
                    };
                }
                if cible_fps > 0 {
                    let budget = Duration::from_secs_f32(1.0 / cible_fps as f32);
                    let ecoule = now.elapsed();
                    if budget > ecoule {
                        std::thread::sleep(budget - ecoule);
                    }
                }
            }
            _ => {}
        }
    }
    /// Seul passage commun à toutes les sorties, Cmd+Q sous macOS compris.
    fn exiting(&mut self, _: &ActiveEventLoop) {
        if let Some(w) = &mut self.w {
            w.app.finish();
        }
    }
    fn about_to_wait(&mut self, _: &ActiveEventLoop) {
        if let Some(w) = &self.w {
            if w.size.0 == 0 {
                std::thread::sleep(Duration::from_millis(30));
            }
            w.win.request_redraw();
        }
    }
}
/// Le fanal en `n` x `n` pixels, bords nets.
fn icon_px(n: usize) -> Option<Vec<u8>> {
    let px = crate::items::pixel(crate::items::FANAL)?;
    let mut d = vec![0u8; n * n * 4];
    for (i, o) in d.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        if let Some(c) = px((i % n * 16 / n) as i32, (i / n * 16 / n) as i32) {
            o.copy_from_slice(&[c[0], c[1], c[2], 255]);
        }
    }
    Some(d)
}
fn icon() -> Option<Icon> {
    Icon::from_rgba(icon_px(64)?, 64, 64).ok()
}

/// Message clair sous Windows quand la fenêtre se ferme sans console visible.
#[cfg(windows)]
fn montrer_erreur(texte: &str) {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(
            hwnd: *mut std::ffi::c_void,
            texte: *const u16,
            titre: *const u16,
            type_: u32,
        ) -> i32;
    }
    let u = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let (t, c) = (u(texte), u("FANAL — erreur graphique"));
    // 0x10 = icône d'erreur ; le message est aussi écrit dans plantage.log
    unsafe {
        MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10);
    }
}
#[cfg(not(windows))]
fn montrer_erreur(_texte: &str) {}

/// Point d'entrée du client graphique : identique à l'ancien `main()` de `src/main.rs`.
pub fn lancer() {
    // consigne les plantages à côté des mondes, utile en version fenêtrée
    std::panic::set_hook(Box::new(|i| {
        let t = format!("{i}\n{}", std::backtrace::Backtrace::force_capture());
        eprintln!("{t}");
        let _ = std::fs::create_dir_all(crate::save::root());
        let _ = std::fs::write(crate::save::root().join("plantage.log"), &t);
    }));
    #[cfg(feature = "robot")]
    let args: Vec<String> = std::env::args().skip(1).collect();
    // icône des paquets d'installation
    #[cfg(feature = "robot")]
    if let [a, p] = &args[..] {
        if a == "--icone" {
            std::process::exit(
                !icon_px(1024)
                    .is_some_and(|d| save_png(std::path::Path::new(p), 1024, 1024, &d).is_ok())
                    as i32,
            );
        }
    }
    #[cfg(feature = "robot")]
    if args
        .first()
        .is_some_and(|a| a.starts_with("--") && a != "--fenetre")
    {
        std::process::exit(crate::tools::run(&args));
    }
    let el = EventLoop::new().expect("boucle d'événements");
    FENETRES.fetch_add(1, Ordering::Relaxed);
    el.set_control_flow(ControlFlow::Poll);
    let mut m = Main {
        inst: Renderer::instance(),
        w: None,
        inp: Input::default(),
        last: Instant::now(),
        grabbed: false,
        focus: true,
        frames: (0, Instant::now()),
        activite: Instant::now(),
        err: None,
        #[cfg(feature = "robot")]
        auto: args.first().filter(|a| *a == "--fenetre").map(|_| 0.0),
    };
    let _ = el.run_app(&mut m);
    if let Some(e) = m.err {
        let _ = std::fs::create_dir_all(crate::save::root());
        let _ = std::fs::write(crate::save::root().join("plantage.log"), &e);
        eprintln!("{e}");
        montrer_erreur(&e);
        std::process::exit(1);
    }
    // les mondes sont déjà enregistrés : sortie immédiate, sans attendre la carte graphique
    std::process::exit(0);
}
