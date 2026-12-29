//! Plan de coque de la néf : agencement de blocs pur, sans physique, rendu ni réseau.
//! Extrait de `nef.rs` au lot P3.1-C4 pour que la génération des épaves (`ruins`)
//! n'importe plus le module de gameplay des aéronefs.
use crate::blocks::*;
use glam::IVec3;
use rustc_hash::FxHashMap;

/// État d'un bloc après un quart de tour.
pub fn turn_state(s: State) -> State {
    let (i, m) = (id(s), meta(s));
    let d = def(s);
    match d.kind {
        Kind::Torch if m & 7 > 0 => state(i, (m & 7) % 4 + 1),
        Kind::Ladder | Kind::Door | Kind::Bed | Kind::Chest => {
            state(i, m & !0x30 | (((m >> 4 & 3) + 1) & 3) << 4)
        }
        _ if i == FOURNEAU => state(i, m & !0x30 | (((m >> 4 & 3) + 1) & 3) << 4),
        _ if i == LENTILLE => state(
            i,
            m & 0x0F | [4u8, 5, 2, 3, 1, 0][(m >> 4 & 7).min(5) as usize] << 4,
        ),
        _ if i == MIROIR => state(i, [1u8, 0, 5, 4, 2, 3][(m >> 4 & 7).min(5) as usize] << 4),
        _ if d.sculpt => state(i, m & !0x18 | (((m >> 3 & 3) + 1) & 3) << 3),
        _ => s,
    }
}

pub fn spin(c: IVec3) -> IVec3 {
    IVec3::new(-c.z, c.y, c.x)
}

/// Petite nef de démonstration : coque, cabine, mât et voile. Le cœur est à l'origine.
pub fn esquisse() -> Vec<(IVec3, State)> {
    let mut m: FxHashMap<IVec3, State> = Default::default();
    let v = IVec3::new;
    let hw = |z: i32| match z {
        -9 => 0,
        -8 => 1,
        -7 => 2,
        -6..=5 => 3,
        6 | 7 => 2,
        _ => -1,
    };
    let sh = |i: u8, s: u8, r: u8, f: u8| state(i, s | r << 3 | f << 5);
    for z in -9..=7 {
        let w = hw(z);
        for x in -w..=w {
            let x: i32 = x;
            let edge = x.abs() == w || hw(z - 1) < x.abs() || hw(z + 1) < x.abs();
            m.insert(
                v(x, -1, z),
                if edge {
                    PL_CUIVRE as u16
                } else {
                    PL_AUBIER as u16
                },
            );
            if edge {
                m.insert(v(x, 0, z), sh(PL_CUIVRE, 1, 0, 0));
            }
            if x.abs() < w {
                m.insert(v(x, -2, z), PL_CUIVRE as u16);
            }
            if x.abs() < w - 1 {
                m.insert(v(x, -3, z), PL_SAULE as u16);
            }
        }
    }
    // cabine de poupe
    for z in 3..=6i32 {
        for x in -2..=2i32 {
            let w = x.abs() == 2 || z == 3 || z == 6;
            for y in 0..3 {
                if w && !(z == 3 && x == 0 && y < 2) {
                    m.insert(
                        v(x, y, z),
                        if y == 1 && (x == 0 || z == 4 || z == 5) {
                            VERRE as u16
                        } else {
                            PL_PIN as u16
                        },
                    );
                }
            }
            m.insert(v(x, 3, z), TUILE_CUIVRE as u16);
        }
    }
    for z in 2..=7 {
        for x in -3..=3i32 {
            if x.abs() == 3 || z == 2 || z == 7 {
                m.insert(v(x, 3, z), sh(TUILE_CUIVRE, 1, 0, 0));
            }
        }
    }
    m.insert(v(0, 4, 4), LANTERNE as u16);
    m.insert(v(1, 0, 5), COFFRE as u16);
    // mât, vergue et voile gonflée
    for y in 0..=11 {
        m.insert(v(0, y, -3), sh(PL_SAULE, 4, 0, 0));
    }
    for y in 3..=9 {
        for x in -4..=4i32 {
            let w = if y == 3 {
                4
            } else if y > 7 {
                3
            } else {
                4
            };
            if x.abs() <= w {
                let belly = (4..=7).contains(&y) && x.abs() < 3;
                m.insert(
                    v(x, y, if belly { -5 } else { -4 }),
                    if (x + 40) % 3 == 1 || y == 3 {
                        LAINE_ROUGE as u16
                    } else {
                        LAINE as u16
                    },
                );
                if y == 8 && x.abs() < 3 {
                    m.insert(
                        v(x, y, -5),
                        if (x + 40) % 3 == 1 {
                            LAINE_ROUGE as u16
                        } else {
                            LAINE as u16
                        },
                    );
                }
            }
        }
    }
    for x in -4..=4 {
        m.insert(v(x, 10, -4), sh(PL_SAULE, 6, 0, 0));
    }
    m.insert(v(0, 10, -3), PL_SAULE as u16);
    m.insert(v(0, 12, -3), LANTERNE as u16);
    m.insert(v(0, 0, -9), PL_CUIVRE as u16);
    m.insert(v(0, 1, -9), LANTERNE as u16);
    m.insert(IVec3::ZERO, COEUR as u16);
    m.into_iter().collect()
}
