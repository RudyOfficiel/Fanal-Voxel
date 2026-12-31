//! Chargement des colonnes autour de plusieurs joueurs (lot F4).
//!
//! Vérifie sans GPU ni fenêtre : l'hôte charge les colonnes autour de chaque joueur
//! actif (deux joueurs éloignés), ne simule pas un joueur distant tant que sa colonne
//! n'est pas prête, décharge les colonnes d'un joueur parti, et le solo garde un seul
//! rayon de chargement. Le seul écart avec le format existant : aucun (monde.json,
//! régions FANALRG1 et protocole V2 ne changent pas).
use fanal::entree_simulation::EntreeSimulation;
use fanal::game::{Game, Meta};
use fanal::gen::{CS, SEA};
use fanal::player::DT;
use fanal::profil_joueur::{ecrire_profil, identite_depuis_nom, ProfilJoueur};
use fanal::reseau::{EntreeJoueur, RoleJeu, MAX_JOUEURS};
use fanal::save::Store;
use fanal::world::{ordre_colonnes, Stage, World};
use glam::DVec3;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("fanal-f4-{}-{}-{nom}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        Dossier(p)
    }
}
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn meta_essai(nom: &str) -> Meta {
    Meta {
        name: nom.into(),
        seed: 7,
        fresh: false,
        pos: [8.5, 100.0, 8.5],
        spawn: [8.5, 100.0, 8.5],
        ..Default::default()
    }
}

/// Un point de terrain sec loin de l'hôte (chunks 8 à 20, au moins 8 chunks = 256 blocs).
fn point_sec_loin(g: &Game) -> (i32, i32, f32) {
    for cx in 8..=20 {
        for cz in 0..=8 {
            let (x, z) = (cx * CS + 16, cz * CS + 16);
            let s = g.world.gen.surf(x, z);
            if s.h > SEA as f32 + 2.0 {
                return (x, z, s.h);
            }
        }
    }
    panic!("aucun point de terrain sec trouvé pour le test");
}

#[test]
fn hote_charge_autour_de_deux_joueurs_eloignes_et_decharge_apres_depart() {
    let d = Dossier::neuf("deux-loin");
    let dir = d.0.join("monde");
    let rayon = 1;
    let mut g = Game::open(Some(dir), meta_essai("F4 deux joueurs"), rayon);
    g.world.desactiver_maillage();
    g.role = RoleJeu::Hote;
    g.accueillir_joueur_reseau(1, "Loin");
    // l'hôte reste en vol stationnaire : le test ne dépend pas du relief sous lui
    g.joueurs[0].pl.fly = true;
    g.joueurs[0].pl.can_fly = true;
    let (gx, gz, h) = point_sec_loin(&g);
    let loin = DVec3::new(gx as f64 + 0.5, h.round() as f64 + 1.02, gz as f64 + 0.5);
    {
        let j = &mut g.joueurs[1];
        j.pl.pos = loin;
        j.pl.prev = loin;
        j.pl.vel = glam::Vec3::ZERO;
        j.pl.fly = true;
        j.pl.can_fly = true;
    }
    assert!(
        !g.world.loaded(gx, gz),
        "aucune colonne lointaine n'est chargée avant le streaming"
    );
    // avant le chargement, le joueur distant n'est pas simulé dans le vide
    g.pas_distant(
        1,
        &EntreeSimulation {
            avant: 1,
            ..Default::default()
        },
        DT,
        1.0,
    );
    assert_eq!(
        g.joueurs[1].pl.pos, loin,
        "joueur distant immobile tant que sa colonne n'est pas prête"
    );

    // l'hôte avance par pas fixes : le monde se charge autour des deux joueurs
    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin {
        g.update_hote(None, DT, 1.0, &[]);
        if g.world.loaded(0, 0) && g.world.loaded(gx, gz) {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(g.world.loaded(0, 0), "colonne de l'hôte prête");
    assert!(
        g.world.loaded(gx, gz),
        "colonne du joueur éloigné prête : {} colonnes chargées",
        g.world.cols.len()
    );
    let par_centre = ordre_colonnes(rayon).len();
    assert!(
        g.world.cols.len() <= 2 * par_centre,
        "colonnes bornées par la réunion des deux rayons : {} (max {})",
        g.world.cols.len(),
        2 * par_centre
    );
    // le contenu de la colonne lointaine est le terrain généré, pas du vide
    let (cx, cz) = (gx >> 5, gz >> 5);
    let (base, _) = g.world.gen.column(cx, cz);
    let y = (h.round() as i32 - 1).clamp(0, 255);
    let bi =
        y as usize * (CS * CS) as usize + ((gz & 31) as usize) * CS as usize + ((gx & 31) as usize);
    assert_eq!(
        g.world.get(gx, y, gz),
        base[bi],
        "bloc naturel du terrain autour du joueur éloigné"
    );
    // une fois la colonne prête, le joueur distant est bien simulé par l'hôte
    let p0 = g.joueurs[1].pl.pos;
    let entree = EntreeJoueur {
        avant: 1,
        ..Default::default()
    };
    for _ in 0..120 {
        g.update_hote(None, DT, 1.0, &[(1, entree.clone())]);
    }
    let d2 = (g.joueurs[1].pl.pos - p0).length();
    assert!(
        d2 > 0.1,
        "le joueur éloigné avance avec son entrée : {d2:.3} bloc(s)"
    );

    // le joueur se déconnecte : ses colonnes sortent du chargement, celles de l'hôte restent
    g.retirer_joueur_reseau(1);
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin {
        g.update_hote(None, DT, 1.0, &[]);
        if !g.world.cols.contains_key(&(cx, cz)) && g.world.cols.len() <= par_centre {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        !g.world.cols.contains_key(&(cx, cz)) && !g.world.loaded(gx, gz),
        "les colonnes du joueur parti sont déchargées"
    );
    assert!(
        g.world.cols.len() <= par_centre,
        "un seul rayon restant : {} (max {par_centre})",
        g.world.cols.len()
    );
    assert!(g.world.loaded(0, 0), "la colonne de l'hôte reste chargée");
}

#[test]
fn profil_eloigne_est_charge_a_l_accueil_et_le_joueur_tient_debout() {
    let d = Dossier::neuf("profil-loin");
    let dir = d.0.join("monde");
    std::fs::create_dir_all(&dir).unwrap();
    let mut g = Game::open(Some(dir.clone()), meta_essai("F4 profil"), 1);
    g.world.desactiver_maillage();
    g.role = RoleJeu::Hote;
    g.joueurs[0].pl.fly = true;
    g.joueurs[0].pl.can_fly = true;
    let (gx, gz, h) = point_sec_loin(&g);
    let pos = [gx as f64 + 0.5, h.round() as f64 + 1.02, gz as f64 + 0.5];
    let id = identite_depuis_nom("Lointain");
    let profil = ProfilJoueur {
        id: id.clone(),
        nom: "Lointain".into(),
        pos,
        ..Default::default()
    };
    ecrire_profil(&dir, &profil).expect("profil écrit");
    g.accueillir_joueur_reseau(1, "Lointain");
    assert_eq!(g.identites_joueurs[1], id);
    assert!(
        (g.joueurs[1].pl.pos - DVec3::from(pos)).length() < 1e-6,
        "position du profil appliquée"
    );
    assert!(
        !g.world.loaded(gx, gz),
        "colonne lointaine pas encore chargée"
    );
    let avant = g.joueurs[1].pl.pos;
    g.pas_distant(1, &EntreeSimulation::default(), DT, 1.0);
    assert_eq!(
        g.joueurs[1].pl.pos, avant,
        "pas de simulation dans le vide avant le chargement de la colonne"
    );

    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin {
        g.update_hote(None, DT, 1.0, &[]);
        if g.world.loaded(gx, gz) {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        g.world.loaded(gx, gz),
        "colonne du profil lointain chargée par l'hôte"
    );
    // une fois la colonne prête, l'invité est simulé et reste sur le relief
    for _ in 0..180 {
        g.update_hote(None, DT, 1.0, &[]);
    }
    let p = g.joueurs[1].pl.pos;
    assert!(
        (p - avant).length() < 0.75,
        "joueur stable sur le relief après chargement : {p:?} (avant {avant:?})"
    );
    assert!(
        p.y.is_finite() && g.joueurs[1].pl.ground,
        "joueur au sol : {p:?}"
    );
}

#[test]
fn solo_et_invite_gardent_un_seul_rayon_de_chargement() {
    let mut g = Game::open(None, meta_essai("F4 solo"), 1);
    g.world.desactiver_maillage();
    g.joueurs[0].pl.fly = true;
    g.joueurs[0].pl.can_fly = true;
    for _ in 0..10 {
        g.update(None, DT, 1.0);
    }
    assert!(
        !g.world.cols.contains_key(&(10, 0)),
        "aucun chargement lointain en solo"
    );
    assert!(
        g.world.cols.contains_key(&(0, 0)),
        "le rayon du joueur est chargé"
    );
    assert!(
        g.world.cols.len() <= ordre_colonnes(1).len(),
        "un seul rayon en solo : {} colonnes (max {})",
        g.world.cols.len(),
        ordre_colonnes(1).len()
    );
    assert_eq!(g.centres_chargement().len(), 1, "un centre en solo");
    // côté invité, seul le joueur local compte
    g.role = RoleJeu::Invite;
    g.ajouter_joueur();
    assert_eq!(
        g.centres_chargement().len(),
        1,
        "un seul centre pour un invité"
    );
    // côté hôte, tous les joueurs actifs comptent, dans la limite du protocole
    g.role = RoleJeu::Hote;
    for _ in 0..6 {
        g.ajouter_joueur();
    }
    assert_eq!(
        g.centres_chargement().len(),
        MAX_JOUEURS,
        "nombre de centres borné par MAX_JOUEURS"
    );
}

/// Mesure manuelle du coût du chargement multi-centres (lot F4), ignorée par défaut.
///
/// `F4_RAYON=2 F4_CENTRES=4 cargo test --release --locked --test chargement_f4 -- --ignored --nocapture`
///
/// Un processus par mesure (variables `F4_RAYON` et `F4_CENTRES` de 1 à 4) donne une
/// mémoire résidente propre. Sans rendu, sans GPU ; les valeurs sont indicatives.
#[test]
#[ignore = "outil de mesure manuel (release recommandé)"]
fn bench_chargement_multi_centres() {
    let rss_mio = || -> f64 {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|t| {
                t.lines()
                    .find(|l| l.starts_with("VmRSS:"))
                    .and_then(|l| l.split_whitespace().nth(1))
                    .and_then(|v| v.parse::<f64>().ok())
            })
            .map_or(0.0, |kio| kio / 1024.0)
    };
    let rayon: i32 = std::env::var("F4_RAYON")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2)
        .clamp(1, 18);
    let n: usize = std::env::var("F4_CENTRES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(4)
        .clamp(1, MAX_JOUEURS);
    let rss_avant = rss_mio();
    let mut w = World::new_mode(7, Store::new(None), rayon, false);
    w.desactiver_maillage();
    // centres espacés de 64 chunks (2048 blocs) : aucun recouvrement jusqu'à 18 chunks
    let centres: Vec<(f32, f32)> = (0..n)
        .map(|i| (i as f32 * 64.0 * CS as f32 + 0.5, 0.5))
        .collect();
    // état stable : tout le rayon demandé est en mémoire (la couronne externe reste
    // `Gen`, elle sert à éclairer le disque) et aucune tâche n'est en vol
    let base = ordre_colonnes(rayon);
    let disque: Vec<(i32, i32)> = base
        .iter()
        .copied()
        .filter(|&(dx, dz)| dx * dx + dz * dz <= rayon * rayon)
        .collect();
    let pret = |w: &World| -> bool {
        w.cols.len() == n * base.len()
            && !w.busy()
            && (0..n).all(|i| {
                let (cx, cz) = (i as i32 * 64, 0);
                disque.iter().all(|&(dx, dz)| {
                    w.cols
                        .get(&(cx + dx, cz + dz))
                        .is_some_and(|c| c.stage == Stage::Lit)
                })
            })
    };
    let t = Instant::now();
    let fin = Instant::now() + Duration::from_secs(240);
    let mut appels = 0u64;
    while Instant::now() < fin {
        w.stream_autour(&centres);
        appels += 1;
        if pret(&w) {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    let duree_ms = t.elapsed().as_secs_f64() * 1000.0;
    assert!(pret(&w), "colonnes non chargées dans le délai");
    assert!(
        w.cols.len() <= n * base.len(),
        "colonnes {} au-delà de la réunion des {n} rayons ({})",
        w.cols.len(),
        n * base.len()
    );
    // coût d'un appel `stream_autour` au repos (parcours de l'ordre fusionné en cache)
    let tours = 500u32;
    let t_appel = Instant::now();
    for _ in 0..tours {
        w.stream_autour(&centres);
    }
    let appel_us = t_appel.elapsed().as_secs_f64() * 1e6 / tours as f64;
    println!(
        "BENCH F4 rayon={rayon} centres={n} ordre={} colonnes={} appels={appels} duree_ms={duree_ms:.1} appel_us={appel_us:.1} rss_avant_mio={rss_avant:.1} rss_apres_mio={:.1}",
        base.len(),
        w.cols.len(),
        rss_mio()
    );
}
