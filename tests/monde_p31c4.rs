//! Non-régression du monde après le lot P3.1-C4 (préparation de `fanal-world`).
//!
//! Les empreintes FNV-1a 64 bits de génération, de maillage et de butin ont été relevées
//! sur le code d'avant le lot. Elles doivent rester identiques après déplacement des
//! types et fonctions neutres. Tests de monde : blocs, limites, différentiel P2.1,
//! sauvegarde et rechargement ; tests de maillage : faces, limites de sections.
use fanal::blocks::{
    self, AIR, ARDOISE, BRIQUE, BRIQUE_ANC, FOYER, GRAVEE, MOELLON, ROCHE, SOCLE, TERRE, VERRE,
};
use fanal::butin;
use fanal::game;
use fanal::gen::{seed_from, Gen, CS, H};
use fanal::geometrie;
use fanal::mesh::{self, Input, MeshOut, DV};
use fanal::optique;
use fanal::ruins;
use fanal::save::Store;
use fanal::section;
use fanal::world::{li, Sec, World, NS, SEC, SKY};
use std::time::{Duration, Instant};

fn h64(mut h: u64, b: &[u8]) -> u64 {
    for &x in b {
        h ^= x as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn colonne_hash(g: &Gen, cx: i32, cz: i32) -> (u64, u64) {
    let (b, t) = g.column(cx, cz);
    let mut hb = 0xcbf29ce484222325u64;
    for v in &b {
        hb = h64(hb, &v.to_le_bytes());
    }
    let mut ht = 0xcbf29ce484222325u64;
    for v in &t {
        ht = h64(ht, v);
    }
    (hb, ht)
}

fn dv_hash(mut h: u64, v: &DV) -> u64 {
    for p in v.p {
        h = h64(h, &p.to_le_bytes());
    }
    for x in [v.n, v.tex, v.light] {
        h = h64(h, &x.to_le_bytes());
    }
    h = h64(h, &v.uv);
    h = h64(h, &[v.ao, v.x]);
    h
}

fn mesh_hash(m: &MeshOut) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for q in &m.quads {
        for v in q {
            h = h64(h, &v.to_le_bytes());
        }
    }
    for d in m.dirs {
        h = h64(h, &d.to_le_bytes());
    }
    for q in m.cut.iter().chain(&m.phase) {
        for v in q {
            h = h64(h, &v.to_le_bytes());
        }
    }
    for v in m.detail.iter().chain(&m.fluff).chain(&m.water) {
        h = dv_hash(h, v);
    }
    h = h64(h, &[m.sky as u8, m.vit as u8]);
    for l in &m.lamps {
        for v in l {
            h = h64(h, &v.to_le_bytes());
        }
    }
    h
}

/// Entrée de maillage d'une section, comme dans `World::request_mesh` (section 2,
/// voisines générées, lumière nulle dans les sections basses).
fn entree(g: &Gen, cx: i32, cz: i32) -> Input {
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

// ---------------------------------------------------------------------------
// Génération
// ---------------------------------------------------------------------------

/// (graine, cx, cz, empreinte blocs, empreinte teintes) relevés avant le lot P3.1-C4.
const GEN_ATTENDU: [(u32, i32, i32, u64, u64); 37] = [
    (1, 0, 0, 0xfd0976a973ce5853, 0x1bb515daae4ae67f),
    (1, 1, 0, 0xc2155a8ce9a33797, 0xc9370c34f087b8a0),
    (1, -1, 0, 0xcb9e37eac34cfec3, 0x83f61906433c5e7c),
    (1, 0, -1, 0x7c777f7ee2dfd431, 0xba98be0c8427e7b4),
    (1, 3, -2, 0x3052c5349e2c7e69, 0x1196013e016c8cf1),
    (1, -4, -5, 0x3c94cc536a51dff5, 0x346ed6074070824c),
    (7, 0, 0, 0xace3e11d6184c9f4, 0xbe67a7b93ff3a0c2),
    (7, 1, 0, 0xca6ac93ebcda3cc0, 0xe6be5247aa8fca48),
    (7, -1, 0, 0xd13ef7a1aac3289a, 0xccedafcc6a5b7f1c),
    (7, 0, -1, 0x639935f084fb39ac, 0xfed27b373a825597),
    (7, 3, -2, 0xe64479d0bbf8b59e, 0xadd3f8a867504bb0),
    (7, -4, -5, 0xe36b57d7e4914bf5, 0x7e0e48693eed4184),
    (1560805983, 0, 0, 0x4b1d767261397637, 0xd6cca22f83890d88),
    (1560805983, 1, 0, 0xa1cf5db582aecee3, 0x484373dda61bad38),
    (1560805983, -1, 0, 0x21bd1004e8111674, 0x4f4ec4be3fd68710),
    (1560805983, 0, -1, 0x8ad688cc3c2854b8, 0xfa10bd2b9f517583),
    (1560805983, 3, -2, 0x34615b3c5a5652f8, 0x5f5926570d794c77),
    (1560805983, -4, -5, 0xe4fd941e9579adcd, 0x7d5a06c105186225),
    (2147462093, 0, 0, 0xcba5f2d8e6446675, 0x97071707882f1738),
    (2147462093, 1, 0, 0x07c7ba9a1c96bb4e, 0xf81fcc140cf09399),
    (2147462093, -1, 0, 0x4c89a3c82f68ebf3, 0xddec07e8f715fa2d),
    (2147462093, 0, -1, 0xb2d4fc7ee7282b38, 0x191d53ad0fe048c5),
    (2147462093, 3, -2, 0x7fd83fd5e1d5b595, 0x20e935cc643a8911),
    (2147462093, -4, -5, 0x824cb3597506636f, 0x3d8b8fc17aaddf52),
    (424242, 0, 0, 0x72f7ccfa5a904606, 0x446eaee8bd8248ae),
    (424242, 1, 0, 0x523031cc63b19a5d, 0x4e31b6dfa4a15fa5),
    (424242, -1, 0, 0x1f87945ddf4d5613, 0x26108f3bb77862ed),
    (424242, 0, -1, 0x085905f3d8c139c9, 0x4195f4504117c0e1),
    (424242, 3, -2, 0xd96d9fdf89da9881, 0x4e31b6dfa4a15fa5),
    (424242, -4, -5, 0x256c8a4252a6982d, 0x50e884cddf49bff4),
    (1560805983, 1, -3, 0x57b58c5ee63e9f7b, 0x2fd430a42f4fe160),
    (1560805983, 0, -3, 0xa0dee9b087dda65e, 0x5c48478d1c22f83c),
    (1560805983, 1, -2, 0x2e0e3e80f2cf2ef3, 0x4ba1662c5cae55f6),
    (1560805983, 2, -3, 0x4e17cb8477699c5d, 0x95a91cce9d91a444),
    (1560805983, 1, -4, 0xcdeaea6254c04f18, 0xc4c2906337d02f0d),
    (1560805983, -1, 1, 0x05e0511494b494b7, 0x4847a9a1431a4b01),
    (1560805983, -2, 1, 0x8451070dd8e34178, 0x13e08f2275e8c6dc),
];

/// Graine "fanal" sans ruines, relevée avant le lot.
const SANS_RUINES_ATTENDU: [(i32, i32, u64, u64); 3] = [
    (0, 0, 0x55c7dcb61ae08466, 0xd6cca22f83890d88),
    (1, -3, 0xeded51124115e16a, 0x2fd430a42f4fe160),
    (-1, 2, 0x4e9f4b55037892de, 0x5245303ade36177c),
];

#[test]
fn generation_identique_avant_apres() {
    let mut par_graine: std::collections::BTreeMap<u32, Vec<(i32, i32, u64, u64)>> =
        Default::default();
    for (seed, cx, cz, hb, ht) in GEN_ATTENDU {
        par_graine.entry(seed).or_default().push((cx, cz, hb, ht));
    }
    for (seed, cas) in par_graine {
        let g = Gen {
            seed,
            sans_ruines: false,
        };
        for (cx, cz, hb, ht) in cas {
            let (b, t) = colonne_hash(&g, cx, cz);
            assert_eq!(b, hb, "blocs : graine {seed}, colonne ({cx}, {cz})");
            assert_eq!(t, ht, "teintes : graine {seed}, colonne ({cx}, {cz})");
        }
    }
    let g = Gen {
        seed: seed_from("fanal"),
        sans_ruines: true,
    };
    for (cx, cz, hb, ht) in SANS_RUINES_ATTENDU {
        let (b, t) = colonne_hash(&g, cx, cz);
        assert_eq!(b, hb, "blocs sans ruines : colonne ({cx}, {cz})");
        assert_eq!(t, ht, "teintes sans ruines : colonne ({cx}, {cz})");
    }
}

#[test]
fn generation_deterministe_et_independante_de_l_ordre() {
    let g = Gen {
        seed: seed_from("fanal"),
        sans_ruines: false,
    };
    let attendu = colonne_hash(&g, 0, 0);
    assert_eq!(colonne_hash(&g, 0, 0), attendu, "deux appels identiques");
    // générer les voisines d'abord ne change pas la colonne (cache des ruines compris)
    for (cx, cz) in [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1)] {
        let _ = g.column(cx, cz);
    }
    assert_eq!(
        colonne_hash(&g, 0, 0),
        attendu,
        "indépendant de l'ordre de génération"
    );
    // graines différentes => colonnes différentes
    let autre = Gen {
        seed: seed_from("fanal") + 1,
        sans_ruines: false,
    };
    assert_ne!(colonne_hash(&autre, 0, 0), attendu);
    // sans ruines : mêmes teintes, blocs différents dans les colonnes à structures
    let gs = Gen {
        seed: seed_from("fanal"),
        sans_ruines: true,
    };
    let (br, tr) = colonne_hash(&g, 1, -3);
    let (bs, ts) = colonne_hash(&gs, 1, -3);
    assert_ne!(br, bs, "le phare modifie les blocs de sa colonne");
    assert_eq!(tr, ts, "les ruines ne changent pas les teintes");
}

#[test]
fn structure_generee_traverse_plusieurs_colonnes() {
    let seed = seed_from("fanal");
    let g = Gen {
        seed,
        sans_ruines: false,
    };
    let gs = Gen {
        seed,
        sans_ruines: true,
    };
    // cherche un phare dont le disque de rayon 9 dépasse de sa colonne
    let bord = ruins::phares(&g, -500, -500, 1500)
        .into_iter()
        .find(|p| {
            let lx = p[0].rem_euclid(CS);
            let lz = p[2].rem_euclid(CS);
            !(9..=CS - 9).contains(&lx) || !(9..=CS - 9).contains(&lz)
        })
        .expect("un phare à cheval sur une limite de colonne");
    let (xa, xb) = if bord[0].rem_euclid(CS) < 9 {
        (bord[0] - 2, bord[0])
    } else {
        (bord[0], bord[0] + 2)
    };
    let cz = bord[2].div_euclid(CS);
    let (cx_a, cx_b) = (xa.div_euclid(CS), xb.div_euclid(CS));
    assert_ne!(cx_a, cx_b, "les deux points sont dans deux colonnes");
    let sciage = |c: i32, xa: i32, xb: i32| -> (u16, u16) {
        let (b, _) = g.column(c, cz);
        let (bs, _) = gs.column(c, cz);
        let at = |v: &[u16], x: i32| {
            let lx = x - c * CS;
            let lz = bord[2] - cz * CS;
            v[(bord[1] * CS * CS + lz * CS + lx) as usize]
        };
        let x = if c == cx_a { xa } else { xb };
        (at(&b, x), at(&bs, x))
    };
    let (a, a_sans) = sciage(cx_a, xa, xb);
    let (b, b_sans) = sciage(cx_b, xa, xb);
    let anciens = [
        ARDOISE as u16,
        MOELLON as u16,
        GRAVEE as u16,
        BRIQUE_ANC as u16,
    ];
    assert!(
        anciens.contains(&a) && anciens.contains(&b),
        "pierre de phare dans les deux colonnes : {a}, {b}"
    );
    assert_ne!(a, a_sans, "la ruine diffère du terrain naturel (colonne A)");
    assert_ne!(b, b_sans, "la ruine diffère du terrain naturel (colonne B)");
    // le foyer est dans la colonne du centre du phare
    let f = ruins::foyer(bord);
    let (bc, _) = g.column(bord[0].div_euclid(CS), cz);
    let lx = f[0] - bord[0].div_euclid(CS) * CS;
    let lz = f[2] - cz * CS;
    let v = bc[(f[1] * CS * CS + lz * CS + lx) as usize];
    assert_eq!(blocks::id(v), FOYER, "foyer du phare");
    // générer les deux colonnes dans un autre ordre donne le même résultat
    let g2 = Gen {
        seed,
        sans_ruines: false,
    };
    let (h1a, _) = colonne_hash(&g2, cx_b, cz);
    let (h2a, _) = colonne_hash(&g2, cx_a, cz);
    let (h1b, _) = colonne_hash(&g, cx_a, cz);
    let (h2b, _) = colonne_hash(&g, cx_b, cz);
    assert_eq!((h1a, h2a), (h2b, h1b), "ordre de génération indifférent");
}

// ---------------------------------------------------------------------------
// Maillage
// ---------------------------------------------------------------------------

type CasMesh = (i32, i32, u64, usize, usize, usize, usize, usize, usize);
const MESH_ATTENDU: [CasMesh; 2] = [
    (0, 0, 0xfa73f64bca3930ba, 970, 485, 0, 2240, 3328, 1240),
    (1, -3, 0x36d2c978b4e24fac, 2257, 154, 14, 3528, 1032, 0),
];

#[test]
fn maillage_identique_avant_apres() {
    let g = Gen {
        seed: seed_from("fanal"),
        sans_ruines: false,
    };
    for (cx, cz, h, quads, cut, phase, detail, fluff, water) in MESH_ATTENDU {
        let m = mesh::build(&entree(&g, cx, cz));
        assert_eq!(mesh_hash(&m), h, "empreinte maillage ({cx}, {cz})");
        assert_eq!(m.quads.len(), quads, "quads ({cx}, {cz})");
        assert_eq!(m.cut.len(), cut, "cut ({cx}, {cz})");
        assert_eq!(m.phase.len(), phase, "phase ({cx}, {cz})");
        assert_eq!(m.detail.len(), detail, "detail ({cx}, {cz})");
        assert_eq!(m.fluff.len(), fluff, "fluff ({cx}, {cz})");
        assert_eq!(m.water.len(), water, "water ({cx}, {cz})");
        assert!(m.lamps.is_empty());
        assert!(!m.sky && !m.vit);
    }
    // petits volumes : un cube, deux cubes accolés (faces internes cachées, faces fusionnées)
    let un = mesh::build_small(&|x, y, z| {
        (
            if (x, y, z) == (1, 1, 1) {
                BRIQUE as u16
            } else {
                0
            },
            0xFFFF,
        )
    });
    assert_eq!(mesh_hash(&un), 0x240e68cd0428e443);
    assert_eq!(un.quads.len(), 6);
    assert_eq!(un.dirs, [0, 1, 2, 3, 4, 5, 6]);
    let deux = mesh::build_small(&|x, y, z| {
        (
            if (x, y, z) == (1, 1, 1) || (x, y, z) == (2, 1, 1) {
                BRIQUE as u16
            } else {
                0
            },
            0xFFFF,
        )
    });
    assert_eq!(mesh_hash(&deux), 0xf025d1ba8e5ca9a8);
    assert_eq!(deux.quads.len(), 6);
}

fn aire_quads(m: &MeshOut) -> usize {
    m.quads
        .iter()
        .map(|q| {
            let w = ((q[0] >> 18) & 31) as usize + 1;
            let h = ((q[0] >> 23) & 31) as usize + 1;
            w * h
        })
        .sum()
}

#[test]
fn maillage_faces_visibles_et_cachees() {
    // un cube : 6 faces visibles, aire 6
    let un = mesh::build_small(&|x, y, z| {
        (
            if (x, y, z) == (1, 1, 1) {
                BRIQUE as u16
            } else {
                0
            },
            0,
        )
    });
    assert_eq!(un.quads.len(), 6);
    assert_eq!(aire_quads(&un), 6);
    // deux cubes accolés : 10 faces exposées (2 faces internes cachées), fusionnées en 6 quads
    let deux = mesh::build_small(&|x, y, z| {
        (
            if (x, y, z) == (1, 1, 1) || (x, y, z) == (2, 1, 1) {
                BRIQUE as u16
            } else {
                0
            },
            0,
        )
    });
    assert_eq!(deux.quads.len(), 6, "les faces externes fusionnent");
    assert_eq!(aire_quads(&deux), 10, "deux faces internes cachées");
    // deux cubes séparés : 12 faces visibles, aucune fusion
    let separes = mesh::build_small(&|x, y, z| {
        (
            if (x, y, z) == (1, 1, 1) || (x, y, z) == (3, 1, 1) {
                BRIQUE as u16
            } else {
                0
            },
            0,
        )
    });
    assert_eq!(separes.quads.len(), 12);
    assert_eq!(aire_quads(&separes), 12);
}

fn input_vide() -> Input {
    Input {
        secs: std::array::from_fn(|_| (Sec::Uni(0), Sec::Uni(0))),
        org: [0, 0, 0],
    }
}

#[test]
fn maillage_limites_de_sections() {
    // bloc au bord +X de la section centrale (x = 31)
    let base = || {
        let mut inp = input_vide();
        let mut v = vec![0u16; SEC];
        v[li(31, 10, 10)] = BRIQUE as u16;
        inp.secs[13].0 = Sec::from(&v);
        inp
    };
    let seul = mesh::build(&base());
    assert_eq!(seul.quads.len(), 6, "les six faces du cube sont visibles");
    // voisin opaque dans la section +X (x = 0) : la face au bord est cachée
    let mut inp2 = base();
    let mut v2 = vec![0u16; SEC];
    v2[li(0, 10, 10)] = ROCHE as u16;
    inp2.secs[14].0 = Sec::from(&v2);
    let cache = mesh::build(&inp2);
    assert_eq!(
        cache.quads.len(),
        5,
        "la face +X est cachée par la section voisine"
    );
    // voisin translucide (verre) : la face reste visible
    let mut inp3 = base();
    let mut v3 = vec![0u16; SEC];
    v3[li(0, 10, 10)] = VERRE as u16;
    inp3.secs[14].0 = Sec::from(&v3);
    let verre = mesh::build(&inp3);
    assert_eq!(
        verre.quads.len(),
        6,
        "le verre ne cache pas la face du cube"
    );
    assert!(
        verre.water.is_empty(),
        "seule la section centrale est maillée"
    );
    // bloc au bord -X (x = 0) : voisin dans la section -X (index 12)
    let mut inp4 = input_vide();
    let mut v4 = vec![0u16; SEC];
    v4[li(0, 10, 10)] = BRIQUE as u16;
    inp4.secs[13].0 = Sec::from(&v4);
    assert_eq!(mesh::build(&inp4).quads.len(), 6);
    let mut v5 = vec![0u16; SEC];
    v5[li(31, 10, 10)] = ROCHE as u16;
    inp4.secs[12].0 = Sec::from(&v5);
    assert_eq!(mesh::build(&inp4).quads.len(), 5, "limite -X");
    // limite du haut de section : y = 31 dans la section centrale, voisin y = 0 (index 22)
    let mut inp6 = input_vide();
    let mut v6 = vec![0u16; SEC];
    v6[li(10, 31, 10)] = BRIQUE as u16;
    inp6.secs[13].0 = Sec::from(&v6);
    assert_eq!(mesh::build(&inp6).quads.len(), 6);
    let mut v7 = vec![0u16; SEC];
    v7[li(10, 0, 10)] = ROCHE as u16;
    inp6.secs[22].0 = Sec::from(&v7);
    assert_eq!(mesh::build(&inp6).quads.len(), 5, "limite +Y");
}

#[test]
fn coins_des_faces_et_normales() {
    for k in 0..6 {
        let c = mesh::face_corners(k);
        let mut vus = [[0u8; 3]; 4];
        for (i, &p) in c.iter().enumerate() {
            assert!(p.iter().all(|v| *v <= 1), "coin {i} de la face {k}");
            assert!(!vus[..i].contains(&p), "coin {i} en double, face {k}");
            vus[i] = p;
        }
        let d = mesh::DIR[k];
        let axe = d.iter().position(|v| *v != 0).expect("axe de la face");
        let attendu = u8::from(d[axe] > 0);
        for p in c {
            assert_eq!(p[axe], attendu, "plan de la face {k}");
        }
        let e1 = [
            c[1][0] as i32 - c[0][0] as i32,
            c[1][1] as i32 - c[0][1] as i32,
            c[1][2] as i32 - c[0][2] as i32,
        ];
        let e2 = [
            c[2][0] as i32 - c[0][0] as i32,
            c[2][1] as i32 - c[0][1] as i32,
            c[2][2] as i32 - c[0][2] as i32,
        ];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        assert_eq!(n, d, "orientation antihoraire vue de l'extérieur, face {k}");
    }
}

#[test]
fn geometrie_reexports_et_normales() {
    assert_eq!(geometrie::DIRECTIONS, game::DIRS);
    assert_eq!(geometrie::DIRECTIONS, optique::SENS);
    assert_eq!(section::NS, NS);
    assert_eq!(section::SEC, SEC);
    for o in 0..=255u8 {
        assert_eq!(optique::normale(o), geometrie::normale(o));
    }
    assert_eq!(geometrie::normale(0), glam::IVec3::new(1, 0, 1));
    assert_eq!(geometrie::normale(5), glam::IVec3::new(-1, 1, 0));
    assert_eq!(geometrie::normale(9), geometrie::normale(5));
}

// ---------------------------------------------------------------------------
// Monde et différentiel P2.1
// ---------------------------------------------------------------------------

struct Dossier(std::path::PathBuf);
impl Dossier {
    fn neuf(nom: &str) -> Dossier {
        let p =
            std::env::temp_dir().join(format!("fanal-monde-p31c4-{}-{nom}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        Dossier(p)
    }
}
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn attendre_monde(w: &mut World, cols: &[(i32, i32)]) -> Duration {
    let t = Instant::now();
    let fin = t + Duration::from_secs(30);
    while Instant::now() < fin {
        w.stream(0.5, 0.5);
        if cols
            .iter()
            .all(|&(cx, cz)| w.loaded(cx * CS + 1, cz * CS + 1))
        {
            return t.elapsed();
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    panic!("colonnes non chargées : {cols:?}");
}

fn monde_sans_disque(seed: u32) -> World {
    let mut w = World::new_mode(seed, Store::new(None), 1, false);
    w.desactiver_maillage();
    attendre_monde(&mut w, &[(0, 0), (-1, -1)]);
    w
}

#[test]
fn monde_lecture_ecriture_limites_et_differentiel() {
    let seed = seed_from("fanal");
    let mut w = monde_sans_disque(seed);
    // limites verticales
    assert_eq!(w.get(0, -1, 0), SOCLE as u16);
    assert_eq!(w.get(0, H, 0), AIR as u16);
    w.set(5, -1, 5, TERRE as u16);
    w.set(5, H, 5, TERRE as u16);
    assert_eq!(w.diff_entrees(), 0, "écriture hors hauteur ignorée");
    // lecture d'un bloc généré
    assert_eq!(w.get(5, 0, 5), SOCLE as u16);
    assert_eq!(w.get(5, 250, 5), AIR as u16);
    // limites de colonnes : 0 et 31 (colonne 0,0), −32 et −1 (colonne −1,−1)
    let coins = [(0, 250, 0), (31, 250, 31), (-1, 250, -1), (-32, 250, -32)];
    let etats = [TERRE as u16, VERRE as u16, BRIQUE as u16, ROCHE as u16];
    for (i, &(x, y, z)) in coins.iter().enumerate() {
        assert_eq!(w.get(x, y, z), AIR as u16, "air naturel en ({x}, {y}, {z})");
        w.set(x, y, z, etats[i]);
        assert_eq!(w.get(x, y, z), etats[i], "limite ({x}, {y}, {z})");
        assert_eq!(w.diff_entrees(), i + 1, "une entrée par limite modifiée");
    }
    // pas de contamination entre colonnes voisines
    assert_eq!(w.get(30, 250, 31), AIR as u16);
    assert_eq!(w.get(-2, 250, -1), AIR as u16);
    for &(x, y, z) in &coins {
        w.set(x, y, z, 0);
    }
    assert_eq!(
        w.diff_entrees(),
        0,
        "retour à l'état initial : registre vide"
    );

    // lecture, modification, remplacement, suppression, répétition, retour initial
    for &(x, y, z) in &[(5, 250, 5), (-5, 250, -5)] {
        assert_eq!(w.get(x, y, z), AIR as u16);
        w.set(x, y, z, TERRE as u16);
        assert_eq!(w.get(x, y, z), TERRE as u16);
        assert_eq!(w.diff_entrees(), 1);
        assert!(w.diff_octets() > 0);
        w.set(x, y, z, TERRE as u16);
        assert_eq!(w.diff_entrees(), 1, "écriture identique sans effet");
        w.set(x, y, z, ROCHE as u16);
        assert_eq!(w.get(x, y, z), ROCHE as u16);
        assert_eq!(w.diff_entrees(), 1, "remplacement : une seule entrée");
        w.set(x, y, z, VERRE as u16);
        assert_eq!(
            w.diff_entrees(),
            1,
            "modification répétée : une seule entrée"
        );
        w.set(x, y, z, AIR as u16);
        assert_eq!(w.get(x, y, z), AIR as u16);
        assert_eq!(
            w.diff_entrees(),
            0,
            "retour à l'état naturel : entrée retirée"
        );
        w.set(x, y, z, 0);
        assert_eq!(w.diff_entrees(), 0);
    }
    // y = 0 : bloc naturel SOCLE, remplacé puis restauré
    w.set(7, 0, 7, TERRE as u16);
    assert_eq!(w.get(7, 0, 7), TERRE as u16);
    assert_eq!(w.diff_entrees(), 1);
    w.set(7, 0, 7, SOCLE as u16);
    assert_eq!(w.diff_entrees(), 0);
    // y = 255 : dernière couche valide
    w.set(7, 255, 7, VERRE as u16);
    assert_eq!(w.get(7, 255, 7), VERRE as u16);
    assert_eq!(w.diff_entrees(), 1);
    w.set(7, 255, 7, 0);
    assert_eq!(w.diff_entrees(), 0);
}

#[test]
fn monde_sauvegarde_et_rechargement_du_differentiel() {
    let seed = seed_from("fanal");
    let d = Dossier::neuf("differentiel");
    std::fs::create_dir_all(&d.0).unwrap();
    let mut w = World::new_mode(seed, Store::new(Some(d.0.clone())), 1, false);
    w.desactiver_maillage();
    attendre_monde(&mut w, &[(0, 0), (-1, -1)]);
    w.set(5, 250, 5, VERRE as u16);
    w.set(-5, 250, -5, TERRE as u16);
    assert_eq!(w.diff_entrees(), 2);
    assert_eq!(w.save_all(), 2, "deux colonnes modifiées écrites");
    assert!(w.store.prendre_erreurs().is_empty());
    drop(w);

    let mut w2 = World::new_mode(seed, Store::new(Some(d.0.clone())), 1, false);
    w2.desactiver_maillage();
    attendre_monde(&mut w2, &[(0, 0), (-1, -1)]);
    assert_eq!(w2.get(5, 250, 5), VERRE as u16);
    assert_eq!(w2.get(-5, 250, -5), TERRE as u16);
    assert_eq!(
        w2.diff_entrees(),
        2,
        "registre P2.1 reconstruit par comparaison à la génération naturelle"
    );
    assert!(w2.diff_octets() >= 2 * std::mem::size_of::<(u32, u16)>());
    w2.set(5, 250, 5, 0);
    w2.set(-5, 250, -5, 0);
    assert_eq!(w2.diff_entrees(), 0, "retour à la base après relecture");
    assert!(w2.store.prendre_erreurs().is_empty());
}

// ---------------------------------------------------------------------------
// Butin (déplacé de `ruins` vers `butin`)
// ---------------------------------------------------------------------------

fn loot_hash(l: &[fanal::items::Stack]) -> (u64, usize) {
    let mut h = 0xcbf29ce484222325u64;
    let mut n = 0;
    for s in l {
        if !s.empty() {
            n += 1;
            h = h64(h, &s.id.to_le_bytes());
            h = h64(h, &s.n.to_le_bytes());
            h = h64(h, &s.d.to_le_bytes());
        }
    }
    (h, n)
}

#[test]
fn butin_identique_avant_apres() {
    let seed_fanal = seed_from("fanal");
    // (graine, position, kind, empreinte, piles non vides), relevés avant déplacement
    let cas: [(u32, [i32; 3], u8, u64, usize); 14] = [
        (7, [0, 0, 0], 1, 0x3b0b930c77d1a2cf, 4),
        (7, [0, 0, 0], 2, 0x67c87469755b24f1, 5),
        (7, [0, 0, 0], 3, 0x59fccb9fb97a66f1, 2),
        (7, [0, 0, 0], 4, 0xfcb7898c150eb05b, 6),
        (7, [0, 0, 0], 5, 0xa69b878a3a9059cf, 3),
        (7, [0, 0, 0], 7, 0xe52d2e22b992389f, 5),
        (7, [0, 0, 0], 8, 0x40d3dfca51b51bf6, 5),
        (seed_fanal, [5, 60, -10], 1, 0x7d752a454d9e708f, 4),
        (seed_fanal, [5, 60, -10], 2, 0xf24efa4f3efedb4d, 5),
        (seed_fanal, [5, 60, -10], 3, 0xdb6c8b4d5adf8497, 3),
        (seed_fanal, [5, 60, -10], 4, 0xb7bbac6f0a6296f1, 6),
        (seed_fanal, [5, 60, -10], 5, 0xb54a6f84f6b029fc, 3),
        (seed_fanal, [5, 60, -10], 7, 0x03d5e24c421818bb, 5),
        (seed_fanal, [5, 60, -10], 8, 0x6d860c51923e4704, 5),
    ];
    for (seed, p, kind, h, n) in cas {
        let l = butin::loot(seed, p, kind);
        assert_eq!(l.len(), 27, "coffre de 27 cases");
        let (h2, n2) = loot_hash(&l);
        assert_eq!(h2, h, "butin kind={kind} graine={seed} p={p:?}");
        assert_eq!(n2, n, "piles non vides kind={kind}");
        assert_eq!(butin::loot(seed, p, kind), l, "déterministe");
    }
    // kind 0 et kind 9 suivent la branche par défaut, comme avant
    let a = butin::loot(seed_fanal, [5, 60, -10], 0);
    let b = butin::loot(seed_fanal, [5, 60, -10], 9);
    assert_eq!(a, b);
    assert_eq!(loot_hash(&a).0, 0x8491d6b3995b88cc);
}
