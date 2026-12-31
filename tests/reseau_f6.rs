//! Déconnexion, reconnexion avec reprise et robustesse réseau (lot F6).
//!
//! Vérifie sans GPU ni fenêtre, avec de vrais sockets en boucle locale, qu'un invité
//! coupé brutalement libère sa place, que son profil est sauvegardé, puis qu'une
//! reconnexion avec le même nom sur un autre numéro reprend son sac, sa santé, sa
//! position, ses morts et les blocs modifiés de sa zone, sans perturber les autres
//! invités. Les déconnexions pour inactivité, la saturation de `buf_out` TCP et les
//! trames partielles sont vérifiées dans `src/reseau.rs`. Protocole V2 et formats
//! (`monde.json`, `FANALRG1`, `joueurs/<uuid>.json`) inchangés.
use fanal::blocks::{ROCHE, TERRE};
use fanal::game::{Game, Meta};
use fanal::gen::{CS, SEA};
use fanal::items::{self, Stack};
use fanal::player::DT;
use fanal::profil_joueur::{chemin_profil, identite_depuis_nom, lire_profil};
use fanal::reseau::{BlocReseau, EntreeJoueur, EtatReseau, EvtInvite, Invite};
use fanal::session::SessionHote;
use glam::DVec3;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!("fanal-f6-{}-{}-{nom}", std::process::id(), n));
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

fn bon_bloc(b: &BlocReseau, x: i32, y: i32, z: i32, s: u16) -> bool {
    b.x == x && b.y == y && b.z == z && b.s == s
}

/// Alpha joue, modifie la zone lointaine, est coupé brutalement, son profil est écrit ;
/// Gamma reprend sa place ; Alpha revient avec le même nom sur le numéro 3 et retrouve
/// son profil et les blocs modifiés de sa zone.
#[test]
fn reconnexion_avec_un_autre_numero_reprend_profil_et_zone() {
    let d = Dossier::neuf("reconnexion");
    let dir = d.0.join("monde");
    std::fs::create_dir_all(&dir).unwrap();
    let rayon = 1;
    let meta_essai = Meta {
        name: "F6 reconnexion".into(),
        seed: 7,
        fresh: false,
        pos: [8.5, 100.0, 8.5],
        spawn: [8.5, 100.0, 8.5],
        ..Default::default()
    };
    // préparation : une colonne lointaine modifiée, sauvegardée puis rouverte
    let mut g = Game::open(Some(dir.clone()), meta_essai, rayon);
    g.world.desactiver_maillage();
    let (gx, gz, h) = point_sec_loin(&g, 8, 20, 0, 8);
    let pos_a = DVec3::new(gx as f64 + 0.5, h.round() as f64 + 1.02, gz as f64 + 0.5);
    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin && !g.world.loaded(gx, gz) {
        g.world.stream(pos_a.x as f32, pos_a.z as f32);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        g.world.loaded(gx, gz),
        "colonne lointaine chargée pour la préparation"
    );
    // bloc modifié dans la même colonne, à côté et au-dessus de la position du joueur
    // (ne pas remplacer le bloc d'air où il se tient : il pourrait chuter ou mourir)
    let (x, y, z) = (gx + 2, (h.round() as i32 + 2).clamp(1, 254), gz);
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
    let mut session =
        SessionHote::demarrer_avec(&mut g, 0, "F6 reconnexion", true, false).expect("hôte");
    let port = session.hote.port;
    let adresse = format!("127.0.0.1:{port}");
    let mut inv_a = Invite::connecter(&adresse, "Alpha").expect("invité Alpha");
    let mut inv_b = Invite::connecter(&adresse, "Beta").expect("invité Beta");
    let (mut id_a, mut id_b) = (None::<u8>, None::<u8>);
    let mut tours = 0u32;
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin && (id_a.is_none() || id_b.is_none()) {
        session.evenements(&mut g);
        while let Ok(evt) = inv_a.evts.try_recv() {
            if let EvtInvite::Bienvenue { id, .. } = evt {
                id_a = Some(id);
            }
        }
        while let Ok(evt) = inv_b.evts.try_recv() {
            if let EvtInvite::Bienvenue { id, .. } = evt {
                id_b = Some(id);
            }
        }
        if tours % 8 == 0 {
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
    let id_a = id_a.expect("Alpha accueilli");
    let id_b = id_b.expect("Beta accueilli");
    assert_ne!(id_a, id_b);

    // état d'Alpha chez l'hôte : sac, santé, faim, morts et position lointaine
    let pile = Stack::new(items::BAIES, 7);
    {
        let ja = &mut g.joueurs[id_a as usize];
        ja.pl.pos = pos_a;
        ja.pl.prev = pos_a;
        ja.pl.vel = glam::Vec3::ZERO;
        ja.pl.peak = pos_a.y;
        ja.pl.ground = false;
        ja.inv[0] = pile;
        ja.hp = 9.0;
        ja.food = 11.0;
        ja.deaths = 3;
    }
    // Alpha reçoit le bloc modifié de sa zone quand la colonne lointaine se charge
    let mut vu_bloc_a = false;
    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin {
        session.evenements(&mut g);
        while let Ok(evt) = inv_a.evts.try_recv() {
            match evt {
                EvtInvite::Bienvenue { modifs, .. } => {
                    vu_bloc_a |= modifs.iter().any(|b| bon_bloc(b, x, y, z, nouveau));
                }
                EvtInvite::Bloc(b) => vu_bloc_a |= bon_bloc(&b, x, y, z, nouveau),
                EvtInvite::Blocs(v) => {
                    vu_bloc_a |= v.iter().any(|b| bon_bloc(b, x, y, z, nouveau));
                }
                _ => {}
            }
        }
        inv_b.envoyer_entree(id_b, &EntreeJoueur::default());
        session.tick(&mut g, None, DT, DT, 1.0);
        if g.world.loaded(gx, gz) && vu_bloc_a {
            break;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(
        vu_bloc_a,
        "le bloc modifié de la zone lointaine arrive avant la coupure"
    );

    // coupure brutale d'Alpha : sa place est libérée et son profil est écrit
    drop(inv_a);
    let fin = Instant::now() + Duration::from_secs(15);
    while Instant::now() < fin && g.absents.get(id_a as usize).copied() != Some(true) {
        session.evenements(&mut g);
        inv_b.envoyer_entree(id_b, &EntreeJoueur::default());
        session.tick(&mut g, None, DT, DT, 1.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(g.absents[id_a as usize], "déconnexion d'Alpha traitée");
    assert!(
        session.hote.joueurs.iter().all(|(id, _)| *id != id_a),
        "place d'Alpha libérée"
    );
    let ident = identite_depuis_nom("Alpha");
    assert_eq!(g.identites_joueurs[id_a as usize], ident);
    let chemin = chemin_profil(&dir, &ident).expect("chemin du profil d'Alpha");
    assert!(chemin.is_file(), "profil Alpha écrit à la déconnexion");
    let profil = lire_profil(&dir, &ident).expect("profil Alpha relu");
    assert_eq!(profil.inv[0], pile, "sac sauvegardé");
    assert_eq!(profil.hp, 9.0, "santé sauvegardée");
    assert_eq!(profil.food, 11.0, "faim sauvegardée");
    assert_eq!(profil.deaths, 3, "morts sauvegardées");
    assert!(
        (profil.pos[0] - pos_a.x).abs() < 0.01
            && (profil.pos[1] - pos_a.y).abs() < 1.0
            && (profil.pos[2] - pos_a.z).abs() < 0.01,
        "position sauvegardée : {:?} (attendue près de {:?})",
        profil.pos,
        pos_a
    );
    let pos_sauvee = DVec3::from(profil.pos);

    // Gamma reprend le numéro 1 libéré : Alpha devra rejouer sur le numéro 3
    let mut inv_g = Invite::connecter(&adresse, "Gamma").expect("invité Gamma");
    let mut id_g = None::<u8>;
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin && id_g.is_none() {
        session.evenements(&mut g);
        while let Ok(evt) = inv_g.evts.try_recv() {
            if let EvtInvite::Bienvenue { id, .. } = evt {
                id_g = Some(id);
            }
        }
        inv_b.envoyer_entree(id_b, &EntreeJoueur::default());
        session.tick(&mut g, None, DT, DT, 1.0);
        std::thread::sleep(Duration::from_millis(2));
    }
    let id_g = id_g.expect("Gamma accueilli");
    assert_eq!(id_g, id_a, "Gamma prend le numéro libéré par Alpha");

    // Alpha se reconnecte avec le même nom : autre numéro, profil et zone repris
    let mut inv_a2 = Invite::connecter(&adresse, "Alpha").expect("invité Alpha reconnecté");
    let (mut id_a2, mut etat_a2, mut bloc_repris) = (None::<u8>, None::<EtatReseau>, false);
    let mut tours = 0u32;
    let fin = Instant::now() + Duration::from_secs(60);
    while Instant::now() < fin && (id_a2.is_none() || etat_a2.is_none() || !bloc_repris) {
        session.evenements(&mut g);
        while let Ok(evt) = inv_a2.evts.try_recv() {
            match evt {
                EvtInvite::Bienvenue { id, modifs, .. } => {
                    id_a2 = Some(id);
                    bloc_repris |= modifs.iter().any(|b| bon_bloc(b, x, y, z, nouveau));
                }
                EvtInvite::Bloc(b) => bloc_repris |= bon_bloc(&b, x, y, z, nouveau),
                EvtInvite::Blocs(v) => {
                    bloc_repris |= v.iter().any(|b| bon_bloc(b, x, y, z, nouveau));
                }
                EvtInvite::Etat(e) => etat_a2 = Some(*e),
                _ => {}
            }
        }
        if let Some(id) = id_a2 {
            if tours % 8 == 0 {
                inv_a2.envoyer_entree(id, &EntreeJoueur::default());
            }
        }
        inv_b.envoyer_entree(id_b, &EntreeJoueur::default());
        if tours % 8 == 0 {
            inv_g.envoyer_entree(id_g, &EntreeJoueur::default());
        }
        session.tick(&mut g, None, DT, DT, 1.0);
        tours += 1;
        std::thread::sleep(Duration::from_millis(2));
    }
    let id_a2 = id_a2.expect("Alpha reconnecté accueilli");
    assert_ne!(id_a2, id_a, "Alpha reçoit un autre numéro de joueur");
    assert_eq!(id_a2, 3, "seule place restante");
    assert_eq!(g.noms[id_a2 as usize], "Alpha");
    assert!(
        !g.absents[id_a2 as usize],
        "Alpha présent après reconnexion"
    );
    assert_eq!(g.identites_joueurs[id_a2 as usize], ident);
    let ja = &g.joueurs[id_a2 as usize];
    assert_eq!(ja.inv[0], pile, "sac repris depuis le profil");
    assert_eq!(ja.hp, 9.0, "santé reprise depuis le profil");
    assert_eq!(ja.food, 11.0, "faim reprise depuis le profil");
    assert_eq!(ja.deaths, 3, "morts reprises depuis le profil");
    assert!(
        (ja.pl.pos.x - pos_sauvee.x).abs() < 0.5 && (ja.pl.pos.z - pos_sauvee.z).abs() < 0.5,
        "position horizontale reprise : {:?} attendue près de {:?}",
        ja.pl.pos,
        pos_sauvee
    );
    assert!(
        bloc_repris,
        "le bloc modifié de la zone d'Alpha est renvoyé après la reconnexion"
    );
    let etat = etat_a2.expect("instantané reçu par Alpha reconnecté");
    assert_eq!(etat.joueurs.len(), 4, "hôte, Beta, Gamma et Alpha");
    assert!(
        etat.joueurs.iter().any(|j| j.id == id_b),
        "Beta toujours présent"
    );
    assert!(
        etat.joueurs.iter().any(|j| j.id == id_g),
        "Gamma toujours présent"
    );
    let moi = etat
        .joueurs
        .iter()
        .find(|j| j.id == id_a2)
        .expect("joueur local présent dans l'instantané");
    assert_eq!(moi.inv.first(), Some(&pile), "sac repris dans l'instantané");
    assert!(
        (moi.hp - 9.0).abs() < 1e-3,
        "santé reprise dans l'instantané : {}",
        moi.hp
    );
    drop(inv_a2);
    drop(inv_b);
    drop(inv_g);
}
