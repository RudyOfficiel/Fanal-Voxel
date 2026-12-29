//! Bloc modifié transmis par le réseau.

use serde::{Deserialize, Serialize};

/// Un bloc modifié, tel qu'envoyé par l'hôte.
///
/// Représentation JSON inchangée : `{"x":…,"y":…,"z":…,"s":…}` (entiers signés pour
/// les coordonnées, `u16` pour l'identifiant de bloc).
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct BlocReseau {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub s: u16,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloc_reseau_json_exact() {
        let b = BlocReseau {
            x: 12,
            y: -34,
            z: 56,
            s: 42,
        };
        assert_eq!(
            serde_json::to_string(&b).unwrap(),
            r#"{"x":12,"y":-34,"z":56,"s":42}"#
        );
        let relu: BlocReseau = serde_json::from_str(r#"{"x":12,"y":-34,"z":56,"s":42}"#).unwrap();
        assert_eq!((relu.x, relu.y, relu.z, relu.s), (12, -34, 56, 42));
    }

    #[test]
    fn bloc_reseau_aller_retour_et_valeurs_limites() {
        for b in [
            BlocReseau {
                x: 0,
                y: 0,
                z: 0,
                s: 0,
            },
            BlocReseau {
                x: i32::MIN,
                y: i32::MAX,
                z: -1,
                s: u16::MAX,
            },
        ] {
            let json = serde_json::to_vec(&b).unwrap();
            let relu: BlocReseau = serde_json::from_slice(&json).unwrap();
            assert_eq!(
                (relu.x, relu.y, relu.z, relu.s),
                (b.x, b.y, b.z, b.s),
                "aller-retour sans perte"
            );
        }
    }

    #[test]
    fn bloc_reseau_champs_obligatoires() {
        // Les quatre champs restent obligatoires : pas de valeur par défaut ajoutée.
        assert!(serde_json::from_str::<BlocReseau>(r#"{"x":1,"y":2,"z":3}"#).is_err());
        assert!(serde_json::from_str::<BlocReseau>(r#"{"x":1,"y":2,"z":3,"s":70000}"#).is_err());
    }
}
