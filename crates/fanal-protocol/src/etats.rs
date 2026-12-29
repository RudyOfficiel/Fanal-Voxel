//! États réseau : état local d'un invité, objet au sol, joueur et instantané complet.

use crate::conteneurs::ConteneurReseau;
use crate::entites::{BarqueReseau, DardReseau, LeviReseau, MobReseau, NefReseau};
use crate::objets::Stack;
use crate::panneaux::PanneauReseau;
use crate::sons::Sfx;
use serde::{Deserialize, Serialize};

/// État local d'un invité (sac, panneau ouvert, conteneur en cours), envoyé en TCP.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EtatLocalInvite {
    #[serde(default)]
    pub seq: u32,
    #[serde(default)]
    pub inv: Vec<Stack>,
    #[serde(default)]
    pub equipped: [Stack; 2],
    #[serde(default)]
    pub open: PanneauReseau,
    #[serde(default)]
    pub conteneur: Option<ConteneurReseau>,
}

/// Objet au sol vu par les invités (l'hôte seul le simule et le ramasse).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DropReseau {
    pub p: [f64; 3],
    pub s: Stack,
    #[serde(default)]
    pub age: f32,
}

/// État complet d'un joueur dans un instantané de l'hôte.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EtatJoueur {
    #[serde(default)]
    pub open: PanneauReseau,
    #[serde(default)]
    pub seq_invite: u32,
    pub id: u8,
    pub pos: [f64; 3],
    pub prev: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub sel: u8,
    pub hp: f32,
    pub food: f32,
    pub air: f32,
    pub lit: bool,
    pub inv: Vec<Stack>,
    pub equipped: [Stack; 2],
    pub swing: f32,
    pub sneak: f32,
    pub tenue: u16,
    /// barque occupée par ce joueur
    #[serde(default)]
    pub bord: Option<u8>,
    /// raison de la mort en cours (vide si vivant)
    #[serde(default)]
    pub mort: String,
}

/// Instantané autoritaire de la partie, envoyé en UDP par l'hôte.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct EtatReseau {
    pub tick: u32,
    pub temps: f64,
    pub joueurs: Vec<EtatJoueur>,
    pub phares: Vec<[i32; 3]>,
    /// créatures proches des joueurs (64 au plus)
    pub mobs: Vec<MobReseau>,
    /// positions des néfs
    pub nefs: Vec<NefReseau>,
    /// conteneurs actuellement ouverts par un joueur
    pub conteneurs: Vec<ConteneurReseau>,
    /// progression des hameaux et chantiers
    pub chantiers: Vec<([i32; 3], u32, f64)>,
    pub habites: Vec<[i32; 3]>,
    pub troc: Vec<([i32; 3], u8, u8, u32, u8)>,
    pub goals: u32,
    pub flags: u32,
    /// appareils optiques (lentilles, veilleuses)
    pub optiques: Vec<[i32; 3]>,
    pub aubes: Vec<[i32; 3]>,
    /// objets au sol (96 au plus, les plus proches des joueurs)
    pub drops: Vec<DropReseau>,
    /// barques à flot
    pub barques: Vec<BarqueReseau>,
    /// Léviathan en cours et lumières qu'il garde
    pub levi: Option<LeviReseau>,
    pub levi_vies: [f32; 5],
    /// dards en vol
    pub dards: Vec<DardReseau>,
    /// lanternes célestes : départ, heure du lâcher, hauteur
    pub celestes: Vec<([f64; 3], f64, f32)>,
    /// cadres photo posés : position, fichier
    pub cadres: Vec<([i32; 3], String)>,
    /// équerres et braises
    pub equerres: Vec<[i32; 3]>,
    pub braises: Vec<([i32; 3], f32)>,
    /// lieux découverts (carnet)
    pub lieux: Vec<([i32; 3], u8)>,
    /// bruitages de la dernière image de l'hôte
    pub sons: Vec<(Sfx, Option<[f64; 3]>, f32)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objets::Furnace;
    use crate::sons::Snd;

    #[test]
    fn etat_local_invite_json_exact_et_defauts() {
        let etat = EtatLocalInvite {
            seq: 7,
            inv: vec![Stack::new(5, 3)],
            equipped: [Stack::default(), Stack { id: 7, n: 1, d: 4 }],
            open: PanneauReseau::Coffre([1, 2, 3]),
            conteneur: Some(ConteneurReseau {
                pos: [4, 5, 6],
                coffre: Some(vec![Stack::new(5, 3)]),
                fourneau: None,
            }),
        };
        let j = serde_json::to_string(&etat).unwrap();
        assert_eq!(
            j,
            r#"{"seq":7,"inv":[{"id":5,"n":3,"d":0}],"equipped":[{"id":0,"n":0,"d":0},{"id":7,"n":1,"d":4}],"open":{"Coffre":[1,2,3]},"conteneur":{"pos":[4,5,6],"coffre":[{"id":5,"n":3,"d":0}],"fourneau":null}}"#
        );
        let relu: EtatLocalInvite = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, etat);

        // Tous les champs sont facultatifs.
        let vide: EtatLocalInvite = serde_json::from_str("{}").unwrap();
        assert_eq!(vide.seq, 0);
        assert!(vide.inv.is_empty());
        assert_eq!(vide.equipped, [Stack::default(); 2]);
        assert_eq!(vide.open, PanneauReseau::Aucun);
        assert_eq!(vide.conteneur, None);
        let partiel: EtatLocalInvite = serde_json::from_str(r#"{"seq":9,"open":"Sac"}"#).unwrap();
        assert_eq!((partiel.seq, partiel.open), (9, PanneauReseau::Sac));
        assert_eq!(partiel.inv, Vec::<Stack>::new());

        // Valeurs limites et données invalides.
        let limite: EtatLocalInvite =
            serde_json::from_str(r#"{"seq":4294967295,"open":{"Troc":[[1,2,3],255]}}"#).unwrap();
        assert_eq!(
            (limite.seq, limite.open),
            (u32::MAX, PanneauReseau::Troc([1, 2, 3], 255))
        );
        assert!(serde_json::from_str::<EtatLocalInvite>(r#"{"seq":-1}"#).is_err());
        assert!(serde_json::from_str::<EtatLocalInvite>(r#"{"seq":4294967296}"#).is_err());
        assert!(serde_json::from_str::<EtatLocalInvite>(r#"{"open":"Inconnu"}"#).is_err());
        assert!(serde_json::from_str::<EtatLocalInvite>(r#"{"inv":{}}"#).is_err());
        assert!(serde_json::from_str::<EtatLocalInvite>(r#"{"conteneur":{"pos":[0,0]}}"#).is_err());
    }

    #[test]
    fn drop_reseau_json_exact_et_defauts() {
        let d = DropReseau {
            p: [1.0, -2.0, 3.5],
            s: Stack::new(5, 3),
            age: 1.25,
        };
        let j = serde_json::to_string(&d).unwrap();
        assert_eq!(
            j,
            r#"{"p":[1.0,-2.0,3.5],"s":{"id":5,"n":3,"d":0},"age":1.25}"#
        );
        let relu: DropReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(relu, d);
        // age absent = 0.0 ; p et s restent obligatoires.
        let sans: DropReseau =
            serde_json::from_str(r#"{"p":[0.0,0.0,0.0],"s":{"id":0,"n":0,"d":0}}"#).unwrap();
        assert_eq!(sans.age, 0.0);
        assert_eq!(sans.s, Stack::default());
        assert_eq!(
            serde_json::to_string(&sans).unwrap(),
            r#"{"p":[0.0,0.0,0.0],"s":{"id":0,"n":0,"d":0},"age":0.0}"#
        );
        assert!(serde_json::from_str::<DropReseau>(r#"{"s":{"id":0,"n":0,"d":0}}"#).is_err());
        assert!(serde_json::from_str::<DropReseau>(r#"{"p":[0.0,0.0,0.0]}"#).is_err());
        // Données invalides représentatives.
        assert!(
            serde_json::from_str::<DropReseau>(r#"{"p":[0.0,0.0],"s":{"id":0,"n":0,"d":0}}"#)
                .is_err()
        );
        assert!(serde_json::from_str::<DropReseau>(
            r#"{"p":[0.0,0.0,0.0],"s":{"id":0,"n":0,"d":0},"age":"x"}"#
        )
        .is_err());
        assert!(serde_json::from_str::<DropReseau>(
            r#"{"p":[0.0,0.0,0.0],"s":{"id":-1,"n":0,"d":0}}"#
        )
        .is_err());
    }

    fn joueur_complet() -> EtatJoueur {
        EtatJoueur {
            open: PanneauReseau::Sac,
            seq_invite: 9,
            id: 2,
            pos: [1.0, 2.0, 3.0],
            prev: [0.5, 1.5, 2.5],
            yaw: 0.25,
            pitch: -0.5,
            sel: 3,
            hp: 18.5,
            food: 17.0,
            air: 9.5,
            lit: true,
            inv: vec![Stack::new(5, 3)],
            equipped: [Stack::default(), Stack { id: 7, n: 1, d: 4 }],
            swing: 0.75,
            sneak: 0.125,
            tenue: 42,
            bord: Some(1),
            mort: "noyade".into(),
        }
    }

    #[test]
    fn etat_joueur_json_exact_et_defauts() {
        let j = joueur_complet();
        let json = serde_json::to_string(&j).unwrap();
        assert_eq!(
            json,
            r#"{"open":"Sac","seq_invite":9,"id":2,"pos":[1.0,2.0,3.0],"prev":[0.5,1.5,2.5],"yaw":0.25,"pitch":-0.5,"sel":3,"hp":18.5,"food":17.0,"air":9.5,"lit":true,"inv":[{"id":5,"n":3,"d":0}],"equipped":[{"id":0,"n":0,"d":0},{"id":7,"n":1,"d":4}],"swing":0.75,"sneak":0.125,"tenue":42,"bord":1,"mort":"noyade"}"#
        );
        let relu: EtatJoueur = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), json);

        // Champs facultatifs absents : open = Aucun, seq_invite = 0, bord = None, mort = "".
        let minimal = r#"{"id":0,"pos":[0.0,0.0,0.0],"prev":[0.0,0.0,0.0],"yaw":0.0,"pitch":0.0,"sel":0,"hp":20.0,"food":20.0,"air":10.0,"lit":true,"inv":[],"equipped":[{"id":0,"n":0,"d":0},{"id":0,"n":0,"d":0}],"swing":0.0,"sneak":0.0,"tenue":0}"#;
        let relu: EtatJoueur = serde_json::from_str(minimal).unwrap();
        assert_eq!(relu.open, PanneauReseau::Aucun);
        assert_eq!(relu.seq_invite, 0);
        assert_eq!(relu.bord, None);
        assert_eq!(relu.mort, "");
        assert_eq!((relu.hp, relu.food, relu.air), (20.0, 20.0, 10.0));
        // Les champs obligatoires manquants sont refusés.
        for champ in [
            "id", "pos", "prev", "yaw", "pitch", "sel", "hp", "inv", "equipped", "tenue",
        ] {
            let mut v: serde_json::Value = serde_json::from_str(minimal).unwrap();
            v.as_object_mut().unwrap().remove(champ);
            assert!(
                serde_json::from_value::<EtatJoueur>(v).is_err(),
                "{champ} doit rester obligatoire"
            );
        }
    }

    #[test]
    fn etat_joueur_limites_et_donnees_invalides() {
        let max = EtatJoueur {
            open: PanneauReseau::Troc([1, 2, 3], 4),
            seq_invite: u32::MAX,
            id: u8::MAX,
            pos: [-12345.5, 256.0, 999.25],
            prev: [-12345.0, 256.0, 999.0],
            yaw: -3.5,
            pitch: 1.5,
            sel: u8::MAX,
            hp: -1.0,
            food: 0.0,
            air: 0.0,
            lit: false,
            inv: vec![Stack::default(); 36],
            equipped: [Stack {
                id: u16::MAX,
                n: 0,
                d: 0,
            }; 2],
            swing: 0.0,
            sneak: 1.0,
            tenue: u16::MAX,
            bord: Some(u8::MAX),
            mort: "chute\nligne".into(),
        };
        let j = serde_json::to_string(&max).unwrap();
        let relu: EtatJoueur = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);

        assert!(serde_json::from_str::<EtatJoueur>(r#"{"id":256}"#).is_err());
        let mut v: serde_json::Value = serde_json::from_str(&j).unwrap();
        v["sel"] = serde_json::json!(256);
        assert!(serde_json::from_value::<EtatJoueur>(v).is_err());
        let mut v: serde_json::Value = serde_json::from_str(&j).unwrap();
        v["tenue"] = serde_json::json!(-1);
        assert!(serde_json::from_value::<EtatJoueur>(v).is_err());
        let mut v: serde_json::Value = serde_json::from_str(&j).unwrap();
        v["bord"] = serde_json::json!(256);
        assert!(serde_json::from_value::<EtatJoueur>(v).is_err());
        let mut v: serde_json::Value = serde_json::from_str(&j).unwrap();
        v["lit"] = serde_json::json!("oui");
        assert!(serde_json::from_value::<EtatJoueur>(v).is_err());
    }

    #[test]
    fn etat_reseau_defaut_json_exact_et_serde_default() {
        let j = serde_json::to_string(&EtatReseau::default()).unwrap();
        assert_eq!(
            j,
            r#"{"tick":0,"temps":0.0,"joueurs":[],"phares":[],"mobs":[],"nefs":[],"conteneurs":[],"chantiers":[],"habites":[],"troc":[],"goals":0,"flags":0,"optiques":[],"aubes":[],"drops":[],"barques":[],"levi":null,"levi_vies":[0.0,0.0,0.0,0.0,0.0],"dards":[],"celestes":[],"cadres":[],"equerres":[],"braises":[],"lieux":[],"sons":[]}"#
        );
        // Structure entièrement facultative : {} donne l'état par défaut.
        let vide: EtatReseau = serde_json::from_str("{}").unwrap();
        assert_eq!(serde_json::to_string(&vide).unwrap(), j);
        let partiel: EtatReseau = serde_json::from_str(r#"{"tick":5,"goals":3}"#).unwrap();
        assert_eq!((partiel.tick, partiel.goals), (5, 3));
        assert_eq!(partiel.temps, 0.0);
        assert!(partiel.joueurs.is_empty());
        assert_eq!(partiel.levi_vies, [0.0; 5]);
    }

    #[test]
    fn etat_reseau_complet_aller_retour_et_sons() {
        let joueur = joueur_complet();
        let etat = EtatReseau {
            tick: 12,
            temps: 42.5,
            joueurs: vec![joueur],
            phares: vec![[1, 2, 3]],
            mobs: vec![MobReseau {
                k: 1,
                var: 2,
                p: [1.0, 2.0, 3.0],
                yaw: 0.5,
                hp: 4.0,
                tame: false,
                seed: 6.0,
                st: 7,
                st_t: 8.0,
                age: 9.0,
                walk: 10.0,
                amp: 11.0,
                hurt: 12.0,
                dead: 13.0,
                size: 14.0,
                wet: true,
                ground: false,
                home: [0, 0, 0],
            }],
            nefs: vec![NefReseau {
                pos: [1.0, 2.0, 3.0],
                prev: [0.0, 0.0, 0.0],
                turn: 0.25,
            }],
            conteneurs: vec![ConteneurReseau {
                pos: [4, 5, 6],
                coffre: None,
                fourneau: Some(Furnace {
                    s: [Stack::new(1, 2), Stack::new(3, 1), Stack::default()],
                    burn: 5.0,
                    burn_max: 80.0,
                    cook: 1.5,
                }),
            }],
            chantiers: vec![([1, 2, 3], 4, 5.5)],
            habites: vec![[6, 7, 8]],
            troc: vec![([1, 2, 3], 4, 5, 6, 7)],
            goals: 8,
            flags: 9,
            optiques: vec![[1, 1, 1]],
            aubes: vec![[2, 2, 2]],
            drops: vec![DropReseau {
                p: [9.0, 10.0, 11.0],
                s: Stack::new(5, 3),
                age: 0.5,
            }],
            barques: vec![BarqueReseau {
                p: [1.0, 2.0, 3.0],
                yaw: 0.5,
                v: [0.0, 0.0, 0.0],
                ram: [0.0, 0.0],
                amp: [0.0, 0.0],
                flot: true,
                houle: 0.25,
            }],
            levi: Some(LeviReseau {
                p: [1.0, 2.0, 3.0],
                vel: [0.5, 0.0, -0.5],
                path: vec![[1.0, 2.0, 3.0]],
                st: 2,
                t: 0.5,
                jaw: 0.25,
                flash: [1.0, 0.0, 0.0, 0.0, 0.0],
                gone: 0,
                turn: 0.0,
                age: 0.0,
            }),
            levi_vies: [10.0, 9.0, 8.0, 7.0, 6.0],
            dards: vec![DardReseau {
                p: [1.0, 2.0, 3.0],
                v: [0.5, 0.5, 0.5],
            }],
            celestes: vec![([1.0, 2.0, 3.0], 4.0, 5.0)],
            cadres: vec![([1, 2, 3], "photo.png".into())],
            equerres: vec![[1, 1, 1]],
            braises: vec![([2, 2, 2], 0.75)],
            lieux: vec![([3, 3, 3], 4)],
            sons: vec![
                (Sfx::Step(Snd::Wood), Some([1.0, 2.0, 3.0]), 0.25),
                (Sfx::Hurt, None, 1.0),
            ],
        };
        let j = serde_json::to_string(&etat).unwrap();
        let relu: EtatReseau = serde_json::from_str(&j).unwrap();
        assert_eq!(serde_json::to_string(&relu).unwrap(), j);
        assert_eq!(relu.tick, 12);
        assert_eq!(relu.joueurs.len(), 1);
        assert_eq!(relu.joueurs[0].pos, [1.0, 2.0, 3.0]);
        assert_eq!(relu.joueurs[0].open, PanneauReseau::Sac);
        assert_eq!(relu.conteneurs[0].fourneau.as_ref().unwrap().burn, 5.0);
        assert_eq!(relu.drops[0].s, Stack::new(5, 3));
        assert_eq!(
            relu.sons[0],
            (Sfx::Step(Snd::Wood), Some([1.0, 2.0, 3.0]), 0.25)
        );
        let v = serde_json::to_value(&relu).unwrap();
        assert_eq!(
            v["sons"],
            serde_json::json!([[{"Step": "Wood"}, [1.0, 2.0, 3.0], 0.25], ["Hurt", null, 1.0]])
        );
        assert_eq!(
            v["joueurs"][0]["equipped"][1],
            serde_json::json!({"id": 7, "n": 1, "d": 4})
        );
    }

    #[test]
    fn etat_reseau_donnees_invalides_refusees() {
        assert!(serde_json::from_str::<EtatReseau>(r#"{"tick":"x"}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"tick":4294967296}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"joueurs":{}}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"joueurs":[{}]}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"sons":[["Hurt"]]}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"levi_vies":[10.0]}"#).is_err());
        assert!(serde_json::from_str::<EtatReseau>(r#"{"drops":[{"p":[0.0,0.0,0.0]}]}"#).is_err());
    }
}
