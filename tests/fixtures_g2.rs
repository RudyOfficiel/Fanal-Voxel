//! Fixtures durables de sauvegarde (lot G2).
//!
//! Deux sauvegardes de référence sont versionnées dans `tests/fixtures/` :
//! `sauvegarde_p31c3` (une région, une colonne) et `sauvegarde_p31c4` (trois régions,
//! quatre colonnes, phare généré). Elles sont relues sans variable d'environnement ni
//! test ignoré, sur une copie temporaire ; la fixture d'origine n'est jamais ouverte
//! en écriture. Provenance, empreintes et procédure de régénération :
//! `docs/G2-FIXTURES-DURABLES.md`.
use fanal::blocks::{BRIQUE, COEUR, COFFRE, FOURNEAU, FOYER, PL_AUBIER, TERRE, VERRE};
use fanal::game::{Game, Meta};
use fanal::gen::{seed_from, CS};
use fanal::items::{self, Stack};
use fanal::nef::NefS;
use fanal::ruins;
use fanal::survie::{key, Furnace};
use glam::IVec3;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

static COMPTEUR: AtomicU32 = AtomicU32::new(0);

const C3: &str = "sauvegarde_p31c3";
const C4: &str = "sauvegarde_p31c4";

/// Empreintes SHA-256 des fichiers versionnés (octets exacts, table dans
/// `docs/G2-FIXTURES-DURABLES.md`).
const FICHIERS_C3: [(&str, &str); 2] = [
    (
        "monde.json",
        "e9ebd390a08d9e939ab94b575ae91860b4b74db2e23884ea7880f49051d52828",
    ),
    (
        "regions/r.0.0.fnl",
        "aa10881de1f1920a471510ce65c89817b7d3cf5bc46056228ab526fd4e86c6b7",
    ),
];
const FICHIERS_C4: [(&str, &str); 4] = [
    (
        "monde.json",
        "8c4fe1944be863966490547fec4b0f88bc0205f459081476767e24ab7922f894",
    ),
    (
        "regions/r.-1.0.fnl",
        "dbba0d0f5c3f118f4b1bf2b3f8f45f66ec944793f9921b1a838068e74af2563c",
    ),
    (
        "regions/r.0.-1.fnl",
        "d3e32a3122fab145188d207adb396e23b6aa9c58f450cc45fb2884a424f6c925",
    ),
    (
        "regions/r.0.0.fnl",
        "d94b0e30303e1893d6032b998009a9587363ee31106fcb36a034e7b4b446849d",
    ),
];

/// Blocs modifiés de la référence C4 : coordonnées positives et négatives, quatre
/// colonnes, trois régions.
const BLOCS_C4: [(i32, i32, i32, u16); 8] = [
    (5, 110, 5, VERRE as u16),
    (6, 110, 5, TERRE as u16),
    (5, 110, 6, BRIQUE as u16),
    (-10, 110, 10, VERRE as u16),
    (-11, 110, 10, TERRE as u16),
    (60, 110, -74, BRIQUE as u16),
    (40, 110, 40, TERRE as u16),
    (40, 110, 41, VERRE as u16),
];

struct Dossier(PathBuf);

impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let n = COMPTEUR.fetch_add(1, Ordering::Relaxed);
        let p = std::env::temp_dir().join(format!(
            "fanal-fixtures-g2-{}-{}-{nom}",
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

fn dossier_fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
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

/// Chemins relatifs (séparateur `/`) de tous les fichiers sous `racine`, triés.
fn lister_fichiers(racine: &Path) -> Vec<String> {
    fn parcourir(base: &Path, dir: &Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            if p.is_dir() {
                parcourir(base, &p, out);
            } else {
                let rel = p.strip_prefix(base).unwrap();
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut v = vec![];
    parcourir(racine, racine, &mut v);
    v.sort();
    v
}

fn empreintes(racine: &Path) -> BTreeMap<String, String> {
    lister_fichiers(racine)
        .into_iter()
        .map(|rel| {
            let brut = std::fs::read(racine.join(&rel)).unwrap();
            (rel, sha256_hex(&brut))
        })
        .collect()
}

/// SHA-256 local au test, sans dépendance ajoutée ; vérifié sur des vecteurs connus.
fn sha256_hex(data: &[u8]) -> String {
    sha256(data).iter().map(|o| format!("{o:02x}")).collect()
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (i, mot) in chunk.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*mot);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (hv, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *hv = hv.wrapping_add(v);
        }
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// Contenu d'un fichier de région : colonnes indexées par (x, z) et données compressées.
/// L'ordre d'écriture des colonnes dans un fichier de région n'est pas garanti (table de
/// hachage) : on compare le contenu, pas l'ordre des octets du fichier.
fn lire_region(p: &Path) -> BTreeMap<(i32, i32), Vec<u8>> {
    let d = std::fs::read(p).unwrap();
    assert_eq!(&d[..8], b"FANALRG1", "en-tête de {}", p.display());
    let mut m = BTreeMap::new();
    let mut o = 8;
    while o < d.len() {
        assert!(o + 12 <= d.len(), "entrée tronquée dans {}", p.display());
        let x = i32::from_le_bytes(d[o..o + 4].try_into().unwrap());
        let z = i32::from_le_bytes(d[o + 4..o + 8].try_into().unwrap());
        let n = i32::from_le_bytes(d[o + 8..o + 12].try_into().unwrap());
        assert!(n >= 0, "longueur négative dans {}", p.display());
        let debut = o + 12;
        let fin = debut + n as usize;
        assert!(fin <= d.len(), "entrée tronquée dans {}", p.display());
        assert!(
            m.insert((x, z), d[debut..fin].to_vec()).is_none(),
            "colonne ({x}, {z}) en double dans {}",
            p.display()
        );
        o = fin;
    }
    m
}

/// Contenu de tous les fichiers `regions/*.fnl` d'un monde.
fn etat_regions(dir: &Path) -> BTreeMap<String, BTreeMap<(i32, i32), Vec<u8>>> {
    let mut etat = BTreeMap::new();
    for e in std::fs::read_dir(dir.join("regions")).unwrap() {
        let e = e.unwrap();
        let nom = e.file_name().to_string_lossy().into_owned();
        if nom.ends_with(".fnl") {
            etat.insert(nom, lire_region(&e.path()));
        } else {
            panic!("fichier inattendu dans regions/ : {nom}");
        }
    }
    etat
}

fn attendre_colonnes(g: &mut Game, colonnes: &[(i32, i32)]) {
    let (px, pz) = (g.pl.pos.x as f32, g.pl.pos.z as f32);
    let fin = Instant::now() + Duration::from_secs(30);
    while Instant::now() < fin {
        g.world.stream(px, pz);
        if colonnes
            .iter()
            .all(|&(cx, cz)| g.world.loaded(cx * CS + 1, cz * CS + 1))
        {
            return;
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    for &(cx, cz) in colonnes {
        assert!(
            g.world.loaded(cx * CS + 1, cz * CS + 1),
            "colonne ({cx}, {cz}) non chargée"
        );
    }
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

/// Blocs modifiés, coffre, fourneau, sac, équipement et néf communs aux deux références.
fn verifier_commun(
    g: &Game,
    blocs: &[(i32, i32, i32, u16)],
    pc: (i32, i32, i32),
    pf: (i32, i32, i32),
) {
    for &(x, y, z, s) in blocs {
        assert_eq!(g.world.get(x, y, z), s, "bloc modifié ({x}, {y}, {z})");
    }
    assert_eq!(g.world.get(pc.0, pc.1, pc.2), COFFRE as u16);
    assert_eq!(g.world.get(pf.0, pf.1, pf.2), FOURNEAU as u16);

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

    let coffre = g.chests.get(&pc).expect("coffre relu");
    assert_eq!(coffre.len(), 27);
    assert_eq!(coffre[0], Stack::new(PL_AUBIER as u16, 9));
    assert_eq!(coffre[5], Stack::new(items::L_CUIVRE, 3));
    assert_eq!(coffre[26], Stack::new(items::HOUILLE, 17));
    assert!(coffre[1].empty());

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

fn verifier_c3(g: &Game) {
    verifier_commun(
        g,
        &[
            (9, 100, 9, VERRE as u16),
            (10, 100, 9, TERRE as u16),
            (11, 100, 9, BRIQUE as u16),
        ],
        key(IVec3::new(8, 100, 10)),
        key(IVec3::new(8, 100, 11)),
    );
}

fn verifier_c4(g: &Game) {
    verifier_commun(
        g,
        &BLOCS_C4,
        key(IVec3::new(5, 111, 5)),
        key(IVec3::new(6, 111, 5)),
    );
    let foyer = ruins::foyer(ruins::first(&g.world.gen));
    assert_eq!(
        g.world.get(foyer[0], foyer[1], foyer[2]),
        FOYER as u16,
        "foyer du phare après relecture"
    );
    assert_eq!(
        g.world.diff_entrees(),
        10,
        "registre P2.1 reconstruit après relecture (8 blocs + coffre + fourneau)"
    );
}

/// Ouvre la copie, vérifie le contenu et les incidents de lecture, sans sauvegarder.
fn relire(dir: &Path, rayon: i32, colonnes: &[(i32, i32)], verifier: fn(&Game)) {
    let meta: Meta =
        serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(dir.to_path_buf()), meta, rayon);
    g.world.desactiver_maillage();
    attendre_colonnes(&mut g, colonnes);
    verifier(&g);
    let erreurs = g.world.store.prendre_erreurs();
    assert!(erreurs.is_empty(), "incidents de lecture : {erreurs:?}");
}

/// Ouvre la copie, vérifie, sauvegarde sur place et contrôle qu'aucune erreur n'est survenue.
fn relire_verifier_sauver(dir: &Path, rayon: i32, colonnes: &[(i32, i32)], verifier: fn(&Game)) {
    let meta: Meta =
        serde_json::from_slice(&std::fs::read(dir.join("monde.json")).unwrap()).unwrap();
    let mut g = Game::open(Some(dir.to_path_buf()), meta, rayon);
    g.world.desactiver_maillage();
    attendre_colonnes(&mut g, colonnes);
    verifier(&g);
    let erreurs = g.world.store.prendre_erreurs();
    assert!(
        erreurs.is_empty(),
        "incidents avant sauvegarde : {erreurs:?}"
    );
    g.save();
    assert!(g.derniere_sauvegarde_ok, "sauvegarde de la copie");
    let erreurs = g.world.store.prendre_erreurs();
    assert!(erreurs.is_empty(), "incidents de sauvegarde : {erreurs:?}");
}

/// Vérifie la liste exacte des fichiers, les empreintes SHA-256 et la structure commune
/// d'une fixture ; renvoie son dossier.
fn verifier_fixture(nom: &str, attendus: &[(&str, &str)]) -> PathBuf {
    let dir = dossier_fixtures().join(nom);
    let mut fichiers_attendus: Vec<String> =
        attendus.iter().map(|(f, _)| (*f).to_string()).collect();
    fichiers_attendus.sort();
    assert_eq!(
        lister_fichiers(&dir),
        fichiers_attendus,
        "fichiers de {nom}"
    );
    for (rel, hash) in attendus {
        let brut = std::fs::read(dir.join(rel)).unwrap();
        assert_eq!(&sha256_hex(&brut), hash, "SHA-256 de {nom}/{rel}");
    }

    let brut = std::fs::read(dir.join("monde.json")).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&brut).unwrap();
    let obj = v.as_object().expect("objet JSON monde.json");
    assert_eq!(obj.len(), 52, "monde.json de {nom} : 52 clés versionnées");
    assert_eq!(v["version"], "1.7.0", "version enregistrée dans {nom}");
    let meta: Meta = serde_json::from_slice(&brut).unwrap();
    assert_eq!(meta.version, "1.7.0");
    assert!(!meta.fresh, "fresh retombe à false dans la référence {nom}");
    assert!(meta.pvp, "pvp activé dans la référence {nom}");

    // Régions : en-tête FANALRG1, longueurs saines, colonnes rattachées à leur région.
    for rel in lister_fichiers(&dir)
        .iter()
        .filter(|f| f.starts_with("regions/"))
    {
        let chemin = dir.join(rel);
        let nom_fichier = chemin.file_name().unwrap().to_str().unwrap();
        let coords: Vec<i32> = nom_fichier
            .strip_prefix("r.")
            .and_then(|s| s.strip_suffix(".fnl"))
            .unwrap_or_else(|| panic!("nom de région inattendu : {nom_fichier}"))
            .split('.')
            .map(|c| c.parse::<i32>().unwrap())
            .collect();
        assert_eq!(coords.len(), 2, "nom de région {nom_fichier}");
        let region = (coords[0], coords[1]);
        let colonnes = lire_region(&chemin);
        assert!(!colonnes.is_empty(), "région vide : {nom_fichier}");
        for (x, z) in colonnes.keys() {
            assert_eq!(
                (x >> 4, z >> 4),
                region,
                "colonne ({x}, {z}) hors de la région {nom_fichier}"
            );
        }
    }
    dir
}

#[test]
fn fixtures_durables_empreintes_provenance_et_colonnes() {
    // Le SHA-256 local au test est d'abord vérifié sur deux vecteurs connus.
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );

    let c3 = verifier_fixture(C3, &FICHIERS_C3);
    let c4 = verifier_fixture(C4, &FICHIERS_C4);

    // C3 : monde à une colonne, graine 7.
    let m3: Meta = serde_json::from_slice(&std::fs::read(c3.join("monde.json")).unwrap()).unwrap();
    assert_eq!(m3.name, "Sauvegarde P3.1-C3");
    assert_eq!(m3.seed, 7);
    assert_eq!(m3.pos, [8.5, 100.0, 8.5]);
    assert_eq!(m3.spawn, m3.pos);
    assert_eq!(m3.sel, 1);
    assert_eq!(m3.equipped[0], Stack::new(items::MANTEAU_F, 1));
    assert_eq!(m3.equipped[1], Stack::new(items::FANAL, 1));
    assert_eq!(m3.inv.len(), 36);
    let colonnes_c3: Vec<(i32, i32)> = lire_region(&c3.join("regions/r.0.0.fnl"))
        .keys()
        .copied()
        .collect();
    assert_eq!(colonnes_c3, vec![(0, 0)]);

    // C4 : graine "fanal", position au-dessus du foyer du premier phare (48, 90, -86),
    // quatre colonnes réparties sur trois régions.
    let m4: Meta = serde_json::from_slice(&std::fs::read(c4.join("monde.json")).unwrap()).unwrap();
    assert_eq!(m4.name, "Sauvegarde P3.1-C4");
    assert_eq!(m4.seed, seed_from("fanal"));
    let gen = fanal::gen::Gen {
        seed: m4.seed,
        sans_ruines: false,
    };
    let f = ruins::first(&gen);
    assert_eq!(
        m4.pos,
        [f[0] as f64 + 0.5, f[1] as f64 + 2.0, f[2] as f64 + 0.5]
    );
    assert_eq!(m4.spawn, m4.pos);
    assert_eq!(m4.equipped[0], Stack::new(items::MANTEAU_F, 1));
    assert_eq!(m4.equipped[1], Stack::new(items::FANAL, 1));
    let colonnes = |fichier: &str| -> Vec<(i32, i32)> {
        lire_region(&c4.join("regions").join(fichier))
            .keys()
            .copied()
            .collect()
    };
    assert_eq!(colonnes("r.-1.0.fnl"), vec![(-1, 0)]);
    assert_eq!(colonnes("r.0.-1.fnl"), vec![(1, -3)]);
    assert_eq!(colonnes("r.0.0.fnl"), vec![(0, 0), (1, 1)]);
}

#[test]
fn fixture_c3_relue_verifiee_et_stable() {
    let source = dossier_fixtures().join(C3);
    let avant = empreintes(&source);
    let d = Dossier::neuf("c3");
    copier(&source, &d.0);
    let regions_avant = etat_regions(&d.0);
    let monde_avant = std::fs::read(d.0.join("monde.json")).unwrap();

    relire_verifier_sauver(&d.0, 1, &[(0, 0)], verifier_c3);

    // La copie de secours contient le monde.json d'origine, octet pour octet.
    assert_eq!(
        std::fs::read(d.0.join("monde.json.bak")).unwrap(),
        monde_avant,
        "monde.json.bak identique au monde.json de la fixture"
    );
    // Aucun temporaire ni fichier de quarantaine ne reste.
    for nom in lister_fichiers(&d.0) {
        assert!(
            !nom.ends_with(".tmp") && !nom.ends_with(".corrompu"),
            "fichier inattendu après sauvegarde : {nom}"
        );
    }
    // Une sauvegarde sans changement de bloc garde le contenu des régions.
    assert_eq!(
        etat_regions(&d.0),
        regions_avant,
        "régions modifiées sans changement de bloc"
    );
    // Le monde.json sauvegardé reste lisible, passe à la version courante, garde ses données.
    let brut = std::fs::read(d.0.join("monde.json")).unwrap();
    let meta: Meta = serde_json::from_slice(&brut).unwrap();
    assert_eq!(meta.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(meta.name, "Sauvegarde P3.1-C3");
    assert_eq!(meta.seed, 7);
    assert_eq!(meta.sel, 1);
    assert!(!meta.fresh);
    assert!(meta.pvp);

    // Seconde relecture depuis le disque, sans nouvelle écriture.
    relire(&d.0, 1, &[(0, 0)], verifier_c3);
    // La fixture versionnée n'a pas été touchée.
    assert_eq!(empreintes(&source), avant, "fixture d'origine modifiée");
}

#[test]
fn fixture_c4_relue_verifiee_et_stable() {
    let source = dossier_fixtures().join(C4);
    let avant = empreintes(&source);
    let d = Dossier::neuf("c4");
    copier(&source, &d.0);
    let regions_avant = etat_regions(&d.0);
    let monde_avant = std::fs::read(d.0.join("monde.json")).unwrap();

    relire_verifier_sauver(&d.0, 4, &[(0, 0), (-1, 0), (1, -3), (1, 1)], verifier_c4);

    // La copie de secours contient le monde.json d'origine, octet pour octet.
    assert_eq!(
        std::fs::read(d.0.join("monde.json.bak")).unwrap(),
        monde_avant,
        "monde.json.bak identique au monde.json de la fixture"
    );
    // Aucun temporaire ni fichier de quarantaine ne reste.
    for nom in lister_fichiers(&d.0) {
        assert!(
            !nom.ends_with(".tmp") && !nom.ends_with(".corrompu"),
            "fichier inattendu après sauvegarde : {nom}"
        );
    }
    // Une sauvegarde sans changement de bloc garde le contenu des régions.
    assert_eq!(
        etat_regions(&d.0),
        regions_avant,
        "régions modifiées sans changement de bloc"
    );
    // Le monde.json sauvegardé reste lisible, passe à la version courante, garde ses données.
    let brut = std::fs::read(d.0.join("monde.json")).unwrap();
    let meta: Meta = serde_json::from_slice(&brut).unwrap();
    assert_eq!(meta.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(meta.name, "Sauvegarde P3.1-C4");
    assert_eq!(meta.seed, seed_from("fanal"));
    assert_eq!(meta.sel, 1);
    assert!(!meta.fresh);
    assert!(meta.pvp);

    // Seconde relecture depuis le disque, sans nouvelle écriture.
    relire(&d.0, 4, &[(0, 0), (-1, 0), (1, -3), (1, 1)], verifier_c4);
    // La fixture versionnée n'a pas été touchée.
    assert_eq!(empreintes(&source), avant, "fixture d'origine modifiée");
}
