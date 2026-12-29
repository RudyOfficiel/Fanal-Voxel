//! Bancs de performance P2 du multijoueur, sans GPU ni fenêtre (fonctionnalité `robot`).
//!
//! Lancement : `cargo run --release --locked --features robot -- --bench`
//! (ajouter `--rapide` pour un échantillon réduit de vérification).
//!
//! Les états `EtatReseau` des bancs A à D sont synthétiques et reproductibles : leur
//! contenu est décrit dans `docs/PERFORMANCES-MULTIJOUEUR.md`. Les bancs D (partie
//! `etat_reseau`), E, sauvegarde et F utilisent une vraie `Game` sans jamais appeler
//! `Game::frame` ni créer de `Renderer`.
use crate::blocks::{Snd, ROCHE, TERRE};
use crate::entree_simulation::EntreeSimulation;
use crate::game::{Game, Meta};
use crate::gen::{seed_from, CS, H};
use crate::items::{self, Stack};
use crate::mobs;
use crate::player::DT;
use crate::reseau::{
    instantane_plus_recent, BarqueReseau, ConteneurReseau, DardReseau, DropReseau, EntreeJoueur,
    EtatJoueur, EtatReseau, EvtHote, EvtInvite, Hote, Invite, LeviReseau, MessageHote, MobReseau,
    NefReseau, PanneauReseau, RoleJeu, VERSION_PROTOCOLE,
};
use crate::stats::ResumeReseau;
use crate::survie::{Drop, Furnace, Sfx};
use glam::{DVec3, Vec3};
use std::hint::black_box;
use std::time::{Duration, Instant};

/// Paramètres expérimentaux des scénarios (pas des garanties de capacité).
const JOUEURS: [usize; 7] = [1, 2, 4, 8, 16, 32, 64];

pub fn run(args: &[String]) -> i32 {
    let rapide = args.iter().any(|a| a == "--rapide");
    println!("# Bancs P2 — FANAL multijoueur (sans GPU)");
    println!();
    println!(
        "- Profil Cargo : {}",
        if cfg!(debug_assertions) {
            "debug (non représentatif ; lancer avec --release)"
        } else {
            "release"
        }
    );
    println!(
        "- Processeurs disponibles : {}",
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    if let Some(cpu) = ligne_fichier("/proc/cpuinfo", "model name") {
        println!("- Processeur : {cpu}");
    }
    if let Some(mem) = ligne_fichier("/proc/meminfo", "MemTotal") {
        println!("- Mémoire : {mem}");
    }
    println!(
        "- Mode : {}",
        if rapide {
            "rapide (échantillon réduit)"
        } else {
            "complet"
        }
    );
    println!();
    println!(
        "Les états `EtatReseau` des bancs A, B, C et de la ventilation sont synthétiques. \
         Les bancs D (`etat_reseau`, blocs modifiés), E, sauvegarde et F utilisent une vraie `Game` sans rendu."
    );
    println!();
    banc_serialisation(rapide);
    banc_filtrage(rapide);
    banc_construction(rapide);
    banc_simulation(rapide);
    banc_sauvegarde(rapide);
    banc_reseau(rapide);
    0
}

fn ligne_fichier(chemin: &str, cle: &str) -> Option<String> {
    let texte = std::fs::read_to_string(chemin).ok()?;
    texte.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        (k.trim() == cle).then(|| v.trim().to_string())
    })
}

/// Résumé d'une série de durées, en microsecondes (ou en millisecondes selon l'appelant).
#[derive(Clone, Copy)]
struct Stat {
    min: f64,
    moy: f64,
    p50: f64,
    p95: f64,
    p99: f64,
    max: f64,
}

fn resumer(v: &mut [f64]) -> Stat {
    if v.is_empty() {
        return Stat {
            min: 0.0,
            moy: 0.0,
            p50: 0.0,
            p95: 0.0,
            p99: 0.0,
            max: 0.0,
        };
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    let q = |p: f64| -> f64 {
        v[((n as f64 * p).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1)]
    };
    Stat {
        min: v[0],
        moy: v.iter().sum::<f64>() / n as f64,
        p50: q(0.50),
        p95: q(0.95),
        p99: q(0.99),
        max: v[n - 1],
    }
}

/// Mesure `iters` appels de `f` (en µs), après un échauffement de 10 %.
fn mesurer(iters: usize, mut f: impl FnMut()) -> Stat {
    for _ in 0..(iters / 10).max(2) {
        f();
    }
    let mut v = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        f();
        v.push(t.elapsed().as_nanos() as f64 / 1000.0);
    }
    resumer(&mut v)
}

// ---------------------------------------------------------------------------
// États synthétiques (bancs A, B, ventilation des tailles)
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Remplissage {
    /// Inventaire vide (36 cases vides).
    Vide,
    /// 20 piles de 16 objets, les 16 autres cases vides.
    Moyen,
    /// 36 piles pleines (quantité maximale de chaque objet).
    Plein,
}

fn ids_objets() -> Vec<u16> {
    let mut v = vec![
        items::BAIES,
        items::HOUILLE,
        items::FIBRE,
        items::L_CUIVRE,
        items::PAIN,
        items::L_FER,
        items::GRAINES,
        items::EPI,
        items::POISSON_C,
        items::SOUPE,
        items::VIANDE,
        items::GIGOT,
        items::ECLAT,
        items::ENCRE,
        items::POISSON,
        items::LUEUR,
        items::BATON,
        items::CUIVRE_BRUT,
        items::FER_BRUT,
    ];
    for tier in 0..5 {
        for kind in 0..4 {
            v.push(items::tool_id(tier, kind));
        }
    }
    for b in [
        crate::blocks::PL_AUBIER,
        crate::blocks::TERRE,
        crate::blocks::ROCHE,
        crate::blocks::HERBE,
        crate::blocks::VERRE,
        crate::blocks::LANTERNE,
        crate::blocks::TORCHE,
    ] {
        v.push(b as u16);
    }
    v
}

fn inventaire(niveau: Remplissage, graine: usize) -> Vec<Stack> {
    let objets = ids_objets();
    let mut inv = vec![Stack::default(); 36];
    let (remplis, qte) = match niveau {
        Remplissage::Vide => (0usize, 0u16),
        Remplissage::Moyen => (20, 16),
        Remplissage::Plein => (36, 0),
    };
    for (i, case) in inv.iter_mut().enumerate().take(remplis) {
        let id = objets[(i + graine * 7) % objets.len()];
        let max = items::max_stack(id);
        let n = if qte == 0 { max } else { qte.min(max) };
        *case = Stack::new(id, n);
        assert!(
            items::assainir_pile(case).is_some(),
            "objet ou pile invalide dans le banc : {id} × {n}"
        );
    }
    inv
}

fn etat_joueur(i: usize, niveau: Remplissage) -> EtatJoueur {
    let inv = inventaire(niveau, i);
    let sel = i % 9;
    let x = (i % 8) as f64 * 2.0 - 7.0;
    let z = (i / 8) as f64 * 2.0 - 7.0;
    EtatJoueur {
        open: PanneauReseau::Aucun,
        seq_invite: i as u32,
        id: i as u8,
        pos: [x, 71.0, z],
        prev: [x - 0.02, 71.0, z + 0.01],
        yaw: i as f32 * 0.3,
        pitch: 0.1,
        sel: sel as u8,
        hp: 20.0,
        food: 18.0,
        air: 10.0,
        lit: true,
        tenue: inv[sel].id,
        inv,
        equipped: [Stack::new(items::MANTEAU_F, 1), Stack::new(items::FANAL, 1)],
        swing: 0.0,
        sneak: 0.0,
        bord: None,
        mort: String::new(),
    }
}

/// Volumes « représentatifs » des listes globales d'un instantané (milieu de partie).
fn phares_synth() -> Vec<[i32; 3]> {
    (0..12)
        .map(|i| [i * 96 - 500, 70, (i % 4) * 80 - 120])
        .collect()
}
fn mobs_synth() -> Vec<MobReseau> {
    (0..64)
        .map(|i| {
            let a = i as f64 * 0.7;
            MobReseau {
                k: [
                    mobs::MOUTELLE,
                    mobs::ECHASSIER,
                    mobs::LAMPYRE,
                    mobs::RODEUR,
                    mobs::VEILLEUR,
                ][i % 5],
                var: (i % 3) as u8,
                p: [a.cos() * 24.0, 70.0, a.sin() * 24.0],
                yaw: i as f32 * 0.2,
                hp: 12.0,
                tame: i % 4 == 0,
                seed: 0.25,
                st: (i % 5) as u8,
                st_t: 0.3,
                age: 40.0,
                walk: 0.6,
                amp: 0.4,
                hurt: 0.0,
                dead: 0.0,
                size: 1.0,
                wet: false,
                ground: true,
                home: [0, 70, 0],
            }
        })
        .collect()
}
fn drops_synth() -> Vec<DropReseau> {
    (0..96)
        .map(|i| {
            let a = i as f64 * 0.9;
            let r = 8.0 + (i % 5) as f64 * 3.0;
            DropReseau {
                p: [a.cos() * r, 70.0, a.sin() * r],
                s: Stack::new(items::BAIES, 1 + (i % 8) as u16),
                age: 2.0,
            }
        })
        .collect()
}
fn chantiers_synth() -> Vec<([i32; 3], u32, f64)> {
    (0..4)
        .map(|i| ([i * 30, 70, -i * 20], (i as u32) * 3, 12.5))
        .collect()
}
fn habites_synth() -> Vec<[i32; 3]> {
    (0..6).map(|i| [i * 40 - 100, 70, i * 25 - 60]).collect()
}
fn troc_synth() -> Vec<([i32; 3], u8, u8, u32, u8)> {
    (0..4)
        .map(|i| ([i * 30, 70, 10], (i % 4) as u8, 1, 3, 2))
        .collect()
}
fn optiques_synth() -> Vec<[i32; 3]> {
    (0..8).map(|i| [i * 12, 71, i * 7]).collect()
}
fn aubes_synth() -> Vec<[i32; 3]> {
    (0..3).map(|i| [i * 50, 72, 0]).collect()
}
fn cadres_synth() -> Vec<([i32; 3], String)> {
    (0..3)
        .map(|i| ([i * 4, 71, 6], format!("photo_{i}.png")))
        .collect()
}
fn lieux_synth() -> Vec<([i32; 3], u8)> {
    (0..16)
        .map(|i| ([i * 50 - 300, 70, i * 20 - 150], (i % 5) as u8))
        .collect()
}

/// Remplit les listes globales du profil représentatif (hors joueurs).
fn remplir_globales(e: &mut EtatReseau) {
    e.temps = 0.42;
    e.phares = phares_synth();
    e.mobs = mobs_synth();
    e.nefs = vec![
        NefReseau {
            pos: [30.0, 60.0, 20.0],
            prev: [30.1, 60.0, 20.0],
            turn: 0.1,
        },
        NefReseau {
            pos: [-40.0, 80.0, 55.0],
            prev: [-40.0, 80.0, 55.1],
            turn: -0.2,
        },
    ];
    e.conteneurs = vec![
        ConteneurReseau {
            pos: [4, 71, 6],
            coffre: Some(inventaire(Remplissage::Moyen, 3)),
            fourneau: None,
        },
        ConteneurReseau {
            pos: [-3, 71, 9],
            coffre: None,
            fourneau: Some(Furnace {
                s: [
                    Stack::new(items::CUIVRE_BRUT, 5),
                    Stack::new(items::HOUILLE, 3),
                    Stack::default(),
                ],
                burn: 400.0,
                burn_max: 500.0,
                cook: 2.0,
            }),
        },
    ];
    e.chantiers = chantiers_synth();
    e.habites = habites_synth();
    e.troc = troc_synth();
    e.goals = 0xFFFF;
    e.flags = 0x0F0F;
    e.optiques = optiques_synth();
    e.aubes = aubes_synth();
    e.drops = drops_synth();
    e.barques = vec![BarqueReseau {
        p: [12.0, 62.0, 8.0],
        yaw: 0.4,
        v: [0.0; 3],
        ram: [0.0; 2],
        amp: [0.1, 0.2],
        flot: true,
        houle: 0.2,
    }];
    e.levi = Some(LeviReseau {
        p: [120.0, 50.0, -80.0],
        vel: [0.1, 0.0, 0.2],
        path: (0..24)
            .map(|i| [120.0 - i as f64 * 1.5, 50.0, -80.0])
            .collect(),
        st: 2,
        t: 0.4,
        jaw: 0.1,
        flash: [0.0; 5],
        gone: 0,
        turn: 0.05,
        age: 300.0,
    });
    e.levi_vies = [100.0; 5];
    e.dards = (0..4)
        .map(|i| DardReseau {
            p: [i as f64 * 3.0, 72.0, 4.0],
            v: [0.0, 1.0, 2.0],
        })
        .collect();
    e.celestes = (0..3)
        .map(|i| ([i as f64 * 10.0, 95.0, 5.0], 12.0, 0.8))
        .collect();
    e.cadres = cadres_synth();
    e.equerres = (0..4).map(|i| [i * 5, 71, -6]).collect();
    e.braises = (0..3).map(|i| ([i * 6, 71, 2], 0.7)).collect();
    e.lieux = lieux_synth();
    e.sons = vec![
        (Sfx::Step(Snd::Stone), Some([1.0, 70.0, 2.0]), 0.6),
        (Sfx::Dig(Snd::Wood), Some([2.0, 70.0, 3.0]), 0.7),
        (Sfx::Break(Snd::Grass), Some([3.0, 70.0, 4.0]), 0.8),
        (Sfx::Place(Snd::Stone), None, 0.5),
        (Sfx::Craft, None, 0.4),
        (Sfx::Hit, Some([4.0, 70.0, 5.0]), 0.9),
    ];
}

fn etat_synthetique(n: usize, remplissage: Remplissage, listes: bool) -> EtatReseau {
    let mut e = EtatReseau {
        tick: 12345,
        joueurs: (0..n).map(|i| etat_joueur(i, remplissage)).collect(),
        ..Default::default()
    };
    if listes {
        remplir_globales(&mut e);
    }
    e
}

// ---------------------------------------------------------------------------
// Bancs A et B : sérialisation et désérialisation
// ---------------------------------------------------------------------------

fn banc_serialisation(rapide: bool) {
    let iters = if rapide { 20 } else { 200 };
    let profils = [
        ("joueurs vides", Remplissage::Vide, false),
        ("représentatif", Remplissage::Moyen, true),
        ("rempli", Remplissage::Plein, true),
    ];
    println!("## Banc A — sérialisation complète (`serde_json::to_vec(&EtatReseau)`, JSON)");
    println!();
    println!("| Profil | Joueurs | Octets JSON | Kio | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs | Mo/s |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    let mut tailles_repr: Vec<(usize, usize)> = vec![];
    for &n in &JOUEURS {
        for &(nom, remplissage, listes) in &profils {
            let etat = etat_synthetique(n, remplissage, listes);
            let mut taille = 0usize;
            let s = mesurer(iters, || {
                let octets = serde_json::to_vec(black_box(&etat)).unwrap();
                taille = octets.len();
                black_box(octets.len());
            });
            println!(
                "| {nom} | {n} | {taille} | {:.1} | {iters} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.0} |",
                taille as f64 / 1024.0,
                s.moy,
                s.p50,
                s.p95,
                s.p99,
                s.max,
                taille as f64 / s.moy
            );
            if nom == "représentatif" {
                tailles_repr.push((n, taille));
            }
        }
    }
    println!();
    println!("Débit montant par invité **calculé** à partir des tailles mesurées (profil représentatif), en Kio/s :");
    println!();
    println!("| Joueurs | Taille (octets) | 10 Hz | 20 Hz | 30 Hz | 60 Hz |");
    println!("|---:|---:|---:|---:|---:|---:|");
    for &(n, taille) in &tailles_repr {
        let par_hz = |hz: f64| taille as f64 * hz / 1024.0;
        println!(
            "| {n} | {taille} | {:.1} | {:.1} | {:.1} | {:.1} |",
            par_hz(10.0),
            par_hz(20.0),
            par_hz(30.0),
            par_hz(60.0)
        );
    }
    println!();
    println!("## Banc B — désérialisation complète (`serde_json::from_slice::<EtatReseau>`)");
    println!();
    println!("| Profil | Joueurs | Octets JSON | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs | Mo/s |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    for &n in &JOUEURS {
        for &(nom, remplissage, listes) in &profils {
            let etat = etat_synthetique(n, remplissage, listes);
            let octets = serde_json::to_vec(&etat).unwrap();
            // contrôle avant mesure : le contenu relu est complet
            let relu: EtatReseau = serde_json::from_slice(&octets).unwrap();
            assert_eq!(relu.joueurs.len(), n);
            assert_eq!(relu.mobs.len(), etat.mobs.len());
            assert_eq!(relu.drops.len(), etat.drops.len());
            let s = mesurer(iters, || {
                let relu: EtatReseau =
                    serde_json::from_slice(black_box(octets.as_slice())).unwrap();
                black_box(relu.joueurs.len());
            });
            println!(
                "| {nom} | {n} | {} | {iters} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.0} |",
                octets.len(),
                s.moy,
                s.p50,
                s.p95,
                s.p99,
                s.max,
                octets.len() as f64 / s.moy
            );
        }
    }
    println!();
    println!("Contrôle : chaque état relu a le bon nombre de joueurs, de créatures et d'objets au sol (vérifié avant la mesure).");
    println!();
}

// ---------------------------------------------------------------------------
// Banc C : filtrage des instantanés
// ---------------------------------------------------------------------------

fn banc_filtrage(rapide: bool) {
    const N: usize = 20_000;
    let passes = if rapide { 5 } else { 50 };
    let appels = (N * passes) as u64;
    println!("## Banc C — filtrage des instantanés (`instantane_plus_recent`)");
    println!();
    println!("| Cas | Appels | Acceptés | Durée totale | ns / appel |");
    println!("|---|---:|---:|---:|---:|");

    // 1) dans l'ordre : ticks croissants, tous acceptés
    let mut dernier: Option<u32> = None;
    let mut acceptes = 0u64;
    let t = Instant::now();
    let mut tick = 0u32;
    for _ in 0..passes {
        for _ in 0..N {
            if instantane_plus_recent(&mut dernier, tick) {
                acceptes += 1;
            }
            tick = tick.wrapping_add(1);
        }
    }
    let duree = t.elapsed();
    black_box(acceptes);
    imprimer_ligne_filtre("ordre", appels, acceptes, duree);

    // 2) désordonnés : chaque fenêtre de N ticks est mélangée (LCG déterministe)
    let mut ordre: Vec<u32> = (0..N as u32).collect();
    let mut graine: u64 = 0x9E37_79B9_7F4A_7C15;
    for i in (1..N).rev() {
        graine = graine
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = ((graine >> 33) as usize) % (i + 1);
        ordre.swap(i, j);
    }
    let mut dernier: Option<u32> = None;
    let mut acceptes = 0u64;
    let t = Instant::now();
    for p in 0..passes {
        let base = (p * N) as u32;
        for &x in &ordre {
            if instantane_plus_recent(&mut dernier, x.wrapping_add(base)) {
                acceptes += 1;
            }
        }
    }
    let duree = t.elapsed();
    black_box(acceptes);
    imprimer_ligne_filtre("désordonnés", appels, acceptes, duree);

    // 3) doublons : chaque tick est présenté deux fois de suite
    let mut dernier: Option<u32> = None;
    let mut acceptes = 0u64;
    let t = Instant::now();
    let mut tick = 0u32;
    for _ in 0..passes {
        for _ in 0..N {
            if instantane_plus_recent(&mut dernier, tick) {
                acceptes += 1;
            }
            if instantane_plus_recent(&mut dernier, tick) {
                acceptes += 1;
            }
            tick = tick.wrapping_add(1);
        }
    }
    let duree = t.elapsed();
    black_box(acceptes);
    imprimer_ligne_filtre(
        "doublons (chaque tick deux fois)",
        appels * 2,
        acceptes,
        duree,
    );

    // 4) passage de u32::MAX à 0 : ticks croissants à travers le bouclage
    let mut dernier: Option<u32> = Some(u32::MAX - 2);
    let mut acceptes = 0u64;
    let t = Instant::now();
    let mut tick = u32::MAX - 1;
    for _ in 0..(appels as usize) {
        if instantane_plus_recent(&mut dernier, tick) {
            acceptes += 1;
        }
        tick = tick.wrapping_add(1);
    }
    let duree = t.elapsed();
    black_box(acceptes);
    imprimer_ligne_filtre("passage u32::MAX → 0", appels, acceptes, duree);
    println!();
}

fn imprimer_ligne_filtre(cas: &str, appels: u64, acceptes: u64, duree: Duration) {
    let ns = duree.as_nanos() as f64 / appels as f64;
    println!(
        "| {cas} | {appels} | {acceptes} | {:.2} ms | {ns:.2} |",
        duree.as_secs_f64() * 1000.0
    );
}

// ---------------------------------------------------------------------------
// Banc D : construction des instantanés
// ---------------------------------------------------------------------------

/// Créatures, objets au sol et listes globales dans une vraie `Game` (sans rendu).
fn remplir_entites_reelles(g: &mut Game) {
    let base = g.joueurs[0].pl.pos;
    for i in 0..64 {
        let a = i as f64 * 0.61;
        let r = 10.0 + (i % 8) as f64 * 4.0;
        let p = base + DVec3::new(a.cos() * r, 0.0, a.sin() * r);
        let k = [
            mobs::MOUTELLE,
            mobs::ECHASSIER,
            mobs::LAMPYRE,
            mobs::RODEUR,
            mobs::VEILLEUR,
        ][i % 5];
        g.spawn(k, p);
    }
    for i in 0..96 {
        let a = i as f64 * 0.47;
        let r = 4.0 + (i % 6) as f64 * 3.0;
        g.drops.push(Drop {
            p: [base.x + a.cos() * r, base.y + 0.2, base.z + a.sin() * r],
            v: Vec3::ZERO,
            s: Stack::new(items::BAIES, 1 + (i % 8) as u16),
            age: 2.0,
        });
    }
    // mêmes volumes que le profil synthétique représentatif
    g.meta.phares = phares_synth();
    g.meta.chantiers = chantiers_synth();
    g.meta.habites = habites_synth();
    g.meta.troc = troc_synth();
    g.meta.optiques = optiques_synth();
    g.meta.aubes = aubes_synth();
    g.meta.cadres = cadres_synth();
    g.meta.lieux = lieux_synth();
    g.meta.equerres = (0..4).map(|i| [i * 5, 71, -6]).collect();
    g.meta.braises = (0..3).map(|i| ([i * 6, 71, 2], 0.7)).collect();
}

fn banc_construction(rapide: bool) {
    let iters = if rapide { 40 } else { 200 };
    println!("## Banc D — construction réelle d'un instantané (`Game::etat_reseau`, sans rendu)");
    println!();
    println!("Monde réel : graine « fanal-banc-p2 », rayon 2, aucun appel à `Game::frame`.");
    println!("Joueurs ajoutés par `assurer_joueur` (1,4 bloc d'écart entre deux joueurs).");
    println!();
    for (titre, avec_entites) in [
        (
            "sans créature, sans objet au sol, sans liste globale",
            false,
        ),
        (
            "avec 64 créatures, 96 objets au sol et listes globales",
            true,
        ),
    ] {
        // partie neuve pour chaque tableau : mêmes conditions de départ
        let meta = Meta {
            seed: seed_from("fanal-banc-p2"),
            fresh: true,
            ..Default::default()
        };
        let mut g = Game::open(None, meta, 2);
        if avec_entites {
            remplir_entites_reelles(&mut g);
        }
        println!("### {titre}");
        println!();
        println!("| Joueurs demandés | Joueurs émis | Créatures émises | Objets émis | Octets JSON | Itérations | Moy µs | P50 µs | P95 µs | P99 µs | Max µs |");
        println!("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
        for &n in &JOUEURS {
            for id in 0..n {
                g.assurer_joueur(id);
            }
            let s = mesurer(iters, || {
                let e = g.etat_reseau();
                black_box(e.joueurs.len());
            });
            // relevé du dernier état hors mesure (ne fausse pas le temps de construction)
            let e = g.etat_reseau();
            let octets = serde_json::to_vec(&e).map(|v| v.len()).unwrap_or(0);
            println!(
                "| {n} | {} | {} | {} | {octets} | {iters} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
                e.joueurs.len(),
                e.mobs.len(),
                e.drops.len(),
                s.moy,
                s.p50,
                s.p95,
                s.p99,
                s.max
            );
        }
        println!();
    }
    banc_blocs_modifies(rapide);
    ventilation_composants();
}

struct LigneBlocs {
    cas: String,
    colonnes: usize,
    blocs: usize,
    prep_ms: f64,
    anc: Stat,
    reg: Stat,
    emises: usize,
    bienvenue: usize,
    ser_bienvenue: Stat,
    entrees: usize,
    memoire: usize,
}

/// Mesure un cas du banc des blocs modifiés : cohérence, ancienne méthode, registre,
/// taille et sérialisation de `Bienvenue`, mémoire du registre.
fn ligne_blocs(
    g: &mut Game,
    cas: String,
    colonnes: usize,
    blocs: usize,
    prep_ms: f64,
    it_anc: usize,
    it_reg: usize,
    it_bw: usize,
) -> LigneBlocs {
    let nouveau = g.blocs_modifies();
    let reference = g.blocs_modifies_reference();
    assert!(
        nouveau.len() == reference.len()
            && nouveau
                .iter()
                .zip(&reference)
                .all(|(a, b)| a.x == b.x && a.y == b.y && a.z == b.z && a.s == b.s),
        "le registre et la référence diffèrent ({cas})"
    );
    let emises = nouveau.len();
    black_box(reference.len());
    drop(nouveau);
    drop(reference);
    let anc = mesurer(it_anc, || {
        let m = g.blocs_modifies_reference();
        black_box(m.len());
    });
    let reg = mesurer(it_reg, || {
        let m = g.blocs_modifies();
        black_box(m.len());
    });
    let modifs = g.blocs_modifies();
    let msg = MessageHote::Bienvenue {
        id: 1,
        meta: Box::new(g.meta.clone()),
        modifs,
        temps: g.time,
        proto: VERSION_PROTOCOLE,
    };
    let mut taille = 0usize;
    let ser_bienvenue = mesurer(it_bw, || {
        let octets = serde_json::to_vec(black_box(&msg)).unwrap();
        taille = octets.len();
        black_box(octets.len());
    });
    LigneBlocs {
        cas,
        colonnes,
        blocs,
        prep_ms,
        anc,
        reg,
        emises,
        bienvenue: taille,
        ser_bienvenue,
        entrees: g.world.diff_entrees(),
        memoire: g.world.diff_octets(),
    }
}

fn banc_blocs_modifies(rapide: bool) {
    let it_anc = if rapide { 3 } else { 10 };
    let it_reg = if rapide { 20 } else { 500 };
    let it_bw = if rapide { 2 } else { 5 };
    println!(
        "### Accueil d'un invité : blocs modifiés — ancienne méthode contre registre par colonne"
    );
    println!();
    println!(
        "Méthode : monde réel (rayon 2), attendu prêt (`ready_radius > rayon`, aucun ouvrier actif). \
         L'ancienne méthode (`blocs_modifies_reference`, balayage complet + `gen.column`) et le registre \
         (`blocs_modifies`) mesurent la même partie, dans cet ordre, après échauffement (10 %, au moins 2 appels). \
         Itérations mesurées : ancienne {it_anc}, registre {it_reg}. La préparation (`World::set`) est chronométrée \
         à part et n'entre pas dans les temps. « Gain P50 » = P50 ancienne / P50 registre (calculé)."
    );
    println!();
    let mut lignes: Vec<LigneBlocs> = Vec::new();

    let meta = Meta {
        seed: seed_from("fanal-banc-blocs"),
        fresh: true,
        ..Default::default()
    };
    let mut g = Game::open(None, meta, 2);
    if !attendre_monde(&mut g, Duration::from_secs(60)) {
        println!("(monde non chargé : banc des blocs ignoré)");
        println!();
        return;
    }
    let (x0, z0) = (g.pl.pos.x.floor() as i32, g.pl.pos.z.floor() as i32);
    let (cx, cz) = (x0 >> 5, z0 >> 5);
    let (ox, oz) = (cx * CS, cz * CS);

    // coût de la génération de la base seule, une des étapes de l'ancienne méthode
    black_box(g.world.gen.column(cx, cz).0[0]);
    let mut v = Vec::with_capacity(it_anc);
    for _ in 0..it_anc {
        let t = Instant::now();
        let (base, _) = g.world.gen.column(cx, cz);
        v.push(t.elapsed().as_nanos() as f64 / 1000.0);
        black_box(base[0]);
    }
    let sg = resumer(&mut v);
    println!(
        "`gen.column` seul (base de la colonne centrale, {it_anc} itérations échauffées) : moy {:.1} µs, P50 {:.1} µs, P95 {:.1} µs, min {:.1} µs, max {:.1} µs.",
        sg.moy, sg.p50, sg.p95, sg.min, sg.max
    );
    println!();

    let mut modifies = 0usize;
    for &cible in &[0usize, 1, 100, 1_000, 10_000, 50_000] {
        let avant = modifies;
        let t = Instant::now();
        while modifies < cible {
            let k = modifies;
            let wx = ox + (k / (H as usize * CS as usize)) as i32;
            let y = (k % H as usize) as i32;
            let wz = oz + ((k / H as usize) % CS as usize) as i32;
            let cur = g.world.get(wx, y, wz);
            let nouveau = if cur == ROCHE as u16 {
                TERRE as u16
            } else {
                ROCHE as u16
            };
            g.world.set(wx, y, wz, nouveau);
            modifies += 1;
        }
        let prep_ms = if modifies > avant {
            t.elapsed().as_secs_f64() * 1000.0
        } else {
            0.0
        };
        let colonnes = if cible == 0 { 0 } else { 1 };
        lignes.push(ligne_blocs(
            &mut g,
            format!("{cible} bloc(s) modifié(s), 1 colonne"),
            colonnes,
            cible,
            prep_ms,
            it_anc,
            it_reg,
            it_bw,
        ));
    }
    drop(g);

    // plusieurs colonnes modifiées : 9 colonnes du voisinage, 200 blocs chacune, monde neuf
    let meta_multi = Meta {
        seed: seed_from("fanal-banc-blocs-multi"),
        fresh: true,
        ..Default::default()
    };
    let mut gm = Game::open(None, meta_multi, 2);
    if attendre_monde(&mut gm, Duration::from_secs(60)) {
        let (x0, z0) = (gm.pl.pos.x.floor() as i32, gm.pl.pos.z.floor() as i32);
        let (cx, cz) = (x0 >> 5, z0 >> 5);
        let t = Instant::now();
        for dz in -1..=1 {
            for dx in -1..=1 {
                let (ox, oz) = ((cx + dx) * CS, (cz + dz) * CS);
                for j in 0..200i32 {
                    let xl = j % 10;
                    let zl = (j / 10) % 10;
                    let y = 40 + j / 100;
                    let (wx, wz) = (ox + xl, oz + zl);
                    let cur = gm.world.get(wx, y, wz);
                    let nouveau = if cur == ROCHE as u16 {
                        TERRE as u16
                    } else {
                        ROCHE as u16
                    };
                    gm.world.set(wx, y, wz, nouveau);
                }
            }
        }
        let prep_ms = t.elapsed().as_secs_f64() * 1000.0;
        lignes.push(ligne_blocs(
            &mut gm,
            "9 colonnes × 200 blocs".into(),
            9,
            1800,
            prep_ms,
            it_anc,
            it_reg,
            it_bw,
        ));
    } else {
        println!("(second monde non chargé : cas plusieurs colonnes ignoré)");
    }
    drop(gm);

    println!("Temps (`blocs_modifies`, en µs) :");
    println!();
    println!("| Cas | Colonnes modifiées | Blocs modifiés | It. anc. | Anc. moy | Anc. P50 | Anc. P95 | Anc. min | Anc. max | It. reg. | Reg. moy | Reg. P50 | Reg. P95 | Reg. min | Reg. max | Gain P50 (calculé) |");
    println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    for l in &lignes {
        let gain = if l.blocs == 0 || l.reg.p50 <= 0.0 {
            "—".to_string()
        } else {
            format!("×{:.0}", l.anc.p50 / l.reg.p50)
        };
        println!(
            "| {} | {} | {} | {it_anc} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {it_reg} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {gain} |",
            l.cas, l.colonnes, l.blocs, l.anc.moy, l.anc.p50, l.anc.p95, l.anc.min, l.anc.max, l.reg.moy, l.reg.p50, l.reg.p95, l.reg.min, l.reg.max
        );
    }
    println!();
    println!("Charge utile, registre et préparation :");
    println!();
    println!("| Cas | Modifs émises | `Bienvenue` octets | Sérialisation `Bienvenue` P50 µs (It.) | Entrées du registre | Mémoire registre octets | Préparation `World::set` ms |");
    println!("|---|---:|---:|---:|---:|---:|---:|");
    for l in &lignes {
        println!(
            "| {} | {} | {} | {:.1} ({it_bw}) | {} | {} | {:.2} |",
            l.cas, l.emises, l.bienvenue, l.ser_bienvenue.p50, l.entrees, l.memoire, l.prep_ms
        );
    }
    println!();
}

/// Ventile la taille d'un instantané représentatif à 4 joueurs par composant.
fn ventilation_composants() {
    let e = etat_synthetique(4, Remplissage::Moyen, true);
    let total = serde_json::to_vec(&e).map(|v| v.len()).unwrap_or(0);
    macro_rules! composants {
        ($($nom:literal => $champ:expr),* $(,)?) => {
            vec![$(($nom, serde_json::to_vec(&$champ).map(|v| v.len()).unwrap_or(0))),*]
        };
    }
    let mut parts = composants!(
        "joueurs (4)" => &e.joueurs,
        "phares" => &e.phares,
        "mobs (64)" => &e.mobs,
        "nefs" => &e.nefs,
        "conteneurs" => &e.conteneurs,
        "chantiers" => &e.chantiers,
        "habites" => &e.habites,
        "troc" => &e.troc,
        "optiques" => &e.optiques,
        "aubes" => &e.aubes,
        "drops (96)" => &e.drops,
        "barques" => &e.barques,
        "levi" => &e.levi,
        "levi_vies" => &e.levi_vies,
        "dards" => &e.dards,
        "celestes" => &e.celestes,
        "cadres" => &e.cadres,
        "equerres" => &e.equerres,
        "braises" => &e.braises,
        "lieux" => &e.lieux,
        "sons (6)" => &e.sons,
    );
    parts.sort_by_key(|a| std::cmp::Reverse(a.1));
    let un_joueur = serde_json::to_vec(&e.joueurs[0])
        .map(|v| v.len())
        .unwrap_or(0);
    println!("### Ventilation des tailles — instantané synthétique représentatif, 4 joueurs, {total} octets");
    println!();
    println!("| Composant | Octets JSON | Part du total |");
    println!("|---|---:|---:|");
    let mut somme = 0usize;
    for &(nom, n) in &parts {
        somme += n;
        println!(
            "| {nom} | {n} | {:.1} % |",
            100.0 * n as f64 / total.max(1) as f64
        );
    }
    println!();
    println!(
        "Somme des composants : {somme} octets ; instantané complet : {total} octets \
         (l'écart vient des clés JSON et des séparateurs). Dont un joueur seul : {un_joueur} octets."
    );
    println!();
}

// ---------------------------------------------------------------------------
// Banc E : simulation réelle sans rendu
// ---------------------------------------------------------------------------

/// Charge le monde autour du joueur sans rendre ni avancer la simulation.
fn attendre_monde(g: &mut Game, max: Duration) -> bool {
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let fin = Instant::now() + max;
    let mut calm = 0;
    while Instant::now() < fin {
        g.world.stream(px, pz);
        if g.world.ready_radius > g.world.radius as f32 && !g.world.busy() {
            calm += 1;
            if calm > 8 {
                return true;
            }
        } else {
            calm = 0;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    false
}

struct LigneSim {
    moy_ms: f64,
    p50_ms: f64,
    p95_ms: f64,
    p99_ms: f64,
    max_ms: f64,
    tps: f64,
    pas_par_seconde: f64,
    joueurs: u64,
    entites: u64,
    chunks: u64,
    journal: u64,
}

/// Une partie neuve par mesure (même graine, même rayon) ; renvoie `None` si le monde n'a pas chargé.
fn mesurer_hote(n: usize, dt: f32, iters: usize, radius: i32) -> Option<LigneSim> {
    let meta = Meta {
        seed: seed_from("fanal-banc-sim"),
        fresh: true,
        ..Default::default()
    };
    let mut g = Game::open(None, meta, radius);
    g.role = RoleJeu::Hote;
    if !attendre_monde(&mut g, Duration::from_secs(60)) {
        return None;
    }
    g.world.meshes.clear();
    g.world.far.clear();
    g.world.new_tints.clear();
    g.world.unloaded.clear();
    for id in 1..n {
        g.assurer_joueur(id);
    }
    // même scénario qu'avant : l'hôte et les invités marchent en avant (touche W)
    let inp = EntreeSimulation {
        avant: 1,
        ..Default::default()
    };
    let entrees: Vec<(usize, EntreeJoueur)> = (1..n)
        .map(|i| {
            (
                i,
                EntreeJoueur {
                    avant: 1,
                    ..Default::default()
                },
            )
        })
        .collect();
    // une image d'échauffement hors mesure (entrées enregistrées, `ready` fixé)
    g.update_hote(Some(&inp), dt, 1.0, &entrees);
    g.stats.reinitialiser();
    let mut v = Vec::with_capacity(iters);
    for _ in 0..iters {
        let t = Instant::now();
        g.update_hote(Some(&inp), dt, 1.0, &entrees);
        v.push(t.elapsed().as_nanos() as f64 / 1_000_000.0);
    }
    let s = resumer(&mut v);
    let r = g.stats.resume();
    Some(LigneSim {
        moy_ms: s.moy,
        p50_ms: s.p50,
        p95_ms: s.p95,
        p99_ms: s.p99,
        max_ms: s.max,
        tps: r.tps_effectif,
        pas_par_seconde: r.pas_par_seconde,
        joueurs: r.joueurs,
        entites: r.entites,
        chunks: r.chunks,
        journal: r.blocs_journal,
    })
}

fn banc_simulation(rapide: bool) {
    let iters = if rapide { 200 } else { 1500 };
    let radius = if rapide { 2 } else { 4 };
    println!("## Banc E — simulation réelle de l'hôte (`Game::update_hote`, sans rendu)");
    println!();
    println!(
        "Partie neuve par ligne : graine « fanal-banc-sim », rayon {radius}, apparition naturelle des créatures, \
         joueur hôte et invités en marche avant, pas fixe DT = 1/120 s, un pas par appel (`dt = DT`). \
         Les 8..64 joueurs dépassent `MAX_JOUEURS = 4` : mesures exploratoires."
    );
    println!();
    println!("| Joueurs | Joueurs actifs | Itérations | Tick moy ms | P50 ms | P95 ms | P99 ms | Max ms | TPS effectif | Pas/s | Entités | Colonnes | Journal blocs |");
    println!("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    for &n in &JOUEURS {
        match mesurer_hote(n, DT, iters, radius) {
            Some(l) => println!(
                "| {n} | {} | {iters} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} | {:.1} | {:.1} | {} | {} | {} |",
                l.joueurs,
                l.moy_ms,
                l.p50_ms,
                l.p95_ms,
                l.p99_ms,
                l.max_ms,
                l.tps,
                l.pas_par_seconde,
                l.entites,
                l.chunks,
                l.journal
            ),
            None => println!("| {n} | | monde non chargé dans le délai | | | | | | | | | | |"),
        }
    }
    println!();
    println!("### Appels d'hôte à 60 images/s (`dt = 1/60 s` : deux pas fixes par appel)");
    println!();
    println!("| Joueurs | Joueurs actifs | Itérations | Appel moy ms | P50 ms | P95 ms | P99 ms | Max ms | TPS effectif | Pas/s | Entités | Colonnes |");
    println!("|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    let iters60 = if rapide { 100 } else { 750 };
    for &n in &[1usize, 4] {
        match mesurer_hote(n, 1.0 / 60.0, iters60, radius) {
            Some(l) => println!(
                "| {n} | {} | {iters60} | {:.3} | {:.3} | {:.3} | {:.3} | {:.3} | {:.1} | {:.1} | {} | {} |",
                l.joueurs,
                l.moy_ms,
                l.p50_ms,
                l.p95_ms,
                l.p99_ms,
                l.max_ms,
                l.tps,
                l.pas_par_seconde,
                l.entites,
                l.chunks
            ),
            None => println!("| {n} | | monde non chargé dans le délai | | | | | | | | | |"),
        }
    }
    println!();
}

// ---------------------------------------------------------------------------
// Sauvegarde complète
// ---------------------------------------------------------------------------

fn banc_sauvegarde(rapide: bool) {
    println!("## Sauvegarde complète (`Game::save` : colonnes modifiées + `monde.json`)");
    println!();
    let dir = std::env::temp_dir().join(format!("fanal-banc-p2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::fs::create_dir_all(&dir);
    let radius = if rapide { 2 } else { 4 };
    let meta = Meta {
        seed: seed_from("fanal-banc-save"),
        fresh: true,
        ..Default::default()
    };
    let mut g = Game::open(Some(dir.clone()), meta, radius);
    if !attendre_monde(&mut g, Duration::from_secs(60)) {
        println!("(monde non chargé : banc ignoré)");
        let _ = std::fs::remove_dir_all(&dir);
        return;
    }
    let (cx0, cz0) = (
        g.pl.pos.x.floor() as i32 >> 5,
        g.pl.pos.z.floor() as i32 >> 5,
    );
    let mut cols: Vec<(i32, i32)> = vec![];
    for dz in -2..=2 {
        for dx in -2..=2 {
            cols.push((cx0 + dx, cz0 + dz));
        }
    }
    let iters = if rapide { 3 } else { 8 };
    println!(
        "Partie neuve sur disque temporaire : graine « fanal-banc-save », rayon {radius}, 64 blocs modifiés par colonne. \
         Chaque mesure suit une sauvegarde d'échauffement (fichiers déjà créés)."
    );
    println!();
    println!(
        "| Colonnes modifiées | Sauvegardes | Moy ms | P95 ms | Max ms | `monde.json` octets |"
    );
    println!("|---|---:|---:|---:|---:|---:|");
    let mut modifiees = 0usize;
    for &cible in &[0usize, 1, 9, 25] {
        while modifiees < cible {
            let (cx, cz) = cols[modifiees];
            for j in 0..64 {
                let wx = cx * CS + j % 8;
                let wz = cz * CS + (j / 8) % 8;
                let wy = 60 + j / 8;
                let cur = g.world.get(wx, wy, wz);
                let nouveau = if cur == ROCHE as u16 {
                    TERRE as u16
                } else {
                    ROCHE as u16
                };
                g.world.set(wx, wy, wz, nouveau);
            }
            modifiees += 1;
        }
        g.save(); // échauffement : crée monde.json puis monde.json.bak
        let mut v = Vec::with_capacity(iters);
        for _ in 0..iters {
            let t = Instant::now();
            g.save();
            v.push(t.elapsed().as_nanos() as f64 / 1_000_000.0);
        }
        let s = resumer(&mut v);
        let taille = std::fs::metadata(dir.join("monde.json"))
            .map(|m| m.len())
            .unwrap_or(0);
        println!(
            "| {cible} | {iters} | {:.2} | {:.2} | {:.2} | {taille} |",
            s.moy, s.p95, s.max
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    println!();
}

// ---------------------------------------------------------------------------
// Banc F : réseau réel en boucle locale
// ---------------------------------------------------------------------------

fn banc_reseau(rapide: bool) {
    println!("## Banc F — réseau réel en boucle locale (1 hôte, 1 invité, UDP, 30 instantanés/s)");
    println!();
    let hote = match Hote::demarrer_nomme(0, "Banc P2") {
        Ok(h) => h,
        Err(e) => {
            println!("(hôte non démarré : {e})");
            return;
        }
    };
    let port = hote.port;
    let mut inv = match Invite::connecter(&format!("127.0.0.1:{port}"), "Banc") {
        Ok(i) => i,
        Err(e) => {
            println!("(invité non connecté : {e})");
            return;
        }
    };
    let id = loop {
        match hote.evts.recv_timeout(Duration::from_secs(3)) {
            Ok(EvtHote::Connexion { id, .. }) => break id,
            Ok(_) => continue,
            Err(_) => {
                println!("(connexion non reçue)");
                return;
            }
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
    let mut accueil = false;
    let fin = Instant::now() + Duration::from_secs(3);
    while Instant::now() < fin && !accueil {
        match inv.evts.recv_timeout(Duration::from_millis(50)) {
            Ok(EvtInvite::Bienvenue { .. }) => accueil = true,
            Ok(_) => continue,
            Err(_) => {}
        }
    }
    if !accueil {
        println!("(accueil non reçu)");
        return;
    }
    // une entrée : l'hôte apprend l'adresse UDP réelle de l'invité
    inv.envoyer_entree(id, &EntreeJoueur::default());
    std::thread::sleep(Duration::from_millis(150));
    let n_snapshots = if rapide { 20 } else { 90 };
    let mut etat = etat_synthetique(4, Remplissage::Moyen, true);
    let periode = Duration::from_millis(33);
    let debut = Instant::now();
    let mut prochain = Instant::now();
    for t in 0..n_snapshots {
        etat.tick = 10_000 + t as u32;
        hote.envoyer_etat(&etat);
        prochain += periode;
        let now = Instant::now();
        if prochain > now {
            std::thread::sleep(prochain - now);
        }
    }
    let attendre = Instant::now() + Duration::from_secs(3);
    while Instant::now() < attendre && inv.stats.resume().inst_acceptes < n_snapshots as u64 {
        std::thread::sleep(Duration::from_millis(2));
    }
    let duree = debut.elapsed().as_secs_f64();
    let h: ResumeReseau = hote.stats.resume();
    let i: ResumeReseau = inv.stats.resume();
    println!(
        "Instantané synthétique représentatif à 4 joueurs envoyé par `Hote::envoyer_etat` (UDP), \
         ticks successifs, {n_snapshots} envois espacés de 33 ms. Durée réelle : {duree:.2} s."
    );
    println!();
    println!("| Mesure | Valeur |");
    println!("|---|---:|");
    println!("| Instantanés émis | {n_snapshots} |");
    println!(
        "| Instantanés acceptés / obsolètes / doublons | {} / {} / {} |",
        i.inst_acceptes, i.inst_obsoletes, i.inst_doublons
    );
    println!("| Octets UDP émis par l'hôte | {} |", h.udp_envoyes);
    println!("| Octets UDP reçus par l'invité | {} |", i.udp_recus);
    println!(
        "| Octets TCP reçus par l'invité (accueil) | {} |",
        i.tcp_recus
    );
    println!(
        "| Octets totaux émis par l'hôte (TCP + UDP) | {} |",
        h.octets_envoyes()
    );
    println!(
        "| Octets totaux reçus par l'invité (TCP + UDP) | {} |",
        i.octets_recus()
    );
    println!(
        "| Taille d'instantané min / moyenne / max (octets) | {} / {:.1} / {} |",
        i.inst_octets_min, i.inst_octets_moyen, i.inst_octets_max
    );
    println!(
        "| Sérialisation hôte : moyenne / max (µs) | {:.1} / {:.1} |",
        h.serie_ns_moyen / 1000.0,
        h.serie_ns_max as f64 / 1000.0
    );
    println!(
        "| Désérialisation invitée : moyenne / max (µs) | {:.1} / {:.1} |",
        i.deser_ns_moyen / 1000.0,
        i.deser_ns_max as f64 / 1000.0
    );
    println!(
        "| Débit montant moyen (hôte → invité) | {:.1} Kio/s |",
        h.udp_envoyes as f64 / duree / 1024.0
    );
    println!("| Messages émis par l'hôte | {} |", h.msg_envoyes);
    println!("| Replis UDP → TCP | {} |", h.replis_tcp);
    println!();
    drop(inv);
    drop(hote);
}
