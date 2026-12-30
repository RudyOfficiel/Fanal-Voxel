//! État d'une partie partagé entre `game`, `survie`, `reseau` et `session`, sans
//! rendu, audio, interface, entrée ni dépendance vers `Game`.
//!
//! Depuis P3.1-F2, le sous-ensemble neutre et non sérialisé (`OptionsMonde`,
//! `Open`, `RoleJeu`, l'alias `Celeste` et la borne `COOK`) vit dans
//! `fanal_core::etat_partie` et reste réexporté ici. `Meta`, `Beast` et `Drop`
//! restent dans ce module : ils dépendent de `serde`, de `rustc_hash`, des types
//! `fanal-protocol` et de la version du paquet `fanal`.
//! Les anciens chemins restent valables : `game::{Meta, OptionsMonde, Beast}`,
//! `survie::{Drop, Open, COOK}`, `reseau::RoleJeu`, `celeste::Celeste`.
use crate::env;
use fanal_protocol::{Furnace, NefS, Stack};
use glam::Vec3;
use rustc_hash::FxHashSet;
use serde::{Deserialize, Serialize};

pub use fanal_core::etat_partie::{Celeste, Open, OptionsMonde, RoleJeu, COOK};

/// État sauvegardé du monde et du joueur local (`monde.json`).
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Meta {
    pub name: String,
    pub seed: u32,
    pub creative: bool,
    pub time: f64,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub inv: Vec<Stack>,
    pub sel: usize,
    pub spawn: [f64; 3],
    pub fresh: bool,
    pub version: String,
    pub played: f64,
    pub hp: f32,
    pub food: f32,
    pub equipped: [Stack; 2],
    pub drops: Vec<Drop>,
    pub chests: Vec<((i32, i32, i32), Vec<Stack>)>,
    pub furnaces: Vec<((i32, i32, i32), Furnace)>,
    pub dusk_day: u32,
    pub deaths: u32,
    pub lit: bool,
    pub mobs: Vec<Beast>,
    pub phares: Vec<[i32; 3]>,
    pub seen: Vec<[i32; 3]>,
    pub tips: u8,
    pub nefs: Vec<NefS>,
    pub goals: u32,
    pub flags: u32,
    pub lieux: Vec<([i32; 3], u8)>,
    pub vu: FxHashSet<(i16, i16)>,
    /// lumières que le Léviathan garde encore
    pub levi: [f32; 5],
    pub aubes: Vec<[i32; 3]>,
    /// hameaux rallumés, et échanges du jour (hameau, métier, offre, jour, nombre)
    #[serde(default)]
    pub habites: Vec<[i32; 3]>,
    /// lanternes célestes en vol
    #[serde(default)]
    pub celestes: Vec<Celeste>,
    /// réparation des hameaux : lieu, pierres remises, heure de la dernière
    #[serde(default)]
    pub chantiers: Vec<([i32; 3], u32, f64)>,
    #[serde(default)]
    pub troc: Vec<([i32; 3], u8, u8, u32, u8)>,
    /// barques à flot (position, cap)
    #[serde(default)]
    pub barques: Vec<([f64; 3], f32)>,
    /// lentilles et veilleuses posées
    #[serde(default)]
    pub optiques: Vec<[i32; 3]>,
    pub equerres: Vec<[i32; 3]>,
    pub braises: Vec<([i32; 3], f32)>,
    /// balises personnelles posées sur la carte (position, nom)
    #[serde(default)]
    pub balises: Vec<([i32; 3], String)>,
    /// cadres photo placés dans le monde (position, fichier de la photo)
    #[serde(default)]
    pub cadres: Vec<([i32; 3], String)>,
    /// mélodie du composeur de carillons (16 temps, 255 = silence)
    #[serde(default)]
    pub melodie: Vec<u8>,
    #[serde(default)]
    pub timbre_melodie: u8,
    /// options de monde choisies à la création
    #[serde(default)]
    pub paisible: bool,
    #[serde(default)]
    pub difficile: bool,
    /// 0 = marée normale, 1 = douce, 2 = absente
    #[serde(default)]
    pub encre: u8,
    #[serde(default)]
    pub jour_court: bool,
    #[serde(default)]
    pub mort_definitive: bool,
    #[serde(default)]
    pub sans_ruines: bool,
    /// les joueurs peuvent se blesser entre eux (choisi à la création du serveur)
    #[serde(default)]
    pub pvp: bool,
}

impl Default for Meta {
    fn default() -> Self {
        Meta {
            name: "Monde".into(),
            seed: 1,
            creative: false,
            time: env::DAY * 0.285,
            pos: [0.0, 120.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            inv: vec![],
            sel: 0,
            spawn: [0.0; 3],
            fresh: true,
            version: env!("CARGO_PKG_VERSION").into(),
            played: 0.0,
            hp: 20.0,
            food: 20.0,
            equipped: Default::default(),
            drops: vec![],
            chests: vec![],
            furnaces: vec![],
            dusk_day: 0,
            deaths: 0,
            lit: true,
            mobs: vec![],
            phares: vec![],
            seen: vec![],
            tips: 0,
            nefs: vec![],
            goals: 0,
            flags: 0,
            lieux: vec![],
            vu: Default::default(),
            levi: [0.0; 5],
            aubes: vec![],
            optiques: vec![],
            equerres: vec![],
            barques: vec![],
            habites: vec![],
            chantiers: vec![],
            celestes: vec![],
            troc: vec![],
            braises: vec![],
            balises: vec![],
            cadres: vec![],
            melodie: vec![],
            timbre_melodie: 0,
            paisible: false,
            difficile: false,
            encre: 0,
            jour_court: false,
            mort_definitive: false,
            sans_ruines: false,
            pvp: true,
        }
    }
}

/// Bête paisible conservée avec le monde.
#[derive(Serialize, Deserialize, Clone)]
pub struct Beast {
    pub k: u8,
    pub var: u8,
    pub p: [f64; 3],
    pub hp: f32,
    pub tame: bool,
    pub seed: f32,
}

/// Objet tombé au sol ; la vitesse `v` n'est pas sauvegardée.
#[derive(Clone, Serialize, Deserialize)]
pub struct Drop {
    pub p: [f64; 3],
    #[serde(skip)]
    pub v: Vec3,
    pub s: Stack,
    pub age: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::IVec3;

    const CLES_META: [&str; 52] = [
        "name",
        "seed",
        "creative",
        "time",
        "pos",
        "yaw",
        "pitch",
        "inv",
        "sel",
        "spawn",
        "fresh",
        "version",
        "played",
        "hp",
        "food",
        "equipped",
        "drops",
        "chests",
        "furnaces",
        "dusk_day",
        "deaths",
        "lit",
        "mobs",
        "phares",
        "seen",
        "tips",
        "nefs",
        "goals",
        "flags",
        "lieux",
        "vu",
        "levi",
        "aubes",
        "habites",
        "celestes",
        "chantiers",
        "troc",
        "barques",
        "optiques",
        "equerres",
        "braises",
        "balises",
        "cadres",
        "melodie",
        "timbre_melodie",
        "paisible",
        "difficile",
        "encre",
        "jour_court",
        "mort_definitive",
        "sans_ruines",
        "pvp",
    ];

    #[test]
    fn meta_par_defaut_json_et_cles() {
        let v = serde_json::to_value(Meta::default()).unwrap();
        let obj = v.as_object().unwrap();
        assert_eq!(obj.len(), CLES_META.len(), "nombre de champs de Meta");
        for c in CLES_META {
            assert!(obj.contains_key(c), "clé {c} absente de Meta");
        }
        assert_eq!(obj["name"], "Monde");
        assert_eq!(obj["seed"], 1);
        assert_eq!(obj["creative"], false);
        assert_eq!(obj["hp"], 20.0);
        assert_eq!(obj["food"], 20.0);
        assert_eq!(obj["lit"], true);
        assert_eq!(obj["fresh"], true);
        assert_eq!(obj["pvp"], true);
        assert_eq!(obj["paisible"], false);
        assert_eq!(obj["inv"], serde_json::json!([]));
        assert!((obj["time"].as_f64().unwrap() - env::DAY * 0.285).abs() < 1e-12);
        assert_eq!(obj["version"], env!("CARGO_PKG_VERSION"));
        // Le JSON par défaut se relit à l'identique.
        let relu: Meta = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(serde_json::to_value(&relu).unwrap(), v);
    }

    #[test]
    fn meta_json_ancien_et_aller_retour_complet() {
        // Ancien format minimal : les champs absents prennent les valeurs par défaut.
        let ancien: Meta = serde_json::from_str(
            r#"{"name":"Ancien","seed":5,"hp":12.5,"food":8.0,"pos":[1.0,2.0,3.0]}"#,
        )
        .unwrap();
        assert_eq!(ancien.name, "Ancien");
        assert_eq!(ancien.seed, 5);
        assert_eq!(ancien.hp, 12.5);
        assert_eq!(ancien.food, 8.0);
        assert_eq!(ancien.pos, [1.0, 2.0, 3.0]);
        assert!(ancien.lit && ancien.fresh, "défauts du conteneur");
        assert!(
            !ancien.pvp,
            "pvp a un défaut de champ (false), pas celui de Meta (true)"
        );
        assert!(!ancien.creative && ancien.inv.is_empty() && ancien.mobs.is_empty());
        let defaut = serde_json::to_value(Meta::default()).unwrap();
        let ancien_v = serde_json::to_value(&ancien).unwrap();
        for (k, val) in defaut.as_object().unwrap() {
            if ["name", "seed", "hp", "food", "pos", "pvp"].contains(&k.as_str()) {
                continue;
            }
            assert_eq!(&ancien_v[k], val, "champ {k} resté au défaut");
        }

        // Objet au sol : la vitesse n'est ni écrite ni relue.
        let drop: Drop = serde_json::from_str(
            r#"{"p":[0.0,1.0,2.0],"v":[9.0,9.0,9.0],"s":{"id":5,"n":2,"d":0},"age":1.5}"#,
        )
        .unwrap();
        assert_eq!(drop.v, Vec3::ZERO, "v ignoré à la lecture");
        assert_eq!(
            serde_json::to_string(&drop).unwrap(),
            r#"{"p":[0.0,1.0,2.0],"s":{"id":5,"n":2,"d":0},"age":1.5}"#
        );

        // Aller-retour complet avec des valeurs représentatives.
        let mut vu = FxHashSet::default();
        vu.insert((3, -4));
        let m = Meta {
            name: "Hote".into(),
            seed: 9,
            creative: true,
            time: 42.5,
            pos: [4.0, 100.0, -2.0],
            yaw: 0.5,
            pitch: -0.25,
            inv: vec![Stack::new(5, 64), Stack::new(300, 1)],
            sel: 1,
            spawn: [1.0, 2.0, 3.0],
            fresh: false,
            played: 12.5,
            hp: 14.0,
            food: 11.0,
            equipped: [Stack::new(282, 1), Stack::new(280, 1)],
            drops: vec![Drop {
                p: [1.5, 2.5, 3.5],
                v: Vec3::new(1.0, 2.0, 3.0),
                s: Stack::new(12, 3),
                age: 1.25,
            }],
            chests: vec![((1, 2, 3), vec![Stack::new(264, 5)])],
            furnaces: vec![(
                (1, 2, 4),
                Furnace {
                    s: [Stack::new(260, 2), Stack::new(257, 1), Stack::default()],
                    burn: 3.0,
                    burn_max: 80.0,
                    cook: 2.5,
                },
            )],
            deaths: 2,
            mobs: vec![Beast {
                k: 0,
                var: 1,
                p: [2.0, 3.0, 4.0],
                hp: 8.0,
                tame: true,
                seed: 0.4,
            }],
            nefs: vec![NefS {
                pos: [10.0, 20.0, 30.0],
                blocks: vec![([0, 0, 0], 5)],
                chests: vec![],
                furnaces: vec![],
            }],
            goals: 3,
            flags: 7,
            celestes: vec![([1.0, 2.0, 3.0], 10.0, 4.5)],
            vu,
            pvp: false,
            ..Default::default()
        };
        let json = serde_json::to_string(&m).unwrap();
        let relu: Meta = serde_json::from_str(&json).unwrap();
        assert_eq!(
            serde_json::to_string(&relu).unwrap(),
            json,
            "aller-retour JSON stable"
        );
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(
            v["drops"],
            serde_json::json!([{"p":[1.5,2.5,3.5],"s":{"id":12,"n":3,"d":0},"age":1.25}])
        );
        assert!(v["drops"][0].get("v").is_none(), "v jamais écrit");
        assert_eq!(relu.drops[0].v, Vec3::ZERO);
        assert_eq!(
            v["furnaces"],
            serde_json::json!([[
                [1, 2, 4],
                {
                    "s": [
                        {"id": 260, "n": 2, "d": 0},
                        {"id": 257, "n": 1, "d": 0},
                        {"id": 0, "n": 0, "d": 0}
                    ],
                    "burn": 3.0,
                    "burn_max": 80.0,
                    "cook": 2.5
                }
            ]])
        );
        assert_eq!(v["mobs"][0]["tame"], true);
        assert_eq!(v["nefs"][0]["pos"], serde_json::json!([10.0, 20.0, 30.0]));
        assert_eq!(
            v["celestes"][0],
            serde_json::json!([[1.0, 2.0, 3.0], 10.0, 4.5])
        );
        assert_eq!(v["vu"], serde_json::json!([[3, -4]]));
        assert_eq!(v["pvp"], false);
        assert_eq!(relu.name, "Hote");
        assert_eq!(relu.hp, 14.0);
        assert_eq!(relu.food, 11.0);
        assert_eq!(relu.inv[0], Stack::new(5, 64));
        assert_eq!(relu.mobs[0].hp, 8.0);
        assert_eq!(relu.celestes[0], ([1.0, 2.0, 3.0], 10.0, 4.5));
    }

    #[test]
    fn types_neutres_et_chemins_reexportes() {
        // Même identité de type entre `etat_partie` et les anciens chemins.
        let _: crate::game::Meta = Meta::default();
        let _: crate::game::OptionsMonde = OptionsMonde::default();
        let _: crate::game::Beast = Beast {
            k: 0,
            var: 0,
            p: [0.0; 3],
            hp: 1.0,
            tame: false,
            seed: 0.0,
        };
        let _: crate::survie::Drop = Drop {
            p: [0.0; 3],
            v: Vec3::ZERO,
            s: Stack::default(),
            age: 0.0,
        };
        let _: crate::survie::Open = Open::Bag;
        let _: crate::reseau::RoleJeu = RoleJeu::Invite;
        let _: crate::celeste::Celeste = ([0.0; 3], 0.0, 0.0);
        assert_eq!(crate::survie::COOK, COOK);
        assert_eq!(COOK, 6.0);

        let o = OptionsMonde {
            paisible: true,
            encre: 2,
            jour_court: true,
            sans_ruines: true,
            ..Default::default()
        };
        assert_eq!(
            o,
            OptionsMonde {
                paisible: true,
                difficile: false,
                encre: 2,
                jour_court: true,
                mort_definitive: false,
                sans_ruines: true,
            }
        );
        assert_eq!(
            OptionsMonde::default(),
            OptionsMonde {
                paisible: false,
                difficile: false,
                encre: 0,
                jour_court: false,
                mort_definitive: false,
                sans_ruines: false,
            }
        );
        assert_eq!(RoleJeu::default(), RoleJeu::Solo);
        assert_ne!(RoleJeu::Hote, RoleJeu::Invite);
        assert_ne!(RoleJeu::Hote, RoleJeu::Solo);
        assert_eq!(
            Open::Chest(IVec3::new(1, 2, 3)),
            Open::Chest(IVec3::new(1, 2, 3))
        );
        assert_ne!(Open::Bag, Open::Book);
        // La borne de cuisson reste celle des règles de survie.
        assert_eq!(crate::game::avance_temps(true), 1.4);
    }

    #[test]
    fn types_neutres_compatibles_avec_fanal_core() {
        fn options_core(o: fanal_core::etat_partie::OptionsMonde) -> bool {
            o.paisible
        }
        let o: OptionsMonde = fanal_core::etat_partie::OptionsMonde::default();
        let _: &crate::etat_partie::OptionsMonde = &o;
        let _: &crate::game::OptionsMonde = &o;
        assert!(!options_core(o));
        assert_eq!(o, OptionsMonde::default());

        let c: Celeste = ([1.0, 2.0, 3.0], 10.0, 4.5);
        let _: &crate::etat_partie::Celeste = &c;
        let _: &crate::celeste::Celeste = &c;
        let _: &fanal_core::etat_partie::Celeste = &c;
        assert_eq!(crate::celeste::Celeste::default(), ([0.0; 3], 0.0, 0.0));

        let open: Open = fanal_core::etat_partie::Open::Chest(IVec3::new(1, 2, 3));
        let _: &crate::etat_partie::Open = &open;
        let _: &crate::survie::Open = &open;
        let via_survie: crate::survie::Open =
            fanal_core::etat_partie::Open::Chest(IVec3::new(1, 2, 3));
        assert_eq!(open, via_survie);

        let role: RoleJeu = fanal_core::etat_partie::RoleJeu::default();
        let _: &crate::etat_partie::RoleJeu = &role;
        let _: &crate::reseau::RoleJeu = &role;
        let via_reseau: crate::reseau::RoleJeu = fanal_core::etat_partie::RoleJeu::Invite;
        assert_ne!(role, via_reseau);

        let borne: f32 = fanal_core::etat_partie::COOK;
        assert_eq!(borne, COOK);
        assert_eq!(crate::survie::COOK, 6.0);
    }
}
