//! Données sérialisables des objets et des fourneaux.
//!
//! Les règles métier (empilement maximal, recettes, cuisson, validation des
//! identifiants et des quantités) restent dans `fanal`.

use serde::{Deserialize, Serialize};

/// Pile d'objets : identifiant, quantité et usure.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Stack {
    pub id: u16,
    pub n: u16,
    /// usure
    #[serde(default)]
    pub d: u16,
}

impl Stack {
    pub fn new(id: u16, n: u16) -> Stack {
        Stack { id, n, d: 0 }
    }
    pub fn empty(&self) -> bool {
        self.n == 0
    }
    pub fn take(&mut self, k: u16) -> Stack {
        let k = k.min(self.n);
        self.n -= k;
        let r = Stack { n: k, ..*self };
        if self.n == 0 {
            *self = Stack::default();
        }
        r
    }
}

/// Contenu d'un fourneau : matière, combustible, résultat et minuteries.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Furnace {
    /// matière, combustible, résultat
    pub s: [Stack; 3],
    pub burn: f32,
    pub burn_max: f32,
    pub cook: f32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_json_exact_et_valeurs_par_defaut() {
        // L'ordre des champs et les nombres par défaut font partie du format v2.
        assert_eq!(
            serde_json::to_string(&Stack::new(5, 64)).unwrap(),
            r#"{"id":5,"n":64,"d":0}"#
        );
        assert_eq!(
            serde_json::to_string(&Stack::default()).unwrap(),
            r#"{"id":0,"n":0,"d":0}"#
        );
        let relu: Stack = serde_json::from_str(r#"{"id":5,"n":64}"#).unwrap();
        assert_eq!(relu, Stack::new(5, 64), "d absent = 0");
        let relu: Stack = serde_json::from_str(r#"{"id":5,"n":64,"d":37}"#).unwrap();
        assert_eq!(
            relu,
            Stack {
                id: 5,
                n: 64,
                d: 37
            }
        );
        assert_eq!(
            serde_json::to_string(&relu).unwrap(),
            r#"{"id":5,"n":64,"d":37}"#
        );
    }

    #[test]
    fn stack_champs_obligatoires_et_limites() {
        // id et n sont obligatoires.
        assert!(serde_json::from_str::<Stack>(r#"{"id":5}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"n":3}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{}"#).is_err());
        // Valeurs limites des u16 et usure.
        let max = Stack {
            id: u16::MAX,
            n: u16::MAX,
            d: u16::MAX,
        };
        let j = serde_json::to_string(&max).unwrap();
        assert_eq!(j, r#"{"id":65535,"n":65535,"d":65535}"#);
        assert_eq!(serde_json::from_str::<Stack>(&j).unwrap(), max);
        // Pile vide selon la convention existante : n == 0 (id et d conservés).
        let vide = Stack { id: 12, n: 0, d: 4 };
        assert!(vide.empty());
        assert!(Stack::default().empty());
        assert!(!Stack::new(12, 1).empty());
    }

    #[test]
    fn stack_donnees_invalides_refusees() {
        assert!(serde_json::from_str::<Stack>(r#"{"id":-1,"n":1}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"id":5,"n":-1}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"id":65536,"n":1}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"id":5,"n":65536}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"id":"5","n":1}"#).is_err());
        assert!(serde_json::from_str::<Stack>(r#"{"id":5,"n":1,"d":-1}"#).is_err());
        // Un identifiant inconnu du jeu reste une donnée représentable :
        // la validation des identifiants appartient à `fanal`.
        assert_eq!(
            serde_json::from_str::<Stack>(r#"{"id":999,"n":1}"#).unwrap(),
            Stack::new(999, 1)
        );
    }

    #[test]
    fn stack_primitives_new_empty_take() {
        let mut s = Stack { id: 9, n: 10, d: 3 };
        assert!(!s.empty());
        // k == 0 : rien n'est retiré, la pile reste en place.
        let r = s.take(0);
        assert_eq!(r, Stack { id: 9, n: 0, d: 3 });
        assert_eq!(s, Stack { id: 9, n: 10, d: 3 });
        // k < n : la pile diminue, l'usure est recopiée dans le retrait.
        let r = s.take(4);
        assert_eq!(r, Stack { id: 9, n: 4, d: 3 });
        assert_eq!(s, Stack { id: 9, n: 6, d: 3 });
        // k > n : tout est retiré et la source devient la pile vide par défaut.
        let r = s.take(99);
        assert_eq!(r, Stack { id: 9, n: 6, d: 3 });
        assert_eq!(s, Stack::default());
        // Sur une pile déjà vide, take rend une pile vide sans paniquer.
        let r = s.take(5);
        assert_eq!(r, Stack::default());
        assert_eq!(s, Stack::default());
    }

    #[test]
    fn furnace_json_exact_et_defauts() {
        let f = Furnace {
            s: [Stack::new(1, 2), Stack::new(3, 4), Stack::default()],
            burn: 1.5,
            burn_max: 80.0,
            cook: 2.25,
        };
        let j = serde_json::to_string(&f).unwrap();
        assert_eq!(
            j,
            r#"{"s":[{"id":1,"n":2,"d":0},{"id":3,"n":4,"d":0},{"id":0,"n":0,"d":0}],"burn":1.5,"burn_max":80.0,"cook":2.25}"#
        );
        let relu: Furnace = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, f);
        // Tous les champs ont une valeur par défaut (attribut de structure).
        let vide: Furnace = serde_json::from_str(r#"{}"#).unwrap();
        assert_eq!(vide, Furnace::default());
        let partiel: Furnace = serde_json::from_str(r#"{"burn":5.0}"#).unwrap();
        assert_eq!(partiel.burn, 5.0);
        assert_eq!(partiel.s, [Stack::default(); 3]);
        assert_eq!((partiel.burn_max, partiel.cook), (0.0, 0.0));
    }

    #[test]
    fn furnace_aller_retour_limites_et_donnees_invalides() {
        let f = Furnace {
            s: [
                Stack {
                    id: u16::MAX,
                    n: 0,
                    d: u16::MAX,
                },
                Stack::new(5, 1),
                Stack::new(5, 64),
            ],
            burn: -1.0,
            burn_max: 5000.0,
            cook: 99.0,
        };
        let j = serde_json::to_string(&f).unwrap();
        let relu: Furnace = serde_json::from_str(&j).unwrap();
        assert_eq!(
            relu, f,
            "le protocole transporte les valeurs telles quelles"
        );
        // Données invalides représentatives : types incorrects, tableau trop court.
        assert!(serde_json::from_str::<Furnace>(r#"{"s":[]}"#).is_err());
        assert!(serde_json::from_str::<Furnace>(r#"{"s":[{},{}]}"#).is_err());
        assert!(serde_json::from_str::<Furnace>(r#"{"burn":"5"}"#).is_err());
        assert!(serde_json::from_str::<Furnace>(r#"{"cook":null}"#).is_err());
    }
}
