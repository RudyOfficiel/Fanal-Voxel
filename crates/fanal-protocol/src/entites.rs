//! Structures réseau des entités vues par les invités (créatures, néfs, barques,
//! Léviathan, dards).

use crate::objets::{Furnace, Stack};
use serde::{Deserialize, Serialize};

/// Géométrie complète d'une néf, transmise aux invités et sauvegardée avec le monde.
///
/// Les positions et vitesses internes de la néf, sa physique et ses règles de
/// déplacement restent dans `fanal::nef`.
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct NefS {
    pub pos: [f64; 3],
    pub blocks: Vec<([i32; 3], u16)>,
    pub chests: Vec<([i32; 3], Vec<Stack>)>,
    pub furnaces: Vec<([i32; 3], Furnace)>,
}

/// Créature vue par les invités (l'hôte seul simule leur comportement).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MobReseau {
    pub k: u8,
    pub var: u8,
    pub p: [f64; 3],
    pub yaw: f32,
    pub hp: f32,
    pub tame: bool,
    pub seed: f32,
    pub st: u8,
    pub st_t: f32,
    pub age: f32,
    pub walk: f32,
    pub amp: f32,
    pub hurt: f32,
    pub dead: f32,
    pub size: f32,
    pub wet: bool,
    pub ground: bool,
    pub home: [i32; 3],
}

/// Position d'une nef, envoyée dans les instantanés UDP.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NefReseau {
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub turn: f32,
}

/// Barque vue par les invités.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BarqueReseau {
    pub p: [f64; 3],
    pub yaw: f32,
    #[serde(default)]
    pub v: [f32; 3],
    #[serde(default)]
    pub ram: [f32; 2],
    #[serde(default)]
    pub amp: [f32; 2],
    #[serde(default)]
    pub flot: bool,
    #[serde(default)]
    pub houle: f32,
}

/// Léviathan vu par les invités : tête, corps (chemin) et état.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LeviReseau {
    pub p: [f64; 3],
    pub vel: [f32; 3],
    pub path: Vec<[f64; 3]>,
    pub st: u8,
    pub t: f32,
    pub jaw: f32,
    pub flash: [f32; 5],
    pub gone: usize,
    #[serde(default)]
    pub turn: f32,
    #[serde(default)]
    pub age: f32,
}

/// Projectile visible (dard du lance-lueur).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DardReseau {
    pub p: [f64; 3],
    pub v: [f32; 3],
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mob() -> MobReseau {
        MobReseau {
            k: 1,
            var: 2,
            p: [1.5, -2.0, 3.0],
            yaw: 0.5,
            hp: 4.0,
            tame: true,
            seed: 5.5,
            st: 6,
            st_t: 7.0,
            age: 8.0,
            walk: 9.0,
            amp: 10.0,
            hurt: 11.0,
            dead: 12.0,
            size: 13.0,
            wet: true,
            ground: false,
            home: [1, -2, 3],
        }
    }

    #[test]
    fn mob_reseau_json_exact_et_aller_retour() {
        let m = mob();
        let j = serde_json::to_string(&m).unwrap();
        assert_eq!(
            j,
            r#"{"k":1,"var":2,"p":[1.5,-2.0,3.0],"yaw":0.5,"hp":4.0,"tame":true,"seed":5.5,"st":6,"st_t":7.0,"age":8.0,"walk":9.0,"amp":10.0,"hurt":11.0,"dead":12.0,"size":13.0,"wet":true,"ground":false,"home":[1,-2,3]}"#
        );
        let relu: MobReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, m);
        // Tous les champs sont obligatoires (aucun attribut default).
        assert!(serde_json::from_str::<MobReseau>(r#"{"k":1}"#).is_err());
    }

    #[test]
    fn nef_reseau_json_exact_et_champs_obligatoires() {
        let n = NefReseau {
            pos: [1.0, 2.0, 3.0],
            prev: [0.0, -1.0, 0.0],
            turn: 0.25,
        };
        let j = serde_json::to_string(&n).unwrap();
        assert_eq!(
            j,
            r#"{"pos":[1.0,2.0,3.0],"prev":[0.0,-1.0,0.0],"turn":0.25}"#
        );
        let relu: NefReseau = serde_json::from_str(&j).unwrap();
        assert_eq!((relu.pos, relu.prev, relu.turn), (n.pos, n.prev, n.turn));
        assert!(
            serde_json::from_str::<NefReseau>(r#"{"pos":[0.0,0.0,0.0],"prev":[0.0,0.0,0.0]}"#)
                .is_err()
        );
    }

    #[test]
    fn barque_reseau_json_exact_et_defauts() {
        let b = BarqueReseau {
            p: [1.0, -2.0, 3.5],
            yaw: 0.5,
            v: [0.0, 0.0, 0.0],
            ram: [0.0, 0.0],
            amp: [0.0, 0.0],
            flot: false,
            houle: 0.0,
        };
        let j = serde_json::to_string(&b).unwrap();
        assert_eq!(
            j,
            r#"{"p":[1.0,-2.0,3.5],"yaw":0.5,"v":[0.0,0.0,0.0],"ram":[0.0,0.0],"amp":[0.0,0.0],"flot":false,"houle":0.0}"#
        );
        // Champs facultatifs absents : valeurs par défaut inchangées.
        let relu: BarqueReseau = serde_json::from_str(r#"{"p":[1.0,-2.0,3.5],"yaw":0.5}"#).unwrap();
        assert_eq!(relu, b, "défauts : v/ram/amp à zéro, flot=false, houle=0");
        let complet: BarqueReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(complet, b);
        // p et yaw restent obligatoires.
        assert!(serde_json::from_str::<BarqueReseau>(r#"{"p":[0.0,0.0,0.0]}"#).is_err());
        assert!(serde_json::from_str::<BarqueReseau>(r#"{"yaw":0.0}"#).is_err());
    }

    #[test]
    fn levi_reseau_json_et_defauts() {
        let l = LeviReseau {
            p: [1.0, 2.0, 3.0],
            vel: [0.25, -0.5, 0.75],
            path: vec![[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]],
            st: 2,
            t: 0.5,
            jaw: 0.25,
            flash: [1.0, 0.0, 0.5, 0.25, 0.0],
            gone: 3,
            turn: 0.125,
            age: 1.5,
        };
        let j = serde_json::to_string(&l).unwrap();
        let relu: LeviReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, l);
        // turn et age absents : 0.0 par défaut.
        let sans = r#"{"p":[1.0,2.0,3.0],"vel":[0.25,-0.5,0.75],"path":[[1.0,2.0,3.0],[4.0,5.0,6.0]],"st":2,"t":0.5,"jaw":0.25,"flash":[1.0,0.0,0.5,0.25,0.0],"gone":3}"#;
        let relu: LeviReseau = serde_json::from_str(sans).unwrap();
        assert_eq!((relu.turn, relu.age), (0.0, 0.0));
        assert_eq!(
            serde_json::to_string(&relu).unwrap(),
            r#"{"p":[1.0,2.0,3.0],"vel":[0.25,-0.5,0.75],"path":[[1.0,2.0,3.0],[4.0,5.0,6.0]],"st":2,"t":0.5,"jaw":0.25,"flash":[1.0,0.0,0.5,0.25,0.0],"gone":3,"turn":0.0,"age":0.0}"#
        );
        // gone reste obligatoire.
        let sans_gone = r#"{"p":[0.0,0.0,0.0],"vel":[0.0,0.0,0.0],"path":[],"st":0,"t":0.0,"jaw":0.0,"flash":[0.0,0.0,0.0,0.0,0.0]}"#;
        assert!(serde_json::from_str::<LeviReseau>(sans_gone).is_err());
    }

    fn nef_s() -> NefS {
        NefS {
            pos: [20.0, 108.0, 20.0],
            blocks: vec![([0, 0, 0], 5), ([1, 0, 0], 12)],
            chests: vec![([1, 0, 0], vec![Stack::new(9, 4), Stack::default()])],
            furnaces: vec![(
                [0, 0, 1],
                Furnace {
                    s: [Stack::new(3, 2), Stack::new(3, 1), Stack::default()],
                    burn: 20.0,
                    burn_max: 80.0,
                    cook: 0.5,
                },
            )],
        }
    }

    #[test]
    fn nef_s_json_exact_et_aller_retour() {
        let n = nef_s();
        let j = serde_json::to_string(&n).unwrap();
        assert_eq!(
            j,
            r#"{"pos":[20.0,108.0,20.0],"blocks":[[[0,0,0],5],[[1,0,0],12]],"chests":[[[1,0,0],[{"id":9,"n":4,"d":0},{"id":0,"n":0,"d":0}]]],"furnaces":[[[0,0,1],{"s":[{"id":3,"n":2,"d":0},{"id":3,"n":1,"d":0},{"id":0,"n":0,"d":0}],"burn":20.0,"burn_max":80.0,"cook":0.5}]]}"#
        );
        let relu: NefS = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);
        assert_eq!(relu.pos, n.pos);
        assert_eq!(relu.blocks, n.blocks);
        assert_eq!(relu.chests, n.chests);
        assert_eq!(relu.furnaces, n.furnaces);
        // Géométrie vide valide.
        let vide: NefS =
            serde_json::from_str(r#"{"pos":[0.0,0.0,0.0],"blocks":[],"chests":[],"furnaces":[]}"#)
                .unwrap();
        assert!(vide.blocks.is_empty() && vide.chests.is_empty() && vide.furnaces.is_empty());
    }

    #[test]
    fn nef_s_champs_obligatoires_et_limites() {
        // Les quatre champs sont obligatoires (aucun attribut default).
        assert!(
            serde_json::from_str::<NefS>(r#"{"blocks":[],"chests":[],"furnaces":[]}"#).is_err()
        );
        assert!(
            serde_json::from_str::<NefS>(r#"{"pos":[0.0,0.0,0.0],"chests":[],"furnaces":[]}"#)
                .is_err()
        );
        assert!(
            serde_json::from_str::<NefS>(r#"{"pos":[0.0,0.0,0.0],"blocks":[],"furnaces":[]}"#)
                .is_err()
        );
        assert!(
            serde_json::from_str::<NefS>(r#"{"pos":[0.0,0.0,0.0],"blocks":[],"chests":[]}"#)
                .is_err()
        );
        assert!(serde_json::from_str::<NefS>("{}").is_err());
        // Valeurs limites : coordonnées i32, état u16, positions négatives.
        let limites = NefS {
            pos: [-1.0e6, 1.0e6, 0.0],
            blocks: vec![([i32::MIN, 0, i32::MAX], u16::MAX)],
            chests: vec![([i32::MAX, i32::MIN, -1], vec![Stack::default()])],
            furnaces: vec![([0, 0, 0], Furnace::default())],
        };
        let j = serde_json::to_string(&limites).unwrap();
        let relu: NefS = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);
    }

    #[test]
    fn nef_s_donnees_invalides_refusees() {
        assert!(serde_json::from_str::<NefS>(
            r#"{"pos":[0.0,0.0],"blocks":[],"chests":[],"furnaces":[]}"#
        )
        .is_err());
        assert!(serde_json::from_str::<NefS>(
            r#"{"pos":[0.0,0.0,0.0],"blocks":[[[0,0,0],65536]],"chests":[],"furnaces":[]}"#
        )
        .is_err());
        assert!(serde_json::from_str::<NefS>(
            r#"{"pos":[0.0,0.0,0.0],"blocks":[[[0,0,0],-1]],"chests":[],"furnaces":[]}"#
        )
        .is_err());
        assert!(serde_json::from_str::<NefS>(
            r#"{"pos":[0.0,0.0,0.0],"blocks":[[[0,0],[5]]],"chests":[],"furnaces":[]}"#
        )
        .is_err());
        assert!(serde_json::from_str::<NefS>(r#"{"pos":[0.0,0.0,0.0],"blocks":[],"chests":[[[0,0,0],[{"id":-1,"n":0}]]],"furnaces":[]}"#).is_err());
        assert!(serde_json::from_str::<NefS>(
            r#"{"pos":[0.0,0.0,0.0],"blocks":[],"chests":[],"furnaces":[[[0,0,0],{"burn":"x"}]]}"#
        )
        .is_err());
    }

    #[test]
    fn dard_reseau_json_exact_et_aller_retour() {
        let d = DardReseau {
            p: [1.0, 2.0, 3.0],
            v: [0.5, -0.5, 0.25],
        };
        let j = serde_json::to_string(&d).unwrap();
        assert_eq!(j, r#"{"p":[1.0,2.0,3.0],"v":[0.5,-0.5,0.25]}"#);
        let relu: DardReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, d);
        assert!(serde_json::from_str::<DardReseau>(r#"{"p":[0.0,0.0,0.0]}"#).is_err());
    }
}
