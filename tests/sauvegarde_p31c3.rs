//! Compatibilité des sauvegardes après déplacement de `Stack`, `Furnace`, `NefS` et
//! des messages réseau (lot P3.1-C3).
//!
//! Le test ordinaire crée un monde, y met des objets (sac, coffre, fourneau, néf),
//! modifie des blocs, sauvegarde, relit une copie, la sauvegarde à nouveau et la relit.
//! Deux tests ignorés servent à comparer une sauvegarde réellement créée avant le lot :
//! `FANAL_P31C3_REF=/chemin` avec `--ignored` pour créer puis relire une copie.
use fanal::blocks::{BRIQUE, COEUR, COFFRE, FOURNEAU, PL_AUBIER, TERRE, VERRE};
use fanal::game::{Game, Meta};
use fanal::items::{self, Stack};
use fanal::nef::{Nef, NefS};
use fanal::player::DT;
use fanal::survie::{key, Furnace};
use glam::{DVec3, IVec3};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fanal-sauvegarde-p31c3-{}-{}-{nom}",
            std::process::id(),
            n
        ));
        let _ = std::fs::remove_dir_all(&p);
        Dossier(p)
    }
}
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn copier(source: &Path, cible: &Path) {
    std::fs::create_dir_all(cible).unwrap();
    for e in std::fs::read_dir(source).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        let d = cible.join(e.file_name());
        if p.is_dir() {
            copier(&p, &d);
        } else {
            std::fs::copy(&p, &d).unwrap();
        }
    }
}

fn attendre_colonne(g: &mut Game, x: i32, z: i32) {
    let fin = Instant::now() + Duration::from_secs(30);
    while !g.world.loaded(x, z) && Instant::now() < fin {
        g.world.stream(x as f32 + 0.5, z as f32 + 0.5);
        std::thread::sleep(Duration::from_millis(2));
    }
    assert!(g.world.loaded(x, z), "colonne ({x}, {z}) non chargée");
}

fn fourneau_test() -> Furnace {
    Furnace {
        s: [
            Stack::new(items::CUIVRE_BRUT, 5),
            Stack::new(items::HOUILLE, 2),
            Stack::new(items::L_CUIVRE, 1),
        ],
        burn: 12.5,
        burn_max: 80.0,
        cook: 2.25,
    }
}

fn coffre_test() -> Vec<Stack> {
    let mut c = vec![Stack::default(); 27];
    c[0] = Stack::new(PL_AUBIER as u16, 9);
    c[5] = Stack::new(items::L_CUIVRE, 3);
    c[26] = Stack::new(items::HOUILLE, 17);
    c
}

fn nef_test() -> NefS {
    NefS {
        pos: [20.0, 108.0, 20.0],
        blocks: vec![
            ([0, 0, 0], COEUR as u16),
            ([1, 0, 0], PL_AUBIER as u16),
            ([0, 0, 1], VERRE as u16),
        ],
        chests: vec![(
            [1, 0, 0],
            vec![Stack::new(items::ECLAT, 4), Stack::default()],
        )],
        furnaces: vec![(
            [0, 0, 1],
            Furnace {
                s: [
                    Stack::new(items::FER_BRUT, 2),
                    Stack::new(items::HOUILLE, 1),
                    Stack::default(),
                ],
                burn: 20.0,
                burn_max: 80.0,
                cook: 0.5,
            },
        )],
    }
}

/// Crée le monde de référence dans `dir` (dossier vide) et le sauvegarde.
fn creer_monde(dir: &Path) {
    let meta = Meta {
        name: "Sauvegarde P3.1-C3".into(),
        seed: 7,
        fresh: false,
        pos: [8.5, 100.0, 8.5],
        spawn: [8.5, 100.0, 8.5],
        ..Default::default()
    };
    let mut g = Game::open(Some(dir.to_path_buf()), meta, 1);
    g.world.desactiver_maillage();
    attendre_colonne(&mut g, 8, 8);
    g.pl.pos = DVec3::new(8.5, 100.0, 8.5);
    g.pl.prev = g.pl.pos;
    // blocs modifiés (positions fixes dans la colonne 0,0)
    g.world.set(9, 100, 9, VERRE as u16);
    g.world.set(10, 100, 9, TERRE as u16);
    g.world.set(11, 100, 9, BRIQUE as u16);
    // coffre et fourneau dans le monde
    let pc = IVec3::new(8, 100, 10);
    let pf = IVec3::new(8, 100, 11);
    g.world.set(pc.x, pc.y, pc.z, COFFRE as u16);
    g.world.set(pf.x, pf.y, pf.z, FOURNEAU as u16);
    g.chests.insert(key(pc), coffre_test());
    g.furnaces.insert(key(pf), fourneau_test());
    // sac et équipement
    g.inv[0] = Stack::new(items::BAIES, 12);
    g.inv[1] = Stack::new(PL_AUBIER as u16, 7);
    g.inv[2] = Stack {
        id: items::tool_id(1, 0),
        n: 1,
        d: 37,
    };
    g.inv[35] = Stack::new(items::L_CUIVRE, 64);
    g.sel = 1;
    g.equipped[0] = Stack::new(items::MANTEAU_F, 1);
    g.equipped[1] = Stack::new(items::FANAL, 1);
    // néf en vol avec coffre et fourneau
    g.nefs.push(Nef::load(&nef_test()));
    // un pas de simulation ne doit pas être nécessaire : sauvegarde directe
    g.save();
    assert!(g.derniere_sauvegarde_ok, "sauvegarde initiale");
}

fn nef_normalisee(n: &NefS) -> NefS {
    let mut c = n.clone();
    c.blocks.sort_by_key(|b| b.0);
    c.chests.sort_by_key(|b| b.0);
    c.furnaces.sort_by_key(|b| b.0);
    c
}

fn verifier(g: &Game) {
    assert_eq!(g.world.get(9, 100, 9), VERRE as u16);
    assert_eq!(g.world.get(10, 100, 9), TERRE as u16);
    assert_eq!(g.world.get(11, 100, 9), BRIQUE as u16);
    assert_eq!(g.world.get(8, 100, 10), COFFRE as u16);
    assert_eq!(g.world.get(8, 100, 11), FOURNEAU as u16);

    assert_eq!(g.inv.len(), 36);
    assert_eq!(g.inv[0], Stack::new(items::BAIES, 12));
    assert_eq!(g.inv[1], Stack::new(PL_AUBIER as u16, 7));
    assert_eq!(
        g.inv[2],
        Stack {
            id: items::tool_id(1, 0),
            n: 1,
            d: 37,
        }
    );
    assert_eq!(g.inv[35], Stack::new(items::L_CUIVRE, 64));
    assert_eq!(g.sel, 1);
    assert_eq!(g.equipped[0], Stack::new(items::MANTEAU_F, 1));
    assert_eq!(g.equipped[1], Stack::new(items::FANAL, 1));

    let pc = key(IVec3::new(8, 100, 10));
    let coffre = g.chests.get(&pc).expect("coffre relu");
    assert_eq!(coffre.len(), 27);
    assert_eq!(coffre[0], Stack::new(PL_AUBIER as u16, 9));
    assert_eq!(coffre[5], Stack::new(items::L_CUIVRE, 3));
    assert_eq!(coffre[26], Stack::new(items::HOUILLE, 17));
    assert!(coffre[1].empty());

    let pf = key(IVec3::new(8, 100, 11));
    let f = g.furnaces.get(&pf).expect("fourneau relu");
    let attendu = fourneau_test();
    assert_eq!(f.s, attendu.s);
    assert_eq!((f.burn, f.burn_max, f.cook), (12.5, 80.0, 2.25));

    assert_eq!(g.nefs.len(), 1);
    let n = nef_normalisee(&g.nefs[0].store());
    let a = nef_normalisee(&nef_test());
    assert_eq!(n.pos, a.pos);
    assert_eq!(n.blocks, a.blocks);
    assert_eq!(n.chests, a.chests);
    assert_eq!(n.furnaces, a.furnaces);
}

fn relire_verifier_sauver(dir: &Path) {
    let meta: Meta =
        serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(dir.to_path_buf()), meta, 1);
    g.world.desactiver_maillage();
    attendre_colonne(&mut g, 8, 8);
    verifier(&g);
    // un pas neutre de simulation, puis sauvegarde sur la copie
    g.update(None, DT, 1.0);
    g.save();
    assert!(g.derniere_sauvegarde_ok, "seconde sauvegarde");
}

#[test]
fn sauvegarde_objets_conteneurs_fours_et_nefs_aller_retour() {
    let d = Dossier::neuf("source");
    std::fs::create_dir_all(&d.0).unwrap();
    creer_monde(&d.0);
    let copie = Dossier::neuf("copie");
    copier(&d.0, &copie.0);

    // relire la copie, vérifier, sauvegarder sur place, relire une seconde fois
    relire_verifier_sauver(&copie.0);
    let regions_avant = std::fs::read(copie.0.join("regions").join("r.0.0.fnl")).unwrap();
    relire_verifier_sauver(&copie.0);
    let regions_apres = std::fs::read(copie.0.join("regions").join("r.0.0.fnl")).unwrap();
    assert_eq!(
        regions_avant, regions_apres,
        "les régions ne changent pas entre deux relectures sans modification"
    );
    // l'original n'a pas été touché par les relectures
    let meta: Meta =
        serde_json::from_slice(&std::fs::read(d.0.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(d.0.clone()), meta, 1);
    g.world.desactiver_maillage();
    attendre_colonne(&mut g, 8, 8);
    verifier(&g);
}

fn dossier_reference() -> PathBuf {
    PathBuf::from(
        std::env::var("FANAL_P31C3_REF")
            .expect("définir FANAL_P31C3_REF sur un dossier de référence"),
    )
}

/// Crée une sauvegarde de référence à conserver avant le lot (test ignoré).
#[test]
#[ignore = "outil manuel : définir FANAL_P31C3_REF sur un dossier vide"]
fn reference_p31c3_creer() {
    let dir = dossier_reference();
    assert!(!dir.exists(), "le dossier de référence doit être neuf");
    std::fs::create_dir_all(&dir).unwrap();
    creer_monde(&dir);
    println!("Référence P3.1-C3 créée : {}", dir.display());
}

/// Relit une copie de la sauvegarde de référence après le lot (test ignoré).
#[test]
#[ignore = "outil manuel : définir FANAL_P31C3_REF sur une copie de la référence"]
fn reference_p31c3_relire() {
    let dir = dossier_reference();
    relire_verifier_sauver(&dir);
    relire_verifier_sauver(&dir);
    println!("Référence P3.1-C3 relue : {}", dir.display());
}
