//! Identifiants et événements sonores sérialisables.
//!
//! Aucune dépendance audio : la conversion vers la lecture réelle reste dans
//! `fanal` (`audio.rs`).

use serde::{Deserialize, Serialize};

/// Matière sonore d'un bruit de pas, de minage ou de pose.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Snd {
    Stone,
    Dirt,
    Grass,
    Sand,
    Wood,
    Leaf,
    Glass,
    Snow,
    Wool,
    Water,
    Magic,
}

/// Bruitage demandé par la simulation, transmis aux invités.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Sfx {
    Step(Snd),
    Dig(Snd),
    Break(Snd),
    Place(Snd),
    Hurt,
    Eat,
    Pop,
    Splash,
    Door,
    Lamp,
    Craft,
    Swing,
    Hit,
    Tide,
    Sleep,
    Phase,
    Land(Snd),
    Mob(u8, u8),
    Engine,
    Thunder,
    Roar,
    Tir,
    /// carillon : note, timbre
    Note(u8, u8),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snd_json_exact_pour_chaque_variante() {
        let variantes = [
            (Snd::Stone, r#""Stone""#),
            (Snd::Dirt, r#""Dirt""#),
            (Snd::Grass, r#""Grass""#),
            (Snd::Sand, r#""Sand""#),
            (Snd::Wood, r#""Wood""#),
            (Snd::Leaf, r#""Leaf""#),
            (Snd::Glass, r#""Glass""#),
            (Snd::Snow, r#""Snow""#),
            (Snd::Wool, r#""Wool""#),
            (Snd::Water, r#""Water""#),
            (Snd::Magic, r#""Magic""#),
        ];
        for (v, attendu) in variantes {
            let j = serde_json::to_string(&v).unwrap();
            assert_eq!(j, attendu);
            let relu: Snd = serde_json::from_str(&j).unwrap();
            assert_eq!(relu, v);
        }
        assert!(serde_json::from_str::<Snd>(r#""Metal""#).is_err());
        assert!(serde_json::from_str::<Snd>("5").is_err());
        assert!(serde_json::from_str::<Snd>(r#"{"Inconnu":null}"#).is_err());
    }

    #[test]
    fn sfx_json_exact_variantes_et_aller_retour() {
        assert_eq!(serde_json::to_string(&Sfx::Hurt).unwrap(), r#""Hurt""#);
        assert_eq!(
            serde_json::to_string(&Sfx::Step(Snd::Wood)).unwrap(),
            r#"{"Step":"Wood"}"#
        );
        assert_eq!(
            serde_json::to_string(&Sfx::Mob(3, 4)).unwrap(),
            r#"{"Mob":[3,4]}"#
        );
        assert_eq!(
            serde_json::to_string(&Sfx::Note(60, 2)).unwrap(),
            r#"{"Note":[60,2]}"#
        );
        let variantes = [
            Sfx::Step(Snd::Stone),
            Sfx::Dig(Snd::Dirt),
            Sfx::Break(Snd::Glass),
            Sfx::Place(Snd::Magic),
            Sfx::Hurt,
            Sfx::Eat,
            Sfx::Pop,
            Sfx::Splash,
            Sfx::Door,
            Sfx::Lamp,
            Sfx::Craft,
            Sfx::Swing,
            Sfx::Hit,
            Sfx::Tide,
            Sfx::Sleep,
            Sfx::Phase,
            Sfx::Land(Snd::Sand),
            Sfx::Mob(0, 0),
            Sfx::Mob(255, 255),
            Sfx::Engine,
            Sfx::Thunder,
            Sfx::Roar,
            Sfx::Tir,
            Sfx::Note(0, 0),
            Sfx::Note(255, 255),
        ];
        for s in variantes {
            let j = serde_json::to_string(&s).unwrap();
            let relu: Sfx = serde_json::from_str(&j).unwrap();
            assert_eq!(relu, s, "aller-retour de {j}");
        }
    }

    #[test]
    fn sfx_donnees_invalides_refusees() {
        assert!(serde_json::from_str::<Sfx>(r#""Inconnu""#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Step":"Metal"}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Mob":[1]}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Mob":[1,2,3]}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Mob":[-1,2]}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Mob":[1,256]}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Note":[1,2,3]}"#).is_err());
        assert!(serde_json::from_str::<Sfx>(r#"{"Hurt":1}"#).is_err());
        assert!(serde_json::from_str::<Sfx>("5").is_err());
    }
}
