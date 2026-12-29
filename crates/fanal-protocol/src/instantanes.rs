//! Filtrage des instantanés reçus par tick (comparaison circulaire sur `u32`).

/// Pourquoi un instantané reçu n'a pas été appliqué.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InstantaneIgnore {
    /// Tick plus ancien que le dernier tick accepté.
    Obsolete,
    /// Même tick que le dernier tick accepté (instantané reçu deux fois).
    Doublon,
}

/// Classe un instantané reçu par rapport au dernier tick accepté.
/// `None` : tick strictement plus récent, à accepter. `Some(Doublon)` : même tick.
/// `Some(Obsolete)` : tick plus ancien (comparaison circulaire).
pub fn classer_instantane(dernier: Option<u32>, tick: u32) -> Option<InstantaneIgnore> {
    match dernier {
        Some(d) if tick == d => Some(InstantaneIgnore::Doublon),
        Some(d) if (tick.wrapping_sub(d) as i32) < 0 => Some(InstantaneIgnore::Obsolete),
        _ => None,
    }
}

/// Vrai si l'instantané `tick` est strictement plus récent que le dernier accepté.
/// Un doublon (même tick, par exemple reçu en UDP puis en repli TCP) ou un instantané
/// arrivé en retard est ignoré : l'état du joueur ne recule jamais.
pub fn instantane_plus_recent(dernier: &mut Option<u32>, tick: u32) -> bool {
    if classer_instantane(*dernier, tick).is_some() {
        return false;
    }
    *dernier = Some(tick);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn instantane_plus_recent_garde_l_ordre() {
        let mut d: Option<u32> = None;
        assert!(
            instantane_plus_recent(&mut d, 0),
            "premier instantané accepté"
        );
        assert_eq!(d, Some(0));
        assert!(
            !instantane_plus_recent(&mut d, 0),
            "doublon du même tick ignoré"
        );
        assert!(
            instantane_plus_recent(&mut d, 1),
            "tick plus récent accepté"
        );
        assert!(
            !instantane_plus_recent(&mut d, 0),
            "tick plus ancien ignoré"
        );
        assert_eq!(d, Some(1), "le dernier tick accepté ne recule pas");
        assert!(instantane_plus_recent(&mut d, 50), "saut de ticks accepté");
        assert!(!instantane_plus_recent(&mut d, 49));
        assert!(instantane_plus_recent(&mut d, 51));
        // compteur arrivé au maximum puis revenu à 0 : comparaison circulaire
        d = Some(u32::MAX);
        assert!(instantane_plus_recent(&mut d, 0), "le compteur revient à 0");
        assert!(
            !instantane_plus_recent(&mut d, u32::MAX),
            "l'ancien maximum est ignoré"
        );
        assert!(instantane_plus_recent(&mut d, 1));
    }

    #[test]
    fn classer_instantane_distingue_doublon_et_obsolete() {
        assert_eq!(classer_instantane(None, 0), None);
        assert_eq!(classer_instantane(Some(10), 11), None);
        assert_eq!(
            classer_instantane(Some(10), 10),
            Some(InstantaneIgnore::Doublon)
        );
        assert_eq!(
            classer_instantane(Some(10), 9),
            Some(InstantaneIgnore::Obsolete)
        );
        // compteur arrivé au maximum puis revenu à 0
        assert_eq!(classer_instantane(Some(u32::MAX), 0), None);
        assert_eq!(
            classer_instantane(Some(0), u32::MAX),
            Some(InstantaneIgnore::Obsolete)
        );
        assert_eq!(
            classer_instantane(Some(u32::MAX), u32::MAX),
            Some(InstantaneIgnore::Doublon)
        );
        // le filtre booléen garde exactement le même comportement
        let mut d = None;
        assert!(instantane_plus_recent(&mut d, 10));
        assert!(!instantane_plus_recent(&mut d, 10));
        assert!(!instantane_plus_recent(&mut d, 9));
        assert!(instantane_plus_recent(&mut d, 11));
    }

    #[test]
    fn classer_instantane_cas_limites_autour_de_zero_et_du_maximum() {
        assert_eq!(classer_instantane(None, u32::MAX), None);
        assert_eq!(
            classer_instantane(Some(1), 0),
            Some(InstantaneIgnore::Obsolete)
        );
        assert_eq!(
            classer_instantane(Some(0), 1),
            None,
            "0 puis 1 : plus récent"
        );
        assert_eq!(
            classer_instantane(Some(u32::MAX - 1), u32::MAX),
            None,
            "avant-dernier puis maximum"
        );
        assert_eq!(
            classer_instantane(Some(u32::MAX), u32::MAX - 1),
            Some(InstantaneIgnore::Obsolete)
        );
        assert_eq!(
            classer_instantane(Some(u32::MAX), 1),
            None,
            "saut de 2 après le retour à zéro"
        );
        // écart de 2^31 : la comparaison circulaire signée le classe comme ancien
        assert_eq!(
            classer_instantane(Some(0), 0x8000_0000),
            Some(InstantaneIgnore::Obsolete)
        );
        assert_eq!(
            classer_instantane(Some(0x8000_0000), 0),
            Some(InstantaneIgnore::Obsolete)
        );
    }

    #[test]
    fn instantane_ignore_ne_modifie_pas_le_dernier_tick() {
        let mut d = Some(7u32);
        assert_eq!(classer_instantane(d, 7), Some(InstantaneIgnore::Doublon));
        assert!(!instantane_plus_recent(&mut d, 7));
        assert_eq!(d, Some(7));
        assert_eq!(classer_instantane(d, 6), Some(InstantaneIgnore::Obsolete));
        assert!(!instantane_plus_recent(&mut d, 6));
        assert_eq!(d, Some(7));
        assert!(instantane_plus_recent(&mut d, 8));
        assert_eq!(d, Some(8));
    }
}
