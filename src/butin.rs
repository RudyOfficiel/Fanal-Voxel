//! Contenu des coffres anciens : tirage déterministe par graine et type de lieu.
//! Règles de jeu (objets, quantités) sorties de `ruins.rs` au lot P3.1-C4 pour que la
//! génération du monde n'importe plus `items`.
use crate::blocks::*;
use crate::items::{self as it, Stack};
use crate::noise::{hash3, Rng};

/// Contenu d'un coffre ancien ; `kind` vient des bits bas de son état.
pub fn loot(seed: u32, p: [i32; 3], kind: u8) -> Vec<Stack> {
    let mut r = Rng::new(hash3(seed ^ 0x100F, p[0], p[1], p[2]) as u64 + 1);
    let mut l: Vec<Stack> = vec![];
    let mut add = |i: u16, n: i32| {
        if n > 0 {
            l.push(Stack::new(i, n as u16));
        }
    };
    match kind {
        1 => {
            add(it::FANAL, 1);
            add(TORCHE as u16, 6);
            add(it::PAIN, 3);
            add(it::tool_id(1, 3), 1);
        }
        2 => {
            add(TORCHE as u16, r.int(4, 10));
            add(it::PAIN, r.int(1, 4));
            add(it::L_CUIVRE, r.int(2, 6));
            add(
                [
                    it::MANTEAU_F,
                    it::MANTEAU_C,
                    it::tool_id(2, 3),
                    it::tool_id(2, 0),
                    it::SOUPE,
                ][r.int(0, 4) as usize],
                1,
            );
            add(VOILE as u16, r.int(4, 12));
        }
        3 => {
            add(it::ECLAT, 5 + r.int(0, 3));
            add(it::ENCRE, r.int(0, 3));
            add(LANTERNE as u16, r.int(1, 3));
        }
        4 => {
            add(it::ECLAT, r.int(2, 5));
            add(it::L_FER, r.int(1, 5));
            add(it::L_CUIVRE, r.int(2, 7));
            add(VOILE as u16, r.int(0, 12));
            add(OMBRE as u16, r.int(0, 8));
            add(it::GRAINES, r.int(0, 5));
            if r.f() < 0.35 {
                add(COEUR as u16, 1);
            }
        }
        5 => {
            add(COEUR as u16, 1);
            add(it::ECLAT, r.int(3, 7));
            add(
                [
                    it::MANTEAU_R,
                    it::tool_id(3, 3),
                    it::tool_id(3, 0),
                    it::GRAND_FANAL,
                ][r.int(0, 3) as usize],
                1,
            );
        }
        8 => {
            add(it::ECLAT, r.int(4, 9));
            add(LENTILLE as u16, r.int(1, 4));
            add(EVENT as u16, r.int(1, 3));
            add(
                [
                    it::tool_id(4, 2),
                    it::tool_id(3, 1),
                    it::MANTEAU_R,
                    it::GRAND_FANAL,
                    COEUR as u16,
                ][r.int(0, 4) as usize],
                1,
            );
            add(it::LUEUR, r.int(1, 5));
        }
        7 => {
            add(it::PAIN, r.int(0, 3));
            add(it::GRAINES, r.int(2, 6));
            add(it::HOUILLE, r.int(0, 6));
            add(
                [TORCHE as u16, it::FIBRE, it::BATON][r.int(0, 2) as usize],
                r.int(2, 8),
            );
            add(
                [it::L_CUIVRE, it::BAIES, POUSSE_CUIVRE as u16, LAINE as u16][r.int(0, 3) as usize],
                r.int(1, 4),
            );
            if r.f() < 0.25 {
                add(
                    [it::ECLAT, it::tool_id(3, 0), it::MANTEAU_F, it::SOUPE][r.int(0, 3) as usize],
                    1,
                );
            }
        }
        _ => {
            add(COEUR as u16, 1);
            add(it::ECLAT, r.int(6, 12));
            add(
                [it::GRAND_FANAL, it::tool_id(4, 0), it::tool_id(4, 3)][r.int(0, 2) as usize],
                1,
            );
            add(it::LUEUR, r.int(1, 4));
        }
    }
    let mut out = vec![Stack::default(); 27];
    for s in l {
        for _ in 0..30 {
            let i = r.int(0, 26) as usize;
            if out[i].empty() {
                out[i] = s;
                break;
            }
        }
    }
    out
}
