//! Mesures manuelles du monde (lot P3.1-C4) : génération, maillage, accès aux blocs,
//! différentiel et sauvegarde. Outil ignoré par défaut, à lancer en release :
//!
//! `cargo test --release --locked --test bench_monde -- --ignored --nocapture`
//!
//! Aucun rendu, aucun GPU. Les conditions (graine, coordonnées, itérations) sont fixes
//! pour comparer deux états du code sur la même machine.
use fanal::blocks::{ROCHE, SOCLE, TERRE};
use fanal::gen::{seed_from, Gen, CS};
use fanal::mesh::{self, Input};
use fanal::save::Store;
use fanal::world::{Sec, World, NS, SEC, SKY};
use std::hint::black_box;
use std::time::Instant;

const GRAINE: &str = "fanal";

fn stats(mut v: Vec<f64>) -> (f64, f64, f64, f64, f64) {
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    let q = |p: f64| {
        v[((n as f64 * p).ceil() as usize)
            .saturating_sub(1)
            .min(n - 1)]
    };
    (
        v[0],
        v.iter().sum::<f64>() / n as f64,
        q(0.5),
        q(0.99),
        v[n - 1],
    )
}

fn p95(v: &[f64]) -> f64 {
    let mut s = v.to_vec();
    s.sort_by(|a, b| a.total_cmp(b));
    s[((s.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(s.len() - 1)]
}

fn ligne(nom: &str, v: Vec<f64>) {
    let (min, moy, p50, p99, max) = stats(v.clone());
    println!(
        "BENCH {nom} | n={} min={min:.2} moy={moy:.2} P50={p50:.2} P95={:.2} P99={p99:.2} max={max:.2}",
        v.len(),
        p95(&v)
    );
}

fn rss_mio() -> f64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|t| {
            t.lines()
                .find(|l| l.starts_with("VmRSS:"))
                .and_then(|l| l.split_whitespace().nth(1))
                .and_then(|v| v.parse::<f64>().ok())
        })
        .map_or(0.0, |kio| kio / 1024.0)
}

fn input(g: &Gen, cx: i32, cz: i32) -> Input {
    let mut cols = std::collections::HashMap::new();
    for dz in -1..=1 {
        for dx in -1..=1 {
            cols.insert((dx, dz), g.column(cx + dx, cz + dz).0);
        }
    }
    Input {
        secs: std::array::from_fn(|i| {
            let (dx, dz, dy) = (i as i32 % 3 - 1, i as i32 / 3 % 3 - 1, i as i32 / 9 - 1);
            let y = 2 + dy;
            if y < 0 {
                (Sec::Uni(SOCLE as u16), Sec::Uni(0))
            } else if y >= NS as i32 {
                (Sec::Uni(0), Sec::Uni(SKY))
            } else {
                let b = &cols[&(dx, dz)];
                let s = &b[y as usize * SEC..(y as usize + 1) * SEC];
                let light = if y > 6 { Sec::Uni(SKY) } else { Sec::Uni(0) };
                (Sec::from(s), light)
            }
        }),
        org: [cx * CS, 2 * CS, cz * CS],
    }
}

fn attendre(w: &mut World, cols: &[(i32, i32)]) {
    let fin = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < fin {
        w.stream(0.5, 0.5);
        if cols
            .iter()
            .all(|&(cx, cz)| w.loaded(cx * CS + 1, cz * CS + 1))
        {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    panic!("colonnes non chargées : {cols:?}");
}

#[test]
#[ignore = "outil de mesure manuel (release recommandé)"]
fn bench_monde() {
    println!(
        "BENCH profil={}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    let seed = seed_from(GRAINE);
    let g = Gen {
        seed,
        sans_ruines: false,
    };

    // --- génération de colonnes (2 passes sur 25 colonnes autour de l'origine)
    let coords: Vec<(i32, i32)> = (-2..=2)
        .flat_map(|z| (-2..=2).map(move |x| (x, z)))
        .collect();
    let mut mesures = vec![];
    let mut blocs_total = 0usize;
    for passe in 0..2 {
        for &(cx, cz) in &coords {
            let t = Instant::now();
            let (b, tint) = g.column(cx, cz);
            let us = t.elapsed().as_nanos() as f64 / 1000.0;
            if passe == 0 {
                blocs_total += b.len();
                black_box(tint.len());
            }
            black_box(b[0]);
            mesures.push(us);
        }
    }
    ligne("generation_colonne_us", mesures);
    println!(
        "BENCH generation_colonnes nb={} blocs={blocs_total}",
        coords.len() * 2
    );

    // --- maillage d'une section (6 colonnes centrales, 5 passes chacune)
    let mut entrees = vec![];
    for &(cx, cz) in &[(0, 0), (1, 0), (-1, 0), (1, -3), (-1, 1), (3, -2)] {
        entrees.push(input(&g, cx, cz));
    }
    // compteurs du dernier maillage de la colonne (0,0)
    let m0 = mesh::build(&entrees[0]);
    let sommets = |m: &mesh::MeshOut| {
        (
            (m.quads.len() + m.cut.len() + m.phase.len()) * 4,
            m.detail.len() + m.fluff.len() + m.water.len(),
        )
    };
    let (sq, sd) = sommets(&m0);
    println!(
        "BENCH maillage_colonne_0_0 quads={} cut={} phase={} detail={} fluff={} water={} lamps={} sommets_quads={sq} sommets_detail={sd} indices_partages_quads={} (2 triangles par quad)",
        m0.quads.len(), m0.cut.len(), m0.phase.len(), m0.detail.len(), m0.fluff.len(), m0.water.len(), m0.lamps.len(), (m0.quads.len() + m0.cut.len() + m0.phase.len()) * 6
    );
    let mut mesures = vec![];
    for _ in 0..5 {
        for e in &entrees {
            let t = Instant::now();
            let m = mesh::build(e);
            mesures.push(t.elapsed().as_nanos() as f64 / 1000.0);
            black_box(m.quads.len() + m.detail.len());
        }
    }
    ligne("maillage_section_us", mesures);

    // --- monde sans maillage : chargement, accès aux blocs, différentiel, sauvegarde
    let mut w = World::new_mode(seed, Store::new(None), 2, false);
    w.desactiver_maillage();
    let t = Instant::now();
    attendre(&mut w, &[(0, 0), (-1, -1), (1, 1)]);
    println!(
        "BENCH chargement_monde_rayon_2_ms={:.2}",
        t.elapsed().as_secs_f64() * 1000.0
    );

    // accès en lecture : 200 blocs de 1000 lectures
    let mut mesures = vec![];
    let mut somme = 0u64;
    for _ in 0..200 {
        let t = Instant::now();
        for i in 0..1000i32 {
            let x = (i * 7) % 32;
            let z = (i * 13) % 32;
            let y = 60 + (i % 60);
            somme += w.get(x, y, z) as u64;
        }
        mesures.push(t.elapsed().as_nanos() as f64 / 1000.0);
    }
    ligne("acces_get_1000_us", mesures);
    println!("BENCH acces_get_controle somme={somme}");

    // écritures : 1024 positions de la colonne (0,0), puis retour à l'état naturel
    let mut pos = vec![];
    for i in 0..1024i32 {
        let (x, z) = (i % 32, i / 32);
        pos.push((x, 200 + (i % 8), z, w.get(x, 200 + (i % 8), z)));
    }
    let mut mesures = vec![];
    for &(x, y, z, naturel) in &pos {
        let nouveau = if naturel == ROCHE as u16 {
            TERRE as u16
        } else {
            ROCHE as u16
        };
        let t = Instant::now();
        w.set(x, y, z, nouveau);
        mesures.push(t.elapsed().as_nanos() as f64 / 1000.0);
    }
    ligne("ecriture_set_us", mesures);
    let entrees = w.diff_entrees();
    let octets = w.diff_octets();
    println!("BENCH differentiel_apres_1024 entrees={entrees} octets={octets}");
    // modification répétée de la même position : une seule entrée
    for k in 0..50 {
        let (x, y, z, naturel) = pos[0];
        let s = if k % 2 == 0 {
            (naturel as u8).wrapping_add(1) as u16
        } else {
            TERRE as u16
        };
        let s = if s == naturel { ROCHE as u16 } else { s };
        w.set(x, y, z, s);
    }
    let apres_repetition = w.diff_entrees();
    println!("BENCH differentiel_repetition entrees={apres_repetition}");
    let t = Instant::now();
    for &(x, y, z, naturel) in &pos {
        w.set(x, y, z, naturel);
    }
    let retour_ms = t.elapsed().as_secs_f64() * 1000.0;
    println!(
        "BENCH differentiel_retour_initial entrees={} duree_ms={retour_ms:.3}",
        w.diff_entrees()
    );
    drop(w);

    // sauvegarde et rechargement réels (3 répétitions, dossier temporaire)
    let base = std::env::temp_dir().join(format!("fanal-bench-monde-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let mut sauvegardes = vec![];
    let mut rechargements = vec![];
    for tour in 0..3 {
        let dir = base.join(format!("monde{tour}"));
        let mut w = World::new_mode(seed, Store::new(Some(dir.clone())), 1, false);
        w.desactiver_maillage();
        attendre(&mut w, &[(0, 0), (-1, -1), (1, 1)]);
        // 512 blocs dans trois colonnes : (−1,−1), (0,0), (1,1), tous à y = 250 (air)
        for i in 0..512i32 {
            let c = i % 3 - 1;
            let k = i / 3;
            let (x, z) = (c * CS + k % CS, c * CS + k / CS);
            let s = if i % 2 == 0 {
                TERRE as u16
            } else {
                ROCHE as u16
            };
            w.set(x, 250, z, s);
        }
        let t = Instant::now();
        let n = w.save_all();
        sauvegardes.push(t.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(n, 3, "trois colonnes modifiées sauvegardées");
        drop(w);
        let t = Instant::now();
        let mut w2 = World::new_mode(seed, Store::new(Some(dir)), 1, false);
        w2.desactiver_maillage();
        attendre(&mut w2, &[(0, 0), (-1, -1), (1, 1)]);
        rechargements.push(t.elapsed().as_secs_f64() * 1000.0);
        assert_eq!(w2.get(-CS, 250, -CS), TERRE as u16);
        assert_eq!(w2.diff_entrees(), 512);
        drop(w2);
    }
    ligne("sauvegarde_monde_ms", sauvegardes);
    ligne("rechargement_monde_ms", rechargements);
    let _ = std::fs::remove_dir_all(&base);
    println!("BENCH rss_mio={:.1}", rss_mio());
}
