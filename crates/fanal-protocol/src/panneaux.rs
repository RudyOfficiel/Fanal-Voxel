//! Panneau d'interface ouvert par un joueur, transmis par le réseau.

use serde::{Deserialize, Serialize};

/// Panneau d'interface ouvert par un joueur, transmissible par le réseau.
///
/// Les conversions vers `Open` (`fanal::survie`) restent dans `fanal::reseau`
/// (`panneau_depuis_open`, `panneau_vers_open`) : cette crate ne dépend pas du jeu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PanneauReseau {
    #[default]
    Aucun,
    Sac,
    Etabli,
    Coffre([i32; 3]),
    Fourneau([i32; 3]),
    Phare([i32; 3]),
    Carnet,
    Troc([i32; 3], u8),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panneau_json_exact_pour_chaque_variante() {
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Aucun).unwrap(),
            r#""Aucun""#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Sac).unwrap(),
            r#""Sac""#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Etabli).unwrap(),
            r#""Etabli""#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Coffre([1, -2, 3])).unwrap(),
            r#"{"Coffre":[1,-2,3]}"#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Fourneau([4, 5, 6])).unwrap(),
            r#"{"Fourneau":[4,5,6]}"#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Phare([7, 8, 9])).unwrap(),
            r#"{"Phare":[7,8,9]}"#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Carnet).unwrap(),
            r#""Carnet""#
        );
        assert_eq!(
            serde_json::to_string(&PanneauReseau::Troc([1, 2, 3], 4)).unwrap(),
            r#"{"Troc":[[1,2,3],4]}"#
        );
    }

    #[test]
    fn panneau_aller_retour_et_valeurs_limites() {
        assert_eq!(PanneauReseau::default(), PanneauReseau::Aucun);
        let variantes = [
            PanneauReseau::Aucun,
            PanneauReseau::Sac,
            PanneauReseau::Etabli,
            PanneauReseau::Coffre([i32::MIN, 0, i32::MAX]),
            PanneauReseau::Fourneau([-1, -2, -3]),
            PanneauReseau::Phare([10, 20, 30]),
            PanneauReseau::Carnet,
            PanneauReseau::Troc([i32::MAX, i32::MIN, 0], u8::MAX),
        ];
        for p in variantes {
            let json = serde_json::to_string(&p).unwrap();
            let relu: PanneauReseau = serde_json::from_str(&json).unwrap();
            assert_eq!(relu, p, "aller-retour de {json}");
        }
        // Une variante inconnue ou un champ manquant est refusé.
        assert!(serde_json::from_str::<PanneauReseau>(r#""Inconnu""#).is_err());
        assert!(serde_json::from_str::<PanneauReseau>(r#"{"Coffre":[1,2]}"#).is_err());
    }
}
