//! Synchronisation des chunks et des instantanés (lot F5).
//!
//! Vérifie sans GPU ni fenêtre, avec de vrais sockets en boucle locale :
//! - un invité dont la zone lointaine n'est pas encore chargée sur l'hôte reçoit les
//!   blocs modifiés de cette zone dès que ses colonnes sont prêtes (messages `Bloc`/
//!   `Blocs` existants, une seule fois par colonne) ;
//! - chaque invité reçoit un instantané filtré sur sa propre position (créatures et
//!   objets au sol proches de lui), avec le même format JSON et le même tick ;
//! - le garde-fou d'ordre des ticks dans `Game` et le filtrage par position sont
//!   aussi testés dans `src/game.rs` et `src/reseau.rs`.
//!
//! Le protocole V2 (version 2, messages et champs JSON), `monde.json` (52 clés),
//! `FANALRG1` et `joueurs/<uuid>.json` ne changent pas. Le dernier test, ignoré par
//! défaut, mesure les tailles et les temps avant/après en release.
use fanal::blocks::{ROCHE, TERRE};
use fanal::game::{Game, Meta};
use fanal::gen::{CS, SEA};
use fanal::items::{self, Stack};
use fanal::mobs::MOUTELLE;
use fanal::player::DT;
use fanal::profil_joueur::{ecrire_profil, identite_depuis_nom, ProfilJoueur};
use fanal::reseau::{BlocReseau, EntreeJoueur, EtatReseau, EvtInvite, Invite};
use fanal::session::SessionHote;
use fanal::world::Stage;
use glam::DVec3;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("fanal-f5-{}-{}-{nom}", std::process::id(), n));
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

/// Un point de terrain sec dans la fenêtre de chunks demandée.
fn point_sec_loin(g: &Game, cx0: i32, cx1: i32, cz0: i32, cz1: i32) -> (i32, i32, f32) {
    for cx in cx0..=cx1 {
        for cz in cz0..=cz1 {
            let (x, z) = (cx * CS + 16, cz * CS + 16);
            let s = g.world.gen.surf(x, z);
            if s.h > SEA as f32 + 2.0 {
                return (x, z, s.h);
            }
        }
    }
    panic!("aucun point de terrain sec trouvé ({cx0}..{cx1}, {cz0}..{cz1})");
}

fn profil_loin(dir: &Path, nom: &str, pos: DVec3) {
    let id = identite_depuis_nom(nom);
    let profil = ProfilJoueur {
        id,
        nom: nom.into(),
        pos: pos.into(),
        ..Default::default()
    };
    ecrire_profil(dir, &profil).expect("profil écrit");
}

fn bon_bloc(b: &BlocReseau, x: i32, y: i32, z: i32, s: u16) -> bool {
    b.x == x && b.y == y && b.z == z && b.s == s
}

/// Une colonne modifiée dans la zone lointaine d'un invité, pas encore chargée sur
/// l'hôte à l'accueil, part dès que l'hôte la charge — une seule fois.
#[test]
fn hote_synchronise_les_colonnes_d_une_zone_lointaine_apres_l_accueil() {
    let d = Dossier::neuf("colonnes-tardives");
    let dir = d.0.join("monde");
    std::fs::create_dir_all(&dir).unwrap();
    let rayon = 1;
    let mut g = Game::open(Some(dir.clone()), meta_essai("F5 colonnes"), rayon);
    g.world.desactiver_maillage();
    let (gx, gz, h) = point_sec_loin(&g, 8, 20, 0, 8);
    let pos = DVec3::new(gx as f64 + 0.5, h.round() as f64 + 1.02, gz as f64 + 0.5);
    // préparation : charger la colonne lointaine, y modifier un bloc, sauvegarder
    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin && !g.world.loaded(gx, gz) {
        g.world.stream(pos.x as f32, pos.z as f32);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        g.world.loaded(gx, gz),
        "colonne lointaine chargée pour la préparation"
    );
    let (x, y, z) = (gx, (h.round() as i32 + 1).clamp(1, 254), gz);
    let avant = g.world.get(x, y, z);
    let nouveau = if avant == ROCHE as u16 {
        TERRE as u16
    } else {
        ROCHE as u16
    };
    assert_ne!(avant, nouveau);
    g.world.set(x, y, z, nouveau);
    g.save();
    drop(g);

    let meta: Meta =
        serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(dir.clone()), meta, rayon);
    g.world.desactiver_maillage();
    g.joueurs[0].pl.fly = true;
    g.joueurs[0].pl.can_fly = true;
    profil_loin(&dir, "Lointain", pos);
    let mut session =
        SessionHote::demarrer_avec(&mut g, 0, "F5 colonnes", true, false).expect("hôte");
    let port = session.hote.port;
    let mut inv = Invite::connecter(&format!("127.0.0.1:{port}"), "Lointain").expect("invité");
    let mut id_invite: Option<u8> = None;
    let mut modifs_accueil: Option<Vec<BlocReseau>> = None;
    let mut recus: Vec<BlocReseau> = vec![];
    let mut synchronise = false;
    let mut tours = 0u32;
    let fin = Instant::now() + Duration::from_secs(90);
    while Instant::now() < fin {
        session.evenements(&mut g);
        if id_invite.is_none() {
            if let Some((id, _)) = session.hote.joueurs.iter().find(|(_, n)| n == "Lointain") {
                id_invite = Some(*id);
            }
        }
        while let Ok(evt) = inv.evts.try_recv() {
            match evt {
                EvtInvite::Bienvenue { id, modifs, .. } => {
                    id_invite = Some(id);
                    modifs_accueil = Some(modifs);
                }
                EvtInvite::Bloc(b) => recus.push(b),
                EvtInvite::Blocs(v) => recus.extend(v),
                _ => {}
            }
        }
        if let Some(id) = id_invite {
            if tours % 8 == 0 {
                inv.envoyer_entree(id, &EntreeJoueur::default());
            }
        }
        session.tick(&mut g, None, DT, DT, 1.0);
        tours += 1;
        if g.world.loaded(gx, gz) && recus.iter().any(|b| bon_bloc(b, x, y, z, nouveau)) {
            synchronise = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        synchronise,
        "le bloc modifié de la zone lointaine doit arriver après chargement de la colonne ({tours} tours)"
    );
    let accueil = modifs_accueil.expect("Bienvenue reçue");
    assert!(
        !accueil.iter().any(|b| b.x == x && b.y == y && b.z == z),
        "la colonne lointaine n'était pas chargée à l'accueil : {} bloc(s) reçus",
        accueil.len()
    );
    assert!(
        recus.iter().any(|b| bon_bloc(b, x, y, z, nouveau)),
        "le bloc modifié arrive par Bloc/Blocs après le chargement"
    );
    // une colonne déjà synchronisée n'est pas renvoyée aux ticks suivants
    std::thread::sleep(Duration::from_millis(30));
    while inv.evts.try_recv().is_ok() {}
    for _ in 0..80 {
        session.evenements(&mut g);
        if let Some(id) = id_invite {
            inv.envoyer_entree(id, &EntreeJoueur::default());
        }
        session.tick(&mut g, None, DT, DT, 1.0);
    }
    std::thread::sleep(Duration::from_millis(60));
    let mut renvois = 0;
    while let Ok(evt) = inv.evts.try_recv() {
        match evt {
            EvtInvite::Bloc(b) if bon_bloc(&b, x, y, z, nouveau) => renvois += 1,
            EvtInvite::Blocs(v) => {
                renvois += v.iter().filter(|b| bon_bloc(b, x, y, z, nouveau)).count()
            }
            _ => {}
        }
    }
    assert_eq!(
        renvois, 0,
        "une colonne déjà synchronisée n'est pas renvoyée"
    );
    drop(inv);
}

/// Deux invités réels à des positions éloignées : chacun reçoit un instantané filtré
/// sur sa propre zone (ses créatures et objets au sol, pas ceux de l'autre).
#[test]
fn instantanes_filtres_par_joueur_envoyes_aux_invites() {
    let d = Dossier::neuf("instantanes-filtres");
    let dir = d.0.join("monde");
    std::fs::create_dir_all(&dir).unwrap();
    let rayon = 1;
    let mut g = Game::open(Some(dir.clone()), meta_essai("F5 instantanes"), rayon);
    g.world.desactiver_maillage();
    g.joueurs[0].pl.fly = true;
    g.joueurs[0].pl.can_fly = true;
    let (ax, az, ah) = point_sec_loin(&g, 8, 20, 0, 8);
    let (bx, bz, bh) = point_sec_loin(&g, 8, 20, 20, 28);
    let a = DVec3::new(ax as f64 + 0.5, ah.round() as f64 + 1.02, az as f64 + 0.5);
    let b = DVec3::new(bx as f64 + 0.5, bh.round() as f64 + 1.02, bz as f64 + 0.5);
    let hote_pos = g.joueurs[0].pl.pos;
    profil_loin(&dir, "Alpha", a);
    profil_loin(&dir, "Beta", b);
    // 4 créatures et 3 objets au sol près de chaque joueur (hôte, Alpha, Beta)
    for p in [hote_pos, a, b] {
        for k in 0..4 {
            g.spawn(MOUTELLE, p + DVec3::new(1.0 + k as f64, 0.5, 1.0));
        }
        for k in 0..3 {
            g.spill(
                p + DVec3::new(-1.0 - k as f64, 0.5, -1.0),
                Stack::new(items::BAIES, 1),
            );
        }
    }
    let mut session =
        SessionHote::demarrer_avec(&mut g, 0, "F5 instantanes", true, false).expect("hôte");
    let port = session.hote.port;
    let mut inv_a = Invite::connecter(&format!("127.0.0.1:{port}"), "Alpha").expect("invité Alpha");
    let mut inv_b = Invite::connecter(&format!("127.0.0.1:{port}"), "Beta").expect("invité Beta");
    let (mut id_a, mut id_b) = (None::<u8>, None::<u8>);
    let (mut etat_a, mut etat_b) = (None::<EtatReseau>, None::<EtatReseau>);
    let mut tours = 0u32;
    let fin = Instant::now() + Duration::from_secs(90);
    while Instant::now() < fin && (etat_a.is_none() || etat_b.is_none()) {
        session.evenements(&mut g);
        for (id, nom) in &session.hote.joueurs {
            match nom.as_str() {
                "Alpha" => id_a = Some(*id),
                "Beta" => id_b = Some(*id),
                _ => {}
            }
        }
        while let Ok(evt) = inv_a.evts.try_recv() {
            match evt {
                EvtInvite::Bienvenue { id, .. } => id_a = Some(id),
                EvtInvite::Etat(e) => etat_a = Some(*e),
                _ => {}
            }
        }
        while let Ok(evt) = inv_b.evts.try_recv() {
            match evt {
                EvtInvite::Bienvenue { id, .. } => id_b = Some(id),
                EvtInvite::Etat(e) => etat_b = Some(*e),
                _ => {}
            }
        }
        if tours % 16 == 0 {
            if let Some(id) = id_a {
                inv_a.envoyer_entree(id, &EntreeJoueur::default());
            }
            if let Some(id) = id_b {
                inv_b.envoyer_entree(id, &EntreeJoueur::default());
            }
        }
        session.tick(&mut g, None, DT, DT, 1.0);
        tours += 1;
        std::thread::sleep(Duration::from_millis(2));
    }
    let id_a = id_a.expect("identifiant d'Alpha");
    let id_b = id_b.expect("identifiant de Beta");
    assert_ne!(id_a, id_b);
    let etat_a = etat_a.expect("instantané reçu par Alpha");
    let etat_b = etat_b.expect("instantané reçu par Beta");
    for (id, etat, ici) in [(id_a, &etat_a, a), (id_b, &etat_b, b)] {
        assert_eq!(
            etat.joueurs.len(),
            3,
            "hôte + deux invités dans l'instantané de {id}"
        );
        let moi = etat
            .joueurs
            .iter()
            .find(|j| j.id == id)
            .expect("joueur local présent");
        let p = DVec3::from(moi.pos);
        assert!(
            (p.x - ici.x).abs() < 1.0 && (p.z - ici.z).abs() < 1.0,
            "position horizontale de l'invité {id} : {p:?} attendue près de {ici:?}"
        );
        assert_eq!(
            etat.mobs.len(),
            4,
            "seules les 4 créatures proches de l'invité {id}"
        );
        assert!(
            etat.mobs
                .iter()
                .all(|m| (DVec3::from(m.p) - ici).length() <= 90.0),
            "aucune créature lointaine pour {id}"
        );
        let drops = etat
            .drops
            .iter()
            .filter(|d| (DVec3::from(d.p) - ici).length() < 48.0)
            .count();
        assert_eq!(
            etat.drops.len(),
            drops,
            "seuls les objets proches de l'invité {id}"
        );
        assert_eq!(drops, 3, "les 3 objets au sol de la zone de {id}");
    }
    assert!(
        etat_a
            .mobs
            .iter()
            .all(|m| (DVec3::from(m.p) - b).length() > 90.0),
        "Alpha ne reçoit pas les créatures de la zone de Beta"
    );
    assert!(
        etat_b
            .mobs
            .iter()
            .all(|m| (DVec3::from(m.p) - a).length() > 90.0),
        "Beta ne reçoit pas les créatures de la zone d'Alpha"
    );
    drop(inv_a);
    drop(inv_b);
}

/// Mesure manuelle de la synchronisation F5, ignorée par défaut.
///
/// `cargo test --release --locked --test synchro_f5 -- --ignored --nocapture`
///
/// Un seul processus, sans rendu ni GPU : 4 joueurs actifs espacés de 64 chunks,
/// 16 créatures et 24 objets au sol autour de chacun, 8 colonnes modifiées
/// (5 blocs chacune) réparties dans les 4 zones. Valeurs indicatives.
#[test]
#[ignore = "outil de mesure manuel (release recommandé)"]
fn bench_synchro_f5() {
    let iters = 200usize;
    let rayon = 2i32;
    let meta = Meta {
        name: "Banc F5".into(),
        seed: 7,
        fresh: true,
        ..Default::default()
    };
    let mut g = Game::open(None, meta, rayon);
    g.world.desactiver_maillage();
    let pos: Vec<DVec3> = (0..4)
        .map(|i| DVec3::new(i as f64 * 64.0 * CS as f64 + 8.5, 100.0, 8.5))
        .collect();
    for (i, p) in pos.iter().enumerate() {
        if i > 0 {
            g.assurer_joueur(i);
        }
        g.joueurs[i].pl.pos = *p;
        g.joueurs[i].pl.prev = *p;
    }
    // chargement des 4 zones comme en jeu (F4), sans rendu ni maillage
    let centres: Vec<(f32, f32)> = pos.iter().map(|p| (p.x as f32, p.z as f32)).collect();
    let fin = Instant::now() + Duration::from_secs(180);
    while Instant::now() < fin {
        g.world.stream_autour(&centres);
        if !g.world.busy()
            && pos
                .iter()
                .all(|p| g.world.loaded(p.x.floor() as i32, p.z.floor() as i32))
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        pos.iter()
            .all(|p| g.world.loaded(p.x.floor() as i32, p.z.floor() as i32)),
        "zones des 4 joueurs non chargées"
    );
    for (i, p) in pos.iter().enumerate() {
        for k in 0..16 {
            let a = k as f64 * 0.39 + i as f64;
            g.spawn(MOUTELLE, *p + DVec3::new(a.cos() * 8.0, 0.5, a.sin() * 8.0));
        }
        for k in 0..24 {
            let a = k as f64 * 0.27 + i as f64;
            g.spill(
                *p + DVec3::new(a.cos() * 10.0, 0.5, a.sin() * 10.0),
                Stack::new(items::BAIES, 1),
            );
        }
    }
    // mesures des instantanés : complet (diffusé à tous aujourd'hui) contre filtré
    let mut base_bytes = 0usize;
    let mut filtered_bytes = [0usize; 3];
    let mut base_build_ns = 0u128;
    let mut filtered_build_ns = 0u128;
    let mut base_ser_ns = 0u128;
    let mut filtered_ser_ns = 0u128;
    let mut base_counts = (0usize, 0usize);
    let mut filtered_counts = [(0usize, 0usize); 3];
    for _ in 0..iters {
        let t = Instant::now();
        let b = g.etat_reseau();
        base_build_ns += t.elapsed().as_nanos();
        let t = Instant::now();
        let jb = serde_json::to_vec(&b).unwrap();
        base_ser_ns += t.elapsed().as_nanos();
        base_bytes = jb.len();
        base_counts = (b.mobs.len(), b.drops.len());
        let t = Instant::now();
        let ps = g.etats_reseau_pour(&[1, 2, 3]);
        filtered_build_ns += t.elapsed().as_nanos();
        let t = Instant::now();
        for (k, (_, e)) in ps.iter().enumerate() {
            let j = serde_json::to_vec(e).unwrap();
            filtered_bytes[k] = j.len();
            filtered_counts[k] = (e.mobs.len(), e.drops.len());
        }
        filtered_ser_ns += t.elapsed().as_nanos();
    }
    let fb: usize = filtered_bytes.iter().sum();
    let bb3 = base_bytes * 3;
    let gain = 100.0 * (1.0 - fb as f64 / bb3.max(1) as f64);
    println!(
        "BENCH F5 instantanes base_bytes={base_bytes} filtered_bytes={filtered_bytes:?} broadcast_3={bb3} filtered_3={fb} gain_pct={gain:.1} base_build_us={:.1} filtered_build_us={:.1} base_ser_us={:.1} filtered_ser_us={:.1} base_counts={base_counts:?} filtered_counts={filtered_counts:?} debit_base_kio_s_30hz={:.1} debit_filtre_kio_s_30hz={:.1}",
        filtered_build_ns as f64 / 1000.0 / iters as f64,
        base_build_ns as f64 / 1000.0 / iters as f64,
        base_ser_ns as f64 / 1000.0 / iters as f64,
        filtered_ser_ns as f64 / 1000.0 / iters as f64,
        bb3 as f64 * 30.0 / 1024.0,
        fb as f64 * 30.0 / 1024.0,
    );

    // modifications : 2 colonnes par zone (5 blocs chacune), colonnes prêtes
    let mut modifs = 0usize;
    for (i, p) in pos.iter().enumerate() {
        let (cx, cz) = ((p.x as i32) >> 5, (p.z as i32) >> 5);
        for dx in [0, 1] {
            let (col_x, col_z) = (cx + dx, cz);
            assert!(
                g.world
                    .cols
                    .get(&(col_x, col_z))
                    .is_some_and(|c| c.stage == Stage::Lit),
                "colonne ({col_x}, {col_z}) non prête pour la mesure"
            );
            for k in 0..5 {
                let (x, y, z) = (col_x * CS + 4, 100 + k, col_z * CS + 4 + i as i32);
                let avant = g.world.get(x, y, z);
                let nouveau = if avant == ROCHE as u16 {
                    TERRE as u16
                } else {
                    ROCHE as u16
                };
                g.world.set(x, y, z, nouveau);
                modifs += 1;
            }
        }
    }
    let t = Instant::now();
    let tous = g.blocs_modifies();
    let tous_us = t.elapsed().as_secs_f64() * 1e6;
    let tous_octets = serde_json::to_vec(&tous).unwrap().len();
    let t = Instant::now();
    let un = g.blocs_modifies_autour(pos[1], rayon);
    let un_us = t.elapsed().as_secs_f64() * 1e6;
    let un_octets = serde_json::to_vec(&un).unwrap().len();
    let t = Instant::now();
    let mut vus = 0usize;
    for _ in 0..iters {
        vus += g
            .colonnes_modifiees_autour(pos[1], rayon)
            .iter()
            .map(|(_, v)| v.len())
            .sum::<usize>();
    }
    let scan_us = t.elapsed().as_secs_f64() * 1e6 / iters as f64;
    println!(
        "BENCH F5 accueil modifs={modifs} blocs_tous={} blocs_filtres={} octets_tous={tous_octets} octets_filtres={un_octets} gain_pct={:.1} tous_us={tous_us:.1} filtre_us={un_us:.1} scan_us={scan_us:.1} vus={vus}",
        tous.len(),
        un.len(),
        100.0 * (1.0 - un.len() as f64 / tous.len().max(1) as f64),
    );
}
