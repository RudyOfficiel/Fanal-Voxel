//! Contenu échangé d'un coffre ou d'un fourneau ouvert.

use crate::objets::{Furnace, Stack};
use serde::{Deserialize, Serialize};

/// Contenu d'un coffre ou d'un fourneau ouvert, envoyé dans les deux sens.
///
/// La validation métier (un seul type, taille, piles connues, minuteries finies)
/// reste dans `fanal::reseau::assainir_conteneur`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConteneurReseau {
    pub pos: [i32; 3],
    #[serde(default)]
    pub coffre: Option<Vec<Stack>>,
    #[serde(default)]
    pub fourneau: Option<Furnace>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conteneur_json_exact_coffre_et_fourneau() {
        let coffre = ConteneurReseau {
            pos: [1, -2, 3],
            coffre: Some(vec![Stack::new(5, 3), Stack::default()]),
            fourneau: None,
        };
        assert_eq!(
            serde_json::to_string(&coffre).unwrap(),
            r#"{"pos":[1,-2,3],"coffre":[{"id":5,"n":3,"d":0},{"id":0,"n":0,"d":0}],"fourneau":null}"#
        );
        let relu: ConteneurReseau =
            serde_json::from_str(&serde_json::to_string(&coffre).unwrap()).unwrap();
        assert_eq!(relu, coffre);

        let four = ConteneurReseau {
            pos: [4, 5, 6],
            coffre: None,
            fourneau: Some(Furnace {
                s: [Stack::new(1, 2), Stack::new(3, 1), Stack::default()],
                burn: 12.5,
                burn_max: 80.0,
                cook: 2.25,
            }),
        };
        let j = serde_json::to_string(&four).unwrap();
        assert_eq!(
            j,
            r#"{"pos":[4,5,6],"coffre":null,"fourneau":{"s":[{"id":1,"n":2,"d":0},{"id":3,"n":1,"d":0},{"id":0,"n":0,"d":0}],"burn":12.5,"burn_max":80.0,"cook":2.25}}"#
        );
        let relu: ConteneurReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, four);
    }

    #[test]
    fn conteneur_vide_ordre_quantites_et_defauts() {
        // Conteneur vide : coffre présent mais liste vide, fourneau absent.
        let vide = ConteneurReseau {
            pos: [0, 0, 0],
            coffre: Some(vec![]),
            fourneau: None,
        };
        let relu: ConteneurReseau =
            serde_json::from_str(&serde_json::to_string(&vide).unwrap()).unwrap();
        assert_eq!(relu, vide);
        // Champs facultatifs absents : None par défaut.
        let sans: ConteneurReseau = serde_json::from_str(r#"{"pos":[1,2,3]}"#).unwrap();
        assert_eq!(sans.coffre, None);
        assert_eq!(sans.fourneau, None);
        assert_eq!(
            serde_json::to_string(&sans).unwrap(),
            r#"{"pos":[1,2,3],"coffre":null,"fourneau":null}"#
        );
        // Ordre et quantités des piles conservés.
        let ordre = ConteneurReseau {
            pos: [0, 0, 0],
            coffre: Some(vec![
                Stack::new(9, 64),
                Stack::new(2, 1),
                Stack::new(9, 64),
                Stack { id: 4, n: 5, d: 12 },
            ]),
            fourneau: None,
        };
        let relu: ConteneurReseau =
            serde_json::from_str(&serde_json::to_string(&ordre).unwrap()).unwrap();
        assert_eq!(relu, ordre);
        // Les données métier invalides restent représentables dans le protocole :
        // c'est `assainir_conteneur` côté `fanal` qui les refuse.
        let deux: ConteneurReseau = serde_json::from_str(
            r#"{"pos":[0,0,0],"coffre":[],"fourneau":{"burn":0.0,"burn_max":0.0,"cook":0.0}}"#,
        )
        .unwrap();
        assert!(deux.coffre.is_some() && deux.fourneau.is_some());
        let inconnu: ConteneurReseau =
            serde_json::from_str(r#"{"pos":[0,0,0],"coffre":[{"id":999,"n":1}]}"#).unwrap();
        assert_eq!(inconnu.coffre.unwrap()[0].id, 999);
    }

    #[test]
    fn conteneur_champs_obligatoires_et_types_invalides() {
        assert!(serde_json::from_str::<ConteneurReseau>("{}").is_err());
        assert!(serde_json::from_str::<ConteneurReseau>(r#"{"coffre":null}"#).is_err());
        assert!(serde_json::from_str::<ConteneurReseau>(r#"{"pos":[1,2]}"#).is_err());
        assert!(serde_json::from_str::<ConteneurReseau>(r#"{"pos":[1,2,3],"coffre":{}}"#).is_err());
        assert!(
            serde_json::from_str::<ConteneurReseau>(r#"{"pos":[1,2,3],"fourneau":[1,2]}"#).is_err()
        );
        assert!(serde_json::from_str::<ConteneurReseau>(
            r#"{"pos":[1,2,3],"fourneau":{"s":[],"burn":0.0,"burn_max":0.0,"cook":0.0}}"#
        )
        .is_err());
    }
}
