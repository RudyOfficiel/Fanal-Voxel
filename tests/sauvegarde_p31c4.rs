//! Compatibilité des sauvegardes pour le lot P3.1-C4 (préparation de `fanal-world`).
//!
//! Le test ordinaire crée un monde de référence avec des blocs modifiés dans plusieurs
//! colonnes et plusieurs régions (coordonnées positives et négatives), un inventaire,
//! un équipement, un coffre, un fourneau, une néf et une structure générée (premier
//! phare). Il relit une copie, vérifie, sauvegarde, relit une seconde fois et compare
//! les octets des régions. Deux tests ignorés créent puis relisent une référence
//! conservée hors du dépôt (`FANAL_P31C4_REF=/chemin`, avec `--ignored`).
use fanal::blocks::{BRIQUE, COEUR, COFFRE, FOURNEAU, FOYER, PL_AUBIER, TERRE, VERRE};
use fanal::game::{Game, Meta};
use fanal::gen::{seed_from, CS};
use fanal::items::{self, Stack};
use fanal::nef::{Nef, NefS};
use fanal::ruins;
use fanal::survie::{key, Furnace};
use glam::{DVec3, IVec3};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

/// Graine de la référence : le premier phare est en (48, 90, −86), colonne (1, −3).
const GRAINE: &str = "fanal";

struct Dossier(PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fanal-sauvegarde-p31c4-{}-{}-{nom}",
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

fn attendre_colonnes(g: &mut Game, cols: &[(i32, i32)]) {
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin {
        g.world.stream(px, pz);
        if cols
            .iter()
            .all(|&(cx, cz)| g.world.loaded(cx * CS + 1, cz * CS + 1))
        {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    for &(cx, cz) in cols {
        assert!(
            g.world.loaded(cx * CS + 1, cz * CS + 1),
            "colonne ({cx}, {cz}) non chargée"
        );
    }
}

/// Colonnes modifiées : (0,0) et (1,1) en région (0,0), (−1,0) en région (−1,0),
/// (1,−3) en région (0,−1) — celle qui porte aussi le phare généré.
const COLONNES: [(i32, i32); 4] = [(0, 0), (-1, 0), (1, -3), (1, 1)];
const REGIONS: [&str; 3] = ["r.0.0.fnl", "r.-1.0.fnl", "r.0.-1.fnl"];

/// Blocs modifiés : coordonnées positives, négatives, quatre colonnes.
const BLOCS: [(i32, i32, i32, u16); 8] = [
    (5, 110, 5, VERRE as u16),
    (6, 110, 5, TERRE as u16),
    (5, 110, 6, BRIQUE as u16),
    (-10, 110, 10, VERRE as u16),
    (-11, 110, 10, TERRE as u16),
    (60, 110, -74, BRIQUE as u16),
    (40, 110, 40, TERRE as u16),
    (40, 110, 41, VERRE as u16),
];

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

fn nef_normalisee(n: &NefS) -> NefS {
    let mut c = n.clone();
    c.blocks.sort_by_key(|b| b.0);
    c.chests.sort_by_key(|b| b.0);
    c.furnaces.sort_by_key(|b| b.0);
    c
}

/// Crée le monde de référence dans `dir` (dossier vide) et le sauvegarde.
fn creer_monde(dir: &Path) {
    let seed = seed_from(GRAINE);
    let gen = fanal::gen::Gen {
        seed,
        sans_ruines: false,
    };
    let f = ruins::first(&gen);
    let pos = [f[0] as f64 + 0.5, f[1] as f64 + 2.0, f[2] as f64 + 0.5];
    let meta = Meta {
        name: "Sauvegarde P3.1-C4".into(),
        seed,
        fresh: false,
        pos,
        spawn: pos,
        ..Default::default()
    };
    let mut g = Game::open(Some(dir.to_path_buf()), meta, 4);
    g.world.desactiver_maillage();
    attendre_colonnes(&mut g, &COLONNES);
    g.pl.pos = DVec3::from(pos);
    g.pl.prev = g.pl.pos;
    // structure générée : le foyer du premier phare est bien posé
    let foyer = ruins::foyer(ruins::first(&g.world.gen));
    assert_eq!(
        g.world.get(foyer[0], foyer[1], foyer[2]),
        FOYER as u16,
        "foyer du phare généré"
    );
    // blocs modifiés : chaque position doit différer du terrain naturel
    for (x, y, z, s) in BLOCS {
        let avant = g.world.get(x, y, z);
        assert_ne!(avant, s, "bloc naturel déjà égal en ({x}, {y}, {z})");
        g.world.set(x, y, z, s);
    }
    // coffre et fourneau dans le monde (colonne (0,0))
    let pc = IVec3::new(5, 111, 5);
    let pf = IVec3::new(6, 111, 5);
    assert_ne!(g.world.get(pc.x, pc.y, pc.z), COFFRE as u16);
    assert_ne!(g.world.get(pf.x, pf.y, pf.z), FOURNEAU as u16);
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
    g.save();
    assert!(g.derniere_sauvegarde_ok, "sauvegarde initiale");
}

fn verifier(g: &Game) {
    for (x, y, z, s) in BLOCS {
        assert_eq!(g.world.get(x, y, z), s, "bloc modifié ({x}, {y}, {z})");
    }
    let foyer = ruins::foyer(ruins::first(&g.world.gen));
    assert_eq!(
        g.world.get(foyer[0], foyer[1], foyer[2]),
        FOYER as u16,
        "foyer du phare après relecture"
    );
    assert_eq!(g.world.get(5, 111, 5), COFFRE as u16);
    assert_eq!(g.world.get(6, 111, 5), FOURNEAU as u16);
    assert_eq!(
        g.world.diff_entrees(),
        10,
        "registre P2.1 reconstruit après relecture (8 blocs + coffre + fourneau)"
    );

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

    let pc = key(IVec3::new(5, 111, 5));
    let coffre = g.chests.get(&pc).expect("coffre relu");
    assert_eq!(coffre.len(), 27);
    assert_eq!(coffre[0], Stack::new(PL_AUBIER as u16, 9));
    assert_eq!(coffre[5], Stack::new(items::L_CUIVRE, 3));
    assert_eq!(coffre[26], Stack::new(items::HOUILLE, 17));
    assert!(coffre[1].empty());

    let pf = key(IVec3::new(6, 111, 5));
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
    let mut g = Game::open(Some(dir.to_path_buf()), meta, 4);
    g.world.desactiver_maillage();
    attendre_colonnes(&mut g, &COLONNES);
    verifier(&g);
    g.save();
    assert!(g.derniere_sauvegarde_ok, "seconde sauvegarde");
}

#[test]
fn sauvegarde_p31c4_plusieurs_regions_aller_retour() {
    let d = Dossier::neuf("source");
    std::fs::create_dir_all(&d.0).unwrap();
    creer_monde(&d.0);
    for r in REGIONS {
        assert!(
            d.0.join("regions").join(r).is_file(),
            "région {r} écrite par la sauvegarde initiale"
        );
    }
    let originaux: Vec<(String, Vec<u8>)> = std::iter::once("monde.json".to_string())
        .chain(REGIONS.iter().map(|r| format!("regions/{r}")))
        .map(|p| (p.clone(), std::fs::read(d.0.join(&p)).unwrap()))
        .collect();

    let copie = Dossier::neuf("copie");
    copier(&d.0, &copie.0);

    // relire la copie, vérifier, sauvegarder sur place, relire une seconde fois
    relire_verifier_sauver(&copie.0);
    let regions_avant: Vec<_> = REGIONS
        .iter()
        .map(|r| lire_region(&copie.0.join("regions").join(r)))
        .collect();
    relire_verifier_sauver(&copie.0);
    let regions_apres: Vec<_> = REGIONS
        .iter()
        .map(|r| lire_region(&copie.0.join("regions").join(r)))
        .collect();
    assert!(
        regions_avant == regions_apres,
        "le contenu des régions ne change pas entre deux relectures sans modification"
    );

    // l'original n'a pas été touché par les relectures sur la copie
    for (p, avant) in &originaux {
        let apres = std::fs::read(d.0.join(p)).unwrap();
        assert_eq!(&apres, avant, "fichier original modifié : {p}");
    }
}

/// Contenu d'un fichier de région : colonnes indexées par (x, z) et données compressées.
/// L'ordre d'écriture des colonnes dans un fichier de région n'est pas garanti (table de
/// hachage) : on compare le contenu, pas l'ordre des octets du fichier.
fn lire_region(p: &Path) -> std::collections::BTreeMap<(i32, i32), Vec<u8>> {
    let d = std::fs::read(p).unwrap();
    assert_eq!(&d[..8], b"FANALRG1");
    let mut m = std::collections::BTreeMap::new();
    let mut o = 8;
    while o < d.len() {
        let x = i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let z = i32::from_le_bytes(d[o + 4..o + 8].try_into().unwrap());
        let n = i32::from_le_bytes(d[o + 8..o + 12].try_into().unwrap()) as usize;
        m.insert((x, z), d[o + 12..o + 12 + n].to_vec());
        o += 12 + n;
    }
    m
}

fn dossier_reference() -> PathBuf {
    PathBuf::from(
        std::env::var("FANAL_P31C4_REF")
            .expect("définir FANAL_P31C4_REF sur un dossier de référence"),
    )
}

/// Crée une sauvegarde de référence à conserver avant le lot (test ignoré).
#[test]
#[ignore = "outil manuel : définir FANAL_P31C4_REF sur un dossier vide"]
fn reference_p31c4_creer() {
    let dir = dossier_reference();
    assert!(!dir.exists(), "le dossier de référence doit être neuf");
    std::fs::create_dir_all(&dir).unwrap();
    creer_monde(&dir);
    println!("Référence P3.1-C4 créée : {}", dir.display());
}

/// Relit une copie de la sauvegarde de référence après le lot (test ignoré).
#[test]
#[ignore = "outil manuel : définir FANAL_P31C4_REF sur une copie de la référence"]
fn reference_p31c4_relire() {
    let dir = dossier_reference();
    relire_verifier_sauver(&dir);
    relire_verifier_sauver(&dir);
    println!("Référence P3.1-C4 relue : {}", dir.display());
}
