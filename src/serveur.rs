//! Serveur dédié expérimental (`fanal-server`) : sans fenêtre, sans rendu, sans audio.
//!
//! Le serveur possède un `Game` (monde, simulation) et une `SessionHote` (orchestration
//! réseau de l'hôte, partagée avec le client graphique). Il cadence la simulation sur
//! une horloge monotone : un tick toutes les `DT = 1/120 s`, quel que soit le nombre
//! d'images d'un client ; le rattrapage est borné à 12 ticks, comme `update_hote`.
//! Il n'initialise ni fenêtre winit, ni `Renderer` wgpu, ni sortie audio, et demande à
//! `World` de ne produire aucun maillage. Voir `docs/SERVEUR-DEDIE.md`.
use crate::audio;
use crate::game::{list_worlds, slug, Game, Meta};
use crate::lancement;
use crate::player::DT;
use crate::render;
use crate::reseau::{MAX_JOUEURS, PORT_DEFAUT, VERSION_PROTOCOLE};
use crate::save;
use crate::session::SessionHote;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Distance de chargement par défaut, en chunks (même valeur que le client).
pub const RAYON_DEFAUT: i32 = 11;
/// Nombre maximal de ticks rattrapés par réveil (même borne que `Game::update_hote`).
const MAX_RATTRAPAGE: u32 = 12;
/// Délai maximal laissé au chargement initial du monde, en secondes.
const DELAI_CHARGEMENT_S: u64 = 120;

/// Options de la ligne de commande (analysées sans dépendance).
#[derive(Clone, Debug, PartialEq)]
pub struct OptionsServeur {
    /// dossier de sauvegarde, ou nom d'un monde de `save::root()`
    pub monde: String,
    /// crée le monde au lieu de l'ouvrir (échoue s'il existe déjà)
    pub creer: bool,
    /// graine texte ou nombre, utilisée avec `--creer`
    pub graine: String,
    /// port TCP et UDP (0 = port libre, pour les essais)
    pub port: u16,
    /// nom annoncé de l'hôte (découverte réseau) ; par défaut le nom du monde
    pub nom: Option<String>,
    /// joueurs peuvent se blesser entre eux (`Meta.pvp`)
    pub pvp: bool,
    /// distance de chargement, en chunks (2 à 18)
    pub rayon: i32,
    /// n'ouvre pas le port sur la box (aucun UPnP)
    pub sans_upnp: bool,
    /// arrêt automatique après ce nombre de secondes (absent = jusqu'à Ctrl-C)
    pub duree: Option<f32>,
}

impl Default for OptionsServeur {
    fn default() -> OptionsServeur {
        OptionsServeur {
            monde: String::new(),
            creer: false,
            graine: String::new(),
            port: PORT_DEFAUT,
            nom: None,
            pvp: true,
            rayon: RAYON_DEFAUT,
            sans_upnp: false,
            duree: None,
        }
    }
}

/// Texte d'aide de `fanal-server --aide`.
pub fn usage() -> String {
    format!(
        "fanal-server — serveur dédié expérimental de FANAL (sans fenêtre, sans rendu, sans audio)

Usage :
  fanal-server --monde <nom-ou-dossier> [options]

Options :
  --monde <nom|dossier>  monde à ouvrir : nom d'un monde de FANAL ou dossier de sauvegarde
  --creer                crée le monde (dossier de sauvegarde des mondes) au lieu de l'ouvrir
  --graine <texte>       graine du monde créé (texte ou nombre ; aléatoire si vide)
  --port <n>             port TCP et UDP d'écoute (défaut {PORT_DEFAUT} ; 0 = port libre)
  --nom <texte>          nom annoncé de l'hôte (défaut : nom du monde)
  --pvp <on|off>         autorise les dégâts entre joueurs (défaut on)
  --rayon <n>            distance de chargement en chunks, 2 à 18 (défaut {RAYON_DEFAUT})
  --sans-upnp            n'ouvre pas le port sur la box (UPnP désactivé)
  --duree <secondes>     arrête proprement le serveur après cette durée (défaut : illimité)
  --aide, -h             affiche cette aide

Arrêt : Ctrl-C (SIGINT) ou SIGTERM ; le monde est sauvegardé et les invités reçoivent Ferme.
Sauvegarde : dossier du monde (monde.json + regions/r.X.Z.fnl), format du jeu inchangé.
Protocole réseau : version {VERSION_PROTOCOLE}, {MAX_JOUEURS} joueurs au maximum."
    )
}

fn valeur<'a>(args: &'a [String], i: &mut usize, opt: &str) -> Result<&'a str, String> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| format!("option {opt} : valeur manquante."))
}

/// Analyse les arguments. `Ok(None)` : aide demandée. `Err` : erreur d'usage (code 2).
pub fn analyser_arguments(args: &[String]) -> Result<Option<OptionsServeur>, String> {
    let mut o = OptionsServeur::default();
    let mut monde: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "--aide" | "-h" | "--help" => return Ok(None),
            "--monde" => monde = Some(valeur(args, &mut i, a)?.to_string()),
            "--creer" => o.creer = true,
            "--graine" => o.graine = valeur(args, &mut i, a)?.to_string(),
            "--port" => {
                let v = valeur(args, &mut i, a)?;
                o.port = v
                    .parse::<u16>()
                    .map_err(|_| format!("port invalide : « {v} » (0 à 65535)."))?;
            }
            "--nom" => o.nom = Some(valeur(args, &mut i, a)?.to_string()),
            "--pvp" => {
                let v = valeur(args, &mut i, a)?;
                o.pvp = match v.to_ascii_lowercase().as_str() {
                    "on" | "oui" | "true" | "1" => true,
                    "off" | "non" | "false" | "0" => false,
                    _ => return Err(format!("valeur PVP invalide : « {v} » (on ou off).")),
                };
            }
            "--rayon" => {
                let v = valeur(args, &mut i, a)?;
                let n = v
                    .parse::<i32>()
                    .map_err(|_| format!("rayon invalide : « {v} » (2 à 18)."))?;
                if !(2..=18).contains(&n) {
                    return Err(format!("rayon hors bornes : {n} (2 à 18)."));
                }
                o.rayon = n;
            }
            "--sans-upnp" => o.sans_upnp = true,
            "--duree" => {
                let v = valeur(args, &mut i, a)?;
                let s = v
                    .parse::<f32>()
                    .map_err(|_| format!("durée invalide : « {v} » (secondes)."))?;
                if !s.is_finite() || s <= 0.0 {
                    return Err(format!(
                        "durée invalide : « {v} » (nombre de secondes positif)."
                    ));
                }
                o.duree = Some(s);
            }
            _ => return Err(format!("option inconnue : « {a} ».")),
        }
        i += 1;
    }
    let Some(m) = monde else {
        return Err("option --monde obligatoire.".into());
    };
    if m.trim().is_empty() {
        return Err("option --monde : nom vide.".into());
    }
    o.monde = m;
    Ok(Some(o))
}

fn lire_meta(p: &Path) -> Option<Meta> {
    serde_json::from_slice(&std::fs::read(p).ok()?).ok()
}

/// Retrouve le dossier et les métadonnées d'un monde.
/// `nom` peut être un dossier de sauvegarde (avec `monde.json`) ou le nom d'un monde
/// de `save::root()` (nom affiché ou nom de dossier).
fn resoudre_monde(nom: &str) -> Result<(PathBuf, Meta), String> {
    let p = Path::new(nom);
    if p.is_dir() && p.join("monde.json").is_file() {
        let meta = lire_meta(&p.join("monde.json")).ok_or_else(|| {
            format!(
                "monde.json illisible dans {} : vérifiez la sauvegarde.",
                p.display()
            )
        })?;
        return Ok((p.to_path_buf(), meta));
    }
    let cible = slug(nom);
    let mondes = list_worlds();
    if let Some((d, m)) = mondes.iter().find(|(d, m)| {
        m.name.eq_ignore_ascii_case(nom)
            || d.file_name()
                .and_then(|f| f.to_str())
                .is_some_and(|f| f == cible)
            || d.as_path() == p
    }) {
        return Ok((d.clone(), m.clone()));
    }
    let dispo: Vec<String> = mondes
        .iter()
        .map(|(_, m)| format!("« {} »", m.name))
        .collect();
    let dispo = if dispo.is_empty() {
        "aucun (créez-en un avec --creer)".to_string()
    } else {
        dispo.join(", ")
    };
    Err(format!(
        "Monde introuvable : « {nom} ». Mondes disponibles dans {} : {dispo}.",
        save::root().display()
    ))
}

/// Charge les colonnes autour du joueur sans rendre ni avancer la simulation,
/// jusqu'à ce que la partie soit prête (`ready_radius >= 2.5`, même règle que
/// `Game::update_interne`). Avec le maillage désactivé, une colonne prête est `Lit`.
fn attendre_pret(g: &mut Game, max: Duration) -> bool {
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let (ix, iz) = (px.floor() as i32, pz.floor() as i32);
    let fin = Instant::now() + max;
    let mut calme = 0;
    while Instant::now() < fin {
        g.world.stream(px, pz);
        g.world.flush_edits();
        if g.world.loaded(ix, iz) && g.world.ready_radius >= 2.5 {
            calme += 1;
            if calme > 8 {
                g.ready = true;
                return true;
            }
        } else {
            calme = 0;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

fn opt_us(v: Option<u32>) -> String {
    v.map_or_else(|| "—".to_string(), |x| x.to_string())
}

/// Nombre de secondes CPU du processus (Linux : `/proc/self/stat`, unité 1/100 s).
#[cfg(target_os = "linux")]
fn cpu_processus_s() -> Option<f64> {
    let t = std::fs::read_to_string("/proc/self/stat").ok()?;
    let fin = t.rfind(')')?;
    // après « ) » : état (champ 3), puis les champs 4.. ; utime = champ 14, stime = 15
    let champs: Vec<&str> = t[fin + 2..].split_whitespace().collect();
    let utime: u64 = champs.get(11)?.parse().ok()?;
    let stime: u64 = champs.get(12)?.parse().ok()?;
    Some((utime + stime) as f64 / 100.0)
}

#[cfg(not(target_os = "linux"))]
fn cpu_processus_s() -> Option<f64> {
    None
}

/// Une valeur de `/proc/self/status` en Kio (`VmRSS:` ou `VmHWM:`), sous Linux.
#[cfg(target_os = "linux")]
fn memoire_kio(cle: &str) -> Option<u64> {
    let t = std::fs::read_to_string("/proc/self/status").ok()?;
    for l in t.lines() {
        if let Some(v) = l.strip_prefix(cle) {
            return v.split_whitespace().next()?.parse().ok();
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn memoire_kio(_cle: &str) -> Option<u64> {
    None
}

/// CPU consommé (s), mémoire résidente (Kio) et pic de mémoire résidente (Kio).
fn cpu_et_memoire() -> (Option<f64>, Option<u64>, Option<u64>) {
    (
        cpu_processus_s(),
        memoire_kio("VmRSS:"),
        memoire_kio("VmHWM:"),
    )
}

/// Drapeau d'arrêt, mis à vrai par le gestionnaire de signal.
static ARRET: AtomicBool = AtomicBool::new(false);

/// Ctrl-C (SIGINT) et SIGTERM, sans crate supplémentaire.
#[cfg(unix)]
mod signaux {
    use super::ARRET;
    use std::sync::atomic::Ordering;

    extern "C" fn recevoir(_: i32) {
        ARRET.store(true, Ordering::Relaxed);
    }

    extern "C" {
        fn signal(signal: i32, gestionnaire: extern "C" fn(i32)) -> usize;
    }

    /// Installe le gestionnaire : 2 = SIGINT, 15 = SIGTERM (Linux et macOS).
    pub fn installer() {
        // `signal` vient de la bibliothèque C déjà liée par std.
        unsafe {
            signal(2, recevoir);
            signal(15, recevoir);
        }
    }
}

#[cfg(windows)]
mod signaux {
    use super::ARRET;
    use std::sync::atomic::Ordering;

    unsafe extern "system" fn recevoir(_: u32) -> i32 {
        ARRET.store(true, Ordering::Relaxed);
        1
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn SetConsoleCtrlHandler(
            gestionnaire: Option<unsafe extern "system" fn(u32) -> i32>,
            ajouter: i32,
        ) -> i32;
    }

    /// Installe le gestionnaire Ctrl-C de la console Windows.
    pub fn installer() {
        unsafe {
            SetConsoleCtrlHandler(Some(recevoir), 1);
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod signaux {
    pub fn installer() {}
}

struct BilanBoucle {
    ticks: u64,
    duree: Duration,
    /// nombre de fois où le retard dépassait le rattrapage maximal
    sautes: u64,
    /// nombre de ticks abandonnés faute de rattrapage
    ticks_sautes: u64,
}

fn imprimer_journal(session: &mut SessionHote, debut: Instant) {
    for ligne in session.journal.drain(..) {
        println!("[{:>6.1} s] {}", debut.elapsed().as_secs_f64(), ligne);
    }
}

/// Boucle de simulation à horloge monotone : un tick par période `DT`, sommeil jusqu'à
/// l'échéance, rattrapage borné à `MAX_RATTRAPAGE`. Aucune image, aucun `Frame`.
fn boucle(
    g: &mut Game,
    session: &mut SessionHote,
    arret: &AtomicBool,
    duree: Option<Duration>,
) -> BilanBoucle {
    let periode = Duration::from_secs_f64(DT as f64);
    let debut = Instant::now();
    let mut prochain = debut + periode;
    let mut prochain_bilan = debut + Duration::from_secs(5);
    let mut ticks = 0u64;
    let mut sautes = 0u64;
    let mut ticks_sautes = 0u64;
    let fin_demandee = |debut: Instant| duree.is_some_and(|d| debut.elapsed() >= d);
    loop {
        if arret.load(Ordering::Relaxed) || fin_demandee(debut) {
            break;
        }
        let maintenant = Instant::now();
        if maintenant < prochain {
            // sommeil court : un signal d'arrêt est vu en 20 ms au plus
            std::thread::sleep((prochain - maintenant).min(Duration::from_millis(20)));
            continue;
        }
        // rattrapage borné, comme `update_hote`
        let mut n = 0;
        while maintenant >= prochain && n < MAX_RATTRAPAGE {
            session.evenements(g);
            session.tick(g, None, DT, DT, 1.0);
            prochain += periode;
            ticks += 1;
            n += 1;
            if arret.load(Ordering::Relaxed) || fin_demandee(debut) {
                break;
            }
        }
        imprimer_journal(session, debut);
        let apres = Instant::now();
        if apres >= prochain {
            // trop en retard : on abandonne les échéances dépassées (pas de rattrapage sans fin)
            let retard = apres - prochain;
            let sautees = (retard.as_secs_f64() / periode.as_secs_f64()).floor() as u64 + 1;
            ticks_sautes += sautees;
            sautes += 1;
            prochain = apres + periode;
        }
        if apres >= prochain_bilan {
            prochain_bilan += Duration::from_secs(5);
            let r = g.stats.resume();
            let (_, rss, _) = cpu_et_memoire();
            let ecoule = debut.elapsed().as_secs_f64();
            println!(
                "[{:>6.1} s] {:.1} ticks/s · {} ticks · tick moy {:.0} µs (P50 {} µs) · {} actif(s) · {} colonnes · {}",
                ecoule,
                if ecoule > 0.0 {
                    ticks as f64 / ecoule
                } else {
                    0.0
                },
                ticks,
                r.tick_moy_us,
                opt_us(r.tick_p50_us),
                r.joueurs,
                g.world.cols.len(),
                rss.map_or_else(
                    || "mémoire non mesurée".to_string(),
                    |k| format!("{:.1} Mio RSS", k as f64 / 1024.0)
                )
            );
        }
    }
    BilanBoucle {
        ticks,
        duree: debut.elapsed(),
        sautes,
        ticks_sautes,
    }
}

/// Point d'entrée du binaire `fanal-server`. Renvoie le code de sortie du processus.
pub fn executer(args: &[String]) -> i32 {
    match analyser_arguments(args) {
        Ok(None) => {
            println!("{}", usage());
            0
        }
        Err(e) => {
            eprintln!("fanal-server : {e}");
            eprintln!();
            eprintln!("{}", usage());
            2
        }
        Ok(Some(o)) => lancer(&o),
    }
}

fn lancer(o: &OptionsServeur) -> i32 {
    let t0 = Instant::now();
    println!(
        "FANAL {} — serveur dédié (prototype headless)",
        env!("CARGO_PKG_VERSION")
    );
    if !o.creer && !o.graine.is_empty() {
        eprintln!("fanal-server : note — --graine n'est utilisé qu'avec --creer.");
    }
    let (mut g, dossier) = match resoudre_monde(&o.monde) {
        Ok((d, meta)) => {
            if o.creer {
                eprintln!(
                    "fanal-server : le monde « {} » existe déjà ({}). Retirez --creer pour l'ouvrir.",
                    meta.name,
                    d.display()
                );
                return 2;
            }
            let g = Game::open(Some(d.clone()), meta, o.rayon);
            (g, d)
        }
        Err(_) if o.creer => {
            // chemin normal du jeu : `Game::create` crée le dossier dans `save::root()`
            let g = Game::create(&o.monde, &o.graine, false, o.rayon);
            let d = g
                .dir
                .clone()
                .unwrap_or_else(|| save::root().join(slug(&o.monde)));
            (g, d)
        }
        Err(e) => {
            eprintln!("fanal-server : {e}");
            return 2;
        }
    };
    // serveur : aucune géométrie n'est demandée aux ouvriers ; lumière et blocs restent calculés
    g.world.desactiver_maillage();
    let nom_monde = g.meta.name.clone();
    let meta = g.meta.clone();

    let t_charge = Instant::now();
    if !attendre_pret(&mut g, Duration::from_secs(DELAI_CHARGEMENT_S)) {
        eprintln!(
            "fanal-server : le monde n'a pas fini de charger en {DELAI_CHARGEMENT_S} s ({} colonnes).",
            g.world.cols.len()
        );
        return 1;
    }
    let duree_charge = t_charge.elapsed();

    let nom_hote = o
        .nom
        .clone()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| nom_monde.clone());
    let mut session =
        match SessionHote::demarrer_avec(&mut g, o.port, &nom_hote, o.pvp, !o.sans_upnp) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("fanal-server : {e}");
                return 1;
            }
        };
    let port = session.hote.port;
    let adresse = session.hote.adresse.clone();
    let t_pret = t0.elapsed();
    g.stats.reinitialiser();
    let (_, rss_initial, _) = cpu_et_memoire();

    println!();
    println!("Monde : « {nom_monde} » — {}", dossier.display());
    println!(
        "Graine : {} · créatif : {} · PVP : {}",
        meta.seed,
        if meta.creative { "oui" } else { "non" },
        if o.pvp { "activé" } else { "désactivé" }
    );
    println!(
        "Chargement du monde : {:.0} ms · {} colonnes chargées · maillage désactivé",
        duree_charge.as_secs_f64() * 1000.0,
        g.world.cols.len()
    );
    println!(
        "Écoute : TCP + UDP sur le port {port} — adresse locale {adresse} (protocole {VERSION_PROTOCOLE}, {MAX_JOUEURS} joueurs au maximum)"
    );
    println!(
        "Cadence : 120 ticks/s (pas fixe 1/120 s, horloge monotone) · instantanés 30 Hz · sauvegarde auto 60 s"
    );
    println!(
        "Rendu : désactivé (ni fenêtre, ni Renderer, ni audio, ni maillage) · UPnP : {}",
        if o.sans_upnp {
            "désactivé"
        } else if port == 0 {
            "sans objet (port 0)"
        } else {
            "activé"
        }
    );
    println!(
        "Démarrage complet : {:.0} ms",
        t_pret.as_secs_f64() * 1000.0
    );
    println!(
        "Arrêt : Ctrl-C{}",
        o.duree
            .map(|d| format!(" · durée limitée à {d} s"))
            .unwrap_or_default()
    );
    println!();

    ARRET.store(false, Ordering::Relaxed);
    signaux::installer();
    let duree = o.duree.map(|s| Duration::from_secs_f64(s as f64));
    let bilan = boucle(&mut g, &mut session, &ARRET, duree);
    let raison = if ARRET.load(Ordering::Relaxed) {
        "signal d'arrêt (Ctrl-C / SIGTERM)"
    } else {
        "durée demandée atteinte"
    };
    let reseau = session.hote.stats.resume();
    let t_arret = Instant::now();
    session.arreter(&mut g);
    let duree_arret = t_arret.elapsed();
    let r = g.stats.resume();
    let (cpu, rss_final, rss_max) = cpu_et_memoire();
    let tps_boucle = if bilan.duree.as_secs_f64() > 0.0 {
        bilan.ticks as f64 / bilan.duree.as_secs_f64()
    } else {
        0.0
    };

    println!("Arrêt : {raison}.");
    println!("Bilan du serveur :");
    println!(
        "- Boucle : {} ticks en {:.2} s · {:.1} ticks/s · {} rattrapage(s) abandonné(s) ({} tick(s) sauté(s))",
        bilan.ticks,
        bilan.duree.as_secs_f64(),
        tps_boucle,
        bilan.sautes,
        bilan.ticks_sautes
    );
    println!(
        "- Tick d'hôte (simulation + réseau) : moy {:.1} µs · P50 {} µs · P95 {} µs · P99 {} µs · max {} µs",
        r.tick_moy_us,
        opt_us(r.tick_p50_us),
        opt_us(r.tick_p95_us),
        opt_us(r.tick_p99_us),
        r.tick_max_us
    );
    println!(
        "- Pas fixes : {} · {:.1} pas/s · moy {:.1} µs",
        r.pas_nb, r.pas_par_seconde, r.pas_moy_us
    );
    println!(
        "- Instantanés : {} construits · moy {:.1} µs · max {} µs",
        r.etat_nb, r.etat_moy_us, r.etat_max_us
    );
    println!(
        "- Sauvegarde et arrêt : {:.1} ms · {} sauvegarde(s) · moy {:.1} ms · max {:.1} ms",
        duree_arret.as_secs_f64() * 1000.0,
        r.sauvegarde_nb,
        r.sauvegarde_moy_us / 1000.0,
        r.sauvegarde_max_us as f64 / 1000.0
    );
    println!(
        "- Réseau : {} joueur(s) connecté(s) · {} message(s) envoyé(s) · {} reçu(s) · TCP {} o env. / {} o reç. · UDP {} o env. / {} o reç.",
        reseau.joueurs_connectes,
        reseau.msg_envoyes,
        reseau.msg_recus,
        reseau.tcp_envoyes,
        reseau.tcp_recus,
        reseau.udp_envoyes,
        reseau.udp_recus
    );
    println!(
        "- Monde : {} colonnes chargées · {} colonne(s) maillée(s) · registre : {} position(s) modifiée(s) ({} octets)",
        g.world.cols.len(),
        g.world.meshes.len(),
        g.world.diff_entrees(),
        g.world.diff_octets()
    );
    println!(
        "- Dépendances graphiques initialisées : Renderer {} instance(s), {} moteur(s) · audio {} sortie(s) · fenêtre {} boucle(s)",
        render::instances_creees(),
        render::moteurs_crees(),
        audio::sorties_ouvertes(),
        lancement::fenetres_creees()
    );
    match (cpu, rss_max.or(rss_final)) {
        (Some(c), Some(m)) => {
            println!(
                "- Processus : CPU {:.2} s · mémoire résidente max {:.1} Mio (initiale {:.1} Mio)",
                c,
                m as f64 / 1024.0,
                rss_initial.unwrap_or(0) as f64 / 1024.0
            );
        }
        (Some(c), None) => println!("- Processus : CPU {:.2} s", c),
        (None, Some(m)) => println!(
            "- Processus : mémoire résidente max {:.1} Mio",
            m as f64 / 1024.0
        ),
        (None, None) => println!("- Processus : CPU et mémoire non mesurés sur cette plateforme"),
    }
    if g.derniere_sauvegarde_ok {
        println!("- Monde sauvegardé : {}", dossier.display());
        0
    } else {
        println!("- Sauvegarde en échec : {}", dossier.display());
        eprintln!(
            "fanal-server : échec de la sauvegarde du monde {} (voir les messages ci-dessus et plantage.log).",
            dossier.display()
        );
        1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn options_par_defaut_et_analyse() {
        let o = analyser_arguments(&args(&[
            "--monde",
            "Monde",
            "--port",
            "9000",
            "--sans-upnp",
            "--pvp",
            "off",
            "--rayon",
            "4",
            "--duree",
            "2.5",
            "--nom",
            "Salon",
        ]))
        .unwrap()
        .unwrap();
        assert_eq!(o.monde, "Monde");
        assert_eq!(o.port, 9000);
        assert!(o.sans_upnp);
        assert!(!o.pvp);
        assert_eq!(o.rayon, 4);
        assert_eq!(o.duree, Some(2.5));
        assert_eq!(o.nom.as_deref(), Some("Salon"));
        assert!(!o.creer);
        let d = analyser_arguments(&args(&["--monde", "M"]))
            .unwrap()
            .unwrap();
        assert_eq!(d.port, PORT_DEFAUT);
        assert_eq!(d.rayon, RAYON_DEFAUT);
        assert!(d.pvp);
        assert!(!d.creer);
        assert!(!d.sans_upnp);
        assert_eq!(d.duree, None);
        assert_eq!(d.nom, None);
    }

    #[test]
    fn options_aide_et_erreurs() {
        assert!(analyser_arguments(&args(&["--aide"])).unwrap().is_none());
        assert!(analyser_arguments(&args(&["-h"])).unwrap().is_none());
        let mauvais: Vec<Vec<&str>> = vec![
            vec![],
            vec!["--monde"],
            vec!["--port", "7777"],
            vec!["--monde", "M", "--port", "abc"],
            vec!["--monde", "M", "--port", "70000"],
            vec!["--monde", "M", "--rayon", "1"],
            vec!["--monde", "M", "--rayon", "19"],
            vec!["--monde", "M", "--duree", "0"],
            vec!["--monde", "M", "--duree", "beaucoup"],
            vec!["--monde", "M", "--pvp", "peut-etre"],
            vec!["--monde", "M", "--inconnue"],
            vec!["--monde", ""],
        ];
        for m in mauvais {
            assert!(analyser_arguments(&args(&m)).is_err(), "{m:?}");
        }
    }

    #[test]
    fn monde_introuvable_est_refuse() {
        let nom = format!("monde-absent-fanal-p3-{}", std::process::id());
        let e = match resoudre_monde(&nom) {
            Ok(_) => panic!("un monde absent ne doit pas être trouvé"),
            Err(e) => e,
        };
        assert!(e.contains("Monde introuvable"), "{e}");
        assert!(e.contains(&nom), "{e}");
    }

    #[test]
    fn monde_par_dossier_est_lu() {
        let d = std::env::temp_dir().join(format!("fanal-serveur-unitaire-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let meta = Meta {
            name: "Dossier test".into(),
            seed: 42,
            ..Default::default()
        };
        std::fs::write(d.join("monde.json"), serde_json::to_vec(&meta).unwrap()).unwrap();
        let (chemin, lu) = resoudre_monde(d.to_str().unwrap()).expect("monde par dossier");
        assert_eq!(chemin, d);
        assert_eq!(lu.name, "Dossier test");
        assert_eq!(lu.seed, 42);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn monde_sans_maillage_charge_sans_produire_de_geometrie() {
        let meta = Meta {
            seed: 7,
            fresh: false,
            pos: [8.0, 100.0, 8.0],
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 2);
        g.world.desactiver_maillage();
        assert!(!g.world.maillage);
        assert!(
            attendre_pret(&mut g, Duration::from_secs(30)),
            "monde non chargé dans le délai"
        );
        g.role = crate::reseau::RoleJeu::Hote;
        for _ in 0..20 {
            g.update_hote(None, DT, 1.0, &[]);
        }
        assert!(
            g.ready,
            "la simulation démarre malgré le maillage désactivé"
        );
        assert!(g.world.loaded(8, 8), "colonne du joueur prête (Lit)");
        assert!(
            g.world.cols.len() >= 9,
            "colonnes chargées : {}",
            g.world.cols.len()
        );
        assert_eq!(g.world.meshes.len(), 0, "aucun maillage produit");
        assert_eq!(g.world.far.len(), 0, "aucune tuile lointaine produite");
        assert_eq!(g.world.new_tints.len(), 0);
        assert_eq!(g.world.unloaded.len(), 0);
        assert_eq!(g.world.inflight[2], 0, "aucun maillage en vol");
        assert_eq!(g.world.inflight[3], 0, "aucune tuile lointaine en vol");
        // la lumière et les blocs restent disponibles pour la simulation
        let y = g.pl.pos.y.floor() as i32;
        let _ = g.world.get(8, y, 8);
        assert!(g.world.light(8, y, 8) != 0);
    }
}
