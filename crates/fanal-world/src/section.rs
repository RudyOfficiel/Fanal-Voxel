//! Sections de colonnes : stockage compact (Uni/Dense) et indexation locale.
//! Types neutres partagés par le monde, le maillage et la sauvegarde, sans dépendance
//! au monde ni au rendu.
use crate::gen::{CS, H};
use std::sync::Arc;

pub const SEC: usize = (CS * CS * CS) as usize;
pub const NS: usize = (H / CS) as usize;

#[derive(Clone)]
pub enum Sec {
    Uni(u16),
    Dense(Arc<Vec<u16>>),
}
impl Sec {
    #[inline(always)]
    pub fn get(&self, i: usize) -> u16 {
        match self {
            Sec::Uni(v) => *v,
            Sec::Dense(d) => d[i],
        }
    }
    pub fn set(&mut self, i: usize, v: u16) {
        if let Sec::Uni(u) = self {
            if *u == v {
                return;
            }
            *self = Sec::Dense(Arc::new(vec![*u; SEC]));
        }
        if let Sec::Dense(d) = self {
            Arc::make_mut(d)[i] = v;
        }
    }
    pub fn from(s: &[u16]) -> Sec {
        if s.iter().all(|v| *v == s[0]) {
            Sec::Uni(s[0])
        } else {
            Sec::Dense(Arc::new(s.to_vec()))
        }
    }
}
pub type Secs = [Sec; NS];
pub fn secs(v: &[u16]) -> Secs {
    std::array::from_fn(|i| Sec::from(&v[i * SEC..(i + 1) * SEC]))
}

/// Index local d'un bloc dans sa section (0..SEC), dans l'ordre y, z, x.
#[inline(always)]
pub fn li(x: i32, y: i32, z: i32) -> usize {
    (((y & 31) << 10) | ((z & 31) << 5) | (x & 31)) as usize
}
