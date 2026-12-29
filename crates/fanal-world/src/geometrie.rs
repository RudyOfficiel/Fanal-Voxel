//! Géométrie neutre et pure : directions des faces et plan des miroirs.
//! Aucun rendu, aucun gameplay : module destiné à la future crate `fanal-world`.
use glam::IVec3;

/// Six directions voisines dans l'ordre des faces : +X, −X, +Y, −Y, +Z, −Z.
pub const DIRECTIONS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// Perpendiculaire à la plaque d'un miroir (non normée), pour l'orientation 0..5.
/// Toute orientation hors bornes est ramenée à 5 (comme avant le déplacement).
pub fn normale(o: u8) -> IVec3 {
    [
        IVec3::new(1, 0, 1),
        IVec3::new(1, 0, -1),
        IVec3::new(0, 1, 1),
        IVec3::new(0, 1, -1),
        IVec3::new(1, 1, 0),
        IVec3::new(-1, 1, 0),
    ][(o as usize).min(5)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normale_des_six_orientations() {
        let attendu = [
            [1, 0, 1],
            [1, 0, -1],
            [0, 1, 1],
            [0, 1, -1],
            [1, 1, 0],
            [-1, 1, 0],
        ];
        for (o, a) in attendu.into_iter().enumerate() {
            assert_eq!(normale(o as u8), IVec3::from(a), "orientation {o}");
            assert_ne!(normale(o as u8), IVec3::ZERO, "orientation {o}");
        }
    }

    #[test]
    fn normale_hors_bornes_ramenee_a_5() {
        for o in [6u8, 7, 15, 127, 255] {
            assert_eq!(normale(o), normale(5), "orientation {o}");
            assert_eq!(normale(o), IVec3::new(-1, 1, 0), "orientation {o}");
        }
    }

    #[test]
    fn directions_des_six_faces() {
        assert_eq!(DIRECTIONS.len(), 6);
        assert_eq!(
            DIRECTIONS.map(|d| d.to_array()),
            [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1]
            ]
        );
        for (i, a) in DIRECTIONS.iter().enumerate() {
            for b in DIRECTIONS.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
            assert_eq!(a.abs().element_sum(), 1);
        }
    }
}
